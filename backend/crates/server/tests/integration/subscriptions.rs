//! Subscriptions and the entitlement service (P04-M5 part 2, D-305), through HTTP and
//! past it, against real PostgreSQL: a workspace is put on a published plan version,
//! now or later, its trial is extended or ended, it is cancelled, every change is kept
//! and recorded in both histories, the entitlement service answers from the
//! subscription in force, a workspace reads only its own, and only the staff whose
//! roles allow it reach subscriptions. Nothing is charged anywhere.

use axum::http::StatusCode;
use serde_json::{Value, json};
use tickevents_core::{clock::Clock, id::TenantId};
use tickevents_entitlements::{Allowance, Decision, Entitlements, Limit, Switch};
use tickevents_tenancy::{StaffTx, TenantTx, UserTx};
use time::{Duration, OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

use crate::{
    accounts::{Reply, START, Site},
    approvals::colleague,
    plans::{REASON, codes, create_plan, enable, pairs, post, publish, terms},
    staff::{OWNER, get, owner, refusal, sign_in},
    workspaces::{Someone, create, someone},
};

const FIRST: &str = "amara@harbour.test";
const OTHER: &str = "kofi@coast.test";

fn at(moment: OffsetDateTime) -> String {
    moment.format(&Rfc3339).unwrap()
}

/// A published version of `growth`: a 14-day trial, five active events, any number of
/// team members and the design studio, priced in UGX, GHS and BHD.
async fn growth(site: &Site, session: &str, finance: &str) -> String {
    enable(site, session, &["UGX", "GHS", "BHD"]).await;
    let (plan, version) = create_plan(site, session, "growth").await;
    publish(site, session, finance, &plan, &version).await;
    version
}

/// A published version of `enterprise`, on contract terms: no price, no trial.
async fn enterprise(site: &Site, session: &str, finance: &str) -> String {
    let mut contract = terms();
    contract["name"] = json!("Enterprise");
    contract["billing"] = json!("contract");
    contract["trialDays"] = json!(0);
    contract["prices"] = json!([]);
    contract["entitlements"] = json!([{ "key": "api_access", "included": true, "quantity": null }]);
    let body = json!({ "reference": "enterprise", "terms": contract, "reason": REASON });
    let reply = post(site, session, "staff/plans", body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let plan = reply.body["id"].as_str().unwrap().to_owned();
    let version = reply.body["versionId"].as_str().unwrap().to_owned();
    publish(site, session, finance, &plan, &version).await;
    version
}

async fn assign(site: &Site, session: &str, tenant: &str, body: Value) -> Reply {
    post(
        site,
        session,
        &format!("staff/subscriptions/{tenant}"),
        body,
    )
    .await
}

async fn change(
    site: &Site,
    session: &str,
    tenant: &str,
    id: &str,
    step: &str,
    body: Value,
) -> Reply {
    let path = format!("staff/subscriptions/{tenant}/{id}/{step}");
    post(site, session, &path, body).await
}

async fn plan_of(site: &Site, session: &str, tenant: &str) -> Value {
    let reply = get(site, &format!("staff/subscriptions/{tenant}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn register_entry(site: &Site, session: &str, tenant: &str) -> Value {
    let reply = get(site, "staff/subscriptions", session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["tenantId"] == tenant)
        .cloned()
        .unwrap()
}

fn answer<'a>(plan: &'a Value, key: &str) -> &'a Value {
    plan["entitlements"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["key"] == key)
        .unwrap()
}

/// What the workspace's own history shows of its subscriptions, oldest first.
async fn workspace_history(site: &Site, who: &Someone, tenant: &str) -> Vec<Value> {
    let user = site.user_id(who.email).await;
    let tenant = TenantId(tenant.parse().unwrap());
    let mut tx = TenantTx::begin(&site.database.pool, user, tenant)
        .await
        .unwrap();
    sqlx::query_scalar::<_, Value>(
        "SELECT jsonb_build_object('action', action, 'by', actor_user_id)
           FROM audit_events WHERE action LIKE 'subscription.%' ORDER BY id",
    )
    .fetch_all(tx.connection())
    .await
    .unwrap()
}

#[tokio::test]
async fn a_workspace_is_put_on_a_published_plan_and_the_service_answers_from_it() {
    let site = Site::open().await;
    let amara = someone(&site, FIRST).await;
    let (session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let version = growth(&site, &session, &finance).await;
    let harbour = create(&site, &amara, "Harbour Events").await;

    // Without a plan nothing is limited, and the register says so.
    let entry = register_entry(&site, &session, &harbour).await;
    assert_eq!(entry["tenantName"], "Harbour Events");
    assert!(entry.get("inForce").is_none(), "{entry}");
    assert_eq!(entry["scheduled"], false);
    let seen = plan_of(&site, &session, &harbour).await;
    assert!(seen["entitlements"].get("subscriptionId").is_none());
    assert_eq!(seen["entitlements"]["items"].as_array().unwrap().len(), 14);
    assert_eq!(answer(&seen, "api_access")["included"], true);
    assert!(answer(&seen, "active_events").get("quantity").is_none());
    assert_eq!(seen["offers"][0]["reference"], "growth");
    assert_eq!(
        seen["offers"][0]["currencies"],
        json!(["BHD", "GHS", "UGX"])
    );
    assert_eq!(seen["offers"][0]["trialDays"], 14);

    // What cannot be accepted, each with its field.
    let reply = assign(&site, &session, &harbour, json!({})).await;
    assert_eq!(
        codes(&reply),
        pairs(&[("planVersionId", "REQUIRED"), ("reason", "REQUIRED")])
    );
    let body = json!({ "planVersionId": Uuid::now_v7(), "currency": "UGX", "reason": REASON });
    let reply = assign(&site, &session, &harbour, body).await;
    assert_eq!(codes(&reply), pairs(&[("planVersionId", "NOT_PUBLISHED")]));
    for (currency, code) in [(json!("KES"), "NOT_PRICED"), (Value::Null, "REQUIRED")] {
        let body = json!({ "planVersionId": version, "currency": currency, "reason": REASON });
        let reply = assign(&site, &session, &harbour, body).await;
        assert_eq!(codes(&reply), pairs(&[("currency", code)]));
    }
    let body = json!({
        "planVersionId": version, "currency": "UGX", "reason": REASON,
        "startsAt": at(START - Duration::hours(1)), "renewsAt": at(START - Duration::hours(2)),
    });
    let reply = assign(&site, &session, &harbour, body).await;
    assert_eq!(
        codes(&reply),
        pairs(&[("renewsAt", "BEFORE_START"), ("startsAt", "IN_PAST")])
    );

    let now = site.clock.now();
    let body = json!({
        "planVersionId": version, "currency": "UGX", "reason": REASON,
        "renewsAt": at(now + Duration::days(44)),
    });
    let reply = assign(&site, &session, &harbour, body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let subscription = reply.body["id"].as_str().unwrap().to_owned();

    let seen = plan_of(&site, &session, &harbour).await;
    let row = &seen["subscriptions"][0];
    assert_eq!(row["id"], subscription.as_str());
    assert_eq!(row["reference"], "growth");
    assert_eq!(row["status"], "trial");
    assert_eq!(row["currency"], "UGX");
    assert_eq!(row["startsAt"], at(now));
    assert_eq!(row["trialEndsAt"], at(now + Duration::days(14)));
    assert_eq!(row["renewsAt"], at(now + Duration::days(44)));
    assert!(row.get("endsAt").is_none(), "{row}");
    assert_eq!(
        seen["entitlements"]["subscriptionId"],
        subscription.as_str()
    );
    assert_eq!(seen["entitlements"]["trialEnded"], false);
    assert_eq!(answer(&seen, "active_events")["quantity"], 5);
    assert_eq!(answer(&seen, "organizer_users")["included"], true);
    assert!(answer(&seen, "organizer_users").get("quantity").is_none());
    assert_eq!(answer(&seen, "design_studio")["included"], true);
    assert_eq!(answer(&seen, "api_access")["included"], false);
    assert_eq!(answer(&seen, "scanner_agents")["included"], false);
    let entry = register_entry(&site, &session, &harbour).await;
    assert_eq!(entry["inForce"]["planName"], "Growth");
    assert_eq!(entry["inForce"]["status"], "trial");

    // The workspace asks the same service, in its own transaction, and gets the same.
    let user = site.user_id(FIRST).await;
    let tenant = TenantId(harbour.parse().unwrap());
    let mut inside = TenantTx::begin(&site.database.pool, user, tenant)
        .await
        .unwrap();
    let own = Entitlements::of_workspace(inside.connection(), tenant, now)
        .await
        .unwrap();
    assert_eq!(own.subscription().unwrap().reference, "growth");
    assert_eq!(own.allowance(Limit::ActiveEvents), Allowance::UpTo(5));
    assert_eq!(
        own.may_add(Limit::ActiveEvents, 5),
        Decision::LimitReached { limit: 5 }
    );
    assert_eq!(own.has(Switch::DesignStudio), Decision::Allowed);
    assert_eq!(own.has(Switch::ApiAccess), Decision::NotIncluded);
    drop(inside);

    // Both histories have it: the workspace's without a name, the platform's with one.
    assert_eq!(
        workspace_history(&site, &amara, &harbour).await,
        [json!({ "action": "subscription.assigned", "by": null })]
    );
    let records = get(&site, &format!("staff/tenants/{harbour}/history"), &session).await;
    let record = &records.body["items"][0];
    assert_eq!(
        record["action"], "subscription.assigned",
        "{}",
        records.body
    );
    assert_eq!(record["reason"], REASON);
    assert_eq!(record["changes"]["plan"], "growth");
    assert_eq!(record["changes"]["currency"], "UGX");
    assert_eq!(record["changes"]["subscription"], subscription.as_str());
    site.close().await;
}

#[tokio::test]
async fn trials_change_plans_wait_and_cancelling_keeps_every_row() {
    let site = Site::open().await;
    let amara = someone(&site, FIRST).await;
    let (session, secret) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let version = growth(&site, &session, &finance).await;
    let contract = enterprise(&site, &session, &finance).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let started = site.clock.now();
    let body = json!({ "planVersionId": version, "currency": "GHS", "reason": REASON });
    let reply = assign(&site, &session, &harbour, body).await;
    let first = reply.body["id"].as_str().unwrap().to_owned();

    // A trial grows by 1 to 90 days at a time, to 365 days at most, over nobody's change.
    let extend =
        |version: i64, days: i64| json!({ "version": version, "days": days, "reason": REASON });
    let reply = change(
        &site,
        &session,
        &harbour,
        &first,
        "extend-trial",
        extend(1, 0),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("days", "OUT_OF_RANGE")]));
    let reply = change(
        &site,
        &session,
        &harbour,
        &first,
        "extend-trial",
        extend(1, 10),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let reply = change(
        &site,
        &session,
        &harbour,
        &first,
        "extend-trial",
        extend(1, 10),
    )
    .await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    let seen = plan_of(&site, &session, &harbour).await;
    assert_eq!(
        seen["subscriptions"][0]["trialEndsAt"],
        at(started + Duration::days(24))
    );
    for version in 2..5 {
        let reply = change(
            &site,
            &session,
            &harbour,
            &first,
            "extend-trial",
            extend(version, 90),
        )
        .await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    }
    let reply = change(
        &site,
        &session,
        &harbour,
        &first,
        "extend-trial",
        extend(5, 90),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("days", "TOO_LONG")]));

    // Ending the trial makes it active from now; once only.
    site.clock.advance(Duration::days(3));
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    let now = site.clock.now();
    let body = json!({ "version": 5, "reason": REASON });
    let reply = change(&site, &session, &harbour, &first, "end-trial", body.clone()).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let body = json!({ "version": 6, "reason": REASON });
    let reply = change(&site, &session, &harbour, &first, "end-trial", body).await;
    assert_eq!(codes(&reply), pairs(&[("state", "NOT_VALID")]));
    let seen = plan_of(&site, &session, &harbour).await;
    assert_eq!(seen["subscriptions"][0]["status"], "active");
    assert_eq!(seen["subscriptions"][0]["trialEndsAt"], at(now));

    // A change of plan can wait: the one in force ends when the next starts.
    let later = now + Duration::days(30);
    let body = json!({ "planVersionId": contract, "startsAt": at(later), "reason": REASON });
    let reply = assign(&site, &session, &harbour, body.clone()).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let next = reply.body["id"].as_str().unwrap().to_owned();
    let reply = assign(&site, &session, &harbour, body).await;
    assert_eq!(codes(&reply), pairs(&[("scheduled", "EXISTS")]));
    let body = json!({ "planVersionId": contract, "currency": "UGX", "reason": REASON });
    let reply = assign(&site, &session, &harbour, body).await;
    assert_eq!(codes(&reply), pairs(&[("currency", "NOT_ALLOWED")]));
    let seen = plan_of(&site, &session, &harbour).await;
    assert_eq!(seen["subscriptions"][0]["id"], next.as_str());
    assert_eq!(seen["subscriptions"][0]["status"], "active");
    assert!(seen["subscriptions"][0].get("currency").is_none());
    assert_eq!(seen["subscriptions"][0]["replaces"], first.as_str());
    assert_eq!(seen["subscriptions"][1]["endsAt"], at(later));
    assert_eq!(seen["entitlements"]["subscriptionId"], first.as_str());
    assert!(register_entry(&site, &session, &harbour).await["scheduled"] == true);

    // Cancelled before it starts, it never starts, and the first keeps going.
    let body = json!({ "version": 1, "reason": REASON });
    let reply = change(&site, &session, &harbour, &next, "cancel", body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let seen = plan_of(&site, &session, &harbour).await;
    assert_eq!(seen["subscriptions"][0]["status"], "cancelled");
    assert_eq!(seen["subscriptions"][0]["endsAt"], at(later));
    assert!(seen["subscriptions"][1].get("endsAt").is_none(), "{seen}");
    assert_eq!(
        register_entry(&site, &session, &harbour).await["scheduled"],
        false
    );

    // Cancelled later, it stays in force until then, and not past its end.
    let version = seen["subscriptions"][1]["version"].as_i64().unwrap();
    let body =
        json!({ "version": version, "endsAt": at(now - Duration::days(1)), "reason": REASON });
    let reply = change(&site, &session, &harbour, &first, "cancel", body).await;
    assert_eq!(codes(&reply), pairs(&[("endsAt", "IN_PAST")]));
    let ends = now + Duration::days(10);
    let body = json!({ "version": version, "endsAt": at(ends), "reason": REASON });
    let reply = change(&site, &session, &harbour, &first, "cancel", body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let entry = register_entry(&site, &session, &harbour).await;
    assert_eq!(entry["inForce"]["status"], "cancelled");
    assert_eq!(entry["inForce"]["endsAt"], at(ends));
    site.clock.advance(Duration::days(10));
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    let entry = register_entry(&site, &session, &harbour).await;
    assert!(entry.get("inForce").is_none(), "{entry}");
    let seen = plan_of(&site, &session, &harbour).await;
    assert!(seen["entitlements"].get("subscriptionId").is_none());
    assert_eq!(seen["subscriptions"].as_array().unwrap().len(), 2);
    let body = json!({ "version": version + 1, "reason": REASON });
    let reply = change(&site, &session, &harbour, &first, "cancel", body).await;
    assert_eq!(codes(&reply), pairs(&[("state", "NOT_VALID")]));

    let actions: Vec<Value> = workspace_history(&site, &amara, &harbour)
        .await
        .into_iter()
        .map(|record| record["action"].clone())
        .collect();
    assert_eq!(
        actions,
        [
            "subscription.assigned",
            "subscription.trial_extended",
            "subscription.trial_extended",
            "subscription.trial_extended",
            "subscription.trial_extended",
            "subscription.trial_ended",
            "subscription.assigned",
            "subscription.cancelled",
            "subscription.cancelled",
        ]
    );
    site.close().await;
}

#[tokio::test]
async fn a_workspace_reads_only_its_own_and_changes_nothing() {
    let site = Site::open().await;
    let amara = someone(&site, FIRST).await;
    let kofi = someone(&site, OTHER).await;
    let (session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let version = growth(&site, &session, &finance).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let coast = create(&site, &kofi, "Coast Events").await;
    let body = json!({ "planVersionId": version, "currency": "UGX", "reason": REASON });
    let reply = assign(&site, &session, &harbour, body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);

    let harbour_id = TenantId(harbour.parse().unwrap());
    let coast_id = TenantId(coast.parse().unwrap());
    let amara_id = site.user_id(FIRST).await;
    let kofi_id = site.user_id(OTHER).await;

    // Harbour sees its own row; Coast sees none, and asking for Harbour's plan from
    // inside Coast answers as if there were none.
    let mut inside = TenantTx::begin(&site.database.pool, amara_id, harbour_id)
        .await
        .unwrap();
    let seen: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant_subscriptions")
        .fetch_one(inside.connection())
        .await
        .unwrap();
    assert_eq!(seen, 1);
    drop(inside);
    let mut other = TenantTx::begin(&site.database.pool, kofi_id, coast_id)
        .await
        .unwrap();
    let seen: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant_subscriptions")
        .fetch_one(other.connection())
        .await
        .unwrap();
    assert_eq!(seen, 0);
    let across = Entitlements::of_workspace(other.connection(), harbour_id, site.clock.now())
        .await
        .unwrap();
    assert!(across.subscription().is_none());
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM workspace_entitlements($1, $2)")
        .bind(harbour_id.0)
        .bind(site.clock.now())
        .fetch_one(other.connection())
        .await
        .unwrap();
    assert_eq!(rows, 0);
    drop(other);

    // Inside its own workspace, the application login writes nothing to the table.
    for sql in [
        format!(
            "INSERT INTO tenant_subscriptions (id, tenant_id, plan_version_id, status, starts_at,
                 created_at, updated_at)
             VALUES ('{}', '{harbour}', '{version}', 'active', now(), now(), now())",
            Uuid::now_v7()
        ),
        "UPDATE tenant_subscriptions SET status = 'active'".to_owned(),
        "DELETE FROM tenant_subscriptions".to_owned(),
    ] {
        let mut inside = TenantTx::begin(&site.database.pool, amara_id, harbour_id)
            .await
            .unwrap();
        let error = sqlx::query(sqlx::AssertSqlSafe(sql.clone()))
            .execute(inside.connection())
            .await
            .unwrap_err();
        let code = error.as_database_error().and_then(|e| e.code());
        assert_eq!(code.as_deref(), Some("42501"), "{sql}");
    }

    // Outside a staff transaction the console functions answer nothing and change nothing.
    let mut user = UserTx::begin(&site.database.pool, amara_id).await.unwrap();
    let answer: Option<String> = sqlx::query_scalar(
        "SELECT console_assign_plan($1, $2, $3, 'UGX', now(), NULL, now(), 'x', $4, NULL)",
    )
    .bind(Uuid::now_v7())
    .bind(harbour_id.0)
    .bind(version.parse::<Uuid>().unwrap())
    .bind(Uuid::now_v7())
    .fetch_one(user.connection())
    .await
    .unwrap();
    assert_eq!(answer, None);
    let listed: i64 = sqlx::query_scalar("SELECT count(*) FROM console_subscriptions(now())")
        .fetch_one(user.connection())
        .await
        .unwrap();
    assert_eq!(listed, 0);
    drop(user);

    // Staff change it only through the functions.
    let staff_id = site.user_id(OWNER).await;
    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    let error = sqlx::query("UPDATE tenant_subscriptions SET status = 'past_due'")
        .execute(staff.connection())
        .await
        .unwrap_err();
    let code = error.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("42501"));
    drop(staff);

    // A closed workspace is put on no plan.
    let sql = format!("UPDATE tenants SET status = 'closed' WHERE id = '{coast}'");
    site.database.as_admin(sql).await;
    let body = json!({ "planVersionId": version, "currency": "UGX", "reason": REASON });
    let reply = assign(&site, &session, &coast, body).await;
    assert_eq!(codes(&reply), pairs(&[("workspace", "CLOSED")]));
    let missing = assign(
        &site,
        &session,
        &Uuid::now_v7().to_string(),
        json!({ "planVersionId": version, "currency": "UGX", "reason": REASON }),
    )
    .await;
    assert_eq!(refusal(&missing), (404, "NOT_FOUND"));
    site.close().await;
}

#[tokio::test]
async fn only_the_staff_whose_roles_allow_it_reach_subscriptions() {
    let site = Site::open().await;
    let amara = someone(&site, FIRST).await;
    let (session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let (admin, _) = colleague(&site, "admin@example.test", &["super_administrator"]).await;
    let version = growth(&site, &session, &finance).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let reads = [
        "staff/subscriptions".to_owned(),
        format!("staff/subscriptions/{harbour}"),
    ];
    let body = json!({ "planVersionId": version, "currency": "UGX", "reason": REASON });

    for path in &reads {
        let reply = get(&site, path, &finance).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}: {}", reply.body);
    }
    for staff in [&support, &admin] {
        for path in &reads {
            let reply = get(&site, path, staff).await;
            assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{path}");
        }
        let reply = assign(&site, staff, &harbour, body.clone()).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    }
    for path in &reads {
        let reply = get(&site, path, &amara.session).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    let reply = assign(&site, &amara.session, &harbour, body.clone()).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));

    let reply = assign(&site, &finance, &harbour, body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let id = reply.body["id"].as_str().unwrap();
    let cancel = json!({ "version": 1, "reason": REASON });
    let reply = change(
        &site,
        &amara.session,
        &harbour,
        id,
        "cancel",
        cancel.clone(),
    )
    .await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    let reply = change(&site, &support, &harbour, id, "cancel", cancel).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let elsewhere = change(
        &site,
        &finance,
        &Uuid::now_v7().to_string(),
        id,
        "cancel",
        json!({ "version": 1, "reason": REASON }),
    )
    .await;
    assert_eq!(refusal(&elsewhere), (404, "NOT_FOUND"));
    site.close().await;
}
