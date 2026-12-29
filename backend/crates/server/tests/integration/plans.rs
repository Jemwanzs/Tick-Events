//! Plans with versions, prices and entitlements (P04-M5 part 1, D-304), through HTTP
//! and past it, against real PostgreSQL: a plan starts as a draft offered to nobody,
//! publishing waits for a second person, a published version never changes, amounts
//! keep their exact minor units in currencies of 0, 2 and 3 decimal places, and only
//! the staff whose roles allow it reach plans.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_core::id::TenantId;
use tickevents_tenancy::{StaffTx, TenantTx};
use uuid::Uuid;

use crate::{
    accounts::{Reply, Site},
    approvals::colleague,
    staff::{OWNER, get, owner, refusal},
    workspaces::{create, someone},
};

pub(crate) const REASON: &str = "Preparing the commercial model";

pub(crate) async fn post(site: &Site, session: &str, path: &str, body: Value) -> Reply {
    site.call(Method::POST, path, session, Some(body)).await
}

async fn put(site: &Site, session: &str, path: &str, body: Value) -> Reply {
    site.call(Method::PUT, path, session, Some(body)).await
}

/// Enables currencies in the register, as publishing needs (D-294).
pub(crate) async fn enable(site: &Site, session: &str, codes: &[&str]) {
    for code in codes {
        let body = json!({ "code": code, "reason": REASON });
        let reply = post(site, session, "staff/currencies", body).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    }
}

/// Terms that may be published: 2.5% and 250.00 a month in GHS, 2,500 in UGX and
/// 25.000 in BHD, which have 2, 0 and 3 decimal places.
pub(crate) fn terms() -> Value {
    json!({
        "name": "Growth",
        "description": "For organizers who run events every month",
        "billing": "monthly",
        "trialDays": 14,
        "graceDays": 7,
        "markets": ["UG", "GH", "BH"],
        "note": null,
        "prices": [
            { "currency": "UGX", "baseAmount": 2500, "feeBasisPoints": 250, "ticketFeeAmount": 0 },
            { "currency": "GHS", "baseAmount": 25000, "feeBasisPoints": 250, "ticketFeeAmount": 0 },
            { "currency": "BHD", "baseAmount": 25000, "feeBasisPoints": 250, "ticketFeeAmount": 100 },
        ],
        "entitlements": [
            { "key": "design_studio", "included": true, "quantity": null },
            { "key": "active_events", "included": true, "quantity": 5 },
            { "key": "organizer_users", "included": true, "quantity": null },
        ],
    })
}

