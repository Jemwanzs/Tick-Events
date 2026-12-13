//! Developer check that the browser, API and database are connected.

use axum::{Json, extract::State};
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;

use super::{AppState, health::ensure_ready};
use crate::{
    db,
    error::{ApiError, Problem},
};

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SystemStatus {
    /// Read from the database.
    product: String,
    environment: &'static str,
    schema_version: i64,
    #[serde(with = "time::serde::rfc3339")]
    database_time: OffsetDateTime,
}

/// Live values from the database. Not available in production.
#[utoipa::path(
    get,
    path = "/api/v1/system/status",
    operation_id = "system_status",
    responses(
        (status = 200, body = SystemStatus),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 503, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn status(State(state): State<AppState>) -> Result<Json<SystemStatus>, ApiError> {
    ensure_ready(&state.pool).await?;
    let row = sqlx::query!(r#"SELECT product, now() AS "database_time!" FROM system_info"#)
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(SystemStatus {
        product: row.product,
        environment: state.environment.as_str(),
        schema_version: db::applied_schema_version(&state.pool).await?,
        database_time: row.database_time,
    }))
}
