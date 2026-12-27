//! Inviting people by email.
//!
//! The link in the email is not enough to get in: whoever opens it must be signed
//! in with the invited address, which their account has proved. And the sender must
//! still be allowed to give what they offered. An invitation without a sender comes
//! from Tick'Events, which set up the workspace for its owner (migration 0019, D-291).

use std::collections::BTreeSet;

use sqlx::PgConnection;
use tickevents_audit::{Changes, record};
use tickevents_core::id::{TenantId, UserId};
use tickevents_email::Address;
use tickevents_limits::Quota;
use tickevents_tenancy::{AccessError, InvitedTx, TenantTx};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    Actor, Need, OwnRole, PAGE, Permission, RoleId, WorkspaceError, Workspaces,
    access::{Access, Grant, Right, columns},
    notice::Notice,
};

/// How long an invitation can be accepted.
pub const INVITED: Duration = Duration::days(7);

/// Invitations one person sends.
const SEND: Quota = Quota {
    scope: "invitation.person",
    limit: 100,
    per: Duration::DAY,
};
/// Of those, how many reach the same address, and how often one is sent again.
const SEND_TO_ONE: Quota = Quota {
    scope: "invitation.email",
    limit: 5,
    per: Duration::DAY,
};
/// Opening links. They cannot be guessed; this limits the work caused.
const OPEN: Quota = Quota {
    scope: "invitation.open",
    limit: 300,
    per: Duration::HOUR,
};

#[derive(Debug)]
pub struct NewInvitation {
    pub email: String,
    /// Keys of default roles, or ids of the workspace's own.
    pub roles: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvitationState {
    Pending,
    Expired,
    Accepted,
    Revoked,
}

impl InvitationState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Expired => "expired",
            Self::Accepted => "accepted",
            Self::Revoked => "revoked",
        }
    }
}

/// An invitation, for someone who may see the workspace's people.
#[derive(Debug)]
pub struct Invitation {
    pub id: Uuid,
    pub email: String,
    /// `pending`, `expired`, `accepted` or `revoked`.
    pub status: String,
    pub roles: Vec<OwnRole>,
    /// Who sent it last; empty when they have no name.
    pub invited_by: String,
    /// Tick'Events sent it, as it set up the workspace for its owner.
    pub from_platform: bool,
    pub sent_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
}

/// An invitation, for whoever holds its link.
#[derive(Debug)]
pub struct OpenInvitation {
    pub workspace: String,
    /// The address an account needs to accept it.
    pub email: String,
    pub expires_at: OffsetDateTime,
}

/// One that can be accepted now.
struct Valid {
    email: String,
    expires_at: OffsetDateTime,
    grants: Vec<Grant>,
}

/// Saves what the link of an email holds, and answers the invited address. Nothing
/// if the invitation can no longer be accepted: then no email is needed either.
pub async fn add_link(
    connection: &mut PgConnection,
    invitation: Uuid,
    hash: &[u8; 32],
    id: Uuid,
    now: OffsetDateTime,
) -> Result<Option<String>, sqlx::Error> {
    // Locked, so that it is not withdrawn at this moment and leaves the link behind.
    let found = sqlx::query!(
        "SELECT tenant_id, email FROM invitations
          WHERE id = $1 AND status = 'pending' AND expires_at > $2 FOR UPDATE",
        invitation,
        now,
    )
    .fetch_optional(&mut *connection)
    .await?;
    let Some(found) = found else {
        return Ok(None);
    };
    sqlx::query!(
        "INSERT INTO invitation_links (id, tenant_id, invitation_id, secret_hash)
         VALUES ($1, $2, $3, $4)",
        id,
        found.tenant_id,
        invitation,
        &hash[..],
    )
    .execute(connection)
    .await?;
    Ok(Some(found.email))
}

