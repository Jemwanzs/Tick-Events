//! Discounts and commercial overrides in the console (P04-M5 part 4b, P005 §19, D-324).
//! Reading needs `platform.discounts.request` or `platform.discounts.approve`. Asking
//! for a discount and ending one need `platform.discounts.request`, a confirmed
//! identity and a reason. Every discount waits for a second person, who approves it
//! with `platform.discounts.approve` and `platform.approvals.review` in the approval
//! engine. Its terms never change. Nothing charges anyone. Everyone else gets the
//! answer of an address that does not exist.

use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use tickevents_staff::{DiscountRow, NewDiscount};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AppState,
    caller::{Input, Person},
    staff::{PlatformAuditQuery, PlatformRecords, actor, id_in, page_of, readable},
};
use crate::error::{ApiError, Problem};

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct DiscountEntry {
    id: Uuid,
    #[schema(example = "LAUNCH-2027")]
    reference: String,
    #[schema(example = "Launch offer for the first organizers")]
    description: String,
    /// `subscription` or `ticket_fee`.
    #[schema(example = "subscription")]
    applies: String,
    /// A percentage of what is left, in basis points: 1000 is 10%.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = 1000)]
    basis_points: Option<i32>,
    /// A fixed amount in minor units of `currency`.
    #[serde(skip_serializing_if = "Option::is_none")]
    amount: Option<i64>,
    /// Required with an amount; with a percentage, only prices in it are reduced.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "GHS")]
    currency: Option<String>,
    /// Higher comes first; ties go by reference.
    priority: i32,
    /// Taken together with others only if they all stack.
    stacks: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "growth")]
    plan_reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "GH")]
    country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tenant_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Sample Events")]
    tenant_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "active")]
    tenant_state: Option<String>,
    /// In force from the later of this and its approval.
    #[serde(with = "time::serde::rfc3339")]
    starts_at: OffsetDateTime,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "time::serde::rfc3339::option"
    )]
    ends_at: Option<OffsetDateTime>,
    /// Recorded for the modules that apply discounts to orders and invoices.
    #[serde(skip_serializing_if = "Option::is_none")]
    uses_limit: Option<i32>,
    reason: String,
    /// `pending`, `not_approved`, `scheduled`, `in_force`, `expired` or `ended`.
    #[schema(example = "in_force")]
    state: String,
    /// The latest request to approve it.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "time::serde::rfc3339::option"
    )]
    approved_at: Option<OffsetDateTime>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "time::serde::rfc3339::option"
    )]
    ended_at: Option<OffsetDateTime>,
    version: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Sample Name")]
    created_by: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<DiscountRow> for DiscountEntry {
    fn from(row: DiscountRow) -> Self {
        Self {
            id: row.id,
            reference: row.reference,
            description: row.description,
            applies: row.applies,
            basis_points: row.basis_points,
            amount: row.amount,
            currency: row.currency,
            priority: row.priority,
            stacks: row.stacks,
            plan_reference: row.plan_reference,
            country: row.country,
            tenant_id: row.tenant_id,
            tenant_name: row.tenant_name,
            tenant_state: row.tenant_status,
            starts_at: row.starts_at,
            ends_at: row.ends_at,
            uses_limit: row.uses_limit,
            reason: row.reason,
            state: row.state,
            request_id: row.request_id,
            approved_at: row.approved_at,
            ended_at: row.ended_at,
            version: row.version,
            created_by: row.created_by,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct Discounts {
    items: Vec<DiscountEntry>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NewDiscountBody {
    /// Uppercase letters, digits and hyphens, 2 to 40. Never reused.
    #[schema(example = "LAUNCH-2027")]
    reference: Option<String>,
    /// Up to 500 characters.
    description: Option<String>,
    /// `subscription` or `ticket_fee`.
    #[schema(example = "subscription")]
    applies: Option<String>,
    /// `percent` (basis points, 1 to 10 000) or `amount` (minor units of `currency`).
    #[schema(example = "percent")]
    kind: Option<String>,
    #[schema(example = 1000)]
    value: Option<i64>,
    /// ISO 4217. Required with `amount`.
    #[schema(example = "GHS")]
    currency: Option<String>,
    /// 0 to 1000; absent is 0.
    priority: Option<i32>,
    #[serde(default)]
    stacks: bool,
    /// A plan's reference. May be combined with a workspace or a country.
    #[schema(example = "growth")]
    plan_reference: Option<String>,
    /// A country in the market register. Not with `tenantId`.
    #[schema(example = "GH")]
    country: Option<String>,
    tenant_id: Option<Uuid>,
    /// Absent: now. At most a year ahead.
    #[serde(default, with = "time::serde::rfc3339::option")]
    starts_at: Option<OffsetDateTime>,
    /// Absent: no end.
    #[serde(default, with = "time::serde::rfc3339::option")]
    ends_at: Option<OffsetDateTime>,
    /// 1 to 1 000 000; absent: no limit.
    uses_limit: Option<i32>,
    reason: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct RequestedDiscount {
    id: Uuid,
    /// The request a second person approves.
    request_id: Uuid,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct DiscountEnding {
    version: i32,
    reason: Option<String>,
}

/// Every discount, newest first. Needs `platform.discounts.request` or
/// `platform.discounts.approve`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/discounts",
    responses(
        (status = 200, body = Discounts),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn discounts(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Discounts>, ApiError> {
    let items = state.staff.discounts(person.user).await?;
    Ok(Json(Discounts {
        items: items.into_iter().map(DiscountEntry::from).collect(),
    }))
}

/// Adds a discount, pending, and asks a second person to approve it, with a reason.
/// Its terms never change afterwards. 422 `ALREADY_EXISTS` or `NOT_VALID` on
/// `reference`, `NOT_VALID` on `value` (a percentage above 100% or an amount of
/// nothing), `REQUIRED` on `currency` with an amount, `REQUIRED` or `NOT_VALID` on
/// `target` (nobody named, or a country and a workspace), `NOT_FOUND` on
/// `planReference`, `country` or `tenantId`, `CLOSED` on `tenantId`, `ABOVE_PRICE` on
/// `value` for more than the plan's published price, `IN_PAST` or `TOO_FAR` on
/// `startsAt`, `BEFORE_START` on `endsAt`. Needs `platform.discounts.request` and a
/// confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/discounts",
    request_body = NewDiscountBody,
    responses(
        (status = 201, body = RequestedDiscount),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn request_discount(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<NewDiscountBody>, ApiError>,
) -> Result<(StatusCode, Json<RequestedDiscount>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let (id, request_id) = state
        .staff
        .request_discount(
            actor(person),
            NewDiscount {
                reference: body.reference.as_deref(),
                description: body.description.as_deref(),
                applies: body.applies.as_deref(),
                kind: body.kind.as_deref(),
                value: body.value,
                currency: body.currency.as_deref(),
                priority: body.priority,
                stacks: body.stacks,
                plan_reference: body.plan_reference.as_deref(),
                country: body.country.as_deref(),
                tenant: body.tenant_id,
                starts_at: body.starts_at,
                ends_at: body.ends_at,
                uses_limit: body.uses_limit,
            },
            body.reason.as_deref(),
        )
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(RequestedDiscount { id, request_id }),
    ))
}

/// One discount. Needs `platform.discounts.request` or `platform.discounts.approve`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/discounts/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = DiscountEntry),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn discount(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<DiscountEntry>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(state.staff.discount(person.user, id).await?.into()))
}

/// Ends an approved discount now, or, before it starts, so that it never applies, with
/// a reason. 422 `NOT_APPROVED` or `EXPIRED` on `state`; 409 `STALE_VERSION` after
/// another change. Needs `platform.discounts.request` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/discounts/{id}/end",
    params(("id" = Uuid, Path)),
    request_body = DiscountEnding,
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
pub(super) async fn end_discount(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<DiscountEnding>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .end_discount(actor(person), id, body.version, body.reason.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What was done to a discount, newest first. Needs `platform.discounts.request` or
/// `platform.discounts.approve`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/discounts/{id}/history",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn discount_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .discount_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}
