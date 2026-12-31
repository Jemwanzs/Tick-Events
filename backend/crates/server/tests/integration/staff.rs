//! The boundary around the people who run Tick'Events itself, through HTTP and past it,
//! against real PostgreSQL.

use axum::http::{Method, StatusCode};
use secrecy::SecretString;
use serde_json::{Value, json};
use tickevents_core::id::TimeOrderedIds;
use tickevents_core::{clock::SystemClock, id::TenantId};
use tickevents_server::db;
use tickevents_staff::{AppointError, Permission, Role, appoint_first_owner};
use tickevents_tenancy::{AccessError, StaffTx, TenantTx, UserTx};
use time::Duration;
use uuid::Uuid;

use crate::{
    accounts::{PASSWORD, Reply, Site, link_in},
    second_step::{app_code, enable, prepare, turn_on},
    tenancy::{code, count},
    workspaces::{Team, create, someone},
};

pub(crate) const OWNER: &str = "platform@example.test";
const ROUTES: [&str; 3] = ["staff/access", "staff/audit", "staff/members"];

pub(crate) fn refusal(reply: &Reply) -> (u16, &str) {
    (
        reply.status.as_u16(),
        reply.body["code"].as_str().unwrap_or_default(),
    )
}

/// The command, with the login that this address uses.
async fn appoint_with(site: &Site, url: SecretString, email: &str) -> Result<(), AppointError> {
    let wait = std::time::Duration::from_secs(30);
    let pool = db::connect(&url, 1.try_into().unwrap(), wait)
        .await
        .unwrap();
    let ids = TimeOrderedIds::new(SystemClock);
    let done = appoint_first_owner(&pool, email, &*site.clock, &ids).await;
    pool.close().await;
    done
}

async fn appoint(site: &Site, email: &str) -> Result<(), AppointError> {
    appoint_with(site, site.database.migrator_url(), email).await
}

pub(crate) async fn get(site: &Site, path: &str, session: &str) -> Reply {
    site.call(Method::GET, path, session, None).await
}

