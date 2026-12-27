//! Passkeys (P04-X2, D-289, D-197) through HTTP. A small software authenticator
//! stands in for the device: it makes a P-256 key, and signs what a real one would,
//! with the PIN or fingerprint taken as given. Real devices are checked by hand.

use axum::http::{Method, StatusCode};
use ring::{
    digest::{SHA256, digest},
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_ASN1_SIGNING, EcdsaKeyPair, KeyPair},
};
use secrecy::ExposeSecret;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tickevents_core::clock::Clock;
use time::Duration;

use crate::{
    accounts::{ANA, PASSWORD, Reply, Site},
    common::WEB_ORIGIN,
};

const RP_ID: &str = "app.example.test";
const ADD: &str = "account/passkeys";
const SIGN_IN: &str = "passkey-sign-ins";
const CONFIRM: &str = "sessions/current/passkey";

/// Flags in what the device signs: the person was present, and verified by PIN,
/// fingerprint or face; a key was made.
const PRESENT: u8 = 0x01;
const VERIFIED: u8 = 0x04;
const MADE: u8 = 0x40;

fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, byte)| n | (u32::from(*byte) << (16 - 8 * i)));
        for i in 0..=chunk.len() {
            text.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
        }
    }
    text
}

fn from_base64url(text: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'-' => 62,
        _ => 63,
    };
    let bits: String = text.bytes().map(|c| format!("{:06b}", value(c))).collect();
    (0..bits.len() / 8)
        .map(|n| u8::from_str_radix(&bits[n * 8..n * 8 + 8], 2).unwrap())
        .collect()
}

/// Just enough CBOR for an attestation object and a COSE key.
fn cbor_head(major: u8, length: usize) -> Vec<u8> {
    let major = major << 5;
    match length {
        0..=23 => vec![major | length as u8],
        24..=255 => vec![major | 24, length as u8],
        _ => {
            let mut head = vec![major | 25];
            head.extend((length as u16).to_be_bytes());
            head
        }
    }
}

fn cbor_bytes(bytes: &[u8]) -> Vec<u8> {
    let mut out = cbor_head(2, bytes.len());
    out.extend(bytes);
    out
}

fn cbor_text(text: &str) -> Vec<u8> {
    let mut out = cbor_head(3, text.len());
    out.extend(text.as_bytes());
    out
}

fn cbor_int(n: i64) -> Vec<u8> {
    if n >= 0 {
        cbor_head(0, n as usize)
    } else {
        cbor_head(1, (-1 - n) as usize)
    }
}

fn sha256(bytes: &[u8]) -> Vec<u8> {
    digest(&SHA256, bytes).as_ref().to_vec()
}

/// A device with one passkey on it.
pub struct Device {
    key: EcdsaKeyPair,
    pub credential_id: Vec<u8>,
    counter: u32,
    /// The account, as the site gave it when the key was made.
    user_handle: Vec<u8>,
}

