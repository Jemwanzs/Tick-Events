//! Platform settings and requests that someone else approves (P04-M2, ADR 0008), with
//! each approval scenario of P005 §44, through HTTP and past it, on real PostgreSQL.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_tenancy::{StaffTx, UserTx};
use time::Duration;
use uuid::Uuid;

use crate::{
    accounts::{Reply, Site},
    second_step::turn_on,
    staff::{OWNER, get, owner, refusal, set_roles, sign_in},
    tenancy::code,
    workspaces::Team,
};

const IDLE: &str = "security.staff_idle_minutes";
pub(crate) const COLLEAGUE: &str = "colleague@example.test";

/// Someone made staff past every rule, with these roles, and signed in. Appointing
/// through the console is the second part of P04-M2.
pub(crate) async fn colleague(site: &Site, email: &str, roles: &[&str]) -> (String, Vec<u8>) {
    let session = site.member(email).await;
    let (secret, _) = turn_on(site, &session).await;
    site.mail().await;
    let user = site.user_id(email).await.0;
    let sql = format!("UPDATE users SET is_staff = true WHERE id = '{user}'");
    site.database.as_admin(sql).await;
    set_roles(site, email, roles).await;
    let session = sign_in(site, email, &secret, false).await.cookie();
    (session, secret)
}

async fn send(site: &Site, session: &str, method: Method, path: &str, body: Value) -> Reply {
    site.call(method, path, session, Some(body)).await
}

async fn setting(site: &Site, session: &str, key: &str) -> Value {
    let list = get(site, "staff/settings", session).await;
    assert_eq!(list.status, StatusCode::OK, "{}", list.body);
    list.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["key"] == key)
        .unwrap()
        .clone()
}

async fn change(site: &Site, session: &str, key: &str, value: i64, reason: &str) -> Reply {
    let version = setting(site, session, key).await["version"].clone();
    let body = json!({ "version": version, "value": value, "reason": reason });
    let path = format!("staff/settings/{key}");
    send(site, session, Method::PUT, &path, body).await
}

/// Asks for a looser idle limit and returns the request's id.
async fn ask(site: &Site, session: &str, minutes: i64) -> String {
    let reply = change(site, session, IDLE, minutes, "Longer for the launch").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["outcome"], "requested");
    reply.body["requestId"].as_str().unwrap().to_owned()
}

async fn act(site: &Site, session: &str, id: &str, step: &str, body: Value) -> Reply {
    let path = format!("staff/approvals/{id}/{step}");
    send(site, session, Method::POST, &path, body).await
}

