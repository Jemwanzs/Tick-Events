//! Two-step sign-in, confirming identity and changing the password, through HTTP
//! against real PostgreSQL. Includes the ways around a second step.

use std::sync::Arc;

use argon2::{Algorithm, Argon2, Params, PasswordHasher, Version, password_hash::phc};
use axum::http::{Method, StatusCode};
use ring::hmac;
use secrecy::SecretBox;
use serde_json::{Value, json};
use tickevents_accounts::{Accounts, Caller, Device, Keys, PasskeySite};
use tickevents_core::{
    clock::{Clock, SystemClock},
    id::TimeOrderedIds,
};
use tickevents_limits::Limiter;
use tickevents_tenancy::UserTx;
use time::Duration;

use crate::accounts::{ANA, OTHER, PASSWORD, Reply, Site};

const STEP: &str = "account/second-step";
const CONFIRM: &str = "sessions/current/confirm";

/// The code an authenticator app shows now, worked out apart from the server.
pub fn app_code(site: &Site, secret: &[u8]) -> String {
    let step = site.clock.now().unix_timestamp() / 30;
    let key = hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, secret);
    let tag = hmac::sign(&key, &step.to_be_bytes());
    let tag = tag.as_ref();
    let start = usize::from(tag[19] & 15);
    let number = u32::from_be_bytes(tag[start..start + 4].try_into().unwrap()) & 0x7fff_ffff;
    format!("{:06}", number % 1_000_000)
}

fn from_base32(text: &str) -> Vec<u8> {
    let digits = text
        .bytes()
        .map(|c| if c >= b'a' { c - b'a' } else { c - b'2' + 26 });
    let bits: String = digits.map(|digit| format!("{digit:05b}")).collect();
    (0..bits.len() / 8)
        .map(|n| u8::from_str_radix(&bits[n * 8..n * 8 + 8], 2).unwrap())
        .collect()
}

pub async fn prepare(site: &Site, session: &str) -> Vec<u8> {
    let reply = site.call(Method::POST, STEP, session, None).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    from_base32(reply.body["secret"].as_str().unwrap())
}

pub async fn enable(site: &Site, session: &str, code: &str) -> Reply {
    let body = Some(json!({ "code": code }));
    let path = "account/second-step/confirm";
    site.call(Method::POST, path, session, body).await
}

fn codes_in(reply: &Reply) -> Vec<String> {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let codes = reply.body["codes"].as_array().unwrap();
    codes
        .iter()
        .map(|code| code.as_str().unwrap().to_owned())
        .collect()
}

/// Turns it on, and moves to the next code so that one is free to use.
pub async fn turn_on(site: &Site, session: &str) -> (Vec<u8>, Vec<String>) {
    let secret = prepare(site, session).await;
    let reply = enable(site, session, &app_code(site, &secret)).await;
    site.clock.advance(Duration::seconds(30));
    (secret, codes_in(&reply))
}

async fn sign_in(site: &Site, password: &str, code: &str) -> Reply {
    let body = json!({ "email": ANA, "password": password, "code": code });
    site.post("sessions", body).await
}

async fn confirm(site: &Site, session: &str, body: Value) -> Reply {
    site.call(Method::POST, CONFIRM, session, Some(body)).await
}

fn refused(reply: &Reply, code: &str) {
    assert_eq!(reply.body["code"], code, "{} {}", reply.status, reply.body);
    assert!(!reply.headers.contains_key("set-cookie"));
}

