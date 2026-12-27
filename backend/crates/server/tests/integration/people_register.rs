//! The register of people (P04-M3 part 4, D-292), through HTTP and past it, against
//! real PostgreSQL: every account is listed masked, a full address needs a reason that
//! is recorded, and restricting, restoring and signing out an account take effect at
//! the next request, tell the person, and never touch a staff account.

use axum::http::{Method, StatusCode};
use secrecy::ExposeSecret;
use serde_json::{Value, json};
use sqlx::Connection;
use tickevents_core::id::TenantId;
use tickevents_tenancy::{StaffTx, TenantTx};
use uuid::Uuid;

use crate::{
    accounts::{PASSWORD, Reply, Site},
    approvals::colleague,
    second_step::app_code,
    staff::{OWNER, get, owner, refusal},
    workspaces::{Someone, create, someone},
};

const FIRST: &str = "amara@harbour.test";
const REASON: &str = "The owner reported the account taken over";

async fn act(site: &Site, session: &str, person: &str, what: &str) -> Reply {
    let path = format!("staff/people/{person}/{what}");
    site.call(
        Method::POST,
        &path,
        session,
        Some(json!({ "reason": REASON })),
    )
    .await
}

async fn profile(site: &Site, session: &str, person: &str) -> Value {
    let reply = get(site, &format!("staff/people/{person}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn newest(site: &Site, session: &str, person: &str) -> Value {
    let reply = get(site, &format!("staff/people/{person}/history"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["items"][0].clone()
}

/// Signs in with the password and a fresh code; answers the status.
async fn signs_in(site: &Site, who: &Someone) -> StatusCode {
    let body =
        json!({ "email": who.email, "password": PASSWORD, "code": app_code(site, &who.secret) });
    let status = site.post("sessions", body).await.status;
    site.clock.advance(time::Duration::seconds(30));
    status
}

/// Counted past every policy.
async fn count(site: &Site, sql: &str) -> i64 {
    let url = site.database.admin_url();
    let mut connection = sqlx::PgConnection::connect(url.expose_secret())
        .await
        .unwrap();
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(&mut connection)
        .await
        .unwrap()
}

#[tokio::test]
async fn staff_who_may_read_see_every_account_masked_and_find_one_by_its_address() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let amara = someone(&site, FIRST).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let amara_id = site.user_id(FIRST).await.0.to_string();

    let all = get(&site, "staff/people", &support).await;
    assert_eq!(all.status, StatusCode::OK, "{}", all.body);
    assert_eq!(all.body["total"], 4);
    let emails: Vec<_> = all.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["email"].as_str().unwrap().to_owned())
        .collect();
    assert!(emails.iter().all(|email| email.contains('•')), "{emails:?}");
    assert!(!all.body.to_string().contains(FIRST));

    // A whole address finds its account, still masked; part of one finds nothing.
    let found = get(&site, "staff/people?search=AMARA@harbour.test", &support).await;
    assert_eq!(found.body["total"], 1, "{}", found.body);
    assert_eq!(found.body["items"][0]["email"], "a•••@harbour.test");
    let part = get(&site, "staff/people?search=harbour.test", &support).await;
    assert_eq!(part.body["total"], 0, "{}", part.body);
    let people = get(&site, "staff/people?staff=false", &support).await;
    assert_eq!(people.body["total"], 1, "{}", people.body);
    let bad = get(&site, "staff/people?state=gone", &support).await;
    assert_eq!(refusal(&bad), (422, "NOT_VALID"));

    let seen = profile(&site, &support, &amara_id).await;
    assert_eq!(seen["person"]["state"], "active");
    assert_eq!(seen["person"]["secondStep"], true);
    assert_eq!(seen["person"]["staff"], false);
    assert_eq!(seen["person"]["memberships"], 1);
    assert!(seen["sessions"].as_i64().unwrap() >= 1, "{seen}");
    assert_eq!(seen["workspaces"][0]["id"], harbour.as_str());
    assert_eq!(seen["workspaces"][0]["membership"], "active");
    assert_eq!(seen["workspaces"][0]["owner"], true);
    assert!(!seen.to_string().contains(FIRST));

    // A role without the register, and someone who is not staff, find nothing to read.
    let reply = get(&site, "staff/people", &finance).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = get(&site, &format!("staff/people/{amara_id}"), &amara.session).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    let missing = Uuid::now_v7().to_string();
    let reply = get(&site, &format!("staff/people/{missing}"), &session).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    site.close().await;
}

#[tokio::test]
async fn a_full_address_needs_the_right_and_a_reason_and_is_recorded() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (super_admin, _) = colleague(&site, "super@example.test", &["super_administrator"]).await;
    someone(&site, FIRST).await;
    let amara_id = site.user_id(FIRST).await.0.to_string();
    let path = format!("staff/people/{amara_id}/email");

    let reply = site
        .call(
            Method::POST,
            &path,
            &super_admin,
            Some(json!({ "reason": REASON })),
        )
        .await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = site
        .call(
            Method::POST,
            &path,
            &session,
            Some(json!({ "reason": " " })),
        )
        .await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    let reply = act(&site, &session, &amara_id, "email").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["email"], FIRST);
    let record = newest(&site, &session, &amara_id).await;
    assert_eq!(record["action"], "user.contact_revealed");
    assert_eq!(record["reason"], REASON);
    site.close().await;
}

