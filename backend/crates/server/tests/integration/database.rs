//! Migrations and login privileges, against real PostgreSQL.

use crate::common::TestDatabase;
use secrecy::SecretString;
use tickevents_server::db::{self, DbError};

const WAIT: std::time::Duration = std::time::Duration::from_secs(3);

#[tokio::test]
async fn migrations_apply_once_and_can_be_repeated() {
    let database = TestDatabase::empty().await;
    database.migrate().await;
    let version = db::applied_schema_version(&database.pool).await.unwrap();
    assert_eq!(version, db::expected_schema_version());

    database.migrate().await;
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM system_info")
        .fetch_one(&database.pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
    database.drop().await;
}

#[tokio::test]
async fn application_login_cannot_change_schema_or_data() {
    let database = TestDatabase::migrated().await;
    for statement in [
        "CREATE TABLE extra (id int)",
        "CREATE SCHEMA extra",
        "ALTER TABLE system_info ADD COLUMN extra int",
        "DROP TABLE system_info",
        "UPDATE system_info SET product = 'changed'",
        "DELETE FROM system_info",
        "DELETE FROM _sqlx_migrations",
        "CREATE ROLE extra",
        "SET ROLE tickevents_migrator",
    ] {
        let error = sqlx::raw_sql(statement)
            .execute(&database.pool)
            .await
            .unwrap_err();
        let code = error
            .as_database_error()
            .and_then(|e| e.code())
            .unwrap_or_default()
            .into_owned();
        assert_eq!(code, "42501", "{statement}: {error}");
    }
    database.drop().await;
}

#[tokio::test]
async fn only_the_application_login_passes_the_startup_check() {
    let database = TestDatabase::migrated().await;
    db::ensure_unprivileged(&database.pool).await.unwrap();

    for url in [database.migrator_url(), database.admin_url()] {
        let pool = db::connect(&url, 1.try_into().unwrap(), WAIT)
            .await
            .unwrap();
        let result = db::ensure_unprivileged(&pool).await;
        assert!(matches!(result, Err(DbError::PrivilegedRole)), "{result:?}");
        pool.close().await;
    }
    database.drop().await;
}

#[tokio::test]
async fn a_bad_address_is_reported_without_repeating_it() {
    let url: SecretString = "postgres://user:do-not-print@localhost:notaport/db".into();
    let error = db::connect(&url, 1.try_into().unwrap(), WAIT)
        .await
        .unwrap_err();
    assert!(!format!("{error} {error:?}").contains("do-not-print"));
}