#[tokio::test]
async fn signing_in_takes_both_steps() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let old = site.sign_in(ANA, PASSWORD).await.cookie();
    let state = site.call(Method::GET, STEP, &session, None).await.body;
    assert_eq!(state, json!({ "enabled": false, "recoveryCodesLeft": 0 }));
    let (app, codes) = turn_on(&site, &session).await;
    let state = site.call(Method::GET, STEP, &session, None).await.body;
    assert_eq!(state, json!({ "enabled": true, "recoveryCodesLeft": 10 }));

    // Sessions that started without it are gone.
    assert_eq!(site.status(&session).await, StatusCode::OK);
    assert_eq!(site.status(&old).await, StatusCode::UNAUTHORIZED);

    let reply = site.sign_in(ANA, PASSWORD).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    refused(&reply, "SECOND_STEP_NEEDED");
    // A wrong password says nothing about the second step.
    refused(&site.sign_in(ANA, OTHER).await, "WRONG_CREDENTIALS");
    let code = app_code(&site, &app);
    refused(&sign_in(&site, OTHER, &code).await, "WRONG_CREDENTIALS");
    for wrong in ["", "000000x", "aaaa-bbbb-cccc-dddd"] {
        refused(&sign_in(&site, PASSWORD, wrong).await, "WRONG_CODE");
        site.clock.advance(Duration::hours(2));
    }

    let code = app_code(&site, &app);
    let reply = sign_in(&site, PASSWORD, &code).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(site.status(&reply.cookie()).await, StatusCode::OK);
    // The same code again, by someone who saw it.
    refused(&sign_in(&site, PASSWORD, &code).await, "WRONG_CODE");
    site.clock.advance(Duration::seconds(30));
    let reply = sign_in(&site, PASSWORD, &app_code(&site, &app)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);

    // Someone else's code is worth nothing.
    site.mail().await;
    let ben = site.member("ben@example.test").await;
    let (_, bens) = turn_on(&site, &ben).await;
    refused(&sign_in(&site, PASSWORD, &bens[0]).await, "WRONG_CODE");
    // A recovery code, however it is typed, works once.
    let typed = codes[3].to_uppercase().replace('-', " ");
    let reply = sign_in(&site, PASSWORD, &typed).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    refused(&sign_in(&site, PASSWORD, &codes[3]).await, "WRONG_CODE");
    let state = site.call(Method::GET, STEP, &reply.cookie(), None).await;
    assert_eq!(state.body["recoveryCodesLeft"], 9);
    site.close().await;
}

/// Reading someone's email must not be enough.
#[tokio::test]
async fn no_link_gets_past_the_second_step() {
    let site = Site::open().await;
    site.register(ANA, PASSWORD).await;
    let verify = site.link("confirm-email").await;
    // Recovery confirms the address too, so this link is still unused.
    site.post("password-resets", json!({ "email": ANA })).await;
    let reset = site.link("reset-password").await;
    let body = json!({ "token": reset, "password": PASSWORD });
    site.post("password-resets/confirm", body).await;
    let session = site.sign_in(ANA, PASSWORD).await.cookie();
    let (app, _) = turn_on(&site, &session).await;
    site.mail().await;

    let body = json!({ "token": verify, "password": PASSWORD });
    let reply = site.post("email-verifications/confirm", body).await;
    refused(&reply, "SECOND_STEP_NEEDED");

    // A new password by email leaves the second step as it was.
    site.post("password-resets", json!({ "email": ANA })).await;
    let reset = site.link("reset-password").await;
    let body = json!({ "token": reset, "password": OTHER });
    let reply = site.post("password-resets/confirm", body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert!(!reply.headers.contains_key("set-cookie"));
    refused(&site.sign_in(ANA, OTHER).await, "SECOND_STEP_NEEDED");
    let reply = sign_in(&site, OTHER, &app_code(&site, &app)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    site.close().await;
}

/// Of several requests with one code at the same moment, one gets in.
#[tokio::test]
async fn a_code_works_once_even_at_the_same_moment() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let (app, codes) = turn_on(&site, &session).await;
    for code in [app_code(&site, &app), codes[0].clone()] {
        let mut open = Vec::new();
        for _ in 0..4 {
            open.push(site.database.pool.acquire().await.unwrap());
        }
        drop(open);
        let try_it = || sign_in(&site, PASSWORD, &code);
        let replies = tokio::join!(try_it(), try_it(), try_it(), try_it());
        let mut results = [replies.0, replies.1, replies.2, replies.3].map(|r| r.status.as_u16());
        results.sort_unstable();
        assert_eq!(results, [204, 422, 422, 422], "{code}");
        // The wrong ones of one round must not slow the next one down.
        site.clock.advance(Duration::days(1));
    }
    site.close().await;
}

#[tokio::test]
async fn guessing_codes_gets_slower() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let (app, _) = turn_on(&site, &session).await;
    // From many addresses, so that only the count for the account matters.
    let guess = |n: u32, code: String| {
        let address: &'static str = format!("203.0.113.{n}").leak();
        let body = json!({ "email": ANA, "password": PASSWORD, "code": code });
        site.call_from(address, Method::POST, "sessions", "", Some(body))
    };
    for n in 0..5 {
        refused(&guess(n, "not-a-code".to_owned()).await, "WRONG_CODE");
    }
    let reply = guess(6, app_code(&site, &app)).await;
    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(reply.headers["retry-after"], "30");
    // Inside a session the same count holds.
    let body = json!({ "password": PASSWORD, "code": app_code(&site, &app) });
    refused(&confirm(&site, &session, body).await, "TOO_MANY_ATTEMPTS");

    site.clock.advance(Duration::seconds(30));
    let reply = guess(7, app_code(&site, &app)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    site.close().await;
}

/// Starting is not finishing: until a code is given nothing changes.
#[tokio::test]
async fn an_unfinished_setup_changes_nothing() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let reply = enable(&site, &session, "123456").await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);

    let first = prepare(&site, &session).await;
    assert_eq!(
        site.sign_in(ANA, PASSWORD).await.status,
        StatusCode::NO_CONTENT
    );
    let state = site.call(Method::GET, STEP, &session, None).await.body;
    assert_eq!(state["enabled"], false);
    for (method, path) in [
        (Method::DELETE, STEP),
        (Method::POST, "account/recovery-codes"),
    ] {
        let reply = site.call(method, path, &session, None).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
    }

    // Starting again replaces the secret.
    let second = prepare(&site, &session).await;
    assert_ne!(first, second);
    let reply = enable(&site, &session, &app_code(&site, &first)).await;
    refused(&reply, "WRONG_CODE");
    assert!(site.mail().await.is_empty());
    let reply = enable(&site, &session, &app_code(&site, &second)).await;
    let codes = codes_in(&reply);
    let different: std::collections::BTreeSet<_> = codes.iter().collect();
    assert_eq!(different.len(), 10);

    // The app in use does not give itself new recovery codes.
    site.clock.advance(Duration::seconds(30));
    let reply = enable(&site, &session, &app_code(&site, &second)).await;
    refused(&reply, "NOT_FOUND");
    site.close().await;
}

