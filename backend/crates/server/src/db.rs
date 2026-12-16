//! Database connection, migrations and privilege checks.

use std::{num::NonZeroU32, str::FromStr, time::Duration};

use secrecy::{ExposeSecret, SecretString};
use sqlx::{
    PgPool,
    migrate::{MigrateError, Migrator},
    postgres::{PgConnectOptions, PgPoolOptions},
};
use thiserror::Error;

static MIGRATOR: Migrator = sqlx::migrate!("../../migrations");

#[derive(Debug, Error)]
pub enum DbError {
    #[error("The database address is not valid")]
    InvalidUrl,
    #[error("Database error: {0}")]
    Query(#[from] sqlx::Error),
    #[error("Migration failed: {0}")]
    Migrate(#[from] MigrateError),
    #[error(
        "The application must not connect as a database administrator or schema owner. \
         Use the tickevents_app login"
    )]
    PrivilegedRole,
}

/// `wait` limits how long a request waits for a connection. Keep it short, so
/// that requests fail clearly while the database is unavailable.
fn pool_options(max_connections: u32, wait: Duration) -> PgPoolOptions {
    PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(wait)
}

fn connect_options(url: &SecretString) -> Result<PgConnectOptions, DbError> {
    // The parse error can repeat the address, so it is dropped.
    PgConnectOptions::from_str(url.expose_secret())
        .map(|options| options.application_name("tickevents"))
        .map_err(|_| DbError::InvalidUrl)
}

pub async fn connect(
    url: &SecretString,
    max_connections: NonZeroU32,
    wait: Duration,
) -> Result<PgPool, DbError> {
    Ok(pool_options(max_connections.get(), wait)
        .connect_with(connect_options(url)?)
        .await?)
}

pub async fn migrate(url: &SecretString) -> Result<(), DbError> {
    // A blocked migration gives up instead of holding live traffic behind it.
    let options = connect_options(url)?.options([("lock_timeout", "10s")]);
    let pool = pool_options(1, Duration::from_secs(10))
        .connect_with(options)
        .await?;
    let result = MIGRATOR.run(&pool).await;
    pool.close().await;
    Ok(result?)
}

/// Refuses a login that could bypass row-level security or change the schema.
pub async fn ensure_unprivileged(pool: &PgPool) -> Result<(), DbError> {
    let privileged = sqlx::query_scalar!(
        r#"SELECT (
               r.rolsuper OR r.rolbypassrls OR r.rolcreaterole OR r.rolcreatedb
               OR has_schema_privilege('public', 'CREATE')
               OR has_database_privilege(current_database(), 'CREATE')
               OR EXISTS (
                   SELECT 1 FROM pg_class c
                    WHERE c.relnamespace = 'public'::regnamespace
                      AND pg_has_role(c.relowner, 'MEMBER')
               )
               OR EXISTS (
                   -- Rights it could take on with SET ROLE.
                   SELECT 1 FROM pg_roles o
                    WHERE (o.rolsuper OR o.rolbypassrls OR o.rolcreaterole OR o.rolcreatedb)
                      AND pg_has_role(o.oid, 'MEMBER')
               )
           ) AS "privileged!"
           FROM pg_roles r WHERE r.rolname = current_user"#
    )
    .fetch_one(pool)
    .await?;
    if privileged {
        Err(DbError::PrivilegedRole)
    } else {
        Ok(())
    }
}

/// The newest migration built into this binary.
pub fn expected_schema_version() -> i64 {
    MIGRATOR
        .iter()
        .map(|migration| migration.version)
        .max()
        .unwrap_or_default()
}

/// The newest migration applied to the database.
pub async fn applied_schema_version(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT COALESCE(MAX(version), 0) AS "version!" FROM _sqlx_migrations WHERE success"#
    )
    .fetch_one(pool)
    .await
}