impl Workspaces {
    /// Invites an address. Nobody offers what they could not give to a member.
    pub async fn invite(
        &self,
        actor: Actor,
        tenant: TenantId,
        new: NewInvitation,
    ) -> Result<Uuid, WorkspaceError> {
        let need = Need::Permission(Permission::MembersInvite);
        // Opened twice: whoever may not invite hears that first, and no transaction
        // waits while the attempt is counted.
        self.open(actor, tenant, need).await?;
        let email = new.email.trim();
        let mut problems = Vec::new();
        if email.parse::<Address>().is_err() {
            problems.push(("email", "NOT_VALID"));
        }
        let roles: Option<BTreeSet<_>> = new.roles.iter().map(|id| RoleId::parse(id)).collect();
        if roles.is_none() {
            problems.push(("roles", "NOT_VALID"));
        }
        let (Some(roles), true) = (roles, problems.is_empty()) else {
            return Err(WorkspaceError::Invalid(problems));
        };
        self.count_sending(actor, &email.to_lowercase()).await?;

        let (mut tx, own) = self.open(actor, tenant, need).await?;
        let offered: Vec<_> = roles.iter().copied().map(offer).collect();
        own.check_giving(tx.connection(), &offered).await?;
        let known = sqlx::query_scalar!(
            r#"SELECT EXISTS (
                   SELECT 1 FROM memberships m JOIN users u ON u.id = m.user_id
                    WHERE lower(u.email) = lower($1) AND m.status <> 'ended') AS "found!""#,
            email,
        )
        .fetch_one(tx.connection())
        .await?;
        if known {
            return Err(WorkspaceError::Invalid(vec![("email", "ALREADY_MEMBER")]));
        }

