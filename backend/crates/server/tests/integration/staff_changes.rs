//! Changing staff roles, suspending and restoring staff, and ending their sessions
//! (P04-M2, D-193, D-194, D-196), through HTTP and past it, against real PostgreSQL.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_tenancy::StaffTx;
use time::Duration;

use crate::{
    accounts::{Reply, Site},
    approvals::colleague,
    staff::{OWNER, get, owner, refusal, sign_in},
    tenancy::code,
    workspaces::{create, someone},
};

const ADMIN: &str = "admin@example.test";
const SECOND: &str = "second@example.test";
const MEMBER: &str = "member@example.test";
const REASON: &str = "Moves to another team";

async fn member_id(site: &Site, email: &str) -> String {
    site.user_id(email).await.0.to_string()
}

async fn act(site: &Site, session: &str, email: &str, step: &str, body: Value) -> Reply {
    let path = format!("staff/members/{}/{step}", member_id(site, email).await);
    site.call(Method::POST, &path, session, Some(body)).await
}

async fn roles(site: &Site, session: &str, email: &str, roles: &[&str]) -> Reply {
    let body = json!({ "roles": roles, "reason": REASON });
    act(site, session, email, "roles", body).await
}

async fn because(site: &Site, session: &str, email: &str, step: &str) -> Reply {
    act(site, session, email, step, json!({ "reason": REASON })).await
}

async fn decide(site: &Site, session: &str, request: &str, step: &str) -> Reply {
    let path = format!("staff/approvals/{request}/{step}");
    let body = (step != "carry-out").then(|| json!({}));
    site.call(Method::POST, &path, session, body).await
}

fn requested(reply: &Reply) -> String {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["outcome"], "requested", "{}", reply.body);
    reply.body["requestId"].as_str().unwrap().to_owned()
}

fn done(reply: &Reply) {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["outcome"], "done", "{}", reply.body);
}

