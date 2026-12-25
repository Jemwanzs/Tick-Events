//! The staff register and each member's access history (P04-M2, P005 §13), read only.

use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::{
    accounts::Site,
    approvals::{COLLEAGUE, colleague},
    staff::{OWNER, get, owner, refusal},
};

const AUDITOR: &str = "auditor@example.test";

fn entry<'a>(list: &'a Value, email: &str) -> &'a Value {
    list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["email"] == email)
        .unwrap_or_else(|| panic!("{email} is not listed: {list}"))
}

#[tokio::test]
async fn the_register_lists_staff_with_their_roles_and_history() {
    let site = Site::open().await;
    let (owner_session, _) = owner(&site).await;
    let (finance, _) = colleague(&site, COLLEAGUE, &["finance_administrator"]).await;
    let (auditor, _) = colleague(&site, AUDITOR, &["platform_auditor"]).await;

    let list = get(&site, "staff/members", &owner_session).await;
    assert_eq!(list.status, StatusCode::OK, "{}", list.body);
    assert_eq!(list.body["items"].as_array().unwrap().len(), 3);
    let first = entry(&list.body, OWNER);
    assert_eq!(first["roles"], json!(["platform_owner"]));
    assert_eq!(first["active"], json!(true));
    assert_eq!(
        entry(&list.body, COLLEAGUE)["roles"],
        json!(["finance_administrator"])
    );

    // The auditor reads it too; finance has no reason to.
    let seen = get(&site, "staff/members", &auditor).await;
    assert_eq!(seen.status, StatusCode::OK);
    let owner_id = site.user_id(OWNER).await.0;
    let colleague_id = site.user_id(COLLEAGUE).await.0;
    for path in [
        "staff/members".to_owned(),
        format!("staff/members/{owner_id}"),
        format!("staff/members/{owner_id}/history"),
    ] {
        let reply = get(&site, &path, &finance).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{path}");
    }

    let one = get(&site, &format!("staff/members/{colleague_id}"), &auditor).await;
    assert_eq!(one.body["roles"], json!(["finance_administrator"]));
    assert_eq!(one.body["id"], json!(colleague_id));

    // The command's appointment is in the owner's access history.
    let history = get(
        &site,
        &format!("staff/members/{owner_id}/history"),
        &auditor,
    )
    .await;
    assert_eq!(history.status, StatusCode::OK, "{}", history.body);
    assert_eq!(history.body["items"][0]["action"], "staff.appointed");
    assert_eq!(history.body["more"], json!(false));
    let path = format!("staff/members/{owner_id}/history?before=x");
    assert_eq!(
        refusal(&get(&site, &path, &auditor).await),
        (400, "MALFORMED")
    );

    // Whoever is not staff is not in it, by any address.
    let customer = site.member("customer@example.test").await;
    let customer_id = site.user_id("customer@example.test").await.0;
    for path in [
        format!("staff/members/{customer_id}"),
        format!("staff/members/{customer_id}/history"),
        "staff/members/not-an-id".to_owned(),
    ] {
        let reply = get(&site, &path, &auditor).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
        // And the customer learns nothing about staff, also from their own address.
        let reply = get(&site, &path, &customer).await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    let own = format!("staff/members/{owner_id}");
    assert_eq!(
        refusal(&get(&site, &own, &customer).await),
        (404, "NOT_FOUND")
    );

    // Someone whose last role ended, or whose account is disabled, stays listed as such.
    crate::staff::set_roles(&site, COLLEAGUE, &[]).await;
    let sql = format!("UPDATE users SET status = 'disabled' WHERE email = '{AUDITOR}'");
    site.database.as_admin(sql).await;
    let list = get(&site, "staff/members", &owner_session).await.body;
    assert_eq!(entry(&list, COLLEAGUE)["roles"], json!([]));
    assert_eq!(entry(&list, AUDITOR)["active"], json!(false));
    assert_eq!(entry(&list, AUDITOR)["roles"], json!(["platform_auditor"]));
    site.close().await;
}
