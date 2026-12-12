//! Probes for the host. They reveal no versions, names or error details.

use std::time::Duration;

use axum::{Json, extract::State};
use serde::Serialize;
use sqlx::PgPool;
use utoipa::ToSchema;

use super::AppState;
use crate::{
    db,
    error::{ApiError, Problem},
};

/// Shorter than the request limit, so that a frozen database gives a clear answer.
const CHECK_LIMIT: Duration = Duration::from_secs(5);

#[derive(Serialize, ToSchema)]
pub(super) struct Health {
    #[schema(example = "ok")]
    status: &'static str,
}

const OK: Json<Health> = Json(Health { status: "ok" });

/// The process is running.
#[utoipa::path(get, path = "/health/live", responses((status = 200, body = Health)))]
pub(super) async fn live() -> Json<Health> {
    OK
}

/// The database is reachable and its schema is current.
#[utoipa::path(
    get,
    path = "/health/ready",
    responses(
        (status = 200, body = Health),
        (status = 503, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn ready(State(state): State<AppState>) -> Result<Json<Health>, ApiError> {
    ensure_ready(&state.pool).await?;
    Ok(OK)
}

/// Fails unless the database answers and has every migration this version needs.
pub(super) async fn ensure_ready(pool: &PgPool) -> Result<(), ApiError> {
    let check = db::applied_schema_version(pool);
    let applied = match tokio::time::timeout(CHECK_LIMIT, check).await {
        Ok(Ok(version)) => version,
        Ok(Err(error)) => {
            tracing::warn!(%error, "not ready: database check failed");
            return Err(ApiError::Unavailable);
        }
        Err(_) => {
            tracing::warn!("not ready: database check timed out");
            return Err(ApiError::Unavailable);
        }
    };
    // A newer schema is fine: during a release, the old version keeps serving.
    let expected = db::expected_schema_version();
    if applied < expected {
        tracing::warn!(applied, expected, "not ready: migrations are pending");
        return Err(ApiError::Unavailable);
    }
    Ok(())
}
