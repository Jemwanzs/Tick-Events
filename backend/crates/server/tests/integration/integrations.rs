//! The integration registry and its credentials (P04-M4 part 2, D-296), through HTTP
//! and past it, against real PostgreSQL: no answer, record or readable column contains
//! a credential; new credentials wait for a second person; revoking applies at once;
//! and only staff who configure integrations reach the register.

use std::str::FromStr;

use axum::http::{Method, StatusCode};
use secrecy::{ExposeSecret, SecretBox};
use serde_json::{Value, json};
use sqlx::{Connection, PgConnection, postgres::PgConnectOptions};
use tickevents_accounts::{Keys, Sealed};
use tickevents_core::id::TenantId;
use tickevents_tenancy::{StaffTx, TenantTx};
use uuid::Uuid;

use crate::{
    accounts::{Reply, Site},
    approvals::colleague,
    common::TEST_KEY,
    staff::{OWNER, get, owner, refusal},
    workspaces::{create, someone},
};

const REASON: &str = "Preparing card payments";
/// What is typed as a secret. No answer or readable record may contain it. Not shaped
/// like any provider's key, so that secret scanning does not take it for one.
const SECRET: &str = "typed-secret-never-shown-anywhere";
const PUBLIC: &str = "typed-public-value";

async fn post(site: &Site, session: &str, path: &str, body: Value) -> Reply {
    site.call(Method::POST, path, session, Some(body)).await
}

async fn register(site: &Site, session: &str, environment: &str) -> Reply {
    let body = json!({
        "provider": "Paystack",
        "category": "payments",
        "environment": environment,
        "settings": { "markets": ["KE", "GH"], "currencies": ["KES", "GHS"], "note": null },
        "reason": REASON,
    });
    post(site, session, "staff/integrations", body).await
}

