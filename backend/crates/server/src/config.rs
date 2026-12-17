//! Typed configuration from environment variables. Startup stops with a list of
//! every problem. Messages name variables and never repeat their values.

use std::{
    fmt,
    num::{NonZeroU32, NonZeroUsize},
    path::PathBuf,
    str::FromStr,
    time::Duration,
};

use axum::http::HeaderValue;
use secrecy::SecretString;
use thiserror::Error;
use tickevents_email::{Address, Delivery, Sender};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    Development,
    Staging,
    Production,
}

impl Environment {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Development => "development",
            Self::Staging => "staging",
            Self::Production => "production",
        }
    }
}

impl fmt::Display for Environment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Environment {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        match text {
            "development" => Ok(Self::Development),
            "staging" => Ok(Self::Staging),
            "production" => Ok(Self::Production),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("Invalid configuration:\n  {}", .0.join("\n  "))]
pub struct ConfigError(pub Vec<String>);

#[derive(Debug)]
pub struct ApiConfig {
    pub environment: Environment,
    pub port: u16,
    pub database_url: SecretString,
    pub max_connections: NonZeroU32,
    pub database_wait: Duration,
    pub log_level: String,
    pub allowed_origins: Vec<HeaderValue>,
    pub limits: RequestLimits,
}

/// Bounds on every request, so that one caller cannot exhaust the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestLimits {
    pub time: Duration,
    pub body_bytes: usize,
}

#[derive(Debug)]
pub struct MigrateConfig {
    pub environment: Environment,
    pub database_url: SecretString,
    pub log_level: String,
}

impl ApiConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::read(|name| std::env::var(name).ok())
    }

    pub fn read(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let mut reader = Reader::new(lookup);
        let environment = reader.parsed("APP_ENV", None, "development, staging or production");
        let port = reader.parsed("PORT", Some("8080"), "a port number");
        let database_url = reader.postgres_url("DATABASE_URL");
        let max_connections = reader.parsed(
            "DATABASE_MAX_CONNECTIONS",
            Some("10"),
            "a whole number above zero",
        );
        let database_wait = reader.seconds("DATABASE_CONNECT_TIMEOUT_SECONDS", "3");
        let log_level = reader.log_level();
        let allowed_origins = reader.origins("ALLOWED_ORIGINS");
        let time = reader.seconds("REQUEST_TIMEOUT_SECONDS", "15");
        let body_bytes = reader.parsed::<NonZeroUsize>(
            "REQUEST_MAX_BODY_BYTES",
            Some("65536"),
            "a whole number above zero",
        );
        match (
            environment,
            port,
            database_url,
            max_connections,
            database_wait,
            log_level,
            allowed_origins,
            time,
            body_bytes,
        ) {
            (
                Some(environment),
                Some(port),
                Some(database_url),
                Some(max_connections),
                Some(database_wait),
                Some(log_level),
                Some(allowed_origins),
                Some(time),
                Some(body_bytes),
            ) => Ok(Self {
                environment,
                port,
                database_url,
                max_connections,
                database_wait,
                log_level,
                allowed_origins,
                limits: RequestLimits {
                    time,
                    body_bytes: body_bytes.get(),
                },
            }),
            _ => Err(ConfigError(reader.problems)),
        }
    }
}

#[derive(Debug)]
pub struct WorkerConfig {
    pub environment: Environment,
    pub database_url: SecretString,
    pub max_connections: NonZeroU32,
    pub database_wait: Duration,
    pub log_level: String,
    pub delivery: Delivery,
}

impl WorkerConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::read(|name| std::env::var(name).ok())
    }

    pub fn read(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let mut reader = Reader::new(lookup);
        let environment = reader.parsed("APP_ENV", None, "development, staging or production");
        let database_url = reader.postgres_url("DATABASE_URL");
        let max_connections = reader.parsed(
            "DATABASE_MAX_CONNECTIONS",
            Some("10"),
            "a whole number above zero",
        );
        let database_wait = reader.seconds("DATABASE_CONNECT_TIMEOUT_SECONDS", "3");
        let log_level = reader.log_level();
        let delivery = environment.and_then(|environment| reader.delivery(environment));
        match (
            environment,
            database_url,
            max_connections,
            database_wait,
            log_level,
            delivery,
        ) {
            (
                Some(environment),
                Some(database_url),
                Some(max_connections),
                Some(database_wait),
                Some(log_level),
                Some(delivery),
            ) => Ok(Self {
                environment,
                database_url,
                max_connections,
                database_wait,
                log_level,
                delivery,
            }),
            _ => Err(ConfigError(reader.problems)),
        }
    }
}

/// How `email-check` sends, without the rest of the worker's settings.
pub fn delivery_from_env() -> Result<Delivery, ConfigError> {
    let mut reader = Reader::new(|name: &str| std::env::var(name).ok());
    let environment = reader.parsed("APP_ENV", None, "development, staging or production");
    environment
        .and_then(|environment| reader.delivery(environment))
        .ok_or(ConfigError(reader.problems))
}

