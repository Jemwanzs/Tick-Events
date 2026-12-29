//! Discounts (P04-M5 part 4b, P005 §19, D-324), through HTTP and past it, against real
//! PostgreSQL: every discount waits for a second person, applies only once carried out,
//! never changes its terms, ends early only forward, feeds quotes in the order of the
//! calculator for its plan, country or workspace, is recorded in the platform's history
//! and the workspace's, stays out of every other workspace's reach, and is open only to
//! the staff whose roles allow it.

use axum::http::StatusCode;
use serde_json::{Value, json};
use tickevents_core::id::TenantId;
use tickevents_tenancy::{StaffTx, TenantTx, UserTx};
use uuid::Uuid;

use crate::{
    accounts::{Reply, Site},
    approvals::colleague,
    markets::prepared,
    plans::{REASON, codes, create_plan, decide, enable, pairs, post, publish},
    staff::{OWNER, get, owner, refusal},
    workspaces::{create, someone},
};

const FIRST: &str = "amara@harbour.test";
const OTHER: &str = "kofi@coast.test";

/// Asks for a discount for the `growth` plan with these terms on top.
async fn ask(site: &Site, session: &str, terms: Value) -> Reply {
    let mut body = json!({
        "description": "Offer for the first organizers",
        "applies": "subscription",
        "kind": "percent",
        "value": 1000,
        "planReference": "growth",
        "reason": REASON,
    });
    for (key, value) in terms.as_object().unwrap() {
        body[key] = value.clone();
    }
    post(site, session, "staff/discounts", body).await
}

/// Asks, approves as `checker` and carries out as `maker`; answers the discount's id.
async fn granted(site: &Site, maker: &str, checker: &str, terms: Value) -> String {
    let reply = ask(site, maker, terms).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    let reply = decide(site, checker, &request, "approve").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let reply = decide(site, maker, &request, "carry-out").await;
    assert_eq!(reply.body["status"], "carried_out", "{}", reply.body);
    reply.body["targetId"].as_str().unwrap().to_owned()
}

