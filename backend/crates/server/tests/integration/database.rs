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

/// A function that takes a whole row stops later migrations from changing that table.
/// Newer versions of PostgreSQL refuse more of them than older ones.
#[tokio::test]
async fn no_function_is_tied_to_the_shape_of_a_table() {
    let database = TestDatabase::migrated().await;
    let tied: Vec<String> = sqlx::query_scalar(
        "SELECT p.oid::regprocedure::text FROM pg_proc p
          WHERE p.pronamespace = 'public'::regnamespace AND EXISTS (
                SELECT 1 FROM pg_type t
                 WHERE t.oid = ANY (p.proargtypes::oid[] || p.prorettype) AND t.typrelid <> 0)",
    )
    .fetch_all(&database.pool)
    .await
    .unwrap();
    assert!(tied.is_empty(), "{tied:?}");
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
async fn a_login_that_could_take_on_a_bypassing_role_is_refused() {
    let database = TestDatabase::migrated().await;
    // Logins belong to the whole server, so these get names of their own.
    let suffix = uuid::Uuid::now_v7().simple().to_string();
    let (power, login) = (format!("power_{suffix}"), format!("login_{suffix}"));
    database
        .as_admin(format!(
            "CREATE ROLE {power} NOLOGIN BYPASSRLS;
             CREATE ROLE {login} LOGIN PASSWORD 'local-only' IN ROLE {power};
             GRANT CONNECT ON DATABASE {} TO {login};",
            database.name()
        ))
        .await;
    let pool = db::connect(&database.url_for(&login), 1.try_into().unwrap(), WAIT)
        .await
        .unwrap();
    let result = db::ensure_unprivileged(&pool).await;
    pool.close().await;
    database
        .as_admin(format!(
            "REVOKE ALL ON DATABASE {} FROM {login}; DROP ROLE {login}; DROP ROLE {power};",
            database.name()
        ))
        .await;
    assert!(matches!(result, Err(DbError::PrivilegedRole)), "{result:?}");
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
