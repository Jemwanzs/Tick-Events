//! Countries and markets, currencies and languages in the console (P04-M4 part 1,
//! D-294). Registers of the platform's own choices, for staff with
//! `platform.markets.manage`. Opening a market further waits for a second person with
//! `platform.markets.activate`; closing applies at once. Everyone else gets the answer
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
use tickevents_staff::{
    CurrencyRow, LanguageRow, MarketDetails, MarketProfile, MarketRow, MarketState, Prerequisite,
};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AppState,
    caller::{Input, Person},
    staff::{
        PlatformAuditQuery, PlatformRecords, StaffChangeOutcome, actor, id_in, page_of, readable,
    },
};
use crate::error::{ApiError, Problem};

/// The id of something this module made, once made.
#[derive(Serialize, ToSchema)]
pub(super) struct MadeEntry {
    id: Uuid,
}

impl MadeEntry {
    pub(super) fn new(id: Uuid) -> Self {
        Self { id }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CurrencyEntry {
    id: Uuid,
    /// ISO 4217.
    #[schema(example = "UGX")]
    code: String,
    /// Decimal places, from the ISO 4217 table: 0 for UGX, 3 for KWD.
    #[schema(example = 0)]
    decimals: u8,
    /// `enabled` or `disabled`.
    #[schema(example = "enabled")]
    status: String,
    version: i32,
    /// Markets that offer it. One that a market offers stays enabled.
    markets: i64,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<CurrencyRow> for CurrencyEntry {
    fn from(row: CurrencyRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            decimals: row.decimals,
            status: row.status,
            version: row.version,
            markets: row.markets,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct Currencies {
    items: Vec<CurrencyEntry>,
    /// Every ISO 4217 code that may be added, with what is in the register already.
    #[schema(example = json!(["AED", "EUR", "GBP", "UGX", "USD"]))]
    known: Vec<&'static str>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewCurrency {
    #[schema(example = "UGX")]
    code: Option<String>,
    /// Kept in the platform history.
    #[schema(example = "Preparing Uganda")]
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct CurrencyStatus {
    /// `enabled` or `disabled`.
    #[schema(example = "disabled")]
    status: Option<String>,
    /// As read; another change since gives 409 `STALE_VERSION`.
    version: i32,
    reason: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct LanguageEntry {
    id: Uuid,
    /// BCP 47.
    #[schema(example = "sw")]
    tag: String,
    /// `ltr` or `rtl`.
    #[schema(example = "ltr")]
    direction: String,
    /// Recorded by staff: `planned`, `translating` or `reviewed`. The interface offers
    /// only the languages it ships text for.
    #[schema(example = "planned")]
    translation: String,
    #[schema(example = "enabled")]
    status: String,
    version: i32,
    markets: i64,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<LanguageRow> for LanguageEntry {
    fn from(row: LanguageRow) -> Self {
        Self {
            id: row.id,
            tag: row.tag,
            direction: row.direction,
            translation: row.translation,
            status: row.status,
            version: row.version,
            markets: row.markets,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct Languages {
    items: Vec<LanguageEntry>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewLanguage {
    #[schema(example = "sw")]
    tag: Option<String>,
    #[schema(example = "ltr")]
    direction: Option<String>,
    #[schema(example = "planned")]
    translation: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct LanguageChange {
    direction: Option<String>,
    translation: Option<String>,
    status: Option<String>,
    version: i32,
    reason: Option<String>,
}

/// A market's settings that are not its state.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct MarketSettings {
    #[schema(example = "UGX")]
    default_currency: String,
    #[schema(example = json!(["UGX", "USD"]))]
    currencies: Vec<String>,
    #[schema(example = "en")]
    default_language: String,
    #[schema(example = json!(["en", "sw"]))]
    languages: Vec<String>,
    /// An IANA name.
    #[schema(example = "Europe/London")]
    default_timezone: String,
    timezones: Vec<String>,
    /// The telephone country code.
    #[schema(example = "+44")]
    calling_code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

impl From<MarketDetails> for MarketSettings {
    fn from(details: MarketDetails) -> Self {
        Self {
            default_currency: details.default_currency,
            currencies: details.currencies,
            default_language: details.default_language,
            languages: details.languages,
            default_timezone: details.default_timezone,
            timezones: details.timezones,
            calling_code: details.calling_code,
            note: details.note,
        }
    }
}

impl From<MarketSettings> for MarketDetails {
    fn from(settings: MarketSettings) -> Self {
        Self {
            default_currency: settings.default_currency,
            currencies: settings.currencies,
            default_language: settings.default_language,
            languages: settings.languages,
            default_timezone: settings.default_timezone,
            timezones: settings.timezones,
            calling_code: settings.calling_code,
            note: settings.note,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MarketEntry {
    id: Uuid,
    /// ISO 3166-1 alpha-2.
    #[schema(example = "GB")]
    country: String,
    /// `planned`, `internal_testing`, `pilot`, `active`, `restricted` or `suspended`.
    #[schema(example = "planned")]
    status: String,
    organizer_registration: bool,
    event_publishing: bool,
    paid_events: bool,
    settings: MarketSettings,
    version: i32,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<MarketRow> for MarketEntry {
    fn from(row: MarketRow) -> Self {
        Self {
            id: row.id,
            country: row.country,
            status: row.state.status,
            organizer_registration: row.state.organizer_registration,
            event_publishing: row.state.event_publishing,
            paid_events: row.state.paid_events,
            settings: row.details.into(),
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct Markets {
    items: Vec<MarketEntry>,
}

/// One item of the country launch checklist.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MarketPrerequisite {
    #[schema(example = "payment_providers")]
    item: &'static str,
    met: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    updated_at: Option<OffsetDateTime>,
}

impl From<Prerequisite> for MarketPrerequisite {
    fn from(item: Prerequisite) -> Self {
        Self {
            item: item.item,
            met: item.met,
            note: item.note,
            updated_at: item.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MarketProfileBody {
    market: MarketEntry,
    prerequisites: Vec<MarketPrerequisite>,
    /// The states it may move to from its own (D-294).
    #[schema(example = json!(["planned", "pilot"]))]
    moves: &'static [&'static str],
    /// A request about the market that waits.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

impl From<MarketProfile> for MarketProfileBody {
    fn from(profile: MarketProfile) -> Self {
        Self {
            moves: tickevents_staff::moves(&profile.market.state.status),
            market: profile.market.into(),
            prerequisites: profile
                .prerequisites
                .into_iter()
                .map(MarketPrerequisite::from)
                .collect(),
            request_id: profile.request_id,
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NewMarket {
    /// ISO 3166-1 alpha-2. One market per country.
    #[schema(example = "GB")]
    country: Option<String>,
    settings: MarketSettings,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct MarketChange {
    settings: MarketSettings,
    version: i32,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct MarketStateChange {
    #[schema(example = "pilot")]
    status: String,
    organizer_registration: bool,
    event_publishing: bool,
    /// Needs `eventPublishing`.
    paid_events: bool,
    version: i32,
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PrerequisiteChange {
    met: bool,
    /// What shows it, or what is missing. Kept in the platform history.
    note: Option<String>,
}

/// The currency register, and the ISO 4217 codes that may be added. Needs
/// `platform.markets.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/currencies",
    responses(
        (status = 200, body = Currencies),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn currencies(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Currencies>, ApiError> {
    let items = state.staff.currencies(person.user).await?;
    Ok(Json(Currencies {
        items: items.into_iter().map(CurrencyEntry::from).collect(),
        known: tickevents_core::money::Currency::all()
            .map(tickevents_core::money::Currency::code)
            .collect(),
    }))
}

/// Adds a currency of the ISO 4217 table, enabled, with a reason. 422 `UNKNOWN` or
/// `ALREADY_EXISTS` on `code`. Needs `platform.markets.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/currencies",
    request_body = NewCurrency,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn add_currency(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<NewCurrency>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let id = state
        .staff
        .add_currency(actor(person), body.code.as_deref(), body.reason.as_deref())
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry { id })))
}

/// Enables or disables a currency, with a reason. 409 `IN_USE` when a market offers it,
/// `STALE_VERSION` after another change. Needs `platform.markets.manage` and a confirmed
/// identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/currencies/{id}/status",
    params(("id" = Uuid, Path)),
    request_body = CurrencyStatus,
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
pub(super) async fn change_currency(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<CurrencyStatus>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .change_currency(
            actor(person),
            id,
            body.version,
            body.status.as_deref(),
            body.reason.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What was done to a currency, newest first. Needs `platform.markets.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/currencies/{id}/history",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn currency_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .currency_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}

/// The language register. Needs `platform.markets.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/languages",
    responses(
        (status = 200, body = Languages),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn languages(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Languages>, ApiError> {
    let items = state.staff.languages(person.user).await?;
    Ok(Json(Languages {
        items: items.into_iter().map(LanguageEntry::from).collect(),
    }))
}

/// Adds a language, enabled, with a reason. 422 `NOT_VALID` or `ALREADY_EXISTS` on
/// `tag`. Needs `platform.markets.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/languages",
    request_body = NewLanguage,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn add_language(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<NewLanguage>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let id = state
        .staff
        .add_language(
            actor(person),
            body.tag.as_deref(),
            body.direction.as_deref(),
            body.translation.as_deref(),
            body.reason.as_deref(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry { id })))
}

/// Changes a language's direction, translation status or status, with a reason. 409
/// `IN_USE` when disabling one a market offers. Needs `platform.markets.manage` and a
/// confirmed identity.
#[utoipa::path(
    put,
    path = "/api/v1/staff/languages/{id}",
    params(("id" = Uuid, Path)),
    request_body = LanguageChange,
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
pub(super) async fn change_language(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<LanguageChange>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .change_language(
            actor(person),
            id,
            body.version,
            body.direction.as_deref(),
            body.translation.as_deref(),
            body.status.as_deref(),
            body.reason.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What was done to a language, newest first. Needs `platform.markets.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/languages/{id}/history",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn language_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .language_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}

/// Every market, by country code. Needs `platform.markets.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/markets",
    responses(
        (status = 200, body = Markets),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn markets(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Markets>, ApiError> {
    let items = state.staff.markets(person.user).await?;
    Ok(Json(Markets {
        items: items.into_iter().map(MarketEntry::from).collect(),
    }))
}

/// Adds a market for a country, `planned` with every switch off, with a reason. 422
/// on a field that cannot be accepted, such as `ALREADY_EXISTS` on `country`. Needs
/// `platform.markets.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/markets",
    request_body = NewMarket,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn create_market(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<NewMarket>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let id = state
        .staff
        .create_market(
            actor(person),
            body.country.as_deref(),
            body.settings.into(),
            body.reason.as_deref(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry { id })))
}

/// One market, its launch checklist and any request about it that waits. Needs
/// `platform.markets.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/markets/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = MarketProfileBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn market(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<MarketProfileBody>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(state.staff.market(person.user, id).await?.into()))
}

/// Changes a market's details at once, in any state, with a reason. 409
/// `STALE_VERSION` after another change. Needs `platform.markets.manage` and a confirmed
/// identity.
#[utoipa::path(
    put,
    path = "/api/v1/staff/markets/{id}",
    params(("id" = Uuid, Path)),
    request_body = MarketChange,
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
pub(super) async fn change_market(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<MarketChange>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .change_market(
            actor(person),
            id,
            body.version,
            body.settings.into(),
            body.reason.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Moves a market and sets its switches, with a reason. A change that opens more
/// answers `requested` with a `requestId`, and needs `platform.markets.activate` too;
/// one that closes is `done` at once. 422 `NOT_ALLOWED_MOVE` on `status` for a move the
/// rules do not allow. Needs `platform.markets.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/markets/{id}/state",
    params(("id" = Uuid, Path)),
    request_body = MarketStateChange,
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
pub(super) async fn set_market_state(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<MarketStateChange>, ApiError>,
) -> Result<Json<StaffChangeOutcome>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let next = MarketState {
        status: body.status,
        organizer_registration: body.organizer_registration,
        event_publishing: body.event_publishing,
        paid_events: body.paid_events,
    };
    let outcome = state
        .staff
        .set_market_state(
            actor(person),
            id,
            body.version,
            next,
            body.reason.as_deref(),
        )
        .await?;
    Ok(Json(outcome.into()))
}

/// Marks one item of the launch checklist as met or not, with a note. 404 for an item
/// that is not on the list. Needs `platform.markets.manage`.
#[utoipa::path(
    put,
    path = "/api/v1/staff/markets/{id}/prerequisites/{item}",
    params(("id" = Uuid, Path), ("item" = String, Path)),
    request_body = PrerequisiteChange,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn set_market_prerequisite(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, String)>, PathRejection>,
    body: Result<Input<PrerequisiteChange>, ApiError>,
) -> Result<StatusCode, ApiError> {
    // An address that cannot be read names nothing that exists.
    let path = path
        .map(|Path(parts)| parts)
        .map_err(|_| ApiError::NotFound);
    let (id, item) = readable(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .set_market_prerequisite(actor(person), id, &item, body.met, body.note.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What was done to a market, newest first. Needs `platform.markets.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/markets/{id}/history",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn market_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .market_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}