impl Device {
    pub fn new() -> Self {
        let random = SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &random).unwrap();
        let key =
            EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, pkcs8.as_ref(), &random)
                .unwrap();
        let mut credential_id = vec![0; 32];
        ring::rand::SecureRandom::fill(&random, &mut credential_id).unwrap();
        Self {
            key,
            credential_id,
            counter: 0,
            user_handle: Vec::new(),
        }
    }

    fn cose_key(&self) -> Vec<u8> {
        let point = self.key.public_key().as_ref();
        let mut key = cbor_head(5, 5);
        for (label, value) in [
            (1, cbor_int(2)),
            (3, cbor_int(-7)),
            (-1, cbor_int(1)),
            (-2, cbor_bytes(&point[1..33])),
            (-3, cbor_bytes(&point[33..65])),
        ] {
            key.extend(cbor_int(label));
            key.extend(value);
        }
        key
    }

    fn client_data(kind: &str, options: &Value, origin: &str) -> Vec<u8> {
        let challenge = options["publicKey"]["challenge"].as_str().unwrap();
        json!({ "type": kind, "challenge": challenge, "origin": origin, "crossOrigin": false })
            .to_string()
            .into_bytes()
    }

    /// What `navigator.credentials.create` would give for these options.
    pub fn create(&mut self, options: &Value) -> Value {
        self.create_for(options, WEB_ORIGIN, RP_ID)
    }

    fn create_for(&mut self, options: &Value, origin: &str, rp_id: &str) -> Value {
        let user = options["publicKey"]["user"]["id"].as_str().unwrap();
        self.user_handle = from_base64url(user);
        let mut data = sha256(rp_id.as_bytes());
        data.push(PRESENT | VERIFIED | MADE);
        data.extend(self.counter.to_be_bytes());
        data.extend([0; 16]);
        data.extend((self.credential_id.len() as u16).to_be_bytes());
        data.extend(&self.credential_id);
        data.extend(self.cose_key());
        let mut attestation = cbor_head(5, 3);
        attestation.extend(cbor_text("fmt"));
        attestation.extend(cbor_text("none"));
        attestation.extend(cbor_text("attStmt"));
        attestation.extend(cbor_head(5, 0));
        attestation.extend(cbor_text("authData"));
        attestation.extend(cbor_bytes(&data));
        let id = base64url(&self.credential_id);
        json!({
            "id": id,
            "rawId": id,
            "type": "public-key",
            "response": {
                "attestationObject": base64url(&attestation),
                "clientDataJSON": base64url(&Self::client_data("webauthn.create", options, origin)),
                "transports": ["internal"],
            },
            "clientExtensionResults": {},
        })
    }

    /// What `navigator.credentials.get` would give for these options.
    pub fn get(&mut self, options: &Value) -> Value {
        self.counter += 1;
        self.sign(options, WEB_ORIGIN, RP_ID, PRESENT | VERIFIED)
    }

    fn sign(&self, options: &Value, origin: &str, rp_id: &str, flags: u8) -> Value {
        let mut data = sha256(rp_id.as_bytes());
        data.push(flags);
        data.extend(self.counter.to_be_bytes());
        let client = Self::client_data("webauthn.get", options, origin);
        let mut signed = data.clone();
        signed.extend(sha256(&client));
        let signature = self.key.sign(&SystemRandom::new(), &signed).unwrap();
        let id = base64url(&self.credential_id);
        json!({
            "id": id,
            "rawId": id,
            "type": "public-key",
            "response": {
                "authenticatorData": base64url(&data),
                "clientDataJSON": base64url(&client),
                "signature": base64url(signature.as_ref()),
                "userHandle": base64url(&self.user_handle),
            },
            "clientExtensionResults": {},
        })
    }
}

/// Begins a ceremony and returns its value and options.
async fn begin(site: &Site, path: &str, session: &str) -> (String, Value) {
    let reply = site.call(Method::POST, path, session, None).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let ceremony = reply.body["ceremony"].as_str().unwrap().to_owned();
    (ceremony, reply.body["options"].clone())
}

/// Adds a passkey on this device to the account of the session.
pub async fn add(site: &Site, session: &str, device: &mut Device, name: &str) -> Reply {
    let (ceremony, options) = begin(site, ADD, session).await;
    let credential = device.create(&options);
    let body = json!({ "ceremony": ceremony, "credential": credential, "name": name });
    site.call(
        Method::POST,
        "account/passkeys/confirm",
        session,
        Some(body),
    )
    .await
}

async fn sign_in_with(site: &Site, address: &str, ceremony: &str, credential: Value) -> Reply {
    let body = json!({ "ceremony": ceremony, "credential": credential });
    site.call_from(
        address,
        Method::POST,
        "passkey-sign-ins/confirm",
        "",
        Some(body),
    )
    .await
}

/// Signs in with the device, as a browser would.
pub async fn sign_in(site: &Site, device: &mut Device) -> Reply {
    let (ceremony, options) = begin(site, SIGN_IN, "").await;
    sign_in_with(site, "192.0.2.1", &ceremony, device.get(&options)).await
}

