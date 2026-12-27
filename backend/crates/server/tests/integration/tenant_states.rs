//! States set by staff (P04-M3 part 2, D-199), through HTTP and past it, against real
//! PostgreSQL: a security suspension applies at once, an administrative one waits for a
//! second person, lifting it is immediate, and every move is recorded, written into the
//! workspace's own history and sent to its owners.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_core::id::TenantId;
use tickevents_tenancy::{StaffTx, TenantTx};
use uuid::Uuid;

use crate::{
    accounts::{Reply, Site},
    approvals::colleague,
    staff::{OWNER, get, owner, refusal},
    workspaces::{Someone, create, someone},
};

const FIRST: &str = "amara@harbour.test";
const REASON: &str = "Reports of tickets sold for events that do not exist";

async fn suspend(site: &Site, session: &str, tenant: &str, kind: &str) -> Reply {
    let path = format!("staff/tenants/{tenant}/suspend");
    let body = json!({ "kind": kind, "reason": REASON });
    site.call(Method::POST, &path, session, Some(body)).await
}

async fn restore(site: &Site, session: &str, tenant: &str) -> Reply {
    let path = format!("staff/tenants/{tenant}/restore");
    let body = json!({ "reason": "The owner secured their account" });
    site.call(Method::POST, &path, session, Some(body)).await
}

async fn decide(site: &Site, session: &str, request: &str, step: &str) -> Reply {
    let path = format!("staff/approvals/{request}/{step}");
    let body = (step != "carry-out").then(|| json!({}));
    site.call(Method::POST, &path, session, body).await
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

/// A workspace that is open for business, as P05 will make one.
async fn active(site: &Site, who: &Someone, name: &str) -> String {
    let tenant = create(site, who, name).await;
    let sql = format!("UPDATE tenants SET status = 'active' WHERE id = '{tenant}'");
    site.database.as_admin(sql).await;
    tenant
}

async fn opens(site: &Site, who: &Someone, tenant: &str) -> StatusCode {
    let path = format!("workspaces/{tenant}");
    site.call(Method::GET, &path, &who.session, None)
        .await
        .status
}

/// What the workspace's own history shows, oldest first.
async fn workspace_history(site: &Site, who: &Someone, tenant: &str) -> Vec<Value> {
    let user = site.user_id(who.email).await;
    let tenant = TenantId(tenant.parse().unwrap());
    let mut tx = TenantTx::begin_even_archived(&site.database.pool, user, tenant)
        .await
        .unwrap();
    sqlx::query_scalar::<_, Value>(
        "SELECT jsonb_build_object('action', action, 'by', actor_user_id, 'reason', reason,
                                   'changes', changes)
           FROM audit_events WHERE action LIKE 'workspace.%suspended' ORDER BY id",
    )
    .fetch_all(tx.connection())
    .await
    .unwrap()
}

#[tokio::test]
async fn a_security_suspension_stops_the_workspace_at_once_and_lifting_it_opens_it() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let amara = someone(&site, FIRST).await;
    let harbour = active(&site, &amara, "Harbour Events").await;
    assert_eq!(opens(&site, &amara, &harbour).await, StatusCode::OK);

    let reply = suspend(&site, &session, &harbour, "security").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body, json!({ "outcome": "done" }));
    // The next request of a member finds nothing.
    assert_eq!(opens(&site, &amara, &harbour).await, StatusCode::NOT_FOUND);

    let seen = profile(&site, &session, &harbour).await;
    assert_eq!(seen["tenant"]["state"], "suspended");
    assert_eq!(seen["suspension"]["kind"], "security");
    assert!(seen.get("requestId").is_none(), "{seen}");
    let record = newest(&site, &session, &harbour).await;
    assert_eq!(record["action"], "tenant.suspended");
    assert_eq!(record["by"], "Ana");
    assert_eq!(record["reason"], REASON);
    assert_eq!(
        record["changes"],
        json!({ "state": { "from": "active", "to": "suspended" }, "kind": "security", "notices": 1 })
    );
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:?}");
    assert!(mail[0].contains("A workspace is suspended"), "{}", mail[0]);
    assert!(mail[0].contains("Harbour Events"), "{}", mail[0]);
    // The staff member's reason stays with the staff.
    assert!(!mail[0].contains(REASON), "{}", mail[0]);

    // Suspended twice: the second finds it changed.
    let again = suspend(&site, &session, &harbour, "security").await;
    assert_eq!(refusal(&again), (409, "STALE_VERSION"));

    let reply = restore(&site, &session, &harbour).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(opens(&site, &amara, &harbour).await, StatusCode::OK);
    let seen = profile(&site, &session, &harbour).await;
    assert_eq!(seen["tenant"]["state"], "active");
    assert!(seen.get("suspension").is_none(), "{seen}");
    let record = newest(&site, &session, &harbour).await;
    assert_eq!(record["action"], "tenant.restored");
    assert_eq!(
        record["changes"],
        json!({ "state": { "from": "suspended", "to": "active" }, "notices": 1 })
    );
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:?}");
    assert!(mail[0].contains("A workspace is open again"), "{}", mail[0]);
    let again = restore(&site, &session, &harbour).await;
    assert_eq!(refusal(&again), (409, "STALE_VERSION"));

    // The workspace sees both moves, by Tick'Events and without a reason.
    let history = workspace_history(&site, &amara, &harbour).await;
    assert_eq!(
        history,
        [
            json!({ "action": "workspace.suspended", "by": null, "reason": null,
                    "changes": { "state": { "from": "active", "to": "suspended" } } }),
            json!({ "action": "workspace.unsuspended", "by": null, "reason": null,
                    "changes": { "state": { "from": "suspended", "to": "active" } } }),
        ]
    );
    site.close().await;
}