#[tokio::test]
async fn restricting_stops_the_account_at_once_and_restoring_lets_it_back() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let amara = someone(&site, FIRST).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let amara_id = site.user_id(FIRST).await.0.to_string();

    let reply = act(&site, &session, &amara_id, "restrict").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply.body["sessions"].as_i64().unwrap() >= 1,
        "{}",
        reply.body
    );
    // Their next request finds no session, and they cannot sign in.
    assert_eq!(site.status(&amara.session).await, StatusCode::UNAUTHORIZED);
    assert_ne!(signs_in(&site, &amara).await, StatusCode::NO_CONTENT);

    let seen = profile(&site, &session, &amara_id).await;
    assert_eq!(seen["person"]["state"], "restricted");
    assert!(seen["restrictedSince"].is_string(), "{seen}");
    assert_eq!(seen["sessions"], 0);
    // The workspace membership is the workspace's, and stays as it was.
    assert_eq!(seen["workspaces"][0]["membership"], "active");
    let record = newest(&site, &session, &amara_id).await;
    assert_eq!(record["action"], "user.restricted");
    assert_eq!(record["by"], "Ana");
    assert_eq!(record["reason"], REASON);
    assert_eq!(
        record["changes"]["status"],
        json!({ "from": "active", "to": "restricted" })
    );
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    assert!(
        mail[0].contains("Your Tick'Events account is restricted"),
        "{}",
        mail[0]
    );
    assert!(!mail[0].contains(REASON), "{}", mail[0]);

    let again = act(&site, &session, &amara_id, "restrict").await;
    assert_eq!(refusal(&again), (409, "STALE_VERSION"));

    let reply = act(&site, &session, &amara_id, "restore").await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(
        profile(&site, &session, &amara_id).await["person"]["state"],
        "active"
    );
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    assert!(
        mail[0].contains("Your Tick'Events account works again"),
        "{}",
        mail[0]
    );
    assert_eq!(signs_in(&site, &amara).await, StatusCode::NO_CONTENT);
    site.mail().await;
    let again = act(&site, &session, &amara_id, "restore").await;
    assert_eq!(refusal(&again), (409, "STALE_VERSION"));

    // The person's own activity says what happened, and the workspace saw nothing.
    let sql = format!(
        "SELECT count(*) FROM account_events WHERE user_id = '{amara_id}'
            AND action IN ('account.restricted', 'account.restored')"
    );
    assert_eq!(count(&site, &sql).await, 2);
    let mut tx = TenantTx::begin(
        &site.database.pool,
        site.user_id(FIRST).await,
        TenantId(harbour.parse().unwrap()),
    )
    .await
    .unwrap();
    let seen = sqlx::query_scalar::<_, i64>(
        "SELECT count(*) FROM audit_events WHERE action LIKE 'account.%' OR action LIKE 'user.%'",
    )
    .fetch_one(tx.connection())
    .await
    .unwrap();
    drop(tx);
    assert_eq!(seen, 0);
    site.close().await;
}

#[tokio::test]
async fn signing_out_ends_every_session_and_keeps_the_account() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let amara = someone(&site, FIRST).await;
    let amara_id = site.user_id(FIRST).await.0.to_string();

    let reply = act(&site, &session, &amara_id, "sign-out").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["sessions"], 1);
    assert_eq!(site.status(&amara.session).await, StatusCode::UNAUTHORIZED);
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    assert!(
        mail[0].contains("Your Tick'Events account was signed out"),
        "{}",
        mail[0]
    );
    assert_eq!(
        profile(&site, &session, &amara_id).await["person"]["state"],
        "active"
    );
    assert_eq!(
        newest(&site, &session, &amara_id).await["action"],
        "user.signed_out"
    );
    assert_eq!(signs_in(&site, &amara).await, StatusCode::NO_CONTENT);
    site.close().await;
}

