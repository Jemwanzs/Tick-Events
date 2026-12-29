//! Platform legal documents (P04-M6 part 1, P005 §32, D-325), through HTTP and past it,
//! against real PostgreSQL: a draft is published only once someone recorded who reviewed
//! the words as they are and a second person approved; a published version never
//! changes; a later version applies from its start and the one before stays readable;
//! nobody outside the console reads a draft; only the staff whose roles allow it reach
//! them; and accounts accept the versions in force on registration and when asked, with
//! a record that never changes (P04-M6 part 2, D-326).

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_core::id::TenantId;
use tickevents_tenancy::{StaffTx, TenantTx, UserTx};
use time::{Duration, format_description::well_known::Rfc3339};

use crate::{
    accounts::{PASSWORD, Reply, START, Site},
    approvals::colleague,
    markets::prepared,
    plans::{REASON, codes, decide, pairs, post},
    staff::{OWNER, get, owner, refusal, sign_in},
    workspaces::{create, someone},
};

const STATEMENT: &str = "Reviewed by Sample Name, counsel, on 19 February 2027";

fn words(title: &str) -> Value {
    json!({
        "title": title,
        "body": "These terms apply to every account.\n\nThey change only by a new version.",
        "changeSummary": "First version",
        "acceptance": "account",
    })
}

async fn create_document(site: &Site, session: &str, body: Value) -> Reply {
    post(site, session, "staff/legal", body).await
}

fn terms_of_service() -> Value {
    json!({
        "reference": "terms-of-service",
        "kind": "terms_of_service",
        "audience": "everyone",
        "words": words("Terms of service"),
        "reason": REASON,
    })
}

