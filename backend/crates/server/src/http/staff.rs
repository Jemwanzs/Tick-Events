//! What the people who run Tick'Events itself may reach. Everyone else gets the answer
//! of an address that does not exist.

use axum::{
    Json,
    extract::{Query, State, rejection::QueryRejection},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tickevents_staff::{PAGE, StaffError};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{AppState, caller::Person};
use crate::error::{ApiError, Problem};

#[derive(Serialize, ToSchema)]
pub(super) struct StaffAccess {
    #[schema(example = json!(["platform_owner"]))]
    roles: Vec<&'static str>,
    #[schema(example = json!(["platform.audit.read"]))]
    permissions: Vec<&'static str>,
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct PlatformAuditQuery {
    /// The last record already seen.
    before: Option<Uuid>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PlatformRecord {
    id: Uuid,
    #[schema(example = "staff.appointed")]
    action: String,
    /// The name of the staff member. Absent for what was done on the server.
    #[serde(skip_serializing_if = "Option::is_none")]
    by: Option<String>,
    #[schema(example = "user")]
    target_kind: String,
    target_id: Uuid,
    /// The staff member it was about, if it was about one.
    #[serde(skip_serializing_if = "Option::is_none")]
    target_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    /// Each field that changed, with its value before and after.
    #[schema(value_type = Object)]
    changes: Value,
    #[serde(with = "time::serde::rfc3339")]
    occurred_at: OffsetDateTime,
}

#[derive(Serialize, ToSchema)]
pub(super) struct PlatformRecords {
    items: Vec<PlatformRecord>,
    /// Whether there may be more. Ask again with the last `id` as `before`.
    more: bool,
}

/// The caller's own staff roles and what they allow. Only for staff.
#[utoipa::path(
    get,
    path = "/api/v1/staff/access",
    responses(
        (status = 200, body = StaffAccess),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn staff_access(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<StaffAccess>, ApiError> {
    let access = state.staff.access(person.user).await?;
    Ok(Json(StaffAccess {
        roles: access.roles.into_iter().map(|role| role.key()).collect(),
        permissions: access.permissions.into_iter().map(|p| p.name()).collect(),
    }))
}

/// What was done to the platform, newest first, 50 at a time. Only for staff with
/// `platform.audit.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/audit",
    params(PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn platform_audit(
    State(state): State<AppState>,
    Person(person): Person,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    // A query that cannot be read still says nothing to someone who is not staff.
    let Ok(Query(query)) = query else {
        state.staff.access(person.user).await?;
        return Err(ApiError::Malformed);
    };
    let records = state.staff.audit(person.user, query.before).await?;
    Ok(Json(PlatformRecords {
        more: records.len() == PAGE,
        items: records
            .into_iter()
            .map(|record| PlatformRecord {
                id: record.id,
                action: record.action,
                by: record.by,
                target_kind: record.target_kind,
                target_id: record.target_id,
                target_name: record.target_name,
                reason: record.reason,
                changes: record.changes,
                occurred_at: record.occurred_at,
            })
            .collect(),
    }))
}

impl From<StaffError> for ApiError {
    fn from(error: StaffError) -> Self {
        match error {
            StaffError::NotFound => Self::NotFound,
            StaffError::NotAllowed => Self::NotAllowed,
            StaffError::Database(error) => error.into(),
        }
    }
}