async fn request(site: &Site, session: &str, id: &str) -> Value {
    let reply = get(site, &format!("staff/approvals/{id}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

fn steps(request: &Value) -> Vec<&str> {
    request["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|step| step["action"].as_str().unwrap())
        .collect()
}

fn actions(trail: &Value) -> Vec<&str> {
    trail["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| record["action"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn a_safer_setting_applies_at_once_and_a_looser_one_waits() {
    let site = Site::open().await;
    let (session, secret) = owner(&site).await;
    let list = get(&site, "staff/settings", &session).await.body;
    let keys: Vec<&str> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["key"].as_str().unwrap())
        .collect();
    assert_eq!(
        keys,
        [
            IDLE,
            "security.staff_session_hours",
            "approvals.request_days",
            "approvals.single_approver_hours"
        ]
    );
    let idle = setting(&site, &session, IDLE).await;
    assert_eq!(idle["value"], 30);
    assert_eq!(idle["unit"], "minutes");
    assert_eq!(
        (idle["min"].clone(), idle["max"].clone()),
        (json!(5), json!(60))
    );
    assert_eq!(idle["loosensWhen"], "higher");
    assert!(idle.get("updatedBy").is_none());

    // What cannot be accepted.
    let path = format!("staff/settings/{IDLE}");
    for (body, expected) in [
        (
            json!({ "version": 1, "value": 4, "reason": "x" }),
            (422, "NOT_VALID"),
        ),
        (
            json!({ "version": 1, "value": 30, "reason": "x" }),
            (422, "NOT_VALID"),
        ),
        (
            json!({ "version": 1, "value": 20, "reason": " " }),
            (422, "NOT_VALID"),
        ),
        (json!({ "version": 1, "value": 20 }), (422, "NOT_VALID")),
        (
            json!({ "version": 9, "value": 20, "reason": "x" }),
            (409, "STALE_VERSION"),
        ),
        (json!({ "version": 1, "value": "20" }), (400, "MALFORMED")),
    ] {
        let reply = send(&site, &session, Method::PUT, &path, body.clone()).await;
        assert_eq!(refusal(&reply), expected, "{body}");
    }
    let body = json!({ "version": 1, "value": 1, "reason": "x" });
    let reply = send(&site, &session, Method::PUT, "staff/settings/a.b", body).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));

    // Safer: at once, with its history.
    let reply = change(&site, &session, IDLE, 20, "Shorter is safer").await;
    assert_eq!(reply.body, json!({ "outcome": "changed" }));
    let idle = setting(&site, &session, IDLE).await;
    assert_eq!(
        (idle["value"].clone(), idle["version"].clone()),
        (json!(20), json!(2))
    );
    assert_eq!(idle["updatedBy"], "Ana");
    let history = get(&site, &format!("{path}/history"), &session).await.body;
    let record = &history["items"][0];
    assert_eq!(record["action"], "setting.changed");
    assert_eq!(record["targetName"], IDLE);
    assert_eq!(record["reason"], "Shorter is safer");
    assert_eq!(
        record["changes"],
        json!({ "value": { "from": 30, "to": 20 } })
    );

    // And it holds from the next request.
    site.clock.advance(Duration::minutes(19));
    assert_eq!(site.status(&session).await, StatusCode::OK);
    site.clock.advance(Duration::minutes(20));
    assert_eq!(site.status(&session).await, StatusCode::UNAUTHORIZED);
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();

    // Looser: a request, and the value stays until it is carried out.
    let id = ask(&site, &session, 45).await;
    let idle = setting(&site, &session, IDLE).await;
    assert_eq!(idle["value"], 20);
    assert_eq!(idle["openRequest"], json!(id));
    let reply = change(&site, &session, IDLE, 50, "Another").await;
    assert_eq!(refusal(&reply), (409, "REQUEST_OPEN"));
    let open = get(&site, "staff/approvals", &session).await.body;
    assert_eq!(open["items"][0]["id"], json!(id));
    assert_eq!(
        open["items"][0]["change"],
        json!({ "key": IDLE, "from": 20, "to": 45 })
    );

    // Every platform owner is told, also the one who asked.
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    let start = format!("To: {OWNER}\nSubject: A request waits for a decision\n");
    assert!(mail[0].starts_with(&start), "{}", mail[0]);
    assert!(mail[0].contains(&format!("/console/approvals/{id}")));
    site.close().await;
}

#[tokio::test]
async fn someone_else_approves_and_the_change_is_made_once() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (other, _) = colleague(&site, COLLEAGUE, &["super_administrator"]).await;
    let id = ask(&site, &session, 45).await;

    let mine = request(&site, &session, &id).await;
    assert_eq!(mine["mine"], true);
    assert_eq!(mine["singleApprover"], false);
    assert_eq!(mine["allowed"], json!(["cancel"]));
    let reply = act(&site, &session, &id, "approve", json!({})).await;
    assert_eq!(refusal(&reply), (403, "OWN_REQUEST"));
    let theirs = request(&site, &other, &id).await;
    assert_eq!(theirs["allowed"], json!(["approve", "reject", "return"]));

    let reply = act(&site, &other, &id, "approve", json!({ "note": "Fine" })).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["status"], "approved");
    assert_eq!(reply.body["decidedBy"], "Ana");
    assert_eq!(reply.body["noSecondPerson"], false);
    assert_eq!(reply.body["allowed"], json!(["carry_out"]));
    // Approving changed nothing yet, and a second click changes nothing either.
    assert_eq!(setting(&site, &session, IDLE).await["value"], 30);
    let reply = act(&site, &other, &id, "approve", json!({})).await;
    assert_eq!(refusal(&reply), (409, "WRONG_REQUEST_STATE"));

    // Both carry it out at once: one does.
    let (one, two) = tokio::join!(
        act(&site, &session, &id, "carry-out", json!({})),
        act(&site, &other, &id, "carry-out", json!({})),
    );
    let mut answers = [refusal(&one), refusal(&two)];
    answers.sort_unstable();
    assert_eq!(answers, [(200, ""), (409, "WRONG_REQUEST_STATE")]);
    assert_eq!(setting(&site, &session, IDLE).await["value"], 45);
    let done = request(&site, &session, &id).await;
    assert_eq!(done["status"], "carried_out");
    assert_eq!(steps(&done), ["requested", "approved", "carried_out"]);
    assert_eq!(done["steps"][1]["note"], "Fine");
    let closed = get(&site, "staff/approvals?status=closed", &session).await;
    assert_eq!(closed.body["items"][0]["id"], json!(id));
    let open = get(&site, "staff/approvals", &session).await;
    assert_eq!(open.body["items"], json!([]));

    let trail = get(&site, "staff/audit", &session).await.body;
    assert_eq!(
        actions(&trail)[..3],
        ["setting.changed", "approval.approved", "approval.requested"]
    );
    let reply = get(&site, "staff/approvals?status=all", &session).await;
    assert_eq!(refusal(&reply), (400, "MALFORMED"));
    site.close().await;
}

