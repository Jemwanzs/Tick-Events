//! Which plan each workspace is on, and what it includes, in the console (P04-M5 part
//! 2, D-305). Everything needs `platform.subscriptions.manage`; changes need a
//! confirmed identity and a reason. Nothing here charges, renews or collects anything
//! before billing exists (P12). Everyone else gets the answer of an address that does
//! not exist.

use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use tickevents_accounts::SignedIn;
use tickevents_entitlements::{Allowance, Entitlements, Kind, Limit, Switch, catalogue};
use tickevents_staff::{
    Assignment, InForce, Offer, SubscriptionChange, SubscriptionEntry, SubscriptionRow,
    WorkspacePlan,
};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AppState,
    caller::{Input, Person},
    platform_markets::MadeEntry,
    staff::{actor, id_in, readable},
};
use crate::error::{ApiError, Problem};

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct InForceBody {
    id: Uuid,
    #[schema(example = "growth")]
    reference: String,
    #[schema(example = 2)]
    version: i32,
    #[schema(example = "Growth")]
    plan_name: String,
    /// `trial`, `active` or `cancelled` until billing exists.
    #[schema(example = "trial")]
    status: String,
    #[serde(with = "time::serde::rfc3339")]
    starts_at: OffsetDateTime,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    trial_ends_at: Option<OffsetDateTime>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    ends_at: Option<OffsetDateTime>,
}