impl MigrateConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::read(|name| std::env::var(name).ok())
    }

    pub fn read(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let mut reader = Reader::new(lookup);
        let environment = reader.parsed("APP_ENV", None, "development, staging or production");
        let database_url = reader.postgres_url("MIGRATION_DATABASE_URL");
        let log_level = reader.log_level();
        match (environment, database_url, log_level) {
            (Some(environment), Some(database_url), Some(log_level)) => Ok(Self {
                environment,
                database_url,
                log_level,
            }),
            _ => Err(ConfigError(reader.problems)),
        }
    }
}

struct Reader<L> {
    lookup: L,
    problems: Vec<String>,
}

impl<L: Fn(&str) -> Option<String>> Reader<L> {
    fn new(lookup: L) -> Self {
        Self {
            lookup,
            problems: Vec::new(),
        }
    }

    /// Treats blank values as missing, because hosts often create them.
    fn optional(&self, name: &str) -> Option<String> {
        (self.lookup)(name)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    }

    fn required(&mut self, name: &str) -> Option<String> {
        let value = self.optional(name);
        if value.is_none() {
            self.problems.push(format!("{name} is missing"));
        }
        value
    }

    fn parsed<T: FromStr>(
        &mut self,
        name: &str,
        default: Option<&str>,
        expected: &str,
    ) -> Option<T> {
        let text = match default {
            Some(default) => self.optional(name).unwrap_or_else(|| default.to_owned()),
            None => self.required(name)?,
        };
        let value = text.parse().ok();
        if value.is_none() {
            self.problems.push(format!("{name} must be {expected}"));
        }
        value
    }

    fn seconds(&mut self, name: &str, default: &str) -> Option<Duration> {
        self.parsed::<NonZeroU32>(name, Some(default), "a whole number of seconds above zero")
            .map(|seconds| Duration::from_secs(seconds.get().into()))
    }

    fn postgres_url(&mut self, name: &str) -> Option<SecretString> {
        let url = self.required(name)?;
        if url.starts_with("postgres://") || url.starts_with("postgresql://") {
            return Some(url.into());
        }
        self.problems
            .push(format!("{name} must start with postgres://"));
        None
    }

    fn log_level(&mut self) -> Option<String> {
        let level = self
            .optional("LOG_LEVEL")
            .unwrap_or_else(|| "info".to_owned());
        if ["error", "warn", "info", "debug", "trace"].contains(&level.as_str()) {
            return Some(level);
        }
        self.problems
            .push("LOG_LEVEL must be error, warn, info, debug or trace".to_owned());
        None
    }

    /// Development keeps messages in a folder unless told otherwise. Elsewhere a
    /// folder would lose them, so it is refused.
    fn delivery(&mut self, environment: Environment) -> Option<Delivery> {
        let development = environment == Environment::Development;
        match self.optional("EMAIL_TRANSPORT").as_deref() {
            None | Some("folder") if development => {
                let folder = self.optional("EMAIL_FOLDER");
                let folder = folder.as_deref().unwrap_or("../.local/mail");
                Some(Delivery::Folder(PathBuf::from(folder)))
            }
            Some("resend") => self.resend(environment),
            _ => {
                let expected = if development {
                    "folder or resend"
                } else {
                    "resend outside development"
                };
                self.problems
                    .push(format!("EMAIL_TRANSPORT must be {expected}"));
                None
            }
        }
    }

    fn resend(&mut self, environment: Environment) -> Option<Delivery> {
        let api_key = self.required("RESEND_API_KEY");
        let from = self.parsed::<Sender>(
            "EMAIL_FROM",
            None,
            "an address, such as Tick'Events <tickets@example.com>",
        );
        let only_to = if environment == Environment::Production {
            Some(None)
        } else {
            self.addresses("EMAIL_TEST_RECIPIENTS").map(Some)
        };
        Some(Delivery::Resend {
            api_key: api_key?.into(),
            from: from?,
            only_to: only_to?,
        })
    }

    fn addresses(&mut self, name: &str) -> Option<Vec<Address>> {
        let addresses: Option<Vec<_>> = self
            .required(name)?
            .split(',')
            .map(|address| address.trim().parse().ok())
            .collect();
        if addresses.is_none() {
            self.problems.push(format!(
                "{name} must be a comma-separated list of addresses"
            ));
        }
        addresses
    }