async fn discount(site: &Site, session: &str, id: &str) -> Value {
    let reply = get(site, &format!("staff/discounts/{id}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn end(site: &Site, session: &str, id: &str, version: i64) -> Reply {
    let body = json!({ "version": version, "reason": REASON });
    post(site, session, &format!("staff/discounts/{id}/end"), body).await
}

async fn count(connection: &mut sqlx::PgConnection, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(connection).await.unwrap()
}

async fn quote(site: &Site, session: &str, plan: &str, version: &str, body: Value) -> Reply {
    let path = format!("staff/plans/{plan}/versions/{version}/quote");
    post(site, session, &path, body).await
}

#[tokio::test]
async fn every_discount_waits_for_a_second_person_and_feeds_quotes() {
    let site = Site::open().await;
    let amara = someone(&site, FIRST).await;
    let (session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    enable(&site, &session, &["UGX", "GHS", "BHD"]).await;
    let (plan, version) = create_plan(&site, &session, "growth").await;
    publish(&site, &session, &finance, &plan, &version).await;

    // What cannot be accepted, each with its field.
    let reply = post(&site, &session, "staff/discounts", json!({})).await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("applies", "REQUIRED"),
            ("description", "REQUIRED"),
            ("kind", "NOT_VALID"),
            ("reason", "REQUIRED"),
            ("reference", "REQUIRED"),
            ("target", "REQUIRED"),
        ])
    );
    let reply = ask(
        &site,
        &session,
        json!({ "reference": "launch", "value": 10001, "planReference": null }),
    )
    .await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("reference", "NOT_VALID"),
            ("target", "REQUIRED"),
            ("value", "NOT_VALID"),
        ])
    );
    let reply = ask(
        &site,
        &session,
        json!({ "reference": "LAUNCH", "kind": "amount", "value": 500 }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("currency", "REQUIRED")]));
    let reply = ask(
        &site,
        &session,
        json!({ "reference": "LAUNCH", "country": "GB", "tenantId": harbour }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("target", "NOT_VALID")]));
    let reply = ask(
        &site,
        &session,
        json!({ "reference": "LAUNCH", "planReference": "nothing" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("planReference", "NOT_FOUND")]));
    // More off than the published price is a mistake shown at once.
    let reply = ask(
        &site,
        &session,
        json!({ "reference": "LAUNCH", "kind": "amount", "value": 25001, "currency": "GHS" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("value", "ABOVE_PRICE")]));

    // Asking adds it pending; nothing applies before a second person approves.
    let reply = ask(
        &site,
        &session,
        json!({ "reference": "LAUNCH", "priority": 5 }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let launch = reply.body["id"].as_str().unwrap().to_owned();
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    let reply = ask(&site, &session, json!({ "reference": "LAUNCH" })).await;
    assert_eq!(codes(&reply), pairs(&[("reference", "ALREADY_EXISTS")]));
    let seen = discount(&site, &session, &launch).await;
    assert_eq!(seen["state"], "pending");
    assert_eq!(seen["requestId"], request.as_str());
    assert_eq!(seen["basisPoints"], 1000);
    assert_eq!(seen["reason"], REASON);
    let recorded = json!({ "currency": "GHS", "rounding": "half_up", "recorded": true });
    let reply = quote(&site, &session, &plan, &version, recorded.clone()).await;
    assert_eq!(reply.body["subscription"]["total"], 25000, "{}", reply.body);
    assert_eq!(reply.body["recorded"], json!([]));

    // The person who asked does not approve it while someone else can.
    let reply = decide(&site, &session, &request, "approve").await;
    assert_eq!(refusal(&reply), (403, "OWN_REQUEST"));
    let reply = decide(&site, &finance, &request, "approve").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(discount(&site, &session, &launch).await["state"], "pending");
    let reply = decide(&site, &session, &request, "carry-out").await;
    assert_eq!(reply.body["status"], "carried_out", "{}", reply.body);
    let seen = discount(&site, &session, &launch).await;
    assert_eq!(seen["state"], "in_force");
    assert_eq!(seen["version"], 2);
    assert!(seen["approvedAt"].is_string());

    // In force, it feeds the quote; without `recorded`, the quote is as before.
    let reply = quote(&site, &session, &plan, &version, recorded.clone()).await;
    assert_eq!(
        reply.body["subscription"]["lines"],
        json!([{ "reference": "LAUNCH", "amount": 2500 }])
    );
    assert_eq!(reply.body["subscription"]["total"], 22500);
    assert_eq!(reply.body["recorded"], json!(["LAUNCH"]));
    let plain = json!({ "currency": "GHS", "rounding": "half_up" });
    let reply = quote(&site, &session, &plan, &version, plain).await;
    assert_eq!(reply.body["subscription"]["total"], 25000);
    let mut clash = recorded.clone();
    clash["discounts"] = json!([
        { "reference": "LAUNCH", "applies": "subscription", "kind": "amount", "value": 5 }
    ]);
    let reply = quote(&site, &session, &plan, &version, clash).await;
    assert_eq!(codes(&reply), pairs(&[("discounts", "REFERENCE_REPEATED")]));

    // One for a single workspace applies only when quoting for it, and in the order of
    // the calculator: LAUNCH comes first and does not stack, so LOYAL is left out.
    let loyal = granted(
        &site,
        &session,
        &finance,
        json!({
            "reference": "LOYAL", "kind": "amount", "value": 1000, "currency": "GHS",
            "stacks": true, "priority": 1, "tenantId": harbour,
        }),
    )
    .await;
    assert_eq!(
        discount(&site, &session, &loyal).await["tenantName"],
        "Harbour Events"
    );
    let mut for_harbour = recorded.clone();
    for_harbour["tenantId"] = json!(harbour);
    let reply = quote(&site, &session, &plan, &version, for_harbour.clone()).await;
    assert_eq!(reply.body["recorded"], json!(["LAUNCH", "LOYAL"]));
    assert_eq!(reply.body["subscription"]["leftOut"], json!(["LOYAL"]));
    assert_eq!(reply.body["subscription"]["total"], 22500);
    let reply = quote(&site, &session, &plan, &version, recorded.clone()).await;
    assert_eq!(reply.body["recorded"], json!(["LAUNCH"]));

    // One for a country, on the fee of a ticket, whatever the plan.
    prepared(&site, &session).await;
    granted(
        &site,
        &session,
        &finance,
        json!({
            "reference": "GB-FEES", "applies": "ticket_fee", "value": 5000,
            "planReference": null, "country": "GB",
        }),
    )
    .await;
    let mut for_gb = recorded.clone();
    for_gb["country"] = json!("GB");
    for_gb["ticketPrice"] = json!(25050);
    let reply = quote(&site, &session, &plan, &version, for_gb.clone()).await;
    assert_eq!(
        reply.body["ticket"]["percentagePart"], 626,
        "{}",
        reply.body
    );
    assert_eq!(
        reply.body["ticket"]["fee"]["lines"],
        json!([{ "reference": "GB-FEES", "amount": 313 }])
    );
    assert_eq!(reply.body["ticket"]["fee"]["total"], 313);
    let mut both = for_gb;
    both["tenantId"] = json!(harbour);
    let reply = quote(&site, &session, &plan, &version, both).await;
    assert_eq!(codes(&reply), pairs(&[("for", "NOT_VALID")]));

    // Ending brings the end forward; the terms never change.
    let reply = end(&site, &session, &launch, 1).await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    let reply = end(&site, &session, &launch, 2).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let seen = discount(&site, &session, &launch).await;
    assert_eq!(seen["state"], "ended");
    let reply = end(&site, &session, &launch, 3).await;
    assert_eq!(codes(&reply), pairs(&[("state", "NOT_APPROVED")]));
    let reply = quote(&site, &session, &plan, &version, for_harbour).await;
    assert_eq!(reply.body["recorded"], json!(["LOYAL"]));
    assert_eq!(reply.body["subscription"]["total"], 24000);
    let staff_id = site.user_id(OWNER).await;
    for sql in [
        "UPDATE commercial_adjustments SET basis_points = 5000",
        "UPDATE commercial_adjustments SET status = 'approved', ended_at = NULL, ended_by = NULL",
        "DELETE FROM commercial_adjustments",
    ] {
        let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
        let error = sqlx::query(sql)
            .execute(staff.connection())
            .await
            .unwrap_err();
        let code = error.as_database_error().and_then(|e| e.code());
        assert!(
            matches!(code.as_deref(), Some("42501" | "23514")),
            "{sql}: {code:?}"
        );
    }

    // Refused, it is not approved and never applies.
    let reply = ask(&site, &session, json!({ "reference": "REFUSED" })).await;
    let refused = reply.body["id"].as_str().unwrap().to_owned();
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    let path = format!("staff/approvals/{request}/reject");
    let reply = post(
        &site,
        &finance,
        &path,
        json!({ "note": "Not this quarter" }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(
        discount(&site, &session, &refused).await["state"],
        "not_approved"
    );

    // The register lists them newest first; the history has each step with the reason;
    // the workspace's history has its own discount, without a name.
    let listed = get(&site, "staff/discounts", &session).await;
    let references: Vec<&str> = listed.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["reference"].as_str().unwrap())
        .collect();
    assert_eq!(references, ["REFUSED", "GB-FEES", "LOYAL", "LAUNCH"]);
    let records = get(
        &site,
        &format!("staff/discounts/{launch}/history"),
        &session,
    )
    .await;
    let actions: Vec<&str> = records.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .map(|record| record["action"].as_str().unwrap())
        .collect();
    assert_eq!(
        actions,
        ["discount.requested", "discount.approved", "discount.ended"]
    );
    assert_eq!(records.body["items"][0]["targetName"], "LAUNCH");
    assert_eq!(records.body["items"][0]["reason"], REASON);
    let user = site.user_id(FIRST).await;
    let tenant = TenantId(harbour.parse().unwrap());
    let mut inside = TenantTx::begin(&site.database.pool, user, tenant)
        .await
        .unwrap();
    let own: Vec<Value> = sqlx::query_scalar(
        "SELECT jsonb_build_object('action', action, 'by', actor_user_id,
                                   'reference', changes->>'reference')
           FROM audit_events WHERE action LIKE 'discount.%' ORDER BY id",
    )
    .fetch_all(inside.connection())
    .await
    .unwrap();
    assert_eq!(
        own,
        [json!({ "action": "discount.approved", "by": null, "reference": "LOYAL" })]
    );
    drop(inside);
    site.close().await;
}

#[tokio::test]
async fn a_workspace_reads_only_its_own_discounts_and_changes_none() {
    let site = Site::open().await;
    let amara = someone(&site, FIRST).await;
    let kofi = someone(&site, OTHER).await;
    let (session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let coast = create(&site, &kofi, "Coast Events").await;
    create_plan(&site, &session, "growth").await;
    let id = granted(
        &site,
        &session,
        &finance,
        json!({ "reference": "HARBOUR", "tenantId": harbour }),
    )
    .await;

    let harbour_id = TenantId(harbour.parse().unwrap());
    let coast_id = TenantId(coast.parse().unwrap());
    let amara_id = site.user_id(FIRST).await;
    let kofi_id = site.user_id(OTHER).await;

    // Harbour sees that it has one, and none of the terms, which are the platform's;
    // Coast sees nothing of Harbour's.
    let mut own = TenantTx::begin(&site.database.pool, amara_id, harbour_id)
        .await
        .unwrap();
    let links = "SELECT count(*) FROM workspace_commercial_adjustments";
    let terms = "SELECT count(*) FROM commercial_adjustments";
    assert_eq!(count(own.connection(), links).await, 1);
    assert_eq!(count(own.connection(), terms).await, 0);
    drop(own);
    let mut other = TenantTx::begin(&site.database.pool, kofi_id, coast_id)
        .await
        .unwrap();
    assert_eq!(count(other.connection(), links).await, 0);
    assert_eq!(count(other.connection(), terms).await, 0);
    drop(other);

    // Inside its own workspace, the application login changes no discount.
    for sql in [
        format!(
            "INSERT INTO workspace_commercial_adjustments (id, tenant_id, adjustment_id, created_at)
             VALUES ('{}', '{harbour}', '{id}', now())",
            Uuid::now_v7()
        ),
        "UPDATE workspace_commercial_adjustments SET tenant_id = tenant_id".to_owned(),
        "DELETE FROM workspace_commercial_adjustments".to_owned(),
        "UPDATE commercial_adjustments SET status = 'ended'".to_owned(),
        format!(
            "INSERT INTO commercial_adjustments (id, reference, description, applies,
                 basis_points, priority, stacks, for_workspace, starts_at, reason,
                 created_by, created_at, updated_by, updated_at)
             VALUES ('{}', 'MINE', 'Mine', 'subscription', 10000, 0, false, true, now(), 'x',
                     '{1}', now(), '{1}', now())",
            Uuid::now_v7(),
            amara_id.0,
        ),
    ] {
        let mut inside = TenantTx::begin(&site.database.pool, amara_id, harbour_id)
            .await
            .unwrap();
        let outcome = sqlx::query(sqlx::AssertSqlSafe(sql.clone()))
            .execute(inside.connection())
            .await;
        match outcome {
            Err(error) => {
                let code = error.as_database_error().and_then(|e| e.code());
                assert_eq!(code.as_deref(), Some("42501"), "{sql}");
            }
            // A policy that hides every row changes none.
            Ok(done) => assert_eq!(done.rows_affected(), 0, "{sql}"),
        }
    }

    // Outside a staff transaction the console functions answer nothing.
    let mut user = UserTx::begin(&site.database.pool, amara_id).await.unwrap();
    let outcome: Option<String> =
        sqlx::query_scalar("SELECT console_link_workspace_adjustment($1, $2, $3, now())")
            .bind(Uuid::now_v7())
            .bind(id.parse::<Uuid>().unwrap())
            .bind(coast_id.0)
            .fetch_one(user.connection())
            .await
            .unwrap();
    assert_eq!(outcome, None);
    let outcome: Option<String> = sqlx::query_scalar(
        "SELECT console_record_workspace_adjustment($1, 'discount.approved', now(), NULL)",
    )
    .bind(id.parse::<Uuid>().unwrap())
    .fetch_one(user.connection())
    .await
    .unwrap();
    assert_eq!(outcome, None);
    let listed: i64 =
        sqlx::query_scalar("SELECT count(*) FROM console_adjustment_workspaces(NULL, NULL)")
            .fetch_one(user.connection())
            .await
            .unwrap();
    assert_eq!(listed, 0);
    drop(user);

    // Staff name a workspace only through the functions, and a closed one takes none.
    let staff_id = site.user_id(OWNER).await;
    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    let error = sqlx::query("DELETE FROM workspace_commercial_adjustments")
        .execute(staff.connection())
        .await
        .unwrap_err();
    let code = error.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("42501"));
    drop(staff);
    let sql = format!("UPDATE tenants SET status = 'closed' WHERE id = '{coast}'");
    site.database.as_admin(sql).await;
    let reply = ask(
        &site,
        &session,
        json!({ "reference": "COAST", "tenantId": coast }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("tenantId", "CLOSED")]));
    let reply = ask(
        &site,
        &session,
        json!({ "reference": "NOBODY", "tenantId": Uuid::now_v7() }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("tenantId", "NOT_FOUND")]));
    site.close().await;
}

