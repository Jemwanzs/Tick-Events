//! Support cases (P04-M7 part 1, D-329), through HTTP and past it, against real
//! PostgreSQL: a case goes between the person who asked and support until it is closed,
//! with every move where the rules allow it; the person reads replies signed by
//! Tick'Events support and never an internal note, a staff name or the history; nobody
//! else reads or moves a case, also past the API; and only the staff whose roles allow
//! it reach the queue.

use axum::http::StatusCode;
use serde_json::{Value, json};
use tickevents_core::id::UserId;
use tickevents_tenancy::UserTx;
use uuid::Uuid;

use crate::{
    accounts::{Reply, Site},
    approvals::colleague,
    plans::{codes, pairs, post},
    staff::{get, owner, refusal},
    workspaces::{create, someone},
};

const QUESTION: &str = "The scanner page does not load on my phone";

/// Opens a case as a person and answers its id.
async fn open(site: &Site, session: &str, body: Value) -> String {
    let reply = post(site, session, "support/cases", body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["id"].as_str().unwrap().to_owned()
}

fn question() -> Value {
    json!({ "category": "technical", "subject": QUESTION,
            "body": "It stays blank after I sign in." })
}

/// The person's own view of a case.
async fn own(site: &Site, session: &str, id: &str) -> Value {
    let reply = get(site, &format!("support/cases/{id}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

/// The console's view of a case.
async fn console(site: &Site, session: &str, id: &str) -> Value {
    let reply = get(site, &format!("staff/support/cases/{id}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn step(site: &Site, session: &str, id: &str, body: Value) -> Reply {
    post(
        site,
        session,
        &format!("staff/support/cases/{id}/steps"),
        body,
    )
    .await
}

/// Takes a step at the case's current version and expects it to be taken.
async fn take(site: &Site, session: &str, id: &str, mut body: Value) {
    body["version"] = console(site, session, id).await["case"]["version"].clone();
    let reply = step(site, session, id, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
}

async fn status(site: &Site, session: &str, id: &str) -> String {
    console(site, session, id).await["case"]["status"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The numbers of the cases a queue shows.
async fn queue(site: &Site, session: &str, query: &str) -> Vec<i64> {
    let reply = get(site, &format!("staff/support/cases?{query}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["number"].as_i64().unwrap())
        .collect()
}

#[tokio::test]
async fn a_case_goes_between_the_person_and_support_until_it_is_closed() {
    let site = Site::open().await;
    let amara = someone(&site, "amara@harbour.test").await;
    let harbour = create(&site, &amara, "Harbour Events").await;
    let (session, _) = owner(&site).await;
    let (agent, _) = colleague(&site, "agent@example.test", &["support_administrator"]).await;
    let agent_id = site.user_id("agent@example.test").await.0;

    let reply = post(&site, &amara.session, "support/cases", json!({})).await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("body", "REQUIRED"),
            ("category", "REQUIRED"),
            ("subject", "REQUIRED"),
        ])
    );
    let mut long = question();
    long["category"] = json!("refunds");
    long["subject"] = json!("x".repeat(151));
    long["body"] = json!("y".repeat(5001));
    let reply = post(&site, &amara.session, "support/cases", long).await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("body", "TOO_LONG"),
            ("category", "NOT_VALID"),
            ("subject", "TOO_LONG"),
        ])
    );

    let mut about = question();
    about["workspaceId"] = json!(harbour);
    let id = open(&site, &amara.session, about).await;
    let mine = own(&site, &amara.session, &id).await;
    assert_eq!(mine["case"]["status"], "open");
    assert_eq!(mine["case"]["workspaceName"], "Harbour Events");
    assert_eq!(mine["messages"].as_array().unwrap().len(), 1);
    assert_eq!(mine["messages"][0]["fromStaff"], false);
    let number = mine["case"]["number"].as_i64().unwrap();
    let listed = get(&site, "support/cases", &amara.session).await;
    assert_eq!(listed.body["total"], 1);

    // Support sees it in the queue, with the person's name and the workspace's state.
    let seen = console(&site, &agent, &id).await;
    assert_eq!(seen["case"]["priority"], "normal");
    assert_eq!(seen["case"]["workspaceState"], "draft");
    assert_eq!(seen["case"]["requesterName"], "Ana");
    assert_eq!(
        seen["allowed"],
        json!([
            "assigned",
            "started",
            "awaiting_customer",
            "awaiting_review",
            "resolved",
            "closed",
            "priority"
        ])
    );
    assert_eq!(queue(&site, &agent, "status=active").await, [number]);
    assert_eq!(queue(&site, &agent, "assigned=nobody").await, [number]);
    assert_eq!(
        queue(&site, &agent, &format!("q=S-{number}")).await,
        [number]
    );
    assert_eq!(queue(&site, &agent, "q=scanner").await, [number]);
    assert!(queue(&site, &agent, "q=refund").await.is_empty());
    assert!(queue(&site, &agent, "status=resolved").await.is_empty());

    // Naming the agent assigns it; starting work moves it on.
    take(
        &site,
        &session,
        &id,
        json!({ "step": "assigned", "assigneeId": agent_id }),
    )
    .await;
    assert_eq!(status(&site, &agent, &id).await, "assigned");
    assert_eq!(queue(&site, &agent, "assigned=me").await, [number]);
    take(&site, &agent, &id, json!({ "step": "started" })).await;
    assert_eq!(status(&site, &agent, &id).await, "in_progress");
    take(
        &site,
        &agent,
        &id,
        json!({ "step": "priority", "priority": "high", "reason": "Event this week" }),
    )
    .await;
    assert_eq!(queue(&site, &agent, "priority=high").await, [number]);
    let version = console(&site, &agent, &id).await["case"]["version"].clone();
    let reply = step(
        &site,
        &agent,
        &id,
        json!({ "version": version, "step": "priority", "priority": "high" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("priority", "UNCHANGED")]));

    // A note stays with staff; a reply reaches the person, signed by support, with an
    // email that names the case and not the words.
    let reply = post(
        &site,
        &agent,
        &format!("staff/support/cases/{id}/notes"),
        json!({ "body": "Probably the camera permission" }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let version = console(&site, &agent, &id).await["case"]["version"].clone();
    let reply = post(
        &site,
        &agent,
        &format!("staff/support/cases/{id}/replies"),
        json!({ "version": version, "body": "Please allow the camera and try again.",
                "awaitCustomer": true }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(status(&site, &agent, &id).await, "awaiting_customer");
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1);
    assert!(mail[0].contains(&format!("S-{number}")), "{}", mail[0]);
    assert!(mail[0].contains(&format!("/account/support/{id}")));
    assert!(!mail[0].contains("camera"));

    let mine = own(&site, &amara.session, &id).await;
    let text = mine.to_string();
    assert!(!text.contains("camera permission"), "no note: {text}");
    assert!(!text.contains("agent@example.test"));
    assert!(mine["case"].get("priority").is_none());
    assert!(mine["case"].get("assignedName").is_none());
    assert_eq!(mine["messages"][1]["fromStaff"], true);
    assert!(mine["messages"][1].get("authorName").is_none());
    assert_eq!(mine["case"]["status"], "awaiting_customer");

    // The person's answer goes back to whoever has the case.
    let version = mine["case"]["version"].clone();
    let reply = post(
        &site,
        &amara.session,
        &format!("support/cases/{id}/messages"),
        json!({ "version": version, "body": "It works now, thank you." }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(status(&site, &agent, &id).await, "in_progress");
    // A second answer from the same page was read at an older version.
    let reply = post(
        &site,
        &amara.session,
        &format!("support/cases/{id}/messages"),
        json!({ "version": version, "body": "Again" }),
    )
    .await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));

    // Resolving needs a summary, which the person reads; an answer reopens it.
    let version = console(&site, &agent, &id).await["case"]["version"].clone();
    let reply = step(
        &site,
        &agent,
        &id,
        json!({ "version": version, "step": "resolved" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("resolution", "REQUIRED")]));
    take(
        &site,
        &agent,
        &id,
        json!({ "step": "resolved", "resolution": "The camera needed permission." }),
    )
    .await;
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1);
    assert!(mail[0].contains("resolved"), "{}", mail[0]);
    let mine = own(&site, &amara.session, &id).await;
    assert_eq!(mine["case"]["status"], "resolved");
    assert_eq!(mine["case"]["resolution"], "The camera needed permission.");
    let version = console(&site, &agent, &id).await["case"]["version"].clone();
    let reply = step(
        &site,
        &agent,
        &id,
        json!({ "version": version, "step": "started" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("step", "NOT_ALLOWED")]));
    let reply = post(
        &site,
        &amara.session,
        &format!("support/cases/{id}/messages"),
        json!({ "version": mine["case"]["version"], "body": "It stopped again." }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(status(&site, &agent, &id).await, "reopened");

    // Closing by staff needs a reason. Then nothing more but notes.
    let version = console(&site, &agent, &id).await["case"]["version"].clone();
    let reply = step(
        &site,
        &agent,
        &id,
        json!({ "version": version, "step": "closed" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("reason", "REQUIRED")]));
    take(
        &site,
        &agent,
        &id,
        json!({ "step": "closed", "reason": "Answered in a new case" }),
    )
    .await;
    let closed = console(&site, &agent, &id).await;
    assert!(closed["allowed"].as_array().unwrap().is_empty());
    let version = closed["case"]["version"].clone();
    let reply = post(
        &site,
        &agent,
        &format!("staff/support/cases/{id}/replies"),
        json!({ "version": version, "body": "Late" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("status", "CLOSED")]));
    let reply = post(
        &site,
        &amara.session,
        &format!("support/cases/{id}/messages"),
        json!({ "version": version, "body": "Late" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("status", "CLOSED")]));
    let reply = post(
        &site,
        &amara.session,
        &format!("support/cases/{id}/close"),
        json!({ "version": version }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("status", "CLOSED")]));
    let reply = post(
        &site,
        &agent,
        &format!("staff/support/cases/{id}/notes"),
        json!({ "body": "For the record" }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);

    // The history has every move, by whom; platform history has the steps and never
    // the words of a message or a note.
    let actions: Vec<Value> = closed["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["action"].clone())
        .collect();
    assert_eq!(
        actions,
        json!([
            "opened",
            "assigned",
            "started",
            "priority",
            "awaiting_customer",
            "replied",
            "resolved",
            "replied",
            "closed"
        ])
        .as_array()
        .unwrap()
        .clone()
    );
    assert_eq!(
        console(&site, &agent, &id).await["notes"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let audit = get(&site, "staff/audit", &session).await;
    let support: Vec<&Value> = audit.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|record| record["targetKind"] == "support_case")
        .collect();
    assert_eq!(support.len(), 8, "{support:#?}");
    let words = audit.body.to_string();
    assert!(!words.contains("camera"));
    assert!(!words.contains("For the record"));

    // The person may close a case of their own.
    let second = open(&site, &amara.session, question()).await;
    let version = own(&site, &amara.session, &second).await["case"]["version"].clone();
    let reply = post(
        &site,
        &amara.session,
        &format!("support/cases/{second}/close"),
        json!({ "version": version }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(
        own(&site, &amara.session, &second).await["case"]["status"],
        "closed"
    );
    site.close().await;
}

#[tokio::test]
async fn nobody_else_reads_or_moves_a_case() {
    let site = Site::open().await;
    let amara = someone(&site, "amara@harbour.test").await;
    let kofi = someone(&site, "kofi@coast.test").await;
    let coast = create(&site, &kofi, "Coast Events").await;
    let (session, _) = owner(&site).await;
    let id = open(&site, &amara.session, question()).await;
    let reply = post(
        &site,
        &session,
        &format!("staff/support/cases/{id}/notes"),
        json!({ "body": "Internal only" }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);

    // Another person gets the answer of a case that does not exist.
    let reply = get(&site, &format!("support/cases/{id}"), &kofi.session).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    for (path, body) in [
        ("messages", json!({ "version": 1, "body": "Mine now" })),
        ("close", json!({ "version": 1 })),
    ] {
        let reply = post(
            &site,
            &kofi.session,
            &format!("support/cases/{id}/{path}"),
            body,
        )
        .await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    let listed = get(&site, "support/cases", &kofi.session).await;
    assert_eq!(listed.body["total"], 0);

    // A case is about a workspace the person belongs to, or none.
    let mut about = question();
    about["workspaceId"] = json!(coast);
    let reply = post(&site, &amara.session, "support/cases", about).await;
    assert_eq!(codes(&reply), pairs(&[("workspaceId", "NOT_FOUND")]));

    // Staff work in the console, not here.
    let reply = post(&site, &session, "support/cases", question()).await;
    assert_eq!(refusal(&reply), (409, "STAFF_ACCOUNT"));
    let reply = get(&site, "support/cases", "").await;
    assert_eq!(refusal(&reply), (401, "NOT_SIGNED_IN"));

    // Past the API: another person's rows are out of reach; the person's own notes and
    // history are not readable, and their own case moves only where they may move it.
    let amara_id = site.user_id(amara.email).await;
    let kofi_id = site.user_id(kofi.email).await;
    let count = |user: UserId, sql: &'static str| {
        let pool = site.database.pool.clone();
        async move {
            let mut tx = UserTx::begin(&pool, user).await.unwrap();
            let found: i64 = sqlx::query_scalar(sql)
                .fetch_one(tx.connection())
                .await
                .unwrap();
            found
        }
    };
    assert_eq!(
        count(kofi_id, "SELECT count(*) FROM support_cases").await,
        0
    );
    assert_eq!(
        count(kofi_id, "SELECT count(*) FROM support_case_messages").await,
        0
    );
    assert_eq!(
        count(amara_id, "SELECT count(*) FROM support_cases").await,
        1
    );
    assert_eq!(
        count(
            amara_id,
            "SELECT count(*) FROM console_support_cases(NULL, NULL, NULL, NULL, NULL, false,
                                                         NULL, 50, 0)"
        )
        .await,
        0
    );
    let case: Uuid = id.parse().unwrap();
    for (sql, refused) in [
        ("SELECT count(*) FROM support_case_notes", true),
        ("SELECT count(*) FROM support_case_events", true),
        ("UPDATE support_cases SET status = 'resolved'", true),
        ("UPDATE support_cases SET priority = 'urgent'", true),
        ("UPDATE support_cases SET assigned_to = requester_id", true),
        ("DELETE FROM support_case_messages", true),
        (
            "INSERT INTO support_case_messages (id, case_id, author_id, from_staff, body, sent_at)
             SELECT gen_random_uuid(), id, requester_id, true, 'As support', now()
               FROM support_cases",
            true,
        ),
    ] {
        let mut tx = UserTx::begin(&site.database.pool, amara_id).await.unwrap();
        let outcome = sqlx::query(sql).execute(tx.connection()).await;
        let code = outcome.err().and_then(|error| {
            error
                .as_database_error()
                .and_then(|e| e.code())
                .map(|c| c.into_owned())
        });
        assert_eq!(code.is_some(), refused, "{sql}: {code:?}");
    }
    // Another person cannot write in it, nor open a case in someone else's name.
    let mut tx = UserTx::begin(&site.database.pool, kofi_id).await.unwrap();
    let written = sqlx::query(
        "INSERT INTO support_case_messages (id, case_id, author_id, from_staff, body, sent_at)
         VALUES (gen_random_uuid(), $1, $2, false, 'Mine now', now())",
    )
    .bind(case)
    .bind(kofi_id.0)
    .execute(tx.connection())
    .await;
    assert!(written.is_err());
    drop(tx);
    let mut tx = UserTx::begin(&site.database.pool, kofi_id).await.unwrap();
    let opened = sqlx::query(
        "INSERT INTO support_cases (id, requester_id, category, subject, opened_at, updated_at)
         VALUES (gen_random_uuid(), $1, 'general', 'In her name', now(), now())",
    )
    .bind(amara_id.0)
    .execute(tx.connection())
    .await;
    assert!(opened.is_err());
    drop(tx);

    // Ten cases a day.
    for _ in 1..10 {
        open(&site, &amara.session, question()).await;
    }
    let reply = post(&site, &amara.session, "support/cases", question()).await;
    assert_eq!(refusal(&reply), (429, "TOO_MANY_ATTEMPTS"));
    site.close().await;
}

#[tokio::test]
async fn only_the_staff_whose_roles_allow_it_reach_the_queue() {
    let site = Site::open().await;
    let amara = someone(&site, "amara@harbour.test").await;
    let (session, _) = owner(&site).await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let (operations, _) = colleague(
        &site,
        "operations@example.test",
        &["operations_administrator"],
    )
    .await;
    let (compliance, _) = colleague(
        &site,
        "compliance@example.test",
        &["compliance_administrator"],
    )
    .await;
    let compliance_id = site.user_id("compliance@example.test").await.0;
    let id = open(&site, &amara.session, question()).await;
    let reads = [
        "staff/support/cases".to_owned(),
        format!("staff/support/cases/{id}"),
        "staff/support/agents".to_owned(),
    ];

    for staff in [&session, &support, &operations] {
        for path in &reads {
            let reply = get(&site, path, staff).await;
            assert_eq!(reply.status, StatusCode::OK, "{path}: {}", reply.body);
        }
    }
    for path in &reads {
        let reply = get(&site, path, &compliance).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{path}");
        let reply = get(&site, path, &amara.session).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    for (path, body) in [
        ("steps", json!({ "version": 1, "step": "started" })),
        ("replies", json!({ "version": 1, "body": "Hello" })),
        ("notes", json!({ "body": "Hello" })),
    ] {
        let path = format!("staff/support/cases/{id}/{path}");
        let reply = post(&site, &compliance, &path, body.clone()).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{path}");
        let reply = post(&site, &amara.session, &path, body).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }

    // Only someone who may take cases can be given one.
    let agents = get(&site, "staff/support/agents", &support).await;
    let names: Vec<&str> = agents.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|agent| agent["name"].as_str().unwrap())
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
    let reply = step(
        &site,
        &support,
        &id,
        json!({ "version": 1, "step": "assigned", "assigneeId": compliance_id }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("assigneeId", "NOT_AN_AGENT")]));
    let reply = step(
        &site,
        &support,
        &id,
        json!({ "version": 1, "step": "assigned" }),
    )
    .await;
    assert_eq!(codes(&reply), pairs(&[("assigneeId", "UNCHANGED")]));
    let reply = get(&site, "staff/support/cases?assigned=someone", &support).await;
    assert_eq!(codes(&reply), pairs(&[("assigned", "NOT_VALID")]));
    let reply = get(&site, "staff/support/cases?status=lost", &support).await;
    assert_eq!(codes(&reply), pairs(&[("status", "NOT_VALID")]));
    let reply = get(
        &site,
        &format!("staff/support/cases/{}", Uuid::now_v7()),
        &support,
    )
    .await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));

    // Starting work takes the case. A step read at an older version is refused.
    let reply = step(
        &site,
        &support,
        &id,
        json!({ "version": 1, "step": "started" }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let taken = console(&site, &support, &id).await;
    assert_eq!(taken["case"]["assignedName"], "Ana");
    let reply = step(
        &site,
        &operations,
        &id,
        json!({ "version": 1, "step": "awaiting_review" }),
    )
    .await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    site.close().await;
}

#[tokio::test]
async fn support_steps_are_routine_and_need_no_new_confirmation() {
    let site = Site::open().await;
    let amara = someone(&site, "amara@harbour.test").await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let id = open(&site, &amara.session, question()).await;
    // Past the 15 minutes after which sensitive changes ask again.
    site.clock.advance(time::Duration::minutes(16));
    let reply = step(
        &site,
        &support,
        &id,
        json!({ "version": 1, "step": "started" }),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    site.close().await;
}