#[tokio::test]
async fn an_administrative_suspension_waits_for_a_second_person() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (admin, _) = colleague(&site, "admin@example.test", &["super_administrator"]).await;
    let amara = someone(&site, FIRST).await;
    let harbour = active(&site, &amara, "Harbour Events").await;
    site.mail().await;

    let reply = suspend(&site, &admin, &harbour, "administrative").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["outcome"], "requested", "{}", reply.body);
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    // Nothing changes yet, and the request shows on Organizer 360.
    assert_eq!(opens(&site, &amara, &harbour).await, StatusCode::OK);
    let seen = profile(&site, &session, &harbour).await;
    assert_eq!(seen["tenant"]["state"], "active");
    assert_eq!(seen["requestId"], request.as_str());
    let twice = suspend(&site, &session, &harbour, "administrative").await;
    assert_eq!(refusal(&twice), (409, "REQUEST_OPEN"));

    let asked = get(&site, &format!("staff/approvals/{request}"), &session).await;
    assert_eq!(asked.body["kind"], "tenant.suspend");
    assert_eq!(asked.body["targetKind"], "tenant");
    assert_eq!(
        asked.body["change"],
        json!({
            "state": { "from": "active", "to": "suspended" },
            "kind": "administrative",
            "name": "Harbour Events",
        })
    );
    // The platform owner is told of the request; the workspace is not, yet.
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:?}");
    assert!(
        mail[0].contains("A request waits for a decision"),
        "{}",
        mail[0]
    );

    let reply = decide(&site, &session, &request, "approve").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let reply = decide(&site, &admin, &request, "carry-out").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["status"], "carried_out");
    assert_eq!(opens(&site, &amara, &harbour).await, StatusCode::NOT_FOUND);
    let seen = profile(&site, &session, &harbour).await;
    assert_eq!(seen["suspension"]["kind"], "administrative");
    assert!(seen.get("requestId").is_none(), "{seen}");
    let record = newest(&site, &session, &harbour).await;
    assert_eq!(record["action"], "tenant.suspended");
    assert_eq!(record["by"], "Ana");
    assert_eq!(record["changes"]["approval"], request.as_str());
    assert_eq!(record["changes"]["kind"], "administrative");
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:?}");
    assert!(mail[0].contains("A workspace is suspended"), "{}", mail[0]);
    site.close().await;
}

#[tokio::test]
async fn an_approved_suspension_fails_when_the_workspace_changed_meanwhile() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (admin, _) = colleague(&site, "admin@example.test", &["super_administrator"]).await;
    let amara = someone(&site, FIRST).await;
    let harbour = active(&site, &amara, "Harbour Events").await;

    let reply = suspend(&site, &admin, &harbour, "administrative").await;
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    decide(&site, &session, &request, "approve").await;
    // A security suspension never waits for an open request.
    let reply = suspend(&site, &session, &harbour, "security").await;
    assert_eq!(reply.body["outcome"], "done", "{}", reply.body);
    let reply = decide(&site, &admin, &request, "carry-out").await;
    assert_eq!(refusal(&reply), (409, "TARGET_CHANGED"));
    let record = newest(&site, &session, &harbour).await;
    assert_eq!(record["changes"]["kind"], "security");
    site.close().await;
}

