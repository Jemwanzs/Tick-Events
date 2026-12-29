//! The one calculator through HTTP (P04-M5 part 4, D-323): a quote for a plan version
//! counts in the currency's own minor units, takes the rounding rule it is given and
//! has none of its own, stacks discounts only when they say so, refuses a result below
//! zero, keeps nothing, and is open only to staff who may read plans.

use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::{
    accounts::{Reply, Site},
    approvals::colleague,
    plans::{codes, create_plan, pairs, post},
    staff::{get, owner, refusal},
    workspaces::someone,
};

async fn quote(site: &Site, session: &str, plan: &str, version: &str, body: Value) -> Reply {
    post(
        site,
        session,
        &format!("staff/plans/{plan}/versions/{version}/quote"),
        body,
    )
    .await
}

#[tokio::test]
async fn a_quote_counts_exactly_with_the_rule_it_is_given() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (plan, draft) = create_plan(&site, &session, "growth").await;
    let before = get(&site, &format!("staff/plans/{plan}/history"), &session).await;

    // 2.5% of GHS 250.50 is 6.2625: half-even keeps 6.26, up makes it 6.27.
    let body = json!({ "currency": "GHS", "rounding": "half_even", "ticketPrice": 25050 });
    let reply = quote(&site, &session, &plan, &draft, body).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["subscription"]["total"], 25000);
    assert_eq!(reply.body["ticket"]["percentagePart"], 626);
    assert_eq!(reply.body["ticket"]["fee"]["total"], 626);
    let body = json!({ "currency": "GHS", "rounding": "up", "ticketPrice": 25050 });
    let reply = quote(&site, &session, &plan, &draft, body).await;
    assert_eq!(reply.body["ticket"]["fee"]["total"], 627);

    // UGX has no decimal places and BHD three; the fixed part is added after.
    let body = json!({ "currency": "UGX", "rounding": "down", "ticketPrice": 150000 });
    let reply = quote(&site, &session, &plan, &draft, body).await;
    assert_eq!(reply.body["ticket"]["fee"]["total"], 3750);
    let body = json!({ "currency": "BHD", "rounding": "half_up", "ticketPrice": 1250 });
    let reply = quote(&site, &session, &plan, &draft, body).await;
    assert_eq!(
        (
            &reply.body["ticket"]["percentagePart"],
            &reply.body["ticket"]["fixedPart"],
            &reply.body["ticket"]["fee"]["total"],
        ),
        (&json!(31), &json!(100), &json!(131))
    );

    // The highest priority comes first; one that does not stack is left out.
    let discounts = json!([
        { "reference": "launch", "applies": "subscription", "kind": "percent", "value": 1000, "priority": 5 },
        { "reference": "loyal", "applies": "subscription", "kind": "amount", "value": 1000, "priority": 1, "stacks": true },
    ]);
    let body = json!({ "currency": "GHS", "rounding": "half_up", "discounts": discounts });
    let reply = quote(&site, &session, &plan, &draft, body).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let subscription = &reply.body["subscription"];
    assert_eq!(
        subscription["lines"],
        json!([{ "reference": "launch", "amount": 2500 }])
    );
    assert_eq!(subscription["leftOut"], json!(["loyal"]));
    assert_eq!(subscription["total"], 22500);
    assert!(reply.body.get("ticket").is_none());

    // Both stack: 25,000 − 10% = 22,500, then − 1,000 = 21,500.
    let mut both = discounts.clone();
    both[0]["stacks"] = json!(true);
    let body = json!({ "currency": "GHS", "rounding": "half_up", "discounts": both });
    let reply = quote(&site, &session, &plan, &draft, body).await;
    assert_eq!(reply.body["subscription"]["total"], 21500);
    assert_eq!(reply.body["subscription"]["leftOut"], json!([]));

    // Below zero is refused, never set to zero.
    let body = json!({
        "currency": "BHD",
        "rounding": "half_up",
        "ticketPrice": 1250,
        "discounts": [{ "reference": "free", "applies": "ticket_fee", "kind": "amount", "value": 200 }],
    });
    let reply = quote(&site, &session, &plan, &draft, body).await;
    assert_eq!(codes(&reply), pairs(&[("discounts", "BELOW_ZERO")]));

    // No rule of its own, only priced currencies, and what-ifs that make sense.
    let body = json!({ "currency": "KES" });
    let reply = quote(&site, &session, &plan, &draft, body).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        codes(&reply),
        pairs(&[("currency", "NOT_PRICED"), ("rounding", "REQUIRED")])
    );
    let body = json!({
        "currency": "GHS",
        "rounding": "bankers",
        "ticketPrice": -1,
        "discounts": [
            { "reference": "", "applies": "tax", "kind": "percent", "value": 10001 },
            { "reference": "a", "applies": "subscription", "kind": "amount", "value": 5 },
            { "reference": "a", "applies": "subscription", "kind": "amount", "value": 5 },
        ],
    });
    let reply = quote(&site, &session, &plan, &draft, body).await;
    assert_eq!(
        codes(&reply),
        pairs(&[
            ("discounts", "APPLIES_NOT_VALID"),
            ("discounts", "REFERENCE_REPEATED"),
            ("discounts", "REFERENCE_REQUIRED"),
            ("discounts", "VALUE_NOT_VALID"),
            ("rounding", "NOT_VALID"),
            ("ticketPrice", "NOT_VALID"),
        ])
    );
    let six: Vec<Value> = (0..6)
        .map(|n| json!({ "reference": format!("d{n}"), "applies": "subscription", "kind": "percent", "value": 1 }))
        .collect();
    let body = json!({ "currency": "GHS", "rounding": "down", "discounts": six });
    let reply = quote(&site, &session, &plan, &draft, body).await;
    assert_eq!(codes(&reply), pairs(&[("discounts", "TOO_MANY")]));

    // A quote keeps nothing.
    let after = get(&site, &format!("staff/plans/{plan}/history"), &session).await;
    assert_eq!(before.body, after.body);
}

#[tokio::test]
async fn only_the_staff_who_read_plans_get_a_quote() {
    let site = Site::open().await;
    // First, because it reads the only message sent so far.
    let amara = someone(&site, "amara@harbour.test").await;
    let (session, _) = owner(&site).await;
    let (plan, draft) = create_plan(&site, &session, "growth").await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    let (operations, _) = colleague(&site, "ops@example.test", &["operations_administrator"]).await;
    let body = json!({ "currency": "GHS", "rounding": "half_up" });

    let reply = quote(&site, &support, &plan, &draft, body.clone()).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let reply = quote(&site, &operations, &plan, &draft, body.clone()).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = quote(&site, &amara.session, &plan, &draft, body.clone()).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    let missing = uuid::Uuid::new_v4();
    let reply = quote(&site, &session, &plan, &missing.to_string(), body).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
}
