//! What reaches the logs (S-9). A program of its own, because capturing logs
//! affects every test in the same process.

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "integration/common.rs"]
#[allow(dead_code)]
mod common;

use std::{
    io,
    sync::{Arc, Mutex},
};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::json;
use sqlx::PgPool;
use tickevents_accounts::notice;
use tickevents_core::{clock::ManualClock, id::UserId};
use tickevents_email::{Delivery, Mailer};
use tickevents_jobs::{NewJob, enqueue};
use tickevents_server::{config::Environment, worker};
use tickevents_tenancy::UserTx;
use time::{OffsetDateTime, macros::datetime};
use tower::ServiceExt;
use uuid::Uuid;

use common::{TestDatabase, WEB_ORIGIN};

const START: OffsetDateTime = datetime!(2027-02-20 06:00 UTC);

/// Collects what would be logged.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

async fn add_notice(pool: &PgPool) -> Uuid {
    let id = Uuid::now_v7();
    let mut tx = UserTx::begin(pool, UserId(Uuid::from_u128(0xa)))
        .await
        .unwrap();
    let job = NewJob {
        id,
        kind: notice::KIND,
        payload: serde_json::to_value(notice::Notice::AccountExists).unwrap(),
        run_at: START,
        request_id: None,
    };
    enqueue(tx.connection(), job).await.unwrap();
    tx.commit().await.unwrap();
    id
}

/// S-9 for email: the message arrives, and no address reaches the logs.
#[tokio::test]
async fn a_notice_reaches_its_person_and_leaves_no_address_in_the_logs() {
    let database = TestDatabase::migrated().await;
    database
        .as_admin(
            "INSERT INTO users (id, first_name, email)
             VALUES ('00000000-0000-0000-0000-00000000000a', 'Ana', 'ana@example.test')",
        )
        .await;
    let log = Log::default();
    let writer = log.clone();
    // Everything, including what libraries log. Spawned tasks share this thread.
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let folder = std::env::temp_dir().join(format!("tickevents-mail-{}", Uuid::now_v7()));
    let mailer = Mailer::new(Delivery::Folder(folder.clone())).unwrap();
    let clock = Arc::new(ManualClock::new(START));
    let work = worker::jobs(
        database.pool.clone(),
        clock.clone(),
        mailer,
        WEB_ORIGIN.parse().unwrap(),
    );
    let id = add_notice(&database.pool).await;
    assert!(work.run_next().await.unwrap());

    let file = folder.join(format!("{id}.txt"));
    let message = std::fs::read_to_string(&file).unwrap();
    assert!(
        message.starts_with("To: ana@example.test\nSubject: You already have"),
        "{message}"
    );
    std::fs::remove_dir_all(&folder).unwrap();

    // A failing one as well: the folder's name is taken by a file.
    std::fs::write(&folder, "").unwrap();
    add_notice(&database.pool).await;
    assert!(work.run_next().await.unwrap());
    std::fs::remove_file(&folder).unwrap();

    let text = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    assert!(
        text.contains("job done") && text.contains("folder_not_writable"),
        "{text}"
    );
    assert!(!text.contains("example.test"), "{text}");
    database.drop().await;
}

/// S-9 for accounts: every credential is used, rightly and wrongly, and none of
/// them reaches the logs.
#[tokio::test]
async fn credentials_never_reach_the_logs() {
    let database = TestDatabase::migrated().await;
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let clock = Arc::new(ManualClock::new(START));
    let app = database.app_at(Environment::Staging, clock.clone());
    let folder = std::env::temp_dir().join(format!("tickevents-mail-{}", Uuid::now_v7()));
    let mailer = Mailer::new(Delivery::Folder(folder.clone())).unwrap();
    let work = worker::jobs(
        database.pool.clone(),
        clock,
        mailer,
        WEB_ORIGIN.parse().unwrap(),
    );
    let call = |method: &str, path: &str, cookie: &str, body: serde_json::Value| {
        let request = Request::builder()
            .method(method)
            .uri(format!("/api/v1/{path}"))
            .header("origin", WEB_ORIGIN)
            .header("x-real-ip", "192.0.2.77")
            .header("cookie", cookie)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let app = app.clone();
        async move { app.oneshot(request).await.unwrap() }
    };
    let (email, password) = ("ana@example.test", "plum kettle orbit");
    let new =
        json!({ "firstName": "Ana", "lastName": "Banana", "email": email, "password": password });
    call("POST", "registrations", "", new).await;
    assert!(work.run_next().await.unwrap());
    let file = std::fs::read_dir(&folder)
        .unwrap()
        .map(|file| file.unwrap().path())
        .find(|file| file.extension().is_some_and(|kind| kind == "txt"))
        .unwrap();
    let message = std::fs::read_to_string(file).unwrap();
    let token = &message.split_once('#').unwrap().1[..64];
    let confirm = json!({ "token": token, "password": password });
    let reply = call("POST", "email-verifications/confirm", "", confirm).await;
    assert_eq!(reply.status(), StatusCode::NO_CONTENT);
    let cookie = reply.headers()["set-cookie"].to_str().unwrap().to_owned();
    let cookie = cookie.split(';').next().unwrap();
    let device = reply.headers().get_all("set-cookie").iter().nth(1).unwrap();
    let device = device.to_str().unwrap().split(';').next().unwrap();
    let device = device.split_once('=').unwrap().1.to_owned();
    let reply = call("GET", "account", cookie, json!(null)).await;
    assert_eq!(reply.status(), StatusCode::OK);
    let reply = call("POST", "account/second-step", cookie, json!(null)).await;
    let body = reply.into_body().collect().await.unwrap().to_bytes();
    let app_secret: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let app_secret = app_secret["secret"].as_str().unwrap();
    let code = json!({ "code": "424242" });
    call("POST", "account/second-step/confirm", cookie, code).await;
    let moved = json!({ "email": "elsewhere@example.test" });
    let reply = call("POST", "account/email", cookie, moved).await;
    assert_eq!(reply.status(), StatusCode::ACCEPTED);
    assert!(work.run_next().await.unwrap());
    let wrong = json!({ "email": email, "password": "wrong lantern ferry" });
    call("POST", "sessions", cookie, wrong).await;
    let broken = json!({ "email": email, "password": [password] });
    call("POST", "sessions", cookie, broken).await;
    std::fs::remove_dir_all(&folder).unwrap();

    let text = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    assert!(text.contains("request finished"), "{text}");
    let session = cookie.split_once('=').unwrap().1;
    for secret in [
        email,
        password,
        token,
        session,
        &device,
        app_secret,
        "424242",
        "elsewhere@",
        "Banana",
        "wrong lantern ferry",
        "192.0.2.77",
        "$argon2id",
    ] {
        assert!(!text.contains(secret), "{secret} in the logs");
    }
    database.drop().await;
}
