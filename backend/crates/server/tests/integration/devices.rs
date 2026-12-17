//! Known devices, staying signed in, recent activity, the profile and changing the
//! address, through HTTP against real PostgreSQL.

use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
};
use serde_json::{Value, json};
use time::Duration;

use crate::{
    accounts::{ANA, OTHER, PASSWORD, Reply, START, Site, link_in},
    common::WEB_ORIGIN,
    second_step,
};

const BEN: &str = "ben@example.test";
const NEW: &str = "ana.new@example.test";

/// The cookies a browser would keep, and whether it keeps the session when closed.
#[derive(Debug, Default, Clone)]
struct Browser {
    session: String,
    device: String,
    keeps_session: bool,
}

impl Browser {
    async fn sign_in(&mut self, site: &Site, email: &str, stay: bool) -> Reply {
        let body = json!({ "email": email, "password": PASSWORD, "staySignedIn": stay });
        let mut request = Request::post("/api/v1/sessions")
            .header("origin", WEB_ORIGIN)
            .header("x-real-ip", "192.0.2.1")
            .header("content-type", "application/json")
            .header(
                "user-agent",
                "Mozilla/5.0 (Windows NT 10.0) Chrome/143.0 Safari/537.36",
            );
        if !self.device.is_empty() {
            let cookie = format!("__Host-tickevents-device={}", self.device);
            request = request.header("cookie", cookie);
        }
        let request = request.body(Body::from(body.to_string())).unwrap();
        let reply = site.send(request).await;
        for cookie in reply.headers.get_all("set-cookie") {
            let cookie = cookie.to_str().unwrap();
            let (pair, rest) = cookie.split_once(';').unwrap();
            for part in ["Path=/", "HttpOnly", "SameSite=Strict", "Secure"] {
                assert!(rest.contains(part), "{part}");
            }
            match pair.split_once('=').unwrap() {
                ("__Host-tickevents-session", value) => {
                    self.session = value.to_owned();
                    self.keeps_session = rest.contains("Max-Age=604800");
                }
                ("__Host-tickevents-device", value) => {
                    self.device = value.to_owned();
                    assert!(rest.contains("Max-Age=15552000"));
                }
                other => panic!("{other:?}"),
            }
        }
        reply
    }
}

async fn get(site: &Site, session: &str, path: &str) -> Value {
    let reply = site.call(Method::GET, path, session, None).await;
    assert_eq!(reply.status, StatusCode::OK, "{path} {}", reply.body);
    reply.body
}

async fn items(site: &Site, session: &str, path: &str) -> Vec<Value> {
    get(site, session, path).await["items"]
        .as_array()
        .unwrap()
        .clone()
}

#[tokio::test]
async fn a_new_device_is_told_once_and_then_known() {
    let site = Site::open().await;
    let first = site.member(ANA).await;
    assert!(site.mail().await.is_empty(), "registering is no news");

    let mut laptop = Browser::default();
    let reply = laptop.sign_in(&site, ANA, false).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1);
    assert!(
        mail[0].starts_with(&format!(
            "To: {ANA}\nSubject: New sign-in to your account\n"
        )) && mail[0].contains("not seen before: Chrome on Windows."),
        "{}",
        mail[0]
    );
    let value = laptop.device.clone();
    laptop.sign_in(&site, ANA, false).await;
    assert_eq!(laptop.device, value);
    assert!(site.mail().await.is_empty());

    // Another person on the same browser: new for them, and not mixed up.
    site.member(BEN).await;
    let mut shared = laptop.clone();
    shared.sign_in(&site, BEN, false).await;
    assert_eq!(shared.device, value);
    assert!(site.mail().await[0].starts_with(&format!("To: {BEN}\n")));
    assert_eq!(
        items(&site, &shared.session, "account/devices").await.len(),
        2
    );

    let devices = items(&site, &laptop.session, "account/devices").await;
    assert_eq!(devices.len(), 2);
    let current: Vec<_> = devices.iter().map(|one| one["current"] == true).collect();
    let here = &devices[usize::from(!current[0])];
    assert_eq!(here["browser"], "Chrome");
    assert_eq!(here["sessionCount"], 2);

    // A name shows up with the sessions, and a blank one goes away.
    let path = format!("account/devices/{}", here["id"].as_str().unwrap());
    let name = |session: String, name: &str| {
        let (site, path, body) = (&site, &path, Some(json!({ "name": name })));
        async move { site.call(Method::PUT, path, &session, body).await }
    };
    let reply = name(laptop.session.clone(), " Work laptop ").await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let sessions = items(&site, &laptop.session, "sessions").await;
    let named = sessions
        .iter()
        .filter(|one| one["deviceName"] == "Work laptop");
    assert_eq!(named.count(), 2);
    name(laptop.session.clone(), " ").await;
    assert!(
        items(&site, &laptop.session, "sessions")
            .await
            .iter()
            .all(|one| one["deviceName"].is_null())
    );
    let reply = name(laptop.session.clone(), &"x".repeat(61)).await;
    assert_eq!(reply.body["errors"][0]["code"], "TOO_LONG");

    // Nobody touches someone else's.
    let reply = name(shared.session.clone(), "Mine").await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    for path in [path.as_str(), "account/devices/nothing"] {
        let reply = site.call(Method::DELETE, path, &shared.session, None).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND);
    }

    // Forgetting it ends its sessions, and no others.
    let reply = site.call(Method::DELETE, &path, &first, None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(site.status(&laptop.session).await, StatusCode::UNAUTHORIZED);
    assert_eq!(site.status(&first).await, StatusCode::OK);
    assert_eq!(site.status(&shared.session).await, StatusCode::OK);
    laptop.sign_in(&site, ANA, false).await;
    assert_eq!(site.mail().await.len(), 1, "new again");
    site.close().await;
}

