//! Feature flags (P04-M5 part 3, D-150, D-321), through HTTP and past it, against real
//! PostgreSQL: a flag starts off for everyone, the general setting and the rules for a
//! workspace, a plan and a country decide in the fixed order, a stopped or retired flag
//! is off whatever the rules say, a rule waits for its moment, one target has one rule,
//! every change is recorded, a workspace reads only its own rules and changes nothing,
//! and only the staff whose roles allow it reach flags.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_core::{clock::Clock, id::TenantId};
use tickevents_features::{Flags, Source};
use tickevents_tenancy::{StaffTx, TenantTx, UserTx};
use time::{Duration, OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

use crate::{
    accounts::{Reply, Site},
    approvals::colleague,
    markets::prepared,
    plans::{REASON, codes, create_plan, enable, pairs, post, publish},
    staff::{OWNER, get, owner, refusal, sign_in},
    workspaces::{Someone, create, someone},
};

const FIRST: &str = "amara@harbour.test";
const OTHER: &str = "kofi@coast.test";
const KEY: &str = "checkout.walk_in";

fn at(moment: OffsetDateTime) -> String {
    moment.format(&Rfc3339).unwrap()
}

async fn put(site: &Site, session: &str, path: &str, body: Value) -> Reply {
    site.call(Method::PUT, path, session, Some(body)).await
}

/// Adds the flag of these tests and answers its id.
async fn flag(site: &Site, session: &str) -> String {
    let body = json!({ "key": KEY, "description": "Selling tickets at a desk", "reason": REASON });
    let reply = post(site, session, "staff/features", body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["id"].as_str().unwrap().to_owned()
}

async fn profile(site: &Site, session: &str, id: &str) -> Value {
    let reply = get(site, &format!("staff/features/{id}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn change(site: &Site, session: &str, id: &str, body: Value) -> Reply {
    put(site, session, &format!("staff/features/{id}"), body).await
}

async fn add_rule(site: &Site, session: &str, id: &str, body: Value) -> Reply {
    post(site, session, &format!("staff/features/{id}/rules"), body).await
}

async fn remove_rule(site: &Site, session: &str, id: &str, rule: &str) -> Reply {
    let path = format!("staff/features/{id}/rules/{rule}/remove");
    post(site, session, &path, json!({ "reason": REASON })).await
}

/// The answer for the flag of these tests, asked in the workspace's own transaction.
async fn answer(site: &Site, who: &str, tenant: &str) -> (bool, Source) {
    let user = site.user_id(who).await;
    let tenant = TenantId(tenant.parse().unwrap());
    let mut inside = TenantTx::begin(&site.database.pool, user, tenant)
        .await
        .unwrap();
    let flags = Flags::of_workspace(inside.connection(), tenant, site.clock.now())
        .await
        .unwrap();
    let answer = flags.answer(KEY);
    (answer.on, answer.by)
}

/// What the workspace's own history shows of feature rules, oldest first.
async fn workspace_history(site: &Site, who: &Someone, tenant: &str) -> Vec<Value> {
    let user = site.user_id(who.email).await;
    let tenant = TenantId(tenant.parse().unwrap());
    let mut tx = TenantTx::begin(&site.database.pool, user, tenant)
        .await
        .unwrap();
    sqlx::query_scalar::<_, Value>(
        "SELECT jsonb_build_object('action', action, 'by', actor_user_id)
           FROM audit_events WHERE action LIKE 'feature.%' ORDER BY id",
    )
    .fetch_all(tx.connection())
    .await
    .unwrap()
}

/// Puts a workspace on a published `growth` plan.
async fn on_growth(site: &Site, session: &str, finance: &str, tenant: &str) {
    enable(site, session, &["UGX", "GHS", "BHD"]).await;
    let (plan, version) = create_plan(site, session, "growth").await;
    publish(site, session, finance, &plan, &version).await;
    let body = json!({ "planVersionId": version, "currency": "UGX", "reason": REASON });
    let reply = post(
        site,
        session,
        &format!("staff/subscriptions/{tenant}"),
        body,
    )
    .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
}

#[tokio::test]
async fn the_general_setting_and_the_rules_decide_in_the_fixed_order() {
    let site = Site::open().await;
    let amara = someone(&site, FIRST).await;
    let (session, secret) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    on_growth(&site, &session, &finance, &harbour).await;

    // What cannot be accepted, each with its field.
    let reply = post(&site, &session, "staff/features", json!({})).await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("description", "REQUIRED"),
            ("key", "REQUIRED"),
            ("reason", "REQUIRED")
        ])
    );
    let body = json!({ "key": "Walk-in", "description": "x".repeat(501), "reason": REASON });
    let reply = post(&site, &session, "staff/features", body).await;
    assert_eq!(
        codes(&reply),
        pairs(&[("description", "TOO_LONG"), ("key", "NOT_VALID")])
    );

    // Before anyone adds it, the flag is unknown and off.
    assert_eq!(
        answer(&site, FIRST, &harbour).await,
        (false, Source::Unknown)
    );
    let id = flag(&site, &session).await;
    let body = json!({ "key": KEY, "description": "Again", "reason": REASON });
    let reply = post(&site, &session, "staff/features", body).await;
    assert_eq!(codes(&reply), pairs(&[("key", "ALREADY_EXISTS")]));

    // A new flag is active and off for everyone, and nothing reads it yet.
    let seen = profile(&site, &session, &id).await;
    assert_eq!(seen["feature"]["key"], KEY);
    assert_eq!(seen["feature"]["enabled"], false);
    assert_eq!(seen["feature"]["status"], "active");
    assert_eq!(seen["feature"]["read"], false);
    assert_eq!(seen["feature"]["rules"], 0);
    assert_eq!(seen["rules"], json!([]));
    assert_eq!(
        answer(&site, FIRST, &harbour).await,
        (false, Source::General)
    );

    // The general setting.
    let reply = change(
        &site,
        &session,
        &id,
        json!({ "version": 1, "reason": REASON }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("change", "UNCHANGED")]));
    let body = json!({ "version": 1, "enabled": true, "reason": REASON });
    let reply = change(&site, &session, &id, body.clone()).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let reply = change(&site, &session, &id, body).await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    assert_eq!(
        answer(&site, FIRST, &harbour).await,
        (true, Source::General)
    );

    // A rule for the plan wins over the general setting.
    let reply = add_rule(&site, &session, &id, json!({})).await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("enabled", "REQUIRED"),
            ("reason", "REQUIRED"),
            ("target", "REQUIRED")
        ])
    );
    let body =
        json!({ "target": "plan", "planReference": "nothing", "enabled": false, "reason": REASON });
    let reply = add_rule(&site, &session, &id, body).await;
    assert_eq!(codes(&reply), pairs(&[("planReference", "NOT_FOUND")]));
    let body =
        json!({ "target": "plan", "planReference": "growth", "enabled": false, "reason": REASON });
    let reply = add_rule(&site, &session, &id, body.clone()).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let plan_rule = reply.body["id"].as_str().unwrap().to_owned();
    let reply = add_rule(&site, &session, &id, body).await;
    assert_eq!(codes(&reply), pairs(&[("target", "EXISTS")]));
    assert_eq!(answer(&site, FIRST, &harbour).await, (false, Source::Plan));

    // A country rule needs a market in the register, and matches no workspace yet,
    // since workspaces have no country until onboarding records one.
    let body = json!({ "target": "country", "country": "GB", "enabled": true, "reason": REASON });
    let reply = add_rule(&site, &session, &id, body.clone()).await;
    assert_eq!(codes(&reply), pairs(&[("country", "NOT_FOUND")]));
    prepared(&site, &session).await;
    let reply = add_rule(&site, &session, &id, body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let body = json!({ "target": "country", "country": "gb", "enabled": true, "reason": REASON });
    let reply = add_rule(&site, &session, &id, body).await;
    assert_eq!(codes(&reply), pairs(&[("country", "NOT_VALID")]));
    assert_eq!(answer(&site, FIRST, &harbour).await, (false, Source::Plan));

    // A rule for the workspace wins over the plan, from its moment, not before.
    let later = site.clock.now() + Duration::days(2);
    let body = json!({
        "target": "workspace", "tenantId": harbour, "enabled": true,
        "effectiveFrom": at(later), "reason": REASON,
    });
    let reply = add_rule(&site, &session, &id, body.clone()).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let workspace_rule = reply.body["id"].as_str().unwrap().to_owned();
    let reply = add_rule(&site, &session, &id, body).await;
    assert_eq!(codes(&reply), pairs(&[("target", "EXISTS")]));
    for (moment, code) in [
        (site.clock.now() - Duration::hours(1), "IN_PAST"),
        (site.clock.now() + Duration::days(367), "TOO_FAR"),
    ] {
        let body = json!({
            "target": "workspace", "tenantId": Uuid::now_v7(), "enabled": true,
            "effectiveFrom": at(moment), "reason": REASON,
        });
        let reply = add_rule(&site, &session, &id, body).await;
        assert_eq!(codes(&reply), pairs(&[("effectiveFrom", code)]));
    }
    let body = json!({ "target": "workspace", "tenantId": Uuid::now_v7(), "enabled": true, "reason": REASON });
    let reply = add_rule(&site, &session, &id, body).await;
    assert_eq!(codes(&reply), pairs(&[("tenantId", "NOT_FOUND")]));
    assert_eq!(answer(&site, FIRST, &harbour).await, (false, Source::Plan));
    site.clock.advance(Duration::days(2));
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    assert_eq!(
        answer(&site, FIRST, &harbour).await,
        (true, Source::Workspace)
    );

    // The rules are listed in the order they decide.
    let seen = profile(&site, &session, &id).await;
    let targets: Vec<&str> = seen["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["target"].as_str().unwrap())
        .collect();
    assert_eq!(targets, ["workspace", "plan", "country"]);
    assert_eq!(seen["rules"][0]["tenantName"], "Harbour Events");
    assert_eq!(seen["rules"][0]["effectiveFrom"], at(later));
    assert_eq!(seen["rules"][1]["planReference"], "growth");
    assert_eq!(seen["feature"]["rules"], 3);

    // Stopped is off for everyone, whatever the rules say, until resumed.
    let body = json!({ "version": 2, "status": "stopped", "reason": REASON });
    let reply = change(&site, &session, &id, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(
        answer(&site, FIRST, &harbour).await,
        (false, Source::Stopped)
    );
    let body = json!({ "version": 3, "status": "active", "reason": REASON });
    let reply = change(&site, &session, &id, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(
        answer(&site, FIRST, &harbour).await,
        (true, Source::Workspace)
    );

    // Removing a rule hands the answer to the next level.
    let reply = remove_rule(&site, &session, &id, &workspace_rule).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(answer(&site, FIRST, &harbour).await, (false, Source::Plan));
    let reply = remove_rule(&site, &session, &id, &plan_rule).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(
        answer(&site, FIRST, &harbour).await,
        (true, Source::General)
    );
    let reply = remove_rule(&site, &session, &id, &plan_rule).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));

    // Retired is off for good, and nothing changes it any more.
    let body = json!({ "version": 4, "status": "unknown", "reason": REASON });
    let reply = change(&site, &session, &id, body).await;
    assert_eq!(codes(&reply), pairs(&[("status", "NOT_VALID")]));
    let body = json!({ "version": 4, "status": "retired", "reason": REASON });
    let reply = change(&site, &session, &id, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(
        answer(&site, FIRST, &harbour).await,
        (false, Source::Retired)
    );
    let body = json!({ "version": 5, "status": "active", "reason": REASON });
    let reply = change(&site, &session, &id, body).await;
    assert_eq!(codes(&reply), pairs(&[("status", "RETIRED")]));
    let body =
        json!({ "target": "workspace", "tenantId": harbour, "enabled": true, "reason": REASON });
    let reply = add_rule(&site, &session, &id, body).await;
    assert_eq!(codes(&reply), pairs(&[("status", "RETIRED")]));

    // The flag's history has every change, with the reason; the workspace's has the
    // rules for it, without a name.
    let records = get(&site, &format!("staff/features/{id}/history"), &session).await;
    let actions: Vec<&str> = records.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .map(|record| record["action"].as_str().unwrap())
        .collect();
    assert_eq!(
        actions,
        [
            "feature.created",
            "feature.changed",
            "feature.rule_added",
            "feature.rule_added",
            "feature.workspace_rule_added",
            "feature.stopped",
            "feature.resumed",
            "feature.workspace_rule_removed",
            "feature.rule_removed",
            "feature.retired",
        ]
    );
    let record = &records.body["items"][0];
    assert_eq!(record["reason"], REASON);
    assert_eq!(record["targetName"], KEY);
    assert_eq!(record["changes"]["status"]["to"], "retired");
    assert_eq!(
        workspace_history(&site, &amara, &harbour).await,
        [
            json!({ "action": "feature.workspace_rule_added", "by": null }),
            json!({ "action": "feature.workspace_rule_removed", "by": null }),
        ]
    );
    site.close().await;
}

#[tokio::test]
async fn a_workspace_reads_only_its_own_rules_and_changes_nothing() {
    let site = Site::open().await;
    let amara = someone(&site, FIRST).await;
    let kofi = someone(&site, OTHER).await;
    let (session, _) = owner(&site).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let coast = create(&site, &kofi, "Coast Events").await;
    let id = flag(&site, &session).await;
    let body =
        json!({ "target": "workspace", "tenantId": harbour, "enabled": true, "reason": REASON });
    let reply = add_rule(&site, &session, &id, body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);

    // Harbour's pilot is on for Harbour, and Coast neither sees it nor gets it.
    assert_eq!(
        answer(&site, FIRST, &harbour).await,
        (true, Source::Workspace)
    );
    assert_eq!(answer(&site, OTHER, &coast).await, (false, Source::General));
    let harbour_id = TenantId(harbour.parse().unwrap());
    let coast_id = TenantId(coast.parse().unwrap());
    let amara_id = site.user_id(FIRST).await;
    let kofi_id = site.user_id(OTHER).await;
    let mut other = TenantTx::begin(&site.database.pool, kofi_id, coast_id)
        .await
        .unwrap();
    let seen: i64 = sqlx::query_scalar("SELECT count(*) FROM workspace_feature_rules")
        .fetch_one(other.connection())
        .await
        .unwrap();
    assert_eq!(seen, 0);
    let across = Flags::of_workspace(other.connection(), harbour_id, site.clock.now())
        .await
        .unwrap();
    assert_eq!(across.answer(KEY).by, Source::General);
    drop(other);

    // Inside its own workspace, the application login changes no flag and no rule.
    for sql in [
        format!(
            "INSERT INTO workspace_feature_rules (id, tenant_id, flag_id, enabled,
                 effective_from, created_at)
             VALUES ('{}', '{harbour}', '{id}', true, now(), now())",
            Uuid::now_v7()
        ),
        "UPDATE workspace_feature_rules SET enabled = false".to_owned(),
        "DELETE FROM workspace_feature_rules".to_owned(),
        "UPDATE feature_flags SET status = 'stopped'".to_owned(),
        format!(
            "INSERT INTO feature_flags (id, key, description, created_by, created_at,
                 updated_by, updated_at)
             VALUES ('{}', 'own.flag', 'Mine', '{}', now(), '{}', now())",
            Uuid::now_v7(),
            amara_id.0,
            amara_id.0
        ),
        "DELETE FROM feature_flag_rules".to_owned(),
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
    assert_eq!(
        answer(&site, FIRST, &harbour).await,
        (true, Source::Workspace)
    );

    // Outside a staff transaction the console functions answer nothing.
    let mut user = UserTx::begin(&site.database.pool, amara_id).await.unwrap();
    let outcome: Option<String> = sqlx::query_scalar(
        "SELECT console_add_workspace_feature_rule($1, $2, $3, true, now(), now(), 'x', $4, NULL)",
    )
    .bind(Uuid::now_v7())
    .bind(coast_id.0)
    .bind(id.parse::<Uuid>().unwrap())
    .bind(Uuid::now_v7())
    .fetch_one(user.connection())
    .await
    .unwrap();
    assert_eq!(outcome, None);
    let listed: i64 =
        sqlx::query_scalar("SELECT count(*) FROM console_workspace_feature_rules(NULL)")
            .fetch_one(user.connection())
            .await
            .unwrap();
    assert_eq!(listed, 0);
    drop(user);

    // Staff change a workspace's rule only through the functions.
    let staff_id = site.user_id(OWNER).await;
    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    let error = sqlx::query("DELETE FROM workspace_feature_rules")
        .execute(staff.connection())
        .await
        .unwrap_err();
    let code = error.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("42501"));
    drop(staff);

    // A closed workspace gets no rule.
    let sql = format!("UPDATE tenants SET status = 'closed' WHERE id = '{coast}'");
    site.database.as_admin(sql).await;
    let body =
        json!({ "target": "workspace", "tenantId": coast, "enabled": true, "reason": REASON });
    let reply = add_rule(&site, &session, &id, body).await;
    assert_eq!(codes(&reply), pairs(&[("tenantId", "CLOSED")]));
    site.close().await;
}

