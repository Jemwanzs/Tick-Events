//! Organizer types and verification requirements (P04-M6 part 3a, D-164, D-327),
//! through HTTP and past it, against real PostgreSQL: types are added, changed, retired
//! and restored with their key kept; a requirement is checked against the registers,
//! never changes once added and is retired for good, also past the API; what applies is
//! what matches every condition, so a free organizer is not asked for what sellers are;
//! every change is recorded; and only the staff whose roles allow it reach any of it.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_tenancy::StaffTx;
use time::Duration;
use uuid::Uuid;

use crate::{
    accounts::{Reply, Site},
    approvals::colleague,
    markets::prepared,
    plans::{REASON, codes, create_plan, enable, pairs, post},
    staff::{OWNER, get, owner, refusal},
    workspaces::someone,
};

async fn put(site: &Site, session: &str, path: &str, body: Value) -> Reply {
    site.call(Method::PUT, path, session, Some(body)).await
}

/// Adds a type and answers its id.
async fn add_type(site: &Site, session: &str, key: &str, name: &str, group: &str) -> String {
    let body = json!({
        "key": key, "name": name, "description": format!("{name}, as they say"),
        "group": group, "reason": REASON,
    });
    let reply = post(site, session, "staff/verification/organizer-types", body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["id"].as_str().unwrap().to_owned()
}

/// Adds a requirement and answers its id.
async fn add_requirement(site: &Site, session: &str, body: Value) -> String {
    let reply = post(site, session, "staff/verification/requirements", body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["id"].as_str().unwrap().to_owned()
}

async fn setup(site: &Site, session: &str) -> Value {
    let reply = get(site, "staff/verification", session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

/// The keys of the requirements that apply, sorted.
async fn applicable(site: &Site, session: &str, query: &str) -> Vec<String> {
    let reply = get(
        site,
        &format!("staff/verification/applicable?{query}"),
        session,
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let mut keys: Vec<String> = reply.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["key"].as_str().unwrap().to_owned())
        .collect();
    keys.sort();
    keys
}

async fn actions(site: &Site, session: &str, id: &str) -> Vec<String> {
    let reply = get(site, &format!("staff/verification/history/{id}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["action"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn types_change_with_their_key_kept_and_are_retired_and_restored() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;

    let reply = post(
        &site,
        &session,
        "staff/verification/organizer-types",
        json!({}),
    )
    .await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("description", "REQUIRED"),
            ("group", "REQUIRED"),
            ("key", "REQUIRED"),
            ("name", "REQUIRED"),
            ("reason", "REQUIRED"),
        ])
    );
    let body = json!({
        "key": "Sole-Trader", "name": "x".repeat(81), "description": "x".repeat(501),
        "group": "company", "reason": REASON,
    });
    let reply = post(&site, &session, "staff/verification/organizer-types", body).await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("description", "TOO_LONG"),
            ("group", "NOT_VALID"),
            ("key", "NOT_VALID"),
            ("name", "TOO_LONG"),
        ])
    );

    let trader = add_type(&site, &session, "sole_trader", "Sole trader", "business").await;
    add_type(&site, &session, "individual", "Individual", "individual").await;
    let body = json!({
        "key": "sole_trader", "name": "SOLE TRADER", "description": "Again",
        "group": "business", "reason": REASON,
    });
    let reply = post(&site, &session, "staff/verification/organizer-types", body).await;
    assert_eq!(
        codes(&reply),
        pairs(&[("key", "ALREADY_EXISTS"), ("name", "ALREADY_EXISTS")])
    );

    // By group, then by name.
    let found = setup(&site, &session).await;
    let names: Vec<&str> = found["types"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Individual", "Sole trader"]);
    assert_eq!(found["types"][1]["status"], "active");
    assert_eq!(found["types"][1]["version"], 1);

    let path = format!("staff/verification/organizer-types/{trader}");
    let reply = put(
        &site,
        &session,
        &path,
        json!({ "version": 1, "reason": REASON }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("change", "UNCHANGED")]));
    let body = json!({ "version": 1, "name": "Individual", "reason": REASON });
    let reply = put(&site, &session, &path, body).await;
    assert_eq!(codes(&reply), pairs(&[("name", "ALREADY_EXISTS")]));
    let body = json!({ "version": 1, "name": "Sole proprietor", "group": "individual",
                       "reason": REASON });
    let reply = put(&site, &session, &path, body.clone()).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let reply = put(&site, &session, &path, body).await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    // The key is not something a change can carry.
    let body = json!({ "version": 2, "key": "other", "reason": REASON });
    let reply = put(&site, &session, &path, body).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.body);

    let body = json!({ "version": 2, "status": "retired", "reason": REASON });
    let reply = put(&site, &session, &path, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let body = json!({ "version": 3, "status": "active", "reason": REASON });
    let reply = put(&site, &session, &path, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);

    let found = setup(&site, &session).await;
    let changed = found["types"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == trader.as_str())
        .unwrap();
    assert_eq!(changed["key"], "sole_trader");
    assert_eq!(changed["name"], "Sole proprietor");
    assert_eq!(changed["group"], "individual");
    assert_eq!(changed["version"], 4);
    assert_eq!(
        actions(&site, &session, &trader).await,
        [
            "organizer_type.restored",
            "organizer_type.retired",
            "organizer_type.changed",
            "organizer_type.created",
        ]
    );
    let reply = get(&site, "staff/audit", &session).await;
    let latest = &reply.body["items"][0];
    assert_eq!(latest["targetKind"], "organizer_type");
    assert_eq!(latest["targetName"], "sole_trader");
    assert_eq!(latest["reason"], REASON);
    site.close().await;
}

