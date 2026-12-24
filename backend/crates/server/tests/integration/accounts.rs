//! Accounts and sessions through HTTP, against real PostgreSQL (S-5 and the abuse
//! tests of SECURITY_TEST_PLAN). Emails go to a folder and are read from there.

use std::{path::PathBuf, sync::Arc, time::Instant};

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tickevents_core::{clock::ManualClock, id::UserId};
use tickevents_email::{Delivery, Mailer};
use tickevents_jobs::Worker;
use tickevents_server::{config::Environment, worker};
use tickevents_tenancy::{LookupTx, UserTx};
use time::{Duration, OffsetDateTime, macros::datetime};
use tower::ServiceExt;
use uuid::Uuid;

use crate::{
    common::{TestDatabase, WEB_ORIGIN},
    second_step,
    tenancy::{code, count},
};

pub const START: OffsetDateTime = datetime!(2027-02-20 06:00 UTC);
const COOKIE: &str = "__Host-tickevents-session";
const DEVICE_COOKIE: &str = "__Host-tickevents-device";
pub const ANA: &str = "ana@example.test";
pub const PASSWORD: &str = "plum kettle orbit";
pub const OTHER: &str = "quiet lantern ferry";

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
}

impl Reply {
    /// The session value the browser would keep.
    pub fn cookie(&self) -> String {
        let cookie = self.headers["set-cookie"].to_str().unwrap();
        let (pair, _) = cookie.split_once(';').unwrap();
        let (name, value) = pair.split_once('=').unwrap();
        assert_eq!(name, COOKIE);
        value.to_owned()
    }

    /// What a caller sees, without what differs on every request.
    fn visible(mut self) -> (StatusCode, Value, Option<String>) {
        if let Some(body) = self.body.as_object_mut() {
            body.remove("requestId");
        }
        let retry = self.headers.get("retry-after");
        let retry = retry.map(|value| value.to_str().unwrap().to_owned());
        (self.status, self.body, retry)
    }
}

pub struct Site {
    pub database: TestDatabase,
    app: Router,
    pub clock: Arc<ManualClock>,
    worker: Worker,
    folder: PathBuf,
}

impl Site {
    pub async fn open() -> Self {
        let database = TestDatabase::migrated().await;
        let clock = Arc::new(ManualClock::new(START));
        let folder = std::env::temp_dir().join(format!("tickevents-mail-{}", Uuid::now_v7()));
        Self {
            app: database.app_at(Environment::Staging, clock.clone()),
            worker: worker::jobs(
                database.pool.clone(),
                clock.clone(),
                Mailer::new(Delivery::Folder(folder.clone())).unwrap(),
                WEB_ORIGIN.parse().unwrap(),
            ),
            database,
            clock,
            folder,
        }
    }

    pub async fn close(self) {
        let _ = std::fs::remove_dir_all(&self.folder);
        self.database.drop().await;
    }

    pub async fn send(&self, request: Request<Body>) -> Reply {
        let (parts, body) = self
            .app
            .clone()
            .oneshot(request)
            .await
            .unwrap()
            .into_parts();
        let bytes = body.collect().await.unwrap().to_bytes();
        Reply {
            status: parts.status,
            headers: parts.headers,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        }
    }

    pub async fn call(
        &self,
        method: Method,
        path: &str,
        session: &str,
        body: Option<Value>,
    ) -> Reply {
        self.call_from("192.0.2.1", method, path, session, body)
            .await
    }

