//! The integration registry in the console (P04-M4 part 2, D-296), for staff with
//! `platform.integrations.configure`. Credentials go in and never come out: answers
//! name their fields, never their values. New credentials wait for a second person;
//! revoking applies at once. Everyone else gets the answer of an address that does not
//! exist.

use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
};
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use tickevents_staff::{
    CATEGORIES, CredentialField, CredentialSummary, ENVIRONMENTS, IntegrationDetails,
    IntegrationProfile, IntegrationRow, Outcome, WaitingCredential,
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

/// Where and in what a provider works, by its own account, and a note.
#[derive(Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct IntegrationSettings {
    /// ISO 3166-1 alpha-2 codes.
    #[schema(example = json!(["GH", "NG"]))]
    markets: Vec<String>,
    /// ISO 4217 codes.
    #[schema(example = json!(["GHS", "NGN"]))]
    currencies: Vec<String>,
    #[schema(example = "Sandbox account for payment tests")]
    note: Option<String>,
}

impl From<IntegrationSettings> for IntegrationDetails {
    fn from(settings: IntegrationSettings) -> Self {
        Self {
            markets: settings.markets,
            currencies: settings.currencies,
            note: settings.note,
        }
    }
}

impl From<IntegrationDetails> for IntegrationSettings {
    fn from(details: IntegrationDetails) -> Self {
        Self {
            markets: details.markets,
            currencies: details.currencies,
            note: details.note,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct IntegrationEntry {
    id: Uuid,
    #[schema(example = "Paystack")]
    provider: String,
    /// One of `categories` in the register.
    #[schema(example = "payments")]
    category: String,
    /// `sandbox` or `production`, each with its own credentials.
    #[schema(example = "sandbox")]
    environment: String,
    /// `available` for configuration, `configured` with credentials in place, or
    /// `disabled`. Nothing is checked with the provider yet: no adapter exists before
    /// P09 and P11, so no entry is reported working.
    #[schema(example = "available")]
    status: &'static str,
    settings: IntegrationSettings,
    /// The configuration version, raised by every change. Another change since gives
    /// 409 `STALE_VERSION`.
    version: i32,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<IntegrationRow> for IntegrationEntry {
    fn from(row: IntegrationRow) -> Self {
        Self {
            id: row.id,
            provider: row.provider,
            category: row.category,
            environment: row.environment,
            status: row.status,
            settings: row.details.into(),
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct IntegrationCategory {
    #[schema(example = "sms")]
    key: &'static str,
    /// `payments`, `communication` or `infrastructure` (P005 §24).
    #[schema(example = "communication")]
    group: &'static str,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Integrations {
    items: Vec<IntegrationEntry>,
    categories: Vec<IntegrationCategory>,
    #[schema(example = json!(["sandbox", "production"]))]
    environments: [&'static str; 2],
}

/// Credentials in use, without their values, which no answer contains.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CredentialBody {
    id: Uuid,
    /// The names of the values it holds.
    #[schema(example = json!(["publicKey", "secretKey"]))]
    fields: Vec<String>,
    set_by: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    activated_at: OffsetDateTime,
}

impl From<CredentialSummary> for CredentialBody {
    fn from(summary: CredentialSummary) -> Self {
        Self {
            id: summary.id,
            fields: summary.fields,
            set_by: summary.set_by,
            activated_at: summary.activated_at,
        }
    }
}

/// Credentials that wait for a second person, without their values.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct WaitingCredentialBody {
    #[schema(example = json!(["publicKey", "secretKey"]))]
    fields: Vec<String>,
    requested_by: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    requested_at: OffsetDateTime,
}

impl From<WaitingCredential> for WaitingCredentialBody {
    fn from(waiting: WaitingCredential) -> Self {
        Self {
            fields: waiting.fields,
            requested_by: waiting.requested_by,
            requested_at: waiting.requested_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct IntegrationProfileBody {
    integration: IntegrationEntry,
    #[serde(skip_serializing_if = "Option::is_none")]
    credential: Option<CredentialBody>,
    #[serde(skip_serializing_if = "Option::is_none")]
    waiting: Option<WaitingCredentialBody>,
    /// A request about the entry that waits.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

impl From<IntegrationProfile> for IntegrationProfileBody {
    fn from(profile: IntegrationProfile) -> Self {
        Self {
            integration: profile.integration.into(),
            credential: profile.credential.map(CredentialBody::from),
            waiting: profile.waiting.map(WaitingCredentialBody::from),
            request_id: profile.request_id,
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewIntegration {
    #[schema(example = "Paystack")]
    provider: Option<String>,
    #[schema(example = "payments")]
    category: Option<String>,
    #[schema(example = "sandbox")]
    environment: Option<String>,
    settings: IntegrationSettings,
    /// Kept in the platform history.
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct IntegrationChange {
    settings: IntegrationSettings,
    version: i32,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct IntegrationStateChange {
    disabled: bool,
    version: i32,
    reason: Option<String>,
}

/// One value of new credentials.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct CredentialFieldInput {
    /// A letter, then letters, digits or underscores, up to 40.
    #[schema(example = "secretKey")]
    name: String,
    /// Sealed on arrival. No answer, log or record contains it.
    #[schema(value_type = String, example = "a value from the provider")]
    value: SecretString,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewCredentials {
    /// One to ten values.
    fields: Vec<CredentialFieldInput>,
    version: i32,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct CredentialRevocation {
    version: i32,
    reason: Option<String>,
}

/// The integration register, with the categories and environments an entry may have.
/// Needs `platform.integrations.configure`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/integrations",
    responses(
        (status = 200, body = Integrations),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn integrations(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Integrations>, ApiError> {
    let items = state.staff.integrations(person.user).await?;
    Ok(Json(Integrations {
        items: items.into_iter().map(IntegrationEntry::from).collect(),
        categories: CATEGORIES
            .into_iter()
            .map(|(key, group)| IntegrationCategory { key, group })
            .collect(),
        environments: ENVIRONMENTS,
    }))
}

/// Adds a provider, without credentials, with a reason. It connects nothing. 422
/// `ALREADY_EXISTS` on `provider` for the same provider, category and environment.
/// Needs `platform.integrations.configure` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/integrations",
    request_body = NewIntegration,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn register_integration(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<NewIntegration>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let id = state
        .staff
        .register_integration(
            actor(person),
            body.provider.as_deref(),
            body.category.as_deref(),
            body.environment.as_deref(),
            body.settings.into(),
            body.reason.as_deref(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry::new(id))))
}

/// One entry, its credentials named without values, and any request about it that
/// waits. Needs `platform.integrations.configure`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/integrations/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = IntegrationProfileBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn integration(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<IntegrationProfileBody>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(state.staff.integration(person.user, id).await?.into()))
}

/// Changes where and in what a provider works, and the note, at once, with a reason.
/// Needs `platform.integrations.configure` and a confirmed identity.
#[utoipa::path(
    put,
    path = "/api/v1/staff/integrations/{id}",
    params(("id" = Uuid, Path)),
    request_body = IntegrationChange,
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
pub(super) async fn change_integration(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<IntegrationChange>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .change_integration(
            actor(person),
            id,
            body.version,
            body.settings.into(),
            body.reason.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Turns an entry off, or on again, at once, with a reason. Needs
/// `platform.integrations.configure` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/integrations/{id}/state",
    params(("id" = Uuid, Path)),
    request_body = IntegrationStateChange,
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
pub(super) async fn set_integration_state(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<IntegrationStateChange>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .set_integration_disabled(
            actor(person),
            id,
            body.version,
            body.disabled,
            body.reason.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Seals new credentials at once and asks a second person to take them into use:
/// answers `requested` with a `requestId`. 409 `REQUEST_OPEN` while another request
/// about the entry is open. No answer ever repeats a value. Needs
/// `platform.integrations.configure` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/integrations/{id}/credentials",
    params(("id" = Uuid, Path)),
    request_body = NewCredentials,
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
pub(super) async fn propose_credentials(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<NewCredentials>, ApiError>,
) -> Result<Json<StaffChangeOutcome>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let fields = body
        .fields
        .into_iter()
        .map(|field| CredentialField {
            name: field.name,
            value: field.value,
        })
        .collect();
    let request = state
        .staff
        .propose_credentials(
            actor(person),
            id,
            body.version,
            fields,
            body.reason.as_deref(),
        )
        .await?;
    Ok(Json(Outcome::Requested(request).into()))
}

/// Erases the credentials in use, at once, with a reason. 422 `NONE` on `credentials`
/// when there are none. Needs `platform.integrations.configure` and a confirmed
/// identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/integrations/{id}/credentials/revoke",
    params(("id" = Uuid, Path)),
    request_body = CredentialRevocation,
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
pub(super) async fn revoke_credentials(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<CredentialRevocation>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .revoke_credentials(actor(person), id, body.version, body.reason.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What was done to an entry, newest first, naming credentials by their fields only.
/// Needs `platform.integrations.configure`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/integrations/{id}/history",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn integration_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .integration_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}
