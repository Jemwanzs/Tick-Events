//! Plans with versions, prices and entitlements in the console (P04-M5 part 1, D-304).
//! Reading needs `platform.plans.read`; adding plans and editing drafts
//! `platform.plans.create`; publishing, which waits for a second person, and retiring
//! and archiving `platform.plans.publish`. A published version never changes. Nothing
//! here charges anyone. Everyone else gets the answer of an address that does not exist.

use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use tickevents_accounts::SignedIn;
use tickevents_core::pricing::Reduced;
use tickevents_staff::{
    BILLING, Entitlement, Outcome, PlanProfile, PlanRow, PlanVersion, Price, QuoteFor,
    QuoteRequest, Terms, VersionSummary, WhatIf,
};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AppState,
    caller::{Input, Person},
    platform_markets::MadeEntry,
    staff::{
        PlatformAuditQuery, PlatformRecords, StaffChangeOutcome, actor, id_in, page_of, readable,
    },
};
use crate::error::{ApiError, Problem};

/// A price in one currency. Amounts are whole minor units of that currency: 250000
/// is 2,500.00 in a currency of two decimal places, and 2,500 in one of none.
#[derive(Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct PriceBody {
    /// ISO 4217, enabled in the currency register to publish.
    #[schema(example = "GHS")]
    currency: String,
    /// For each billing period, or each event; 0 when free.
    #[schema(example = 25000)]
    base_amount: i64,
    /// The platform's fee on each ticket sold, in basis points: 250 is 2.5%.
    #[schema(example = 250)]
    fee_basis_points: i32,
    /// A fixed platform fee on each ticket sold, in minor units.
    #[schema(example = 0)]
    ticket_fee_amount: i64,
}

/// Whether a version includes something. Keys that are missing are not included.
#[derive(Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct EntitlementBody {
    /// One of `catalogue.entitlements`.
    #[schema(example = "active_events")]
    key: String,
    included: bool,
    /// For a limit: its largest number, or none for no limit. Never for a switch.
    #[schema(example = 5)]
    quantity: Option<i32>,
}

/// Everything a version says.
#[derive(Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct TermsBody {
    #[schema(example = "Growth")]
    name: String,
    description: Option<String>,
    /// One of `catalogue.billing`.
    #[schema(example = "monthly")]
    billing: String,
    /// 0 to 365.
    #[schema(example = 14)]
    trial_days: i32,
    /// 0 to 90.
    #[schema(example = 7)]
    grace_days: i32,
    /// ISO 3166-1 alpha-2 codes where it may be offered. At least one to publish.
    #[schema(example = json!(["GH", "NG"]))]
    markets: Vec<String>,
    note: Option<String>,
    /// One per currency. None for `contract`; at least one otherwise to publish.
    prices: Vec<PriceBody>,
    entitlements: Vec<EntitlementBody>,
}

impl From<TermsBody> for Terms {
    fn from(body: TermsBody) -> Self {
        Self {
            name: body.name,
            description: body.description,
            billing: body.billing,
            trial_days: body.trial_days,
            grace_days: body.grace_days,
            markets: body.markets,
            note: body.note,
            prices: body
                .prices
                .into_iter()
                .map(|price| Price {
                    currency: price.currency,
                    base_amount: price.base_amount,
                    fee_basis_points: price.fee_basis_points,
                    ticket_fee_amount: price.ticket_fee_amount,
                })
                .collect(),
            entitlements: body
                .entitlements
                .into_iter()
                .map(|entitlement| Entitlement {
                    key: entitlement.key,
                    included: entitlement.included,
                    quantity: entitlement.quantity,
                })
                .collect(),
        }
    }
}