#[tokio::test]
async fn only_reviewers_with_the_right_decide() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let (other, _) = colleague(&site, COLLEAGUE, &["super_administrator"]).await;
    let id = ask(&site, &session, 45).await;

    // Reviewing, without the right to change settings.
    assert_eq!(request(&site, &finance, &id).await["allowed"], json!([]));
    for step in ["approve", "reject", "return"] {
        let body = json!({ "note": "No" });
        let reply = act(&site, &finance, &id, step, body).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{step}");
    }
    let body = json!({ "version": 1, "value": 20, "reason": "x" });
    let path = format!("staff/settings/{IDLE}");
    let reply = send(&site, &finance, Method::PUT, &path, body).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = get(&site, "staff/settings", &finance).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    // Not reviewing at all: their own requests only, and there are none.
    let list = get(&site, "staff/approvals", &support).await.body;
    assert_eq!(list["items"], json!([]));
    let reply = get(&site, &format!("staff/approvals/{id}"), &support).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    let reply = act(&site, &support, &id, "approve", json!({})).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));

    // A refusal or a return says why; only the person who asked takes it back.
    let reply = act(&site, &other, &id, "return", json!({ "note": " " })).await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    let reply = act(&site, &other, &id, "cancel", json!({})).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let body = json!({ "note": "Too long; try 40" });
    let returned = act(&site, &other, &id, "return", body).await;
    assert_eq!(returned.body["status"], "returned");
    let mine = request(&site, &session, &id).await;
    assert_eq!(mine["allowed"], json!(["resubmit", "cancel"]));
    let reply = act(&site, &other, &id, "approve", json!({})).await;
    assert_eq!(refusal(&reply), (409, "WRONG_REQUEST_STATE"));

    let body = json!({ "value": 40, "reason": "As suggested" });
    let reply = act(&site, &session, &id, "resubmit", body).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["status"], "pending");
    assert_eq!(
        reply.body["change"],
        json!({ "key": IDLE, "from": 30, "to": 40 })
    );
    assert_eq!(reply.body["reason"], "As suggested");
    let body = json!({ "note": "No after all" });
    let reply = act(&site, &other, &id, "reject", body).await;
    assert_eq!(reply.body["status"], "rejected");
    let done = request(&site, &session, &id).await;
    assert_eq!(
        steps(&done),
        ["requested", "returned", "resubmitted", "rejected"]
    );
    assert_eq!(done["allowed"], json!([]));
    let reply = act(&site, &session, &id, "cancel", json!({})).await;
    assert_eq!(refusal(&reply), (409, "WRONG_REQUEST_STATE"));

    // Finished, so the next request may start.
    let next = ask(&site, &session, 35).await;
    let reply = act(&site, &session, &next, "cancel", json!({})).await;
    assert_eq!(reply.body["status"], "cancelled");
    site.close().await;
}

