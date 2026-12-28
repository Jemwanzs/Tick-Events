//! What the people who run Tick'Events itself may reach. Everyone else gets the answer
//! of an address that does not exist.

use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tickevents_accounts::SignedIn;
use tickevents_staff::{
    Accepting, Actor, Changed, Invitation, Invited, Listing, Member, NewInvitation, Outcome, PAGE,
    Record, Request, Setting, SettingState, StaffError,
};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    AppState,
    caller::{Anyone, Input, Person},
    people::InvitationLink,
    request_id,
};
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
    pub(super) before: Option<Uuid>,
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
    /// The staff member it was about, the key of the setting, or the address invited.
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
    Ok(Json(page_of(records)))
}

pub(super) fn page_of(records: Vec<Record>) -> PlatformRecords {
    PlatformRecords {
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
    }
}

pub(super) fn actor(person: SignedIn) -> Actor {
    Actor {
        user: person.user,
        confirmed: person.confirmed,
        request_id: request_id::current(),
    }
}

/// Something in the address that cannot be read still says nothing to someone who is
/// not staff.
pub(super) async fn readable<T>(
    state: &AppState,
    person: SignedIn,
    part: Result<T, ApiError>,
) -> Result<T, ApiError> {
    match part {
        Ok(part) => Ok(part),
        Err(error) => {
            state.staff.access(person.user).await?;
            Err(error)
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PlatformSetting {
    #[schema(example = "security.staff_idle_minutes")]
    key: &'static str,
    #[schema(example = 30)]
    value: i64,
    /// Send it back with a change.
    version: i32,
    /// `minutes`, `hours` or `days`.
    #[schema(example = "minutes")]
    unit: &'static str,
    #[schema(example = 5)]
    min: i64,
    #[schema(example = 60)]
    max: i64,
    /// Which way makes the platform less safe, so that a change that way waits for
    /// someone else's approval: `higher` or `lower`. Absent when neither does.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "higher")]
    loosens_when: Option<&'static str>,
    /// Who changed it last. Absent while it has its first value.
    #[serde(skip_serializing_if = "Option::is_none")]
    updated_by: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
    /// The request to change it that is still open.
    #[serde(skip_serializing_if = "Option::is_none")]
    open_request: Option<Uuid>,
}

impl From<SettingState> for PlatformSetting {
    fn from(state: SettingState) -> Self {
        let setting = state.setting;
        let (min, max) = setting.range();
        let loosens_when = if setting.loosens(0, 1) {
            Some("higher")
        } else if setting.loosens(1, 0) {
            Some("lower")
        } else {
            None
        };
        Self {
            key: setting.key(),
            value: state.value,
            version: state.version,
            unit: setting.unit().key(),
            min,
            max,
            loosens_when,
            updated_by: state.updated_by,
            updated_at: state.updated_at,
            open_request: state.open_request,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct PlatformSettings {
    items: Vec<PlatformSetting>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SettingChange {
    /// The version that was read.
    version: i32,
    value: i64,
    /// Kept in platform history, and shown to whoever decides on a request.
    #[schema(example = "Staff asked for longer sessions during the launch")]
    reason: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SettingOutcome {
    /// `changed`, or `requested` when the change waits for approval.
    #[schema(example = "requested")]
    outcome: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

/// The platform settings, with their limits. Only for staff with
/// `platform.settings.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/settings",
    responses(
        (status = 200, body = PlatformSettings),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn platform_settings(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<PlatformSettings>, ApiError> {
    let settings = state.staff.settings(person.user).await?;
    Ok(Json(PlatformSettings {
        items: settings.into_iter().map(PlatformSetting::from).collect(),
    }))
}

/// Changes a setting. A change that makes the platform safer applies at once; one that
/// loosens a rule becomes a request for someone else to approve. Needs a confirmed
/// identity.
#[utoipa::path(
    put,
    path = "/api/v1/staff/settings/{key}",
    params(("key" = String, Path, example = "security.staff_idle_minutes")),
    request_body = SettingChange,
    responses(
        (status = 200, body = SettingOutcome),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn change_setting(
    State(state): State<AppState>,
    Person(person): Person,
    Path(key): Path<String>,
    body: Result<Input<SettingChange>, ApiError>,
) -> Result<Json<SettingOutcome>, ApiError> {
    let setting = readable(
        &state,
        person,
        Setting::from_key(&key).ok_or(ApiError::NotFound),
    )
    .await?;
    let Input(body) = readable(&state, person, body).await?;
    let changed = state
        .staff
        .change_setting(
            actor(person),
            setting,
            body.version,
            body.value,
            body.reason.as_deref(),
        )
        .await?;
    Ok(Json(match changed {
        Changed::Done => SettingOutcome {
            outcome: "changed",
            request_id: None,
        },
        Changed::Requested(id) => SettingOutcome {
            outcome: "requested",
            request_id: Some(id),
        },
    }))
}

/// Every change to one setting, newest first, 50 at a time.
#[utoipa::path(
    get,
    path = "/api/v1/staff/settings/{key}/history",
    params(("key" = String, Path, example = "security.staff_idle_minutes"), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn setting_history(
    State(state): State<AppState>,
    Person(person): Person,
    Path(key): Path<String>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let setting = readable(
        &state,
        person,
        Setting::from_key(&key).ok_or(ApiError::NotFound),
    )
    .await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .setting_history(person.user, setting, query.before)
        .await?;
    Ok(Json(page_of(records)))
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct ApprovalsQuery {
    /// `open` (the default) or `closed`.
    #[param(example = "open")]
    status: Option<String>,
    /// The last request already seen.
    before: Option<Uuid>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ApprovalStep {
    /// `requested`, `approved`, `rejected`, `returned`, `resubmitted`, `cancelled`,
    /// `expired`, `carried_out` or `failed`.
    #[schema(example = "requested")]
    action: String,
    /// Absent when it ran out of time.
    #[serde(skip_serializing_if = "Option::is_none")]
    by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    occurred_at: OffsetDateTime,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ApprovalRequest {
    id: Uuid,
    #[schema(example = "setting.change")]
    kind: String,
    #[schema(example = "setting")]
    target_kind: String,
    target_id: Uuid,
    /// What it changes, with the value before. For `setting.change`: `key`, `from`, `to`.
    /// For `staff.invite`: `email` and `roles`.
    #[schema(value_type = Object)]
    change: Value,
    reason: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    requested_by: Option<String>,
    /// Whether the reader asked for it.
    mine: bool,
    /// `pending`, `returned`, `approved`, `rejected`, `cancelled`, `expired`,
    /// `carried_out` or `failed`.
    #[schema(example = "pending")]
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    decided_by: Option<String>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    decided_at: Option<OffsetDateTime>,
    /// Nobody else could approve it, so the person who asked did (D-148).
    no_second_person: bool,
    /// Nobody but the person who asked may approve it now.
    single_approver: bool,
    /// Before this, the person who asked may not approve it themselves.
    #[serde(with = "time::serde::rfc3339")]
    wait_until: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    expires_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
    /// What the reader may do now: `approve`, `reject`, `return`, `cancel`, `resubmit`,
    /// `carry_out`. Each is checked again when taken.
    #[schema(example = json!(["approve", "reject", "return"]))]
    allowed: Vec<&'static str>,
    /// Its history, oldest first. Empty in lists.
    steps: Vec<ApprovalStep>,
}

impl From<Request> for ApprovalRequest {
    fn from(request: Request) -> Self {
        Self {
            id: request.id,
            kind: request.kind,
            target_kind: request.target_kind,
            target_id: request.target_id,
            change: request.change,
            reason: request.reason,
            requested_by: request.requested_by,
            mine: request.mine,
            status: request.status.key(),
            decided_by: request.decided_by,
            decided_at: request.decided_at,
            no_second_person: request.no_second_person,
            single_approver: request.single_approver,
            wait_until: request.wait_until,
            expires_at: request.expires_at,
            created_at: request.created_at,
            updated_at: request.updated_at,
            allowed: request.allowed.into_iter().map(|step| step.key()).collect(),
            steps: request
                .steps
                .into_iter()
                .map(|step| ApprovalStep {
                    action: step.action,
                    by: step.by,
                    note: step.note,
                    occurred_at: step.occurred_at,
                })
                .collect(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct ApprovalRequests {
    items: Vec<ApprovalRequest>,
    /// Whether there may be more. Ask again with the last `id` as `before`.
    more: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ApprovalNote {
    /// Required to reject or return a request.
    note: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ApprovalResubmit {
    /// The new value. For `setting.change`, the setting's new value.
    value: i64,
    reason: Option<String>,
}

/// Requests for approval, newest first, 50 at a time. Reviewers see every request,
/// anyone else on the staff their own.
#[utoipa::path(
    get,
    path = "/api/v1/staff/approvals",
    params(ApprovalsQuery),
    responses(
        (status = 200, body = ApprovalRequests),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn approvals(
    State(state): State<AppState>,
    Person(person): Person,
    query: Result<Query<ApprovalsQuery>, QueryRejection>,
) -> Result<Json<ApprovalRequests>, ApiError> {
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let listing = match query.status.as_deref() {
        None | Some("open") => Ok(Listing::Open),
        Some("closed") => Ok(Listing::Closed),
        Some(_) => Err(ApiError::Malformed),
    };
    let listing = readable(&state, person, listing).await?;
    let requests = state
        .staff
        .requests(person.user, listing, query.before)
        .await?;
    Ok(Json(ApprovalRequests {
        more: requests.len() == PAGE,
        items: requests.into_iter().map(ApprovalRequest::from).collect(),
    }))
}

pub(super) async fn id_in(
    state: &AppState,
    person: SignedIn,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Uuid, ApiError> {
    // An id that cannot be read names nothing that exists.
    let id = path.map(|Path(id)| id).map_err(|_| ApiError::NotFound);
    readable(state, person, id).await
}

/// One request, with its history.
#[utoipa::path(
    get,
    path = "/api/v1/staff/approvals/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApprovalRequest),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn approval(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<ApprovalRequest>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(state.staff.request(person.user, id).await?.into()))
}

/// Approves a request. Someone else than the person who asked, with
/// `platform.approvals.review` and the right the request needs; with nobody else who
/// could, the person who asked after the wait (D-148). Needs a confirmed identity.
/// Changes nothing yet: see `carry-out`.
#[utoipa::path(
    post,
    path = "/api/v1/staff/approvals/{id}/approve",
    params(("id" = Uuid, Path)),
    request_body = ApprovalNote,
    responses(
        (status = 200, body = ApprovalRequest),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn approve(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<ApprovalNote>, ApiError>,
) -> Result<Json<ApprovalRequest>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let request = state
        .staff
        .approve(actor(person), id, body.note.as_deref())
        .await?;
    Ok(Json(request.into()))
}

/// Refuses a request, with a note for the person who asked. Final.
#[utoipa::path(
    post,
    path = "/api/v1/staff/approvals/{id}/reject",
    params(("id" = Uuid, Path)),
    request_body = ApprovalNote,
    responses(
        (status = 200, body = ApprovalRequest),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn reject(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<ApprovalNote>, ApiError>,
) -> Result<Json<ApprovalRequest>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let request = state
        .staff
        .reject(actor(person), id, body.note.as_deref())
        .await?;
    Ok(Json(request.into()))
}

/// Sends a request back to the person who asked, with a note, to change and resubmit.
#[utoipa::path(
    post,
    path = "/api/v1/staff/approvals/{id}/return",
    params(("id" = Uuid, Path)),
    request_body = ApprovalNote,
    responses(
        (status = 200, body = ApprovalRequest),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn return_approval(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<ApprovalNote>, ApiError>,
) -> Result<Json<ApprovalRequest>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let request = state
        .staff
        .send_back(actor(person), id, body.note.as_deref())
        .await?;
    Ok(Json(request.into()))
}

/// The person who asked takes their request back. Final.
#[utoipa::path(
    post,
    path = "/api/v1/staff/approvals/{id}/cancel",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApprovalRequest),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn cancel_approval(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<ApprovalRequest>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(state.staff.cancel(actor(person), id).await?.into()))
}

/// The person who asked sends a returned request again, changed. It waits from the
/// start. Needs a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/approvals/{id}/resubmit",
    params(("id" = Uuid, Path)),
    request_body = ApprovalResubmit,
    responses(
        (status = 200, body = ApprovalRequest),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn resubmit_approval(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<ApprovalResubmit>, ApiError>,
) -> Result<Json<ApprovalRequest>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let request = state
        .staff
        .resubmit(actor(person), id, body.value, body.reason.as_deref())
        .await?;
    Ok(Json(request.into()))
}

/// Makes the approved change, once, after checking again that the caller may make it
/// and that its target has not changed. A changed target fails the request. The person
/// who asked or who approved, with a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/approvals/{id}/carry-out",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApprovalRequest),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn carry_out_approval(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<ApprovalRequest>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(state.staff.carry_out(actor(person), id).await?.into()))
}

#[derive(Serialize, ToSchema)]
pub(super) struct StaffMember {
    id: Uuid,
    #[schema(example = "Amara Okafor")]
    name: String,
    #[schema(example = "amara@example.com")]
    email: String,
    /// Empty for someone whose last role ended.
    #[schema(example = json!(["platform_owner"]))]
    roles: Vec<&'static str>,
    /// A disabled account cannot sign in, whatever its roles.
    active: bool,
    /// Suspended staff keep their roles and have no staff access until restored.
    suspended: bool,
}

impl From<Member> for StaffMember {
    fn from(member: Member) -> Self {
        Self {
            id: member.id,
            name: member.name,
            email: member.email,
            roles: member.roles.into_iter().map(|role| role.key()).collect(),
            active: member.active,
            suspended: member.suspended,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct StaffMembers {
    items: Vec<StaffMember>,
}

/// Every staff account, by name. Needs `platform.staff.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/members",
    responses(
        (status = 200, body = StaffMembers),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn staff_members(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<StaffMembers>, ApiError> {
    let members = state.staff.members(person.user).await?;
    Ok(Json(StaffMembers {
        items: members.into_iter().map(StaffMember::from).collect(),
    }))
}

/// One staff account. Needs `platform.staff.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/members/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = StaffMember),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn staff_member(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<StaffMember>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(state.staff.member(person.user, id).await?.into()))
}

/// What was done to one staff member's access, newest first, 50 at a time. Needs
/// `platform.staff.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/members/{id}/history",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn staff_member_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .member_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct StaffInvitation {
    id: Uuid,
    #[schema(example = "amara@example.com")]
    email: String,
    #[schema(example = json!(["support_administrator"]))]
    roles: Vec<&'static str>,
    /// `awaiting_approval`, `not_approved`, `pending`, `expired`, `accepted` or
    /// `withdrawn`.
    #[schema(example = "pending")]
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    invited_by: Option<String>,
    reason: String,
    /// The request it waits or waited for, when it offers a role that needs a second
    /// person.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    sent_at: Option<OffsetDateTime>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    expires_at: Option<OffsetDateTime>,
    /// The staff account it made.
    #[serde(skip_serializing_if = "Option::is_none")]
    accepted_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    /// What the reader may do now: `resend`, `withdraw`. Each is checked again.
    #[schema(example = json!(["resend", "withdraw"]))]
    allowed: Vec<&'static str>,
}

impl From<Invitation> for StaffInvitation {
    fn from(invitation: Invitation) -> Self {
        Self {
            id: invitation.id,
            email: invitation.email,
            roles: invitation
                .roles
                .into_iter()
                .map(|role| role.key())
                .collect(),
            status: invitation.status.key(),
            invited_by: invitation.invited_by,
            reason: invitation.reason,
            request_id: invitation.request,
            sent_at: invitation.sent_at,
            expires_at: invitation.expires_at,
            accepted_by: invitation.accepted_by,
            created_at: invitation.created_at,
            allowed: invitation
                .allowed
                .into_iter()
                .map(|step| step.key())
                .collect(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct StaffInvitations {
    items: Vec<StaffInvitation>,
    /// Whether there may be more. Ask again with the last `id` as `before`.
    more: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct StaffInvite {
    #[schema(example = "amara@example.com")]
    email: String,
    #[schema(example = json!(["support_administrator"]))]
    roles: Vec<String>,
    /// Kept in platform history, and shown to whoever decides on a request.
    #[schema(example = "Joins the support team in March")]
    reason: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct StaffInviteOutcome {
    /// `sent`, or `requested` when a role offered needs a second person first.
    #[schema(example = "sent")]
    outcome: &'static str,
    invitation_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct OpenStaffInvitation {
    /// The address an account needs to accept it.
    email: String,
    #[schema(example = json!(["support_administrator"]))]
    roles: Vec<&'static str>,
    #[serde(with = "time::serde::rfc3339")]
    expires_at: OffsetDateTime,
}

/// Invitations to the staff, newest first, 50 at a time. Needs `platform.staff.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/invitations",
    params(PlatformAuditQuery),
    responses(
        (status = 200, body = StaffInvitations),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn staff_invitations(
    State(state): State<AppState>,
    Person(person): Person,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<StaffInvitations>, ApiError> {
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let invitations = state.staff.invitations(person.user, query.before).await?;
    Ok(Json(StaffInvitations {
        more: invitations.len() == PAGE,
        items: invitations.into_iter().map(StaffInvitation::from).collect(),
    }))
}

/// Invites an address to the staff, with roles and a reason. An invitation that offers
/// the platform owner, super administrator or security administrator role becomes a
/// request for a second person, and its email goes out once that is carried out
/// (D-193); any other goes out at once. Only a platform owner offers the owner role.
/// Needs `platform.staff.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/invitations",
    request_body = StaffInvite,
    responses(
        (status = 201, body = StaffInviteOutcome),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn invite_staff(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<StaffInvite>, ApiError>,
) -> Result<(StatusCode, Json<StaffInviteOutcome>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let new = NewInvitation {
        email: body.email,
        roles: body.roles,
        reason: body.reason,
    };
    let outcome = match state.staff.invite(actor(person), new).await? {
        Invited::Sent(id) => StaffInviteOutcome {
            outcome: "sent",
            invitation_id: id,
            request_id: None,
        },
        Invited::Requested {
            invitation,
            request,
        } => StaffInviteOutcome {
            outcome: "requested",
            invitation_id: invitation,
            request_id: Some(request),
        },
    };
    Ok((StatusCode::CREATED, Json(outcome)))
}

/// Sends a waiting invitation again with a new link; the old link stops working. The
/// time it may be accepted stays as it was. Needs `platform.staff.manage`.
#[utoipa::path(
    post,
    path = "/api/v1/staff/invitations/{id}/resend",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn resend_staff_invitation(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    state.staff.resend_invitation(actor(person), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Withdraws a sent invitation; its link stops working at once. Needs
/// `platform.staff.manage`.
#[utoipa::path(
    post,
    path = "/api/v1/staff/invitations/{id}/withdraw",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn withdraw_staff_invitation(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    state.staff.withdraw_invitation(actor(person), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What the link of a staff invitation offers. Works without signing in, so that the
/// person knows which address to sign in with.
#[utoipa::path(
    post,
    path = "/api/v1/staff-invitations/open",
    request_body = InvitationLink,
    responses(
        (status = 200, body = OpenStaffInvitation),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn open_staff_invitation(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Input(input): Input<InvitationLink>,
) -> Result<Json<OpenStaffInvitation>, ApiError> {
    let link = input.hash()?;
    let invitation = state.staff.open_invitation(&caller.address, &link).await?;
    Ok(Json(OpenStaffInvitation {
        email: invitation.email,
        roles: invitation
            .roles
            .into_iter()
            .map(|role| role.key())
            .collect(),
        expires_at: invitation.expires_at,
    }))
}

/// Joins the staff with the roles offered. Only for the account with the invited
/// address, confirmed, with two-step sign-in, that never belonged to a workspace. Its
/// other sessions end.
#[utoipa::path(
    post,
    path = "/api/v1/staff-invitations/accept",
    request_body = InvitationLink,
    responses(
        (status = 204),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn accept_staff_invitation(
    State(state): State<AppState>,
    Person(person): Person,
    Input(input): Input<InvitationLink>,
) -> Result<StatusCode, ApiError> {
    let link = input.hash()?;
    let who = Accepting {
        user: person.user,
        session: person.session,
        request_id: request_id::current(),
    };
    state.staff.accept_invitation(who, &link).await?;
    Ok(StatusCode::NO_CONTENT)
}

impl From<StaffError> for ApiError {
    fn from(error: StaffError) -> Self {
        match error {
            StaffError::NotFound => Self::NotFound,
            StaffError::NotAllowed => Self::NotAllowed,
            StaffError::NotConfirmed => Self::NotConfirmed,
            StaffError::Invalid(fields) => Self::Invalid(fields),
            StaffError::Stale => Self::Stale,
            StaffError::RequestOpen => Self::RequestOpen,
            StaffError::RequestState => Self::RequestState,
            StaffError::RequestExpired => Self::RequestExpired,
            StaffError::OwnRequest => Self::OwnRequest,
            StaffError::StillWaiting => Self::StillWaiting,
            StaffError::TargetChanged => Self::TargetChanged,
            StaffError::LinkNotValid => Self::LinkNotValid,
            StaffError::OtherAddress => Self::OtherAddress,
            StaffError::SecondStepRequired => Self::SecondStepRequired,
            StaffError::WorkspaceAccount => Self::WorkspaceAccount,
            StaffError::StaffAccount => Self::StaffAccount,
            StaffError::LastOwner => Self::LastOwner,
            StaffError::InUse => Self::InUse,
            StaffError::Internal(code) => {
                tracing::error!(code, "staff error");
                Self::Internal
            }
            StaffError::TooMany(wait) => Self::too_many(wait),
            StaffError::Database(error) => error.into(),
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct StaffRolesChange {
    /// Every role the member should hold. None at all is how someone leaves the staff.
    #[schema(example = json!(["support_administrator", "platform_auditor"]))]
    roles: Vec<String>,
    /// Kept in platform history, and shown to whoever decides on a request.
    #[schema(example = "Moves to the support team")]
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct StaffAccessReason {
    /// Kept in platform history, and shown to whoever decides on a request.
    #[schema(example = "Laptop reported stolen")]
    reason: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct StaffChangeOutcome {
    /// `done`, or `requested` when it waits for a second person first.
    #[schema(example = "done")]
    outcome: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

impl From<Outcome> for StaffChangeOutcome {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Done => Self {
                outcome: "done",
                request_id: None,
            },
            Outcome::Requested(request) => Self {
                outcome: "requested",
                request_id: Some(request),
            },
        }
    }
}

/// Gives another staff member exactly these roles, with a reason. Giving or taking the
/// platform owner, super administrator or security administrator role becomes a request
/// for a second person (D-193); other changes apply at once. Only a platform owner
/// changes the owner role, nobody changes their own roles, and the last active platform
/// owner keeps the role. Needs `platform.staff.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/members/{id}/roles",
    params(("id" = Uuid, Path)),
    request_body = StaffRolesChange,
    responses(
        (status = 200, body = StaffChangeOutcome),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn change_staff_roles(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<StaffRolesChange>, ApiError>,
) -> Result<Json<StaffChangeOutcome>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let outcome = state
        .staff
        .change_roles(actor(person), id, &body.roles, body.reason.as_deref())
        .await?;
    Ok(Json(outcome.into()))
}

/// Suspends another staff member at once, with a reason: their staff access stops and
/// every session of the account ends; their roles are kept (D-194). Only a platform
/// owner suspends another owner, and the last active platform owner cannot be
/// suspended. Needs `platform.staff.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/members/{id}/suspend",
    params(("id" = Uuid, Path)),
    request_body = StaffAccessReason,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn suspend_staff_member(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<StaffAccessReason>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .suspend(actor(person), id, body.reason.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Ends a suspension, with a reason. Restoring someone who holds the platform owner,
/// super administrator or security administrator role becomes a request for a second
/// person (D-194). Needs `platform.staff.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/members/{id}/restore",
    params(("id" = Uuid, Path)),
    request_body = StaffAccessReason,
    responses(
        (status = 200, body = StaffChangeOutcome),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn restore_staff_member(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<StaffAccessReason>, ApiError>,
) -> Result<Json<StaffChangeOutcome>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let outcome = state
        .staff
        .restore(actor(person), id, body.reason.as_deref())
        .await?;
    Ok(Json(outcome.into()))
}

/// Signs another staff member out on every device, at once, with a reason. Their access
/// does not change (D-194). Needs `platform.staff.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/members/{id}/end-sessions",
    params(("id" = Uuid, Path)),
    request_body = StaffAccessReason,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn end_staff_sessions(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<StaffAccessReason>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .end_member_sessions(actor(person), id, body.reason.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
