//! Organizer types and verification requirements in the console (P04-M6 part 3a,
//! P005 §11, P006 §8, D-164, D-327). Reading needs `platform.verification.review`;
//! changes need `platform.verification.approve`, a confirmed identity and a reason, and
//! apply at once. A requirement never changes once added: it is retired and another
//! added. Platform verification is not provider KYC or KYB and never regulatory
//! approval. Everyone else gets the answer of an address that does not exist.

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
    Circumstances, NewOrganizerType, NewRequirement, OrganizerType, OrganizerTypeChange,
    Requirement,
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