fn refused(reply: &Reply) {
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{}", reply.body);
    assert_eq!(reply.body["code"], "PASSKEY_REFUSED");
    assert!(!reply.headers.contains_key("set-cookie"));
}

/// Seen as the administrator, past every policy.
async fn admin_count(site: &Site, sql: &str) -> i64 {
    let url = site.database.admin_url();
    let mut connection = PgConnection::connect(url.expose_secret()).await.unwrap();
    let n = sqlx::query_scalar(AssertSqlSafe(sql.to_owned()))
        .fetch_one(&mut connection)
        .await
        .unwrap();
    connection.close().await.unwrap();
    n
}

async fn events(site: &Site, action: &str) -> i64 {
    let sql = format!("SELECT count(*) FROM account_events WHERE action = '{action}'");
    admin_count(site, &sql).await
}

#[tokio::test]
async fn a_passkey_signs_in_on_its_own_and_counts_as_both_steps() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    crate::second_step::turn_on(&site, &session).await;
    site.mail().await;

    // The options ask the device to keep the key, and to verify the person.
    let (_, options) = begin(&site, ADD, &session).await;
    let selection = &options["publicKey"]["authenticatorSelection"];
    assert_eq!(selection["residentKey"], "required");
    assert_eq!(selection["userVerification"], "required");
    assert_eq!(options["publicKey"]["rp"]["id"], RP_ID);

    let mut phone = Device::new();
    let reply = add(&site, &session, &mut phone, "  Phone  ").await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let id = reply.body["id"].as_str().unwrap().to_owned();
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1);
    assert!(
        mail[0].contains("A passkey was added to your account"),
        "{}",
        mail[0]
    );
    assert_eq!(events(&site, "passkey.added").await, 1);

    let list = site.call(Method::GET, ADD, &session, None).await;
    let items = list.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], id.as_str());
    assert_eq!(items[0]["name"], "Phone");
    assert_eq!(items[0]["synced"], false);
    assert!(items[0].get("lastUsedAt").is_none());

    // No address and no code: the device's PIN or fingerprint is the second step.
    let (ceremony, options) = begin(&site, SIGN_IN, "").await;
    assert!(options.get("mediation").is_none());
    assert_eq!(options["publicKey"]["userVerification"], "required");
    let reply = sign_in_with(&site, "192.0.2.1", &ceremony, phone.get(&options)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let signed_in = reply.cookie();
    assert_eq!(site.status(&signed_in).await, StatusCode::OK);
    // Signing in confirms who someone is, as a password and code do.
    let reply = site
        .call(Method::POST, "account/recovery-codes", &signed_in, None)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);

    let list = site.call(Method::GET, ADD, &signed_in, None).await;
    assert!(list.body["items"][0]["lastUsedAt"].is_string());

    // A computer has a passkey of its own, and both work.
    let mut computer = Device::new();
    let reply = add(&site, &signed_in, &mut computer, "Laptop").await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    assert_eq!(
        sign_in(&site, &mut computer).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        sign_in(&site, &mut phone).await.status,
        StatusCode::NO_CONTENT
    );

    // A ceremony works once.
    let (ceremony, options) = begin(&site, SIGN_IN, "").await;
    let answer = phone.get(&options);
    let reply = sign_in_with(&site, "192.0.2.1", &ceremony, answer.clone()).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    refused(&sign_in_with(&site, "192.0.2.1", &ceremony, answer).await);

    site.close().await;
}

