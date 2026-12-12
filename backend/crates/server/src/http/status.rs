//! Public service status. It says whether the service works, never why not.

use axum::{Json, extract::State};
use serde::Serialize;
use utoipa::ToSchema;

use super::{AppState, health::ensure_ready};
use crate::error::{ApiError, Problem};

#[derive(Serialize, ToSchema)]
pub(super) struct ServiceStatus {
    #[schema(example = "available")]
    status: &'static str,
}

/// The service can handle requests.
#[utoipa::path(
    get,
    path = "/api/v1/status",
    operation_id = "service_status",
    responses(
        (status = 200, body = ServiceStatus),
        (status = 503, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn status(State(state): State<AppState>) -> Result<Json<ServiceStatus>, ApiError> {
    ensure_ready(&state.pool).await?;
    Ok(Json(ServiceStatus {
        status: "available",
    }))
}
