//! Organizer types and verification requirements (P04-M6 part 3a, D-164, D-327),
//! through HTTP and past it, against real PostgreSQL: types are added, changed, retired
//! and restored with their key kept; a requirement is checked against the registers,
//! never changes once added and is retired for good, also past the API; what applies is
//! what matches every condition, so a free organizer is not asked for what sellers are;
//! every change is recorded; and only the staff whose roles allow it reach any of it.
//! Cases (part 3b, D-328): a case keeps what applied when it was opened and follows the
//! review step by step, a workspace reads only its own and changes nothing, and only
//! reviewers take steps.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_core::{clock::Clock, id::TenantId};
use tickevents_tenancy::{StaffTx, TenantTx};
use time::{Duration, format_description::well_known::Rfc3339};
use uuid::Uuid;

use crate::{
    accounts::{Reply, Site},
    approvals::colleague,
    markets::prepared,
    plans::{REASON, codes, create_plan, enable, pairs, post},
    staff::{OWNER, get, owner, refusal, sign_in},
    workspaces::{create, someone},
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

/// Opens a case and answers its id.
async fn open_case(site: &Site, session: &str, body: Value) -> String {
    let reply = post(site, session, "staff/verification/cases", body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["id"].as_str().unwrap().to_owned()
}

async fn case(site: &Site, session: &str, id: &str) -> Value {
    let reply = get(site, &format!("staff/verification/cases/{id}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn step(site: &Site, session: &str, id: &str, body: Value) -> Reply {
    post(
        site,
        session,
        &format!("staff/verification/cases/{id}/steps"),
        body,
    )
    .await
}

/// Takes a step on a case at its current version and expects it to be taken.
async fn take(site: &Site, session: &str, id: &str, mut body: Value) {
    body["version"] = case(site, session, id).await["case"]["version"].clone();
    let reply = step(site, session, id, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
}

/// The numbers of the cases a queue shows.
async fn queue(site: &Site, session: &str, query: &str) -> Vec<Value> {
    let reply = get(site, &format!("staff/verification/cases?{query}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["items"].as_array().unwrap().clone()
}

/// A market, a company type and an individual type, and a certificate asked of
/// companies that sell tickets. Answers the two types.
async fn configured(site: &Site, session: &str) -> (String, String, String) {
    prepared(site, session).await;
    let company = add_type(site, session, "company", "Registered company", "business").await;
    let person = add_type(site, session, "individual", "Individual", "individual").await;
    let certificate = add_requirement(
        site,
        session,
        json!({
            "key": "certificate", "name": "Certificate of incorporation",
            "description": "A copy of the certificate", "evidence": "document",
            "organizerTypeId": company, "appliesTo": "paid_events", "reason": REASON,
        }),
    )
    .await;
    (company, person, certificate)
}

#[tokio::test]
async fn a_case_follows_the_review_and_keeps_what_applied() {
    let site = Site::open().await;
    let amara = someone(&site, "amara@harbour.test").await;
    let (session, secret) = owner(&site).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let (company, person, certificate) = configured(&site, &session).await;

    let reply = post(&site, &session, "staff/verification/cases", json!({})).await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("country", "REQUIRED"),
            ("organizerTypeId", "REQUIRED"),
            ("reason", "REQUIRED"),
            ("tenantId", "REQUIRED"),
        ])
    );
    let unknown = json!({
        "tenantId": Uuid::now_v7(), "organizerTypeId": company, "country": "GB",
        "reason": REASON,
    });
    let reply = post(&site, &session, "staff/verification/cases", unknown).await;
    assert_eq!(codes(&reply), pairs(&[("tenantId", "NOT_FOUND")]));
    let unknown = json!({
        "tenantId": harbour, "organizerTypeId": Uuid::now_v7(), "country": "ZZ",
        "planReference": "nothing", "reason": REASON,
    });
    let reply = post(&site, &session, "staff/verification/cases", unknown).await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("country", "NOT_FOUND"),
            ("organizerTypeId", "NOT_FOUND"),
            ("planReference", "NOT_FOUND"),
        ])
    );

    // A free individual is asked for nothing, so their case is not required and closed.
    let free = open_case(
        &site,
        &session,
        json!({ "tenantId": harbour, "organizerTypeId": person, "country": "GB",
                "reason": REASON }),
    )
    .await;
    let found = case(&site, &session, &free).await;
    assert_eq!(found["case"]["status"], "not_required");
    assert_eq!(found["requirements"], json!([]));
    assert_eq!(found["allowed"], json!([]));

    // A company selling tickets is asked for the certificate.
    let opening = json!({ "tenantId": harbour, "organizerTypeId": company, "country": "GB",
                          "sellsTickets": true, "reason": REASON });
    let id = open_case(&site, &session, opening.clone()).await;
    let reply = post(&site, &session, "staff/verification/cases", opening).await;
    assert_eq!(codes(&reply), pairs(&[("tenantId", "CASE_OPEN")]));
    let found = case(&site, &session, &id).await;
    assert_eq!(found["case"]["status"], "not_submitted");
    assert_eq!(found["case"]["tenantName"], "Harbour Events");
    assert_eq!(found["case"]["organizerTypeName"], "Registered company");
    assert_eq!(found["requirements"][0]["key"], "certificate");
    assert_eq!(found["allowed"], json!(["received", "assigned"]));
    let number = found["case"]["number"].as_i64().unwrap();

    // No decision without a review; what was received needs evidence.
    let reply = step(
        &site,
        &session,
        &id,
        json!({ "version": 1, "step": "verified",
                                                  "reason": "Fine", "evidence": "Seen" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("step", "NOT_ALLOWED")]));
    let reply = step(
        &site,
        &session,
        &id,
        json!({ "version": 1, "step": "received" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("evidence", "REQUIRED")]));
    let reply = step(
        &site,
        &session,
        &id,
        json!({ "version": 9, "step": "received",
                                                  "evidence": "By email" }),
    )
    .await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    take(
        &site,
        &session,
        &id,
        json!({ "step": "received", "evidence": "Certificate sent by email on request" }),
    )
    .await;
    take(&site, &session, &id, json!({ "step": "review_started" })).await;
    let found = case(&site, &session, &id).await;
    assert_eq!(found["case"]["status"], "under_review");
    assert_eq!(
        found["case"]["assignedTo"],
        site.user_id(OWNER).await.0.to_string()
    );
    let reply = step(
        &site,
        &session,
        &id,
        json!({ "version": 3,
                                                  "step": "information_requested" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("reason", "REQUIRED")]));
    take(
        &site,
        &session,
        &id,
        json!({ "step": "information_requested", "reason": "The copy is unreadable" }),
    )
    .await;
    take(
        &site,
        &session,
        &id,
        json!({ "step": "received", "evidence": "A clear copy" }),
    )
    .await;
    take(&site, &session, &id, json!({ "step": "review_started" })).await;

    // Verified with reason and evidence, until a moment within five years.
    let now = site.clock.now();
    let past = (now - Duration::days(1)).format(&Rfc3339).unwrap();
    let reply = step(
        &site,
        &session,
        &id,
        json!({ "version": 6, "step": "verified",
                                                  "reason": "Matches", "evidence": "Seen",
                                                  "expiresAt": past }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("expiresAt", "NOT_VALID")]));
    let reply = step(
        &site,
        &session,
        &id,
        json!({ "version": 6, "step": "verified" }),
    )
    .await;
    assert_eq!(
        codes(&reply),
        pairs(&[("evidence", "REQUIRED"), ("reason", "REQUIRED")])
    );
    let expiry = (now + Duration::days(30)).format(&Rfc3339).unwrap();
    take(
        &site,
        &session,
        &id,
        json!({ "step": "verified", "reason": "Name and number match the register",
                "evidence": "Certificate checked against the public register",
                "expiresAt": expiry }),
    )
    .await;
    let found = case(&site, &session, &id).await;
    assert_eq!(found["case"]["status"], "verified");
    assert!(found["case"]["decidedAt"].is_string());
    assert_eq!(found["allowed"], json!([]));
    let actions: Vec<&str> = found["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["action"].as_str().unwrap())
        .collect();
    assert_eq!(
        actions,
        [
            "opened",
            "received",
            "review_started",
            "information_requested",
            "received",
            "review_started",
            "verified"
        ]
    );
    assert!(found["steps"][6]["by"].is_string());
    assert_eq!(found["steps"][3]["reason"], "The copy is unreadable");

    // A requirement retired later stays in the case judged by it.
    let path = format!("staff/verification/requirements/{certificate}/retire");
    let reply = post(&site, &session, &path, json!({ "reason": REASON })).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let found = case(&site, &session, &id).await;
    assert_eq!(found["requirements"][0]["status"], "retired");

    // The queue filters by status; once the expiry passes, the case is expired.
    let verified = queue(&site, &session, "status=verified").await;
    assert_eq!(verified.len(), 1);
    assert_eq!(verified[0]["number"], number);
    site.clock.advance(Duration::days(31));
    // Signed in again, as the session ended while the clock moved on.
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    assert!(queue(&site, &session, "status=verified").await.is_empty());
    assert_eq!(queue(&site, &session, "status=expired").await.len(), 1);
    assert_eq!(queue(&site, &session, "").await.len(), 2);
    let reply = get(&site, "staff/verification/cases?status=lost", &session).await;
    assert_eq!(codes(&reply), pairs(&[("status", "NOT_VALID")]));
    let reply = get(&site, "staff/verification/cases?assigned=them", &session).await;
    assert_eq!(codes(&reply), pairs(&[("assigned", "NOT_VALID")]));

    // Platform history names who did it; the workspace's own history names nobody.
    let reply = get(&site, "staff/audit", &session).await;
    assert!(
        reply.body["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["action"] == "verification.verified"
                && r["targetKind"] == "verification_case")
    );
    let user = site.user_id(amara.email).await;
    let tenant = TenantId(harbour.parse().unwrap());
    let mut inside = TenantTx::begin(&site.database.pool, user, tenant)
        .await
        .unwrap();
    let unnamed: Vec<(String, Option<Uuid>)> = sqlx::query_as(
        "SELECT action, actor_user_id FROM audit_events
          WHERE action LIKE 'verification.%' ORDER BY occurred_at, id",
    )
    .fetch_all(inside.connection())
    .await
    .unwrap();
    // Two openings and six steps.
    assert_eq!(unnamed.len(), 8);
    assert!(unnamed.iter().all(|(_, by)| by.is_none()));
    drop(inside);
    site.close().await;
}

#[tokio::test]
async fn a_workspace_reads_only_its_own_case_and_changes_nothing() {
    let site = Site::open().await;
    let amara = someone(&site, "amara@harbour.test").await;
    let kofi = someone(&site, "kofi@coast.test").await;
    let (session, _) = owner(&site).await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let coast = create(&site, &kofi, "Coast Events").await;
    let (company, _, _) = configured(&site, &session).await;
    for tenant in [&harbour, &coast] {
        open_case(
            &site,
            &session,
            json!({ "tenantId": tenant, "organizerTypeId": company, "country": "GB",
                    "sellsTickets": true, "reason": REASON }),
        )
        .await;
    }
    let amara_id = site.user_id(amara.email).await;
    let harbour_id = TenantId(harbour.parse().unwrap());

    // Its own case, requirements and history, and nothing of the other workspace's.
    let mut inside = TenantTx::begin(&site.database.pool, amara_id, harbour_id)
        .await
        .unwrap();
    for table in [
        "verification_cases",
        "verification_case_requirements",
        "verification_case_steps",
    ] {
        let tenants: Vec<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT tenant_id FROM {table}"
        )))
        .fetch_all(inside.connection())
        .await
        .unwrap();
        assert_eq!(tenants, [harbour_id.0], "{table}");
    }
    // The console's functions answer nothing outside staff work.
    let cases: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM console_verification_cases(NULL, NULL, NULL, false, now(), 50, 0)",
    )
    .fetch_one(inside.connection())
    .await
    .unwrap();
    assert_eq!(cases, 0);
    let opened: Option<String> = sqlx::query_scalar(
        "SELECT console_open_verification_case(gen_random_uuid(), $1, $2, 'GB', NULL, false,
                '{}', 'not_required', $3, gen_random_uuid(), 'Mine', now(), NULL)",
    )
    .bind(harbour_id.0)
    .bind(company.parse::<Uuid>().unwrap())
    .bind(amara_id.0)
    .fetch_one(inside.connection())
    .await
    .unwrap();
    assert_eq!(opened, None);
    drop(inside);

    // Inside its own workspace, the application login changes no case and no step.
    for sql in [
        "UPDATE verification_cases SET status = 'verified'",
        "DELETE FROM verification_cases",
        "UPDATE verification_case_steps SET reason = 'Changed'",
        "DELETE FROM verification_case_steps",
        "DELETE FROM verification_case_requirements",
    ] {
        let mut inside = TenantTx::begin(&site.database.pool, amara_id, harbour_id)
            .await
            .unwrap();
        let outcome = sqlx::query(sql).execute(inside.connection()).await;
        match outcome {
            Err(error) => {
                let code = error.as_database_error().and_then(|e| e.code());
                assert_eq!(code.as_deref(), Some("42501"), "{sql}");
            }
            Ok(done) => assert_eq!(done.rows_affected(), 0, "{sql}"),
        }
    }
    site.close().await;
}