#[tokio::test]
async fn what_applies_matches_every_condition_and_requirements_never_change() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    prepared(&site, &session).await;
    enable(&site, &session, &["UGX", "GHS", "BHD"]).await;
    create_plan(&site, &session, "growth").await;
    let company = add_type(&site, &session, "company", "Registered company", "business").await;
    let person = add_type(&site, &session, "individual", "Individual", "individual").await;

    let reply = post(
        &site,
        &session,
        "staff/verification/requirements",
        json!({}),
    )
    .await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("appliesTo", "REQUIRED"),
            ("description", "REQUIRED"),
            ("evidence", "REQUIRED"),
            ("key", "REQUIRED"),
            ("name", "REQUIRED"),
            ("reason", "REQUIRED"),
        ])
    );
    let base = json!({
        "key": "certificate", "name": "Certificate of incorporation",
        "description": "A copy of the certificate; the name must match the workspace.",
        "evidence": "document", "appliesTo": "all_events", "reason": REASON,
    });
    let mut unknown = base.clone();
    unknown["organizerTypeId"] = json!(Uuid::now_v7());
    unknown["country"] = json!("ZZ");
    unknown["planReference"] = json!("nothing");
    unknown["evidence"] = json!("photo");
    let reply = post(&site, &session, "staff/verification/requirements", unknown).await;
    assert_eq!(codes(&reply), pairs(&[("evidence", "NOT_VALID")]));
    let mut unknown = base.clone();
    unknown["organizerTypeId"] = json!(Uuid::now_v7());
    unknown["country"] = json!("ZZ");
    unknown["planReference"] = json!("nothing");
    let reply = post(&site, &session, "staff/verification/requirements", unknown).await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("country", "NOT_FOUND"),
            ("organizerTypeId", "NOT_FOUND"),
            ("planReference", "NOT_FOUND"),
        ])
    );

    // A statement from everyone; papers from companies; a tax number from whoever sells
    // tickets in Great Britain; a contract for the growth plan.
    let mut everyone = base.clone();
    everyone["key"] = json!("accurate_details");
    everyone["name"] = json!("The details are accurate");
    everyone["evidence"] = json!("statement");
    add_requirement(&site, &session, everyone).await;
    let mut papers = base.clone();
    papers["organizerTypeId"] = json!(company);
    let certificate = add_requirement(&site, &session, papers).await;
    let mut sellers = base.clone();
    sellers["key"] = json!("tax_number");
    sellers["name"] = json!("Tax number");
    sellers["evidence"] = json!("detail");
    sellers["country"] = json!("GB");
    sellers["appliesTo"] = json!("paid_events");
    add_requirement(&site, &session, sellers).await;
    let mut contract = base.clone();
    contract["key"] = json!("growth_contract");
    contract["planReference"] = json!("growth");
    add_requirement(&site, &session, contract).await;
    let mut again = base.clone();
    again["key"] = json!("certificate");
    let reply = post(&site, &session, "staff/verification/requirements", again).await;
    assert_eq!(codes(&reply), pairs(&[("key", "ALREADY_EXISTS")]));

    // A free individual is asked for the statement alone (P006 §8).
    let free = format!("organizerType={person}&country=GB");
    assert_eq!(
        applicable(&site, &session, &free).await,
        ["accurate_details"]
    );
    let selling = format!("organizerType={person}&country=GB&sellsTickets=true");
    assert_eq!(
        applicable(&site, &session, &selling).await,
        ["accurate_details", "tax_number"]
    );
    let company_growth =
        format!("organizerType={company}&country=GB&planReference=growth&sellsTickets=true");
    assert_eq!(
        applicable(&site, &session, &company_growth).await,
        [
            "accurate_details",
            "certificate",
            "growth_contract",
            "tax_number"
        ]
    );
    let elsewhere = format!("organizerType={company}&country=UG&sellsTickets=true");
    assert_eq!(
        applicable(&site, &session, &elsewhere).await,
        ["accurate_details", "certificate"]
    );
    let reply = get(&site, "staff/verification/applicable", &session).await;
    assert_eq!(codes(&reply), pairs(&[("organizerType", "REQUIRED")]));
    let reply = get(
        &site,
        &format!(
            "staff/verification/applicable?organizerType={}",
            Uuid::now_v7()
        ),
        &session,
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("organizerType", "NOT_FOUND")]));
    let reply = get(&site, "staff/verification/applicable?colour=red", &session).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.body);

    // The type's count of what names it.
    let found = setup(&site, &session).await;
    let counted = found["types"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == company.as_str())
        .unwrap();
    assert_eq!(counted["requirements"], 1);

    // Retired for good: nobody is asked for it, and it cannot come back.
    let path = format!("staff/verification/requirements/{certificate}/retire");
    let reply = post(&site, &session, &path, json!({})).await;
    assert_eq!(codes(&reply), pairs(&[("reason", "REQUIRED")]));
    let reply = post(&site, &session, &path, json!({ "reason": REASON })).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let reply = post(&site, &session, &path, json!({ "reason": REASON })).await;
    assert_eq!(codes(&reply), pairs(&[("status", "RETIRED")]));
    assert_eq!(
        applicable(&site, &session, &elsewhere).await,
        ["accurate_details"]
    );
    let found = setup(&site, &session).await;
    let last = found["requirements"].as_array().unwrap().last().unwrap();
    assert_eq!(last["key"], "certificate");
    assert_eq!(last["status"], "retired");
    assert!(last["retiredAt"].is_string());
    assert_eq!(
        actions(&site, &session, &certificate).await,
        [
            "verification_requirement.retired",
            "verification_requirement.added"
        ]
    );

    // A retired type takes no new requirements.
    let path = format!("staff/verification/organizer-types/{company}");
    let body = json!({ "version": 1, "status": "retired", "reason": REASON });
    let reply = put(&site, &session, &path, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let mut late = base.clone();
    late["key"] = json!("late");
    late["organizerTypeId"] = json!(company);
    let reply = post(&site, &session, "staff/verification/requirements", late).await;
    assert_eq!(codes(&reply), pairs(&[("organizerTypeId", "RETIRED")]));

    // Past the API: the words of a requirement never change, and a retired one stays
    // retired, whatever a member of staff sends.
    let owner_id = site.user_id(OWNER).await;
    let mut tx = StaffTx::begin(&site.database.pool, owner_id).await.unwrap();
    let changed = sqlx::query("UPDATE verification_requirements SET name = 'Other'")
        .execute(tx.connection())
        .await;
    assert!(changed.is_err(), "the words of a requirement changed");
    drop(tx);
    let mut tx = StaffTx::begin(&site.database.pool, owner_id).await.unwrap();
    let restored = sqlx::query(
        "UPDATE verification_requirements SET status = 'active', retired_by = NULL,
                retired_at = NULL WHERE key = 'certificate'",
    )
    .execute(tx.connection())
    .await
    .unwrap();
    assert_eq!(
        restored.rows_affected(),
        0,
        "a retired requirement came back"
    );
    drop(tx);
    site.close().await;
}