async fn version(site: &Site, session: &str, document: &str, version: &str) -> Value {
    let path = format!("staff/legal/{document}/versions/{version}");
    let reply = get(site, &path, session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn review(site: &Site, session: &str, document: &str, version: &str, revision: i64) -> Reply {
    let path = format!("staff/legal/{document}/versions/{version}/review");
    let body = json!({ "revision": revision, "statement": STATEMENT });
    post(site, session, &path, body).await
}

async fn ask(
    site: &Site,
    session: &str,
    document: &str,
    version: &str,
    revision: i64,
    starts: Option<time::OffsetDateTime>,
) -> Reply {
    let path = format!("staff/legal/{document}/versions/{version}/publish");
    let mut body = json!({ "revision": revision, "reason": REASON });
    if let Some(starts) = starts {
        body["effectiveFrom"] = json!(starts.format(&Rfc3339).unwrap());
    }
    post(site, session, &path, body).await
}

/// Approves as `checker` and carries out as `maker`.
async fn approved(site: &Site, maker: &str, checker: &str, reply: &Reply) {
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let request = reply.body["requestId"].as_str().unwrap();
    let reply = decide(site, checker, request, "approve").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let reply = decide(site, maker, request, "carry-out").await;
    assert_eq!(reply.body["status"], "carried_out", "{}", reply.body);
}

async fn change(
    site: &Site,
    session: &str,
    document: &str,
    version: &str,
    revision: i64,
    words: Value,
) -> Reply {
    let path = format!("staff/legal/{document}/versions/{version}");
    let body = json!({ "revision": revision, "words": words });
    site.call(Method::PUT, &path, session, Some(body)).await
}

#[tokio::test]
async fn a_reviewed_draft_is_published_by_a_second_person_and_never_changes() {
    let site = Site::open().await;
    let (session, secret) = owner(&site).await;
    let (compliance, _) = colleague(
        &site,
        "compliance@example.test",
        &["compliance_administrator"],
    )
    .await;

    // What cannot be accepted, each with its field.
    let empty = json!({
        "words": { "title": "", "body": " ", "changeSummary": "", "acceptance": "always" },
    });
    let reply = create_document(&site, &session, empty).await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("acceptance", "NOT_VALID"),
            ("audience", "NOT_VALID"),
            ("body", "REQUIRED"),
            ("changeSummary", "REQUIRED"),
            ("kind", "NOT_VALID"),
            ("reason", "REQUIRED"),
            ("reference", "REQUIRED"),
            ("title", "REQUIRED"),
        ])
    );
    let mut country_terms = terms_of_service();
    country_terms["reference"] = json!("country-terms-gb");
    country_terms["kind"] = json!("country_terms");
    let reply = create_document(&site, &session, country_terms.clone()).await;
    assert_eq!(codes(&reply), pairs(&[("country", "REQUIRED")]));
    country_terms["country"] = json!("GB");
    let reply = create_document(&site, &session, country_terms.clone()).await;
    assert_eq!(codes(&reply), pairs(&[("country", "NOT_FOUND")]));
    prepared(&site, &session).await;
    let reply = create_document(&site, &session, country_terms).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);

    // Adding gives a draft that nobody reads; one of a kind for an audience and place.
    let reply = create_document(&site, &session, terms_of_service()).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let document = reply.body["id"].as_str().unwrap().to_owned();
    let first = reply.body["versionId"].as_str().unwrap().to_owned();
    let reply = create_document(&site, &session, terms_of_service()).await;
    assert_eq!(codes(&reply), pairs(&[("reference", "ALREADY_EXISTS")]));
    let mut again = terms_of_service();
    again["reference"] = json!("terms-again");
    let reply = create_document(&site, &session, again).await;
    assert_eq!(codes(&reply), pairs(&[("kind", "ALREADY_EXISTS")]));
    let seen = version(&site, &session, &document, &first).await;
    assert_eq!(seen["state"], "draft");
    assert_eq!(seen["revision"], 1);
    assert!(seen.get("reviewStatement").is_none());

    // Nothing unreviewed is asked to publish, and a review covers only the words read.
    let reply = ask(&site, &session, &document, &first, 1, None).await;
    assert_eq!(codes(&reply), pairs(&[("review", "REQUIRED")]));
    let reply = review(&site, &session, &document, &first, 2).await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    let reply = review(&site, &session, &document, &first, 1).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let mut changed = words("Terms of service");
    changed["body"] = json!("These terms apply to every account, as changed.");
    let reply = change(&site, &session, &document, &first, 1, changed.clone()).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let reply = change(&site, &session, &document, &first, 2, changed).await;
    assert_eq!(codes(&reply), pairs(&[("words", "UNCHANGED")]));
    let seen = version(&site, &session, &document, &first).await;
    assert_eq!(seen["reviewedRevision"], 1);
    assert_eq!(seen["revision"], 2);
    let reply = ask(&site, &session, &document, &first, 2, None).await;
    assert_eq!(codes(&reply), pairs(&[("review", "REQUIRED")]));
    let reply = review(&site, &session, &document, &first, 2).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let reply = ask(&site, &session, &document, &first, 2, Some(START)).await;
    assert_eq!(codes(&reply), pairs(&[("effectiveFrom", "IN_PAST")]));
    let reply = ask(
        &site,
        &session,
        &document,
        &first,
        2,
        Some(START + Duration::days(400)),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("effectiveFrom", "TOO_FAR")]));

    // Asked, it waits for a second person and cannot change meanwhile.
    let asked = ask(&site, &session, &document, &first, 2, None).await;
    assert_eq!(asked.body["outcome"], "requested", "{}", asked.body);
    let request = asked.body["requestId"].as_str().unwrap().to_owned();
    let reply = change(&site, &session, &document, &first, 2, words("Changed")).await;
    assert_eq!(refusal(&reply), (409, "REQUEST_OPEN"));
    let reply = review(&site, &session, &document, &first, 2).await;
    assert_eq!(refusal(&reply), (409, "REQUEST_OPEN"));
    let reply = decide(&site, &session, &request, "approve").await;
    assert_eq!(refusal(&reply), (403, "OWN_REQUEST"));
    approved(&site, &session, &compliance, &asked).await;
    let seen = version(&site, &session, &document, &first).await;
    assert_eq!(seen["state"], "in_force");
    assert_eq!(seen["effectiveFrom"], seen["publishedAt"]);
    assert_eq!(seen["reviewStatement"], STATEMENT);
    assert!(seen.get("requestId").is_none());

    // The database refuses any change to a published version, and any removal.
    let staff_id = site.user_id(OWNER).await;
    for sql in [
        "UPDATE legal_document_versions SET body = 'Rewritten'",
        "UPDATE legal_document_versions SET state = 'draft', published_at = NULL,
                published_by = NULL, effective_from = NULL",
        "DELETE FROM legal_document_versions",
        "DELETE FROM legal_documents",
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

    // A new version is a copy, unreviewed, and applies from its start; the one before
    // stays readable as what applied until then.
    let path = format!("staff/legal/{document}/versions");
    let reply = post(&site, &session, &path, json!({})).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let second = reply.body["id"].as_str().unwrap().to_owned();
    let reply = post(&site, &session, &path, json!({})).await;
    assert_eq!(codes(&reply), pairs(&[("draft", "EXISTS")]));
    let seen = version(&site, &session, &document, &second).await;
    assert_eq!(seen["number"], 2);
    assert!(seen.get("reviewStatement").is_none());
    let mut next = words("Terms of service");
    next["changeSummary"] = json!("Clearer wording");
    let reply = change(&site, &session, &document, &second, 1, next).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    review(&site, &session, &document, &second, 2).await;
    let starts = START + Duration::days(10);
    let asked = ask(&site, &session, &document, &second, 2, Some(starts)).await;
    approved(&site, &session, &compliance, &asked).await;
    let listed = get(&site, "staff/legal", &session).await;
    let item = listed.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["reference"] == "terms-of-service")
        .unwrap()
        .clone();
    assert_eq!(item["inForce"]["number"], 1);
    assert_eq!(item["scheduled"]["number"], 2);
    assert!(item.get("draft").is_none());

    // A third cannot start before the second.
    let reply = post(&site, &session, &path, json!({})).await;
    let third = reply.body["id"].as_str().unwrap().to_owned();
    review(&site, &session, &document, &third, 1).await;
    let reply = ask(
        &site,
        &session,
        &document,
        &third,
        1,
        Some(START + Duration::days(5)),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("effectiveFrom", "BEFORE_LATEST")]));
    let reply = ask(&site, &session, &document, &third, 1, None).await;
    assert_eq!(codes(&reply), pairs(&[("effectiveFrom", "BEFORE_LATEST")]));

    // Once its start passes, the second is in force and the first superseded.
    site.clock.advance(Duration::days(11));
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    let profile = get(&site, &format!("staff/legal/{document}"), &session).await;
    let states: Vec<(i64, &str)> = profile.body["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| (v["number"].as_i64().unwrap(), v["state"].as_str().unwrap()))
        .collect();
    assert_eq!(states, [(3, "draft"), (2, "in_force"), (1, "superseded")]);

    // The history has each step, with the reason or the review.
    let records = get(&site, &format!("staff/legal/{document}/history"), &session).await;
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
            "legal.created",
            "legal.reviewed",
            "legal.draft_changed",
            "legal.reviewed",
            "legal.published",
            "legal.draft_started",
            "legal.draft_changed",
            "legal.reviewed",
            "legal.published",
            "legal.draft_started",
            "legal.reviewed",
        ]
    );
    assert_eq!(records.body["items"][0]["targetName"], "terms-of-service");
    assert_eq!(records.body["items"][0]["reason"], STATEMENT);
    site.close().await;
}

