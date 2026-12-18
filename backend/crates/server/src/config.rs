//! Typed configuration from environment variables. Startup stops with a list of
//! every problem. Messages name variables and never repeat their values.

use std::{
    fmt,
    num::{NonZeroU32, NonZeroUsize},
    path::PathBuf,
    str::FromStr,
    time::Duration,
};

use axum::http::{HeaderName, HeaderValue};
use secrecy::{ExposeSecret, SecretBox, SecretString};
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
    pub web_origin: WebOrigin,
    /// Keeps addresses in the limit counts unreadable. Missing only in
    /// development, where a new one for each start will do.
    pub limits_key: Option<SecretBox<[u8; 32]>>,
    /// For the secrets of authenticator apps. The first encrypts; the others still
    /// read what they encrypted before.
    pub encryption_keys: Vec<SecretBox<[u8; 32]>>,
    pub client_address: ClientAddress,
}

/// Where people open the web app, such as `https://example.com`. Links in emails
/// start with it, and only its pages may make changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebOrigin(String);

impl WebOrigin {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for WebOrigin {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        is_origin(text).then(|| Self(text.to_owned())).ok_or(())
    }
}

/// Where the network address of the person comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientAddress {
    /// The other end of the connection.
    Connection,
    /// A header that the host's proxy always sets itself.
    Header(HeaderName),
}

