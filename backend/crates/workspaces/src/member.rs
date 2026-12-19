//! The people of a workspace: finding them, suspending them, and ending their
//! membership. Their roles are in `access.rs`.

use tickevents_audit::{Changes, Event, record};
use tickevents_core::id::TenantId;
use tickevents_tenancy::TenantTx;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    Actor, Need, OwnRole, PAGE, Permission, RoleId, WorkspaceError, Workspaces,
    access::{Grant, columns, grants},
    notice::Notice,
};

/// How exact "last active" is. Without this, every look would write.
const SEEN: Duration = Duration::hours(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberState {
    Active,
    Suspended,
    Ended,
}

impl MemberState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Suspended => "suspended",
            Self::Ended => "ended",
        }
    }
}

/// How the register is sorted.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    #[default]
    Name,
    /// The newest first.
    Joined,
    /// The latest first, then those who were never here.
    LastActive,
}

impl Order {
    fn as_str(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Joined => "joined",
            Self::LastActive => "last_active",
        }
    }
}

#[derive(Debug, Default)]
pub struct MemberFilter {
    /// Part of a name or an email address.
    pub search: Option<String>,
    /// Without one: everyone who has not left.
    pub state: Option<MemberState>,
    pub role: Option<RoleId>,
    pub order: Order,
    /// The last one already seen.
    pub after: Option<Uuid>,
}

#[derive(Debug)]
pub struct Member {
    pub membership: Uuid,
    pub name: String,
    pub email: String,
    /// `active`, `suspended` or `ended`.
    pub status: String,
    pub roles: Vec<OwnRole>,
    pub joined_at: OffsetDateTime,
    pub last_active_at: Option<OffsetDateTime>,
    pub ended_at: Option<OffsetDateTime>,
}

/// A member held still for a change.
struct Target {
    status: String,
    grants: Vec<Grant>,
}

impl Workspaces {
    /// One page of the workspace's people. Who has left is listed only when asked
    /// for, as the workspace last knew them.
    pub async fn members(
        &self,
        actor: Actor,
        tenant: TenantId,
        filter: MemberFilter,
    ) -> Result<Vec<Member>, WorkspaceError> {
        let need = Need::Permission(Permission::MembersRead);
        let (mut tx, _) = self.open(actor, tenant, need).await?;
        let now = self.clock.now();
        let (role, role_id) = filter.role.map_or((None, None), columns);
        // Every order comes down to three ascending values, the last one unique. The
        // place to go on from is worked out again from the member, so that no name is
        // ever part of an address.
        let rows = sqlx::query!(
            r#"WITH people AS (
                   SELECT p.*,
                          CASE $1 WHEN 'joined' THEN -extract(epoch FROM p.joined_at)
                                  WHEN 'last_active' THEN coalesce(-extract(epoch FROM p.last_active_at), 0)
                                  ELSE 0 END AS first_key,
                          CASE $1 WHEN 'name' THEN lower(p.name) ELSE '' END AS second_key
                     FROM (SELECT m.id, m.status, m.joined_at, m.last_active_at, m.ended_at,
                                  CASE m.status WHEN 'ended' THEN m.former_name
                                       ELSE coalesce(u.display_name, concat_ws(' ', u.first_name, u.last_name))
                                       END AS name,
                                  CASE m.status WHEN 'ended' THEN m.former_email ELSE u.email END AS email
                             FROM memberships m LEFT JOIN users u ON u.id = m.user_id) p
               )
               SELECT id, status, joined_at, last_active_at, ended_at, name, email
                 FROM people
                WHERE CASE WHEN $2::text IS NULL THEN status <> 'ended' ELSE status = $2 END
                  AND ($3::text IS NULL
                       OR strpos(lower(name), lower($3)) > 0 OR strpos(lower(email), lower($3)) > 0)
                  AND (num_nonnulls($4::text, $5::uuid) = 0 OR EXISTS (
                       SELECT 1 FROM membership_roles r
                        WHERE r.membership_id = people.id AND (r.role = $4 OR r.role_id = $5)
                          AND (r.expires_at IS NULL OR r.expires_at > $6)))
                  AND ($7::uuid IS NULL OR (first_key, second_key, id) >
                       (SELECT first_key, second_key, id FROM people WHERE id = $7))
                ORDER BY first_key, second_key, id
                LIMIT $8"#,
            filter.order.as_str(),
            filter.state.map(MemberState::as_str),
            filter.search.as_deref().map(str::trim),
            role,
            role_id,
            now,
            filter.after,
            i64::try_from(PAGE).unwrap_or(i64::MAX),
        )
        .fetch_all(tx.connection())
        .await?;
        let mut members: Vec<_> = rows
            .into_iter()
            .map(|row| Member {
                membership: row.id,
                name: row.name.unwrap_or_default(),
                email: row.email.unwrap_or_default(),
                status: row.status,
                roles: Vec::new(),
                joined_at: row.joined_at,
                last_active_at: row.last_active_at,
                ended_at: row.ended_at,
            })
            .collect();