/// D-143 and D-144.
#[tokio::test]
async fn the_browser_keeps_a_session_only_when_asked() {
    let site = Site::open().await;
    site.member(ANA).await;
    let mut browser = Browser::default();
    browser.sign_in(&site, ANA, false).await;
    assert!(!browser.keeps_session);
    browser.sign_in(&site, ANA, true).await;
    assert!(browser.keeps_session);
    // Confirming who one is gives a new value and keeps the choice.
    let body = Some(json!({ "password": PASSWORD }));
    let path = "sessions/current/confirm";
    let reply = site.call(Method::POST, path, &browser.session, body).await;
    let cookie = reply.headers["set-cookie"].to_str().unwrap();
    assert!(cookie.contains("Max-Age=604800"));
    site.mail().await;

    // After 180 days without a sign-in a device is forgotten, cleaned up or not.
    site.clock.advance(Duration::days(180));
    browser.sign_in(&site, ANA, false).await;
    assert_eq!(site.mail().await.len(), 1);
    assert_eq!(site.rows_of(ANA, "devices").await, 2);
    let now = START + Duration::days(181);
    tickevents_accounts::purge_expired(&site.database.pool, now)
        .await
        .unwrap();
    assert_eq!(site.rows_of(ANA, "devices").await, 1);
    site.close().await;
}

