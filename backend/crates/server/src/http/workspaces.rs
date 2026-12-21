//! Workspaces, their roles, and what each member may do.

use axum::{
    Json,
    extract::{FromRequestParts, Path, State},
    http::{StatusCode, request::Parts},
};
use serde::{Deserialize, Serialize};
use tickevents_accounts::SignedIn;
use tickevents_core::id::TenantId;
use tickevents_workspaces::{
    Actor, Grant, NewAccess, NewRole, Permission, Right, RoleChange, RoleId, WorkspaceError,
};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AppState,
    caller::{Input, Person},
    request_id,
};
use crate::error::{ApiError, Problem};

/// A signed-in person at an address inside a workspace. The address only names
/// it: the service confirms membership before anything else.
pub(super) struct Inside {
    person: SignedIn,
    pub(super) workspace: TenantId,
    /// The record inside the workspace that the address names, if it does.
    record: Option<Uuid>,
}

impl Inside {
    pub(super) fn actor(&self) -> Actor {
        actor(self.person)
    }

    pub(super) fn record(&self) -> Result<Uuid, ApiError> {
        self.record.ok_or(ApiError::NotFound)
    }
}

impl FromRequestParts<AppState> for Inside {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let Person(person) = Person::from_request_parts(parts, state).await?;
        let Path(ids) = Path::<Vec<(String, String)>>::from_request_parts(parts, state)
            .await
            .map_err(|_| ApiError::NotFound)?;
        // What is not an id names nothing.
        let mut ids = ids
            .into_iter()
            .map(|(_, id)| id.parse::<Uuid>().map_err(|_| ApiError::NotFound));
        Ok(Self {
            person,
            workspace: TenantId(ids.next().ok_or(ApiError::NotFound)??),
            record: ids.next().transpose()?,
        })
    }
}

