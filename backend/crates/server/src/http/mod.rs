//! Routes and the rules applied to every request.

mod health;
mod middleware;
pub mod request_id;
mod system;

use std::sync::Arc;

use axum::{
    Router,
    http::{HeaderValue, Method, header},
    middleware::{from_fn, from_fn_with_state},
    routing::get,
};
use sqlx::PgPool;
use tickevents_core::id::IdSource;
use tower_http::{catch_panic::CatchPanicLayer, cors::CorsLayer, limit::RequestBodyLimitLayer};
use utoipa::OpenApi;

use crate::{config::Environment, error::ApiError};

const MAX_BODY_BYTES: usize = 64 * 1024;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub environment: Environment,
    pub ids: Arc<dyn IdSource>,
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Tick'Events API",
        description = "Private API for Tick'Events clients."
    ),
    paths(health::live, health::ready, system::status),
    components(schemas(crate::error::Problem))
)]
struct ApiDoc;

pub fn openapi_json() -> Result<String, serde_json::Error> {
    ApiDoc::openapi().to_pretty_json()
}

pub fn router(state: AppState, allowed_origins: &[HeaderValue]) -> Router {
    let mut routes = Router::new()
        .route("/health/live", get(health::live))
        .route("/health/ready", get(health::ready));

    // A developer tool. It does not exist in production.
    if state.environment != Environment::Production {
        routes = routes.route("/api/v1/system/status", get(system::status));
    }

    let mut routes = routes
        .fallback(|| async { ApiError::NotFound })
        .method_not_allowed_fallback(|| async { ApiError::MethodNotAllowed })
        .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES))
        .layer(from_fn(middleware::time_limit))
        .layer(CatchPanicLayer::custom(middleware::panic_response));

    if !allowed_origins.is_empty() {
        routes = routes.layer(
            CorsLayer::new()
                .allow_origin(allowed_origins.to_vec())
                .allow_methods([Method::GET])
                .allow_headers([header::CONTENT_TYPE]),
        );
    }

    // Outermost, so that every response gets headers, an ID and a log line.
    routes
        .layer(from_fn_with_state(
            state.clone(),
            middleware::security_headers,
        ))
        .layer(from_fn_with_state(state.clone(), middleware::trace))
        .with_state(state)
}
