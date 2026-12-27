//! The tenant register and Organizer 360 in the console (P04-M3, D-198), and the states
//! staff set (D-199), and creating a workspace for its owner to accept (D-291). Masked, and only for staff: everyone else gets the answer of an
//! address that does not exist.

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
    NewTenant, Owner, OwnerInvitation, OwnerSummary, People, Suspension, TenantProfile,
    TenantQuery, TenantRow, TenantSort,
};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    AppState,
    caller::{Input, Person},
    staff::{
        PlatformAuditQuery, PlatformRecords, StaffChangeOutcome, actor, id_in, page_of, readable,
    },
};
use crate::error::{ApiError, Problem};

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct TenantsQuery {
    /// Part of a workspace's name or its owner's.
    search: Option<String>,
    /// `draft`, `pending_verification`, `active`, `restricted`, `suspended`, `archived`
    /// or `closed`.
    #[param(example = "active")]
    state: Option<String>,
    /// `name` (the default), `created` (newest first) or `lastActive`.
    #[param(example = "name")]
    sort: Option<String>,
    /// Counted from 1.
    #[param(minimum = 1)]
    page: Option<u32>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct TenantOwnerSummary {
    #[schema(example = "Amara Okafor")]
    name: String,
    /// Masked.
    #[schema(example = "a•••@example.com")]
    email: String,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct TenantSummary {
    id: Uuid,
    #[schema(example = "Harbour Events")]
    name: String,
    #[schema(example = "active")]
    state: String,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    /// When any member last used it.
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    last_active_at: Option<OffsetDateTime>,
    /// Active members.
    members: i64,
    /// The first active owner. Absent when none is left.
    #[serde(skip_serializing_if = "Option::is_none")]
    owner: Option<TenantOwnerSummary>,
}

impl From<TenantRow> for TenantSummary {
    fn from(row: TenantRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            state: row.state,
            created_at: row.created_at,
            last_active_at: row.last_active_at,
            members: row.members,
            owner: row
                .owner
                .map(|OwnerSummary { name, email }| TenantOwnerSummary { name, email }),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct Tenants {
    items: Vec<TenantSummary>,
    /// Workspaces that match, on every page.
    total: i64,
    /// Workspaces in one page.
    #[schema(example = 50)]
    size: usize,
}

#[derive(Serialize, ToSchema)]
pub(super) struct TenantPeople {
    active: i64,
    suspended: i64,
    owners: i64,
    administrators: i64,
    /// Sent and neither used, withdrawn nor expired.
    invitations: i64,
}

impl From<People> for TenantPeople {
    fn from(people: People) -> Self {
        Self {
            active: people.active,
            suspended: people.suspended,
            owners: people.owners,
            administrators: people.administrators,
            invitations: people.invitations,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct TenantOwner {
    id: Uuid,
    #[schema(example = "Amara Okafor")]
    name: String,
    /// Masked.
    #[schema(example = "a•••@example.com")]
    email: String,
    #[serde(with = "time::serde::rfc3339")]
    since: OffsetDateTime,
}

impl From<Owner> for TenantOwner {
    fn from(owner: Owner) -> Self {
        Self {
            id: owner.id,
            name: owner.name,
            email: owner.email,
            since: owner.since,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct TenantSuspension {
    /// `security` or `administrative`.
    #[schema(example = "security")]
    kind: String,
    #[serde(with = "time::serde::rfc3339")]
    since: OffsetDateTime,
}

impl From<Suspension> for TenantSuspension {
    fn from(suspension: Suspension) -> Self {
        Self {
            kind: suspension.kind,
            since: suspension.since,
        }
    }
}

/// The invitation Tick'Events sent to the future owner of a workspace it set up.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct TenantOwnerInvitation {
    /// Masked.
    #[schema(example = "a•••@example.com")]
    email: String,
    #[serde(with = "time::serde::rfc3339")]
    sent_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    expires_at: OffsetDateTime,
    /// It can no longer be accepted; staff can send another.
    expired: bool,
}

impl From<OwnerInvitation> for TenantOwnerInvitation {
    fn from(invitation: OwnerInvitation) -> Self {
        Self {
            email: invitation.email,
            sent_at: invitation.sent_at,
            expires_at: invitation.expires_at,
            expired: invitation.expired,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct TenantProfileBody {
    tenant: TenantSummary,
    people: TenantPeople,
    owners: Vec<TenantOwner>,
    /// While the workspace is suspended: why and since when.
    #[serde(skip_serializing_if = "Option::is_none")]
    suspension: Option<TenantSuspension>,
    /// An open request about the workspace, such as to suspend it.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
    /// While a workspace staff set up waits for its owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    owner_invitation: Option<TenantOwnerInvitation>,
}

impl From<TenantProfile> for TenantProfileBody {
    fn from(profile: TenantProfile) -> Self {
        Self {
            tenant: profile.tenant.into(),
            people: profile.people.into(),
            owners: profile.owners.into_iter().map(TenantOwner::from).collect(),
            suspension: profile.suspension.map(TenantSuspension::from),
            request_id: profile.request,
            owner_invitation: profile.owner_invitation.map(TenantOwnerInvitation::from),
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct TenantSuspend {
    /// `security`, which applies at once to contain an attack, or `administrative`,
    /// which waits for a second person.
    #[schema(example = "administrative")]
    kind: Option<String>,
    /// Kept in the platform history, and shown to whoever decides on a request. The
    /// workspace is not shown it.
    #[schema(example = "Repeated reports of events that do not take place")]
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct TenantRestore {
    /// Kept in the platform history. The workspace is not shown it.
    #[schema(example = "The owner secured their account")]
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct TenantCreate {
    #[schema(example = "Lakeside Concerts")]
    name: Option<String>,
    /// Who is invited to own the workspace. They accept with an account that has this
    /// address, confirmed, and two-step sign-in.
    #[schema(example = "amara@example.com")]
    email: Option<String>,
    /// Kept in the platform history. The workspace is not shown it.
    #[schema(example = "Signed up by phone; agreement on file")]
    reason: Option<String>,
    /// Made once by the form. Sending it again returns the workspace the first request
    /// made, instead of a second one.
    key: Uuid,
}

#[derive(Serialize, ToSchema)]
pub(super) struct CreatedTenant {
    id: Uuid,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct TenantOwnerInvite {
    /// The same address as before, or a corrected one.
    #[schema(example = "amara@example.com")]
    email: Option<String>,
    /// Kept in the platform history.
    #[schema(example = "The first invitation expired")]
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct OwnerReveal {
    /// One of the workspace's active owners.
    owner: Uuid,
    /// Why the full address is needed. Kept in the platform history.
    #[schema(example = "The owner asked for help by phone")]
    reason: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct RevealedEmail {
    #[schema(example = "amara@example.com")]
    email: String,
}

/// Every workspace, 50 at a time, with addresses masked. Needs `platform.tenants.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/tenants",
    params(TenantsQuery),
    responses(
        (status = 200, body = Tenants),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn tenants(
    State(state): State<AppState>,
    Person(person): Person,
    query: Result<Query<TenantsQuery>, QueryRejection>,
) -> Result<Json<Tenants>, ApiError> {
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let sort = match query.sort.as_deref() {
        None | Some("name") => TenantSort::Name,
        Some("created") => TenantSort::Created,
        Some("lastActive") => TenantSort::LastActive,
        Some(_) => {
            state.staff.access(person.user).await?;
            return Err(ApiError::Invalid(vec![("sort", "UNKNOWN")]));
        }
    };
    let page = state
        .staff
        .tenants(
            person.user,
            TenantQuery {
                search: query.search,
                state: query.state,
                sort,
                page: query.page.unwrap_or(1),
            },
        )
        .await?;
    Ok(Json(Tenants {
        items: page.items.into_iter().map(TenantSummary::from).collect(),
        total: page.total,
        size: tickevents_staff::PAGE,
    }))
}

/// One workspace for Organizer 360: the summary, who belongs, and its owners with
/// addresses masked. Needs `platform.tenants.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/tenants/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = TenantProfileBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn tenant(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<TenantProfileBody>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(state.staff.tenant(person.user, id).await?.into()))
}

/// What staff did to one workspace, newest first, 50 at a time. Needs
/// `platform.tenants.read`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/tenants/{id}/history",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn tenant_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .tenant_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}

/// The full address of one of the workspace's active owners, for a reason that is
/// kept in the platform history. Needs `platform.users.reveal`; at most 100 a day.
#[utoipa::path(
    post,
    path = "/api/v1/staff/tenants/{id}/owner-email",
    params(("id" = Uuid, Path)),
    request_body = OwnerReveal,
    responses(
        (status = 200, body = RevealedEmail),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn reveal_owner_email(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<OwnerReveal>, ApiError>,
) -> Result<Json<RevealedEmail>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let email = state
        .staff
        .reveal_owner_email(actor(person), id, body.owner, body.reason.as_deref())
        .await?;
    Ok(Json(RevealedEmail { email }))
}

/// Suspends an active or restricted workspace, with a kind and a reason: its members
/// lose access at their next request, and its owners are told by email. A `security`
/// suspension applies at once, to contain an attack (D-147); an `administrative` one
/// becomes a request for a second person (D-199). Needs `platform.tenants.suspend` and a
/// confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/tenants/{id}/suspend",
    params(("id" = Uuid, Path)),
    request_body = TenantSuspend,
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
pub(super) async fn suspend_tenant(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<TenantSuspend>, ApiError>,
) -> Result<Json<StaffChangeOutcome>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let outcome = state
        .staff
        .suspend_tenant(
            actor(person),
            id,
            body.kind.as_deref(),
            body.reason.as_deref(),
        )
        .await?;
    Ok(Json(outcome.into()))
}

/// Lifts a workspace's suspension at once, with a reason: it is active again, and its
/// owners are told by email. Needs `platform.tenants.restore` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/tenants/{id}/restore",
    params(("id" = Uuid, Path)),
    request_body = TenantRestore,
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
pub(super) async fn restore_tenant(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<TenantRestore>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .restore_tenant(actor(person), id, body.reason.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Sets up a draft workspace for an organizer and invites its owner by email (D-291).
/// Nobody belongs to it until the invited person accepts with a confirmed account and
/// two-step sign-in. A second request with the same key returns the same workspace.
/// Needs `platform.tenants.create` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/tenants",
    request_body = TenantCreate,
    responses(
        (status = 201, body = CreatedTenant),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn create_tenant(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<TenantCreate>, ApiError>,
) -> Result<(StatusCode, Json<CreatedTenant>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let new = NewTenant {
        name: body.name.as_deref(),
        email: body.email.as_deref(),
        reason: body.reason.as_deref(),
        key: body.key,
    };
    let id = state.staff.create_tenant(actor(person), new).await?;
    Ok((StatusCode::CREATED, Json(CreatedTenant { id })))
}

/// Invites the owner of a workspace staff set up again, to the same address or a
/// corrected one, while nobody has accepted. The invitation before stops working.
/// Needs `platform.tenants.create` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/tenants/{id}/owner-invitation",
    params(("id" = Uuid, Path)),
    request_body = TenantOwnerInvite,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn invite_tenant_owner(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<TenantOwnerInvite>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .invite_tenant_owner(
            actor(person),
            id,
            body.email.as_deref(),
            body.reason.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
