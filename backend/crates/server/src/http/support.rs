//! Support cases for the person who asks (P04-M7 part 1, D-329, P005 §27).
//!
//! A signed-in account that is not staff opens a case, optionally about one workspace it
//! is an active member of, reads what Tick'Events support replied, writes again and may
//! close it. Only that person and staff see a case; anyone else gets the answer of a
//! case that does not exist. Staff replies are signed "Tick'Events support"; internal
//! notes and the status history never leave the console.

use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use tickevents_support::{NewCase, OwnCase, OwnMessage, SupportError};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    AppState,
    caller::{Input, Person},
    platform_markets::MadeEntry,
};
use crate::error::{ApiError, Problem};

impl From<SupportError> for ApiError {
    fn from(error: SupportError) -> Self {
        match error {
            SupportError::NotFound => Self::NotFound,
            SupportError::Staff => Self::StaffAccount,
            SupportError::Invalid(fields) => Self::Invalid(fields),
            SupportError::Stale => Self::Stale,
            SupportError::TooMany(wait) => Self::too_many(wait),
            SupportError::Database(error) => error.into(),
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct OwnCaseEntry {
    id: Uuid,
    /// Shown as S-12.
    #[schema(example = 12)]
    number: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    workspace_id: Option<Uuid>,
    /// Absent when the person no longer belongs to the workspace.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Sample Events")]
    workspace_name: Option<String>,
    /// `account_access`, `verification`, `commercial`, `technical`, `security` or
    /// `general`.
    #[schema(example = "technical")]
    category: String,
    subject: String,
    /// `open`, `assigned`, `in_progress`, `awaiting_customer`,
    /// `awaiting_internal_review`, `resolved`, `closed` or `reopened`.
    #[schema(example = "awaiting_customer")]
    status: String,
    /// What Tick'Events support wrote when it resolved the case.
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

impl From<OwnCase> for OwnCaseEntry {
    fn from(case: OwnCase) -> Self {
        Self {
            id: case.id,
            number: case.number,
            workspace_id: case.workspace_id,
            workspace_name: case.workspace_name,
            category: case.category,
            subject: case.subject,
            status: case.status,
            resolution: case.resolution,
            resolved_at: case.resolved_at,
            closed_at: case.closed_at,
            version: case.version,
            opened_at: case.opened_at,
            updated_at: case.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct OwnMessageEntry {
    id: Uuid,
    /// Written by Tick'Events support; otherwise by the person.
    from_staff: bool,
    body: String,
    #[serde(with = "time::serde::rfc3339")]
    sent_at: OffsetDateTime,
}

impl From<OwnMessage> for OwnMessageEntry {
    fn from(message: OwnMessage) -> Self {
        Self {
            id: message.id,
            from_staff: message.from_staff,
            body: message.body,
            sent_at: message.sent_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct OwnCases {
    items: Vec<OwnCaseEntry>,
    /// Of all pages.
    total: i64,
}

#[derive(Serialize, ToSchema)]
pub(super) struct OwnCaseBody {
    case: OwnCaseEntry,
    /// Oldest first.
    messages: Vec<OwnMessageEntry>,
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct OwnCasesQuery {
    /// From 1.
    page: Option<u32>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NewOwnCaseBody {
    #[schema(example = "technical")]
    category: Option<String>,
    /// Up to 150 characters.
    subject: Option<String>,
    /// The first message, up to 5000 characters. Never a password, a code or a card
    /// number.
    body: Option<String>,
    /// A workspace the person is an active member of, if the case is about one.
    workspace_id: Option<Uuid>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct OwnReplyBody {
    version: i32,
    /// Up to 5000 characters.
    body: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct OwnCloseBody {
    version: i32,
}

fn case_id(path: Result<Path<Uuid>, PathRejection>) -> Result<Uuid, ApiError> {
    path.map(|Path(id)| id).map_err(|_| ApiError::NotFound)
}

/// The signed-in person's support cases, most recently changed first, 50 a page. 409
/// `STAFF_ACCOUNT` for staff, who work in the console.
#[utoipa::path(
    get,
    path = "/api/v1/support/cases",
    params(OwnCasesQuery),
    responses(
        (status = 200, body = OwnCases),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn own_cases(
    State(state): State<AppState>,
    Person(person): Person,
    query: Result<Query<OwnCasesQuery>, QueryRejection>,
) -> Result<Json<OwnCases>, ApiError> {
    let Query(query) = query.map_err(|_| ApiError::Malformed)?;
    let page = state
        .support
        .cases(person.user, query.page.unwrap_or(1))
        .await?;
    Ok(Json(OwnCases {
        items: page.items.into_iter().map(OwnCaseEntry::from).collect(),
        total: page.total,
    }))
}

/// Opens a support case with its first message. 422 `REQUIRED` or `NOT_VALID` on
/// `category`; `REQUIRED` or `TOO_LONG` on `subject` or `body`; `NOT_FOUND` on
/// `workspaceId` when the person is not an active member of it. 429 after 10 cases in a
/// day.
#[utoipa::path(
    post,
    path = "/api/v1/support/cases",
    request_body = NewOwnCaseBody,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn open_own_case(
    State(state): State<AppState>,
    Person(person): Person,
    Input(body): Input<NewOwnCaseBody>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let id = state
        .support
        .open(
            person.user,
            NewCase {
                category: body.category.as_deref(),
                subject: body.subject.as_deref(),
                body: body.body.as_deref(),
                workspace: body.workspace_id,
            },
        )
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry::new(id))))
}

/// One of the person's cases with its messages. Anyone else's answers 404.
#[utoipa::path(
    get,
    path = "/api/v1/support/cases/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = OwnCaseBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn own_case(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<OwnCaseBody>, ApiError> {
    let detail = state.support.case(person.user, case_id(path)?).await?;
    Ok(Json(OwnCaseBody {
        case: detail.case.into(),
        messages: detail
            .messages
            .into_iter()
            .map(OwnMessageEntry::from)
            .collect(),
    }))
}

/// Writes again in one of the person's cases. A resolved case opens again; one that
/// waited for the person goes back to support. 422 `CLOSED` on `status` for a closed
/// case; `REQUIRED` or `TOO_LONG` on `body`. 409 `STALE_VERSION` after another change.
/// 429 after 100 messages in a day.
#[utoipa::path(
    post,
    path = "/api/v1/support/cases/{id}/messages",
    params(("id" = Uuid, Path)),
    request_body = OwnReplyBody,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn reply_own_case(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    Input(body): Input<OwnReplyBody>,
) -> Result<StatusCode, ApiError> {
    state
        .support
        .reply(
            person.user,
            case_id(path)?,
            body.version,
            body.body.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Closes one of the person's cases: they need nothing more. 422 `CLOSED` on `status`
/// when it is closed already. 409 `STALE_VERSION` after another change.
#[utoipa::path(
    post,
    path = "/api/v1/support/cases/{id}/close",
    params(("id" = Uuid, Path)),
    request_body = OwnCloseBody,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn close_own_case(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    Input(body): Input<OwnCloseBody>,
) -> Result<StatusCode, ApiError> {
    state
        .support
        .close(person.user, case_id(path)?, body.version)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