#[tokio::test]
async fn suspending_needs_the_right_a_kind_a_reason_and_a_state_that_allows_it() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (security, _) =
        colleague(&site, "security@example.test", &["security_administrator"]).await;
    let amara = someone(&site, FIRST).await;
    let draft = create(&site, &amara, "Harbour Draft").await;
    let harbour = active(&site, &amara, "Harbour Events").await;

    // Seeing the register is not enough.
    let reply = suspend(&site, &security, &harbour, "security").await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = restore(&site, &security, &harbour).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    // A workspace owner finds nothing here, even for their own workspace.
    for reply in [
        suspend(&site, &amara.session, &harbour, "security").await,
        restore(&site, &amara.session, &harbour).await,
    ] {
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    }

    let path = format!("staff/tenants/{harbour}/suspend");
    let reply = site
        .call(Method::POST, &path, &session, Some(json!({})))
        .await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    let fields: Vec<_> = reply.body["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|error| {
            (
                error["field"].as_str().unwrap(),
                error["code"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(fields, [("kind", "REQUIRED"), ("reason", "REQUIRED")]);
    let reply = suspend(&site, &session, &harbour, "punitive").await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    assert_eq!(reply.body["errors"][0]["field"], "kind");
    let path = format!("staff/tenants/{harbour}/restore");
    let reply = site
        .call(
            Method::POST,
            &path,
            &session,
            Some(json!({ "reason": " " })),
        )
        .await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));

    // A draft is not suspended, and a missing workspace is missing.
    let reply = suspend(&site, &session, &draft, "security").await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    let reply = restore(&site, &session, &harbour).await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    let missing = Uuid::now_v7().to_string();
    let reply = suspend(&site, &session, &missing, "security").await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    let reply = restore(&site, &session, &missing).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    assert_eq!(
        profile(&site, &session, &harbour).await["tenant"]["state"],
        "active"
    );
    site.close().await;
}

/// The database half (ADR 0010): outside a staff transaction the function changes
/// nothing, and inside one it makes only the two staff moves.
#[tokio::test]
async fn the_state_function_moves_only_in_staff_work_and_only_as_staff_may() {
    let site = Site::open().await;
    owner(&site).await;
    let amara = someone(&site, FIRST).await;
    let harbour: Uuid = active(&site, &amara, "Harbour Events")
        .await
        .parse()
        .unwrap();
    let amara_id = site.user_id(FIRST).await;
    let staff_id = site.user_id(OWNER).await;

    async fn set(
        connection: &mut sqlx::PgConnection,
        tenant: Uuid,
        from: &str,
        to: &str,
        kind: Option<&str>,
    ) -> Result<Option<i32>, sqlx::Error> {
        sqlx::query_scalar(
            "SELECT console_set_tenant_state($1, $2, $3, $4, 'checking', NULL, $5, NULL)",
        )
        .bind(tenant)
        .bind(from)
        .bind(to)
        .bind(kind)
        .bind(Uuid::now_v7())
        .fetch_one(connection)
        .await
    }

    // The workspace's own owner, in their workspace: nothing happens.
    let mut inside = TenantTx::begin(&site.database.pool, amara_id, TenantId(harbour))
        .await
        .unwrap();
    let told = set(
        inside.connection(),
        harbour,
        "active",
        "suspended",
        Some("security"),
    )
    .await
    .unwrap();
    assert_eq!(told, None);
    drop(inside);
    let mut plain = site.database.pool.acquire().await.unwrap();
    let told = set(&mut plain, harbour, "active", "suspended", Some("security"))
        .await
        .unwrap();
    assert_eq!(told, None);
    drop(plain);

    // Staff work: no other move, no move without its kind, no move from a state it
    // is not in.
    for (from, to, kind) in [
        ("active", "closed", None),
        ("active", "archived", None),
        ("active", "suspended", None),
        ("active", "suspended", Some("commercial")),
        ("suspended", "active", Some("security")),
        ("suspended", "closed", None),
    ] {
        let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
        let error = set(staff.connection(), harbour, from, to, kind)
            .await
            .unwrap_err();
        let code = error.as_database_error().and_then(|e| e.code());
        assert_eq!(code.as_deref(), Some("23514"), "{from} to {to}");
    }
    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    let told = set(staff.connection(), harbour, "suspended", "active", None)
        .await
        .unwrap();
    assert_eq!(told, None, "not suspended, so nothing to lift");
    let told = set(
        staff.connection(),
        harbour,
        "active",
        "suspended",
        Some("security"),
    )
    .await
    .unwrap();
    assert_eq!(told, Some(1));
    drop(staff);
    site.close().await;
}
