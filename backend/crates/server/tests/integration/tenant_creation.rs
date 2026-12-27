//! Controlled creation of workspaces (P04-M3 part 3, D-291), through HTTP and past it,
//! against real PostgreSQL: staff set up a draft workspace, its owner arrives only by
//! invitation, a retry makes nothing twice, and a failure leaves nothing behind.

use axum::http::{Method, StatusCode};
use secrecy::ExposeSecret;
use serde_json::{Value, json};
use sqlx::Connection;
use tickevents_core::id::TenantId;
use tickevents_tenancy::{StaffTx, TenantTx};
use uuid::Uuid;

use crate::{
    accounts::{Reply, Site, link_in},
    approvals::colleague,
    staff::{OWNER, get, owner, refusal},
    workspaces::{create, someone},
};

const FIRST: &str = "amara@harbour.test";
const SECOND: &str = "baraka@harbour.test";
const REASON: &str = "Signed up by phone; agreement on file";

async fn make(site: &Site, session: &str, name: &str, email: &str, key: Uuid) -> Reply {
    let body = json!({ "name": name, "email": email, "reason": REASON, "key": key });
    site.call(Method::POST, "staff/tenants", session, Some(body))
        .await
}

async fn made(site: &Site, session: &str, name: &str, email: &str) -> String {
    let reply = make(site, session, name, email, Uuid::now_v7()).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["id"].as_str().unwrap().to_owned()
}

async fn invite_again(site: &Site, session: &str, tenant: &str, email: &str) -> Reply {
    let path = format!("staff/tenants/{tenant}/owner-invitation");
    let body = json!({ "email": email, "reason": "The first invitation expired" });
    site.call(Method::POST, &path, session, Some(body)).await
}

