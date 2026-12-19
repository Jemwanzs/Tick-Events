//! Who and where a request comes from, and the body it brings.

use std::{
    convert::Infallible,
    net::{IpAddr, Ipv6Addr, SocketAddr},
};

use axum::{
    Json,
    extract::{ConnectInfo, FromRequest, FromRequestParts, Request, rejection::JsonRejection},
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header, request::Parts},
    response::AppendHeaders,
};
use serde::de::DeserializeOwned;
use tickevents_accounts::{Caller, Device, LONGEST, Opened, REMEMBERED, Secret, SignedIn};
use time::Duration;

use super::{AppState, request_id};
use crate::{
    config::{ClientAddress, Environment},
    error::ApiError,
};

const SESSION: &str = "session";
const DEVICE: &str = "device";

/// The `__Host-` prefix makes browsers refuse the cookie unless it is secure and
/// belongs to this host alone. Development has no HTTPS, so it has a plain name.
fn cookie_name(environment: Environment, what: &str) -> String {
    match environment {
        Environment::Development => format!("tickevents-{what}"),
        Environment::Staging | Environment::Production => format!("__Host-tickevents-{what}"),
    }
}

/// Without an age, the browser drops the cookie when it closes.
fn cookie(
    environment: Environment,
    what: &str,
    value: &str,
    age: Option<Duration>,
) -> Result<HeaderValue, ApiError> {
    let name = cookie_name(environment, what);
    let age = age.map_or(String::new(), |age| {
        format!("; Max-Age={}", age.whole_seconds())
    });
    let secure = match environment {
        Environment::Development => "",
        Environment::Staging | Environment::Production => "; Secure",
    };
    let text = format!("{name}={value}; Path=/{age}; HttpOnly; SameSite=Strict{secure}");
    let mut cookie = HeaderValue::from_str(&text).map_err(|_| ApiError::Internal)?;
    cookie.set_sensitive(true);
    Ok(cookie)
}

type Cookies = AppendHeaders<Vec<(HeaderName, HeaderValue)>>;

/// Hands the browser its session, and what its device is known by.
pub(super) fn open_cookies(environment: Environment, opened: &Opened) -> Result<Cookies, ApiError> {
    let age = opened.persistent.then_some(LONGEST);
    let session = cookie(environment, SESSION, &opened.secret.expose(), age)?;
    let mut cookies = vec![(header::SET_COOKIE, session)];
    if let Some(device) = &opened.known_device {
        let device = cookie(environment, DEVICE, &device.expose(), Some(REMEMBERED))?;
        cookies.push((header::SET_COOKIE, device));
    }
    Ok(AppendHeaders(cookies))
}

/// Takes the session away. The device stays known.
pub(super) fn end_cookie(environment: Environment) -> Result<Cookies, ApiError> {
    let gone = cookie(environment, SESSION, "", Some(Duration::ZERO))?;
    Ok(AppendHeaders(vec![(header::SET_COOKIE, gone)]))
}

fn secret_in(headers: &HeaderMap, environment: Environment, what: &str) -> Option<Secret> {
    let name = cookie_name(environment, what);
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .and_then(|(_, value)| value.parse().ok())
}

/// Anyone, signed in or not.
pub(super) struct Anyone(pub Caller);

impl FromRequestParts<AppState> for Anyone {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Infallible> {
        let agent = parts
            .headers
            .get(header::USER_AGENT)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default();
        Ok(Self(Caller {
            address: address(parts, &state.client_address),
            device: Device::from_user_agent(agent),
            previous: secret_in(&parts.headers, state.environment, SESSION),
            known_device: secret_in(&parts.headers, state.environment, DEVICE),
            request_id: request_id::current(),
        }))
    }
}

/// The network address, for limits. One home or phone has a whole IPv6 block of
/// addresses, so the block counts as one.
fn address(parts: &Parts, source: &ClientAddress) -> String {
    let address = match source {
        ClientAddress::Connection => parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0.ip()),
        ClientAddress::Header(name) => parts
            .headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse().ok()),
    };
    match address.map(|address: IpAddr| address.to_canonical()) {
        Some(IpAddr::V4(address)) => address.to_string(),
        Some(IpAddr::V6(address)) => {
            let [a, b, c, d, ..] = address.segments();
            Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0).to_string()
        }
        None => {
            // Everyone without an address shares one count, so nobody escapes it.
            tracing::warn!("no client address; check CLIENT_ADDRESS");
            "unknown".to_owned()
        }
    }
}

/// Only a signed-in person gets past this.
pub(super) struct Person(pub SignedIn);

impl FromRequestParts<AppState> for Person {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let secret = secret_in(&parts.headers, state.environment, SESSION);
        let secret = secret.ok_or(ApiError::NotSignedIn)?;
        let person = state.accounts.authenticate(&secret).await?;
        person.map(Self).ok_or(ApiError::NotSignedIn)
    }
}

/// A JSON body. The reason for a refusal is not repeated, because it can quote
/// what was sent.
pub(super) struct Input<T>(pub T);

impl<T: DeserializeOwned> FromRequest<AppState> for Input<T> {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &AppState) -> Result<Self, ApiError> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(JsonRejection::BytesRejection(error))
                if error.status() == StatusCode::PAYLOAD_TOO_LARGE =>
            {
                Err(ApiError::PayloadTooLarge)
            }
            Err(_) => Err(ApiError::Malformed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(source: &ClientAddress, header: &str) -> String {
        let request = Request::builder().header("x-real-ip", header);
        let (mut parts, ()) = request.body(()).unwrap().into_parts();
        let connection: SocketAddr = "10.0.0.9:5000".parse().unwrap();
        parts.extensions.insert(ConnectInfo(connection));
        address(&parts, source)
    }

    #[test]
    fn the_address_comes_only_from_where_it_is_expected() {
        assert_eq!(found(&ClientAddress::Connection, "192.0.2.1"), "10.0.0.9");
        let header = ClientAddress::Header("x-real-ip".parse().unwrap());
        for (value, expected) in [
            ("192.0.2.1", "192.0.2.1"),
            ("::ffff:192.0.2.1", "192.0.2.1"),
            ("2001:db8:1:2:3:4:5:6", "2001:db8:1:2::"),
            ("2001:db8:1:2:ffff::1", "2001:db8:1:2::"),
            ("192.0.2.1, 192.0.2.2", "unknown"),
            ("", "unknown"),
        ] {
            assert_eq!(found(&header, value), expected, "{value}");
        }
    }
}
