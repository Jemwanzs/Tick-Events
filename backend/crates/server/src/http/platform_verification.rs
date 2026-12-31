//! Organizer types and verification requirements in the console (P04-M6 part 3a,
//! P005 §11, P006 §8, D-164, D-327). Reading needs `platform.verification.review`;
//! changes need `platform.verification.approve`, a confirmed identity and a reason, and
//! apply at once. A requirement never changes once added: it is retired and another
//! added. Platform verification is not provider KYC or KYB and never regulatory
//! approval. Everyone else gets the answer of an address that does not exist.
//!
//! The queue of cases (part 3b, D-328) is here too: opening a case for a workspace, and
//! the steps of its review. Every step needs a confirmed identity; verifying and
//! rejecting also need `platform.verification.approve`.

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
    Assigned, CaseQuery, CaseRow, CaseStep, CaseStepInput, Circumstances, NewCase,
    NewOrganizerType, NewRequirement, OrganizerType, OrganizerTypeChange, Requirement, StaffError,
};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    AppState,
    caller::{Input, Person},
    platform_markets::MadeEntry,
    staff::{PlatformAuditQuery, PlatformRecords, actor, id_in, page_of, readable},
};
use crate::error::{ApiError, Problem};

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct OrganizerTypeEntry {
    id: Uuid,
    #[schema(example = "sole_trader")]
    key: String,
    #[schema(example = "Sole trader")]
    name: String,
    description: String,
    /// `individual`, `business`, `agency` or `organization`.
    #[schema(example = "business")]
    group: String,
    /// `active` or `retired` (offered to nobody new).
    #[schema(example = "active")]
    status: String,
    version: i32,
    /// Active requirements that name this type.
    #[schema(example = 2)]
    requirements: i64,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<OrganizerType> for OrganizerTypeEntry {
    fn from(row: OrganizerType) -> Self {
        Self {
            id: row.id,
            key: row.key,
            name: row.name,
            description: row.description,
            group: row.group,
            status: row.status,
            version: row.version,
            requirements: row.requirements,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct RequirementEntry {
    id: Uuid,
    #[schema(example = "certificate_of_incorporation")]
    key: String,
    #[schema(example = "Certificate of incorporation")]
    name: String,
    /// What the organizer provides and what the reviewer checks.
    description: String,
    /// `document`, `detail` or `statement`.
    #[schema(example = "document")]
    evidence: String,
    /// Absent for every type.
    #[serde(skip_serializing_if = "Option::is_none")]
    organizer_type_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Registered company")]
    organizer_type_name: Option<String>,
    /// Absent for every country.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "UG")]
    country: Option<String>,
    /// Absent for every plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "growth")]
    plan_reference: Option<String>,
    /// `all_events`, or `paid_events` for organizers who sell tickets only.
    #[schema(example = "paid_events")]
    applies_to: String,
    /// `active` or `retired` (for good).
    #[schema(example = "active")]
    status: String,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    #[serde(
        skip_serializing_if = "Option::is_none",
        with = "time::serde::rfc3339::option"
    )]
    retired_at: Option<OffsetDateTime>,
}

impl From<Requirement> for RequirementEntry {
    fn from(row: Requirement) -> Self {
        Self {
            id: row.id,
            key: row.key,
            name: row.name,
            description: row.description,
            evidence: row.evidence,
            organizer_type_id: row.organizer_type_id,
            organizer_type_name: row.organizer_type_name,
            country: row.country,
            plan_reference: row.plan_reference,
            applies_to: row.applies_to,
            status: row.status,
            created_at: row.created_at,
            retired_at: row.retired_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct VerificationSetupBody {
    /// By group, active first, then by name.
    types: Vec<OrganizerTypeEntry>,
    /// Active first, then by name.
    requirements: Vec<RequirementEntry>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct ApplicableRequirements {
    items: Vec<RequirementEntry>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NewOrganizerTypeBody {
    /// Lowercase words joined by underscores. Kept for good.
    #[schema(example = "sole_trader")]
    key: Option<String>,
    /// Up to 80 characters, unique ignoring case.
    #[schema(example = "Sole trader")]
    name: Option<String>,
    /// Up to 500 characters.
    description: Option<String>,
    /// `individual`, `business`, `agency` or `organization`.
    #[schema(example = "business")]
    group: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct OrganizerTypeChangeBody {
    version: i32,
    name: Option<String>,
    description: Option<String>,
    group: Option<String>,
    /// `active` (restore) or `retired`.
    #[schema(example = "retired")]
    status: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NewRequirementBody {
    /// Lowercase words joined by underscores, never reused.
    #[schema(example = "certificate_of_incorporation")]
    key: Option<String>,
    /// Up to 120 characters.
    #[schema(example = "Certificate of incorporation")]
    name: Option<String>,
    /// Up to 1000 characters: what is provided and what the reviewer checks.
    description: Option<String>,
    /// `document`, `detail` or `statement`.
    #[schema(example = "document")]
    evidence: Option<String>,
    /// Absent for every type.
    organizer_type_id: Option<Uuid>,
    /// A country in the market register; absent for every country.
    #[schema(example = "UG")]
    country: Option<String>,
    /// A plan's reference; absent for every plan.
    #[schema(example = "growth")]
    plan_reference: Option<String>,
    /// `all_events` or `paid_events`.
    #[schema(example = "paid_events")]
    applies_to: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RequirementRetirement {
    reason: Option<String>,
}

#[derive(Deserialize, IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct CircumstancesQuery {
    organizer_type: Option<Uuid>,
    /// A country code; absent for none.
    country: Option<String>,
    /// Absent before a plan is chosen: then no requirement for a plan applies.
    plan_reference: Option<String>,
    /// Whether the organizer sells tickets. Absent: no.
    #[serde(default)]
    sells_tickets: bool,
}

/// Every organizer type and every requirement. Needs `platform.verification.review`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/verification",
    responses(
        (status = 200, body = VerificationSetupBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn verification_setup(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<VerificationSetupBody>, ApiError> {
    let setup = state.staff.verification_setup(person.user).await?;
    Ok(Json(VerificationSetupBody {
        types: setup
            .types
            .into_iter()
            .map(OrganizerTypeEntry::from)
            .collect(),
        requirements: setup
            .requirements
            .into_iter()
            .map(RequirementEntry::from)
            .collect(),
    }))
}

/// The active requirements an organizer of this type, country and plan is asked for,
/// and whether selling tickets adds any. 422 `REQUIRED` or `NOT_FOUND` on
/// `organizerType`. Needs `platform.verification.review`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/verification/applicable",
    params(CircumstancesQuery),
    responses(
        (status = 200, body = ApplicableRequirements),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn applicable_requirements(
    State(state): State<AppState>,
    Person(person): Person,
    query: Result<Query<CircumstancesQuery>, QueryRejection>,
) -> Result<Json<ApplicableRequirements>, ApiError> {
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let items = state
        .staff
        .applicable_requirements(
            person.user,
            Circumstances {
                organizer_type: query.organizer_type,
                country: query.country.as_deref(),
                plan_reference: query.plan_reference.as_deref(),
                sells_tickets: query.sells_tickets,
            },
        )
        .await?;
    Ok(Json(ApplicableRequirements {
        items: items.into_iter().map(RequirementEntry::from).collect(),
    }))
}

/// Adds an organizer type, active, with a reason. 422 `NOT_VALID` or `ALREADY_EXISTS`
/// on `key`, `ALREADY_EXISTS` on `name`. Needs `platform.verification.approve` and a
/// confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/verification/organizer-types",
    request_body = NewOrganizerTypeBody,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn create_organizer_type(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<NewOrganizerTypeBody>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let id = state
        .staff
        .create_organizer_type(
            actor(person),
            NewOrganizerType {
                key: body.key.as_deref(),
                name: body.name.as_deref(),
                description: body.description.as_deref(),
                group: body.group.as_deref(),
            },
            body.reason.as_deref(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry::new(id))))
}

/// Changes a type's name, description or group, or retires or restores it, at once,
/// with a reason. Its key never changes. 422 `UNCHANGED` on `change`; 409
/// `STALE_VERSION` after another change. Needs `platform.verification.approve` and a
/// confirmed identity.
#[utoipa::path(
    put,
    path = "/api/v1/staff/verification/organizer-types/{id}",
    params(("id" = Uuid, Path)),
    request_body = OrganizerTypeChangeBody,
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
pub(super) async fn change_organizer_type(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<OrganizerTypeChangeBody>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .change_organizer_type(
            actor(person),
            id,
            body.version,
            OrganizerTypeChange {
                name: body.name.as_deref(),
                description: body.description.as_deref(),
                group: body.group.as_deref(),
                status: body.status.as_deref(),
            },
            body.reason.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Adds a requirement, active from now, with a reason. It never changes after this.
/// 422 `ALREADY_EXISTS` on `key`; `NOT_FOUND` on `organizerTypeId`, `country` or
/// `planReference`; `RETIRED` on `organizerTypeId`. Needs
/// `platform.verification.approve` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/verification/requirements",
    request_body = NewRequirementBody,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn add_requirement(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<NewRequirementBody>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let id = state
        .staff
        .add_requirement(
            actor(person),
            NewRequirement {
                key: body.key.as_deref(),
                name: body.name.as_deref(),
                description: body.description.as_deref(),
                evidence: body.evidence.as_deref(),
                organizer_type: body.organizer_type_id,
                country: body.country.as_deref(),
                plan_reference: body.plan_reference.as_deref(),
                applies_to: body.applies_to.as_deref(),
            },
            body.reason.as_deref(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry::new(id))))
}

/// Retires a requirement for good, with a reason: nobody new is asked for it. 422
/// `RETIRED` on `status` when it is already. Needs `platform.verification.approve` and
/// a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/verification/requirements/{id}/retire",
    params(("id" = Uuid, Path)),
    request_body = RequirementRetirement,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn retire_requirement(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<RequirementRetirement>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .retire_requirement(actor(person), id, body.reason.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What was done to one organizer type or requirement, newest first. Needs
/// `platform.verification.review`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/verification/history/{id}",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn verification_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .verification_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CaseEntry {
    id: Uuid,
    /// Shown as V-12.
    #[schema(example = 12)]
    number: i64,
    tenant_id: Uuid,
    #[schema(example = "Sample Events")]
    tenant_name: String,
    #[schema(example = "active")]
    tenant_state: String,
    organizer_type_id: Uuid,
    #[schema(example = "Registered company")]
    organizer_type_name: String,
    #[schema(example = "UG")]
    country: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "growth")]
    plan_reference: Option<String>,
    sells_tickets: bool,
    /// `not_required`, `not_submitted`, `pending_review`, `under_review`,
    /// `information_required`, `verified`, `rejected` or `expired`.
    #[schema(example = "pending_review")]
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    assigned_to: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Sample Name")]
    assigned_name: Option<String>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        with = "time::serde::rfc3339::option"
    )]
    submitted_at: Option<OffsetDateTime>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        with = "time::serde::rfc3339::option"
    )]
    decided_at: Option<OffsetDateTime>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        with = "time::serde::rfc3339::option"
    )]
    expires_at: Option<OffsetDateTime>,
    version: i32,
    #[serde(with = "time::serde::rfc3339")]
    opened_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<CaseRow> for CaseEntry {
    fn from(row: CaseRow) -> Self {
        Self {
            id: row.id,
            number: row.number,
            tenant_id: row.tenant_id,
            tenant_name: row.tenant_name,
            tenant_state: row.tenant_status,
            organizer_type_id: row.organizer_type_id,
            organizer_type_name: row.organizer_type_name,
            country: row.country,
            plan_reference: row.plan_reference,
            sells_tickets: row.sells_tickets,
            status: row.status,
            assigned_to: row.assigned_to,
            assigned_name: row.assigned_name,
            submitted_at: row.submitted_at,
            decided_at: row.decided_at,
            expires_at: row.expires_at,
            version: row.version,
            opened_at: row.opened_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct Cases {
    items: Vec<CaseEntry>,
    /// Of all pages.
    total: i64,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CaseStepEntry {
    id: Uuid,
    /// `opened`, `received`, `assigned`, `review_started`, `information_requested`,
    /// `verified` or `rejected`.
    #[schema(example = "received")]
    action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    from_status: Option<String>,
    to_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    assigned_to: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    assigned_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    /// What was received or checked, as the reviewer wrote it.
    #[serde(skip_serializing_if = "Option::is_none")]
    evidence: Option<String>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        with = "time::serde::rfc3339::option"
    )]
    expires_at: Option<OffsetDateTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Sample Name")]
    by: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    at: OffsetDateTime,
}

impl From<CaseStep> for CaseStepEntry {
    fn from(step: CaseStep) -> Self {
        Self {
            id: step.id,
            action: step.action,
            from_status: step.from_status,
            to_status: step.to_status,
            assigned_to: step.assigned_to,
            assigned_name: step.assigned_name,
            reason: step.reason,
            evidence: step.evidence,
            expires_at: step.expires_at,
            by: step.taken_by_name,
            at: step.taken_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct CaseBody {
    case: CaseEntry,
    /// What the case asks for: the requirements that applied when it was opened.
    requirements: Vec<RequirementEntry>,
    /// Oldest first.
    steps: Vec<CaseStepEntry>,
    /// The steps the reader may take now.
    allowed: Vec<&'static str>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct ReviewerEntry {
    id: Uuid,
    #[schema(example = "Sample Name")]
    name: String,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Reviewers {
    items: Vec<ReviewerEntry>,
}

impl ReviewerEntry {
    pub(super) fn new(id: Uuid, name: String) -> Self {
        Self { id, name }
    }
}

impl Reviewers {
    pub(super) fn new(items: Vec<ReviewerEntry>) -> Self {
        Self { items }
    }
}

#[derive(Deserialize, IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct CasesQuery {
    /// One of the statuses, `expired` included; absent for all.
    status: Option<String>,
    /// `me` or `nobody`; absent for anyone.
    assigned: Option<String>,
    /// From 1.
    page: Option<u32>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NewCaseBody {
    tenant_id: Option<Uuid>,
    organizer_type_id: Option<Uuid>,
    /// A country in the market register.
    #[schema(example = "UG")]
    country: Option<String>,
    /// A plan's reference; absent before one is chosen.
    #[schema(example = "growth")]
    plan_reference: Option<String>,
    #[serde(default)]
    sells_tickets: bool,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CaseStepBody {
    version: i32,
    /// `received`, `assigned`, `review_started`, `information_requested`, `verified` or
    /// `rejected`.
    #[schema(example = "received")]
    step: Option<String>,
    /// For `assigned`: a reviewer, or absent to take the reviewer off.
    assignee_id: Option<Uuid>,
    /// Needed to ask for information, verify and reject.
    reason: Option<String>,
    /// Up to 2000 characters: what was received and how, or what was checked. Needed to
    /// record what was received and to verify. Never a document, secret or payment
    /// detail.
    evidence: Option<String>,
    /// For `verified`: when it stops counting, at most five years ahead; absent for no
    /// expiry.
    #[serde(default, with = "time::serde::rfc3339::option")]
    expires_at: Option<OffsetDateTime>,
}

/// The queue of cases, newest first, 50 a page. 422 `NOT_VALID` on `status` or
/// `assigned`. Needs `platform.verification.review`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/verification/cases",
    params(CasesQuery),
    responses(
        (status = 200, body = Cases),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn verification_cases(
    State(state): State<AppState>,
    Person(person): Person,
    query: Result<Query<CasesQuery>, QueryRejection>,
) -> Result<Json<Cases>, ApiError> {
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
        .verification_cases(
            person.user,
            CaseQuery {
                status: query.status.as_deref(),
                assigned,
                page: query.page.unwrap_or(1),
            },
        )
        .await?;
    Ok(Json(Cases {
        items: page.items.into_iter().map(CaseEntry::from).collect(),
        total: page.total,
    }))
}

/// Opens a case for a workspace, with a reason. What applies is decided now and kept;
/// a case with nothing to ask is not required. 422 `NOT_FOUND`, `CLOSED` or `CASE_OPEN`
/// on `tenantId`; `NOT_FOUND` or `RETIRED` on `organizerTypeId`; `NOT_FOUND` on
/// `country` or `planReference`. Needs `platform.verification.review` and a confirmed
/// identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/verification/cases",
    request_body = NewCaseBody,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn open_verification_case(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<NewCaseBody>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let id = state
        .staff
        .open_verification_case(
            actor(person),
            NewCase {
                tenant: body.tenant_id,
                organizer_type: body.organizer_type_id,
                country: body.country.as_deref(),
                plan_reference: body.plan_reference.as_deref(),
                sells_tickets: body.sells_tickets,
            },
            body.reason.as_deref(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry::new(id))))
}

/// One case with what it asks for, its history and the steps the reader may take.
/// Needs `platform.verification.review`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/verification/cases/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = CaseBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn verification_case(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<CaseBody>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let profile = state.staff.verification_case(person.user, id).await?;
    Ok(Json(CaseBody {
        case: profile.case.into(),
        requirements: profile
            .requirements
            .into_iter()
            .map(RequirementEntry::from)
            .collect(),
        steps: profile.steps.into_iter().map(CaseStepEntry::from).collect(),
        allowed: profile.allowed,
    }))
}

/// Takes one step on a case. 422 `NOT_ALLOWED` on `step` when the case's status does
/// not allow it; `REQUIRED` on `reason` or `evidence` where the step needs one;
/// `NOT_A_REVIEWER` or `UNCHANGED` on `assigneeId`; `NOT_VALID` on `expiresAt`. 409
/// `STALE_VERSION` after another change. Verifying and rejecting need
/// `platform.verification.approve`; every step needs `platform.verification.review`
/// and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/verification/cases/{id}/steps",
    params(("id" = Uuid, Path)),
    request_body = CaseStepBody,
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
pub(super) async fn step_verification_case(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<CaseStepBody>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .step_verification_case(
            actor(person),
            id,
            CaseStepInput {
                version: body.version,
                step: body.step.as_deref(),
                assignee: body.assignee_id,
                reason: body.reason.as_deref(),
                evidence: body.evidence.as_deref(),
                expires_at: body.expires_at,
            },
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Staff who may review cases now, by name. Needs `platform.verification.review`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/verification/reviewers",
    responses(
        (status = 200, body = Reviewers),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn verification_reviewers(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Reviewers>, ApiError> {
    let items = state.staff.verification_reviewers(person.user).await?;
    Ok(Json(Reviewers {
        items: items
            .into_iter()
            .map(|reviewer| ReviewerEntry {
                id: reviewer.id,
                name: reviewer.name,
            })
            .collect(),
    }))
}