#[tokio::test]
async fn a_lost_right_or_a_changed_target_stops_the_change() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (other, _) = colleague(&site, COLLEAGUE, &["super_administrator"]).await;
    let id = ask(&site, &session, 45).await;
    let reply = act(&site, &other, &id, "approve", json!({})).await;
    assert_eq!(reply.body["status"], "approved");

    // The approver no longer may change settings: refused, and still approved.
    set_roles(&site, COLLEAGUE, &["security_administrator"]).await;
    let reply = act(&site, &other, &id, "carry-out", json!({})).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    assert_eq!(request(&site, &session, &id).await["status"], "approved");

    // The value it replaces has changed since: the request fails, for good.
    let reply = change(&site, &session, IDLE, 25, "Safer still").await;
    assert_eq!(reply.body["outcome"], "changed");
    let reply = act(&site, &session, &id, "carry-out", json!({})).await;
    assert_eq!(refusal(&reply), (409, "TARGET_CHANGED"));
    let failed = request(&site, &session, &id).await;
    assert_eq!(failed["status"], "failed");
    assert_eq!(steps(&failed), ["requested", "approved", "failed"]);
    assert_eq!(setting(&site, &session, IDLE).await["value"], 25);
    let reply = act(&site, &session, &id, "carry-out", json!({})).await;
    assert_eq!(refusal(&reply), (409, "WRONG_REQUEST_STATE"));
    site.close().await;
}

#[tokio::test]
async fn requests_expire() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (other, other_secret) = colleague(&site, COLLEAGUE, &["super_administrator"]).await;
    let id = ask(&site, &session, 45).await;
    assert!(request(&site, &other, &id).await["expiresAt"].is_string());

    // Signed out long since; back after a week.
    site.clock.advance(Duration::days(7));
    let other = sign_in(&site, COLLEAGUE, &other_secret, false)
        .await
        .cookie();
    let listed = get(&site, "staff/approvals?status=closed", &other)
        .await
        .body;
    assert_eq!(listed["items"][0]["status"], "expired");
    let reply = act(&site, &other, &id, "approve", json!({})).await;
    assert_eq!(refusal(&reply), (409, "REQUEST_EXPIRED"));
    let expired = request(&site, &other, &id).await;
    assert_eq!(steps(&expired), ["requested", "expired"]);
    assert!(expired["steps"][1].get("by").is_none());
    let reply = act(&site, &other, &id, "approve", json!({})).await;
    assert_eq!(refusal(&reply), (409, "WRONG_REQUEST_STATE"));
    site.close().await;
}

/// D-148: with nobody else who may approve, the owner waits, confirms who they are, and
/// the record says that no second person approved.
#[tokio::test]
async fn alone_the_owner_waits_and_the_record_says_so() {
    let site = Site::open().await;
    let (session, secret) = owner(&site).await;
    let id = ask(&site, &session, 45).await;
    let alone = request(&site, &session, &id).await;
    assert_eq!(alone["singleApprover"], true);
    assert_eq!(alone["allowed"], json!(["cancel"]));
    let reply = act(&site, &session, &id, "approve", json!({})).await;
    assert_eq!(refusal(&reply), (409, "STILL_WAITING"));

    site.clock.advance(Duration::hours(24));
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    assert_eq!(
        request(&site, &session, &id).await["allowed"],
        json!(["approve", "cancel"])
    );
    // Signed in a while ago: confirm who you are first.
    site.clock.advance(Duration::minutes(16));
    let reply = act(&site, &session, &id, "approve", json!({})).await;
    assert_eq!(refusal(&reply), (403, "NOT_CONFIRMED"));
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    let reply = act(&site, &session, &id, "approve", json!({})).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["noSecondPerson"], true);
    let reply = act(&site, &session, &id, "carry-out", json!({})).await;
    assert_eq!(reply.body["status"], "carried_out");
    let trail = get(&site, "staff/audit", &session).await.body;
    let approved = trail["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["action"] == "approval.approved")
        .unwrap();
    assert_eq!(
        approved["changes"],
        json!({ "noSecondPerson": { "from": false, "to": true } })
    );

    // Once someone else may approve, the owner may no longer, however long it waits.
    colleague(&site, COLLEAGUE, &["super_administrator"]).await;
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    let reply = change(&site, &session, IDLE, 50, "More").await;
    let next = reply.body["requestId"].as_str().unwrap().to_owned();
    site.clock.advance(Duration::hours(25));
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    let reply = act(&site, &session, &next, "approve", json!({})).await;
    assert_eq!(refusal(&reply), (403, "OWN_REQUEST"));
    site.close().await;
}