pub(super) fn actor(person: SignedIn) -> Actor {
    Actor {
        user: person.user,
        confirmed: person.confirmed,
        confirmed_at: person.confirmed_at,
        request_id: request_id::current(),
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewWorkspace {
    #[schema(max_length = 200)]
    name: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct WorkspaceChange {
    /// The version that was read. An older one is refused.
    version: i32,
    #[schema(max_length = 200)]
    name: String,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Created {
    pub(super) id: Uuid,
}

/// A role someone has.
#[derive(Serialize, ToSchema)]
pub(super) struct OwnRole {
    /// The key of a default role, or the id of one of the workspace's own.
    #[schema(example = "event_manager")]
    id: String,
    /// Only for the workspace's own roles.
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

impl From<tickevents_workspaces::OwnRole> for OwnRole {
    fn from(role: tickevents_workspaces::OwnRole) -> Self {
        Self {
            id: role.id.to_string(),
            name: role.name,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct WorkspaceSummary {
    id: Uuid,
    name: String,
    #[schema(example = "draft")]
    status: String,
    roles: Vec<OwnRole>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Workspaces {
    items: Vec<WorkspaceSummary>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Workspace {
    id: Uuid,
    name: String,
    #[schema(example = "draft")]
    status: String,
    version: i32,
    /// The caller's own membership.
    membership_id: Uuid,
    /// What the caller may do here now. For showing the right controls only; every
    /// request is checked again.
    #[schema(example = json!(["tenant.roles.read"]))]
    permissions: Vec<&'static str>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Role {
    /// The key of a default role, or the id of one of the workspace's own.
    #[schema(example = "event_manager")]
    id: String,
    permissions: Vec<&'static str>,
    /// Active members who have it.
    member_count: i64,
    /// Absent for the default roles, which cannot be changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    custom: Option<CustomRole>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct CustomRole {
    name: String,
    description: String,
    /// Grants nothing while archived.
    archived: bool,
    version: i32,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Roles {
    items: Vec<Role>,
    /// Every permission a role can hold.
    permissions: Vec<&'static str>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RoleInput {
    #[schema(max_length = 60)]
    name: String,
    #[serde(default)]
    #[schema(max_length = 300)]
    description: String,
    permissions: Vec<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RoleUpdate {
    version: i32,
    archived: bool,
    #[schema(max_length = 60)]
    name: String,
    #[schema(max_length = 300)]
    description: String,
    permissions: Vec<String>,
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RoleGrant {
    /// The key of a default role, or the id of one of the workspace's own.
    #[schema(example = "event_manager")]
    role: String,
    /// Absent when it has no end.
    #[serde(
        default,
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    expires_at: Option<OffsetDateTime>,
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct PermissionGrant {
    #[schema(example = "tenant.roles.read")]
    permission: String,
    /// Absent when it has no end.
    #[serde(
        default,
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    expires_at: Option<OffsetDateTime>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MemberAccess {
    membership_id: Uuid,
    /// As the workspace calls them.
    name: String,
    /// `active` or `suspended`.
    #[schema(example = "active")]
    status: String,
    version: i32,
    roles: Vec<RoleGrant>,
    /// Given to this member alone, besides what the roles allow.
    permissions: Vec<PermissionGrant>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AccessInput {
    version: i32,
    roles: Vec<RoleGrant>,
    permissions: Vec<PermissionGrant>,
}

/// Create a workspace. It starts as a draft, and the caller owns it.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces",
    request_body = NewWorkspace,
    responses(
        (status = 201, body = Created),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn create(
    State(state): State<AppState>,
    Person(person): Person,
    Input(input): Input<NewWorkspace>,
) -> Result<(StatusCode, Json<Created>), ApiError> {
    let id = state.workspaces.create(actor(person), &input.name).await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

/// The caller's own workspaces, by name.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces",
    responses(
        (status = 200, body = Workspaces),
        (status = 401, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn list(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Workspaces>, ApiError> {
    let items = state.workspaces.list(person.user).await?;
    let items = items
        .into_iter()
        .map(|item| WorkspaceSummary {
            id: item.id,
            name: item.name,
            status: item.status,
            roles: item.roles.into_iter().map(OwnRole::from).collect(),
        })
        .collect();
    Ok(Json(Workspaces { items }))
}

/// Open a workspace. Every member may.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspaceId}",
    params(("workspaceId" = Uuid, Path)),
    responses(
        (status = 200, body = Workspace),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn open(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<Json<Workspace>, ApiError> {
    let workspace = state
        .workspaces
        .get(inside.actor(), inside.workspace)
        .await?;
    Ok(Json(Workspace {
        id: workspace.id,
        name: workspace.name,
        status: workspace.status,
        version: workspace.version,
        membership_id: workspace.membership,
        permissions: names(workspace.permissions),
    }))
}

/// Rename a workspace. Needs `tenant.settings.update`.
#[utoipa::path(
    put,
    path = "/api/v1/workspaces/{workspaceId}",
    params(("workspaceId" = Uuid, Path)),
    request_body = WorkspaceChange,
    responses(
        (status = 204, description = "Changed"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn rename(
    State(state): State<AppState>,
    inside: Inside,
    Input(input): Input<WorkspaceChange>,
) -> Result<StatusCode, ApiError> {
    state
        .workspaces
        .rename(inside.actor(), inside.workspace, input.version, &input.name)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The default roles and the workspace's own. Needs `tenant.roles.read`.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspaceId}/roles",
    params(("workspaceId" = Uuid, Path)),
    responses(
        (status = 200, body = Roles),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn roles(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<Json<Roles>, ApiError> {
    let roles = state
        .workspaces
        .roles(inside.actor(), inside.workspace)
        .await?;
    let items = roles
        .into_iter()
        .map(|role| Role {
            id: role.id.to_string(),
            permissions: names(role.permissions),
            member_count: role.members,
            custom: role.custom.map(|custom| CustomRole {
                name: custom.name,
                description: custom.description,
                archived: custom.archived,
                version: custom.version,
            }),
        })
        .collect();
    let permissions = names(Permission::ALL);
    Ok(Json(Roles { items, permissions }))
}

/// Define a role. Needs `tenant.roles.create` and every permission in the role.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/roles",
    params(("workspaceId" = Uuid, Path)),
    request_body = RoleInput,
    responses(
        (status = 201, body = Created),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn create_role(
    State(state): State<AppState>,
    inside: Inside,
    Input(input): Input<RoleInput>,
) -> Result<(StatusCode, Json<Created>), ApiError> {
    let role = NewRole {
        name: input.name,
        description: input.description,
        permissions: input.permissions,
    };
    let id = state
        .workspaces
        .create_role(inside.actor(), inside.workspace, role)
        .await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

/// Change, archive or restore one of the workspace's own roles. Needs
/// `tenant.roles.update` and every permission the role has or gets.
#[utoipa::path(
    put,
    path = "/api/v1/workspaces/{workspaceId}/roles/{roleId}",
    params(("workspaceId" = Uuid, Path), ("roleId" = Uuid, Path)),
    request_body = RoleUpdate,
    responses(
        (status = 204, description = "Changed"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn change_role(
    State(state): State<AppState>,
    inside: Inside,
    Input(input): Input<RoleUpdate>,
) -> Result<StatusCode, ApiError> {
    let change = RoleChange {
        version: input.version,
        archived: input.archived,
        role: NewRole {
            name: input.name,
            description: input.description,
            permissions: input.permissions,
        },
    };
    state
        .workspaces
        .change_role(inside.actor(), inside.workspace, inside.record()?, change)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A member's roles and own permissions. Needs `tenant.roles.read`.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspaceId}/members/{membershipId}/access",
    params(("workspaceId" = Uuid, Path), ("membershipId" = Uuid, Path)),
    responses(
        (status = 200, body = MemberAccess),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn member_access(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<Json<MemberAccess>, ApiError> {
    let access = state
        .workspaces
        .member_access(inside.actor(), inside.workspace, inside.record()?)
        .await?;
    let (mut roles, mut permissions) = (Vec::new(), Vec::new());
    for Grant { right, until } in access.grants {
        match right {
            Right::Role(role) => roles.push(RoleGrant {
                role: role.to_string(),
                expires_at: until,
            }),
            Right::Permission(permission) => permissions.push(PermissionGrant {
                permission: permission.name().to_owned(),
                expires_at: until,
            }),
        }
    }
    Ok(Json(MemberAccess {
        membership_id: access.membership,
        name: access.name,
        status: access.status,
        version: access.version,
        roles,
        permissions,
    }))
}

/// Replace a member's roles and own permissions. Needs `tenant.roles.assign`, and
/// nobody gives or takes what they do not hold. Ownership cannot be moved here.
#[utoipa::path(
    put,
    path = "/api/v1/workspaces/{workspaceId}/members/{membershipId}/access",
    params(("workspaceId" = Uuid, Path), ("membershipId" = Uuid, Path)),
    request_body = AccessInput,
    responses(
        (status = 204, description = "Changed"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn set_member_access(
    State(state): State<AppState>,
    inside: Inside,
    Input(input): Input<AccessInput>,
) -> Result<StatusCode, ApiError> {
    let roles = input.roles.into_iter().map(|grant| {
        Some(Grant {
            right: Right::Role(RoleId::parse(&grant.role)?),
            until: grant.expires_at,
        })
    });
    let roles: Option<Vec<_>> = roles.collect();
    let permissions = input.permissions.into_iter().map(|grant| {
        Some(Grant {
            right: Right::Permission(Permission::from_name(&grant.permission)?),
            until: grant.expires_at,
        })
    });
    let permissions: Option<Vec<_>> = permissions.collect();
    // Checked after the caller's rights, so that a refusal comes first.
    let grants = match (roles, permissions) {
        (Some(roles), Some(permissions)) => Ok(roles.into_iter().chain(permissions).collect()),
        (None, _) => Err(("roles", "NOT_VALID")),
        (_, None) => Err(("permissions", "NOT_VALID")),
    };
    let new = NewAccess {
        version: input.version,
        grants,
    };
    state
        .workspaces
        .set_access(inside.actor(), inside.workspace, inside.record()?, new)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

fn names(permissions: impl IntoIterator<Item = Permission>) -> Vec<&'static str> {
    permissions.into_iter().map(Permission::name).collect()
}

impl From<WorkspaceError> for ApiError {
    fn from(error: WorkspaceError) -> Self {
        match error {
            WorkspaceError::NotFound => Self::NotFound,
            WorkspaceError::NotAllowed => Self::NotAllowed,
            WorkspaceError::NotConfirmed => Self::NotConfirmed,
            WorkspaceError::SecondStepRequired => Self::SecondStepRequired,
            WorkspaceError::ReadOnly => Self::WorkspaceReadOnly,
            WorkspaceError::WrongState => Self::WrongState,
            WorkspaceError::LastOwner => Self::LastOwner,
            WorkspaceError::LinkNotValid => Self::LinkNotValid,
            WorkspaceError::OtherAddress => Self::OtherAddress,
            WorkspaceError::AlreadyMember => Self::AlreadyMember,
            WorkspaceError::Staff => Self::StaffAccount,
            WorkspaceError::Stale => Self::Stale,
            WorkspaceError::Invalid(fields) => Self::Invalid(fields),
            WorkspaceError::TooMany(wait) => Self::too_many(wait),
            WorkspaceError::Database(error) => error.into(),
        }
    }
}
