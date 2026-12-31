//! The support queue in the console (P04-M7 part 1, D-329, P005 §27). Everything here
//! needs `platform.support.manage`: reading the queue and a case with its messages,
//! internal notes and history; replying; writing notes; naming who has a case; and
//! changing its priority and status. Staff see the person's name and the workspace's
//! name and state, nothing else of either. Everyone else gets the answer of an address
//! that does not exist.

use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use tickevents_staff::{
    Assigned, StaffError, SupportEvent, SupportMessage, SupportNote, SupportQuery, SupportRow,
    SupportStepInput,
};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    AppState,
    caller::{Input, Person},
    platform_verification::{ReviewerEntry, Reviewers},
    staff::{actor, id_in, readable},
};
use crate::error::{ApiError, Problem};

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SupportCaseEntry {
    id: Uuid,
    /// Shown as S-12.
    #[schema(example = 12)]
    number: i64,
    requester_id: Uuid,
    #[schema(example = "Sample Name")]
    requester_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    workspace_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Sample Events")]
    workspace_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "active")]
    workspace_state: Option<String>,
    #[schema(example = "technical")]
    category: String,
    subject: String,
    /// `low`, `normal`, `high` or `urgent`.
    #[schema(example = "normal")]
    priority: String,
    /// `open`, `assigned`, `in_progress`, `awaiting_customer`,
    /// `awaiting_internal_review`, `resolved`, `closed` or `reopened`.
    #[schema(example = "open")]
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    assigned_to: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Sample Name")]
    assigned_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    resolution: Option<String>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        with = "time::serde::rfc3339::option"
    )]
    resolved_at: Option<OffsetDateTime>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        with = "time::serde::rfc3339::option"
    )]
    closed_at: Option<OffsetDateTime>,
    version: i32,
    #[serde(with = "time::serde::rfc3339")]
    opened_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<SupportRow> for SupportCaseEntry {
    fn from(row: SupportRow) -> Self {
        Self {
            id: row.id,
            number: row.number,
            requester_id: row.requester_id,
            requester_name: row.requester_name,
            workspace_id: row.workspace_id,
            workspace_name: row.workspace_name,
            workspace_state: row.workspace_status,
            category: row.category,
            subject: row.subject,
            priority: row.priority,
            status: row.status,
            assigned_to: row.assigned_to,
            assigned_name: row.assigned_name,
            resolution: row.resolution,
            resolved_at: row.resolved_at,
            closed_at: row.closed_at,
            version: row.version,
            opened_at: row.opened_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct SupportCases {
    items: Vec<SupportCaseEntry>,
    /// Of all pages.
    total: i64,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SupportMessageEntry {
    id: Uuid,
    from_staff: bool,
    #[schema(example = "Sample Name")]
    author_name: String,
    body: String,
    #[serde(with = "time::serde::rfc3339")]
    sent_at: OffsetDateTime,
}

impl From<SupportMessage> for SupportMessageEntry {
    fn from(message: SupportMessage) -> Self {
        Self {
            id: message.id,
            from_staff: message.from_staff,
            author_name: message.author_name,
            body: message.body,
            sent_at: message.sent_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SupportNoteEntry {
    id: Uuid,
    #[schema(example = "Sample Name")]
    author_name: String,
    body: String,
    #[serde(with = "time::serde::rfc3339")]
    written_at: OffsetDateTime,
}

impl From<SupportNote> for SupportNoteEntry {
    fn from(note: SupportNote) -> Self {
        Self {
            id: note.id,
            author_name: note.author_name,
            body: note.body,
            written_at: note.written_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SupportEventEntry {
    id: Uuid,
    /// `opened`, `assigned`, `started`, `awaiting_customer`, `awaiting_review`,
    /// `resolved`, `reopened`, `closed`, `priority` or `replied` (the person's reply
    /// moved the case).
    #[schema(example = "assigned")]
    action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    from_status: Option<String>,
    to_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    assigned_to: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    assigned_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    from_priority: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    to_priority: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    #[schema(example = "Sample Name")]
    by: String,
    #[serde(with = "time::serde::rfc3339")]
    at: OffsetDateTime,
}

impl From<SupportEvent> for SupportEventEntry {
    fn from(event: SupportEvent) -> Self {
        Self {
            id: event.id,
            action: event.action,
            from_status: event.from_status,
            to_status: event.to_status,
            assigned_to: event.assigned_to,
            assigned_name: event.assigned_name,
            from_priority: event.from_priority,
            to_priority: event.to_priority,
            reason: event.reason,
            by: event.taken_by_name,
            at: event.taken_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct SupportCaseBody {
    case: SupportCaseEntry,
    /// Between the person and staff, oldest first.
    messages: Vec<SupportMessageEntry>,
    /// For staff only, oldest first.
    notes: Vec<SupportNoteEntry>,
    /// Changes of status, assignee and priority, oldest first.
    events: Vec<SupportEventEntry>,
    /// The steps that the case's status allows now.
    allowed: Vec<&'static str>,
}

#[derive(Deserialize, IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct SupportCasesQuery {
    /// One of the statuses, or `active` for every one not resolved or closed; absent
    /// for all.
    status: Option<String>,
    category: Option<String>,
    priority: Option<String>,
    /// `me` or `nobody`; absent for anyone.
    assigned: Option<String>,
    /// Words in the subject, or the reference, such as S-12.
    q: Option<String>,
    /// From 1.
    page: Option<u32>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct SupportStepBody {
    version: i32,
    /// `assigned`, `started`, `awaiting_customer`, `awaiting_review`, `resolved`,
    /// `reopened`, `closed` or `priority`.
    #[schema(example = "started")]
    step: Option<String>,
    /// For `assigned`: a member of staff who may take cases, or absent for nobody.
    assignee_id: Option<Uuid>,
    /// For `priority`: `low`, `normal`, `high` or `urgent`.
    priority: Option<String>,
    /// For `resolved`: up to 2000 characters that the person reads.
    resolution: Option<String>,
    /// For staff only; needed to close.
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct SupportReplyBody {
    version: i32,
    /// Up to 5000 characters; the person reads it signed as Tick'Events support.
    body: Option<String>,
    /// Waits for the person afterwards, when the case is active.
    #[serde(default)]
    await_customer: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct SupportNoteBody {
    /// Up to 5000 characters, for staff only.
    body: Option<String>,
}

/// The support queue, most recently changed first, 50 a page. 422 `NOT_VALID` on
/// `status`, `category`, `priority` or `assigned`. Needs `platform.support.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/support/cases",
    params(SupportCasesQuery),
    responses(
        (status = 200, body = SupportCases),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn support_cases(
    State(state): State<AppState>,
    Person(person): Person,
    query: Result<Query<SupportCasesQuery>, QueryRejection>,
) -> Result<Json<SupportCases>, ApiError> {
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let assigned = match query.assigned.as_deref().map(str::trim) {
        None | Some("") => Assigned::Anyone,
        Some("me") => Assigned::Me,
        Some("nobody") => Assigned::Nobody,
        Some(_) => {
            state.staff.access(person.user).await?;
            return Err(StaffError::Invalid(vec![("assigned", "NOT_VALID")]).into());
        }
    };
    let page = state
        .staff
        .support_cases(
            person.user,
            SupportQuery {
                status: query.status.as_deref(),
                category: query.category.as_deref(),
                priority: query.priority.as_deref(),
                assigned,
                words: query.q.as_deref(),
                page: query.page.unwrap_or(1),
            },
        )
        .await?;
    Ok(Json(SupportCases {
        items: page.items.into_iter().map(SupportCaseEntry::from).collect(),
        total: page.total,
    }))
}

/// One case with its messages, internal notes, history and the steps its status
/// allows. Needs `platform.support.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/support/cases/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = SupportCaseBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn support_case(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<SupportCaseBody>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let profile = state.staff.support_case(person.user, id).await?;
    Ok(Json(SupportCaseBody {
        case: profile.case.into(),
        messages: profile
            .messages
            .into_iter()
            .map(SupportMessageEntry::from)
            .collect(),
        notes: profile
            .notes
            .into_iter()
            .map(SupportNoteEntry::from)
            .collect(),
        events: profile
            .events
            .into_iter()
            .map(SupportEventEntry::from)
            .collect(),
        allowed: profile.allowed,
    }))
}

/// Takes one step on a case. 422 `NOT_ALLOWED` on `step` when the case's status does
/// not allow it; `REQUIRED` on `resolution` to resolve, on `reason` to close and on
/// `priority` to change it; `UNCHANGED` on `priority` or `assigneeId`;
/// `NOT_AN_AGENT` on `assigneeId`. 409 `STALE_VERSION` after another change. Needs
/// `platform.support.manage`.
#[utoipa::path(
    post,
    path = "/api/v1/staff/support/cases/{id}/steps",
    params(("id" = Uuid, Path)),
    request_body = SupportStepBody,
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
pub(super) async fn step_support_case(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<SupportStepBody>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .step_support_case(
            actor(person),
            id,
            SupportStepInput {
                version: body.version,
                step: body.step.as_deref(),
                assignee: body.assignee_id,
                priority: body.priority.as_deref(),
                resolution: body.resolution.as_deref(),
                reason: body.reason.as_deref(),
            },
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Replies to the person, who reads it signed as Tick'Events support and gets an email
/// that names the case. 422 `CLOSED` on `status`; `REQUIRED` or `TOO_LONG` on `body`.
/// 409 `STALE_VERSION` after another change. Needs `platform.support.manage`.
#[utoipa::path(
    post,
    path = "/api/v1/staff/support/cases/{id}/replies",
    params(("id" = Uuid, Path)),
    request_body = SupportReplyBody,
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
pub(super) async fn reply_support_case(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<SupportReplyBody>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .reply_support_case(
            actor(person),
            id,
            body.version,
            body.body.as_deref(),
            body.await_customer,
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Writes an internal note, in any status. The person never sees it. 422 `REQUIRED` or
/// `TOO_LONG` on `body`. Needs `platform.support.manage`.
#[utoipa::path(
    post,
    path = "/api/v1/staff/support/cases/{id}/notes",
    params(("id" = Uuid, Path)),
    request_body = SupportNoteBody,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn note_support_case(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<SupportNoteBody>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .note_support_case(actor(person), id, body.body.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Staff who may take cases now, by name. Needs `platform.support.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/support/agents",
    responses(
        (status = 200, body = Reviewers),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn support_agents(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Reviewers>, ApiError> {
    let items = state.staff.support_agents(person.user).await?;
    Ok(Json(Reviewers::new(
        items
            .into_iter()
            .map(|agent| ReviewerEntry::new(agent.id, agent.name))
            .collect(),
    )))
}