/// The owner of a workspace gets the answer of an address that does not exist.
#[tokio::test]
async fn nobody_else_learns_that_these_routes_exist() {
    let team = Team::new().await;
    let site = &team.site;
    let session = &team.owner.session;
    let missing = get(site, "staff/nothing", session).await;
    let id = Uuid::now_v7();
    for path in [
        "staff/settings".to_owned(),
        format!("staff/settings/{IDLE}/history"),
        format!("staff/settings/{IDLE}/history?before=x"),
        "staff/settings/nothing/history".to_owned(),
        "staff/approvals".to_owned(),
        "staff/approvals?status=x".to_owned(),
        format!("staff/approvals/{id}"),
        "staff/approvals/x".to_owned(),
    ] {
        let reply = get(site, &path, session).await;
        assert_eq!(refusal(&reply), refusal(&missing), "{path}");
    }
    let body = json!({ "version": 1, "value": 20, "reason": "x" });
    let reply = send(
        site,
        session,
        Method::PUT,
        &format!("staff/settings/{IDLE}"),
        body,
    )
    .await;
    assert_eq!(refusal(&reply), refusal(&missing));
    let reply = send(site, session, Method::PUT, "staff/settings/x", json!("x")).await;
    assert_eq!(refusal(&reply), refusal(&missing));
    for step in [
        "approve",
        "reject",
        "return",
        "cancel",
        "resubmit",
        "carry-out",
    ] {
        let reply = act(site, session, &id.to_string(), step, json!({ "x": 1 })).await;
        assert_eq!(refusal(&reply), refusal(&missing), "{step}");
    }
    assert_eq!(
        refusal(&get(site, "staff/settings", "").await),
        (401, "NOT_SIGNED_IN")
    );
    team.site.close().await;
}

/// What the database itself refuses, whatever the application asks.
#[tokio::test]
async fn the_database_keeps_the_rules() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let id = ask(&site, &session, 45).await;
    let user = site.user_id(OWNER).await;

    // Staff cannot approve their own request without saying that nobody else could.
    let mut tx = StaffTx::begin(&site.database.pool, user).await.unwrap();
    let error = sqlx::query(
        "UPDATE approval_requests
            SET status = 'approved', decided_by = requested_by, decided_at = now()",
    )
    .execute(tx.connection())
    .await
    .unwrap_err();
    assert_eq!(code(&error), "23514", "{error}");
    drop(tx);
    // Nor record something under another name, nor change or remove history.
    for statement in [
        "INSERT INTO platform_events (id, actor_user_id, action, target_kind, target_id)
         VALUES (gen_random_uuid(), NULL, 'a.b', 'user', gen_random_uuid())",
        "UPDATE platform_events SET reason = 'x'",
        "DELETE FROM approval_requests",
        "UPDATE approval_actions SET note = 'x'",
        "DELETE FROM approval_actions",
        "DELETE FROM platform_settings",
        "INSERT INTO platform_settings (key, value) VALUES ('a.b', '1')",
    ] {
        let mut tx = StaffTx::begin(&site.database.pool, user).await.unwrap();
        let error = sqlx::query(statement)
            .execute(tx.connection())
            .await
            .unwrap_err();
        assert_eq!(code(&error), "42501", "{statement}: {error}");
    }

    // Outside a staff transaction there is nothing to see or change.
    site.mail().await;
    site.member("someone@example.test").await;
    let other = site.user_id("someone@example.test").await;
    for user in [user, other] {
        let mut tx = UserTx::begin(&site.database.pool, user).await.unwrap();
        let seen: i64 = sqlx::query_scalar("SELECT count(*) FROM approval_requests")
            .fetch_one(tx.connection())
            .await
            .unwrap();
        assert_eq!(seen, 0);
        let holders: i64 = sqlx::query_scalar("SELECT count(*) FROM staff_role_holders()")
            .fetch_one(tx.connection())
            .await
            .unwrap();
        assert_eq!(holders, 0);
        let changed = sqlx::query("UPDATE platform_settings SET value = '59'")
            .execute(tx.connection())
            .await
            .unwrap();
        assert_eq!(changed.rows_affected(), 0);
        let error = sqlx::query(
            "INSERT INTO approval_requests
                 (id, kind, target_kind, target_id, change, reason, requested_by, wait_until,
                  expires_at)
             SELECT gen_random_uuid(), 'a.b', 'a', id, '{}', 'x', id, now(), now() FROM users",
        )
        .execute(tx.connection())
        .await
        .unwrap_err();
        assert_eq!(code(&error), "42501", "{error}");
    }
    assert_eq!(request(&site, &session, &id).await["status"], "pending");
    site.close().await;
}
