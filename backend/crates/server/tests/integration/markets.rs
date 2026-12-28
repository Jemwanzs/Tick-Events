//! Countries and markets, currencies and languages (P04-M4 part 1, D-294), through HTTP
//! and past it, against real PostgreSQL: nothing is open by default, opening waits for
//! a second person, closing applies at once, and only staff reach the registers.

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

const REASON: &str = "Preparing the United Kingdom";

async fn post(site: &Site, session: &str, path: &str, body: Value) -> Reply {
    site.call(Method::POST, path, session, Some(body)).await
}

async fn put(site: &Site, session: &str, path: &str, body: Value) -> Reply {
    site.call(Method::PUT, path, session, Some(body)).await
}

async fn add_currency(site: &Site, session: &str, code: &str) -> Reply {
    let body = json!({ "code": code, "reason": REASON });
    post(site, session, "staff/currencies", body).await
}

async fn add_language(site: &Site, session: &str, tag: &str) -> Reply {
    let body =
        json!({ "tag": tag, "direction": "ltr", "translation": "planned", "reason": REASON });
    post(site, session, "staff/languages", body).await
}

fn settings() -> Value {
    json!({
        "defaultCurrency": "GBP",
        "currencies": ["GBP", "EUR"],
        "defaultLanguage": "en",
        "languages": ["en"],
        "defaultTimezone": "Europe/London",
        "timezones": ["Europe/London"],
        "callingCode": "+44",
    })
}

