use std::{
    error::Error,
    io::Write,
    net::{Ipv4Addr, SocketAddr},
    num::NonZeroU32,
    process::ExitCode,
    sync::Arc,
    time::Duration,
};

use secrecy::ExposeSecret;
use tickevents_accounts::{Accounts, Keys, PasskeySite};
use tickevents_core::{
    clock::SystemClock,
    id::{IdSource, TimeOrderedIds},
};
use tickevents_email::{Address, Mailer};
use tickevents_legal::Legal;
use tickevents_limits::Limiter;
use tickevents_server::{
    config::{self, ApiConfig, Environment, MigrateConfig, WorkerConfig},
    db,
    http::{self, AppState},
    notices, telemetry, worker,
};
use tickevents_staff::{Staff, appoint_first_owner};
use tickevents_support::Support;
use tickevents_workspaces::Workspaces;
use tokio::{net::TcpListener, sync::watch};

const USAGE: &str = "Usage: tickevents <command> [arguments]

Commands:
  api                               Serve HTTP requests
  worker                            Run background jobs
  migrate                           Apply pending database migrations
  openapi                           Print the OpenAPI document
  email-check <address>             Send one test message with the email settings
  appoint-platform-owner <address>  Make an existing account the first platform owner
";

#[tokio::main]
async fn main() -> ExitCode {
    let command = std::env::args().nth(1);
    let result = match command.as_deref() {
        Some("api") => api().await,
        Some("worker") => run_worker().await,
        Some("email-check") => email_check().await,
        Some("migrate") => migrate().await,
        Some("appoint-platform-owner") => appoint_platform_owner().await,
        Some("openapi") => openapi(),
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Logging may not be set up yet, so write to stderr directly.
            let _ = writeln!(std::io::stderr(), "{error}");
            ExitCode::FAILURE
        }
    }
}

async fn api() -> Result<(), Box<dyn Error>> {
    let config = ApiConfig::from_env()?;
    telemetry::init(config.environment, &config.log_level)?;

    let pool = db::connect(
        &config.database_url,
        config.max_connections,
        config.database_wait,
    )
    .await?;
    db::ensure_unprivileged(&pool).await?;

    // A developer's API is not offered to the rest of their network.
    let address = match config.environment {
        Environment::Development => Ipv4Addr::LOCALHOST,
        Environment::Staging | Environment::Production => Ipv4Addr::UNSPECIFIED,
    };
    let listener = TcpListener::bind((address, config.port)).await?;
    tracing::info!(port = config.port, environment = %config.environment, "api listening");

    let limits_key = match &config.limits_key {
        Some(key) => *key.expose_secret(),
        None => {
            let mut key = [0; 32];
            getrandom::fill(&mut key)?;
            key
        }
    };
    let ids: Arc<dyn IdSource> = Arc::new(TimeOrderedIds::new(SystemClock));
    let limiter = Limiter::new(pool.clone(), &limits_key);
    let accounts = Accounts::new(
        pool.clone(),
        Arc::new(SystemClock),
        ids.clone(),
        limiter.clone(),
        Keys::new(&config.encryption_keys)?,
        PasskeySite::new(config.web_origin.as_str())?,
    )?;
    let workspaces = Workspaces::new(
        pool.clone(),
        Arc::new(SystemClock),
        ids.clone(),
        limiter.clone(),
    );
    let legal = Legal::new(pool.clone(), Arc::new(SystemClock));
    let support = Support::new(
        pool.clone(),
        Arc::new(SystemClock),
        ids.clone(),
        limiter.clone(),
    );
    let staff = Staff::new(
        pool.clone(),
        Arc::new(SystemClock),
        ids.clone(),
        limiter,
        Keys::new(&config.encryption_keys)?,
    );
    let state = AppState {
        pool: pool.clone(),
        environment: config.environment,
        ids,
        accounts: Arc::new(accounts),
        workspaces: Arc::new(workspaces),
        staff: Arc::new(staff),
        legal: Arc::new(legal),
        support: Arc::new(support),
        web_origin: config.web_origin,
        client_address: config.client_address,
    };
    let app = http::router(state, &config.allowed_origins, config.limits);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    pool.close().await;
    tracing::info!("api stopped");
    Ok(())
}

async fn run_worker() -> Result<(), Box<dyn Error>> {
    let config = WorkerConfig::from_env()?;
    telemetry::init(config.environment, &config.log_level)?;
    let mailer = Mailer::new(config.delivery)?;
    let pool = db::connect(
        &config.database_url,
        config.max_connections,
        config.database_wait,
    )
    .await?;
    db::ensure_unprivileged(&pool).await?;
    tracing::info!(environment = %config.environment, "worker started");

    let (stop, stopped) = watch::channel(false);
    let pass_on_signal = async {
        shutdown_signal().await;
        let _ = stop.send(true);
        // The work below decides when it is finished.
        std::future::pending::<()>().await;
    };
    tokio::select! {
        () = worker::run(pool.clone(), Arc::new(SystemClock), mailer, config.web_origin, stopped) => {}
        () = pass_on_signal => {}
    }

    pool.close().await;
    tracing::info!("worker stopped");
    Ok(())
}

async fn email_check() -> Result<(), Box<dyn Error>> {
    let address: Address = std::env::args().nth(2).ok_or(USAGE)?.parse()?;
    let mailer = Mailer::new(config::delivery_from_env()?)?;
    let key = TimeOrderedIds::new(SystemClock).next_id();
    mailer.send(key, &notices::check(address)).await?;
    writeln!(std::io::stdout(), "The message was accepted for delivery.")?;
    Ok(())
}

async fn migrate() -> Result<(), Box<dyn Error>> {
    let config = MigrateConfig::from_env()?;
    telemetry::init(config.environment, &config.log_level)?;
    db::migrate(&config.database_url).await?;
    tracing::info!(
        schema_version = db::expected_schema_version(),
        "migrations applied"
    );
    Ok(())
}

/// Uses the login of the migrations. The application's own cannot appoint anyone.
async fn appoint_platform_owner() -> Result<(), Box<dyn Error>> {
    let email = std::env::args().nth(2).ok_or(USAGE)?;
    let config = MigrateConfig::from_env()?;
    telemetry::init(config.environment, &config.log_level)?;
    let pool = db::connect(
        &config.database_url,
        NonZeroU32::MIN,
        Duration::from_secs(10),
    )
    .await?;
    let appointed = appoint_first_owner(
        &pool,
        &email,
        &SystemClock,
        &TimeOrderedIds::new(SystemClock),
    )
    .await;
    pool.close().await;
    appointed?;
    writeln!(
        std::io::stdout(),
        "The account is now the platform owner. It was signed out everywhere."
    )?;
    Ok(())
}

fn openapi() -> Result<(), Box<dyn Error>> {
    writeln!(std::io::stdout(), "{}", http::openapi_json()?)?;
    Ok(())
}

async fn shutdown_signal() {
    let interrupt = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "cannot listen for the interrupt signal");
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "cannot listen for the terminate signal");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
    tracing::info!("shutdown requested");
}