#[tokio::test]
async fn only_the_staff_whose_roles_allow_it_reach_flags() {
    let site = Site::open().await;
    let amara = someone(&site, FIRST).await;
    let (session, _) = owner(&site).await;
    let (operations, _) = colleague(
        &site,
        "operations@example.test",
        &["operations_administrator"],
    )
    .await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let id = flag(&site, &session).await;
    let reads = [
        "staff/features".to_owned(),
        format!("staff/features/{id}"),
        format!("staff/features/{id}/history"),
    ];
    let body = json!({ "version": 1, "enabled": true, "reason": REASON });

    for path in &reads {
        let reply = get(&site, path, &operations).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}: {}", reply.body);
    }
    for staff in [&finance, &support] {
        for path in &reads {
            let reply = get(&site, path, staff).await;
            assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{path}");
        }
        let reply = change(&site, staff, &id, body.clone()).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    }
    for path in &reads {
        let reply = get(&site, path, &amara.session).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    let reply = change(&site, &amara.session, &id, body.clone()).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    let made = json!({ "key": "other.flag", "description": "Other", "reason": REASON });
    let reply = post(&site, &amara.session, "staff/features", made).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));

    let reply = change(&site, &operations, &id, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let missing = get(
        &site,
        &format!("staff/features/{}", Uuid::now_v7()),
        &session,
    )
    .await;
    assert_eq!(refusal(&missing), (404, "NOT_FOUND"));
    site.close().await;
}