pub(crate) async fn sign_in(site: &Site, email: &str, secret: &[u8], stay: bool) -> Reply {
    let body = json!({
        "email": email, "password": PASSWORD, "code": app_code(site, secret), "staySignedIn": stay
    });
    let reply = site.post("sessions", body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    site.clock.advance(Duration::seconds(30));
    reply
}

/// The platform owner, signed in, and the secret of their app.
pub(crate) async fn owner(site: &Site) -> (String, Vec<u8>) {
    let session = site.member(OWNER).await;
    let (secret, _) = turn_on(site, &session).await;
    appoint(site, OWNER).await.unwrap();
    site.mail().await;
    let session = sign_in(site, OWNER, &secret, false).await.cookie();
    (session, secret)
}

/// Replaces someone's roles past every rule. Changing them is part of P04.
pub(crate) async fn set_roles(site: &Site, email: &str, roles: &[&str]) {
    let user = site.user_id(email).await.0;
    let mut sql = format!("DELETE FROM staff_roles WHERE user_id = '{user}';");
    for role in roles {
        sql += &format!("INSERT INTO staff_roles (user_id, role) VALUES ('{user}', '{role}');");
    }
    site.database.as_admin(sql).await;
}

#[tokio::test]
async fn only_a_protected_account_outside_any_workspace_becomes_the_owner() {
    let site = Site::open().await;
    assert!(matches!(
        appoint(&site, OWNER).await,
        Err(AppointError::NoAccount)
    ));
    site.register(OWNER, PASSWORD).await;
    assert!(matches!(
        appoint(&site, OWNER).await,
        Err(AppointError::NotConfirmed)
    ));
    let token = link_in(&site.mail().await[0], "confirm-email");
    let body = json!({ "token": token, "password": PASSWORD });
    let session = site
        .post("email-verifications/confirm", body)
        .await
        .cookie();
    assert!(matches!(
        appoint(&site, OWNER).await,
        Err(AppointError::NoSecondStep)
    ));
    let (secret, _) = turn_on(&site, &session).await;
    site.mail().await;

    // Someone who runs a workspace, and someone who left one.
    let member = someone(&site, "member@example.test").await;
    let workspace = create(&site, &member, "North").await;
    turn_on(&site, &member.session).await;
    site.mail().await;
    for state in ["active", "ended"] {
        let sql =
            format!("UPDATE memberships SET status = '{state}' WHERE tenant_id = '{workspace}'");
        site.database.as_admin(sql).await;
        assert!(matches!(
            appoint(&site, member.email).await,
            Err(AppointError::Member)
        ));
    }

    // A disabled account, and then the one that fits. Capitals make no difference.
    let disable =
        |status: &str| format!("UPDATE users SET status = '{status}' WHERE email = '{OWNER}'");
    site.database.as_admin(disable("disabled")).await;
    assert!(matches!(
        appoint(&site, OWNER).await,
        Err(AppointError::Disabled)
    ));
    site.database.as_admin(disable("active")).await;
    for path in ROUTES {
        assert_eq!(
            refusal(&get(&site, path, &session).await),
            (404, "NOT_FOUND")
        );
    }
    appoint(&site, " Platform@Example.test ").await.unwrap();

    // Told once, signed out everywhere, and kept in both histories.
    assert_eq!(site.status(&session).await, StatusCode::UNAUTHORIZED);
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    let start = format!("To: {OWNER}\nSubject: Your account is now a staff account\n");
    assert!(mail[0].starts_with(&start), "{}", mail[0]);
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    let access = get(&site, "staff/access", &session).await.body;
    assert_eq!(
        access,
        json!({
            "roles": ["platform_owner"],
            "permissions": [
                "platform.audit.read", "platform.approvals.review", "platform.settings.manage",
                "platform.staff.read", "platform.staff.manage", "platform.tenants.read",
                "platform.tenants.create", "platform.tenants.suspend", "platform.tenants.restore", "platform.users.read",
                "platform.users.restrict", "platform.users.reveal", "platform.markets.manage",
                "platform.markets.activate", "platform.integrations.configure",
                "platform.plans.read", "platform.plans.create", "platform.plans.publish",
                "platform.subscriptions.manage", "platform.features.manage",
                "platform.discounts.request", "platform.discounts.approve",
                "platform.legal.manage", "platform.verification.review",
                "platform.verification.approve", "platform.support.manage"
            ]
        })
    );
    let trail = get(&site, "staff/audit", &session).await.body;
    assert_eq!(trail["items"].as_array().unwrap().len(), 1);
    assert_eq!(trail["more"], false);
    let record = &trail["items"][0];
    assert_eq!(record["action"], "staff.appointed");
    assert_eq!(record["by"], Value::Null);
    assert_eq!(record["targetName"], "Ana");
    assert_eq!(
        record["changes"],
        json!({ "role": { "from": null, "to": "platform_owner" } })
    );
    let own = get(&site, "account/activity", &session)
        .await
        .body
        .to_string();
    assert!(own.contains("account.became_staff"));

    // Only ever the first one.
    let second = site.member("second@example.test").await;
    turn_on(&site, &second).await;
    assert!(matches!(
        appoint(&site, "second@example.test").await,
        Err(AppointError::OwnerExists)
    ));
    site.close().await;
}

#[tokio::test]
async fn two_commands_at_once_appoint_one_owner() {
    let site = Site::open().await;
    for email in [OWNER, "second@example.test"] {
        let session = site.member(email).await;
        turn_on(&site, &session).await;
        site.mail().await;
    }
    let (one, two) = tokio::join!(appoint(&site, OWNER), appoint(&site, "second@example.test"));
    assert!(one.is_ok() != two.is_ok(), "{one:?} {two:?}");
    let refused = one.err().or(two.err());
    assert!(matches!(refused, Some(AppointError::OwnerExists)));
    site.close().await;
}

/// The owner of a workspace gets the answer of an address that does not exist.
#[tokio::test]
async fn nobody_else_learns_that_staff_routes_exist() {
    let team = Team::new().await;
    let site = &team.site;
    turn_on(site, &team.owner.session).await;
    let account = get(site, "account", &team.owner.session).await;
    assert_eq!(account.body["staff"], json!(false));
    let missing = get(site, "staff/nothing", &team.owner.session).await;
    for path in ROUTES {
        assert_eq!(refusal(&get(site, path, "").await), (401, "NOT_SIGNED_IN"));
        for query in ["", "?before=x"] {
            let path = format!("{path}{query}");
            let reply = get(site, &path, &team.owner.session).await;
            assert_eq!(refusal(&reply), refusal(&missing), "{path}");
            assert_eq!(reply.body["title"], missing.body["title"]);
        }
    }
    team.site.close().await;
}

#[tokio::test]
async fn each_role_reaches_only_what_it_allows() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let staff = |reply: Reply| reply.body["staff"].clone();
    assert_eq!(staff(get(&site, "account", &session).await), json!(true));
    // The database keeps an active platform owner (D-193): someone else is one while
    // this owner's roles change.
    crate::approvals::colleague(&site, "keeper@example.test", &["platform_owner"]).await;
    for role in Role::ALL {
        set_roles(&site, OWNER, &[role.key()]).await;
        let access = get(&site, "staff/access", &session).await;
        assert_eq!(access.body["roles"], json!([role.key()]));
        let expected = if role.allows(Permission::AuditRead) {
            (200, "")
        } else {
            (403, "NOT_ALLOWED")
        };
        let reply = get(&site, "staff/audit", &session).await;
        assert_eq!(refusal(&reply), expected, "{role:?}");
    }
    let readers = Role::ALL.map(|role| role.allows(Permission::AuditRead));
    assert_eq!(
        readers,
        [true, false, false, true, false, false, false, true]
    );
    let reply = get(&site, "staff/audit?before=x", &session).await;
    assert_eq!(refusal(&reply), (400, "MALFORMED"));

    // A disabled account is out, also where the session was checked a moment before.
    let user = site.user_id(OWNER).await;
    let status = |to: &str| format!("UPDATE users SET status = '{to}' WHERE email = '{OWNER}'");
    site.database.as_admin(status("disabled")).await;
    let refused = StaffTx::begin(&site.database.pool, user).await;
    assert!(matches!(refused, Err(AccessError::NotFound)));
    site.database.as_admin(status("active")).await;

    // And a lost role, with the next request. The account then no longer offers the console.
    set_roles(&site, OWNER, &[]).await;
    assert_eq!(staff(get(&site, "account", &session).await), json!(false));
    for path in ROUTES {
        assert_eq!(
            refusal(&get(&site, path, &session).await),
            (404, "NOT_FOUND")
        );
    }
    site.close().await;
}