    pub async fn call_from(
        &self,
        address: &str,
        method: Method,
        path: &str,
        session: &str,
        body: Option<Value>,
    ) -> Reply {
        let mut request = Request::builder()
            .method(method)
            .uri(format!("/api/v1/{path}"))
            .header("origin", WEB_ORIGIN)
            .header("x-real-ip", address)
            .header(
                "user-agent",
                "Mozilla/5.0 (Android 15; Mobile) Firefox/145.0",
            );
        // One browser throughout, so that signing in again is nothing new. For
        // others see `devices.rs`.
        let mut cookies = format!("theme=dark; {DEVICE_COOKIE}={}", "d".repeat(64));
        if !session.is_empty() {
            cookies += &format!("; {COOKIE}={session}");
        }
        request = request.header("cookie", cookies);
        let body = match body {
            Some(body) => {
                request = request.header("content-type", "application/json");
                Body::from(body.to_string())
            }
            None => Body::empty(),
        };
        self.send(request.body(body).unwrap()).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Reply {
        self.call(Method::POST, path, "", Some(body)).await
    }

    pub async fn register(&self, email: &str, password: &str) -> Reply {
        let body = json!({ "firstName": "Ana", "email": email, "password": password });
        self.post("registrations", body).await
    }

    pub async fn sign_in(&self, email: &str, password: &str) -> Reply {
        let body = json!({ "email": email, "password": password });
        self.post("sessions", body).await
    }

    /// The account's status for a session value.
    pub async fn status(&self, session: &str) -> StatusCode {
        self.call(Method::GET, "account", session, None)
            .await
            .status
    }

    /// Sends what is waiting and returns it, oldest first.
    pub async fn mail(&self) -> Vec<String> {
        while self.worker.run_next().await.unwrap() {}
        let Ok(files) = std::fs::read_dir(&self.folder) else {
            return Vec::new();
        };
        // Named by job, and those sort by time.
        let mut files: Vec<_> = files
            .map(|file| file.unwrap().path())
            .filter(|file| file.extension().is_some_and(|kind| kind == "txt"))
            .collect();
        files.sort();
        files
            .into_iter()
            .map(|file| {
                let text = std::fs::read_to_string(&file).unwrap();
                std::fs::remove_file(file).unwrap();
                text
            })
            .collect()
    }

    /// The value in the only message waiting, which must link to this page.
    pub async fn link(&self, page: &str) -> String {
        let mail = self.mail().await;
        assert_eq!(mail.len(), 1, "{mail:#?}");
        link_in(&mail[0], page)
    }

    /// An account that can be used, and a session in it.
    pub async fn member(&self, email: &str) -> String {
        assert_eq!(
            self.register(email, PASSWORD).await.status,
            StatusCode::ACCEPTED
        );
        let token = self.link("confirm-email").await;
        let body = json!({ "token": token, "password": PASSWORD });
        let reply = self.post("email-verifications/confirm", body).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT);
        reply.cookie()
    }

    pub async fn user_id(&self, email: &str) -> UserId {
        let mut tx = LookupTx::email(&self.database.pool, email).await.unwrap();
        let id = sqlx::query_scalar("SELECT id FROM users")
            .fetch_one(tx.connection())
            .await
            .unwrap();
        UserId(id)
    }

    pub async fn rows_of(&self, email: &str, table: &str) -> i64 {
        let user = self.user_id(email).await;
        let mut tx = UserTx::begin(&self.database.pool, user).await.unwrap();
        count(tx.connection(), table).await
    }
}

pub fn link_in(message: &str, page: &str) -> String {
    let start = format!("{WEB_ORIGIN}/{page}#");
    let (_, rest) = message.split_once(&start).expect(message);
    rest[..64].to_owned()
}

