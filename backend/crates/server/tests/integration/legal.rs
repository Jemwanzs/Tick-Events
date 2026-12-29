//! Platform legal documents (P04-M6 part 1, P005 §32, D-325), through HTTP and past it,
//! against real PostgreSQL: a draft is published only once someone recorded who reviewed
//! the words as they are and a second person approved; a published version never
//! changes; a later version applies from its start and the one before stays readable;
//! no workspace reads them; and only the staff whose roles allow it reach them.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_core::id::TenantId;
use tickevents_tenancy::{StaffTx, TenantTx};
use time::{Duration, format_description::well_known::Rfc3339};

use crate::{
    accounts::{Reply, START, Site},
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

    // A workspace's transaction reads none of them and changes none.
    let user = site.user_id("amara@harbour.test").await;
    let tenant = TenantId(harbour.parse().unwrap());
    let mut inside = TenantTx::begin(&site.database.pool, user, tenant)
        .await
        .unwrap();
    for sql in [
        "SELECT count(*) FROM legal_documents",
        "SELECT count(*) FROM legal_document_versions",
    ] {
        let seen: i64 = sqlx::query_scalar(sql)
            .fetch_one(inside.connection())
            .await
            .unwrap();
        assert_eq!(seen, 0, "{sql}");
    }
    let done = sqlx::query("UPDATE legal_documents SET updated_at = now()")
        .execute(inside.connection())
        .await
        .unwrap();
    assert_eq!(done.rows_affected(), 0);
    drop(inside);
    site.close().await;
}