#[tokio::test]
async fn staff_never_go_without_a_second_step() {
    let site = Site::open().await;
    let (session, secret) = owner(&site).await;
    let step = "account/second-step";
    let reply = site.call(Method::DELETE, step, &session, None).await;
    assert_eq!(refusal(&reply), (409, "STAFF_ACCOUNT"));
    let reply = site.sign_in(OWNER, PASSWORD).await;
    assert_eq!(refusal(&reply), (401, "SECOND_STEP_NEEDED"));

    // Past the API as well.
    let user = site.user_id(OWNER).await;
    for statement in [
        "DELETE FROM user_factors",
        "UPDATE user_factors SET enabled_at = NULL",
        "UPDATE users SET email_verified_at = NULL",
    ] {
        let mut tx = UserTx::begin(&site.database.pool, user).await.unwrap();
        let error = sqlx::query(statement)
            .execute(tx.connection())
            .await
            .unwrap_err();
        assert_eq!(code(&error), "23514", "{statement}: {error}");
    }

    // A new phone takes over directly.
    let new = prepare(&site, &session).await;
    let reply = enable(&site, &session, &app_code(&site, &new)).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_ne!(new, secret);
    assert_eq!(get(&site, ROUTES[0], &session).await.status, StatusCode::OK);
    site.close().await;
}

#[tokio::test]
async fn staff_belong_to_no_workspace() {
    let team = Team::new().await;
    let (session, _) = owner(&team.site).await;
    let body = Some(json!({ "name": "Mine" }));
    let reply = team
        .site
        .call(Method::POST, "workspaces", &session, body)
        .await;
    assert_eq!(refusal(&reply), (409, "STAFF_ACCOUNT"));

    let body = json!({ "email": OWNER, "roles": ["administrator"] });
    let reply = team
        .call(&team.owner, Method::POST, "/invitations", Some(body))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let mail = team.site.mail().await;
    let token = link_in(&mail[0], "invitation");
    let body = Some(json!({ "token": token }));
    let path = "invitations/accept";
    let reply = team.site.call(Method::POST, path, &session, body).await;
    assert_eq!(refusal(&reply), (409, "STAFF_ACCOUNT"));
    let path = format!("workspaces/{}", team.id);
    assert_eq!(
        refusal(&get(&team.site, &path, &session).await),
        (404, "NOT_FOUND")
    );

    // Past the API as well, and without naming the account a customer either.
    let user = team.site.user_id(OWNER).await;
    let tenant = TenantId(Uuid::now_v7());
    let made = TenantTx::create(
        &team.site.database.pool,
        user,
        tenant,
        Uuid::now_v7(),
        "Mine",
    );
    assert!(matches!(made.await, Err(AccessError::Staff)));
    team.site.close().await;
}