        let (id, now, sender) = (self.ids.next_id(), self.clock.now(), tx.membership());
        let added = sqlx::query!(
            "INSERT INTO invitations (id, tenant_id, email, invited_by, sent_at, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT DO NOTHING",
            id,
            tenant.0,
            email,
            sender,
            now,
            now + INVITED,
        )
        .execute(tx.connection())
        .await?;
        if added.rows_affected() == 0 {
            return Err(WorkspaceError::Invalid(vec![("email", "ALREADY_INVITED")]));
        }
        for role in roles {
            let (key, role) = columns(role);
            sqlx::query!(
                "INSERT INTO invitation_roles (id, tenant_id, invitation_id, role, role_id)
                 VALUES ($1, $2, $3, $4, $5)",
                self.ids.next_id(),
                tenant.0,
                id,
                key,
                role,
            )
            .execute(tx.connection())
            .await?;
        }
        // The address stays out of the trail. The invitation has it.
        let changes = Changes::none().field("access", Vec::<String>::new(), describe(&offered));
        let sent = self.event(actor, "invitation.sent", ("invitation", id), changes);
        record(&mut tx, sent).await?;
        self.notify(&mut tx, actor, Notice::Invitation { invitation: id })
            .await?;
        tx.commit().await?;
        Ok(id)
    }

    /// The newest first. `before` is the last one already seen.
    pub async fn invitations(
        &self,
        actor: Actor,
        tenant: TenantId,
        state: Option<InvitationState>,
        before: Option<Uuid>,
    ) -> Result<Vec<Invitation>, WorkspaceError> {
        let need = Need::Permission(Permission::MembersRead);
        let (mut tx, _) = self.open(actor, tenant, need).await?;
        let rows = sqlx::query!(
            r#"SELECT i.id, i.email, i.status AS "status!", i.sent_at, i.expires_at,
                      i.invited_by IS NULL AS "from_platform!",
                      member_name(m.status, m.former_name, u.display_name, u.first_name, u.last_name) AS sender
                 FROM (SELECT id, email, invited_by, sent_at, expires_at,
                              CASE WHEN status = 'pending' AND expires_at <= $1 THEN 'expired'
                                   ELSE status END AS status
                         FROM invitations) i
                 LEFT JOIN memberships m ON m.id = i.invited_by
                 LEFT JOIN users u ON u.id = m.user_id
                WHERE ($2::text IS NULL OR i.status = $2) AND ($3::uuid IS NULL OR i.id < $3)
                ORDER BY i.id DESC LIMIT $4"#,
            self.clock.now(),
            state.map(InvitationState::as_str),
            before,
            i64::try_from(PAGE).unwrap_or(i64::MAX),
        )
        .fetch_all(tx.connection())
        .await?;
        let mut items: Vec<_> = rows
            .into_iter()
            .map(|row| Invitation {
                id: row.id,
                email: row.email,
                status: row.status,
                roles: Vec::new(),
                invited_by: row.sender.unwrap_or_default(),
                from_platform: row.from_platform,
                sent_at: row.sent_at,
                expires_at: row.expires_at,
            })
            .collect();

        let ids: Vec<_> = items.iter().map(|item| item.id).collect();
        let roles = sqlx::query!(
            r#"SELECT r.invitation_id, r.role, r.role_id, c.name AS "name?"
                 FROM invitation_roles r
                 LEFT JOIN roles c ON c.tenant_id = r.tenant_id AND c.id = r.role_id
                WHERE r.invitation_id = ANY ($1) ORDER BY r.id"#,
            &ids,
        )
        .fetch_all(tx.connection())
        .await?;
        for row in roles {
            let id = RoleId::from_columns(row.role.as_deref(), row.role_id);
            let item = items.iter_mut().find(|item| item.id == row.invitation_id);
            if let (Some(id), Some(item)) = (id, item) {
                let name = row.name;
                item.roles.push(OwnRole { id, name });
            }
        }
        Ok(items)
    }

    /// Sends an open or expired invitation again, with a new link and the full time.
    /// From now on it depends on this sender, so they too must be able to give what
    /// it offers.
    pub async fn resend(
        &self,
        actor: Actor,
        tenant: TenantId,
        invitation: Uuid,
    ) -> Result<(), WorkspaceError> {
        let need = Need::Permission(Permission::MembersInvite);
        // Twice, as above.
        self.open(actor, tenant, need).await?;
        self.count_sending(actor, &invitation.to_string()).await?;
        let (mut tx, own) = self.open(actor, tenant, need).await?;
        let offered = lock_pending(&mut tx, invitation).await?;
        own.check_giving(tx.connection(), &offered).await?;
        let (now, sender) = (self.clock.now(), tx.membership());
        sqlx::query!(
            "UPDATE invitations SET invited_by = $2, sent_at = $3, expires_at = $4, updated_at = now()
              WHERE id = $1",
            invitation,
            sender,
            now,
            now + INVITED,
        )
        .execute(tx.connection())
        .await?;
        drop_links(tx.connection(), invitation).await?;
        let about = ("invitation", invitation);
        let resent = self.event(actor, "invitation.resent", about, Changes::none());
        record(&mut tx, resent).await?;
        self.notify(&mut tx, actor, Notice::Invitation { invitation })
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Withdraws an invitation. Its link stops working at once.
    pub async fn revoke_invitation(
        &self,
        actor: Actor,
        tenant: TenantId,
        invitation: Uuid,
    ) -> Result<(), WorkspaceError> {
        let need = Need::Permission(Permission::MembersInvite);
        let (mut tx, own) = self.open(actor, tenant, need).await?;
        let offered = lock_pending(&mut tx, invitation).await?;
        own.check_taking(tx.connection(), &offered).await?;
        sqlx::query!(
            "UPDATE invitations SET status = 'revoked', updated_at = now() WHERE id = $1",
            invitation,
        )
        .execute(tx.connection())
        .await?;
        drop_links(tx.connection(), invitation).await?;
        let about = ("invitation", invitation);
        let revoked = self.event(actor, "invitation.revoked", about, Changes::none());
        record(&mut tx, revoked).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn count_sending(&self, actor: Actor, to: &str) -> Result<(), WorkspaceError> {
        let person = actor.user.0;
        self.use_quota(SEND, &person.to_string()).await?;
        self.use_quota(SEND_TO_ONE, &format!("{person} {to}")).await
    }

    /// What a link offers, for whoever holds it. `address` is the network address
    /// it is asked from.
    pub async fn open_invitation(
        &self,
        address: &str,
        link: &[u8; 32],
    ) -> Result<OpenInvitation, WorkspaceError> {
        self.use_quota(OPEN, address).await?;
        let (mut tx, valid) = self.valid(link, None).await?;
        let tenant = tx.tenant().0;
        let workspace = sqlx::query_scalar!("SELECT name FROM tenants WHERE id = $1", tenant)
            .fetch_one(tx.connection())
            .await?;
        Ok(OpenInvitation {
            workspace,
            email: valid.email,
            expires_at: valid.expires_at,
        })
    }

    /// Joins the workspace, and answers which one it is. The person must have the
    /// invited address, confirmed, as their own, and two-step sign-in (D-288).
    pub async fn accept(&self, actor: Actor, link: &[u8; 32]) -> Result<Uuid, WorkspaceError> {
        self.use_quota(OPEN, &actor.user.0.to_string()).await?;
        let (mut tx, valid) = self.valid(link, Some(actor.user)).await?;
        let invitation = tx.invitation();
        let own = sqlx::query_scalar!(
            r#"SELECT EXISTS (
                   SELECT 1 FROM users
                    WHERE id = $1 AND lower(email) = lower($2) AND status = 'active'
                      AND email_verified_at IS NOT NULL) AS "own!""#,
            actor.user.0,
            valid.email,
        )
        .fetch_one(tx.connection())
        .await?;
        if !own {
            return Err(WorkspaceError::OtherAddress);
        }
        if !crate::has_second_step(tx.connection(), actor.user).await? {
            return Err(WorkspaceError::SecondStepRequired);
        }
        let mut tx = tx
            .join(actor.user, self.ids.next_id())
            .await?
            .ok_or(WorkspaceError::AlreadyMember)?;
        let membership = tx.membership();
        for grant in &valid.grants {
            self.add(&mut tx, membership, grant).await?;
        }
        sqlx::query!(
            "UPDATE invitations SET status = 'accepted', membership_id = $2, updated_at = now()
              WHERE id = $1",
            invitation,
            membership,
        )
        .execute(tx.connection())
        .await?;
        drop_links(tx.connection(), invitation).await?;
        let changes = Changes::none()
            .field("access", Vec::<String>::new(), describe(&valid.grants))
            .field("invitation", None::<&str>, invitation.to_string());
        let joined = self.event(actor, "member.joined", ("membership", membership), changes);
        record(&mut tx, joined).await?;
        let workspace = tx.tenant().0;
        tx.commit().await?;
        Ok(workspace)
    }

    /// The invitation of a link, held still, if it can be accepted at this moment.
    async fn valid(
        &self,
        link: &[u8; 32],
        user: Option<UserId>,
    ) -> Result<(InvitedTx, Valid), WorkspaceError> {
        let mut tx =
            InvitedTx::begin(&self.pool, link, user)
                .await
                .map_err(|error| match error {
                    AccessError::NotFound => WorkspaceError::LinkNotValid,
                    other => other.into(),
                })?;
        let (invitation, now) = (tx.invitation(), self.clock.now());
        let connection = tx.connection();
        let found = sqlx::query!(
            "SELECT email, invited_by, expires_at FROM invitations
              WHERE id = $1 AND status = 'pending' AND expires_at > $2 FOR UPDATE",
            invitation,
            now,
        )
        .fetch_optional(&mut *connection)
        .await?
        .ok_or(WorkspaceError::LinkNotValid)?;

        let grants = offered(connection, invitation).await?;
        let valid = Valid {
            email: found.email,
            expires_at: found.expires_at,
            grants,
        };
        // Tick'Events set up the workspace for this owner. Staff replace the invitation
        // with the workspace held, so it is the one in force.
        let Some(invited_by) = found.invited_by else {
            return Ok((tx, valid));
        };
        // The sender may have left, been suspended or lost a right since. Locked, so
        // that this cannot happen while someone joins on their word.
        let sender = sqlx::query_scalar!(
            "SELECT m.id FROM memberships m JOIN users u ON u.id = m.user_id
              WHERE m.id = $1 AND m.status = 'active' AND u.status = 'active' FOR SHARE OF m",
            invited_by,
        )
        .fetch_optional(&mut *connection)
        .await?
        .ok_or(WorkspaceError::LinkNotValid)?;
        let sender = Access::load(connection, sender, now).await?;
        if !sender.allows(Permission::MembersInvite) {
            return Err(WorkspaceError::LinkNotValid);
        }
        sender
            .check_giving(connection, &valid.grants)
            .await
            .map_err(|error| match error {
                WorkspaceError::Database(error) => error.into(),
                _ => WorkspaceError::LinkNotValid,
            })?;
        Ok((tx, valid))
    }
}