/// Moving to a new phone never leaves the account with its password alone.
#[tokio::test]
async fn a_new_app_takes_over_once_it_gives_a_right_code() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let (old, old_codes) = turn_on(&site, &session).await;
    let reply = sign_in(&site, PASSWORD, &app_code(&site, &old)).await;
    let elsewhere = reply.cookie();
    site.mail().await;
    site.clock.advance(Duration::seconds(30));

    // Only prepared: the old app still signs in, and the password alone does not.
    let new = prepare(&site, &session).await;
    refused(&site.sign_in(ANA, PASSWORD).await, "SECOND_STEP_NEEDED");
    refused(
        &sign_in(&site, PASSWORD, &app_code(&site, &new)).await,
        "WRONG_CODE",
    );
    let reply = sign_in(&site, PASSWORD, &app_code(&site, &old)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    site.clock.advance(Duration::seconds(30));
    // The old app cannot confirm the new one, and trying takes nothing away.
    let reply = enable(&site, &session, &app_code(&site, &old)).await;
    refused(&reply, "WRONG_CODE");
    let reply = sign_in(&site, PASSWORD, &app_code(&site, &old)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);

    let codes = codes_in(&enable(&site, &session, &app_code(&site, &new)).await);
    assert!(codes.iter().all(|code| !old_codes.contains(code)));
    assert_eq!(site.status(&elsewhere).await, StatusCode::UNAUTHORIZED);
    assert_eq!(site.status(&session).await, StatusCode::OK);
    site.clock.advance(Duration::seconds(30));
    for code in [&app_code(&site, &old), &old_codes[0]] {
        refused(&sign_in(&site, PASSWORD, code).await, "WRONG_CODE");
    }
    let reply = sign_in(&site, PASSWORD, &app_code(&site, &new)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    assert!(mail[0].contains("Subject: Your authenticator app was replaced\n"));
    site.close().await;
}

/// A session left open is not enough to change how the account is protected.
#[tokio::test]
async fn sensitive_changes_ask_who_you_are() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    site.clock.advance(Duration::minutes(15));
    refused(
        &site.call(Method::POST, STEP, &session, None).await,
        "NOT_CONFIRMED",
    );

    refused(
        &confirm(&site, &session, json!({ "password": OTHER })).await,
        "WRONG_CREDENTIALS",
    );
    let reply = confirm(&site, &session, json!({ "password": PASSWORD })).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    // The value changes, so that a copy of the old one is not trusted with it.
    let renewed = reply.cookie();
    assert_eq!(site.status(&session).await, StatusCode::UNAUTHORIZED);
    assert_eq!(site.status(&renewed).await, StatusCode::OK);
    let (app, old_codes) = turn_on(&site, &renewed).await;

    // The time counts from the confirmation, not from the last request.
    for _ in 0..15 {
        site.clock.advance(Duration::minutes(1));
        assert_eq!(site.status(&renewed).await, StatusCode::OK);
    }
    for (method, path, body) in [
        (Method::POST, STEP, None),
        (
            Method::POST,
            "account/second-step/confirm",
            Some(json!({ "code": "123456" })),
        ),
        (Method::DELETE, STEP, None),
        (Method::POST, "account/recovery-codes", None),
    ] {
        let reply = site.call(method.clone(), path, &renewed, body).await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{method} {path}");
        refused(&reply, "NOT_CONFIRMED");
    }

    // With a second step, the password alone no longer confirms anyone.
    let body = json!({ "password": PASSWORD });
    let reply = confirm(&site, &renewed, body).await;
    refused(&reply, "SECOND_STEP_NEEDED");
    let body = json!({ "password": PASSWORD, "code": app_code(&site, &app) });
    let session = confirm(&site, &renewed, body).await.cookie();

    let path = "account/recovery-codes";
    let new_codes = codes_in(&site.call(Method::POST, path, &session, None).await);
    refused(&sign_in(&site, PASSWORD, &old_codes[0]).await, "WRONG_CODE");
    let reply = sign_in(&site, PASSWORD, &new_codes[0]).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);

    let reply = site.call(Method::DELETE, STEP, &session, None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let reply = site.sign_in(ANA, PASSWORD).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(site.rows_of(ANA, "recovery_codes").await, 0);

    // Guessing the password inside a session is slowed down too.
    for _ in 0..5 {
        let reply = confirm(&site, &session, json!({ "password": OTHER })).await;
        refused(&reply, "WRONG_CREDENTIALS");
    }
    let reply = confirm(&site, &session, json!({ "password": PASSWORD })).await;
    refused(&reply, "TOO_MANY_ATTEMPTS");
    site.close().await;
}