async fn member(site: &Site, session: &str, email: &str) -> Value {
    let path = format!("staff/members/{}", member_id(site, email).await);
    let reply = get(site, &path, session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn newest_action(site: &Site, session: &str, email: &str) -> Value {
    let path = format!("staff/members/{}/history", member_id(site, email).await);
    let reply = get(site, &path, session).await;
    reply.body["items"][0].clone()
}

#[tokio::test]
async fn roles_change_at_once_or_after_a_second_person() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (admin, _) = colleague(&site, ADMIN, &["super_administrator"]).await;
    let (worker, _) = colleague(&site, MEMBER, &["support_administrator"]).await;
    site.mail().await;

    // Roles below D-193 change at once, and the member is told.
    let reply = roles(
        &site,
        &admin,
        MEMBER,
        &["support_administrator", "platform_auditor"],
    )
    .await;
    done(&reply);
    let access = get(&site, "staff/access", &worker).await;
    assert_eq!(
        access.body["roles"],
        json!(["support_administrator", "platform_auditor"])
    );
    let record = newest_action(&site, &session, MEMBER).await;
    assert_eq!(record["action"], "staff.roles_changed");
    assert_eq!(record["reason"], REASON);
    assert_eq!(
        record["changes"]["roles"],
        json!({ "from": ["support_administrator"], "to": ["support_administrator", "platform_auditor"] })
    );
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    assert!(mail[0].contains("Your Tick'Events staff roles changed"));
    assert!(mail[0].contains("Support administrator"), "{}", mail[0]);
    assert!(mail[0].contains("Platform auditor"), "{}", mail[0]);

    // What cannot be accepted.
    let same = roles(
        &site,
        &admin,
        MEMBER,
        &["support_administrator", "platform_auditor"],
    )
    .await;
    assert_eq!(same.body["errors"][0]["code"], "UNCHANGED", "{}", same.body);
    let unknown = roles(&site, &admin, MEMBER, &["ruler"]).await;
    assert_eq!(unknown.body["errors"][0]["code"], "NOT_VALID");
    let body = json!({ "roles": ["platform_auditor"], "reason": " " });
    let silent = act(&site, &admin, MEMBER, "roles", body).await;
    assert_eq!(silent.body["errors"][0]["code"], "REQUIRED");
    // Nobody changes their own roles, and only an owner changes the owner role.
    let own = roles(
        &site,
        &admin,
        ADMIN,
        &["super_administrator", "platform_auditor"],
    )
    .await;
    assert_eq!(refusal(&own), (403, "NOT_ALLOWED"));
    let crown = roles(&site, &admin, MEMBER, &["platform_owner"]).await;
    assert_eq!(refusal(&crown), (403, "NOT_ALLOWED"));
    let worker_tries = roles(&site, &worker, ADMIN, &["platform_auditor"]).await;
    assert_eq!(refusal(&worker_tries), (403, "NOT_ALLOWED"));

    // A role of D-193 waits for a second person.
    let request = requested(&roles(&site, &session, MEMBER, &["security_administrator"]).await);
    let shown = get(&site, &format!("staff/approvals/{request}"), &admin).await;
    assert_eq!(shown.body["kind"], "staff.roles");
    assert_eq!(shown.body["targetKind"], "user");
    assert_eq!(
        shown.body["change"],
        json!({ "from": ["support_administrator", "platform_auditor"], "to": ["security_administrator"] })
    );
    // One open request per member.
    let again = roles(&site, &admin, MEMBER, &["platform_auditor"]).await;
    assert_eq!(refusal(&again), (409, "REQUEST_OPEN"));
    let access = get(&site, "staff/access", &worker).await;
    assert_eq!(
        access.body["roles"],
        json!(["support_administrator", "platform_auditor"])
    );
    assert_eq!(decide(&site, &admin, &request, "approve").await.status, 200);
    let carried = decide(&site, &session, &request, "carry-out").await;
    assert_eq!(carried.body["status"], "carried_out", "{}", carried.body);
    let access = get(&site, "staff/access", &worker).await;
    assert_eq!(access.body["roles"], json!(["security_administrator"]));

    // Carried out only on the roles it was asked for.
    let request = requested(&roles(&site, &session, MEMBER, &["super_administrator"]).await);
    assert_eq!(decide(&site, &admin, &request, "approve").await.status, 200);
    let user = site.user_id(MEMBER).await.0;
    site.database
        .as_admin(format!(
            "INSERT INTO staff_roles (user_id, role) VALUES ('{user}', 'platform_auditor')"
        ))
        .await;
    let failed = decide(&site, &session, &request, "carry-out").await;
    assert_eq!(refusal(&failed), (409, "TARGET_CHANGED"));
    site.close().await;
}

#[tokio::test]
async fn nobody_decides_on_their_own_access() {
    let site = Site::open().await;
    let (session, secret) = owner(&site).await;
    let (admin, admin_secret) = colleague(&site, ADMIN, &["super_administrator"]).await;
    site.mail().await;

    // Making the super administrator an owner too. They may review requests, but not
    // this one, so the owner is the only one who could: after the wait, alone (D-148).
    let request = requested(
        &roles(
            &site,
            &session,
            ADMIN,
            &["platform_owner", "super_administrator"],
        )
        .await,
    );
    let shown = get(&site, &format!("staff/approvals/{request}"), &admin).await;
    assert_eq!(shown.body["allowed"], json!([]));
    assert_eq!(shown.body["singleApprover"], true);
    assert_eq!(
        refusal(&decide(&site, &admin, &request, "approve").await),
        (403, "NOT_ALLOWED")
    );
    assert_eq!(
        refusal(&decide(&site, &session, &request, "approve").await),
        (409, "STILL_WAITING")
    );
    site.clock.advance(Duration::hours(25));
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    let admin = sign_in(&site, ADMIN, &admin_secret, false).await.cookie();
    assert_eq!(
        decide(&site, &session, &request, "approve").await.status,
        200
    );
    assert_eq!(
        refusal(&decide(&site, &admin, &request, "carry-out").await),
        (403, "NOT_ALLOWED")
    );
    let carried = decide(&site, &session, &request, "carry-out").await;
    assert_eq!(carried.body["status"], "carried_out", "{}", carried.body);
    let access = get(&site, "staff/access", &admin).await;
    assert_eq!(
        access.body["roles"],
        json!(["platform_owner", "super_administrator"])
    );
    site.close().await;
}

#[tokio::test]
async fn suspension_stops_access_and_restoring_high_roles_waits() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (admin, _) = colleague(&site, ADMIN, &["super_administrator"]).await;
    let (second, _) = colleague(&site, SECOND, &["super_administrator"]).await;
    let (worker, worker_secret) = colleague(&site, MEMBER, &["support_administrator"]).await;
    site.mail().await;

    // At once, ending every session; the roles stay.
    let reply = because(&site, &admin, MEMBER, "suspend").await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(site.status(&worker).await, StatusCode::UNAUTHORIZED);
    let worker = sign_in(&site, MEMBER, &worker_secret, false).await.cookie();
    assert_eq!(
        refusal(&get(&site, "staff/access", &worker).await),
        (404, "NOT_FOUND")
    );
    let account = get(&site, "account", &worker).await;
    assert_eq!(account.body["staff"], false);
    let shown = member(&site, &session, MEMBER).await;
    assert_eq!(shown["suspended"], true);
    assert_eq!(shown["roles"], json!(["support_administrator"]));
    let mail = site.mail().await;
    assert!(
        mail.iter()
            .any(|message| message.contains("Your Tick'Events staff access is suspended")),
        "{mail:#?}"
    );
    assert_eq!(
        refusal(&because(&site, &admin, MEMBER, "suspend").await),
        (409, "STALE_VERSION")
    );
    // Without a role of D-193, restoring is at once.
    done(&because(&site, &admin, MEMBER, "restore").await);
    let access = get(&site, "staff/access", &worker).await;
    assert_eq!(access.body["roles"], json!(["support_administrator"]));
    assert_eq!(
        refusal(&because(&site, &admin, MEMBER, "restore").await),
        (409, "STALE_VERSION")
    );

    // A super administrator does not suspend an owner, and nobody themselves.
    assert_eq!(
        refusal(&because(&site, &admin, OWNER, "suspend").await),
        (403, "NOT_ALLOWED")
    );
    assert_eq!(
        refusal(&because(&site, &admin, ADMIN, "suspend").await),
        (403, "NOT_ALLOWED")
    );

    // Whoever is suspended loses what they started: open invitations and requests.
    let body =
        json!({ "email": "new@example.test", "roles": ["platform_auditor"], "reason": REASON });
    let sent = site
        .call(Method::POST, "staff/invitations", &admin, Some(body))
        .await;
    assert_eq!(sent.status, StatusCode::CREATED, "{}", sent.body);
    let asked = requested(&roles(&site, &admin, MEMBER, &["security_administrator"]).await);
    site.mail().await;
    let reply = because(&site, &session, ADMIN, "suspend").await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let invitations = get(&site, "staff/invitations", &session).await;
    assert_eq!(invitations.body["items"][0]["status"], "withdrawn");
    let request = get(&site, &format!("staff/approvals/{asked}"), &session).await;
    assert_eq!(request.body["status"], "cancelled");
    assert_eq!(request.body["steps"][1]["note"], "right_lost");

    // Restoring a role of D-193 waits for a second person.
    let restoring = requested(&because(&site, &session, ADMIN, "restore").await);
    let shown = get(&site, &format!("staff/approvals/{restoring}"), &second).await;
    assert_eq!(shown.body["kind"], "staff.restore");
    assert_eq!(member(&site, &session, ADMIN).await["suspended"], true);
    assert_eq!(
        decide(&site, &second, &restoring, "approve").await.status,
        200
    );
    let carried = decide(&site, &second, &restoring, "carry-out").await;
    assert_eq!(carried.body["status"], "carried_out", "{}", carried.body);
    assert_eq!(member(&site, &session, ADMIN).await["suspended"], false);
    let record = newest_action(&site, &session, ADMIN).await;
    assert_eq!(record["action"], "staff.restored");
    site.close().await;
}