        let ids: Vec<_> = members.iter().map(|member| member.membership).collect();
        let roles = sqlx::query!(
            r#"SELECT r.membership_id, r.role, r.role_id, c.name AS "name?"
                 FROM membership_roles r
                 LEFT JOIN roles c ON c.tenant_id = r.tenant_id AND c.id = r.role_id
                WHERE r.membership_id = ANY ($1) AND (r.expires_at IS NULL OR r.expires_at > $2)
                ORDER BY r.id"#,
            &ids,
            now,
        )
        .fetch_all(tx.connection())
        .await?;
        for row in roles {
            let id = RoleId::from_columns(row.role.as_deref(), row.role_id);
            let member = members
                .iter_mut()
                .find(|member| member.membership == row.membership_id);
            if let (Some(id), Some(member)) = (id, member) {
                let name = row.name;
                member.roles.push(OwnRole { id, name });
            }
        }
        Ok(members)
    }

    /// Keeps the member out from their next request. They keep their roles for when
    /// they are restored.
    pub async fn suspend(
        &self,
        actor: Actor,
        tenant: TenantId,
        membership: Uuid,
        reason: Option<&str>,
    ) -> Result<(), WorkspaceError> {
        let permission = Permission::MembersSuspend;
        let (mut tx, target) = self
            .member_to_change(actor, tenant, membership, permission)
            .await?;
        let reason = checked_reason(reason)?;
        if target.status != "active" {
            return Err(WorkspaceError::Stale);
        }
        set_status(&mut tx, membership, MemberState::Suspended).await?;
        let about = ("membership", membership);
        let event = self.event(actor, "member.suspended", about, Changes::none());
        record(&mut tx, Event { reason, ..event }).await?;
        self.notify(&mut tx, actor, Notice::MemberSuspended { membership })
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Lets a suspended member in again, with the roles they had.
    pub async fn restore(
        &self,
        actor: Actor,
        tenant: TenantId,
        membership: Uuid,
    ) -> Result<(), WorkspaceError> {
        let permission = Permission::MembersSuspend;
        let (mut tx, target) = self
            .member_to_change(actor, tenant, membership, permission)
            .await?;
        if target.status != "suspended" {
            return Err(WorkspaceError::Stale);
        }
        set_status(&mut tx, membership, MemberState::Active).await?;
        let about = ("membership", membership);
        let event = self.event(actor, "member.restored", about, Changes::none());
        record(&mut tx, event).await?;
        self.notify(&mut tx, actor, Notice::MemberRestored { membership })
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Ends someone's membership and everything it allowed. The records stay, and
    /// the person can be invited again.
    pub async fn remove(
        &self,
        actor: Actor,
        tenant: TenantId,
        membership: Uuid,
        reason: Option<&str>,
    ) -> Result<(), WorkspaceError> {
        let permission = Permission::MembersRevoke;
        let (mut tx, target) = self
            .member_to_change(actor, tenant, membership, permission)
            .await?;
        let reason = checked_reason(reason)?;
        self.end(&mut tx, membership).await?;
        let (about, changes) = (("membership", membership), had(&target.grants));
        let event = self.event(actor, "member.removed", about, changes);
        record(&mut tx, Event { reason, ..event }).await?;
        self.notify(&mut tx, actor, Notice::MemberRemoved { membership })
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Ends one's own membership. The last owner cannot.
    pub async fn leave(&self, actor: Actor, tenant: TenantId) -> Result<(), WorkspaceError> {
        let (mut tx, own) = self.open(actor, tenant, Need::Membership).await?;
        if tx.is_read_only() {
            return Err(WorkspaceError::ReadOnly);
        }
        if !actor.confirmed {
            return Err(WorkspaceError::NotConfirmed);
        }
        let membership = tx.membership();
        if own.is_owner() {
            // One at a time, so that two owners cannot both leave it to the other.
            sqlx::query_scalar!("SELECT id FROM tenants WHERE id = $1 FOR UPDATE", tenant.0)
                .fetch_one(tx.connection())
                .await?;
            let others = sqlx::query_scalar!(
                r#"SELECT EXISTS (
                       SELECT 1 FROM membership_roles r
                         JOIN memberships m ON m.tenant_id = r.tenant_id AND m.id = r.membership_id
                         JOIN users u ON u.id = m.user_id
                        WHERE r.role = 'owner' AND m.status = 'active' AND u.status = 'active'
                          AND m.id <> $1) AS "found!""#,
                membership,
            )
            .fetch_one(tx.connection())
            .await?;
            if !others {
                return Err(WorkspaceError::LastOwner);
            }
        }
        let grants = grants(tx.connection(), membership, self.clock.now()).await?;
        self.end(&mut tx, membership).await?;
        let (about, changes) = (("membership", membership), had(&grants));
        let left = self.event(actor, "member.left", about, changes);
        record(&mut tx, left).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Opens the workspace and holds the member still, if this person may change
    /// anything about them.
    ///
    /// The rules are those for taking away what the member has: nobody acts on
    /// someone who holds more than they do, only an owner acts on an administrator,
    /// and nobody on an owner. One's own membership ends only by leaving.
    async fn member_to_change(
        &self,
        actor: Actor,
        tenant: TenantId,
        membership: Uuid,
        permission: Permission,
    ) -> Result<(TenantTx, Target), WorkspaceError> {
        let need = Need::Permission(permission);
        let (mut tx, own) = self.open(actor, tenant, need).await?;
        let status = sqlx::query_scalar!(
            "SELECT status FROM memberships WHERE id = $1 AND status <> 'ended' FOR UPDATE",
            membership,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(WorkspaceError::NotFound)?;
        if membership == tx.membership() {
            return Err(WorkspaceError::NotAllowed);
        }
        let grants = grants(tx.connection(), membership, self.clock.now()).await?;
        own.check_taking(tx.connection(), &grants).await?;
        Ok((tx, Target { status, grants }))
    }

    async fn end(&self, tx: &mut TenantTx, membership: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "UPDATE memberships m
                SET status = 'ended', ended_at = $2, former_email = u.email,
                    former_name = coalesce(u.display_name, concat_ws(' ', u.first_name, u.last_name)),
                    access_version = m.access_version + 1, updated_at = now()
               FROM users u
              WHERE m.id = $1 AND u.id = m.user_id",
            membership,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        sqlx::query!(
            "DELETE FROM membership_roles WHERE membership_id = $1",
            membership,
        )
        .execute(tx.connection())
        .await?;
        sqlx::query!(
            "DELETE FROM membership_permissions WHERE membership_id = $1",
            membership,
        )
        .execute(tx.connection())
        .await?;
        Ok(())
    }
}

/// Remembers that the member was here.
pub(crate) async fn seen(tx: &mut TenantTx, now: OffsetDateTime) -> Result<(), sqlx::Error> {
    let membership = tx.membership();
    sqlx::query!(
        "UPDATE memberships SET last_active_at = $2
          WHERE id = $1 AND (last_active_at IS NULL OR last_active_at <= $3)",
        membership,
        now,
        now - SEEN,
    )
    .execute(tx.connection())
    .await?;
    Ok(())
}

async fn set_status(
    tx: &mut TenantTx,
    membership: Uuid,
    status: MemberState,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE memberships SET status = $2, updated_at = now() WHERE id = $1",
        membership,
        status.as_str(),
    )
    .execute(tx.connection())
    .await?;
    Ok(())
}

/// What a membership allowed when it ended.
fn had(grants: &[Grant]) -> Changes {
    let grants: Vec<_> = grants.iter().map(Grant::describe).collect();
    Changes::none().field("access", grants, Vec::<String>::new())
}

fn checked_reason(reason: Option<&str>) -> Result<Option<&str>, WorkspaceError> {
    let reason = reason.map(str::trim).filter(|reason| !reason.is_empty());
    let Some(text) = reason else {
        return Ok(None);
    };
    let code = if text.chars().count() > 1000 {
        "TOO_LONG"
    } else if text.contains(|c: char| c.is_control() && c != '\n') {
        "NOT_VALID"
    } else {
        return Ok(reason);
    };
    Err(WorkspaceError::Invalid(vec![("reason", code)]))
}
