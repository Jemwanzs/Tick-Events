//! The tenant register and Organizer 360 (P04-M3 part 1, D-198), through HTTP and
//! past it, against real PostgreSQL: masked for every staff role, refused to everyone
//! else, and every full address recorded (ADR 0010).

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_core::id::TenantId;
use tickevents_tenancy::{StaffTx, TenantTx, UserTx};
use uuid::Uuid;

use crate::{
    accounts::{Reply, Site},
    approvals::colleague,
    staff::{get, owner, refusal},
    workspaces::{create, someone},
};

const FIRST: &str = "amara@harbour.test";
const SECOND: &str = "bo@summit.test";
const REASON: &str = "The owner asked for help by phone";

async fn reveal(site: &Site, session: &str, tenant: &str, owner: &str, reason: &str) -> Reply {
    let path = format!("staff/tenants/{tenant}/owner-email");
    let body = json!({ "owner": owner, "reason": reason });
    site.call(Method::POST, &path, session, Some(body)).await
}

fn names(reply: &Reply) -> Vec<&str> {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn every_staff_role_sees_the_register_masked_and_nobody_else_sees_it() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let amara = someone(&site, FIRST).await;
    let bo = someone(&site, SECOND).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    create(&site, &bo, "Summit Live").await;

    let list = get(&site, "staff/tenants", &finance).await;
    assert_eq!(names(&list), ["Harbour Events", "Summit Live"]);
    assert_eq!(list.body["total"], 2);
    assert_eq!(list.body["size"], 50);
    let first = &list.body["items"][0];
    assert_eq!(first["id"], harbour.as_str());
    assert_eq!(first["state"], "draft");
    assert_eq!(first["members"], 1);
    assert_eq!(first["owner"]["email"], "a•••@harbour.test");
    assert!(!list.body.to_string().contains(FIRST), "{}", list.body);
    assert!(!list.body.to_string().contains(SECOND), "{}", list.body);

    // Search, filter and order.
    let found = get(&site, "staff/tenants?search=harb", &session).await;
    assert_eq!(names(&found), ["Harbour Events"]);
    let none = get(&site, "staff/tenants?state=active", &session).await;
    assert_eq!(names(&none), Vec::<&str>::new());
    assert_eq!(none.body["total"], 0);
    let newest = get(&site, "staff/tenants?sort=created", &session).await;
    assert_eq!(names(&newest), ["Summit Live", "Harbour Events"]);
    let later = get(&site, "staff/tenants?page=2", &session).await;
    assert_eq!(names(&later), Vec::<&str>::new());
    for (query, field) in [("state=gone", "state"), ("sort=size", "sort")] {
        let wrong = get(&site, &format!("staff/tenants?{query}"), &session).await;
        assert_eq!(refusal(&wrong), (422, "NOT_VALID"), "{query}");
        assert_eq!(wrong.body["errors"][0]["field"], field);
    }
    let unreadable = get(&site, "staff/tenants?page=none", &session).await;
    assert_eq!(refusal(&unreadable), (400, "MALFORMED"));

    // Organizer 360.
    let profile = get(&site, &format!("staff/tenants/{harbour}"), &finance).await;
    assert_eq!(profile.status, StatusCode::OK, "{}", profile.body);
    assert_eq!(profile.body["tenant"]["name"], "Harbour Events");
    assert_eq!(
        profile.body["people"],
        json!({ "active": 1, "suspended": 0, "owners": 1, "administrators": 0, "invitations": 0 })
    );
    assert_eq!(profile.body["owners"][0]["email"], "a•••@harbour.test");
    let missing = format!("staff/tenants/{}", Uuid::now_v7());
    assert_eq!(refusal(&get(&site, &missing, &finance).await).0, 404);

    // A workspace owner, however senior there, finds nothing here.
    for path in [
        "staff/tenants".to_owned(),
        format!("staff/tenants/{harbour}"),
        format!("staff/tenants/{harbour}/history"),
    ] {
        let reply = get(&site, &path, &amara.session).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    let owner_id = site.user_id(FIRST).await.0.to_string();
    let reply = reveal(&site, &amara.session, &harbour, &owner_id, REASON).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    site.close().await;
}

#[tokio::test]
async fn a_full_address_needs_the_right_and_a_reason_and_is_always_recorded() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let amara = someone(&site, FIRST).await;
    let bo = someone(&site, SECOND).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let summit = create(&site, &bo, "Summit Live").await;
    let amara_id = site.user_id(FIRST).await.0.to_string();

    // Without the right, or without a reason, nothing is shown.
    let reply = reveal(&site, &finance, &harbour, &amara_id, REASON).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = reveal(&site, &support, &harbour, &amara_id, "  ").await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    assert_eq!(reply.body["errors"][0]["code"], "REQUIRED");
    // Only an active owner of that workspace.
    let reply = reveal(&site, &support, &summit, &amara_id, REASON).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));

    let reply = reveal(&site, &support, &harbour, &amara_id, REASON).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["email"], FIRST);

    let history = get(&site, &format!("staff/tenants/{harbour}/history"), &session).await;
    assert_eq!(history.status, StatusCode::OK, "{}", history.body);
    let items = history.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "{}", history.body);
    assert_eq!(items[0]["action"], "tenant.contact_revealed");
    assert_eq!(items[0]["by"], "Ana");
    assert_eq!(items[0]["reason"], REASON);
    assert_eq!(items[0]["changes"], json!({ "owner": amara_id }));
    let other = get(&site, &format!("staff/tenants/{summit}/history"), &session).await;
    assert_eq!(other.body["items"], json!([]));
    site.close().await;
}