/// The registers a market needs, and a market for the United Kingdom.
pub(crate) async fn prepared(site: &Site, session: &str) -> String {
    for code in ["GBP", "EUR"] {
        let reply = add_currency(site, session, code).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    }
    let reply = add_language(site, session, "en").await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let body = json!({ "country": "GB", "settings": settings(), "reason": REASON });
    let reply = post(site, session, "staff/markets", body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["id"].as_str().unwrap().to_owned()
}

async fn profile(site: &Site, session: &str, market: &str) -> Value {
    let reply = get(site, &format!("staff/markets/{market}"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body
}

async fn move_to(
    site: &Site,
    session: &str,
    market: &str,
    status: &str,
    switches: [bool; 3],
) -> Reply {
    let version = profile(site, session, market).await["market"]["version"].clone();
    let body = json!({
        "status": status,
        "organizerRegistration": switches[0],
        "eventPublishing": switches[1],
        "paidEvents": switches[2],
        "version": version,
        "reason": REASON,
    });
    post(
        site,
        session,
        &format!("staff/markets/{market}/state"),
        body,
    )
    .await
}

async fn decide(site: &Site, session: &str, request: &str, step: &str) -> Reply {
    let path = format!("staff/approvals/{request}/{step}");
    let body = (step != "carry-out").then(|| json!({}));
    site.call(Method::POST, &path, session, body).await
}

async fn newest(site: &Site, session: &str, market: &str) -> Value {
    let reply = get(site, &format!("staff/markets/{market}/history"), session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["items"][0].clone()
}

#[tokio::test]
async fn the_registers_take_only_known_codes_and_count_each_currency_its_own_way() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;

    for code in ["UGX", "KWD", "USD"] {
        let reply = add_currency(&site, &session, code).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    }
    let again = add_currency(&site, &session, "USD").await;
    assert_eq!(
        again.body["errors"][0]["code"], "ALREADY_EXISTS",
        "{}",
        again.body
    );
    let unknown = add_currency(&site, &session, "XYZ").await;
    assert_eq!(
        unknown.body["errors"][0]["code"], "UNKNOWN",
        "{}",
        unknown.body
    );
    let reasonless = post(
        &site,
        &session,
        "staff/currencies",
        json!({ "code": "EUR" }),
    )
    .await;
    assert_eq!(reasonless.status, StatusCode::UNPROCESSABLE_ENTITY);

    let listed = get(&site, "staff/currencies", &session).await;
    assert_eq!(listed.status, StatusCode::OK, "{}", listed.body);
    let decimals: Vec<(String, u64)> = listed.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            (
                item["code"].as_str().unwrap().to_owned(),
                item["decimals"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        decimals,
        [("KWD".into(), 3), ("UGX".into(), 0), ("USD".into(), 2)]
    );
    assert!(
        listed.body["known"]
            .as_array()
            .unwrap()
            .contains(&json!("EUR"))
    );

    for tag in ["en", "sw", "pt-BR"] {
        let reply = add_language(&site, &session, tag).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    }
    for tag in ["EN", "english", "pt_BR"] {
        let reply = add_language(&site, &session, tag).await;
        assert_eq!(reply.body["errors"][0]["code"], "NOT_VALID", "{tag}");
    }
    let languages = get(&site, "staff/languages", &session).await;
    let arabic = add_language(&site, &session, "ar").await;
    let id = arabic.body["id"].as_str().unwrap();
    let body = json!({
        "direction": "rtl", "translation": "translating", "status": "enabled", "version": 1,
        "reason": "Arabic runs right to left",
    });
    let changed = put(
        &site,
        &session,
        &format!("staff/languages/{id}"),
        body.clone(),
    )
    .await;
    assert_eq!(changed.status, StatusCode::NO_CONTENT, "{}", changed.body);
    let stale = put(&site, &session, &format!("staff/languages/{id}"), body).await;
    assert_eq!(refusal(&stale), (409, "STALE_VERSION"));
    assert_eq!(languages.body["items"].as_array().unwrap().len(), 3);
    let history = get(&site, &format!("staff/languages/{id}/history"), &session).await;
    let record = &history.body["items"][0];
    assert_eq!(record["action"], "language.changed");
    assert_eq!(record["targetName"], "ar");
    assert_eq!(
        record["changes"]["direction"],
        json!({ "from": "ltr", "to": "rtl" })
    );
    site.close().await;
}

#[tokio::test]
async fn a_new_market_is_planned_closed_and_checked_field_by_field() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    for code in ["GBP", "EUR"] {
        add_currency(&site, &session, code).await;
    }
    add_language(&site, &session, "en").await;

    let mut wrong = settings();
    wrong["currencies"] = json!(["GBP", "UGX"]);
    wrong["defaultLanguage"] = json!("sw");
    wrong["timezones"] = json!(["Europe/London", "Mars/Olympus"]);
    wrong["callingCode"] = json!("44");
    let body = json!({ "country": "UK", "settings": wrong, "reason": REASON });
    let reply = post(&site, &session, "staff/markets", body).await;
    assert_eq!(
        reply.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{}",
        reply.body
    );
    let mut fields: Vec<(String, String)> = reply.body["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|field| {
            (
                field["field"].as_str().unwrap().to_owned(),
                field["code"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    fields.sort();
    let expected: Vec<(String, String)> = [
        ("callingCode", "NOT_VALID"),
        ("country", "UNKNOWN"),
        ("currencies", "NOT_OFFERED"),
        ("defaultLanguage", "NOT_LISTED"),
        ("timezones", "UNKNOWN"),
    ]
    .map(|(field, code)| (field.to_owned(), code.to_owned()))
    .into();
    assert_eq!(fields, expected);

    let body = json!({ "country": "GB", "settings": settings(), "reason": REASON });
    let reply = post(&site, &session, "staff/markets", body.clone()).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    let market = reply.body["id"].as_str().unwrap().to_owned();
    let again = post(&site, &session, "staff/markets", body).await;
    assert_eq!(again.body["errors"][0]["code"], "ALREADY_EXISTS");

    let seen = profile(&site, &session, &market).await;
    let entry = &seen["market"];
    assert_eq!(entry["country"], "GB");
    assert_eq!(entry["status"], "planned");
    for switch in ["organizerRegistration", "eventPublishing", "paidEvents"] {
        assert_eq!(entry[switch], false, "{switch}");
    }
    assert_eq!(entry["settings"]["currencies"], json!(["EUR", "GBP"]));
    assert_eq!(seen["moves"], json!(["internal_testing"]));
    let listed = get(&site, "staff/markets", &session).await;
    assert_eq!(listed.body["items"][0]["country"], "GB");
    let items: Vec<&str> = seen["prerequisites"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["item"].as_str().unwrap())
        .collect();
    assert_eq!(items.len(), 7);
    assert!(
        seen["prerequisites"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["met"] == false)
    );
    let record = newest(&site, &session, &market).await;
    assert_eq!(record["action"], "market.created");
    assert_eq!(record["targetName"], "GB");
    assert_eq!(record["reason"], REASON);

    // A currency or language a market offers stays enabled.
    let currencies = get(&site, "staff/currencies", &session).await;
    let gbp = currencies.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["code"] == "GBP")
        .unwrap()
        .clone();
    assert_eq!(gbp["markets"], 1);
    let body = json!({ "status": "disabled", "version": gbp["version"], "reason": REASON });
    let path = format!("staff/currencies/{}/status", gbp["id"].as_str().unwrap());
    let reply = post(&site, &session, &path, body).await;
    assert_eq!(refusal(&reply), (409, "IN_USE"));

    // Details change at once; the default must stay one of the market's own.
    let mut changed = settings();
    changed["currencies"] = json!(["GBP"]);
    changed["note"] = json!("Euros left out for now");
    let body = json!({ "settings": changed, "version": 1, "reason": REASON });
    let reply = put(&site, &session, &format!("staff/markets/{market}"), body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let record = newest(&site, &session, &market).await;
    assert_eq!(record["action"], "market.changed");
    assert_eq!(
        record["changes"]["currencies"],
        json!({ "from": ["EUR", "GBP"], "to": ["GBP"] })
    );
    let mut without_default = settings();
    without_default["currencies"] = json!(["EUR"]);
    let body = json!({ "settings": without_default, "version": 2, "reason": REASON });
    let reply = put(&site, &session, &format!("staff/markets/{market}"), body).await;
    assert_eq!(
        reply.body["errors"][0]["field"], "defaultCurrency",
        "{}",
        reply.body
    );
    site.close().await;
}

#[tokio::test]
async fn opening_a_market_waits_for_a_second_person_and_closing_does_not() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (admin, _) = colleague(&site, "admin@example.test", &["super_administrator"]).await;
    let market = prepared(&site, &session).await;
    site.mail().await;

    // Only the approved moves exist.
    let reply = move_to(&site, &session, &market, "active", [true, true, true]).await;
    assert_eq!(
        reply.body["errors"][0]["code"], "NOT_ALLOWED_MOVE",
        "{}",
        reply.body
    );
    let reply = move_to(
        &site,
        &session,
        &market,
        "internal_testing",
        [true, false, true],
    )
    .await;
    assert_eq!(
        reply.body["errors"][0]["code"], "NEEDS_PUBLISHING",
        "{}",
        reply.body
    );
    // Into testing, switches set ahead: nobody outside can reach it, so at once.
    let reply = move_to(
        &site,
        &session,
        &market,
        "internal_testing",
        [true, true, false],
    )
    .await;
    assert_eq!(reply.body["outcome"], "done", "{}", reply.body);

    // The checklist: one item met.
    let path = format!("staff/markets/{market}/prerequisites/payment_providers");
    let body = json!({ "met": true, "note": "Two providers tested in the sandbox" });
    let reply = put(&site, &session, &path, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let path = format!("staff/markets/{market}/prerequisites/unknown_item");
    let reply = put(&site, &session, &path, json!({ "met": true })).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);

    // Into pilot: a request, with what is still outstanding.
    let reply = move_to(&site, &session, &market, "pilot", [true, true, false]).await;
    assert_eq!(reply.body["outcome"], "requested", "{}", reply.body);
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    let seen = profile(&site, &session, &market).await;
    assert_eq!(seen["market"]["status"], "internal_testing");
    assert_eq!(seen["requestId"], request.as_str());
    let asked = get(&site, &format!("staff/approvals/{request}"), &session).await;
    assert_eq!(asked.body["kind"], "market.open");
    assert_eq!(asked.body["change"]["country"], "GB");
    assert_eq!(asked.body["change"]["to"]["status"], "pilot");
    let outstanding = asked.body["change"]["outstanding"].as_array().unwrap();
    assert_eq!(outstanding.len(), 6);
    assert!(!outstanding.contains(&json!("payment_providers")));
    let twice = move_to(&site, &session, &market, "pilot", [true, true, false]).await;
    assert_eq!(refusal(&twice), (409, "REQUEST_OPEN"));

    let reply = decide(&site, &admin, &request, "approve").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let reply = decide(&site, &session, &request, "carry-out").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["status"], "carried_out");
    let seen = profile(&site, &session, &market).await;
    assert_eq!(seen["market"]["status"], "pilot");
    assert!(seen.get("requestId").is_none(), "{seen}");
    let record = newest(&site, &session, &market).await;
    assert_eq!(record["action"], "market.state_changed");
    assert_eq!(record["changes"]["approval"], request.as_str());

    // Turning a switch on while open is opening too; turning one off is not.
    let reply = move_to(&site, &session, &market, "pilot", [true, true, true]).await;
    assert_eq!(reply.body["outcome"], "requested", "{}", reply.body);
    let open = reply.body["requestId"].as_str().unwrap().to_owned();
    let reply = decide(&site, &session, &open, "cancel").await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let reply = move_to(&site, &session, &market, "pilot", [true, false, false]).await;
    assert_eq!(reply.body["outcome"], "done", "{}", reply.body);
    let reply = move_to(&site, &session, &market, "suspended", [true, false, false]).await;
    assert_eq!(reply.body["outcome"], "done", "{}", reply.body);
    assert_eq!(
        profile(&site, &session, &market).await["market"]["status"],
        "suspended"
    );
    site.close().await;
}

#[tokio::test]
async fn an_approved_opening_fails_when_the_market_changed_meanwhile() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (admin, _) = colleague(&site, "admin@example.test", &["super_administrator"]).await;
    let market = prepared(&site, &session).await;
    move_to(
        &site,
        &session,
        &market,
        "internal_testing",
        [true, true, false],
    )
    .await;
    let reply = move_to(&site, &session, &market, "pilot", [true, true, false]).await;
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    decide(&site, &admin, &request, "approve").await;
    // Closing never waits for an open request.
    let reply = move_to(&site, &session, &market, "planned", [false, false, false]).await;
    assert_eq!(reply.body["outcome"], "done", "{}", reply.body);
    let reply = decide(&site, &session, &request, "carry-out").await;
    assert_eq!(refusal(&reply), (409, "TARGET_CHANGED"));
    assert_eq!(
        profile(&site, &session, &market).await["market"]["status"],
        "planned"
    );
    site.close().await;
}

#[tokio::test]
async fn only_staff_who_manage_markets_reach_them() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let market = prepared(&site, &session).await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;
    for path in [
        "staff/markets".to_owned(),
        format!("staff/markets/{market}"),
        "staff/currencies".to_owned(),
        "staff/languages".to_owned(),
    ] {
        let reply = get(&site, &path, &support).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{path}");
    }
    let reply = move_to(
        &site,
        &session,
        &market,
        "internal_testing",
        [false, false, false],
    )
    .await;
    assert_eq!(reply.body["outcome"], "done", "{}", reply.body);
    let body = json!({
        "status": "pilot", "organizerRegistration": false, "eventPublishing": false,
        "paidEvents": false, "version": 2, "reason": REASON,
    });
    let path = format!("staff/markets/{market}/state");
    let reply = post(&site, &support, &path, body).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));

    // Someone outside the staff learns nothing.
    let amara = someone(&site, "amara@harbour.test").await;
    for path in [
        "staff/markets".to_owned(),
        format!("staff/markets/{market}"),
    ] {
        let reply = get(&site, &path, &amara.session).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    let missing = get(
        &site,
        &format!("staff/markets/{}", Uuid::now_v7()),
        &session,
    )
    .await;
    assert_eq!(refusal(&missing), (404, "NOT_FOUND"));
    site.close().await;
}

#[tokio::test]
async fn the_database_keeps_markets_to_staff_and_closed_when_made() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    prepared(&site, &session).await;
    let amara = someone(&site, "amara@harbour.test").await;
    let harbour: Uuid = create(&site, &amara, "Harbour Events")
        .await
        .parse()
        .unwrap();
    let amara_id = site.user_id("amara@harbour.test").await;
    let staff_id = site.user_id(OWNER).await;

    // Inside a workspace, nothing of the registers is visible.
    let mut inside = TenantTx::begin(&site.database.pool, amara_id, TenantId(harbour))
        .await
        .unwrap();
    for table in ["markets", "currencies", "languages", "market_currencies"] {
        let sql = sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}"));
        let seen: i64 = sqlx::query_scalar(sql)
            .fetch_one(inside.connection())
            .await
            .unwrap();
        assert_eq!(seen, 0, "{table}");
    }
    drop(inside);

    // Even staff cannot write a market that starts open, or a default it does not offer.
    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    let error = sqlx::query(
        "INSERT INTO markets (id, country, default_currency, default_language, default_timezone,
                              calling_code, created_by, created_at, updated_by, updated_at)
         VALUES ($1, 'FR', 'EUR', 'en', 'Europe/Paris', '+33', $2, now(), $2, now())",
    )
    .bind(Uuid::now_v7())
    .bind(staff_id.0)
    .execute(staff.connection())
    .await;
    // Without the market's own lists, the transaction cannot end.
    assert!(error.is_ok());
    let error = staff.commit().await.unwrap_err();
    let code = error.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("23503"));

    let mut staff = StaffTx::begin(&site.database.pool, staff_id).await.unwrap();
    let error = sqlx::query("UPDATE markets SET paid_events = true WHERE country = 'GB'")
        .execute(staff.connection())
        .await
        .unwrap_err();
    let code = error.as_database_error().and_then(|e| e.code());
    assert_eq!(
        code.as_deref(),
        Some("23514"),
        "paid events need publishing"
    );
    drop(staff);
    site.close().await;
}