#[tokio::test]
async fn changing_an_account_needs_the_right_a_reason_and_an_account_that_is_not_staff() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let (security, _) =
        colleague(&site, "security@example.test", &["security_administrator"]).await;
    someone(&site, FIRST).await;
    let amara_id = site.user_id(FIRST).await.0.to_string();
    let owner_id = site.user_id(OWNER).await.0.to_string();

    // Support reads the register but changes nothing.
    for what in ["restrict", "restore", "sign-out"] {
        let reply = act(&site, &support, &amara_id, what).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{what}");
    }
    // Staff accounts are managed under Staff, by the rules of D-193 and D-194.
    for what in ["restrict", "sign-out"] {
        let reply = act(&site, &security, &owner_id, what).await;
        assert_eq!(refusal(&reply), (409, "STAFF_ACCOUNT"), "{what}");
    }
    let path = format!("staff/people/{amara_id}/restrict");
    let reply = site
        .call(Method::POST, &path, &session, Some(json!({})))
        .await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    assert_eq!(reply.body["errors"][0]["field"], "reason");
    let missing = Uuid::now_v7().to_string();
    let reply = act(&site, &session, &missing, "restrict").await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    // A security administrator may.
    let reply = act(&site, &security, &amara_id, "restrict").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    site.close().await;
}

/// The database half (ADR 0010): outside staff work the functions change nothing, and
/// inside one they never touch a staff account and make only the two changes.
#[tokio::test]
async fn the_account_functions_work_only_for_staff_and_never_on_staff() {
    let site = Site::open().await;
    owner(&site).await;
    let amara = someone(&site, FIRST).await;
    let harbour: Uuid = create(&site, &amara, "Harbour Events")
        .await
        .parse()
        .unwrap();
    let amara_id = site.user_id(FIRST).await;
    let staff_id = site.user_id(OWNER).await;

    async fn set(
        connection: &mut sqlx::PgConnection,
        person: Uuid,
        from: &str,
        to: &str,
    ) -> Result<Option<i32>, sqlx::Error> {
        sqlx::query_scalar("SELECT console_set_user_status($1, $2, $3, 'checking', $4, NULL)")
            .bind(person)
            .bind(from)
            .bind(to)
            .bind(Uuid::now_v7())
            .fetch_one(connection)
            .await
    }

    let mut inside = TenantTx::begin(&site.database.pool, amara_id, TenantId(harbour))
        .await
        .unwrap();
    assert_eq!(
        set(inside.connection(), amara_id.0, "active", "disabled")
            .await
            .unwrap(),
        None
    );
    let ended: Option<i32> =
        sqlx::query_scalar("SELECT console_end_user_sessions($1, 'checking', $2, NULL)")
            .bind(amara_id.0)
            .bind(Uuid::now_v7())
            .fetch_one(inside.connection())
            .await
            .unwrap();
    assert_eq!(ended, None);
    drop(inside);

    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    for (from, to) in [
        ("active", "deleted"),
        ("disabled", "disabled"),
        ("active", "active"),
    ] {
        let error = set(staff.connection(), amara_id.0, from, to)
            .await
            .unwrap_err();
        let code = error.as_database_error().and_then(|e| e.code());
        assert_eq!(code.as_deref(), Some("23514"), "{from} to {to}");
        drop(staff);
        staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    }
    // A staff account, even the caller's own, is left alone.
    assert_eq!(
        set(staff.connection(), staff_id.0, "active", "disabled")
            .await
            .unwrap(),
        None
    );
    let ended: Option<i32> =
        sqlx::query_scalar("SELECT console_end_user_sessions($1, 'checking', $2, NULL)")
            .bind(staff_id.0)
            .bind(Uuid::now_v7())
            .fetch_one(staff.connection())
            .await
            .unwrap();
    assert_eq!(ended, None);
    drop(staff);
    let sql = "SELECT count(*) FROM users WHERE status = 'disabled'";
    assert_eq!(count(&site, sql).await, 0);
    site.close().await;
}