pub(crate) async fn create_plan(site: &Site, session: &str, reference: &str) -> (String, String) {
    let body = json!({ "reference": reference, "terms": terms(), "reason": REASON });
    let reply = post(site, session, "staff/plans", body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    (
        reply.body["id"].as_str().unwrap().to_owned(),
        reply.body["versionId"].as_str().unwrap().to_owned(),
    )
}

async fn version(site: &Site, session: &str, plan: &str, version: &str) -> Value {
    let reply = get(
        site,
        &format!("staff/plans/{plan}/versions/{version}"),
        session,
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn profile(site: &Site, session: &str, plan: &str) -> Value {
    let reply = get(site, &format!("staff/plans/{plan}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn history(site: &Site, session: &str, plan: &str) -> Value {
    let reply = get(site, &format!("staff/plans/{plan}/history"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn ask_to_publish(site: &Site, session: &str, plan: &str, draft: &str) -> Reply {
    let revision = version(site, session, plan, draft).await["revision"].clone();
    let body = json!({ "revision": revision, "reason": REASON });
    let path = format!("staff/plans/{plan}/versions/{draft}/publish");
    post(site, session, &path, body).await
}

pub(crate) async fn decide(site: &Site, session: &str, request: &str, step: &str) -> Reply {
    let path = format!("staff/approvals/{request}/{step}");
    let body = (step != "carry-out").then(|| json!({}));
    site.call(Method::POST, &path, session, body).await
}

/// Asks, approves as `checker`, and carries out as `maker`.
pub(crate) async fn publish(
    site: &Site,
    maker: &str,
    checker: &str,
    plan: &str,
    draft: &str,
) -> String {
    let reply = ask_to_publish(site, maker, plan, draft).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    let reply = decide(site, checker, &request, "approve").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let reply = decide(site, maker, &request, "carry-out").await;
    assert_eq!(reply.body["status"], "carried_out", "{}", reply.body);
    request
}

pub(crate) fn codes(reply: &Reply) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = reply.body["errors"]
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .map(|e| {
            (
                e["field"].as_str().unwrap_or_default().to_owned(),
                e["code"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    found.sort();
    found
}

pub(crate) fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected
        .iter()
        .map(|(field, code)| ((*field).to_owned(), (*code).to_owned()))
        .collect()
}

#[tokio::test]
async fn a_plan_starts_as_a_draft_offered_to_nobody() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (plan, draft) = create_plan(&site, &session, "growth").await;

    let body = json!({ "reference": "growth", "terms": terms(), "reason": REASON });
    let again = post(&site, &session, "staff/plans", body).await;
    assert_eq!(codes(&again), pairs(&[("reference", "ALREADY_EXISTS")]));
    let mut wrong = terms();
    wrong["billing"] = json!("weekly");
    wrong["markets"] = json!(["XX"]);
    wrong["prices"][0]["feeBasisPoints"] = json!(10_001);
    wrong["entitlements"][0]["quantity"] = json!(3);
    let body = json!({ "reference": "Growth Plan", "terms": wrong });
    let reply = post(&site, &session, "staff/plans", body).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("billing", "NOT_VALID"),
            ("entitlements", "QUANTITY_NOT_ALLOWED"),
            ("markets", "UNKNOWN"),
            ("prices", "FEE_OUT_OF_RANGE"),
            ("reason", "REQUIRED"),
            ("reference", "NOT_VALID"),
        ])
    );

    let listed = get(&site, "staff/plans", &session).await;
    assert_eq!(listed.status, StatusCode::OK, "{}", listed.body);
    let item = &listed.body["items"][0];
    assert_eq!(item["reference"], "growth");
    assert_eq!(item["name"], "Growth");
    assert_eq!(item["draft"], 1);
    assert!(item.get("published").is_none(), "{item}");
    assert_eq!(listed.body["catalogue"]["billing"][5], "contract");
    assert_eq!(
        listed.body["catalogue"]["entitlements"][0],
        json!({ "key": "active_events", "kind": "limit" })
    );

    // Stored as typed, ordered, with each amount's minor units exact.
    let seen = version(&site, &session, &plan, &draft).await;
    assert_eq!(seen["state"], "draft");
    assert_eq!(seen["number"], 1);
    assert_eq!(seen["terms"]["markets"], json!(["BH", "GH", "UG"]));
    let prices = &seen["terms"]["prices"];
    assert_eq!(prices[0]["currency"], "BHD");
    assert_eq!(prices[0]["baseAmount"], 25000);
    assert_eq!(prices[0]["ticketFeeAmount"], 100);
    assert_eq!(prices[2]["currency"], "UGX");
    assert_eq!(prices[2]["baseAmount"], 2500);
    let keys: Vec<&str> = seen["terms"]["entitlements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["active_events", "organizer_users", "design_studio"]);
    assert_eq!(seen["terms"]["entitlements"][1]["quantity"], Value::Null);

    // A draft changes as a whole, without a reason, and never over someone else's change.
    let mut changed = terms();
    changed["trialDays"] = json!(30);
    let path = format!("staff/plans/{plan}/versions/{draft}");
    let body = json!({ "revision": seen["revision"], "terms": changed });
    let reply = put(&site, &session, &path, body.clone()).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let stale = put(&site, &session, &path, body).await;
    assert_eq!(refusal(&stale), (409, "STALE_VERSION"));
    let seen = version(&site, &session, &plan, &draft).await;
    assert_eq!(seen["revision"], 2);
    let body = json!({ "revision": 2, "terms": changed });
    let same = put(&site, &session, &path, body).await;
    assert_eq!(codes(&same), pairs(&[("terms", "UNCHANGED")]));
    let start = post(
        &site,
        &session,
        &format!("staff/plans/{plan}/versions"),
        json!({}),
    )
    .await;
    assert_eq!(codes(&start), pairs(&[("draft", "EXISTS")]));

    let records = history(&site, &session, &plan).await;
    assert_eq!(records["items"][0]["action"], "plan.draft_changed");
    assert_eq!(
        records["items"][0]["changes"]["changes"],
        json!({ "trialDays": { "from": 14, "to": 30 } })
    );
    assert_eq!(records["items"][0]["targetName"], "growth");
    assert_eq!(records["items"][1]["action"], "plan.created");
    site.close().await;
}

#[tokio::test]
async fn publishing_waits_for_a_second_person_and_keeps_what_came_before() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    enable(&site, &session, &["UGX", "GHS", "BHD"]).await;
    let (plan, first) = create_plan(&site, &session, "growth").await;

    let reply = ask_to_publish(&site, &session, &plan, &first).await;
    assert_eq!(reply.body["outcome"], "requested", "{}", reply.body);
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    assert_eq!(profile(&site, &session, &plan).await["requestId"], request);
    // While it waits, the draft cannot change under the approval.
    let path = format!("staff/plans/{plan}/versions/{first}");
    let mut changed = terms();
    changed["name"] = json!("Growth Plus");
    let body = json!({ "revision": 1, "terms": changed });
    assert_eq!(
        refusal(&put(&site, &session, &path, body).await),
        (409, "REQUEST_OPEN")
    );
    let twice = ask_to_publish(&site, &session, &plan, &first).await;
    assert_eq!(refusal(&twice), (409, "REQUEST_OPEN"));
    // Nobody approves their own request.
    assert_eq!(
        refusal(&decide(&site, &session, &request, "approve").await),
        (403, "OWN_REQUEST")
    );
    let asked = get(&site, &format!("staff/approvals/{request}"), &finance).await;
    assert_eq!(asked.body["kind"], "plan.publish");
    assert_eq!(asked.body["change"]["version"], 1);
    assert_eq!(asked.body["change"]["replaces"], Value::Null);
    decide(&site, &finance, &request, "approve").await;
    let reply = decide(&site, &session, &request, "carry-out").await;
    assert_eq!(reply.body["status"], "carried_out", "{}", reply.body);

    let seen = version(&site, &session, &plan, &first).await;
    assert_eq!(seen["state"], "published");
    assert!(seen["effectiveFrom"].is_string(), "{seen}");
    assert!(seen.get("requestId").is_none(), "{seen}");
    let listed = get(&site, "staff/plans", &session).await;
    assert_eq!(listed.body["items"][0]["published"]["number"], 1);
    // A published version never changes.
    let body = json!({ "revision": seen["revision"], "terms": changed });
    assert_eq!(
        codes(&put(&site, &session, &path, body).await),
        pairs(&[("state", "NOT_DRAFT")])
    );

    // A change of terms is a new draft, copied, published in its place.
    let reply = post(
        &site,
        &finance,
        &format!("staff/plans/{plan}/versions"),
        json!({ "reason": "New prices for next year" }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let second = reply.body["id"].as_str().unwrap().to_owned();
    let copy = version(&site, &session, &plan, &second).await;
    assert_eq!(copy["number"], 2);
    assert_eq!(copy["terms"], seen["terms"]);
    let draft_path = format!("staff/plans/{plan}/versions/{second}");
    let mut raised = terms();
    raised["prices"][1]["baseAmount"] = json!(30000);
    let body = json!({ "revision": copy["revision"], "terms": raised });
    let reply = put(&site, &finance, &draft_path, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let request = publish(&site, &finance, &session, &plan, &second).await;

    let seen = profile(&site, &session, &plan).await;
    let states: Vec<&str> = seen["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["state"].as_str().unwrap())
        .collect();
    assert_eq!(states, ["published", "retired"]);
    let old = version(&site, &session, &plan, &first).await;
    assert_eq!(old["terms"]["prices"][1]["baseAmount"], 25000);
    assert!(old["retiredAt"].is_string(), "{old}");
    let records = history(&site, &session, &plan).await;
    let published = &records["items"][0];
    assert_eq!(published["action"], "plan.published");
    assert_eq!(published["changes"]["version"], 2);
    assert_eq!(published["changes"]["retired"], 1);
    assert_eq!(published["changes"]["approval"], request);

    // Retiring applies at once and leaves the plan offered to nobody; archiving follows.
    let retire = format!("staff/plans/{plan}/versions/{second}/retire");
    let refused = post(&site, &finance, &retire, json!({})).await;
    assert_eq!(codes(&refused), pairs(&[("reason", "REQUIRED")]));
    let reply = post(&site, &finance, &retire, json!({ "reason": REASON })).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let listed = get(&site, "staff/plans", &session).await;
    assert!(listed.body["items"][0].get("published").is_none());
    let archive = format!("staff/plans/{plan}/versions/{first}/archive");
    let reply = post(&site, &finance, &archive, json!({ "reason": REASON })).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let again = post(&site, &finance, &archive, json!({ "reason": REASON })).await;
    assert_eq!(codes(&again), pairs(&[("state", "NOT_VALID")]));
    assert_eq!(
        version(&site, &session, &plan, &first).await["state"],
        "archived"
    );
    site.close().await;
}

#[tokio::test]
async fn terms_that_cannot_be_published_are_refused() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    let (plan, draft) = create_plan(&site, &session, "growth").await;
    let path = format!("staff/plans/{plan}/versions/{draft}");

    // Currencies that the register does not enable.
    let reply = ask_to_publish(&site, &session, &plan, &draft).await;
    assert_eq!(codes(&reply), pairs(&[("prices", "CURRENCY_DISABLED")]));
    enable(&site, &session, &["UGX", "GHS", "BHD"]).await;

    let cases = [
        (json!({ "markets": [] }), ("markets", "REQUIRED")),
        (json!({ "prices": [] }), ("prices", "REQUIRED")),
        (json!({ "billing": "free" }), ("prices", "FREE_HAS_PRICE")),
        (
            json!({ "billing": "contract" }),
            ("prices", "CONTRACT_PRICED"),
        ),
    ];
    for (change, expected) in cases {
        let mut changed = terms();
        for (key, value) in change.as_object().unwrap() {
            changed[key] = value.clone();
        }
        let revision = version(&site, &session, &plan, &draft).await["revision"].clone();
        let body = json!({ "revision": revision, "terms": changed });
        let reply = put(&site, &session, &path, body).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
        let reply = ask_to_publish(&site, &session, &plan, &draft).await;
        assert_eq!(codes(&reply), pairs(&[expected]), "{change}");
    }
    // A contract has its terms agreed with each organizer, so no price of its own.
    let mut contract = terms();
    contract["billing"] = json!("contract");
    contract["prices"] = json!([]);
    let revision = version(&site, &session, &plan, &draft).await["revision"].clone();
    let body = json!({ "revision": revision, "terms": contract });
    put(&site, &session, &path, body).await;
    let reply = ask_to_publish(&site, &session, &plan, &draft).await;
    assert_eq!(reply.body["outcome"], "requested", "{}", reply.body);
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    decide(&site, &session, &request, "cancel").await;

    // Approved, but a currency was disabled meanwhile: carrying out fails, and the draft
    // stays a draft.
    let revision = version(&site, &session, &plan, &draft).await["revision"].clone();
    let body = json!({ "revision": revision, "terms": terms() });
    put(&site, &session, &path, body).await;
    let reply = ask_to_publish(&site, &session, &plan, &draft).await;
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    decide(&site, &finance, &request, "approve").await;
    let currencies = get(&site, "staff/currencies", &session).await;
    let bhd = currencies.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["code"] == "BHD")
        .unwrap()
        .clone();
    let body = json!({ "status": "disabled", "version": bhd["version"], "reason": REASON });
    let status = format!("staff/currencies/{}/status", bhd["id"].as_str().unwrap());
    let reply = post(&site, &session, &status, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let reply = decide(&site, &session, &request, "carry-out").await;
    assert_eq!(refusal(&reply), (409, "TARGET_CHANGED"));
    assert_eq!(
        version(&site, &session, &plan, &draft).await["state"],
        "draft"
    );
    site.close().await;
}

#[tokio::test]
async fn the_database_keeps_published_terms() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;
    enable(&site, &session, &["UGX", "GHS", "BHD"]).await;
    let (plan, first) = create_plan(&site, &session, "growth").await;
    publish(&site, &session, &finance, &plan, &first).await;
    let staff_id = site.user_id(OWNER).await;
    let version: Uuid = first.parse().unwrap();

    // Past the API, as the application login: every change of terms is refused.
    for sql in [
        format!("UPDATE plan_versions SET name = 'Cheaper' WHERE id = '{version}'"),
        format!("UPDATE plan_versions SET trial_days = 90 WHERE id = '{version}'"),
        format!("UPDATE plan_versions SET state = 'draft' WHERE id = '{version}'"),
        format!("DELETE FROM plan_prices WHERE plan_version_id = '{version}'"),
        format!("INSERT INTO plan_prices VALUES ('{version}', 'USD', 0, 0, 0)"),
        format!("INSERT INTO plan_entitlements VALUES ('{version}', 'api_access', true, NULL)"),
    ] {
        let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
        let error = sqlx::query(sqlx::AssertSqlSafe(sql.clone()))
            .execute(staff.connection())
            .await
            .unwrap_err();
        let code = error.as_database_error().and_then(|e| e.code());
        assert_eq!(code.as_deref(), Some("23514"), "{sql}");
    }
    // A version moves only forward, one step at a time, and never disappears.
    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    let error = sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE plan_versions SET state = 'archived', archived_by = updated_by,
                archived_at = now() WHERE id = '{version}'"
    )))
    .execute(staff.connection())
    .await
    .unwrap_err();
    assert!(error.as_database_error().is_some(), "{error}");
    drop(staff);
    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    let error = sqlx::query(sqlx::AssertSqlSafe(format!(
        "DELETE FROM plan_versions WHERE id = '{version}'"
    )))
    .execute(staff.connection())
    .await
    .unwrap_err();
    let code = error.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("42501"));
    drop(staff);
    let seen = profile(&site, &session, &plan).await;
    assert_eq!(seen["versions"][0]["state"], "published");
    site.close().await;
}

#[tokio::test]
async fn only_the_staff_whose_roles_allow_it_reach_plans() {
    let site = Site::open().await;
    // First, because it reads the only message sent so far.
    let amara = someone(&site, "amara@harbour.test").await;
    let (session, _) = owner(&site).await;
    let (plan, draft) = create_plan(&site, &session, "growth").await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let (admin, _) = colleague(&site, "admin@example.test", &["super_administrator"]).await;
    let (operations, _) = colleague(&site, "ops@example.test", &["operations_administrator"]).await;
    let reads = [
        "staff/plans".to_owned(),
        format!("staff/plans/{plan}"),
        format!("staff/plans/{plan}/versions/{draft}"),
        format!("staff/plans/{plan}/history"),
    ];

    // Support and super administrators read; neither adds, edits or publishes.
    for staff in [&support, &admin] {
        for path in &reads {
            let reply = get(&site, path, staff).await;
            assert_eq!(reply.status, StatusCode::OK, "{path}: {}", reply.body);
        }
        let body = json!({ "reference": "pro", "terms": terms(), "reason": REASON });
        let reply = post(&site, staff, "staff/plans", body).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
        let body = json!({ "revision": 1, "terms": terms() });
        let reply = put(
            &site,
            staff,
            &format!("staff/plans/{plan}/versions/{draft}"),
            body,
        )
        .await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
        let body = json!({ "revision": 1, "reason": REASON });
        let reply = post(
            &site,
            staff,
            &format!("staff/plans/{plan}/versions/{draft}/publish"),
            body,
        )
        .await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    }
    for path in &reads {
        let reply = get(&site, path, &operations).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{path}");
    }

    // Someone outside the staff learns nothing, and a workspace sees no row.
    for path in &reads {
        let reply = get(&site, path, &amara.session).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    let body = json!({ "reference": "pro", "terms": terms(), "reason": REASON });
    let reply = post(&site, &amara.session, "staff/plans", body).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    let missing = get(
        &site,
        &format!("staff/plans/{plan}/versions/{}", Uuid::now_v7()),
        &session,
    )
    .await;
    assert_eq!(refusal(&missing), (404, "NOT_FOUND"));
    let unreadable = get(&site, &format!("staff/plans/{plan}/versions/x"), &session).await;
    assert_eq!(refusal(&unreadable), (404, "NOT_FOUND"));

    let harbour: Uuid = create(&site, &amara, "Harbour Events")
        .await
        .parse()
        .unwrap();
    let amara_id = site.user_id("amara@harbour.test").await;
    let mut inside = TenantTx::begin(&site.database.pool, amara_id, TenantId(harbour))
        .await
        .unwrap();
    for table in ["plans", "plan_versions", "plan_prices", "plan_entitlements"] {
        let sql = sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}"));
        let seen: i64 = sqlx::query_scalar(sql)
            .fetch_one(inside.connection())
            .await
            .unwrap();
        assert_eq!(seen, 0, "{table}");
    }
    drop(inside);
    site.close().await;
}
