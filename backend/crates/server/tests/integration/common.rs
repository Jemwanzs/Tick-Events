//! Creates one real, migrated database per test and drops it afterwards.

use std::{env, str::FromStr, sync::Arc, time::Duration};

use axum::Router;
use secrecy::SecretString;
use sqlx::{Connection, PgConnection, PgPool, postgres::PgConnectOptions};
use tickevents_core::{clock::SystemClock, id::TimeOrderedIds};
use tickevents_server::{
    config::{Environment, RequestLimits},
    db,
    http::{AppState, router},
};
use uuid::Uuid;

pub struct TestDatabase {
    name: String,
    admin_url: String,
    migrator_url: String,
    pub pool: PgPool,
}

fn setting(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{name} must be set; see .env.example"))
}

/// Points a connection address at another database.
fn with_database(url: &str, database: &str) -> String {
    let (server, _) = url.rsplit_once('/').expect("address has a database name");
    format!("{server}/{database}")
}

async fn admin(url: &str, sql: String) {
    let options = PgConnectOptions::from_str(url).unwrap();
    let mut connection = PgConnection::connect_with(&options).await.unwrap();
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
        .execute(&mut connection)
        .await
        .unwrap();
    connection.close().await.unwrap();
}

impl TestDatabase {
    /// An empty database owned by the migration login, with nothing applied.
    pub async fn empty() -> Self {
        let name = format!("tickevents_test_{}", Uuid::now_v7().simple());
        let admin_url = setting("TEST_ADMIN_DATABASE_URL");
        admin(
            &admin_url,
            format!("CREATE DATABASE {name} OWNER tickevents_migrator"),
        )
        .await;
        let app_url: SecretString = with_database(&setting("DATABASE_URL"), &name).into();
        Self {
            migrator_url: with_database(&setting("MIGRATION_DATABASE_URL"), &name),
            pool: db::connect(&app_url, 5.try_into().unwrap(), Duration::from_secs(3))
                .await
                .unwrap(),
            admin_url,
            name,
        }
    }

    pub async fn migrated() -> Self {
        let database = Self::empty().await;
        database.migrate().await;
        database
    }

    pub async fn migrate(&self) {
        db::migrate(&self.migrator_url()).await.unwrap();
    }

    pub fn migrator_url(&self) -> SecretString {
        self.migrator_url.clone().into()
    }

    pub fn admin_url(&self) -> SecretString {
        with_database(&self.admin_url, &self.name).into()
    }

    pub fn app(&self, environment: Environment) -> Router {
        let limits = RequestLimits {
            time: Duration::from_secs(15),
            body_bytes: 64 * 1024,
        };
        self.app_with_limits(environment, limits)
    }

    pub fn app_with_limits(&self, environment: Environment, limits: RequestLimits) -> Router {
        let state = AppState {
            pool: self.pool.clone(),
            environment,
            ids: Arc::new(TimeOrderedIds(SystemClock)),
        };
        router(state, &["https://allowed.example".parse().unwrap()], limits)
    }

    pub async fn drop(self) {
        self.pool.close().await;
        admin(
            &self.admin_url,
            format!("DROP DATABASE {} WITH (FORCE)", self.name),
        )
        .await;
    }
}
