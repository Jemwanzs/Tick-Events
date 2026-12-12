use std::{
    any::Any,
    time::{Duration, Instant},
};

use axum::{
    extract::{MatchedPath, Request, State},
    http::{HeaderName, HeaderValue, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tracing::Instrument;

use super::{AppState, request_id};
use crate::{config::Environment, error::ApiError};

const TIME_LIMIT: Duration = Duration::from_secs(15);
const X_REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

/// Assigns the request ID and writes one log line per request. Logs the route
/// pattern, not the address, because addresses may come to hold private links.
pub(super) async fn trace(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let id = state.ids.next_id();
    let method = request.method().clone();
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map_or("unmatched", MatchedPath::as_str)
        .to_owned();
    let span = tracing::info_span!("request", request_id = %id, %method, route);
    let started = Instant::now();

    let mut response = request_id::scope(id, next.run(request))
        .instrument(span.clone())
        .await;

    if let Ok(value) = HeaderValue::from_str(&id.to_string()) {
        response.headers_mut().insert(X_REQUEST_ID, value);
    }
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let status = response.status().as_u16();
    span.in_scope(|| tracing::info!(status, duration_ms, "request finished"));
    response
}

pub(super) async fn security_headers(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let mut response = next.run(request).await;
    // The limit layer answers in plain text. Keep one error format.
    if response.status() == StatusCode::PAYLOAD_TOO_LARGE {
        response = ApiError::PayloadTooLarge.into_response();
    }
    let headers = response.headers_mut();
    for (name, value) in [
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::X_FRAME_OPTIONS, "DENY"),
        (header::REFERRER_POLICY, "no-referrer"),
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; frame-ancestors 'none'",
        ),
        (header::CACHE_CONTROL, "no-store"),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    if state.environment != Environment::Development {
        headers.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000"),
        );
    }
    response
}

pub(super) async fn time_limit(request: Request, next: Next) -> Response {
    tokio::time::timeout(TIME_LIMIT, next.run(request))
        .await
        .unwrap_or_else(|_| ApiError::Timeout.into_response())
}

pub(super) fn panic_response(_: Box<dyn Any + Send>) -> Response {
    // The panic text may hold private data. The default hook reports its location.
    tracing::error!("request handler panicked");
    ApiError::Internal.into_response()
}