async fn profile(site: &Site, session: &str, id: &str) -> Value {
    let reply = get(site, &format!("staff/integrations/{id}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn version(site: &Site, session: &str, id: &str) -> Value {
    profile(site, session, id).await["integration"]["version"].clone()
}

async fn propose(site: &Site, session: &str, id: &str, secret: &str) -> Reply {
    let body = json!({
        "fields": [
            { "name": "secretKey", "value": secret },
            { "name": "publicKey", "value": PUBLIC },
        ],
        "version": version(site, session, id).await,
        "reason": REASON,
    });
    post(
        site,
        session,
        &format!("staff/integrations/{id}/credentials"),
        body,
    )
    .await
}

async fn decide(site: &Site, session: &str, request: &str, step: &str) -> Reply {
    let path = format!("staff/approvals/{request}/{step}");
    let body = match step {
        "carry-out" => None,
        "reject" => Some(json!({ "note": "Not this account" })),
        _ => Some(json!({})),
    };
    site.call(Method::POST, &path, session, body).await
}

async fn history(site: &Site, session: &str, id: &str) -> Value {
    let reply = get(site, &format!("staff/integrations/{id}/history"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

/// What the migration login sees of every table, as text: if a secret were stored in
/// the clear anywhere, it would be in here.
async fn whole_database(site: &Site) -> String {
    let url = site.database.admin_url();
    let options = PgConnectOptions::from_str(url.expose_secret()).unwrap();
    let mut connection = PgConnection::connect_with(&options).await.unwrap();
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT tablename::text FROM pg_tables WHERE schemaname = 'public' ORDER BY 1",
    )
    .fetch_all(&mut connection)
    .await
    .unwrap();
    let mut all = String::new();
    for table in tables {
        let sql = sqlx::AssertSqlSafe(format!(
            "SELECT coalesce(string_agg(t::text, ' '), '') FROM {table} t"
        ));
        let text: String = sqlx::query_scalar(sql)
            .fetch_one(&mut connection)
            .await
            .unwrap();
        all.push_str(&text);
    }
    connection.close().await.unwrap();
    all
}

/// The sealed value of one set of credentials, read as the migration login.
async fn sealed(site: &Site, credential: Uuid) -> Option<Sealed> {
    let url = site.database.admin_url();
    let options = PgConnectOptions::from_str(url.expose_secret()).unwrap();
    let mut connection = PgConnection::connect_with(&options).await.unwrap();
    let row: (Option<String>, Option<Vec<u8>>) =
        sqlx::query_as("SELECT key_id, sealed FROM integration_credentials WHERE id = $1")
            .bind(credential)
            .fetch_one(&mut connection)
            .await
            .unwrap();
    connection.close().await.unwrap();
    match row {
        (Some(key_id), Some(bytes)) => Some(Sealed { key_id, bytes }),
        _ => None,
    }
}

fn opened(sealed: &Sealed, credential: Uuid, integration: Uuid) -> Value {
    let keys = Keys::new(&[SecretBox::new(Box::new(TEST_KEY))]).unwrap();
    let context = [credential.as_bytes().as_slice(), integration.as_bytes()].concat();
    serde_json::from_slice(&keys.open(&context, sealed).unwrap()).unwrap()
}

#[tokio::test]
async fn an_entry_is_registered_without_credentials_and_claims_nothing() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;

    let reply = register(&site, &session, "sandbox").await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let id = reply.body["id"].as_str().unwrap().to_owned();
    // The same provider for another environment is another entry, with its own
    // credentials; the same one twice is refused, whatever the case.
    let reply = register(&site, &session, "production").await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let body = json!({
        "provider": "PAYSTACK", "category": "payments", "environment": "sandbox",
        "settings": { "markets": [], "currencies": [], "note": null }, "reason": REASON,
    });
    let reply = post(&site, &session, "staff/integrations", body).await;
    assert_eq!(
        reply.body["errors"][0]["code"], "ALREADY_EXISTS",
        "{}",
        reply.body
    );
    let body = json!({
        "provider": "", "category": "fax", "environment": "live",
        "settings": { "markets": ["XX"], "currencies": ["ABC"], "note": null },
    });
    let reply = post(&site, &session, "staff/integrations", body).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    let mut fields: Vec<&str> = reply.body["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["field"].as_str().unwrap())
        .collect();
    fields.sort_unstable();
    assert_eq!(
        fields,
        [
            "category",
            "currencies",
            "environment",
            "markets",
            "provider",
            "reason"
        ]
    );

    let listed = get(&site, "staff/integrations", &session).await;
    assert_eq!(listed.status, StatusCode::OK, "{}", listed.body);
    let items = listed.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|item| item["status"] == "available"));
    assert_eq!(items[0]["settings"]["markets"], json!(["GH", "KE"]));
    assert_eq!(listed.body["categories"].as_array().unwrap().len(), 11);
    assert_eq!(
        listed.body["environments"],
        json!(["sandbox", "production"])
    );

    let seen = profile(&site, &session, &id).await;
    assert!(seen.get("credential").is_none(), "{seen}");
    assert!(seen.get("waiting").is_none(), "{seen}");
    let record = &history(&site, &session, &id).await["items"][0];
    assert_eq!(record["action"], "integration.registered");
    assert_eq!(record["targetName"], "Paystack");

    // Details change at once; disabling and enabling too.
    let body = json!({
        "settings": { "markets": ["KE"], "currencies": ["KES"], "note": "Kenya first" },
        "version": version(&site, &session, &id).await, "reason": REASON,
    });
    let reply = site
        .call(
            Method::PUT,
            &format!("staff/integrations/{id}"),
            &session,
            Some(body.clone()),
        )
        .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let stale = site
        .call(
            Method::PUT,
            &format!("staff/integrations/{id}"),
            &session,
            Some(body),
        )
        .await;
    assert_eq!(refusal(&stale), (409, "STALE_VERSION"));
    let path = format!("staff/integrations/{id}/state");
    let body = json!({ "disabled": true, "version": version(&site, &session, &id).await, "reason": REASON });
    let reply = post(&site, &session, &path, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let seen = profile(&site, &session, &id).await;
    assert_eq!(seen["integration"]["status"], "disabled");
    assert_eq!(seen["integration"]["settings"]["note"], "Kenya first");
    assert_eq!(seen["integration"]["version"], 3);
    let record = &history(&site, &session, &id).await["items"][0];
    assert_eq!(record["action"], "integration.disabled");
    site.close().await;
}

#[tokio::test]
async fn credentials_wait_for_a_second_person_and_never_come_back() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (admin, _) = colleague(&site, "admin@example.test", &["super_administrator"]).await;
    let reply = register(&site, &session, "sandbox").await;
    let id = reply.body["id"].as_str().unwrap().to_owned();

    // Each value checked, and none of them repeated in the refusal.
    let body = json!({
        "fields": [
            { "name": "secret key", "value": SECRET },
            { "name": "publicKey", "value": "  " },
        ],
        "version": version(&site, &session, &id).await,
        "reason": REASON,
    });
    let path = format!("staff/integrations/{id}/credentials");
    let reply = post(&site, &session, &path, body).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!reply.body.to_string().contains(SECRET), "{}", reply.body);
    let reply = post(
        &site,
        &session,
        &path,
        json!({ "fields": [{ "name": "a", "value": SECRET, "extra": 1 }], "version": 1 }),
    )
    .await;
    assert_eq!(refusal(&reply), (400, "MALFORMED"));
    assert!(!reply.body.to_string().contains(SECRET), "{}", reply.body);

    let reply = propose(&site, &session, &id, SECRET).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["outcome"], "requested", "{}", reply.body);
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    let twice = propose(&site, &session, &id, SECRET).await;
    assert_eq!(refusal(&twice), (409, "REQUEST_OPEN"));

    // Waiting: named by its fields, and not in use.
    let seen = profile(&site, &session, &id).await;
    assert_eq!(seen["integration"]["status"], "available");
    assert_eq!(seen["waiting"]["fields"], json!(["publicKey", "secretKey"]));
    assert_eq!(seen["requestId"], request.as_str());
    let asked = get(&site, &format!("staff/approvals/{request}"), &admin).await;
    assert_eq!(asked.body["kind"], "integration.credentials");
    assert_eq!(
        asked.body["change"]["fields"],
        json!(["publicKey", "secretKey"])
    );
    assert_eq!(asked.body["change"]["replaces"], Value::Null);
    let credential: Uuid = asked.body["change"]["credential"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();

    // Sealed as it arrived, bound to its row, and only for this row.
    let stored = sealed(&site, credential).await.unwrap();
    assert!(
        !stored
            .bytes
            .windows(SECRET.len())
            .any(|w| w == SECRET.as_bytes())
    );
    let integration: Uuid = id.parse().unwrap();
    let values = opened(&stored, credential, integration);
    assert_eq!(values, json!({ "publicKey": PUBLIC, "secretKey": SECRET }));
    let keys = Keys::new(&[SecretBox::new(Box::new(TEST_KEY))]).unwrap();
    let elsewhere = [integration.as_bytes().as_slice(), credential.as_bytes()].concat();
    assert!(keys.open(&elsewhere, &stored).is_err());

    let reply = decide(&site, &admin, &request, "approve").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let reply = decide(&site, &session, &request, "carry-out").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["status"], "carried_out");
    let seen = profile(&site, &session, &id).await;
    assert_eq!(seen["integration"]["status"], "configured");
    assert_eq!(
        seen["credential"]["fields"],
        json!(["publicKey", "secretKey"])
    );
    assert_eq!(seen["credential"]["id"], credential.to_string());
    assert!(seen.get("waiting").is_none(), "{seen}");
    let record = &history(&site, &session, &id).await["items"][0];
    assert_eq!(record["action"], "integration.credentials_set");
    assert_eq!(record["changes"]["approval"], request.as_str());

    // New credentials replace the old, whose value is erased once they are in use.
    let reply = propose(&site, &session, &id, "second-typed-secret").await;
    let second = reply.body["requestId"].as_str().unwrap().to_owned();
    let asked = get(&site, &format!("staff/approvals/{second}"), &admin).await;
    assert_eq!(asked.body["change"]["replaces"], credential.to_string());
    decide(&site, &admin, &second, "approve").await;
    let reply = decide(&site, &session, &second, "carry-out").await;
    assert_eq!(reply.body["status"], "carried_out", "{}", reply.body);
    assert!(sealed(&site, credential).await.is_none());

    // Revoking applies at once, and erases the value.
    let replacement: Uuid = profile(&site, &session, &id).await["credential"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let path = format!("staff/integrations/{id}/credentials/revoke");
    let body = json!({ "version": version(&site, &session, &id).await, "reason": "Key leaked in a screenshot" });
    let reply = post(&site, &session, &path, body.clone()).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert!(sealed(&site, replacement).await.is_none());
    let seen = profile(&site, &session, &id).await;
    assert_eq!(seen["integration"]["status"], "available");
    assert!(seen.get("credential").is_none(), "{seen}");
    let body = json!({ "version": version(&site, &session, &id).await, "reason": REASON });
    let reply = post(&site, &session, &path, body).await;
    assert_eq!(reply.body["errors"][0]["code"], "NONE", "{}", reply.body);

    // Nothing anyone can read holds either secret: answers, history, requests, the
    // queue, or any table, as the migration login sees them.
    let mut answers = String::new();
    for path in [
        "staff/integrations".to_owned(),
        format!("staff/integrations/{id}"),
        format!("staff/integrations/{id}/history"),
        "staff/audit".to_owned(),
        "staff/approvals?status=closed".to_owned(),
        format!("staff/approvals/{request}"),
    ] {
        let reply = get(&site, &path, &session).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}: {}", reply.body);
        answers.push_str(&reply.body.to_string());
    }
    let everything = whole_database(&site).await;
    for secret in [SECRET, PUBLIC, "second-typed-secret"] {
        assert!(!answers.contains(secret), "{secret} in an answer");
        assert!(!everything.contains(secret), "{secret} in the database");
    }
    site.close().await;
}