impl From<Terms> for TermsBody {
    fn from(terms: Terms) -> Self {
        Self {
            name: terms.name,
            description: terms.description,
            billing: terms.billing,
            trial_days: terms.trial_days,
            grace_days: terms.grace_days,
            markets: terms.markets,
            note: terms.note,
            prices: terms
                .prices
                .into_iter()
                .map(|price| PriceBody {
                    currency: price.currency,
                    base_amount: price.base_amount,
                    fee_basis_points: price.fee_basis_points,
                    ticket_fee_amount: price.ticket_fee_amount,
                })
                .collect(),
            entitlements: terms
                .entitlements
                .into_iter()
                .map(|entitlement| EntitlementBody {
                    key: entitlement.key,
                    included: entitlement.included,
                    quantity: entitlement.quantity,
                })
                .collect(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct EntitlementKey {
    #[schema(example = "active_events")]
    key: &'static str,
    /// `limit`, which counts, or `switch`.
    #[schema(example = "limit")]
    kind: &'static str,
}

/// What terms may say.
#[derive(Serialize, ToSchema)]
pub(super) struct PlanCatalogue {
    #[schema(example = json!(["free", "monthly", "quarterly", "annual", "per_event", "contract"]))]
    billing: [&'static str; 6],
    entitlements: Vec<EntitlementKey>,
}

fn catalogue() -> PlanCatalogue {
    PlanCatalogue {
        billing: BILLING,
        entitlements: tickevents_staff::entitlements()
            .map(|(key, kind)| EntitlementKey {
                key,
                kind: kind.key(),
            })
            .collect(),
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct VersionEntry {
    id: Uuid,
    #[schema(example = 2)]
    number: i32,
    /// `draft`, `published`, `retired` or `archived`.
    #[schema(example = "published")]
    state: String,
    #[schema(example = "Growth")]
    name: String,
    #[schema(example = "monthly")]
    billing: String,
    /// When its terms began to apply: the moment it was published.
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    effective_from: Option<OffsetDateTime>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    retired_at: Option<OffsetDateTime>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    archived_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<VersionSummary> for VersionEntry {
    fn from(summary: VersionSummary) -> Self {
        Self {
            id: summary.id,
            number: summary.number,
            state: summary.state,
            name: summary.name,
            billing: summary.billing,
            effective_from: summary.effective_from,
            retired_at: summary.retired_at,
            archived_at: summary.archived_at,
            updated_at: summary.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PlanEntry {
    id: Uuid,
    #[schema(example = "growth")]
    reference: String,
    /// The name of its newest version.
    #[schema(example = "Growth")]
    name: String,
    /// The version that applies now. Without one the plan is offered to nobody.
    #[serde(skip_serializing_if = "Option::is_none")]
    published: Option<VersionEntry>,
    /// The number of its draft.
    #[serde(skip_serializing_if = "Option::is_none")]
    draft: Option<i32>,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
}

impl From<PlanRow> for PlanEntry {
    fn from(row: PlanRow) -> Self {
        Self {
            id: row.id,
            reference: row.reference,
            name: row.name,
            published: row.published.map(VersionEntry::from),
            draft: row.draft,
            created_at: row.created_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct Plans {
    items: Vec<PlanEntry>,
    catalogue: PlanCatalogue,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PlanProfileBody {
    plan: PlanEntry,
    /// Newest first.
    versions: Vec<VersionEntry>,
    /// The open request to publish its draft.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

impl From<PlanProfile> for PlanProfileBody {
    fn from(profile: PlanProfile) -> Self {
        Self {
            plan: profile.plan.into(),
            versions: profile
                .versions
                .into_iter()
                .map(VersionEntry::from)
                .collect(),
            request_id: profile.request_id,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PlanVersionBody {
    id: Uuid,
    plan_id: Uuid,
    #[schema(example = "growth")]
    reference: String,
    #[schema(example = 2)]
    number: i32,
    /// `draft`, `published`, `retired` or `archived`. Only a draft changes.
    #[schema(example = "draft")]
    state: String,
    terms: TermsBody,
    /// Send it back with a change or a request to publish. Another change since gives
    /// 409 `STALE_VERSION`.
    revision: i32,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    effective_from: Option<OffsetDateTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    published_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    retired_by: Option<String>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    retired_at: Option<OffsetDateTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    archived_by: Option<String>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    archived_at: Option<OffsetDateTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    updated_by: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
    /// The open request to publish this draft. It cannot be edited meanwhile.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
    catalogue: PlanCatalogue,
}

impl From<PlanVersion> for PlanVersionBody {
    fn from(version: PlanVersion) -> Self {
        Self {
            id: version.id,
            plan_id: version.plan_id,
            reference: version.reference,
            number: version.number,
            state: version.state,
            terms: version.terms.into(),
            revision: version.revision,
            effective_from: version.effective_from,
            published_by: version.published_by,
            retired_by: version.retired_by,
            retired_at: version.retired_at,
            archived_by: version.archived_by,
            archived_at: version.archived_at,
            updated_by: version.updated_by,
            updated_at: version.updated_at,
            request_id: version.request_id,
            catalogue: catalogue(),
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewPlan {
    /// A lower-case letter, then letters, digits or hyphens, 2 to 40. Never changes.
    #[schema(example = "growth")]
    reference: Option<String>,
    terms: TermsBody,
    /// Kept in the platform history.
    reason: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MadePlan {
    id: Uuid,
    /// Its first version, a draft.
    version_id: Uuid,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DraftChange {
    revision: i32,
    terms: TermsBody,
    /// Optional for a draft, which nobody is offered.
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewDraft {
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Publication {
    revision: i32,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct VersionMove {
    reason: Option<String>,
}

/// A plan and one of its versions from the address.
async fn ids_in(
    state: &AppState,
    person: SignedIn,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<(Uuid, Uuid), ApiError> {
    let ids = path.map(|Path(ids)| ids).map_err(|_| ApiError::NotFound);
    readable(state, person, ids).await
}

/// Every plan, with what its terms may say. Needs `platform.plans.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/plans",
    responses(
        (status = 200, body = Plans),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn plans(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Plans>, ApiError> {
    let items = state.staff.plans(person.user).await?;
    Ok(Json(Plans {
        items: items.into_iter().map(PlanEntry::from).collect(),
        catalogue: catalogue(),
    }))
}

/// Adds a plan with its first version as a draft, offered to nobody, with a reason.
/// 422 `ALREADY_EXISTS` on `reference` for one in use. Needs `platform.plans.create`
/// and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/plans",
    request_body = NewPlan,
    responses(
        (status = 201, body = MadePlan),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn create_plan(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<NewPlan>, ApiError>,
) -> Result<(StatusCode, Json<MadePlan>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let (id, version_id) = state
        .staff
        .create_plan(
            actor(person),
            body.reference.as_deref(),
            body.terms.into(),
            body.reason.as_deref(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(MadePlan { id, version_id })))
}

/// One plan, its versions newest first, and the request to publish its draft while
/// it is open. Needs `platform.plans.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/plans/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = PlanProfileBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn plan(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<PlanProfileBody>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(state.staff.plan(person.user, id).await?.into()))
}

/// Starts a draft copied from the newest version. 422 `EXISTS` on `draft` when there
/// is one. Needs `platform.plans.create` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/plans/{id}/versions",
    params(("id" = Uuid, Path)),
    request_body = NewDraft,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn start_draft(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<NewDraft>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let version = state
        .staff
        .start_draft(actor(person), id, body.reason.as_deref())
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry::new(version))))
}

/// One version with all its terms. Needs `platform.plans.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/plans/{id}/versions/{version}",
    params(("id" = Uuid, Path), ("version" = Uuid, Path)),
    responses(
        (status = 200, body = PlanVersionBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn plan_version(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<Json<PlanVersionBody>, ApiError> {
    let (plan, version) = ids_in(&state, person, path).await?;
    Ok(Json(
        state
            .staff
            .plan_version(person.user, plan, version)
            .await?
            .into(),
    ))
}

/// Saves a draft's terms as a whole. 422 `NOT_DRAFT` on `state` for any other version;
/// 409 `REQUEST_OPEN` while a request to publish it is open. Needs
/// `platform.plans.create` and a confirmed identity.
#[utoipa::path(
    put,
    path = "/api/v1/staff/plans/{id}/versions/{version}",
    params(("id" = Uuid, Path), ("version" = Uuid, Path)),
    request_body = DraftChange,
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
pub(super) async fn change_draft(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<DraftChange>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let (plan, version) = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .change_draft(
            actor(person),
            plan,
            version,
            body.revision,
            body.terms.into(),
            body.reason.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Asks a second person to publish a draft as it is now: answers `requested` with a
/// `requestId`. Carrying it out publishes it and retires the version before. 422 for
/// terms that cannot be published yet, such as `REQUIRED` on `markets`. Needs
/// `platform.plans.publish` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/plans/{id}/versions/{version}/publish",
    params(("id" = Uuid, Path), ("version" = Uuid, Path)),
    request_body = Publication,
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
pub(super) async fn publish_version(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<Publication>, ApiError>,
) -> Result<Json<StaffChangeOutcome>, ApiError> {
    let (plan, version) = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let request = state
        .staff
        .propose_publication(
            actor(person),
            plan,
            version,
            body.revision,
            body.reason.as_deref(),
        )
        .await?;
    Ok(Json(Outcome::Requested(request).into()))
}

/// Stops offering a published version, at once, with a reason. Needs
/// `platform.plans.publish` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/plans/{id}/versions/{version}/retire",
    params(("id" = Uuid, Path), ("version" = Uuid, Path)),
    request_body = VersionMove,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn retire_version(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<VersionMove>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let (plan, version) = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .retire_version(actor(person), plan, version, body.reason.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Moves a retired version out of the ordinary list, at once, with a reason. Needs
/// `platform.plans.publish` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/plans/{id}/versions/{version}/archive",
    params(("id" = Uuid, Path), ("version" = Uuid, Path)),
    request_body = VersionMove,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn archive_version(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<VersionMove>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let (plan, version) = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .archive_version(actor(person), plan, version, body.reason.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What was done to a plan and its versions, newest first. Needs `platform.plans.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/plans/{id}/history",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn plan_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .plan_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}

/// A discount typed for a preview; nothing is kept.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WhatIfBody {
    #[schema(example = "launch")]
    reference: Option<String>,
    /// `subscription` or `ticket_fee`.
    #[schema(example = "subscription")]
    applies: Option<String>,
    /// `percent` (basis points, 1 to 10 000) or `amount` (minor units of the quote's
    /// currency).
    #[schema(example = "percent")]
    kind: Option<String>,
    #[schema(example = 1000)]
    value: Option<i64>,
    /// Higher comes first.
    #[serde(default)]
    priority: i32,
    /// Added to the ones before only if they all stack.
    #[serde(default)]
    stacks: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct QuoteBody {
    /// One the version is priced in.
    #[schema(example = "GHS")]
    currency: Option<String>,
    /// `half_up`, `half_even`, `down` or `up`. There is no default: the rule for fees is
    /// open (D-219).
    #[schema(example = "half_even")]
    rounding: Option<String>,
    /// One ticket's price in minor units, for the fee on it.
    #[schema(example = 150000)]
    ticket_price: Option<i64>,
    /// Up to five what-if discounts.
    #[serde(default)]
    discounts: Vec<WhatIfBody>,
    /// Also take the approved discounts in force now: those for the plan alone, and
    /// those for the workspace or country named (D-324). Needs the right to read the
    /// discount register.
    #[serde(default)]
    recorded: bool,
    /// The workspace recorded discounts are looked up for. Not with `country`.
    tenant_id: Option<Uuid>,
    /// The country recorded discounts are looked up for, ISO 3166-1 alpha-2.
    #[schema(example = "GH")]
    country: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct QuoteLine {
    #[schema(example = "launch")]
    reference: String,
    /// Taken off, in minor units.
    amount: i64,
}

/// `start − Σ lines = total`, exactly.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Reduction {
    start: i64,
    lines: Vec<QuoteLine>,
    /// Discounts that apply but do not stack with the ones taken.
    left_out: Vec<String>,
    total: i64,
}

impl From<Reduced> for Reduction {
    fn from(reduced: Reduced) -> Self {
        Self {
            start: reduced.start,
            lines: reduced
                .lines
                .into_iter()
                .map(|line| QuoteLine {
                    reference: line.reference,
                    amount: line.amount,
                })
                .collect(),
            left_out: reduced.left_out,
            total: reduced.total,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct TicketFeeBody {
    /// The organizer's sale, not SyncScore's revenue.
    price: i64,
    percentage_part: i64,
    fixed_part: i64,
    /// The Tick'Events fee on the ticket. Who pays it is open (D-209).
    fee: Reduction,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct QuoteAnswer {
    #[schema(example = "GHS")]
    currency: String,
    #[schema(example = "half_even")]
    rounding: String,
    /// One period of the subscription, or the version's base amount per event.
    subscription: Reduction,
    #[serde(skip_serializing_if = "Option::is_none")]
    ticket: Option<TicketFeeBody>,
    /// The references of recorded discounts that were considered, taken or left out.
    recorded: Vec<String>,
}

/// What a version's terms come to in one currency, with a rounding rule the caller
/// names and up to five what-if discounts: a preview that charges and keeps nothing
/// (D-323). 422 `REQUIRED` or `NOT_VALID` on `rounding`, `NOT_PRICED` on `currency`,
/// `BELOW_ZERO` on `discounts` when one would take an amount below zero,
/// `REFERENCE_REPEATED` when a what-if has the reference of a recorded discount. Needs
/// `platform.plans.read`, and `platform.discounts.request` or `.approve` with
/// `recorded`.
#[utoipa::path(
    post,
    path = "/api/v1/staff/plans/{id}/versions/{version}/quote",
    params(("id" = Uuid, Path), ("version" = Uuid, Path)),
    request_body = QuoteBody,
    responses(
        (status = 200, body = QuoteAnswer),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn quote_version(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<QuoteBody>, ApiError>,
) -> Result<Json<QuoteAnswer>, ApiError> {
    let (plan, version) = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let quote = state
        .staff
        .plan_quote(
            person.user,
            plan,
            version,
            QuoteRequest {
                currency: body.currency.as_deref(),
                rounding: body.rounding.as_deref(),
                ticket_price: body.ticket_price,
                what_ifs: body
                    .discounts
                    .iter()
                    .map(|one| WhatIf {
                        reference: one.reference.as_deref(),
                        applies: one.applies.as_deref(),
                        kind: one.kind.as_deref(),
                        value: one.value,
                        priority: one.priority,
                        stacks: one.stacks,
                    })
                    .collect(),
                recorded: body.recorded,
                whom: QuoteFor {
                    tenant: body.tenant_id,
                    country: body.country.as_deref(),
                },
            },
        )
        .await?;
    Ok(Json(QuoteAnswer {
        currency: quote.currency,
        rounding: quote.rounding.key().to_owned(),
        subscription: quote.subscription.into(),
        ticket: quote.ticket.map(|ticket| TicketFeeBody {
            price: ticket.price,
            percentage_part: ticket.percentage_part,
            fixed_part: ticket.fixed_part,
            fee: ticket.fee.into(),
        }),
        recorded: quote.recorded,
    }))
}