/// D-130: 30 minutes without use, 12 hours at most.
#[tokio::test]
async fn staff_sessions_are_short() {
    let site = Site::open().await;
    let (_, secret) = owner(&site).await;
    let reply = sign_in(&site, OWNER, &secret, true).await;
    let cookie = reply.headers["set-cookie"].to_str().unwrap();
    assert!(!cookie.contains("Max-Age"), "{cookie}");
    let idle = reply.cookie();
    let used = sign_in(&site, OWNER, &secret, false).await.cookie();

    site.clock.advance(Duration::minutes(28));
    assert_eq!(site.status(&used).await, StatusCode::OK);
    site.clock.advance(Duration::minutes(2));
    assert_eq!(site.status(&idle).await, StatusCode::UNAUTHORIZED);
    let list = get(&site, "sessions", &used).await.body;
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    let devices = get(&site, "account/devices", &used).await.body;
    assert_eq!(devices["items"][0]["sessionCount"], 1);

    for _ in 0..23 {
        site.clock.advance(Duration::minutes(29));
        assert_eq!(site.status(&used).await, StatusCode::OK);
    }
    site.clock.advance(Duration::minutes(25));
    assert_eq!(site.status(&used).await, StatusCode::UNAUTHORIZED);
    site.close().await;
}

/// Whoever takes over the application cannot make anyone staff, nor touch the trail.
#[tokio::test]
async fn the_application_cannot_appoint_or_forge() {
    let site = Site::open().await;
    owner(&site).await;
    let someone = site.member("someone@example.test").await;
    turn_on(&site, &someone).await;
    let user = site.user_id("someone@example.test").await;
    // Only accepting an invitation makes someone staff. `staff_invitations.rs` tests it.
    let mut tx = UserTx::begin(&site.database.pool, user).await.unwrap();
    let error = sqlx::query("UPDATE users SET is_staff = true")
        .execute(tx.connection())
        .await
        .unwrap_err();
    assert_eq!(code(&error), "23514", "{error}");
    drop(tx);
    for statement in [
        "INSERT INTO staff_roles (user_id, role) SELECT id, 'platform_owner' FROM users",
        "UPDATE staff_roles SET role = 'platform_owner'",
        "INSERT INTO platform_events (id, action, target_kind, target_id)
         SELECT id, 'a.b', 'user', id FROM users",
        "UPDATE platform_events SET action = 'a.b'",
        "DELETE FROM platform_events",
        "TRUNCATE platform_events",
    ] {
        let mut tx = UserTx::begin(&site.database.pool, user).await.unwrap();
        let error = sqlx::query(statement)
            .execute(tx.connection())
            .await
            .unwrap_err();
        assert_eq!(code(&error), "42501", "{statement}: {error}");
    }
    // Outside a staff transaction no role is in reach to remove.
    let mut tx = UserTx::begin(&site.database.pool, user).await.unwrap();
    let removed = sqlx::query("DELETE FROM staff_roles")
        .execute(tx.connection())
        .await
        .unwrap();
    assert_eq!(removed.rows_affected(), 0);
    drop(tx);
    let wrong_login = appoint_with(&site, site.database.app_url(), "someone@example.test").await;
    assert!(matches!(wrong_login, Err(AppointError::Database(_))));

    // Claiming to act as staff shows nothing to someone without a role.
    let mut tx = UserTx::begin(&site.database.pool, user).await.unwrap();
    sqlx::query("SELECT set_config('app.staff', 'on', true)")
        .execute(tx.connection())
        .await
        .unwrap();
    assert_eq!(count(tx.connection(), "platform_events").await, 0);
    assert_eq!(count(tx.connection(), "staff_roles").await, 0);
    assert_eq!(count(tx.connection(), "users").await, 1);
    drop(tx);
    let refused = StaffTx::begin(&site.database.pool, user).await;
    assert!(matches!(refused, Err(AccessError::NotFound)));

    // And staff reach customers in neither kind of transaction.
    let owner = site.user_id(OWNER).await;
    let mut own = UserTx::begin(&site.database.pool, owner).await.unwrap();
    assert_eq!(count(own.connection(), "platform_events").await, 0);
    drop(own);
    let mut staff = StaffTx::begin(&site.database.pool, owner).await.unwrap();
    assert_eq!(count(staff.connection(), "platform_events").await, 1);
    for table in ["users", "staff_roles"] {
        assert_eq!(count(staff.connection(), table).await, 1, "{table}");
    }
    for table in ["tenants", "memberships", "audit_events", "invitations"] {
        assert_eq!(count(staff.connection(), table).await, 0, "{table}");
    }
    drop(staff);
    site.close().await;
}