#[tokio::test]
async fn an_account_works_once_its_address_is_confirmed() {
    let site = Site::open().await;
    let reply = site.register("  Ana@Example.test ", PASSWORD).await;
    assert_eq!(reply.status, StatusCode::ACCEPTED);
    assert!(!reply.headers.contains_key("set-cookie"));
    assert_eq!(
        site.sign_in(ANA, PASSWORD).await.status,
        StatusCode::UNAUTHORIZED
    );

    let token = site.link("confirm-email").await;
    let body = json!({ "token": token, "password": PASSWORD });
    let reply = site.post("email-verifications/confirm", body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let cookie = reply.headers["set-cookie"].to_str().unwrap();
    for part in ["Path=/", "HttpOnly", "SameSite=Strict", "Secure"] {
        assert!(cookie.split("; ").any(|found| found == part), "{part}");
    }
    assert!(!cookie.contains("Domain"), "only this host");
    assert!(!cookie.contains("Max-Age"), "ends with the browser");

    let session = reply.cookie();
    let account = site.call(Method::GET, "account", &session, None).await;
    assert_eq!(account.body["details"], json!({ "firstName": "Ana" }));
    assert_eq!(account.body["email"], "Ana@Example.test");
    assert_eq!(account.body["staff"], json!(false));
    assert_eq!(account.body.as_object().unwrap().len(), 4);

    let reply = site
        .call(Method::DELETE, "sessions/current", &session, None)
        .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert!(
        reply.headers["set-cookie"]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
    assert_eq!(site.status(&session).await, StatusCode::UNAUTHORIZED);

    // Capitals and spaces around the address make no difference.
    let reply = site.sign_in(" ANA@example.TEST", PASSWORD).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(site.status(&reply.cookie()).await, StatusCode::OK);
    let events: Vec<String> = {
        let user = site.user_id(ANA).await;
        let mut tx = UserTx::begin(&site.database.pool, user).await.unwrap();
        sqlx::query_scalar("SELECT action FROM account_events ORDER BY id")
            .fetch_all(tx.connection())
            .await
            .unwrap()
    };
    assert_eq!(
        events,
        [
            "account.registered",
            "email.verified",
            "session.started",
            "session.ended",
            "session.started"
        ]
    );
    site.close().await;
}

/// S-5. Every way to end a session takes effect on the next request.
#[tokio::test]
async fn s_5_ended_sessions_fail_on_the_next_request() {
    let site = Site::open().await;
    let first = site.member(ANA).await;
    let stranger = site.member("ben@example.test").await;
    let mut others = Vec::new();
    for _ in 0..3 {
        others.push(site.sign_in(ANA, PASSWORD).await.cookie());
    }

    let list = site.call(Method::GET, "sessions", &first, None).await.body;
    let items = list["items"].as_array().unwrap();
    assert_eq!(items.len(), 4);
    assert_eq!(
        items.iter().filter(|item| item["current"] == true).count(),
        1
    );
    assert_eq!(items[0]["browser"], "Firefox");
    assert_eq!(items[0]["system"], "Android");
    let mine = items.iter().find(|item| item["current"] == true).unwrap();
    let mine = format!("sessions/{}", mine["id"].as_str().unwrap());

    // Nobody can end, or even find, someone else's.
    for path in [mine.as_str(), "sessions/not-an-id"] {
        let reply = site.call(Method::DELETE, path, &stranger, None).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
    }
    assert_eq!(site.status(&first).await, StatusCode::OK);

    // One, from another device.
    let reply = site.call(Method::DELETE, &mine, &others[0], None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(site.status(&first).await, StatusCode::UNAUTHORIZED);

    // All but this one.
    let reply = site
        .call(Method::DELETE, "sessions/others", &others[0], None)
        .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(site.status(&others[0]).await, StatusCode::OK);
    for ended in &others[1..] {
        assert_eq!(site.status(ended).await, StatusCode::UNAUTHORIZED);
    }
    assert_eq!(site.status(&stranger).await, StatusCode::OK);

    // A disabled account.
    site.database
        .as_admin("UPDATE users SET status = 'disabled' WHERE email = 'ana@example.test'")
        .await;
    assert_eq!(site.status(&others[0]).await, StatusCode::UNAUTHORIZED);
    assert_eq!(
        site.sign_in(ANA, PASSWORD).await.status,
        StatusCode::UNAUTHORIZED
    );
    site.close().await;
}

/// D-130: 12 hours without use, 7 days at most.
#[tokio::test]
async fn sessions_expire() {
    let site = Site::open().await;
    let unused = site.member(ANA).await;
    let used = site.sign_in(ANA, PASSWORD).await.cookie();

    site.clock.advance(Duration::hours(11));
    assert_eq!(site.status(&used).await, StatusCode::OK);
    site.clock.advance(Duration::hours(1));
    assert_eq!(site.status(&unused).await, StatusCode::UNAUTHORIZED);
    assert_eq!(site.status(&used).await, StatusCode::OK);
    let list = site.call(Method::GET, "sessions", &used, None).await.body;
    assert_eq!(list["items"].as_array().unwrap().len(), 1);

    // Use does not extend it past the seventh day.
    for _ in 0..13 {
        site.clock.advance(Duration::hours(11));
        assert_eq!(site.status(&used).await, StatusCode::OK);
    }
    site.clock.advance(Duration::hours(13));
    assert_eq!(site.status(&used).await, StatusCode::UNAUTHORIZED);

    assert_eq!(site.rows_of(ANA, "sessions").await, 2);
    let now = START + Duration::days(8);
    let removed = tickevents_accounts::purge_expired(&site.database.pool, now).await;
    assert_eq!(removed.unwrap(), 2);
    assert_eq!(site.rows_of(ANA, "sessions").await, 0);
    site.close().await;
}

/// A value planted in a browser never becomes a session, and signing in over an
/// old session replaces it.
#[tokio::test]
async fn signing_in_always_gives_a_new_session() {
    let site = Site::open().await;
    let old = site.member(ANA).await;
    let body = json!({ "email": ANA, "password": PASSWORD });

    let planted = "a".repeat(64);
    let reply = site
        .call(Method::POST, "sessions", &planted, Some(body.clone()))
        .await;
    assert_ne!(reply.cookie(), planted);
    assert_eq!(site.status(&planted).await, StatusCode::UNAUTHORIZED);

    let reply = site.call(Method::POST, "sessions", &old, Some(body)).await;
    assert_ne!(reply.cookie(), old);
    assert_eq!(site.status(&old).await, StatusCode::UNAUTHORIZED);
    assert_eq!(site.status(&reply.cookie()).await, StatusCode::OK);

    for value in ["", "x", &"g".repeat(64), &"a".repeat(65)] {
        assert_eq!(site.status(value).await, StatusCode::UNAUTHORIZED);
    }
    site.close().await;
}

/// P03-A5. Every answer is the same with and without an account, and takes at
/// least half a second, which hides the differences in the work behind it.
#[tokio::test]
async fn nothing_shows_whether_an_address_has_an_account() {
    let site = Site::open().await;
    site.member(ANA).await;
    let unconfirmed = "new@example.test";
    site.register(unconfirmed, PASSWORD).await;
    site.mail().await;

    let (unknown, other_unknown) = ("nobody@example.test", "someone@example.test");
    for (path, body) in [
        (
            "registrations",
            json!({ "firstName": "X", "password": OTHER }),
        ),
        ("email-verifications", json!({})),
        ("password-resets", json!({})),
        ("sessions", json!({ "password": OTHER })),
    ] {
        let mut answers = Vec::new();
        for email in [ANA, unconfirmed, unknown] {
            let mut body = body.clone();
            body["email"] = email.into();
            let started = Instant::now();
            let reply = site.post(path, body).await;
            assert!(started.elapsed().as_millis() >= 500, "{path} {email}");
            assert!(!reply.headers.contains_key("set-cookie"));
            answers.push(reply.visible());
        }
        assert_eq!(answers[0], answers[1], "{path}");
        assert_eq!(answers[0], answers[2], "{path}");
    }

    // The right password of an unconfirmed account is no exception. Otherwise
    // registering and then signing in would tell.
    site.register(other_unknown, PASSWORD).await;
    site.register(ANA, OTHER).await;
    let fresh = site.sign_in(other_unknown, PASSWORD).await.visible();
    let taken = site.sign_in(ANA, OTHER).await.visible();
    assert_eq!(fresh, taken);

    // Only the owner learns of it, and the account has not changed.
    let mail = site.mail().await;
    let told = mail
        .iter()
        .filter(|message| message.starts_with("To: ana@example.test\nSubject: You already have"));
    assert_eq!(told.count(), 2);
    assert_eq!(
        site.sign_in(ANA, PASSWORD).await.status,
        StatusCode::NO_CONTENT
    );
    site.close().await;
}

/// Someone registers another person's address and waits for them to confirm it.
#[tokio::test]
async fn a_stranger_cannot_prepare_an_account_for_someone_else() {
    let site = Site::open().await;
    site.register(ANA, "chosen by a stranger").await;
    let strangers_link = site.link("confirm-email").await;

    // The owner opens the message. Their own password does not fit, and nothing
    // is confirmed.
    let confirm = |token: &str, password: &str| {
        let body = json!({ "token": token, "password": password });
        site.post("email-verifications/confirm", body)
    };
    let reply = confirm(&strangers_link, PASSWORD).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    let reply = site.sign_in(ANA, "chosen by a stranger").await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);

    // They register themselves. The stranger's password is gone, whichever of
    // the two links they open.
    site.register(ANA, PASSWORD).await;
    site.mail().await;
    let reply = confirm(&strangers_link, "chosen by a stranger").await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    let reply = confirm(&strangers_link, PASSWORD).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);

    // From now on, registering again changes nothing.
    site.register(ANA, "chosen by a stranger").await;
    let reply = site.sign_in(ANA, "chosen by a stranger").await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    site.close().await;
}

#[tokio::test]
async fn links_work_once_for_their_own_purpose_and_in_time() {
    let site = Site::open().await;
    site.register(ANA, PASSWORD).await;
    let verify = site.link("confirm-email").await;
    let ask = || site.post("password-resets", json!({ "email": ANA }));
    let body = |token: &str, password: &str| json!({ "token": token, "password": password });
    let refused = |reply: Reply| {
        assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(reply.body["code"], "LINK_NOT_VALID");
        assert!(!reply.headers.contains_key("set-cookie"));
    };

    // A link for one thing does not do the other.
    ask().await;
    let reset = site.link("reset-password").await;
    refused(
        site.post("password-resets/confirm", body(&verify, OTHER))
            .await,
    );
    refused(
        site.post("email-verifications/confirm", body(&reset, PASSWORD))
            .await,
    );
    for nonsense in ["", "abc", &"0".repeat(64)] {
        refused(
            site.post("password-resets/confirm", body(nonsense, OTHER))
                .await,
        );
    }

    // A refused password does not use the link up.
    let reply = site
        .post("password-resets/confirm", body(&reset, "1qaz2wsx3edc4rfv"))
        .await;
    assert_eq!(reply.body["errors"][0]["code"], "TOO_COMMON");

    // Too late.
    site.clock.advance(Duration::hours(1));
    refused(
        site.post("password-resets/confirm", body(&reset, OTHER))
            .await,
    );
    site.clock.advance(Duration::hours(23));
    refused(
        site.post("email-verifications/confirm", body(&verify, PASSWORD))
            .await,
    );

    // Of two sent, both work until one is used; at once, only one wins.
    ask().await;
    ask().await;
    let mail = site.mail().await;
    let links: Vec<_> = mail
        .iter()
        .map(|text| link_in(text, "reset-password"))
        .collect();
    assert_ne!(links[0], links[1]);
    // Connections are opened first, or the second request would simply come later.
    let mut open = Vec::new();
    for _ in 0..4 {
        open.push(site.database.pool.acquire().await.unwrap());
    }
    drop(open);
    let use_link = || site.post("password-resets/confirm", body(&links[0], OTHER));
    let replies = tokio::join!(use_link(), use_link(), use_link(), use_link());
    let mut results = [replies.0, replies.1, replies.2, replies.3].map(|r| r.status.as_u16());
    results.sort_unstable();
    assert_eq!(results, [204, 422, 422, 422]);
    refused(
        site.post("password-resets/confirm", body(&links[1], OTHER))
            .await,
    );
    site.close().await;
}

#[tokio::test]
async fn recovery_changes_the_password_and_ends_every_session() {
    let site = Site::open().await;
    let sessions = [
        site.member(ANA).await,
        site.sign_in(ANA, PASSWORD).await.cookie(),
    ];
    site.post("password-resets", json!({ "email": "ANA@example.test" }))
        .await;
    let token = site.link("reset-password").await;
    let body = json!({ "token": token, "password": OTHER });
    let reply = site.post("password-resets/confirm", body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    // It does not sign in, so that a second step will still apply.
    assert!(!reply.headers.contains_key("set-cookie"));

    for session in &sessions {
        assert_eq!(site.status(session).await, StatusCode::UNAUTHORIZED);
    }
    assert_eq!(
        site.sign_in(ANA, PASSWORD).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        site.sign_in(ANA, OTHER).await.status,
        StatusCode::NO_CONTENT
    );
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1);
    assert!(mail[0].contains("password was changed"), "{}", mail[0]);

    // Opening the link proves the address too, for someone who never confirmed it.
    let new = "new@example.test";
    site.register(new, PASSWORD).await;
    site.mail().await;
    site.post("password-resets", json!({ "email": new })).await;
    let token = site.link("reset-password").await;
    let body = json!({ "token": token, "password": OTHER });
    site.post("password-resets/confirm", body).await;
    assert_eq!(
        site.sign_in(new, OTHER).await.status,
        StatusCode::NO_CONTENT
    );
    site.close().await;
}

/// A sign-in with the old password that is under way during a reset must not
/// leave a session behind.
#[tokio::test]
async fn a_sign_in_cannot_outlive_a_reset_it_overlaps() {
    let site = Site::open().await;
    site.member(ANA).await;
    let mut password = PASSWORD.to_owned();
    for round in 0..4 {
        site.post("password-resets", json!({ "email": ANA })).await;
        let token = site.link("reset-password").await;
        let next = format!("plum kettle orbit {round}");
        let body = json!({ "token": token, "password": next });
        let (reset, _, _, _) = tokio::join!(
            site.post("password-resets/confirm", body),
            site.sign_in(ANA, &password),
            site.sign_in(ANA, &password),
            site.sign_in(ANA, &password),
        );
        assert_eq!(reset.status, StatusCode::NO_CONTENT);
        assert_eq!(site.rows_of(ANA, "sessions").await, 0, "round {round}");
        site.mail().await;
        password = next;
        site.clock.advance(Duration::hours(2));
    }
    site.close().await;
}

#[tokio::test]
async fn guessing_gets_slower_without_locking_the_owner_out() {
    let site = Site::open().await;
    site.member(ANA).await;
    let guess = |address: &'static str, email: &str, password: &str| {
        let body = json!({ "email": email, "password": password });
        site.call_from(address, Method::POST, "sessions", "", Some(body))
    };
    for email in [ANA, "nobody@example.test"] {
        for _ in 0..5 {
            let reply = guess("192.0.2.66", email, OTHER).await;
            assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
        }
        // The sixth waits, right or wrong, with or without an account.
        let reply = guess("192.0.2.66", email, PASSWORD).await;
        assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(reply.body["code"], "TOO_MANY_ATTEMPTS");
        assert_eq!(reply.headers["retry-after"], "30");
    }
    // The owner, somewhere else, is not held up.
    let reply = guess("198.51.100.7", ANA, PASSWORD).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    // Nor is the same address for ever.
    site.clock.advance(Duration::seconds(30));
    let reply = guess("192.0.2.66", ANA, PASSWORD).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);

    // Changing address all the time runs into the account's own limit.
    let mut refused = 0;
    for n in 0..25 {
        let address: &'static str = format!("203.0.113.{n}").leak();
        let reply = guess(address, ANA, OTHER).await;
        refused += u32::from(reply.status == StatusCode::TOO_MANY_REQUESTS);
    }
    assert_eq!(refused, 5);
    // Its longest wait is a minute.
    site.clock.advance(Duration::minutes(1));
    let reply = guess("198.51.100.7", ANA, PASSWORD).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    site.close().await;
}