#[tokio::test]
async fn only_the_staff_whose_roles_allow_it_reach_discounts() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (security, _) =
        colleague(&site, "security@example.test", &["security_administrator"]).await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let (plan, version) = create_plan(&site, &session, "growth").await;
    let reply = ask(&site, &finance, json!({ "reference": "LAUNCH" })).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let id = reply.body["id"].as_str().unwrap().to_owned();
    let request = reply.body["requestId"].as_str().unwrap().to_owned();

    // Reviewing requests is not enough to approve a discount.
    let reply = decide(&site, &security, &request, "approve").await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    for path in [
        "staff/discounts".to_owned(),
        format!("staff/discounts/{id}"),
        format!("staff/discounts/{id}/history"),
    ] {
        for who in [&security, &support] {
            assert_eq!(refusal(&get(&site, &path, who).await), (403, "NOT_ALLOWED"));
        }
    }
    let reply = ask(&site, &support, json!({ "reference": "MINE" })).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = end(&site, &support, &id, 1).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));

    // Reading plans lets one quote, but not with the discount register.
    let body = json!({ "currency": "GHS", "rounding": "half_up" });
    let reply = quote(&site, &support, &plan, &version, body.clone()).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let mut recorded = body;
    recorded["recorded"] = json!(true);
    let reply = quote(&site, &support, &plan, &version, recorded).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));

    // The owner approves what finance asked for.
    let reply = decide(&site, &session, &request, "approve").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    site.close().await;
}