#[tokio::test]
async fn ending_sessions_and_who_may_change_access() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (worker, worker_secret) = colleague(&site, MEMBER, &["support_administrator"]).await;
    let (auditor, _) = colleague(&site, ADMIN, &["platform_auditor"]).await;
    let elsewhere = sign_in(&site, MEMBER, &worker_secret, true).await.cookie();
    site.mail().await;

    let reply = because(&site, &session, MEMBER, "end-sessions").await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(site.status(&worker).await, StatusCode::UNAUTHORIZED);
    assert_eq!(site.status(&elsewhere).await, StatusCode::UNAUTHORIZED);
    let record = newest_action(&site, &session, MEMBER).await;
    assert_eq!(record["action"], "staff.sessions_ended");
    // Joining, signing in, and signing in elsewhere.
    assert_eq!(record["changes"]["sessions"]["from"], 3);
    let mail = site.mail().await;
    assert!(mail[0].contains("You were signed out of Tick'Events"));
    let access = {
        let worker = sign_in(&site, MEMBER, &worker_secret, false).await.cookie();
        get(&site, "staff/access", &worker).await
    };
    assert_eq!(access.body["roles"], json!(["support_administrator"]));

    // Staff without platform.staff.manage are refused; an unknown member, or someone
    // who is not staff, is missing.
    for step in ["suspend", "restore", "end-sessions"] {
        let reply = because(&site, &auditor, MEMBER, step).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{step}");
    }
    let outsider = someone(&site, "outsider@example.test").await;
    create(&site, &outsider, "North").await;
    assert_eq!(
        refusal(&because(&site, &session, outsider.email, "suspend").await),
        (404, "NOT_FOUND")
    );
    let path = format!("staff/members/{}/suspend", uuid::Uuid::now_v7());
    let missing = site
        .call(
            Method::POST,
            &path,
            &session,
            Some(json!({ "reason": REASON })),
        )
        .await;
    assert_eq!(refusal(&missing), (404, "NOT_FOUND"));
    // Someone in a workspace learns nothing.
    assert_eq!(
        refusal(&because(&site, &outsider.session, MEMBER, "suspend").await),
        (404, "NOT_FOUND")
    );

    // Each needs a confirmed identity.
    // Within the idle limit of a staff session; confirming lasts 15 minutes.
    site.clock.advance(Duration::minutes(16));
    for step in ["suspend", "end-sessions"] {
        let reply = because(&site, &session, MEMBER, step).await;
        assert_eq!(refusal(&reply), (403, "NOT_CONFIRMED"), "{step}");
    }
    let reply = roles(&site, &session, MEMBER, &["platform_auditor"]).await;
    assert_eq!(refusal(&reply), (403, "NOT_CONFIRMED"));
    site.close().await;
}