#[tokio::test]
async fn a_passkey_from_another_site_or_device_is_refused() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let mut phone = Device::new();
    assert_eq!(
        add(&site, &session, &mut phone, "Phone").await.status,
        StatusCode::CREATED
    );
    let refusals = || events(&site, "passkey.refused");

    // An answer for another site's page.
    let (ceremony, options) = begin(&site, SIGN_IN, "").await;
    phone.counter += 1;
    let answer = phone.sign(&options, "https://evil.example", RP_ID, PRESENT | VERIFIED);
    refused(&sign_in_with(&site, "192.0.2.1", &ceremony, answer).await);

    // A key made for another site, even if the page is ours.
    let (ceremony, options) = begin(&site, SIGN_IN, "").await;
    phone.counter += 1;
    let answer = phone.sign(&options, WEB_ORIGIN, "evil.example", PRESENT | VERIFIED);
    refused(&sign_in_with(&site, "192.0.2.1", &ceremony, answer).await);

    // Without the PIN, fingerprint or face, it is only one step.
    let (ceremony, options) = begin(&site, SIGN_IN, "").await;
    phone.counter += 1;
    let answer = phone.sign(&options, WEB_ORIGIN, RP_ID, PRESENT);
    refused(&sign_in_with(&site, "192.0.2.1", &ceremony, answer).await);
    assert_eq!(refusals().await, 3);

    // A device whose key was never added, saying it is Ana's.
    let mut stranger = Device::new();
    stranger.user_handle = phone.user_handle.clone();
    refused(&sign_in(&site, &mut stranger).await);

    // Ana's key id, signed by another key.
    let mut forger = Device::new();
    forger.user_handle = phone.user_handle.clone();
    forger.credential_id = phone.credential_id.clone();
    refused(&sign_in(&site, &mut forger).await);
    assert_eq!(refusals().await, 4);

    // A copy of the key whose counter is behind the one last seen.
    phone.counter = 9;
    assert_eq!(
        sign_in(&site, &mut phone).await.status,
        StatusCode::NO_CONTENT
    );
    let (ceremony, options) = begin(&site, SIGN_IN, "").await;
    phone.counter = 5;
    let answer = phone.sign(&options, WEB_ORIGIN, RP_ID, PRESENT | VERIFIED);
    refused(&sign_in_with(&site, "192.0.2.1", &ceremony, answer).await);
    phone.counter = 10;

    // Rubbish, and a ceremony that is unknown, too old or for something else.
    let (ceremony, _) = begin(&site, SIGN_IN, "").await;
    refused(&sign_in_with(&site, "192.0.2.1", &ceremony, json!({ "id": 1 })).await);
    refused(&sign_in_with(&site, "192.0.2.1", &"0".repeat(64), json!({})).await);
    let (ceremony, options) = begin(&site, SIGN_IN, "").await;
    site.clock.advance(Duration::minutes(5));
    refused(&sign_in_with(&site, "192.0.2.1", &ceremony, phone.get(&options)).await);
    // A confirmation's ceremony does not sign in.
    let (ceremony, options) = begin(&site, CONFIRM, &session).await;
    refused(&sign_in_with(&site, "192.0.2.1", &ceremony, phone.get(&options)).await);

    site.close().await;
}

#[tokio::test]
async fn passkey_answers_are_limited_per_address() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let mut phone = Device::new();
    add(&site, &session, &mut phone, "Phone").await;
    let mut stranger = Device::new();
    stranger.user_handle = phone.user_handle.clone();

    for _ in 0..10 {
        let (ceremony, options) = begin(&site, SIGN_IN, "").await;
        let answer = stranger.get(&options);
        refused(&sign_in_with(&site, "198.51.100.7", &ceremony, answer).await);
    }
    let (ceremony, options) = begin(&site, SIGN_IN, "").await;
    let answer = phone.get(&options);
    let reply = sign_in_with(&site, "198.51.100.7", &ceremony, answer).await;
    assert_eq!(
        reply.status,
        StatusCode::TOO_MANY_REQUESTS,
        "{}",
        reply.body
    );
    assert!(reply.headers.contains_key("retry-after"));

    // Not per account: the owner, elsewhere, is not kept out.
    let (ceremony, options) = begin(&site, SIGN_IN, "").await;
    let reply = sign_in_with(&site, "192.0.2.1", &ceremony, phone.get(&options)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);

    site.close().await;
}