#[tokio::test]
async fn only_the_staff_whose_roles_allow_it_reach_legal_documents() {
    let site = Site::open().await;
    let amara = someone(&site, "amara@harbour.test").await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let (session, _) = owner(&site).await;
    let (compliance, _) = colleague(
        &site,
        "compliance@example.test",
        &["compliance_administrator"],
    )
    .await;
    let (security, _) =
        colleague(&site, "security@example.test", &["security_administrator"]).await;
    let (finance, _) = colleague(&site, "finance@example.test", &["finance_administrator"]).await;

    // Compliance adds, reviews and asks; the owner approves.
    let reply = create_document(&site, &compliance, terms_of_service()).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let document = reply.body["id"].as_str().unwrap().to_owned();
    let first = reply.body["versionId"].as_str().unwrap().to_owned();
    review(&site, &compliance, &document, &first, 1).await;
    let asked = ask(&site, &compliance, &document, &first, 1, None).await;
    let request = asked.body["requestId"].as_str().unwrap().to_owned();

    // Reviewing requests is not enough to approve a legal document.
    let reply = decide(&site, &security, &request, "approve").await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    for path in [
        "staff/legal".to_owned(),
        format!("staff/legal/{document}"),
        format!("staff/legal/{document}/versions/{first}"),
        format!("staff/legal/{document}/history"),
    ] {
        for who in [&security, &finance] {
            assert_eq!(refusal(&get(&site, &path, who).await), (403, "NOT_ALLOWED"));
        }
    }
    let reply = create_document(&site, &finance, terms_of_service()).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = review(&site, &finance, &document, &first, 1).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    approved(&site, &compliance, &session, &asked).await;

    // A workspace's transaction reads the published version and no draft, and changes
    // nothing.
    let path = format!("staff/legal/{document}/versions");
    let reply = post(&site, &compliance, &path, json!({})).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let mut unpublished = terms_of_service();
    unpublished["reference"] = json!("privacy");
    unpublished["kind"] = json!("privacy_notice");
    let reply = create_document(&site, &compliance, unpublished).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let user = site.user_id("amara@harbour.test").await;
    let tenant = TenantId(harbour.parse().unwrap());
    let mut inside = TenantTx::begin(&site.database.pool, user, tenant)
        .await
        .unwrap();
    for (sql, expected) in [
        ("SELECT count(*) FROM legal_documents", 1),
        ("SELECT count(*) FROM legal_document_versions", 1),
        (
            "SELECT count(*) FROM legal_document_versions WHERE state = 'draft'",
            0,
        ),
        ("SELECT count(*) FROM legal_acceptances", 0),
    ] {
        let seen: i64 = sqlx::query_scalar(sql)
            .fetch_one(inside.connection())
            .await
            .unwrap();
        assert_eq!(seen, expected, "{sql}");
    }
    let done = sqlx::query("UPDATE legal_documents SET updated_at = now()")
        .execute(inside.connection())
        .await
        .unwrap();
    assert_eq!(done.rows_affected(), 0);
    drop(inside);
    site.close().await;
}

