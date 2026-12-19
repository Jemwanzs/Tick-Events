//! S-6: the audit trail cannot be altered, forged or read across tenants.

use tickevents_audit::{AccountEvent, Changes, Event, record, record_for_account};
use tickevents_tenancy::{TenantTx, UserTx};
use uuid::Uuid;

use crate::{
    common::TestDatabase,
    tenancy::{ANA, BEN, NORTH, SOUTH, code, count, seeded},
};

fn renamed(id: u128) -> Event<'static> {
    Event {
        id: Uuid::from_u128(id),
        action: "workspace.renamed",
        target_kind: "workspace",
        target_id: NORTH.0,
        reason: Some("Rebrand"),
        changes: Changes::none()
            .field("name", "North", "North Star")
            .hidden("secret"),
        request_id: Some(Uuid::from_u128(0x77)),
    }
}

async fn with_one_record() -> TestDatabase {
    let database = seeded().await;
    let mut tx = TenantTx::begin(&database.pool, ANA, NORTH).await.unwrap();
    record(&mut tx, renamed(1)).await.unwrap();
    tx.commit().await.unwrap();
    let mut own = UserTx::begin(&database.pool, ANA).await.unwrap();
    let event = AccountEvent {
        id: Uuid::from_u128(2),
        action: "session.started",
        changes: Changes::none(),
        browser: Some("Firefox"),
        system: None,
        request_id: None,
    };
    record_for_account(&mut own, event).await.unwrap();
    own.commit().await.unwrap();
    database
}

#[tokio::test]
async fn a_record_says_who_did_what_and_when() {
    let database = with_one_record().await;
    let mut tx = TenantTx::begin(&database.pool, ANA, NORTH).await.unwrap();
    let (actor, action, changes, recent): (Uuid, String, String, bool) = sqlx::query_as(
        "SELECT actor_user_id, action, changes::text,
                occurred_at BETWEEN now() - interval '1 minute' AND now()
           FROM audit_events",
    )
    .fetch_one(tx.connection())
    .await
    .unwrap();
    assert_eq!(
        (actor, action.as_str(), recent),
        (ANA.0, "workspace.renamed", true)
    );
    assert_eq!(
        changes,
        r#"{"name": {"to": "North Star", "from": "North"}, "secret": {"hidden": true}}"#
    );
    drop(tx);
    database.drop().await;
}

#[tokio::test]
async fn s_6_records_cannot_be_changed_removed_backdated_or_forged() {
    let database = with_one_record().await;
    let columns = "(id, tenant_id, actor_user_id, action, target_kind, target_id";
    let value = |tenant: Uuid, actor: &str| {
        format!("(gen_random_uuid(), '{tenant}', {actor}, 'a.b', 'c', gen_random_uuid()")
    };
    let ben = format!("'{}'", BEN.0);
    let ana = format!("'{}'", ANA.0);
    for statement in [
        "UPDATE audit_events SET action = 'a.b'".to_owned(),
        "DELETE FROM audit_events".to_owned(),
        "TRUNCATE audit_events".to_owned(),
        "UPDATE account_events SET action = 'a.b'".to_owned(),
        "DELETE FROM account_events".to_owned(),
        // A chosen time.
        format!(
            "INSERT INTO audit_events {columns}, occurred_at) VALUES {}, now())",
            value(NORTH.0, &ana)
        ),
        // Another person, or the system, as the actor.
        format!(
            "INSERT INTO audit_events {columns}) VALUES {})",
            value(NORTH.0, &ben)
        ),
        format!(
            "INSERT INTO audit_events {columns}) VALUES {})",
            value(NORTH.0, "NULL")
        ),
        // Another workspace.
        format!(
            "INSERT INTO audit_events {columns}) VALUES {})",
            value(SOUTH.0, &ana)
        ),
        // Another person's account.
        format!(
            "INSERT INTO account_events (id, user_id, action) VALUES (gen_random_uuid(), {ben}, 'a.b')"
        ),
    ] {
        let mut tx = TenantTx::begin(&database.pool, ANA, NORTH).await.unwrap();
        let error = sqlx::raw_sql(sqlx::AssertSqlSafe(statement.clone()))
            .execute(tx.connection())
            .await
            .unwrap_err();
        assert_eq!(code(&error), "42501", "{statement}: {error}");
    }
    database.drop().await;
}

#[tokio::test]
async fn records_stay_with_their_workspace_and_person() {
    let database = with_one_record().await;
    let mut south = TenantTx::begin(&database.pool, BEN, SOUTH).await.unwrap();
    assert_eq!(count(south.connection(), "audit_events").await, 0);
    assert_eq!(count(south.connection(), "account_events").await, 0);
    drop(south);
    // Outside a workspace, Ana sees her account's events and no workspace's.
    let mut own = UserTx::begin(&database.pool, ANA).await.unwrap();
    assert_eq!(count(own.connection(), "audit_events").await, 0);
    assert_eq!(count(own.connection(), "account_events").await, 1);
    drop(own);
    database.drop().await;
}

#[tokio::test]
async fn an_undone_change_leaves_no_record() {
    let database = seeded().await;
    let mut tx = TenantTx::begin(&database.pool, ANA, NORTH).await.unwrap();
    record(&mut tx, renamed(1)).await.unwrap();
    drop(tx);
    let mut tx = TenantTx::begin(&database.pool, ANA, NORTH).await.unwrap();
    assert_eq!(count(tx.connection(), "audit_events").await, 0);
    drop(tx);
    database.drop().await;
}