#[tokio::test]
async fn changing_the_password_takes_the_old_one_and_ends_other_sessions() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let elsewhere = site.sign_in(ANA, PASSWORD).await.cookie();
    site.post("password-resets", json!({ "email": ANA })).await;
    let reset = site.link("reset-password").await;
    let change = |session: String, current: &str, new: &str, code: Option<String>| {
        let mut body = json!({ "currentPassword": current, "newPassword": new });
        if let Some(code) = code {
            body["code"] = code.into();
        }
        let site = &site;
        async move {
            let path = "account/password";
            site.call(Method::PUT, path, &session, Some(body)).await
        }
    };

    let reply = change(session.clone(), PASSWORD, "seven c", None).await;
    assert_eq!(
        reply.body["errors"],
        json!([{ "field": "newPassword", "code": "TOO_SHORT" }])
    );
    let reply = change(session.clone(), OTHER, "another long one", None).await;
    refused(&reply, "WRONG_CREDENTIALS");
    assert_eq!(site.status(&elsewhere).await, StatusCode::OK);

    let reply = change(session.clone(), PASSWORD, OTHER, None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let renewed = reply.cookie();
    assert_eq!(site.status(&renewed).await, StatusCode::OK);
    for ended in [&session, &elsewhere] {
        assert_eq!(site.status(ended).await, StatusCode::UNAUTHORIZED);
    }
    refused(&site.sign_in(ANA, PASSWORD).await, "WRONG_CREDENTIALS");
    let reply = site.sign_in(ANA, OTHER).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    // A link asked for before would undo it.
    let body = json!({ "token": reset, "password": PASSWORD });
    let reply = site.post("password-resets/confirm", body).await;
    refused(&reply, "LINK_NOT_VALID");
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1);
    assert!(mail[0].contains("password was changed"), "{}", mail[0]);

    // With a second step, it takes a code as well.
    let (app, _) = turn_on(&site, &renewed).await;
    let reply = change(renewed.clone(), OTHER, PASSWORD, None).await;
    refused(&reply, "SECOND_STEP_NEEDED");
    let code = app_code(&site, &app);
    let reply = change(renewed, OTHER, PASSWORD, Some(code)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    site.close().await;
}

/// A password-only sign-in under way while the second step is turned on must not
/// leave a session behind.
#[tokio::test]
async fn a_sign_in_cannot_slip_past_turning_it_on() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let app = prepare(&site, &session).await;
    let code = app_code(&site, &app);

    // What a sign-in does: hold the account, find no second step, add a session.
    let user = site.user_id(ANA).await;
    let mut tx = UserTx::begin(&site.database.pool, user).await.unwrap();
    sqlx::raw_sql("SELECT id FROM users FOR UPDATE")
        .execute(tx.connection())
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO sessions (id, user_id, secret_hash, created_at, last_used_at,
                               confirmed_at, expires_at, persistent)
         VALUES (gen_random_uuid(), $1, sha256('x'), now(), now(), now(),
                 now() + interval '1 day', false)",
    )
    .bind(user.0)
    .execute(tx.connection())
    .await
    .unwrap();
    let (enabled, ()) = tokio::join!(enable(&site, &session, &code), async {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        tx.commit().await.unwrap();
    });
    assert_eq!(enabled.status, StatusCode::OK);
    assert_eq!(site.rows_of(ANA, "sessions").await, 1);
    site.close().await;
}

