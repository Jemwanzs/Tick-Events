//! Creates one real, migrated database per test and drops it afterwards.

use std::{env, str::FromStr, sync::Arc, time::Duration};

use axum::Router;
use secrecy::{SecretBox, SecretString};
use sqlx::{Connection, PgConnection, PgPool, postgres::PgConnectOptions};
use tickevents_accounts::{Accounts, Keys, PasskeySite};
use tickevents_core::{
    clock::{Clock, SystemClock},
    id::TimeOrderedIds,
};
use tickevents_legal::Legal;
use tickevents_limits::Limiter;
use tickevents_server::{
    config::{ClientAddress, Environment, RequestLimits},
    db,
    http::{AppState, router},
};
use tickevents_staff::Staff;
use tickevents_support::Support;
use tickevents_workspaces::Workspaces;
use uuid::Uuid;

/// The encryption key of every test application.
pub const TEST_KEY: [u8; 32] = [9; 32];

/// Where the web app would be. Changes must come from here.
pub const WEB_ORIGIN: &str = "https://app.example.test";

pub struct TestDatabase {
    name: String,
    admin_url: String,
    migrator_url: String,
    app_url: SecretString,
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
            // Long, because many tests share one computer.
            pool: db::connect(&app_url, 5.try_into().unwrap(), Duration::from_secs(30))
                .await
                .unwrap(),
            app_url,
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

    pub fn app_url(&self) -> SecretString {
        self.app_url.clone()
    }

    pub fn migrator_url(&self) -> SecretString {
        self.migrator_url.clone().into()
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The address for another login whose password is `local-only`.
    pub fn url_for(&self, login: &str) -> SecretString {
        let (_, server) = self.admin_url.rsplit_once('@').unwrap();
        with_database(
            &format!("postgres://{login}:local-only@{server}"),
            &self.name,
        )
        .into()
    }

    pub fn admin_url(&self) -> SecretString {
        with_database(&self.admin_url, &self.name).into()
    }

    /// Runs statements as the administrator, past every policy. For test data only.
    pub async fn as_admin(&self, sql: impl Into<String>) {
        admin(&with_database(&self.admin_url, &self.name), sql.into()).await;
    }

    pub fn app(&self, environment: Environment) -> Router {
        self.app_at(environment, Arc::new(SystemClock))
    }

    /// With a clock that the test controls.
    pub fn app_at(&self, environment: Environment, clock: Arc<dyn Clock>) -> Router {
        let limits = RequestLimits {
            // Long, because many tests share one computer.
            time: Duration::from_secs(60),
            body_bytes: 64 * 1024,
        };
        self.build(environment, limits, clock)
    }

    pub fn app_with_limits(&self, environment: Environment, limits: RequestLimits) -> Router {
        self.build(environment, limits, Arc::new(SystemClock))
    }

    fn build(
        &self,
        environment: Environment,
        limits: RequestLimits,
        clock: Arc<dyn Clock>,
    ) -> Router {
        let ids = Arc::new(TimeOrderedIds::new(SystemClock));
        let limiter = Limiter::new(self.pool.clone(), &[7; 32]);
        let workspaces = Workspaces::new(
            self.pool.clone(),
            clock.clone(),
            ids.clone(),
            limiter.clone(),
        );
        let keys = Keys::new(&[SecretBox::new(Box::new(TEST_KEY))]).unwrap();
        let legal = Legal::new(self.pool.clone(), clock.clone());
        let support = Support::new(
            self.pool.clone(),
            clock.clone(),
            ids.clone(),
            limiter.clone(),
        );
        let staff = Staff::new(
            self.pool.clone(),
            clock.clone(),
            ids.clone(),
            limiter.clone(),
            Keys::new(&[SecretBox::new(Box::new(TEST_KEY))]).unwrap(),
        );
        let passkeys = PasskeySite::new(WEB_ORIGIN).unwrap();
        let accounts = Accounts::new(
            self.pool.clone(),
            clock,
            ids.clone(),
            limiter,
            keys,
            passkeys,
        )
        .unwrap();
        let state = AppState {
            pool: self.pool.clone(),
            environment,
            ids,
            accounts: Arc::new(accounts),
            workspaces: Arc::new(workspaces),
            staff: Arc::new(staff),
            legal: Arc::new(legal),
            support: Arc::new(support),
            web_origin: WEB_ORIGIN.parse().unwrap(),
            client_address: ClientAddress::Header("x-real-ip".parse().unwrap()),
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