#[tokio::test]
async fn only_reviewers_take_steps_and_reviewers_are_staff_who_may_review() {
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
    let harbour = create(&site, &amara, "Harbour Events").await;
    let (company, _, _) = configured(&site, &session).await;
    let id = open_case(
        &site,
        &compliance,
        json!({ "tenantId": harbour, "organizerTypeId": company, "country": "GB",
                "sellsTickets": true, "reason": REASON }),
    )
    .await;

    let reply = get(&site, "staff/verification/reviewers", &session).await;
    let names: Vec<&str> = reply.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    let compliance_id = site.user_id("compliance@example.test").await.0.to_string();
    let support_id = site.user_id("support@example.test").await.0.to_string();
    assert!(names.contains(&compliance_id.as_str()));
    assert!(!names.contains(&support_id.as_str()));
    assert_eq!(names.len(), 2);

    let reply = step(
        &site,
        &session,
        &id,
        json!({ "version": 1, "step": "assigned",
                                                  "assigneeId": support_id }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("assigneeId", "NOT_A_REVIEWER")]));
    take(
        &site,
        &session,
        &id,
        json!({ "step": "assigned", "assigneeId": compliance_id }),
    )
    .await;
    let reply = step(
        &site,
        &session,
        &id,
        json!({ "version": 2, "step": "assigned",
                                                  "assigneeId": compliance_id }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("assigneeId", "UNCHANGED")]));
    let mine = queue(&site, &compliance, "assigned=me").await;
    assert_eq!(mine.len(), 1);
    assert!(mine[0]["assignedName"].is_string());
    assert!(queue(&site, &session, "assigned=me").await.is_empty());
    assert!(queue(&site, &session, "assigned=nobody").await.is_empty());

    let reads = [
        "staff/verification/cases".to_owned(),
        format!("staff/verification/cases/{id}"),
        "staff/verification/reviewers".to_owned(),
    ];
    for path in &reads {
        let reply = get(&site, path, &support).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{path}");
        let reply = get(&site, path, &amara.session).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    let body = json!({ "version": 2, "step": "received", "evidence": "By email" });
    let reply = step(&site, &support, &id, body.clone()).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = step(&site, &amara.session, &id, body.clone()).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    let reply = get(
        &site,
        &format!("staff/verification/cases/{}", Uuid::now_v7()),
        &session,
    )
    .await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));

    // A session left open reads, but takes no step until its holder confirms again.
    site.clock.advance(Duration::minutes(15));
    assert_eq!(queue(&site, &compliance, "").await.len(), 1);
    let reply = step(&site, &compliance, &id, body).await;
    assert_eq!(refusal(&reply), (403, "NOT_CONFIRMED"));
    site.close().await;
}