/// Publishes the first version of a new document at once, as `maker` with `checker`.
async fn published(site: &Site, maker: &str, checker: &str, body: Value) -> (String, String) {
    let reply = create_document(site, maker, body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let document = reply.body["id"].as_str().unwrap().to_owned();
    let first = reply.body["versionId"].as_str().unwrap().to_owned();
    review(site, maker, &document, &first, 1).await;
    let asked = ask(site, maker, &document, &first, 1, None).await;
    approved(site, maker, checker, &asked).await;
    (document, first)
}

fn registration(email: &str, accepted: Option<Value>) -> Value {
    let mut body = json!({ "firstName": "Sample", "email": email, "password": PASSWORD });
    if let Some(accepted) = accepted {
        body["acceptedVersions"] = accepted;
    }
    body
}

async fn accept(site: &Site, session: &str, versions: Value) -> Reply {
    let body = json!({ "versions": versions });
    site.call(
        Method::POST,
        "account/legal/acceptances",
        session,
        Some(body),
    )
    .await
}

fn references(list: &Value) -> Vec<(String, i64)> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let reference = v["reference"].as_str().unwrap().to_owned();
            (reference, v["number"].as_i64().unwrap())
        })
        .collect()
}

#[tokio::test]
async fn accounts_accept_the_versions_in_force_and_the_record_never_changes() {
    let site = Site::open().await;
    // An account made before anything asked for acceptance.
    let amara = someone(&site, "amara@harbour.test").await;
    let (session, _) = owner(&site).await;
    let (compliance, compliance_secret) = colleague(
        &site,
        "compliance@example.test",
        &["compliance_administrator"],
    )
    .await;

    // Nothing published: nothing listed, nothing asked.
    let reply = site.call(Method::GET, "legal", "", None).await;
    assert_eq!(reply.body["items"], json!([]), "{}", reply.body);
    let reply = get(&site, "account/legal", &amara.session).await;
    assert_eq!(reply.body["pending"], json!([]), "{}", reply.body);

    // A draft answers like a missing document.
    let reply = create_document(&site, &compliance, terms_of_service()).await;
    let document = reply.body["id"].as_str().unwrap().to_owned();
    let first = reply.body["versionId"].as_str().unwrap().to_owned();
    for path in [
        "legal/terms-of-service",
        "legal/terms-of-service/versions/1",
    ] {
        let reply = site.call(Method::GET, path, "", None).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
    }

    // Published, the terms are asked of every account; a notice asking nothing is not,
    // nor is a document for attendees, who have no account.
    review(&site, &compliance, &document, &first, 1).await;
    let asked = ask(&site, &compliance, &document, &first, 1, None).await;
    approved(&site, &compliance, &session, &asked).await;
    let mut notice = terms_of_service();
    notice["reference"] = json!("privacy-notice");
    notice["kind"] = json!("privacy_notice");
    notice["words"]["acceptance"] = json!("none");
    published(&site, &compliance, &session, notice).await;
    let mut refunds = terms_of_service();
    refunds["reference"] = json!("refunds");
    refunds["kind"] = json!("refund_policy");
    refunds["audience"] = json!("attendees");
    published(&site, &compliance, &session, refunds).await;
    let reply = site.call(Method::GET, "legal", "", None).await;
    assert_eq!(
        references(&reply.body["items"]),
        [
            ("privacy-notice".to_owned(), 1),
            ("refunds".to_owned(), 1),
            ("terms-of-service".to_owned(), 1)
        ]
    );
    let reply = site
        .call(Method::GET, "legal/terms-of-service", "", None)
        .await;
    assert_eq!(reply.body["current"]["number"], 1, "{}", reply.body);
    assert_eq!(reply.body["current"]["versionId"], first.as_str());
    assert!(
        reply.body["current"]["body"]
            .as_str()
            .unwrap()
            .contains("every account")
    );
    assert!(reply.body["current"].get("reviewStatement").is_none());

    // The form must send exactly the versions asked for.
    let reply = site
        .post("registrations", registration("sam@example.test", None))
        .await;
    assert_eq!(codes(&reply), pairs(&[("acceptedVersions", "REQUIRED")]));
    let stale = json!([first, "0190f0f0-0000-7000-8000-000000000000"]);
    let reply = site
        .post(
            "registrations",
            registration("sam@example.test", Some(stale)),
        )
        .await;
    assert_eq!(codes(&reply), pairs(&[("acceptedVersions", "OUT_OF_DATE")]));
    assert!(site.mail().await.is_empty());
    let reply = site
        .post(
            "registrations",
            registration("sam@example.test", Some(json!([first]))),
        )
        .await;
    assert_eq!(reply.status, StatusCode::ACCEPTED, "{}", reply.body);
    let sam = site.user_id("sam@example.test").await;
    let reply = get(&site, &format!("staff/people/{}", sam.0), &session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(
        reply.body["acceptances"][0]["reference"],
        "terms-of-service"
    );
    assert_eq!(reply.body["acceptances"][0]["way"], "registration");

    // The earlier account is asked, accepts once, and a second click changes nothing.
    let reply = get(&site, "account/legal", &amara.session).await;
    assert_eq!(
        references(&reply.body["pending"]),
        [("terms-of-service".to_owned(), 1)]
    );
    let reply = accept(&site, &amara.session, json!([])).await;
    assert_eq!(codes(&reply), pairs(&[("versions", "REQUIRED")]));
    for _ in 0..2 {
        let reply = accept(&site, &amara.session, json!([first])).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    }
    let reply = get(&site, "account/legal", &amara.session).await;
    assert_eq!(reply.body["pending"], json!([]));
    assert_eq!(reply.body["accepted"][0]["way"], "prompt");
    let activity = get(&site, "account/activity", &amara.session).await;
    let accepted = activity.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["action"] == "legal.accepted")
        .count();
    assert_eq!(accepted, 1);
    let seen = version(&site, &session, &document, &first).await;
    assert_eq!(seen["acceptances"], 2);

    // A new version to start later is shown in advance and asked once it starts; the
    // old one cannot be accepted any more.
    let path = format!("staff/legal/{document}/versions");
    let reply = post(&site, &compliance, &path, json!({})).await;
    let second = reply.body["id"].as_str().unwrap().to_owned();
    review(&site, &compliance, &document, &second, 1).await;
    let starts = START + Duration::days(3);
    let asked = ask(&site, &compliance, &document, &second, 1, Some(starts)).await;
    approved(&site, &compliance, &session, &asked).await;
    let reply = site
        .call(Method::GET, "legal/terms-of-service", "", None)
        .await;
    assert_eq!(reply.body["upcoming"][0]["number"], 2, "{}", reply.body);
    let reply = get(&site, "account/legal", &amara.session).await;
    assert_eq!(reply.body["pending"], json!([]));
    site.clock.advance(Duration::days(4));
    let amara_session = sign_in(&site, amara.email, &amara.secret, false)
        .await
        .cookie();
    let reply = get(&site, "account/legal", &amara_session).await;
    assert_eq!(
        references(&reply.body["pending"]),
        [("terms-of-service".to_owned(), 2)]
    );
    let reply = accept(&site, &amara_session, json!([first])).await;
    assert_eq!(codes(&reply), pairs(&[("versions", "OUT_OF_DATE")]));
    let reply = site
        .call(Method::GET, "legal/terms-of-service", "", None)
        .await;
    assert_eq!(
        references(&reply.body["earlier"]),
        [("terms-of-service".to_owned(), 1)]
    );
    let reply = site
        .call(Method::GET, "legal/terms-of-service/versions/1", "", None)
        .await;
    assert_eq!(reply.body["number"], 1, "{}", reply.body);

    // The record is the account's own and never changes; nobody records an acceptance
    // for someone else or for a draft.
    let user = site.user_id("amara@harbour.test").await;
    let compliance = sign_in(&site, "compliance@example.test", &compliance_secret, false)
        .await
        .cookie();
    let reply = post(&site, &compliance, &path, json!({})).await;
    let draft_id = reply.body["id"].as_str().unwrap().to_owned();
    let insert = "INSERT INTO legal_acceptances (id, user_id, version_id, way, accepted_at)
                  VALUES (gen_random_uuid(), $1, $2, 'prompt', now())";
    let second: uuid::Uuid = second.parse().unwrap();
    let draft: uuid::Uuid = draft_id.parse().unwrap();
    for (sql, binds) in [
        ("UPDATE legal_acceptances SET way = 'prompt'", None),
        ("DELETE FROM legal_acceptances", None),
        (insert, Some((sam.0, second))),
        (insert, Some((user.0, draft))),
    ] {
        let mut own = UserTx::begin(&site.database.pool, user).await.unwrap();
        let mut query = sqlx::query(sql);
        if let Some((who, which)) = binds {
            query = query.bind(who).bind(which);
        }
        let error = query.execute(own.connection()).await.unwrap_err();
        let code = error.as_database_error().and_then(|e| e.code());
        assert!(
            matches!(code.as_deref(), Some("42501" | "23514")),
            "{sql}: {code:?}"
        );
    }
    let mut own = UserTx::begin(&site.database.pool, user).await.unwrap();
    let seen: i64 = sqlx::query_scalar("SELECT count(*) FROM legal_acceptances")
        .fetch_one(own.connection())
        .await
        .unwrap();
    assert_eq!(seen, 1, "only its own");
    drop(own);
    site.close().await;
}