async fn profile(site: &Site, session: &str, tenant: &str) -> Value {
    let reply = get(site, &format!("staff/tenants/{tenant}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn newest(site: &Site, session: &str, tenant: &str) -> Value {
    let reply = get(site, &format!("staff/tenants/{tenant}/history"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["items"][0].clone()
}

async fn accept(site: &Site, session: &str, token: &str) -> Reply {
    let body = Some(json!({ "token": token }));
    site.call(Method::POST, "invitations/accept", session, body)
        .await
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

fn fields(reply: &Reply) -> Vec<(String, String)> {
    reply.body["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|error| {
            (
                error["field"].as_str().unwrap().to_owned(),
                error["code"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[tokio::test]
async fn staff_set_up_a_draft_workspace_and_the_invited_owner_takes_it() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let key = Uuid::now_v7();

    let reply = make(&site, &session, "Harbour Events", FIRST, key).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let harbour = reply.body["id"].as_str().unwrap().to_owned();
    // Sent again, as a browser does after a lost answer: the same workspace, no second.
    let again = make(&site, &session, "Harbour Events", FIRST, key).await;
    assert_eq!(again.status, StatusCode::CREATED, "{}", again.body);
    assert_eq!(again.body["id"], harbour.as_str());

    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    assert!(
        mail[0].contains("Your Tick'Events workspace is ready"),
        "{}",
        mail[0]
    );
    assert!(mail[0].contains("Harbour Events"), "{}", mail[0]);
    assert!(!mail[0].contains(REASON), "{}", mail[0]);
    let token = link_in(&mail[0], "invitation");

    let seen = profile(&site, &session, &harbour).await;
    assert_eq!(seen["tenant"]["state"], "draft");
    assert_eq!(seen["tenant"]["members"], 0);
    assert!(seen["tenant"].get("owner").is_none(), "{seen}");
    assert_eq!(seen["ownerInvitation"]["email"], "a•••@harbour.test");
    assert_eq!(seen["people"]["invitations"], 1);
    let record = newest(&site, &session, &harbour).await;
    assert_eq!(record["action"], "tenant.created");
    assert_eq!(record["by"], "Ana");
    assert_eq!(record["reason"], REASON);
    assert_eq!(record["changes"]["key"], key.to_string());
    let sql = format!("SELECT count(*) FROM tenants WHERE id = '{harbour}'");
    assert_eq!(count(&site, &sql).await, 1);

    // The owner proves the address with their own account and two-step sign-in.
    let amara = someone(&site, FIRST).await;
    let reply = site
        .post("invitations/open", json!({ "token": token }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["workspaceName"], "Harbour Events");
    let reply = accept(&site, &amara.session, &token).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["workspaceId"], harbour.as_str());

    let path = format!("workspaces/{harbour}");
    let opened = site.call(Method::GET, &path, &amara.session, None).await;
    assert_eq!(opened.status, StatusCode::OK, "{}", opened.body);
    let permissions = opened.body["permissions"].as_array().unwrap();
    assert!(
        permissions.contains(&json!("tenant.members.invite")),
        "{permissions:?}"
    );

    let seen = profile(&site, &session, &harbour).await;
    assert_eq!(seen["people"]["owners"], 1);
    assert_eq!(seen["owners"][0]["email"], "a•••@harbour.test");
    assert!(seen.get("ownerInvitation").is_none(), "{seen}");
    // The workspace lists the invitation as sent by Tick'Events.
    let path = format!("workspaces/{harbour}/invitations");
    let listed = site.call(Method::GET, &path, &amara.session, None).await;
    assert_eq!(listed.status, StatusCode::OK, "{}", listed.body);
    let first = &listed.body["items"][0];
    assert_eq!(first["status"], "accepted");
    assert_eq!(first["fromPlatform"], true);
    assert_eq!(first["invitedBy"], "");

    // Its own history: Tick'Events made it and invited its owner, without a name.
    let user = site.user_id(FIRST).await;
    let tenant = TenantId(harbour.parse().unwrap());
    let mut tx = TenantTx::begin(&site.database.pool, user, tenant)
        .await
        .unwrap();
    let history = sqlx::query_scalar::<_, Value>(
        "SELECT jsonb_build_object('action', action, 'by', actor_user_id)
           FROM audit_events ORDER BY id",
    )
    .fetch_all(tx.connection())
    .await
    .unwrap();
    drop(tx);
    assert_eq!(history.len(), 3, "{history:#?}");
    assert_eq!(
        history[0],
        json!({ "action": "workspace.created", "by": null })
    );
    assert_eq!(
        history[1],
        json!({ "action": "invitation.sent", "by": null })
    );
    assert_eq!(history[2]["action"], "member.joined");

    // It has its owner now: nobody else is invited to own it.
    let reply = invite_again(&site, &session, &harbour, SECOND).await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    site.close().await;
}

#[tokio::test]
async fn inviting_the_owner_again_replaces_the_invitation_before() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let harbour = made(&site, &session, "Harbour Events", FIRST).await;
    let first = site.link("invitation").await;
    assert_eq!(
        profile(&site, &session, &harbour).await["ownerInvitation"]["expired"],
        false
    );
    // A week on, nobody has accepted it.
    let sql = format!(
        "UPDATE invitations SET sent_at = now() - interval '8 days',
                                expires_at = now() - interval '1 day'
          WHERE tenant_id = '{harbour}'"
    );
    site.database.as_admin(sql).await;
    let seen = profile(&site, &session, &harbour).await;
    assert_eq!(seen["ownerInvitation"]["expired"], true);
    assert_eq!(seen["people"]["invitations"], 0);

    // A corrected address. The first link stops working.
    let reply = invite_again(&site, &session, &harbour, SECOND).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    assert!(mail[0].contains(SECOND), "{}", mail[0]);
    let second = link_in(&mail[0], "invitation");

    let amara = someone(&site, FIRST).await;
    let reply = accept(&site, &amara.session, &first).await;
    assert_eq!(refusal(&reply), (422, "LINK_NOT_VALID"));
    let seen = profile(&site, &session, &harbour).await;
    assert_eq!(seen["ownerInvitation"]["email"], "b•••@harbour.test");
    assert_eq!(seen["people"]["invitations"], 1);
    let record = newest(&site, &session, &harbour).await;
    assert_eq!(record["action"], "tenant.owner_invited");
    assert_eq!(record["reason"], "The first invitation expired");

    // Someone else's account cannot use the link for another address.
    let reply = accept(&site, &amara.session, &second).await;
    assert_eq!(refusal(&reply), (403, "OTHER_ADDRESS"));
    let baraka = someone(&site, SECOND).await;
    let reply = accept(&site, &baraka.session, &second).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(
        profile(&site, &session, &harbour).await["people"]["owners"],
        1
    );
    site.close().await;
}

#[tokio::test]
async fn creating_needs_the_right_the_details_and_no_twin_awaiting_its_owner() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (security, _) =
        colleague(&site, "security@example.test", &["security_administrator"]).await;
    let amara = someone(&site, FIRST).await;
    let own = create(&site, &amara, "Amara's Own").await;

    // Seeing the register is not enough; a workspace owner finds nothing here.
    let reply = make(&site, &security, "Harbour Events", FIRST, Uuid::now_v7()).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = invite_again(&site, &security, &own, FIRST).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = make(
        &site,
        &amara.session,
        "Harbour Events",
        FIRST,
        Uuid::now_v7(),
    )
    .await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));

    let body = json!({ "key": Uuid::now_v7() });
    let reply = site
        .call(Method::POST, "staff/tenants", &session, Some(body))
        .await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    let expected = [
        ("name", "REQUIRED"),
        ("email", "REQUIRED"),
        ("reason", "REQUIRED"),
    ];
    let expected: Vec<_> = expected
        .iter()
        .map(|(field, code)| ((*field).to_owned(), (*code).to_owned()))
        .collect();
    assert_eq!(fields(&reply), expected);
    let reply = make(
        &site,
        &session,
        "Harbour Events",
        "not an address",
        Uuid::now_v7(),
    )
    .await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    assert_eq!(
        fields(&reply),
        [("email".to_owned(), "NOT_VALID".to_owned())]
    );
    let long = "x".repeat(201);
    let reply = make(&site, &session, &long, FIRST, Uuid::now_v7()).await;
    assert_eq!(fields(&reply), [("name".to_owned(), "TOO_LONG".to_owned())]);

    // A second workspace of the same name for an address that has not accepted the
    // first is a duplicate; another name is not.
    made(&site, &session, "Harbour Events", SECOND).await;
    site.mail().await;
    let reply = make(&site, &session, " harbour events ", SECOND, Uuid::now_v7()).await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    assert_eq!(
        fields(&reply),
        [("name".to_owned(), "ALREADY_PENDING".to_owned())]
    );
    made(&site, &session, "Harbour Festival", SECOND).await;

    // A workspace with an owner, and a missing one, take no owner invitation.
    let reply = invite_again(&site, &session, &own, SECOND).await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    let missing = Uuid::now_v7().to_string();
    let reply = invite_again(&site, &session, &missing, SECOND).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    site.close().await;
}

/// The database half (ADR 0010): outside staff work the functions do nothing, the
/// application cannot send an invitation in Tick'Events' name, and a creation that
/// fails part-way leaves nothing behind (P04-A4).
#[tokio::test]
async fn the_creation_function_works_only_for_staff_and_all_or_nothing() {
    let site = Site::open().await;
    owner(&site).await;
    let amara = someone(&site, FIRST).await;
    let own: Uuid = create(&site, &amara, "Amara's Own").await.parse().unwrap();
    let amara_id = site.user_id(FIRST).await;
    let staff_id = site.user_id(OWNER).await;

    async fn call(
        connection: &mut sqlx::PgConnection,
        tenant: Uuid,
        email: &str,
    ) -> Result<Option<Uuid>, sqlx::Error> {
        sqlx::query_scalar(
            "SELECT console_create_tenant($1, 'Harbour Events', $2, $3, now() + interval '7 days',
                                          'checking', $4, $5, NULL)",
        )
        .bind(tenant)
        .bind(email)
        .bind(Uuid::now_v7())
        .bind(Uuid::now_v7())
        .bind(Uuid::now_v7())
        .fetch_one(connection)
        .await
    }

    // A workspace owner, in their workspace, and a plain connection: nothing happens.
    let tenant = Uuid::now_v7();
    let mut inside = TenantTx::begin(&site.database.pool, amara_id, TenantId(own))
        .await
        .unwrap();
    assert_eq!(
        call(inside.connection(), tenant, FIRST).await.unwrap(),
        None
    );
    // Nor can the application write an invitation without a sender.
    let error = sqlx::query(
        "INSERT INTO invitations (id, tenant_id, email, invited_by, sent_at, expires_at)
         VALUES ($1, $2, $3, NULL, now(), now() + interval '1 day')",
    )
    .bind(Uuid::now_v7())
    .bind(own)
    .bind(SECOND)
    .execute(inside.connection())
    .await
    .unwrap_err();
    let code = error.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("42501"));
    drop(inside);
    let mut plain = site.database.pool.acquire().await.unwrap();
    assert_eq!(call(&mut plain, tenant, FIRST).await.unwrap(), None);
    drop(plain);

    // In staff work, an address that fails the check stops everything: no workspace,
    // no invitation, no email, no record.
    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    let error = call(staff.connection(), tenant, "nobody")
        .await
        .unwrap_err();
    let code = error.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("23514"));
    drop(staff);
    for sql in [
        format!("SELECT count(*) FROM tenants WHERE id = '{tenant}'"),
        format!("SELECT count(*) FROM invitations WHERE tenant_id = '{tenant}'"),
    ] {
        assert_eq!(count(&site, &sql).await, 0, "{sql}");
    }
    let sql = format!("SELECT count(*) FROM platform_events WHERE target_id = '{tenant}'");
    assert_eq!(count(&site, &sql).await, 0);
    let sql = format!("SELECT count(*) FROM jobs WHERE tenant_id = '{tenant}'");
    assert_eq!(count(&site, &sql).await, 0);
    site.close().await;
}