#[tokio::test]
async fn a_value_that_waited_in_vain_is_erased() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (admin, _) = colleague(&site, "admin@example.test", &["super_administrator"]).await;
    let reply = register(&site, &session, "sandbox").await;
    let id = reply.body["id"].as_str().unwrap().to_owned();
    let credential_of =
        |reply: &Reply| -> String { reply.body["requestId"].as_str().unwrap().to_owned() };

    // Refused.
    let reply = propose(&site, &session, &id, SECRET).await;
    let request = credential_of(&reply);
    let asked = get(&site, &format!("staff/approvals/{request}"), &admin).await;
    let first: Uuid = asked.body["change"]["credential"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let reply = decide(&site, &admin, &request, "reject").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(sealed(&site, first).await.is_none());
    assert!(profile(&site, &session, &id).await.get("waiting").is_none());

    // Taken back.
    let reply = propose(&site, &session, &id, SECRET).await;
    let request = credential_of(&reply);
    let asked = get(&site, &format!("staff/approvals/{request}"), &admin).await;
    let second: Uuid = asked.body["change"]["credential"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    decide(&site, &session, &request, "cancel").await;
    assert!(sealed(&site, second).await.is_none());

    // Approved, but what it replaces was revoked first: it fails, and its value goes.
    let reply = propose(&site, &session, &id, SECRET).await;
    let request = credential_of(&reply);
    decide(&site, &admin, &request, "approve").await;
    decide(&site, &session, &request, "carry-out").await;
    let reply = propose(&site, &session, &id, "second-typed-secret").await;
    let request = credential_of(&reply);
    let asked = get(&site, &format!("staff/approvals/{request}"), &admin).await;
    let third: Uuid = asked.body["change"]["credential"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    decide(&site, &admin, &request, "approve").await;
    let path = format!("staff/integrations/{id}/credentials/revoke");
    let body = json!({ "version": version(&site, &session, &id).await, "reason": "Compromised" });
    let reply = post(&site, &session, &path, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let reply = decide(&site, &session, &request, "carry-out").await;
    assert_eq!(refusal(&reply), (409, "TARGET_CHANGED"));
    assert!(sealed(&site, third).await.is_none());
    let seen = profile(&site, &session, &id).await;
    assert_eq!(seen["integration"]["status"], "available");
    assert!(seen.get("waiting").is_none(), "{seen}");
    site.close().await;
}

#[tokio::test]
async fn only_staff_who_configure_integrations_reach_them() {
    let site = Site::open().await;
    // First, because it reads the only message sent so far.
    let amara = someone(&site, "amara@harbour.test").await;
    let (session, _) = owner(&site).await;
    let reply = register(&site, &session, "sandbox").await;
    let id = reply.body["id"].as_str().unwrap().to_owned();
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let (operations, _) = colleague(&site, "ops@example.test", &["operations_administrator"]).await;
    let reply = propose(&site, &session, &id, SECRET).await;
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    for staff in [&support, &operations] {
        for path in [
            "staff/integrations".to_owned(),
            format!("staff/integrations/{id}"),
            format!("staff/integrations/{id}/history"),
        ] {
            let reply = get(&site, &path, staff).await;
            assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{path}");
        }
        // Neither may see the request, let alone decide on it.
        let reply = decide(&site, staff, &request, "approve").await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
        let body =
            json!({ "fields": [{ "name": "k", "value": SECRET }], "version": 1, "reason": REASON });
        let reply = post(
            &site,
            staff,
            &format!("staff/integrations/{id}/credentials"),
            body,
        )
        .await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    }

    // Someone outside the staff learns nothing, and a workspace sees no row.
    for path in [
        "staff/integrations".to_owned(),
        format!("staff/integrations/{id}"),
    ] {
        let reply = get(&site, &path, &amara.session).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    let body =
        json!({ "fields": [{ "name": "k", "value": SECRET }], "version": 1, "reason": REASON });
    let reply = post(
        &site,
        &amara.session,
        &format!("staff/integrations/{id}/credentials"),
        body,
    )
    .await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    let missing = get(
        &site,
        &format!("staff/integrations/{}", Uuid::now_v7()),
        &session,
    )
    .await;
    assert_eq!(refusal(&missing), (404, "NOT_FOUND"));

    let harbour: Uuid = create(&site, &amara, "Harbour Events")
        .await
        .parse()
        .unwrap();
    let amara_id = site.user_id("amara@harbour.test").await;
    let mut inside = TenantTx::begin(&site.database.pool, amara_id, TenantId(harbour))
        .await
        .unwrap();
    for table in ["integrations", "integration_credentials"] {
        let sql = sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}"));
        let seen: i64 = sqlx::query_scalar(sql)
            .fetch_one(inside.connection())
            .await
            .unwrap();
        assert_eq!(seen, 0, "{table}");
    }
    drop(inside);
    site.close().await;
}

#[tokio::test]
async fn the_application_login_can_seal_and_erase_a_value_but_never_read_one() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let reply = register(&site, &session, "sandbox").await;
    let id = reply.body["id"].as_str().unwrap().to_owned();
    propose(&site, &session, &id, SECRET).await;
    let staff_id = site.user_id(OWNER).await;

    for column in ["sealed", "key_id", "*"] {
        let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
        let sql = sqlx::AssertSqlSafe(format!("SELECT {column} FROM integration_credentials"));
        let error = sqlx::query(sql)
            .fetch_all(staff.connection())
            .await
            .unwrap_err();
        let code = error.as_database_error().and_then(|e| e.code());
        assert_eq!(code.as_deref(), Some("42501"), "{column}");
    }
    // Nor can a value be in use, or waiting, without being sealed, or kept after.
    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    let error = sqlx::query("UPDATE integration_credentials SET sealed = NULL")
        .execute(staff.connection())
        .await
        .unwrap_err();
    let code = error.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("23514"));
    drop(staff);
    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    let error = sqlx::query("UPDATE integration_credentials SET state = 'revoked'")
        .execute(staff.connection())
        .await
        .unwrap_err();
    let code = error.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("23514"));
    drop(staff);
    site.close().await;
}