#[tokio::test]
async fn only_the_staff_whose_roles_allow_it_reach_verification() {
    let site = Site::open().await;
    let amara = someone(&site, "amara@harbour.test").await;
    let (session, _) = owner(&site).await;
    let (compliance, _) = colleague(
        &site,
        "compliance@example.test",
        &["compliance_administrator"],
    )
    .await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let (operations, _) = colleague(
        &site,
        "operations@example.test",
        &["operations_administrator"],
    )
    .await;
    let kind = add_type(&site, &session, "individual", "Individual", "individual").await;
    let reads = [
        "staff/verification".to_owned(),
        format!("staff/verification/applicable?organizerType={kind}"),
        format!("staff/verification/history/{kind}"),
    ];
    let made = json!({
        "key": "agency", "name": "Agency", "description": "Organizes for others",
        "group": "agency", "reason": REASON,
    });

    for path in &reads {
        let reply = get(&site, path, &compliance).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}: {}", reply.body);
    }
    for staff in [&support, &operations] {
        for path in &reads {
            let reply = get(&site, path, staff).await;
            assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{path}");
        }
        let reply = post(
            &site,
            staff,
            "staff/verification/organizer-types",
            made.clone(),
        )
        .await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    }
    for path in &reads {
        let reply = get(&site, path, &amara.session).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    let reply = post(
        &site,
        &amara.session,
        "staff/verification/organizer-types",
        made.clone(),
    )
    .await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    let reply = get(
        &site,
        &format!("staff/verification/history/{}", Uuid::now_v7()),
        &session,
    )
    .await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));

    let reply = post(
        &site,
        &compliance,
        "staff/verification/organizer-types",
        made.clone(),
    )
    .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);

    // A session left open reads, but changes nothing until its holder confirms again.
    site.clock.advance(Duration::minutes(15));
    let reply = get(&site, "staff/verification", &compliance).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let mut other = made;
    other["key"] = json!("charity");
    other["name"] = json!("Charity");
    let reply = post(
        &site,
        &compliance,
        "staff/verification/organizer-types",
        other,
    )
    .await;
    assert_eq!(refusal(&reply), (403, "NOT_CONFIRMED"));
    site.close().await;
}