impl From<InForce> for InForceBody {
    fn from(row: InForce) -> Self {
        Self {
            id: row.id,
            reference: row.reference,
            version: row.version,
            plan_name: row.plan_name,
            status: row.status,
            starts_at: row.starts_at,
            trial_ends_at: row.trial_ends_at,
            ends_at: row.ends_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SubscriptionRegisterEntry {
    tenant_id: Uuid,
    #[schema(example = "Sample Events")]
    tenant_name: String,
    #[schema(example = "active")]
    tenant_state: String,
    /// Absent: no plan, and nothing limited.
    #[serde(skip_serializing_if = "Option::is_none")]
    in_force: Option<InForceBody>,
    /// Whether a change of plan starts later.
    scheduled: bool,
}

impl From<SubscriptionRow> for SubscriptionRegisterEntry {
    fn from(row: SubscriptionRow) -> Self {
        Self {
            tenant_id: row.tenant_id,
            tenant_name: row.tenant_name,
            tenant_state: row.tenant_state,
            in_force: row.in_force.map(InForceBody::from),
            scheduled: row.scheduled,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct Subscriptions {
    items: Vec<SubscriptionRegisterEntry>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SubscriptionBody {
    id: Uuid,
    plan_id: Uuid,
    plan_version_id: Uuid,
    #[schema(example = "growth")]
    reference: String,
    #[schema(example = 2)]
    version_number: i32,
    #[schema(example = "Growth")]
    plan_name: String,
    #[schema(example = "monthly")]
    billing: String,
    /// One of the version's prices; absent for contract terms.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "UGX")]
    currency: Option<String>,
    #[schema(example = "active")]
    status: String,
    #[serde(with = "time::serde::rfc3339")]
    starts_at: OffsetDateTime,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    trial_ends_at: Option<OffsetDateTime>,
    /// Recorded only: nothing renews before billing exists.
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    renews_at: Option<OffsetDateTime>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    ends_at: Option<OffsetDateTime>,
    /// The subscription it took over from.
    #[serde(skip_serializing_if = "Option::is_none")]
    replaces: Option<Uuid>,
    /// Send it back with a change. Another change since gives 409 `STALE_VERSION`.
    version: i32,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
}

impl From<SubscriptionEntry> for SubscriptionBody {
    fn from(entry: SubscriptionEntry) -> Self {
        Self {
            id: entry.id,
            plan_id: entry.plan_id,
            plan_version_id: entry.plan_version_id,
            reference: entry.reference,
            version_number: entry.version_number,
            plan_name: entry.plan_name,
            billing: entry.billing,
            currency: entry.currency,
            status: entry.status,
            starts_at: entry.starts_at,
            trial_ends_at: entry.trial_ends_at,
            renews_at: entry.renews_at,
            ends_at: entry.ends_at,
            replaces: entry.replaces,
            version: entry.version,
            created_at: entry.created_at,
        }
    }
}

/// What one key gives the workspace now.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct EntitlementAnswer {
    #[schema(example = "active_events")]
    key: &'static str,
    /// `limit` or `switch`.
    #[schema(example = "limit")]
    kind: &'static str,
    included: bool,
    /// A limit's largest number; absent means no limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = 5)]
    quantity: Option<i32>,
}

/// The entitlement service's answer for the workspace now.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct EntitlementsBody {
    /// The subscription it comes from. Absent: no plan is in force, and nothing is
    /// limited.
    #[serde(skip_serializing_if = "Option::is_none")]
    subscription_id: Option<Uuid>,
    /// A trial past its end that nobody has decided on. It stays in force.
    trial_ended: bool,
    /// Every key plans may list, in their order.
    items: Vec<EntitlementAnswer>,
}

fn answers(entitlements: &Entitlements, at: OffsetDateTime) -> EntitlementsBody {
    let items = catalogue()
        .map(|(key, kind)| {
            let (included, quantity) = match kind {
                Kind::Switch => {
                    let switch = Switch::ALL.into_iter().find(|switch| switch.key() == key);
                    (
                        switch.is_some_and(|switch| entitlements.has(switch).is_allowed()),
                        None,
                    )
                }
                Kind::Limit => {
                    let limit = Limit::ALL.into_iter().find(|limit| limit.key() == key);
                    match limit.map(|limit| entitlements.allowance(limit)) {
                        Some(Allowance::Unlimited) => (true, None),
                        Some(Allowance::UpTo(quantity)) => (true, Some(quantity)),
                        Some(Allowance::None) | None => (false, None),
                    }
                }
            };
            EntitlementAnswer {
                key,
                kind: kind.key(),
                included,
                quantity,
            }
        })
        .collect();
    EntitlementsBody {
        subscription_id: entitlements.subscription().map(|found| found.id),
        trial_ended: entitlements
            .subscription()
            .is_some_and(|found| found.trial_ended(at)),
        items,
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct OfferBody {
    plan_id: Uuid,
    version_id: Uuid,
    #[schema(example = "growth")]
    reference: String,
    #[schema(example = 2)]
    number: i32,
    #[schema(example = "Growth")]
    name: String,
    #[schema(example = "monthly")]
    billing: String,
    #[schema(example = 14)]
    trial_days: i32,
    /// The currencies it has a price in; none for contract terms.
    currencies: Vec<String>,
}

impl From<Offer> for OfferBody {
    fn from(offer: Offer) -> Self {
        Self {
            plan_id: offer.plan_id,
            version_id: offer.version_id,
            reference: offer.reference,
            number: offer.number,
            name: offer.name,
            billing: offer.billing,
            trial_days: offer.trial_days,
            currencies: offer.currencies,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct WorkspacePlanBody {
    tenant_id: Uuid,
    #[schema(example = "Sample Events")]
    tenant_name: String,
    #[schema(example = "active")]
    tenant_state: String,
    /// Newest start first, ended ones included.
    subscriptions: Vec<SubscriptionBody>,
    entitlements: EntitlementsBody,
    /// Published versions it may be put on.
    offers: Vec<OfferBody>,
    /// The moment the answer is for.
    #[serde(with = "time::serde::rfc3339")]
    at: OffsetDateTime,
}

impl From<WorkspacePlan> for WorkspacePlanBody {
    fn from(plan: WorkspacePlan) -> Self {
        Self {
            tenant_id: plan.tenant_id,
            tenant_name: plan.tenant_name,
            tenant_state: plan.tenant_state,
            subscriptions: plan
                .subscriptions
                .into_iter()
                .map(SubscriptionBody::from)
                .collect(),
            entitlements: answers(&plan.entitlements, plan.at),
            offers: plan.offers.into_iter().map(OfferBody::from).collect(),
            at: plan.at,
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NewSubscription {
    /// A published version, from `offers`.
    plan_version_id: Option<Uuid>,
    /// One of the version's currencies; none for contract terms.
    #[schema(example = "UGX")]
    currency: Option<String>,
    /// Absent: now. At most a year ahead.
    #[serde(default, with = "time::serde::rfc3339::option")]
    starts_at: Option<OffsetDateTime>,
    /// Recorded only: nothing renews before billing exists.
    #[serde(default, with = "time::serde::rfc3339::option")]
    renews_at: Option<OffsetDateTime>,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct TrialExtension {
    version: i32,
    /// 1 to 90; a trial lasts 365 days at most.
    #[schema(example = 14)]
    days: i32,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct TrialEnd {
    version: i32,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Cancellation {
    version: i32,
    /// Absent: now. Not later than it ends anyway.
    #[serde(default, with = "time::serde::rfc3339::option")]
    ends_at: Option<OffsetDateTime>,
    reason: Option<String>,
}

/// A workspace and one of its subscriptions from the address.
async fn ids_in(
    state: &AppState,
    person: SignedIn,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<(Uuid, Uuid), ApiError> {
    let ids = path.map(|Path(ids)| ids).map_err(|_| ApiError::NotFound);
    readable(state, person, ids).await
}

/// Every workspace with the plan in force now. Needs `platform.subscriptions.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/subscriptions",
    responses(
        (status = 200, body = Subscriptions),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn subscriptions(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Subscriptions>, ApiError> {
    let items = state.staff.subscriptions(person.user).await?;
    Ok(Json(Subscriptions {
        items: items
            .into_iter()
            .map(SubscriptionRegisterEntry::from)
            .collect(),
    }))
}

/// One workspace's subscriptions, what its plan includes now as the entitlement
/// service answers it, and the published versions it may be put on. Needs
/// `platform.subscriptions.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/subscriptions/{tenant}",
    params(("tenant" = Uuid, Path)),
    responses(
        (status = 200, body = WorkspacePlanBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn workspace_plan(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<WorkspacePlanBody>, ApiError> {
    let tenant = id_in(&state, person, path).await?;
    Ok(Json(
        state
            .staff
            .workspace_plan(person.user, tenant)
            .await?
            .into(),
    ))
}

/// Puts a workspace on a published plan version, now or from a later moment, with a
/// reason; what is in force then ends at that moment. 422 `NOT_PUBLISHED` on
/// `planVersionId`, `NOT_PRICED` on `currency`, `EXISTS` on `scheduled` while a change
/// starts later, `CLOSED` on `workspace`. Nothing is charged. Needs
/// `platform.subscriptions.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/subscriptions/{tenant}",
    params(("tenant" = Uuid, Path)),
    request_body = NewSubscription,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn assign_plan(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<NewSubscription>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let tenant = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let id = state
        .staff
        .assign_plan(
            actor(person),
            tenant,
            Assignment {
                plan_version_id: body.plan_version_id,
                currency: body.currency.as_deref(),
                starts_at: body.starts_at,
                renews_at: body.renews_at,
                reason: body.reason.as_deref(),
            },
        )
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry::new(id))))
}

async fn change(
    state: &AppState,
    person: SignedIn,
    (tenant, subscription): (Uuid, Uuid),
    version: i32,
    change: SubscriptionChange,
    reason: Option<&str>,
) -> Result<StatusCode, ApiError> {
    state
        .staff
        .change_subscription(actor(person), tenant, subscription, version, change, reason)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Adds 1 to 90 days to a trial, with a reason. 422 `TOO_LONG` on `days` past 365
/// days in all, `NOT_VALID` on `state` for one that is not a trial in force or to
/// come. Needs `platform.subscriptions.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/subscriptions/{tenant}/{id}/extend-trial",
    params(("tenant" = Uuid, Path), ("id" = Uuid, Path)),
    request_body = TrialExtension,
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
pub(super) async fn extend_trial(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<TrialExtension>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let ids = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let days = body.days;
    change(
        &state,
        person,
        ids,
        body.version,
        SubscriptionChange::ExtendTrial { days },
        body.reason.as_deref(),
    )
    .await
}

/// Makes a trial that has started active from now, with a reason. Nothing is
/// charged. Needs `platform.subscriptions.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/subscriptions/{tenant}/{id}/end-trial",
    params(("tenant" = Uuid, Path), ("id" = Uuid, Path)),
    request_body = TrialEnd,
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
pub(super) async fn end_trial(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<TrialEnd>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let ids = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    change(
        &state,
        person,
        ids,
        body.version,
        SubscriptionChange::EndTrial,
        body.reason.as_deref(),
    )
    .await
}

/// Cancels a subscription now or at a later moment, with a reason. One that has not
/// started never starts, and the one before it keeps its end as it was. 422
/// `AFTER_END` on `endsAt` later than it ends anyway. Needs
/// `platform.subscriptions.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/subscriptions/{tenant}/{id}/cancel",
    params(("tenant" = Uuid, Path), ("id" = Uuid, Path)),
    request_body = Cancellation,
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
pub(super) async fn cancel_subscription(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<Cancellation>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let ids = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    change(
        &state,
        person,
        ids,
        body.version,
        SubscriptionChange::Cancel {
            ends_at: body.ends_at,
        },
        body.reason.as_deref(),
    )
    .await
}