impl FromStr for ClientAddress {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        if text == "connection" {
            return Ok(Self::Connection);
        }
        text.parse().map(Self::Header).map_err(|_| ())
    }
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
        let web_origin = environment.and_then(|environment| reader.web_origin(environment));
        let limits_key = environment.and_then(|environment| reader.limits_key(environment));
        let encryption_keys =
            environment.and_then(|environment| reader.encryption_keys(environment));
        let client_address = environment.and_then(|environment| {
            // Behind a proxy every connection comes from the proxy. A wrong guess
            // would make all visitors share one limit, so it must be stated.
            let default = (environment == Environment::Development).then_some("connection");
            reader.parsed(
                "CLIENT_ADDRESS",
                default,
                "connection or the name of a header",
            )
        });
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
            web_origin,
            limits_key,
            encryption_keys,
            client_address,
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
                Some(web_origin),
                Some(limits_key),
                Some(encryption_keys),
                Some(client_address),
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
                web_origin,
                limits_key,
                encryption_keys,
                client_address,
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
    pub web_origin: WebOrigin,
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
        let web_origin = environment.and_then(|environment| reader.web_origin(environment));
        match (
            environment,
            database_url,
            max_connections,
            database_wait,
            log_level,
            delivery,
            web_origin,
        ) {
            (
                Some(environment),
                Some(database_url),
                Some(max_connections),
                Some(database_wait),
                Some(log_level),
                Some(delivery),
                Some(web_origin),
            ) => Ok(Self {
                environment,
                database_url,
                max_connections,
                database_wait,
                log_level,
                delivery,
                web_origin,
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

    /// Outside development the cookie needs HTTPS, so the address must use it.
    fn web_origin(&mut self, environment: Environment) -> Option<WebOrigin> {
        let development = environment == Environment::Development;
        let default = development.then_some("http://127.0.0.1:5173");
        let expected = "an address such as https://example.com, without a path";
        let origin: WebOrigin = self.parsed("WEB_ORIGIN", default, expected)?;
        if development || origin.0.starts_with("https://") {
            return Some(origin);
        }
        self.problems
            .push("WEB_ORIGIN must start with https://".to_owned());
        None
    }

    /// The inner value is missing only in development.
    fn limits_key(&mut self, environment: Environment) -> Option<Option<SecretBox<[u8; 32]>>> {
        if environment == Environment::Development && self.optional("LIMITS_KEY").is_none() {
            return Some(None);
        }
        let text: SecretString = self.required("LIMITS_KEY")?.into();
        let key = key_from_hex(text.expose_secret());
        if key.is_none() {
            self.problems
                .push("LIMITS_KEY must be 64 hexadecimal digits".to_owned());
        }
        key.map(|key| Some(SecretBox::new(Box::new(key))))
    }

    /// Needed in development too: with a new key at each start, nobody could use
    /// the authenticator app they set up before.
    fn encryption_keys(&mut self, environment: Environment) -> Option<Vec<SecretBox<[u8; 32]>>> {
        let text: SecretString = self.required("ENCRYPTION_KEYS")?.into();
        let keys: Option<Vec<_>> = text
            .expose_secret()
            .split(',')
            .map(|key| key_from_hex(key.trim()))
            .collect();
        let Some(keys) = keys else {
            self.problems.push(
                "ENCRYPTION_KEYS must be 64 hexadecimal digits, or several such keys with commas"
                    .to_owned(),
            );
            return None;
        };
        if environment != Environment::Development && keys.contains(&[0; 32]) {
            self.problems
                .push("ENCRYPTION_KEYS must not be the example outside development".to_owned());
            return None;
        }
        Some(
            keys.into_iter()
                .map(|key| SecretBox::new(Box::new(key)))
                .collect(),
        )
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
                is_origin(origin)
                    .then(|| HeaderValue::from_str(origin).ok())
                    .flatten()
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

/// A scheme and a host, written the way browsers write it in `Origin`.
fn is_origin(text: &str) -> bool {
    let host = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"));
    host.is_some_and(|host| {
        !host.is_empty()
            && !host.contains(['/', '*', '@', '?', '#'])
            && !host.contains(|c: char| c.is_whitespace() || c.is_uppercase())
    })
}

fn key_from_hex(text: &str) -> Option<[u8; 32]> {
    let mut key = [0; 32];
    if text.len() != 64 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    for (index, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(text.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    Some(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str = "postgres://app:do-not-print@localhost/db";

    const KEY: &str = "0011223344556677001122334455667700112233445566770011223344556677";
    const ZEROS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

    /// What every environment but development needs as well.
    const HOSTED: [(&str, &str); 4] = [
        ("WEB_ORIGIN", "https://app.example.test"),
        ("LIMITS_KEY", KEY),
        ("CLIENT_ADDRESS", "x-real-ip"),
        ("ENCRYPTION_KEYS", KEY),
    ];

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
        let config = read(&[
            ("APP_ENV", "development"),
            ("DATABASE_URL", URL),
            ("ENCRYPTION_KEYS", ZEROS),
        ])
        .unwrap();
        assert_eq!(config.port, 8080);
        assert_eq!(config.max_connections.get(), 10);
        assert_eq!(config.database_wait, Duration::from_secs(3));
        assert_eq!(config.limits.time, Duration::from_secs(15));
        assert_eq!(config.limits.body_bytes, 64 * 1024);
        assert_eq!(config.log_level, "info");
        assert!(config.allowed_origins.is_empty());
        assert_eq!(config.web_origin.as_str(), "http://127.0.0.1:5173");
        assert!(config.limits_key.is_none());
        assert_eq!(config.client_address, ClientAddress::Connection);
    }

    #[test]
    fn hosted_environments_state_what_sign_in_depends_on() {
        let with = |more: &[(&'static str, &'static str)]| {
            let base = [("APP_ENV", "staging"), ("DATABASE_URL", URL)];
            read(&[more, &base[..]].concat())
        };
        let ConfigError(problems) = with(&[]).unwrap_err();
        assert_eq!(
            problems,
            [
                "WEB_ORIGIN is missing",
                "LIMITS_KEY is missing",
                "ENCRYPTION_KEYS is missing",
                "CLIENT_ADDRESS is missing"
            ]
        );
        let config = with(&HOSTED).unwrap();
        assert_eq!(config.limits_key.unwrap().expose_secret()[1], 0x11);
        assert_eq!(
            config.client_address,
            ClientAddress::Header(HeaderName::from_static("x-real-ip"))
        );
        for (name, value) in [
            ("WEB_ORIGIN", "http://app.example.test"),
            ("WEB_ORIGIN", "https://app.example.test/"),
            ("WEB_ORIGIN", "https://App.example.test"),
            ("LIMITS_KEY", "do-not-print"),
            ("ENCRYPTION_KEYS", "do-not-print"),
            ("ENCRYPTION_KEYS", ZEROS),
            // A second key that is empty.
            (
                "ENCRYPTION_KEYS",
                concat!(
                    "0011223344556677001122334455667700112233445566770011223344556677",
                    ","
                ),
            ),
            ("CLIENT_ADDRESS", "not a header"),
        ] {
            let error = with(&[&[(name, value)], &HOSTED[..]].concat()).unwrap_err();
            assert_eq!(error.0.len(), 1, "{name} {value}");
            assert!(!error.to_string().contains("do-not-print"));
        }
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
        let config = [("APP_ENV", "staging"), ("DATABASE_URL", URL)];
        let config = read(&[&config[..], &HOSTED[..]].concat()).unwrap();
        let printed = format!("{config:?}");
        // 17 and 34 are the second and third bytes of the key.
        assert!(!printed.contains("do-not-print") && !printed.contains("17, 34"));

        let error = read(&[
            ("APP_ENV", "staging"),
            ("DATABASE_URL", "mysql://u:do-not-print@h/d"),
        ])
        .unwrap_err();
        assert!(!error.to_string().contains("do-not-print"));
    }

    fn read_delivery(pairs: &[(&str, &str)]) -> Result<Delivery, ConfigError> {
        WorkerConfig::read(|name| {
            [("DATABASE_URL", URL), HOSTED[0]]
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
                ("APP_ENV", "development"),
                ("DATABASE_URL", URL),
                ("ALLOWED_ORIGINS", origin),
            ]);
            assert!(result.is_err(), "{origin}");
        }
    }
}
