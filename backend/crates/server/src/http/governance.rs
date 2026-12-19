//! Who owns a workspace, what state it is in, its security settings and its history.

use axum::{
    Json,
    extract::{Query, State, rejection::QueryRejection},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tickevents_workspaces::{self as service, Move, PAGE};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    AppState,
    caller::Input,
    workspaces::{Created, Inside},
};
use crate::error::{ApiError, Problem};

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Offer {
    id: Uuid,
    from_name: String,
    to_name: String,
    to_membership_id: Uuid,
    /// Whether the one who offers remains an owner too.
    stays: bool,
    #[serde(with = "time::serde::rfc3339")]
    expires_at: OffsetDateTime,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Ownership {
    /// Absent when there is none, or when the caller has no part in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    offer: Option<Offer>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NewOffer {
    membership_id: Uuid,
    /// Whether the caller remains an owner too. Otherwise they become an
    /// administrator.
    stay: bool,
}

/// The version that was read. An older one is refused.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Version {
    version: i32,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Security {
    version: i32,
    second_step_required: bool,
    active_members: i64,
    /// Active members who have two-step sign-in.
    with_second_step: i64,
    suspended_members: i64,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct SecurityChange {
    version: i32,
    second_step_required: bool,
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct AuditQuery {
    /// Only what this member did, or what was done to them.
    member: Option<Uuid>,
    /// The last record already seen.
    before: Option<Uuid>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct AuditRecord {
    id: Uuid,
    #[schema(example = "member.suspended")]
    action: String,
    /// Absent for what the system did by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    by: Option<AuditPerson>,
    #[schema(example = "membership")]
    target_kind: String,
    target_id: Uuid,
    /// The member it was about, if it was about one.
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
#[serde(rename_all = "camelCase")]
pub(super) struct AuditPerson {
    membership_id: Uuid,
    name: String,
}

#[derive(Serialize, ToSchema)]
pub(super) struct AuditRecords {
    items: Vec<AuditRecord>,
    /// Whether there may be more. Ask again with the last `id` as `before`.
    more: bool,
}

/// The open offer of ownership. Shown to owners and to the member it was made to.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspaceId}/ownership",
    params(("workspaceId" = Uuid, Path)),
    responses(
        (status = 200, body = Ownership),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn ownership(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<Json<Ownership>, ApiError> {
    let offer = state
        .workspaces
        .offer(inside.actor(), inside.workspace)
        .await?;
    Ok(Json(Ownership {
        offer: offer.map(|offer| Offer {
            id: offer.id,
            from_name: offer.from,
            to_name: offer.to,
            to_membership_id: offer.to_membership,
            stays: offer.stays,
            expires_at: offer.expires_at,
        }),
    }))
}

/// Offer ownership to a member. Only an owner may. Takes the place of an earlier
/// offer.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/ownership",
    params(("workspaceId" = Uuid, Path)),
    request_body = NewOffer,
    responses(
        (status = 201, body = Created),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn offer_ownership(
    State(state): State<AppState>,
    inside: Inside,
    Input(input): Input<NewOffer>,
) -> Result<(StatusCode, Json<Created>), ApiError> {
    let id = state
        .workspaces
        .offer_ownership(
            inside.actor(),
            inside.workspace,
            input.membership_id,
            input.stay,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

/// Accept ownership. Only for the member it was offered to.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/ownership/{offerId}/accept",
    params(("workspaceId" = Uuid, Path), ("offerId" = Uuid, Path)),
    responses(
        (status = 204, description = "The caller is an owner now"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn accept_ownership(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<StatusCode, ApiError> {
    state
        .workspaces
        .accept_ownership(inside.actor(), inside.workspace, inside.record()?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Take back an offer as an owner, or turn it down as the member it was made to.
#[utoipa::path(
    delete,
    path = "/api/v1/workspaces/{workspaceId}/ownership/{offerId}",
    params(("workspaceId" = Uuid, Path), ("offerId" = Uuid, Path)),
    responses(
        (status = 204, description = "The offer ended"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn end_ownership_offer(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<StatusCode, ApiError> {
    state
        .workspaces
        .end_ownership_offer(inside.actor(), inside.workspace, inside.record()?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Make an active workspace read only. Only an owner may.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/archive",
    params(("workspaceId" = Uuid, Path)),
    request_body = Version,
    responses(
        (status = 204, description = "Archived"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn archive(
    state: State<AppState>,
    inside: Inside,
    input: Input<Version>,
) -> Result<StatusCode, ApiError> {
    change_state(state, inside, input, Move::Archive).await
}

/// Take a workspace out of the archive. Only an owner may.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/reopen",
    params(("workspaceId" = Uuid, Path)),
    request_body = Version,
    responses(
        (status = 204, description = "Active again"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn reopen(
    state: State<AppState>,
    inside: Inside,
    input: Input<Version>,
) -> Result<StatusCode, ApiError> {
    change_state(state, inside, input, Move::Reopen).await
}

/// Close a workspace for good. Nobody can open it any more; its data is kept for
/// its time. Only an owner may.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/close",
    params(("workspaceId" = Uuid, Path)),
    request_body = Version,
    responses(
        (status = 204, description = "Closed"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn close(
    state: State<AppState>,
    inside: Inside,
    input: Input<Version>,
) -> Result<StatusCode, ApiError> {
    change_state(state, inside, input, Move::Close).await
}

async fn change_state(
    State(state): State<AppState>,
    inside: Inside,
    Input(input): Input<Version>,
    to: Move,
) -> Result<StatusCode, ApiError> {
    state
        .workspaces
        .change_state(inside.actor(), inside.workspace, input.version, to)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The security settings, and how well members are protected. Needs
/// `tenant.security.read`.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspaceId}/security",
    params(("workspaceId" = Uuid, Path)),
    responses(
        (status = 200, body = Security),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn security(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<Json<Security>, ApiError> {
    let security = state
        .workspaces
        .security(inside.actor(), inside.workspace)
        .await?;
    Ok(Json(Security {
        version: security.version,
        second_step_required: security.second_step_required,
        active_members: security.active_members,
        with_second_step: security.with_second_step,
        suspended_members: security.suspended_members,
    }))
}

/// Ask every member for two-step sign-in, or no longer. Needs
/// `tenant.security.update`, and that the caller has it on.
#[utoipa::path(
    put,
    path = "/api/v1/workspaces/{workspaceId}/security",
    params(("workspaceId" = Uuid, Path)),
    request_body = SecurityChange,
    responses(
        (status = 204, description = "Changed"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn change_security(
    State(state): State<AppState>,
    inside: Inside,
    Input(input): Input<SecurityChange>,
) -> Result<StatusCode, ApiError> {
    let required = input.second_step_required;
    state
        .workspaces
        .require_second_step(inside.actor(), inside.workspace, input.version, required)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Make a member show who they are before they open this workspace again. Nothing
/// ends outside it. Needs `tenant.members.suspend` and everything the member may do.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/members/{membershipId}/sign-out",
    params(("workspaceId" = Uuid, Path), ("membershipId" = Uuid, Path)),
    responses(
        (status = 204, description = "Signed out of this workspace"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn sign_out_member(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<StatusCode, ApiError> {
    state
        .workspaces
        .sign_out_member(inside.actor(), inside.workspace, inside.record()?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What happened in the workspace, newest first, 50 at a time. Needs
/// `tenant.audit.read`.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspaceId}/audit",
    params(("workspaceId" = Uuid, Path), AuditQuery),
    responses(
        (status = 200, body = AuditRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn audit(
    State(state): State<AppState>,
    inside: Inside,
    query: Result<Query<AuditQuery>, QueryRejection>,
) -> Result<Json<AuditRecords>, ApiError> {
    let Query(query) = query.map_err(|_| ApiError::Malformed)?;
    let records: Vec<service::Record> = state
        .workspaces
        .audit(inside.actor(), inside.workspace, query.member, query.before)
        .await?;
    Ok(Json(AuditRecords {
        more: records.len() == PAGE,
        items: records
            .into_iter()
            .map(|record| AuditRecord {
                id: record.id,
                action: record.action,
                by: record.by.map(|by| AuditPerson {
                    membership_id: by.membership,
                    name: by.name,
                }),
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