#[tokio::test]
async fn nobody_can_be_flooded_with_email() {
    let site = Site::open().await;
    site.member(ANA).await;
    for path in ["password-resets", "email-verifications", "registrations"] {
        let mut answers = Vec::new();
        for email in [ANA, "nobody@example.test"] {
            let mut body = json!({ "email": email });
            if path == "registrations" {
                body = json!({ "email": email, "firstName": "Ana", "password": PASSWORD });
            }
            for _ in 0..5 {
                site.post(path, body.clone()).await;
            }
            answers.push(site.post(path, body).await.visible());
        }
        assert_eq!(answers[0].0, StatusCode::TOO_MANY_REQUESTS, "{path}");
        assert_eq!(answers[0].1, answers[1].1, "{path}");
    }
    site.close().await;
}

/// Another site's page can send a request with the cookie, but not hide that it
/// is another site.
#[tokio::test]
async fn only_our_own_pages_may_make_changes() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let request = |method: &str, path: &str, origin: Option<&str>| {
        let mut request = Request::builder()
            .method(method)
            .uri(format!("/api/v1/{path}"))
            .header("x-real-ip", "192.0.2.1")
            .header("content-type", "application/json")
            .header("cookie", format!("{COOKIE}={session}"));
        if let Some(origin) = origin {
            request = request.header("origin", origin);
        }
        let body = json!({ "email": ANA, "password": PASSWORD }).to_string();
        request.body(Body::from(body)).unwrap()
    };
    for origin in [
        None,
        Some("null"),
        Some("https://evil.example"),
        Some("https://app.example.test.evil.example"),
        Some("http://app.example.test"),
        // It may read public answers, but not act for anyone.
        Some("https://allowed.example"),
    ] {
        for (method, path) in [("DELETE", "sessions/current"), ("POST", "sessions")] {
            let reply = site.send(request(method, path, origin)).await;
            assert_eq!(reply.status, StatusCode::FORBIDDEN, "{origin:?}");
            assert_eq!(reply.body["code"], "ORIGIN_NOT_ALLOWED");
            assert!(!reply.headers.contains_key("set-cookie"));
        }
    }
    assert_eq!(site.rows_of(ANA, "sessions").await, 1);
    let reply = site.send(request("GET", "account", None)).await;
    assert_eq!(reply.status, StatusCode::OK, "reading changes nothing");
    let reply = site
        .send(request("DELETE", "sessions/current", Some(WEB_ORIGIN)))
        .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    site.close().await;
}