#[tokio::test]
async fn signing_out_everywhere_includes_here() {
    let site = Site::open().await;
    let here = site.member(ANA).await;
    let there = site.sign_in(ANA, PASSWORD).await.cookie();
    let ben = site.member(BEN).await;
    let reply = site.call(Method::DELETE, "sessions", &here, None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert!(reply.cookie().is_empty());
    for ended in [&here, &there] {
        assert_eq!(site.status(ended).await, StatusCode::UNAUTHORIZED);
    }
    assert_eq!(site.status(&ben).await, StatusCode::OK);
    site.close().await;
}

/// D-145: refused attempts show, with the device and without a network address.
#[tokio::test]
async fn recent_activity_shows_refused_attempts() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    site.member(BEN).await;
    let (_, _) = second_step::turn_on(&site, &session).await;
    site.mail().await;
    site.sign_in(ANA, OTHER).await;
    let guess = || async {
        let body = json!({ "email": ANA, "password": PASSWORD, "code": "000000x" });
        site.clock.advance(Duration::hours(2));
        site.post("sessions", body).await.status
    };
    assert_eq!(guess().await, StatusCode::UNPROCESSABLE_ENTITY);

    let events = items(&site, &session, "account/activity").await;
    let actions: Vec<_> = events
        .iter()
        .map(|one| one["action"].as_str().unwrap())
        .collect();
    assert_eq!(
        actions,
        [
            "sign_in.wrong_code",
            "sign_in.wrong_password",
            "second_step.enabled",
            "session.started",
            "email.verified",
            "account.registered"
        ]
    );
    assert_eq!(events[0]["browser"], "Firefox");
    assert_eq!(events[0]["system"], "Android");
    assert!(!json!(events).to_string().contains("192.0.2"));

    // Someone who has the password and keeps trying codes: the owner is told, once.
    for _ in 0..4 {
        assert_eq!(guess().await, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let body = json!({ "email": ANA, "password": PASSWORD, "code": "000000x" });
    for _ in 0..2 {
        let reply = site.post("sessions", body.clone()).await;
        assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
    }
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    assert!(mail[0].contains("Subject: Several wrong codes"));

    // Page by page, nothing twice, and nobody else's. Attempts that were refused
    // for being too many are not recorded.
    let ana = site.user_id(ANA).await.0;
    site.database
        .as_admin(format!(
            "INSERT INTO account_events (id, user_id, action, occurred_at)
             SELECT gen_random_uuid(), '{ana}', 'test.event', '2020-01-01' FROM generate_series(1, 60)"
        ))
        .await;
    let session = {
        site.clock.advance(Duration::days(2));
        site.database
            .as_admin(format!("DELETE FROM user_factors WHERE user_id = '{ana}'"))
            .await;
        site.sign_in(ANA, PASSWORD).await.cookie()
    };
    let page = get(&site, &session, "account/activity").await;
    assert_eq!(page["items"].as_array().unwrap().len(), 50);
    let next = page["next"].as_str().unwrap();
    let path = format!("account/activity?before={next}");
    let rest = get(&site, &session, &path).await;
    // 10 real ones, one more sign-in, and 60 made above.
    assert_eq!(rest["items"].as_array().unwrap().len(), 71 - 50);
    assert!(rest["next"].is_null());
    let ben = site.sign_in(BEN, PASSWORD).await.cookie();
    let stolen = items(&site, &ben, &path).await;
    assert!(stolen.is_empty());
    let reply = site
        .call(Method::GET, "account/activity?before=x", &ben, None)
        .await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    site.close().await;
}

#[tokio::test]
async fn people_describe_themselves() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let save = |body: Value| site.call(Method::PUT, "account", &session, Some(body));
    let details = json!({
        "firstName": "Ana", "lastName": "O'Neil", "displayName": "Ana N.",
        "language": "en", "timeZone": "Asia/Tokyo", "country": "JP"
    });
    for _ in 0..2 {
        let reply = save(details.clone()).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    }
    assert_eq!(get(&site, &session, "account").await["details"], details);
    for zone in ["UTC", "America/Argentina/Ushuaia"] {
        let reply = save(json!({ "firstName": "Ana", "timeZone": zone })).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{zone}");
    }
    // What is left out is gone.
    let reply = save(json!({ "firstName": " Ana " })).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let account = get(&site, &session, "account").await;
    assert_eq!(account["details"], json!({ "firstName": "Ana" }));

    for zone in ["EST", "Mars/Base", "posix/Asia/Tokyo", "+03:00", "Asia/\0"] {
        let reply = save(json!({ "firstName": "Ana", "timeZone": zone })).await;
        assert_eq!(
            reply.body["errors"],
            json!([{ "field": "timeZone", "code": "NOT_VALID" }]),
            "{zone}"
        );
    }
    let reply = save(json!({ "firstName": "Ana", "email": NEW })).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);

    // Saving without a change leaves no record.
    let events = items(&site, &session, "account/activity").await;
    let saved = events
        .iter()
        .filter(|one| one["action"] == "profile.changed");
    assert_eq!(saved.count(), 4);
    site.close().await;
}

async fn ask(site: &Site, session: &str, email: &str) -> Reply {
    let body = Some(json!({ "email": email }));
    site.call(Method::POST, "account/email", session, body)
        .await
}

async fn open_link(site: &Site, session: &str, token: &str) -> Reply {
    let body = Some(json!({ "token": token }));
    site.call(Method::POST, "account/email/confirm", session, body)
        .await
}