/// Invited people get their roles without an end.
fn offer(role: RoleId) -> Grant {
    Grant {
        right: Right::Role(role),
        until: None,
    }
}

fn describe(grants: &[Grant]) -> Vec<String> {
    grants.iter().map(Grant::describe).collect()
}

async fn offered(
    connection: &mut PgConnection,
    invitation: Uuid,
) -> Result<Vec<Grant>, sqlx::Error> {
    let roles = sqlx::query!(
        "SELECT role, role_id FROM invitation_roles WHERE invitation_id = $1 ORDER BY id",
        invitation,
    )
    .fetch_all(connection)
    .await?;
    Ok(roles
        .into_iter()
        .filter_map(|row| RoleId::from_columns(row.role.as_deref(), row.role_id))
        .map(offer)
        .collect())
}

/// Holds an invitation that nobody has accepted yet, and answers what it offers.
async fn lock_pending(tx: &mut TenantTx, invitation: Uuid) -> Result<Vec<Grant>, WorkspaceError> {
    let status = sqlx::query_scalar!(
        "SELECT status FROM invitations WHERE id = $1 FOR UPDATE",
        invitation,
    )
    .fetch_optional(tx.connection())
    .await?
    .ok_or(WorkspaceError::NotFound)?;
    if status != "pending" {
        return Err(WorkspaceError::Stale);
    }
    Ok(offered(tx.connection(), invitation).await?)
}

async fn drop_links(connection: &mut PgConnection, invitation: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM invitation_links WHERE invitation_id = $1",
        invitation,
    )
    .execute(connection)
    .await?;
    Ok(())
}