#[tokio::test]
async fn reveals_are_limited_per_person() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let amara = someone(&site, FIRST).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let amara_id = site.user_id(FIRST).await.0.to_string();
    for _ in 0..100 {
        let reply = reveal(&site, &session, &harbour, &amara_id, REASON).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    }
    let reply = reveal(&site, &session, &harbour, &amara_id, REASON).await;
    assert_eq!(refusal(&reply), (429, "TOO_MANY_ATTEMPTS"));
    site.close().await;
}

/// The database half (ADR 0010): outside a staff transaction the functions answer with
/// nothing, whoever asks.
#[tokio::test]
async fn the_console_functions_answer_only_in_a_staff_transaction() {
    let site = Site::open().await;
    owner(&site).await;
    let amara = someone(&site, FIRST).await;
    let harbour: Uuid = create(&site, &amara, "Harbour Events")
        .await
        .parse()
        .unwrap();
    let amara_id = site.user_id(FIRST).await;
    let staff_id = site.user_id(crate::staff::OWNER).await;

    async fn answers(connection: &mut sqlx::PgConnection, tenant: Uuid, owner: Uuid) -> Value {
        let tenants: i64 = sqlx::query_scalar("SELECT count(*) FROM console_tenants()")
            .fetch_one(&mut *connection)
            .await
            .unwrap();
        let people: i64 = sqlx::query_scalar("SELECT count(*) FROM console_tenant_people($1)")
            .bind(tenant)
            .fetch_one(&mut *connection)
            .await
            .unwrap();
        let owners: i64 = sqlx::query_scalar("SELECT count(*) FROM console_tenant_owners($1)")
            .bind(tenant)
            .fetch_one(&mut *connection)
            .await
            .unwrap();
        let email: Option<String> =
            sqlx::query_scalar("SELECT console_reveal_owner_email($1, $2, 'curious', $3, NULL)")
                .bind(tenant)
                .bind(owner)
                .bind(Uuid::now_v7())
                .fetch_one(&mut *connection)
                .await
                .unwrap();
        json!([tenants, people, owners, email])
    }

    // No transaction of anyone's.
    let mut plain = site.database.pool.acquire().await.unwrap();
    assert_eq!(
        answers(&mut plain, harbour, amara_id.0).await,
        json!([0, 0, 0, null])
    );
    drop(plain);
    // The workspace's own owner, in their workspace and outside it.
    let mut inside = TenantTx::begin(&site.database.pool, amara_id, TenantId(harbour))
        .await
        .unwrap();
    assert_eq!(
        answers(inside.connection(), harbour, amara_id.0).await,
        json!([0, 0, 0, null])
    );
    drop(inside);
    let mut own = UserTx::begin(&site.database.pool, amara_id).await.unwrap();
    assert_eq!(
        answers(own.connection(), harbour, amara_id.0).await,
        json!([0, 0, 0, null])
    );
    drop(own);
    // Staff work, which also writes the record of the reveal.
    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    assert_eq!(
        answers(staff.connection(), harbour, amara_id.0).await,
        json!([1, 1, 1, FIRST])
    );
    let recorded: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM platform_events
          WHERE action = 'tenant.contact_revealed' AND target_id = $1 AND reason = 'curious'",
    )
    .bind(harbour)
    .fetch_one(staff.connection())
    .await
    .unwrap();
    assert_eq!(recorded, 1);
    // Masked even in staff work, whatever the query asks.
    let email: String =
        sqlx::query_scalar("SELECT owner_email FROM console_tenants() WHERE id = $1")
            .bind(harbour)
            .fetch_one(staff.connection())
            .await
            .unwrap();
    assert_eq!(email, "a•••@harbour.test");
    drop(staff);
    site.close().await;
}
