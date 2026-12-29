//! Feature flags in the console (P04-M5 part 3, P005 §17, D-150, D-321). Everything
//! needs `platform.features.manage`; changes need a confirmed identity and a reason, and
//! apply at once. A flag only switches a feature off or limits who has it: it never
//! grants a permission or skips a security control. Everyone else gets the answer of
//! an address that does not exist.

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
use tickevents_staff::{FeatureChange, FeatureProfile, FeatureRow, FeatureRule, NewFeatureRule};
use time::OffsetDateTime;
use utoipa::ToSchema;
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
pub(super) struct FeatureEntry {
    id: Uuid,
    #[schema(example = "checkout.walk_in")]
    key: String,
    #[schema(example = "Selling tickets at a desk on the day")]
    description: String,
    /// The general setting: what every workspace gets that no rule names.
    enabled: bool,
    /// `active`, `stopped` (off for everyone) or `retired` (off for good).
    #[schema(example = "active")]
    status: String,
    version: i32,
    /// Rules for one workspace, a plan or a country.
    #[schema(example = 2)]
    rules: i64,
    /// Whether some part of the application asks for this flag. When not, switching it
    /// changes nothing anyone can see.
    read: bool,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<FeatureRow> for FeatureEntry {
    fn from(row: FeatureRow) -> Self {
        Self {
            id: row.id,
            key: row.key,
            description: row.description,
            enabled: row.enabled,
            status: row.status,
            version: row.version,
            rules: row.rules,
            read: row.read,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct Features {
    items: Vec<FeatureEntry>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct FeatureRuleBody {
    id: Uuid,
    /// `workspace`, `plan` or `country`; they decide in that order.
    #[schema(example = "plan")]
    target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "growth")]
    plan_reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "UG")]
    country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tenant_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Sample Events")]
    tenant_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "active")]
    tenant_state: Option<String>,
    enabled: bool,
    #[serde(with = "time::serde::rfc3339")]
    effective_from: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
}

impl From<FeatureRule> for FeatureRuleBody {
    fn from(rule: FeatureRule) -> Self {
        Self {
            id: rule.id,
            target: rule.target,
            plan_reference: rule.plan_reference,
            country: rule.country,
            tenant_id: rule.tenant_id,
            tenant_name: rule.tenant_name,
            tenant_state: rule.tenant_status,
            enabled: rule.enabled,
            effective_from: rule.effective_from,
            created_at: rule.created_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct FeatureBody {
    feature: FeatureEntry,
    /// Workspaces first, then plans, then countries: the order in which they decide.
    rules: Vec<FeatureRuleBody>,
}

impl From<FeatureProfile> for FeatureBody {
    fn from(profile: FeatureProfile) -> Self {
        Self {
            feature: profile.feature.into(),
            rules: profile
                .rules
                .into_iter()
                .map(FeatureRuleBody::from)
                .collect(),
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NewFeature {
    /// Lowercase words joined by underscores, in dotted parts. Kept for good.
    #[schema(example = "checkout.walk_in")]
    key: Option<String>,
    /// Up to 500 characters. Readable by the application in any workspace, so nothing
    /// confidential.
    description: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct FeatureChangeBody {
    version: i32,
    description: Option<String>,
    /// The general setting.
    enabled: Option<bool>,
    /// `active` (resume), `stopped` or `retired`.
    #[schema(example = "stopped")]
    status: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NewFeatureRuleBody {
    /// `workspace`, `plan` or `country`.
    #[schema(example = "workspace")]
    target: Option<String>,
    /// For `workspace`.
    tenant_id: Option<Uuid>,
    /// For `plan`: a plan's reference.
    #[schema(example = "growth")]
    plan_reference: Option<String>,
    /// For `country`: a country in the market register.
    #[schema(example = "UG")]
    country: Option<String>,
    enabled: Option<bool>,
    /// Absent: now. At most a year ahead.
    #[serde(default, with = "time::serde::rfc3339::option")]
    effective_from: Option<OffsetDateTime>,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct FeatureRuleRemoval {
    reason: Option<String>,
}

/// A flag and one of its rules from the address.
async fn ids_in(
    state: &AppState,
    person: SignedIn,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<(Uuid, Uuid), ApiError> {
    let ids = path.map(|Path(ids)| ids).map_err(|_| ApiError::NotFound);
    readable(state, person, ids).await
}

/// Every flag, by key. Needs `platform.features.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/features",
    responses(
        (status = 200, body = Features),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn features(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Features>, ApiError> {
    let items = state.staff.features(person.user).await?;
    Ok(Json(Features {
        items: items.into_iter().map(FeatureEntry::from).collect(),
    }))
}

/// Adds a flag, active and off for everyone, with a reason. 422 `NOT_VALID` or
/// `ALREADY_EXISTS` on `key`. Needs `platform.features.manage` and a confirmed
/// identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/features",
    request_body = NewFeature,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn create_feature(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<NewFeature>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let id = state
        .staff
        .create_feature(
            actor(person),
            body.key.as_deref(),
            body.description.as_deref(),
            body.reason.as_deref(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry::new(id))))
}

/// One flag and its rules. Needs `platform.features.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/features/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = FeatureBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn feature(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<FeatureBody>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(state.staff.feature(person.user, id).await?.into()))
}

/// Changes a flag's description, general setting or status, at once, with a reason.
/// A stopped flag is off for everyone until resumed; a retired one is off for good and
/// changes no more. 422 `UNCHANGED` on `change`, `NOT_ALLOWED` or `RETIRED` on
/// `status`; 409 `STALE_VERSION` after another change. Needs
/// `platform.features.manage` and a confirmed identity.
#[utoipa::path(
    put,
    path = "/api/v1/staff/features/{id}",
    params(("id" = Uuid, Path)),
    request_body = FeatureChangeBody,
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
pub(super) async fn change_feature(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<FeatureChangeBody>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .change_feature(
            actor(person),
            id,
            body.version,
            FeatureChange {
                description: body.description.as_deref(),
                enabled: body.enabled,
                status: body.status.as_deref(),
            },
            body.reason.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Adds a rule for one workspace, a plan or a country, on or off from now or a later
/// moment, with a reason. One rule for each target: 422 `EXISTS` on `target`.
/// `NOT_FOUND` on `tenantId`, `planReference` or `country` for something unknown,
/// `CLOSED` on `tenantId` for a closed workspace, `RETIRED` on `status`. Needs
/// `platform.features.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/features/{id}/rules",
    params(("id" = Uuid, Path)),
    request_body = NewFeatureRuleBody,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn add_feature_rule(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<NewFeatureRuleBody>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let rule = state
        .staff
        .add_feature_rule(
            actor(person),
            id,
            NewFeatureRule {
                target: body.target.as_deref(),
                tenant: body.tenant_id,
                plan_reference: body.plan_reference.as_deref(),
                country: body.country.as_deref(),
                enabled: body.enabled,
                effective_from: body.effective_from,
            },
            body.reason.as_deref(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry::new(rule))))
}

/// Removes a rule, with a reason; what it decided falls to the next level. Needs
/// `platform.features.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/features/{id}/rules/{rule}/remove",
    params(("id" = Uuid, Path), ("rule" = Uuid, Path)),
    request_body = FeatureRuleRemoval,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn remove_feature_rule(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<FeatureRuleRemoval>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let (id, rule) = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .remove_feature_rule(actor(person), id, rule, body.reason.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What was done to a flag and its rules, newest first. Needs
/// `platform.features.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/features/{id}/history",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn feature_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .feature_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}
