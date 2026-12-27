//! The people of a workspace: its register, invitations, and who is let out.

use axum::{
    Json,
    extract::{Query, State, rejection::QueryRejection},
    http::StatusCode,
};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use tickevents_accounts::Secret;
use tickevents_workspaces::{self as service, PAGE, RoleId};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    AppState,
    caller::{Anyone, Input, Person},
    workspaces::{Created, Inside, OwnRole, actor},
};
use crate::error::{ApiError, Problem};

#[derive(Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) enum MemberState {
    Active,
    Suspended,
    Ended,
}

#[derive(Clone, Copy, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) enum MemberOrder {
    #[default]
    Name,
    Joined,
    LastActive,
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct MemberQuery {
    /// Part of a name or an email address.
    search: Option<String>,
    /// Without it: everyone who has not left.
    #[param(inline)]
    status: Option<MemberState>,
    /// The key of a default role, or the id of one of the workspace's own.
    role: Option<String>,
    /// By name, or the latest first.
    #[serde(default)]
    #[param(inline)]
    sort: MemberOrder,
    /// The last member already seen.
    after: Option<Uuid>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Member {
    membership_id: Uuid,
    name: String,
    email: String,
    #[schema(example = "active")]
    status: String,
    roles: Vec<OwnRole>,
    /// Whether they have two-step sign-in. Only with `tenant.security.read`, and not
    /// for someone who has left.
    #[serde(skip_serializing_if = "Option::is_none")]
    second_step: Option<bool>,
    #[serde(with = "time::serde::rfc3339")]
    joined_at: OffsetDateTime,
    /// To the hour. Absent for someone who never opened the workspace.
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    last_active_at: Option<OffsetDateTime>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    ended_at: Option<OffsetDateTime>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Members {
    items: Vec<Member>,
    /// Whether there may be more. Ask again with the last `membershipId` as `after`.
    more: bool,
}

/// Why, for the workspace's own records.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Reason {
    #[schema(max_length = 1000)]
    reason: Option<String>,
}

#[derive(Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) enum InvitationState {
    Pending,
    Expired,
    Accepted,
    Revoked,
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct InvitationQuery {
    #[param(inline)]
    status: Option<InvitationState>,
    /// The last invitation already seen.
    before: Option<Uuid>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Invitation {
    id: Uuid,
    email: String,
    #[schema(example = "pending")]
    status: String,
    roles: Vec<OwnRole>,
    /// The name of whoever sent it last.
    invited_by: String,
    /// Tick'Events sent it, as it set up the workspace for its owner (D-291). Then
    /// `invitedBy` is empty.
    from_platform: bool,
    #[serde(with = "time::serde::rfc3339")]
    sent_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    expires_at: OffsetDateTime,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Invitations {
    items: Vec<Invitation>,
    /// Whether there may be more. Ask again with the last `id` as `before`.
    more: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewInvitation {
    #[schema(max_length = 254)]
    email: String,
    /// Keys of default roles, or ids of the workspace's own.
    #[schema(example = json!(["event_manager"]))]
    roles: Vec<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct InvitationLink {
    /// The value after `#` in the link.
    #[schema(value_type = String)]
    token: SecretString,
}

impl InvitationLink {
    pub(super) fn hash(&self) -> Result<[u8; 32], ApiError> {
        let secret: Result<Secret, ()> = self.token.expose_secret().parse();
        Ok(secret.map_err(|()| ApiError::LinkNotValid)?.hash())
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct OpenInvitation {
    workspace_name: String,
    /// The address an account needs to accept it.
    email: String,
    #[serde(with = "time::serde::rfc3339")]
    expires_at: OffsetDateTime,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Joined {
    workspace_id: Uuid,
}

/// The workspace's people, 50 at a time. Needs `tenant.members.read`.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspaceId}/members",
    params(("workspaceId" = Uuid, Path), MemberQuery),
    responses(
        (status = 200, body = Members),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn members(
    State(state): State<AppState>,
    inside: Inside,
    query: Result<Query<MemberQuery>, QueryRejection>,
) -> Result<Json<Members>, ApiError> {
    let Query(query) = query.map_err(|_| ApiError::Malformed)?;
    let role = query
        .role
        .map(|role| RoleId::parse(&role).ok_or(ApiError::Malformed));
    let filter = service::MemberFilter {
        search: query.search,
        state: query.status.map(|status| match status {
            MemberState::Active => service::MemberState::Active,
            MemberState::Suspended => service::MemberState::Suspended,
            MemberState::Ended => service::MemberState::Ended,
        }),
        role: role.transpose()?,
        order: match query.sort {
            MemberOrder::Name => service::Order::Name,
            MemberOrder::Joined => service::Order::Joined,
            MemberOrder::LastActive => service::Order::LastActive,
        },
        after: query.after,
    };
    let members = state
        .workspaces
        .members(inside.actor(), inside.workspace, filter)
        .await?;
    Ok(Json(Members {
        more: members.len() == PAGE,
        items: members
            .into_iter()
            .map(|member| Member {
                membership_id: member.membership,
                name: member.name,
                email: member.email,
                status: member.status,
                roles: member.roles.into_iter().map(OwnRole::from).collect(),
                second_step: member.second_step,
                joined_at: member.joined_at,
                last_active_at: member.last_active_at,
                ended_at: member.ended_at,
            })
            .collect(),
    }))
}

/// Keep a member out, from their next request, without taking their roles. Needs
/// `tenant.members.suspend` and everything the member may do.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/members/{membershipId}/suspend",
    params(("workspaceId" = Uuid, Path), ("membershipId" = Uuid, Path)),
    request_body = Reason,
    responses(
        (status = 204, description = "Suspended"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn suspend(
    State(state): State<AppState>,
    inside: Inside,
    Input(input): Input<Reason>,
) -> Result<StatusCode, ApiError> {
    let reason = input.reason.as_deref();
    state
        .workspaces
        .suspend(inside.actor(), inside.workspace, inside.record()?, reason)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Let a suspended member in again, with the roles they had. Needs
/// `tenant.members.suspend` and everything the member may do.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/members/{membershipId}/restore",
    params(("workspaceId" = Uuid, Path), ("membershipId" = Uuid, Path)),
    responses(
        (status = 204, description = "Restored"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn restore(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<StatusCode, ApiError> {
    state
        .workspaces
        .restore(inside.actor(), inside.workspace, inside.record()?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// End a membership and everything it allowed. Records stay. Needs
/// `tenant.members.revoke` and everything the member may do.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/members/{membershipId}/remove",
    params(("workspaceId" = Uuid, Path), ("membershipId" = Uuid, Path)),
    request_body = Reason,
    responses(
        (status = 204, description = "Removed"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn remove(
    State(state): State<AppState>,
    inside: Inside,
    Input(input): Input<Reason>,
) -> Result<StatusCode, ApiError> {
    let reason = input.reason.as_deref();
    state
        .workspaces
        .remove(inside.actor(), inside.workspace, inside.record()?, reason)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Leave a workspace. Every member may, except the last owner.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/leave",
    params(("workspaceId" = Uuid, Path)),
    responses(
        (status = 204, description = "No longer a member"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn leave(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<StatusCode, ApiError> {
    state
        .workspaces
        .leave(inside.actor(), inside.workspace)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The workspace's invitations, newest first, 50 at a time. Needs
/// `tenant.members.read`.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspaceId}/invitations",
    params(("workspaceId" = Uuid, Path), InvitationQuery),
    responses(
        (status = 200, body = Invitations),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn invitations(
    State(state): State<AppState>,
    inside: Inside,
    query: Result<Query<InvitationQuery>, QueryRejection>,
) -> Result<Json<Invitations>, ApiError> {
    let Query(query) = query.map_err(|_| ApiError::Malformed)?;
    let status = query.status.map(|status| match status {
        InvitationState::Pending => service::InvitationState::Pending,
        InvitationState::Expired => service::InvitationState::Expired,
        InvitationState::Accepted => service::InvitationState::Accepted,
        InvitationState::Revoked => service::InvitationState::Revoked,
    });
    let invitations = state
        .workspaces
        .invitations(inside.actor(), inside.workspace, status, query.before)
        .await?;
    Ok(Json(Invitations {
        more: invitations.len() == PAGE,
        items: invitations
            .into_iter()
            .map(|invitation| Invitation {
                id: invitation.id,
                email: invitation.email,
                status: invitation.status,
                roles: invitation.roles.into_iter().map(OwnRole::from).collect(),
                invited_by: invitation.invited_by,
                from_platform: invitation.from_platform,
                sent_at: invitation.sent_at,
                expires_at: invitation.expires_at,
            })
            .collect(),
    }))
}

/// Invite someone by email. Needs `tenant.members.invite` and every permission of
/// the roles offered.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/invitations",
    params(("workspaceId" = Uuid, Path)),
    request_body = NewInvitation,
    responses(
        (status = 201, body = Created),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn invite(
    State(state): State<AppState>,
    inside: Inside,
    Input(input): Input<NewInvitation>,
) -> Result<(StatusCode, Json<Created>), ApiError> {
    let new = service::NewInvitation {
        email: input.email,
        roles: input.roles,
    };
    let id = state
        .workspaces
        .invite(inside.actor(), inside.workspace, new)
        .await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

/// Send an open or expired invitation again, with a new link. Needs what inviting
/// needs.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspaceId}/invitations/{invitationId}/resend",
    params(("workspaceId" = Uuid, Path), ("invitationId" = Uuid, Path)),
    responses(
        (status = 204, description = "Sent again"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn resend(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<StatusCode, ApiError> {
    state
        .workspaces
        .resend(inside.actor(), inside.workspace, inside.record()?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Withdraw an invitation. Its link stops working at once. Needs
/// `tenant.members.invite` and every permission it offers.
#[utoipa::path(
    delete,
    path = "/api/v1/workspaces/{workspaceId}/invitations/{invitationId}",
    params(("workspaceId" = Uuid, Path), ("invitationId" = Uuid, Path)),
    responses(
        (status = 204, description = "Withdrawn"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn revoke_invitation(
    State(state): State<AppState>,
    inside: Inside,
) -> Result<StatusCode, ApiError> {
    state
        .workspaces
        .revoke_invitation(inside.actor(), inside.workspace, inside.record()?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What the link of an invitation offers. Works without signing in, so that the
/// person knows which address to sign in or register with.
#[utoipa::path(
    post,
    path = "/api/v1/invitations/open",
    request_body = InvitationLink,
    responses(
        (status = 200, body = OpenInvitation),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn open_invitation(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Input(input): Input<InvitationLink>,
) -> Result<Json<OpenInvitation>, ApiError> {
    let link = input.hash()?;
    let invitation = state
        .workspaces
        .open_invitation(&caller.address, &link)
        .await?;
    Ok(Json(OpenInvitation {
        workspace_name: invitation.workspace,
        email: invitation.email,
        expires_at: invitation.expires_at,
    }))
}

/// Join the workspace that the link leads to. Only for the account with the invited
/// address.
#[utoipa::path(
    post,
    path = "/api/v1/invitations/accept",
    request_body = InvitationLink,
    responses(
        (status = 200, body = Joined),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn accept_invitation(
    State(state): State<AppState>,
    Person(person): Person,
    Input(input): Input<InvitationLink>,
) -> Result<Json<Joined>, ApiError> {
    let link = input.hash()?;
    let workspace_id = state.workspaces.accept(actor(person), &link).await?;
    Ok(Json(Joined { workspace_id }))
}