/// Past the code: the database refuses what D-193 forbids, whatever the API does.
#[tokio::test]
async fn the_database_keeps_an_owner_and_nobody_changes_their_own_access() {
    let site = Site::open().await;
    owner(&site).await;
    colleague(&site, ADMIN, &["super_administrator"]).await;
    colleague(&site, SECOND, &["platform_owner"]).await;
    let pool = &site.database.pool;
    let me = site.user_id(ADMIN).await;
    let first = site.user_id(OWNER).await.0;
    let second = site.user_id(SECOND).await.0;

    // Nobody raises, ends or suspends their own access.
    for statement in [
        "INSERT INTO staff_roles (user_id, role) SELECT current_user_id(), 'platform_owner'",
        "INSERT INTO staff_suspensions (user_id, suspended_by, reason)
         SELECT current_user_id(), current_user_id(), 'x'",
    ] {
        let mut tx = StaffTx::begin(pool, me).await.unwrap();
        let error = sqlx::query(statement)
            .execute(tx.connection())
            .await
            .unwrap_err();
        assert_eq!(code(&error), "42501", "{statement}: {error}");
    }
    let mut tx = StaffTx::begin(pool, me).await.unwrap();
    let gone = sqlx::query("DELETE FROM staff_roles WHERE user_id = current_user_id()")
        .execute(tx.connection())
        .await
        .unwrap();
    assert_eq!(gone.rows_affected(), 0);
    drop(tx);

    // One owner may go while another stays; the last may not.
    let mut tx = StaffTx::begin(pool, me).await.unwrap();
    sqlx::query(
        "INSERT INTO staff_suspensions (user_id, suspended_by, reason)
         VALUES ($1, current_user_id(), 'x')",
    )
    .bind(second)
    .execute(tx.connection())
    .await
    .unwrap();
    for statement in [
        "DELETE FROM staff_roles WHERE user_id = $1 AND role = 'platform_owner'",
        "INSERT INTO staff_suspensions (user_id, suspended_by, reason)
         VALUES ($1, current_user_id(), 'x')",
    ] {
        sqlx::query("SAVEPOINT attempt")
            .execute(tx.connection())
            .await
            .unwrap();
        let error = sqlx::query(statement)
            .bind(first)
            .execute(tx.connection())
            .await
            .unwrap_err();
        assert_eq!(code(&error), "23514", "{statement}: {error}");
        sqlx::query("ROLLBACK TO SAVEPOINT attempt")
            .execute(tx.connection())
            .await
            .unwrap();
    }
    drop(tx);

    // A suspended member has no staff access, in the database as well.
    site.database
        .as_admin(format!(
            "INSERT INTO staff_suspensions (user_id, suspended_by, reason)
             VALUES ('{}', '{first}', 'x')",
            me.0
        ))
        .await;
    assert!(StaffTx::begin(pool, me).await.is_err());
    site.close().await;
}