#[tokio::test]
async fn keeping_passkeys_needs_a_confirmed_identity_and_ones_own_account() {
    let site = Site::open().await;
    let ana = site.member(ANA).await;
    let ben = site.member("ben@example.test").await;
    let mut phone = Device::new();
    let reply = add(&site, &ana, &mut phone, "Phone").await;
    let id = reply.body["id"].as_str().unwrap().to_owned();
    site.mail().await;

    // Names are checked before anything is kept.
    let (ceremony, options) = begin(&site, ADD, &ana).await;
    let mut laptop = Device::new();
    let body = json!({ "ceremony": ceremony, "credential": laptop.create(&options), "name": " " });
    let reply = site
        .call(Method::POST, "account/passkeys/confirm", &ana, Some(body))
        .await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.body["errors"][0]["code"], "REQUIRED");

    // The same device does not join twice, and the options already say so.
    let (_, options) = begin(&site, ADD, &ana).await;
    let excluded = &options["publicKey"]["excludeCredentials"][0]["id"];
    assert_eq!(excluded, base64url(&phone.credential_id).as_str());
    refused(&add(&site, &ana, &mut phone, "Again").await);

    // A ceremony belongs to the session that began it.
    let other = site.sign_in(ANA, PASSWORD).await.cookie();
    let (ceremony, options) = begin(&site, ADD, &ana).await;
    let body = json!({ "ceremony": ceremony, "credential": laptop.create(&options), "name": "L" });
    let reply = site
        .call(Method::POST, "account/passkeys/confirm", &other, Some(body))
        .await;
    refused(&reply);

    // Someone else's passkey is not found, whatever they try.
    let path = format!("account/passkeys/{id}");
    let name = Some(json!({ "name": "Mine" }));
    let reply = site.call(Method::PUT, &path, &ben, name.clone()).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let reply = site.call(Method::DELETE, &path, &ben, None).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let list = site.call(Method::GET, ADD, &ben, None).await;
    assert_eq!(list.body["items"], json!([]));
    let reply = site.call(Method::POST, CONFIRM, &ben, None).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);

    // Renaming needs no confirmation; adding and removing do.
    let reply = site.call(Method::PUT, &path, &ana, name).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    site.clock.advance(Duration::minutes(16));
    let reply = site.call(Method::POST, ADD, &ana, None).await;
    assert_eq!(reply.body["code"], "NOT_CONFIRMED");
    let reply = site.call(Method::DELETE, &path, &ana, None).await;
    assert_eq!(reply.body["code"], "NOT_CONFIRMED");

    // A passkey confirms who is using the session, as the password does.
    let (ceremony, options) = begin(&site, CONFIRM, &ana).await;
    let body = json!({ "ceremony": ceremony, "credential": phone.get(&options) });
    let reply = site
        .call(
            Method::POST,
            "sessions/current/passkey/confirm",
            &ana,
            Some(body),
        )
        .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let ana = reply.cookie();
    let reply = site.call(Method::DELETE, &path, &ana, None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let mail = site.mail().await;
    assert!(
        mail.iter().any(|m| m.contains("A passkey was removed")),
        "{mail:#?}"
    );
    assert_eq!(events(&site, "passkey.removed").await, 1);
    // Gone: it signs in no more.
    refused(&sign_in(&site, &mut phone).await);

    // Ten at most.
    for n in 0..10 {
        let mut device = Device::new();
        let reply = add(&site, &ana, &mut device, &format!("Key {n}")).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    }
    let reply = site.call(Method::POST, ADD, &ana, None).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.body["errors"][0]["field"], "passkeys");
    assert_eq!(reply.body["errors"][0]["code"], "TOO_MANY");

    site.close().await;
}

#[tokio::test]
async fn expired_ceremonies_are_cleared() {
    let site = Site::open().await;
    begin(&site, SIGN_IN, "").await;
    begin(&site, SIGN_IN, "").await;
    let ceremonies = || admin_count(&site, "SELECT count(*) FROM passkey_challenges");
    assert_eq!(ceremonies().await, 2);
    let later = site.clock.now() + Duration::minutes(5);
    tickevents_accounts::purge_expired(&site.database.pool, later)
        .await
        .unwrap();
    assert_eq!(ceremonies().await, 0);
    site.close().await;
}