#[tokio::test]
async fn input_is_checked_and_never_repeated() {
    let site = Site::open().await;
    let reply = site
        .post(
            "registrations",
            json!({ "firstName": " \t", "email": "ana", "password": "short" }),
        )
        .await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        reply.body["errors"],
        json!([
            { "field": "firstName", "code": "REQUIRED" },
            { "field": "email", "code": "NOT_VALID" },
            { "field": "password", "code": "TOO_SHORT" },
        ])
    );
    for (body, problem) in [
        (
            json!({ "firstName": "a\u{0}b", "email": ANA, "password": PASSWORD }),
            "NOT_VALID",
        ),
        (
            json!({ "firstName": "x".repeat(201), "email": ANA, "password": PASSWORD }),
            "TOO_LONG",
        ),
        (
            json!({ "firstName": "Ana", "email": "a\u{0}@example.test", "password": PASSWORD }),
            "NOT_VALID",
        ),
        (
            json!({ "firstName": "Ana", "email": "ana.banana@example.test", "password": "ANA.banana@example.test" }),
            "TOO_COMMON",
        ),
    ] {
        let reply = site.post("registrations", body).await;
        assert_eq!(reply.body["errors"][0]["code"], problem);
    }
    // An address that cannot exist is only a wrong one when signing in.
    let reply = site.sign_in("a\u{0}", PASSWORD).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);

    for body in [
        json!({ "email": ANA, "password": "do-not-repeat", "admin": true }),
        json!({ "email": ANA, "password": ["do-not-repeat"] }),
        json!({ "email": ANA }),
        json!("do-not-repeat"),
    ] {
        let reply = site.post("sessions", body).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
        assert_eq!(reply.body["code"], "MALFORMED");
        assert!(!reply.body.to_string().contains("do-not-repeat"));
    }
    site.close().await;
}