/// The owner learns of each change by one email, which gives nothing away.
#[tokio::test]
async fn each_change_is_told_once() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let (_, codes) = turn_on(&site, &session).await;
    let told = |subject: &'static str| {
        let site = &site;
        async move {
            let mail = site.mail().await;
            assert_eq!(mail.len(), 1, "{mail:#?}");
            let start = format!("To: {ANA}\nSubject: {subject}\n");
            assert!(mail[0].starts_with(&start), "{}", mail[0]);
            assert!(mail[0].contains("If it was not you"));
            assert!(!mail[0].contains("192.0.2.1"));
        }
    };
    told("Two-step sign-in is on").await;
    sign_in(&site, PASSWORD, &codes[0]).await;
    told("A recovery code was used").await;
    let path = "account/recovery-codes";
    site.call(Method::POST, path, &session, None).await;
    told("You have new recovery codes").await;
    site.call(Method::DELETE, STEP, &session, None).await;
    told("Two-step sign-in is off").await;

    let user = site.user_id(ANA).await;
    let mut tx = UserTx::begin(&site.database.pool, user).await.unwrap();
    let events: Vec<(String, String)> =
        sqlx::query_as("SELECT action, changes::text FROM account_events ORDER BY id")
            .fetch_all(tx.connection())
            .await
            .unwrap();
    let actions: Vec<_> = events.iter().map(|(action, _)| action.as_str()).collect();
    assert_eq!(
        actions[3..],
        [
            "second_step.enabled",
            "recovery_code.used",
            "session.started",
            "recovery_codes.replaced",
            "second_step.disabled"
        ]
    );
    assert!(events.iter().all(|(_, changes)| changes == "{}"));
    drop(tx);
    site.close().await;
}

/// Signing in moves a password to today's settings and a secret to today's key.
#[tokio::test]
async fn old_settings_and_keys_are_replaced_by_use() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let (app, _) = turn_on(&site, &session).await;
    let weak = Params::new(8 * 1024, 1, 1, None).unwrap();
    let weak = Argon2::new(Algorithm::Argon2id, Version::V0x13, weak);
    let weak: phc::PasswordHash = weak.hash_password(PASSWORD.as_bytes()).unwrap();
    site.database
        .as_admin(format!("UPDATE user_passwords SET hash = '{weak}'"))
        .await;

    let user = site.user_id(ANA).await;
    let stored = || async {
        let mut tx = UserTx::begin(&site.database.pool, user).await.unwrap();
        sqlx::query_as::<_, (String, String)>(
            "SELECT p.hash, f.key_id FROM user_passwords p JOIN user_factors f USING (user_id)",
        )
        .fetch_one(tx.connection())
        .await
        .unwrap()
    };
    let (_, old_key) = stored().await;

    let accounts = |keys: &[u8]| {
        let pool = site.database.pool.clone();
        let keys: Vec<_> = keys
            .iter()
            .map(|byte| SecretBox::new(Box::new([*byte; 32])))
            .collect();
        Accounts::new(
            pool.clone(),
            site.clock.clone(),
            Arc::new(TimeOrderedIds::new(SystemClock)),
            Limiter::new(pool, &[7; 32]),
            Keys::new(&keys).unwrap(),
            PasskeySite::new(crate::common::WEB_ORIGIN).unwrap(),
        )
        .unwrap()
    };
    let caller = Caller {
        address: "192.0.2.9".to_owned(),
        device: Device::default(),
        previous: None,
        known_device: None,
        request_id: None,
    };
    let enter = |accounts: Accounts| {
        let code = app_code(&site, &app).into();
        let caller = &caller;
        async move {
            let password = PASSWORD.into();
            accounts
                .sign_in(caller, ANA, &password, Some(&code), false)
                .await
        }
    };
    enter(accounts(&[8, 9])).await.unwrap();
    let (hash, new_key) = stored().await;
    assert!(
        hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
        "{hash}"
    );
    assert_ne!(old_key, new_key);

    // The old key is needed no more, and without the new one nothing opens.
    site.clock.advance(Duration::seconds(30));
    enter(accounts(&[8])).await.unwrap();
    site.clock.advance(Duration::seconds(30));
    assert!(enter(accounts(&[9])).await.is_err());
    site.close().await;
}