#[tokio::test]
async fn an_address_changes_once_the_new_one_is_confirmed() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    let ben = site.member(BEN).await;
    for (email, code) in [("not an address", "NOT_VALID"), (ANA, "UNCHANGED")] {
        let reply = ask(&site, &session, email).await;
        assert_eq!(reply.body["errors"][0]["code"], code);
    }
    // A recovery link sent to the old address before.
    site.post("password-resets", json!({ "email": ANA })).await;
    let recovery = site.link("reset-password").await;

    assert_eq!(ask(&site, &session, NEW).await.status, StatusCode::ACCEPTED);
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1);
    assert!(mail[0].starts_with(&format!("To: {NEW}\n")));
    let token = link_in(&mail[0], "confirm-new-email");
    // Nothing has changed, and the link is worth nothing to anyone else: whoever
    // has a mistyped address must not get the account.
    assert_eq!(get(&site, &session, "account").await["email"], ANA);
    for stranger in ["", ben.as_str()] {
        let reply = open_link(&site, stranger, &token).await;
        assert!(!reply.status.is_success());
    }
    for path in ["email-verifications/confirm", "password-resets/confirm"] {
        let body = json!({ "token": token, "password": OTHER });
        assert_eq!(site.post(path, body).await.body["code"], "LINK_NOT_VALID");
    }

    let reply = open_link(&site, &session, &token).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(get(&site, &session, "account").await["email"], NEW);
    let reply = open_link(&site, &session, &token).await;
    assert_eq!(reply.body["code"], "LINK_NOT_VALID");
    // The old address is told, and can do nothing any more.
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1);
    assert!(mail[0].starts_with(&format!(
        "To: {ANA}\nSubject: Your email address was changed\n"
    )));
    assert!(!mail[0].contains(NEW));
    let body = json!({ "token": recovery, "password": OTHER });
    let reply = site.post("password-resets/confirm", body).await;
    assert_eq!(reply.body["code"], "LINK_NOT_VALID");
    assert_eq!(
        site.sign_in(ANA, PASSWORD).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        site.sign_in(NEW, PASSWORD).await.status,
        StatusCode::NO_CONTENT
    );

    // Both addresses are kept for 30 days only.
    let now = START + Duration::days(30);
    tickevents_accounts::purge_expired(&site.database.pool, now)
        .await
        .unwrap();
    assert_eq!(site.rows_of(NEW, "email_changes").await, 0);
    site.close().await;
}

#[tokio::test]
async fn asking_for_an_address_shows_nothing_and_needs_proof() {
    let site = Site::open().await;
    let session = site.member(ANA).await;
    site.member(BEN).await;
    // Taken or free, the answer is the same. Only the owner is told.
    let taken = ask(&site, &session, "Ben@example.test").await;
    let free = ask(&site, &session, NEW).await;
    assert_eq!(taken.status, StatusCode::ACCEPTED);
    assert_eq!((taken.status, taken.body), (free.status, free.body));
    let mail = site.mail().await;
    assert_eq!(mail.len(), 2);
    assert!(mail[0].starts_with(&format!("To: {BEN}\nSubject: You already have")));
    let first = link_in(&mail[1], "confirm-new-email");

    // A newer request replaces an older one, whose link stops working.
    let newer = "ana.newer@example.test";
    ask(&site, &session, newer).await;
    let second = site.link("confirm-new-email").await;
    let reply = open_link(&site, &session, &first).await;
    assert_eq!(reply.body["code"], "LINK_NOT_VALID");

    // Someone registers the address before the link is opened.
    site.register(newer, PASSWORD).await;
    site.mail().await;
    let reply = open_link(&site, &session, &second).await;
    assert_eq!(reply.body["code"], "LINK_NOT_VALID");
    assert_eq!(get(&site, &session, "account").await["email"], ANA);

    // Too late, and a session left open is not enough.
    ask(&site, &session, NEW).await;
    let late = site.link("confirm-new-email").await;
    site.clock.advance(Duration::minutes(15));
    let reply = ask(&site, &session, NEW).await;
    assert_eq!(reply.body["code"], "NOT_CONFIRMED");
    site.clock.advance(Duration::hours(24));
    let session = site.sign_in(ANA, PASSWORD).await.cookie();
    let reply = open_link(&site, &session, &late).await;
    assert_eq!(reply.body["code"], "LINK_NOT_VALID");

    // Nobody can be flooded through this either.
    for _ in 0..5 {
        ask(&site, &session, NEW).await;
    }
    let reply = ask(&site, &session, NEW).await;
    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
    site.close().await;
}