    fn origins(&mut self, name: &str) -> Option<Vec<HeaderValue>> {
        let text = self.optional(name).unwrap_or_default();
        let origins: Option<Vec<_>> = text
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .map(|origin| {
                let host = origin
                    .strip_prefix("https://")
                    .or_else(|| origin.strip_prefix("http://"))?;
                let plain = !host.is_empty() && !host.contains(['/', '*']);
                plain.then(|| HeaderValue::from_str(origin).ok()).flatten()
            })
            .collect();
        if origins.is_none() {
            self.problems.push(format!(
                "{name} must be a comma-separated list such as https://example.com, without paths or wildcards"
            ));
        }
        origins
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str = "postgres://app:do-not-print@localhost/db";

    fn read(pairs: &[(&str, &str)]) -> Result<ApiConfig, ConfigError> {
        ApiConfig::read(|name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    #[test]
    fn uses_defaults_for_optional_values() {
        let config = read(&[("APP_ENV", "development"), ("DATABASE_URL", URL)]).unwrap();
        assert_eq!(config.port, 8080);
        assert_eq!(config.max_connections.get(), 10);
        assert_eq!(config.database_wait, Duration::from_secs(3));
        assert_eq!(config.limits.time, Duration::from_secs(15));
        assert_eq!(config.limits.body_bytes, 64 * 1024);
        assert_eq!(config.log_level, "info");
        assert!(config.allowed_origins.is_empty());
    }

    #[test]
    fn reports_every_problem_at_once() {
        let ConfigError(problems) = read(&[
            ("PORT", "http"),
            ("DATABASE_MAX_CONNECTIONS", "0"),
            ("DATABASE_CONNECT_TIMEOUT_SECONDS", "0"),
            ("REQUEST_TIMEOUT_SECONDS", "soon"),
            ("REQUEST_MAX_BODY_BYTES", "-1"),
            ("LOG_LEVEL", "loud"),
        ])
        .unwrap_err();
        assert_eq!(problems.len(), 8, "{problems:?}");
    }

    #[test]
    fn treats_blank_as_missing() {
        let error = read(&[("APP_ENV", " "), ("DATABASE_URL", URL)]).unwrap_err();
        assert_eq!(error, ConfigError(vec!["APP_ENV is missing".to_owned()]));
    }

    #[test]
    fn never_prints_secrets() {
        let config = read(&[("APP_ENV", "staging"), ("DATABASE_URL", URL)]).unwrap();
        assert!(!format!("{config:?}").contains("do-not-print"));

        let error = read(&[
            ("APP_ENV", "staging"),
            ("DATABASE_URL", "mysql://u:do-not-print@h/d"),
        ])
        .unwrap_err();
        assert!(!error.to_string().contains("do-not-print"));
    }

    fn read_delivery(pairs: &[(&str, &str)]) -> Result<Delivery, ConfigError> {
        WorkerConfig::read(|name| {
            [("DATABASE_URL", URL)]
                .iter()
                .chain(pairs)
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        })
        .map(|config| config.delivery)
    }

    #[test]
    fn only_development_keeps_email_in_a_folder() {
        assert!(matches!(
            read_delivery(&[("APP_ENV", "development")]),
            Ok(Delivery::Folder(_))
        ));
        for environment in ["staging", "production"] {
            for transport in ["", "folder"] {
                let result =
                    read_delivery(&[("APP_ENV", environment), ("EMAIL_TRANSPORT", transport)]);
                assert!(result.is_err(), "{environment} {transport}");
            }
        }
    }

    #[test]
    fn only_production_may_send_to_everyone() {
        let with = |more: &[(&'static str, &'static str)]| {
            let resend = [
                ("EMAIL_TRANSPORT", "resend"),
                ("RESEND_API_KEY", "do-not-print"),
                ("EMAIL_FROM", "Tick'Events <tickets@example.test>"),
            ];
            read_delivery(&[&resend[..], more].concat())
        };
        for environment in ["development", "staging"] {
            let error = with(&[("APP_ENV", environment)]).unwrap_err();
            assert_eq!(error.0, ["EMAIL_TEST_RECIPIENTS is missing"]);
            let delivery = with(&[
                ("APP_ENV", environment),
                (
                    "EMAIL_TEST_RECIPIENTS",
                    "ana@example.test, ben@example.test",
                ),
            ])
            .unwrap();
            assert!(!format!("{delivery:?}").contains("do-not-print"));
            assert!(
                matches!(delivery, Delivery::Resend { only_to: Some(list), .. } if list.len() == 2)
            );
        }
        assert!(matches!(
            with(&[("APP_ENV", "production")]),
            Ok(Delivery::Resend { only_to: None, .. })
        ));
    }

    #[test]
    fn rejects_unsafe_origins() {
        for origin in [
            "*",
            "https://*.example.com",
            "https://example.com/path",
            "example.com",
            "https://",
        ] {
            let result = read(&[
                ("APP_ENV", "staging"),
                ("DATABASE_URL", URL),
                ("ALLOWED_ORIGINS", origin),
            ]);
            assert!(result.is_err(), "{origin}");
        }
    }
}
