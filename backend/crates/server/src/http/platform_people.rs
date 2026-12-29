//! The register of people in the console (P04-M3 part 4, D-292): every account, masked,
//! for staff; restricting, restoring and signing out an account that is not staff.
//! Everyone else gets the answer of an address that does not exist.

use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use tickevents_staff::{PersonMembership, PersonProfile, PersonQuery, PersonRow, PersonSort};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    AppState,
    caller::{Input, Person},
    legal::AcceptedVersion,
    staff::{PlatformAuditQuery, PlatformRecords, actor, id_in, page_of, readable},
};
use crate::error::{ApiError, Problem};

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct PeopleQuery {
    /// Part of a name, or a whole email address, which is matched exactly.
    search: Option<String>,
    /// `active` or `restricted`: the account's own state.
    #[param(example = "active")]
    state: Option<String>,
    /// Only staff accounts, or only the others.
    staff: Option<bool>,
    /// `name` (the default), `registered` (newest first) or `lastActive`.
    #[param(example = "name")]
    sort: Option<String>,
    /// Counted from 1.
    #[param(minimum = 1)]
    page: Option<u32>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PersonSummary {
    id: Uuid,
    #[schema(example = "Amara Okafor")]
    name: String,
    /// Masked.
    #[schema(example = "a•••@example.com")]
    email: String,
    /// Whether the address is confirmed.
    verified: bool,
    /// `active` or `restricted`: the account's own state, apart from any workspace.
    #[schema(example = "active")]
    state: String,
    staff: bool,
    /// Whether it signs in with two steps.
    second_step: bool,
    /// Workspaces it belongs to, suspended there or not.
    memberships: i64,
    #[serde(with = "time::serde::rfc3339")]
    registered_at: OffsetDateTime,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    last_active_at: Option<OffsetDateTime>,
}

impl From<PersonRow> for PersonSummary {
    fn from(row: PersonRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            email: row.email,
            verified: row.verified,
            state: row.state,
            staff: row.staff,
            second_step: row.second_step,
            memberships: row.memberships,
            registered_at: row.created_at,
            last_active_at: row.last_active_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct People {
    items: Vec<PersonSummary>,
    /// Accounts that match, on every page.
    total: i64,
    /// Accounts in one page.
    #[schema(example = 50)]
    size: usize,
}

/// A workspace the person belongs or belonged to.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PersonWorkspace {
    id: Uuid,
    #[schema(example = "Harbour Events")]
    name: String,
    /// The workspace's state.
    #[schema(example = "active")]
    state: String,
    /// The membership's state, `active`, `suspended` or `ended`, which says nothing of
    /// the account's.
    #[schema(example = "active")]
    membership: String,
    owner: bool,
    administrator: bool,
    #[serde(with = "time::serde::rfc3339")]
    joined_at: OffsetDateTime,
}

impl From<PersonMembership> for PersonWorkspace {
    fn from(row: PersonMembership) -> Self {
        Self {
            id: row.tenant_id,
            name: row.tenant_name,
            state: row.tenant_state,
            membership: row.status,
            owner: row.owner,
            administrator: row.administrator,
            joined_at: row.joined_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PersonProfileBody {
    person: PersonSummary,
    /// Open sessions.
    sessions: i64,
    passkeys: i64,
    /// While restricted: since when.
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    restricted_since: Option<OffsetDateTime>,
    workspaces: Vec<PersonWorkspace>,
    /// Legal versions the account accepted, newest first.
    acceptances: Vec<AcceptedVersion>,
}

impl From<PersonProfile> for PersonProfileBody {
    fn from(profile: PersonProfile) -> Self {
        Self {
            person: profile.person.into(),
            sessions: profile.sessions,
            passkeys: profile.passkeys,
            restricted_since: profile.restricted_since,
            workspaces: profile
                .memberships
                .into_iter()
                .map(PersonWorkspace::from)
                .collect(),
            acceptances: profile.acceptances.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PersonReason {
    /// Kept in the platform history. The person is not shown it.
    #[schema(example = "The owner reported the account taken over")]
    reason: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct PersonEmail {
    #[schema(example = "amara@example.com")]
    email: String,
}

#[derive(Serialize, ToSchema)]
pub(super) struct EndedSessions {
    /// How many sessions ended.
    sessions: i32,
}

/// Every account, 50 at a time, with addresses masked. Needs `platform.users.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/people",
    params(PeopleQuery),
    responses(
        (status = 200, body = People),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn people(
    State(state): State<AppState>,
    Person(person): Person,
    query: Result<Query<PeopleQuery>, QueryRejection>,
) -> Result<Json<People>, ApiError> {
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let sort = match query.sort.as_deref() {
        None | Some("name") => PersonSort::Name,
        Some("registered") => PersonSort::Registered,
        Some("lastActive") => PersonSort::LastActive,
        Some(_) => {
            state.staff.access(person.user).await?;
            return Err(ApiError::Invalid(vec![("sort", "UNKNOWN")]));
        }
    };
    let page = state
        .staff
        .people(
            person.user,
            PersonQuery {
                search: query.search,
                state: query.state,
                staff: query.staff,
                sort,
                page: query.page.unwrap_or(1),
            },
        )
        .await?;
    Ok(Json(People {
        items: page.items.into_iter().map(PersonSummary::from).collect(),
        total: page.total,
        size: tickevents_staff::PAGE,
    }))
}

/// One account: who it is, how it signs in, counted, and its workspaces. Needs
/// `platform.users.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/people/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = PersonProfileBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn person(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<PersonProfileBody>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(state.staff.person(person.user, id).await?.into()))
}

/// What staff did to one account, newest first, 50 at a time. Needs
/// `platform.users.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/people/{id}/history",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn person_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .person_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}

/// The account's full address, for a reason that is kept in the platform history.
/// Needs `platform.users.reveal`; at most 100 a day, owners' addresses included.
#[utoipa::path(
    post,
    path = "/api/v1/staff/people/{id}/email",
    params(("id" = Uuid, Path)),
    request_body = PersonReason,
    responses(
        (status = 200, body = PersonEmail),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn reveal_person_email(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<PersonReason>, ApiError>,
) -> Result<Json<PersonEmail>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let email = state
        .staff
        .reveal_person_email(actor(person), id, body.reason.as_deref())
        .await?;
    Ok(Json(PersonEmail { email }))
}

/// Restricts an active account at once, with a reason: it cannot sign in, every
/// session ends, and the person is told by email. Its workspaces are not changed.
/// 409 `STAFF_ACCOUNT` for staff, who are suspended under Staff, and `STALE_VERSION`
/// when it is restricted already. Needs `platform.users.restrict` and a confirmed
/// identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/people/{id}/restrict",
    params(("id" = Uuid, Path)),
    request_body = PersonReason,
    responses(
        (status = 200, body = EndedSessions),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn restrict_person(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<PersonReason>, ApiError>,
) -> Result<Json<EndedSessions>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let sessions = state
        .staff
        .restrict_person(actor(person), id, body.reason.as_deref())
        .await?;
    Ok(Json(EndedSessions { sessions }))
}

/// Restores a restricted account at once, with a reason; the person is told by email.
/// Needs `platform.users.restrict` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/people/{id}/restore",
    params(("id" = Uuid, Path)),
    request_body = PersonReason,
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
pub(super) async fn restore_person(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<PersonReason>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .restore_person(actor(person), id, body.reason.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Ends every session of an account that is not staff, with a reason. It stays
/// usable; the person is told by email. Needs `platform.users.restrict` and a
/// confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/people/{id}/sign-out",
    params(("id" = Uuid, Path)),
    request_body = PersonReason,
    responses(
        (status = 200, body = EndedSessions),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn end_person_sessions(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<PersonReason>, ApiError>,
) -> Result<Json<EndedSessions>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let sessions = state
        .staff
        .end_person_sessions(actor(person), id, body.reason.as_deref())
        .await?;
    Ok(Json(EndedSessions { sessions }))
}
