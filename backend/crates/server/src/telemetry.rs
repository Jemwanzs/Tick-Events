//! Logging. Readable text in development, JSON elsewhere.

use tracing_subscriber::{EnvFilter, util::TryInitError};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Environment;

pub fn init(environment: Environment, level: &str) -> Result<(), TryInitError> {
    // SQLx logs statements at debug level. Keep them out unless asked for.
    let filter = EnvFilter::new(format!("{level},sqlx=warn,hyper=info"));
    let registry = tracing_subscriber::registry().with(filter);
    if environment == Environment::Development {
        registry.with(tracing_subscriber::fmt::layer()).try_init()
    } else {
        registry
            .with(tracing_subscriber::fmt::layer().json().flatten_event(true))
            .try_init()
    }
}