/// The database keeps people apart by itself, and holds nothing that signs in.
#[tokio::test]
async fn the_database_gives_up_no_credentials() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let stranger = site.member("ben@example.test").await;
    let (app, codes) = second_step::turn_on(&site, &session).await;
    site.mail().await;
    site.post("password-resets", json!({ "email": ANA })).await;
    let token = site.link("reset-password").await;
    let tables = [
        "users",
        "user_passwords",
        "sessions",
        "email_tokens",
        "user_factors",
        "recovery_codes",
    ];

    // With nobody named, the application sees nothing.
    let mut connection = site.database.pool.acquire().await.unwrap();
    for table in tables {
        assert_eq!(count(&mut connection, table).await, 0, "{table}");
    }
    drop(connection);

    // Each person sees their own rows alone.
    let ben = site.user_id("ben@example.test").await;
    let mut tx = UserTx::begin(&site.database.pool, ben).await.unwrap();
    for (table, rows) in tables.into_iter().zip([1, 1, 1, 0, 0, 0]) {
        assert_eq!(count(tx.connection(), table).await, rows, "{table}");
    }
    let ana = site.user_id(ANA).await;
    let changed = sqlx::query("UPDATE user_passwords SET hash = hash WHERE user_id = $1")
        .bind(ana.0)
        .execute(tx.connection())
        .await
        .unwrap();
    assert_eq!(changed.rows_affected(), 0);
    let planted = sqlx::query(
        "INSERT INTO email_tokens (id, user_id, purpose, secret_hash, expires_at)
         VALUES ($1, $2, 'reset_password', sha256('x'), now())",
    )
    .bind(Uuid::now_v7())
    .bind(ana.0)
    .execute(tx.connection())
    .await
    .unwrap_err();
    assert_eq!(code(&planted), "42501");
    drop(tx);

    // Looking someone up by address shows that row and no other table.
    let mut tx = LookupTx::email(&site.database.pool, ANA).await.unwrap();
    for (table, rows) in tables.into_iter().zip([1, 0, 0, 0, 0, 0]) {
        assert_eq!(count(tx.connection(), table).await, rows, "{table}");
    }
    drop(tx);

    // No stored value is one that a browser or a link could present.
    let all: String = {
        let options = site.database.admin_url();
        let pool = sqlx::PgPool::connect(secrecy::ExposeSecret::expose_secret(&options))
            .await
            .unwrap();
        let text = sqlx::query_scalar(
            "SELECT concat(
                 (SELECT string_agg(u::text, ' ') FROM users u),
                 (SELECT string_agg(p::text, ' ') FROM user_passwords p),
                 (SELECT string_agg(s::text, ' ') FROM sessions s),
                 (SELECT string_agg(t::text, ' ') FROM email_tokens t),
                 (SELECT string_agg(f::text, ' ') FROM user_factors f),
                 (SELECT string_agg(c::text, ' ') FROM recovery_codes c),
                 (SELECT string_agg(e::text, ' ') FROM account_events e),
                 (SELECT string_agg(j::text, ' ') FROM jobs j))",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        pool.close().await;
        text
    };
    assert!(all.contains("$argon2id$"));
    let app = app.iter().map(|byte| format!("{byte:02x}")).collect();
    for secret in [session, stranger, token, PASSWORD.to_owned(), app] {
        assert!(!all.contains(&secret));
    }
    for code in codes {
        assert!(!all.contains(&code) && !all.contains(&code.replace('-', "")));
    }
    site.close().await;
}
