//! What a member may do: roles and single rights, each possibly with an end.
//!
//! A member's permissions are the union of everything given to them. Nothing
//! takes away, and what nothing gives is refused.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

use sqlx::PgConnection;
use tickevents_audit::{Changes, record};
use tickevents_core::id::TenantId;
use tickevents_tenancy::TenantTx;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

use crate::{Actor, DefaultRole, Need, Permission, WorkspaceError, Workspaces, notice::Notice};

/// A default role, written as its key, or one of the workspace's own, by id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoleId {
    Default(DefaultRole),
    Custom(Uuid),
}

impl RoleId {
    pub fn parse(text: &str) -> Option<Self> {
        DefaultRole::from_key(text)
            .map(Self::Default)
            .or_else(|| text.parse().ok().map(Self::Custom))
    }

    /// Nothing for a role that this version of the code does not know: it grants
    /// nothing.
    pub(crate) fn from_columns(key: Option<&str>, id: Option<Uuid>) -> Option<Self> {
        id.map(Self::Custom)
            .or_else(|| DefaultRole::from_key(key?).map(Self::Default))
    }
}

impl fmt::Display for RoleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Default(role) => f.write_str(role.key()),
            Self::Custom(id) => id.fmt(f),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Right {
    Role(RoleId),
    Permission(Permission),
}

/// Something given to one member. `until` is absent when it has no end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Grant {
    pub right: Right,
    pub until: Option<OffsetDateTime>,
}

impl Grant {
    fn is_senior(&self) -> bool {
        matches!(self.right, Right::Role(RoleId::Default(role)) if role.is_senior())
    }

    fn is_ownership(&self) -> bool {
        self.right == Right::Role(RoleId::Default(DefaultRole::Owner))
    }

    pub(crate) fn describe(&self) -> String {
        let right = match self.right {
            Right::Role(role) => format!("role {role}"),
            Right::Permission(permission) => permission.name().to_owned(),
        };
        match self.until.and_then(|end| end.format(&Rfc3339).ok()) {
            Some(end) => format!("{right} until {end}"),
            None => right,
        }
    }
}

/// What one member has, for someone who may see it.
#[derive(Debug)]
pub struct MemberAccess {
    pub membership: Uuid,
    /// As the workspace calls them, so that a page about them can say who it is.
    pub name: String,
    /// `active` or `suspended`. Someone who left has no access to show.
    pub status: String,
    pub version: i32,
    pub grants: Vec<Grant>,
}

/// Everything a member should have. Replaces what they had.
#[derive(Debug)]
pub struct NewAccess {
    pub version: i32,
    /// Or the field that could not be read. Reported only to someone who may
    /// change access at all.
    pub grants: Result<Vec<Grant>, (&'static str, &'static str)>,
}

/// What a member may do at this moment.
pub(crate) struct Access {
    grants: Vec<Grant>,
    /// Each permission with the latest end of everything that gives it.
    held: BTreeMap<Permission, Option<OffsetDateTime>>,
}

impl Access {
    pub async fn load(
        connection: &mut PgConnection,
        membership: Uuid,
        now: OffsetDateTime,
    ) -> Result<Self, sqlx::Error> {
        let mut held = BTreeMap::new();
        let grants = grants(connection, membership, now).await?;
        for grant in &grants {
            for permission in permissions_of(connection, grant.right, true).await? {
                held.entry(permission)
                    .and_modify(|end| *end = later(*end, grant.until))
                    .or_insert(grant.until);
            }
        }
        Ok(Self { grants, held })
    }

    pub fn allows(&self, permission: Permission) -> bool {
        self.held.contains_key(&permission)
    }

    pub fn permissions(&self) -> Vec<Permission> {
        self.held.keys().copied().collect()
    }

    /// Whether the member may give this permission until then: nobody gives what
    /// they do not have, or for longer than they have it.
    pub fn may_give(&self, permission: Permission, until: Option<OffsetDateTime>) -> bool {
        self.held
            .get(&permission)
            .is_some_and(|end| later(*end, until) == *end)
    }

    pub fn is_owner(&self) -> bool {
        self.grants.iter().any(Grant::is_ownership)
    }

    /// Whether the member may give all of this.
    ///
    /// Only an owner makes an administrator, and ownership is never given here.
    pub async fn check_giving(
        &self,
        connection: &mut PgConnection,
        grants: &[Grant],
    ) -> Result<(), WorkspaceError> {
        for grant in grants {
            if let Right::Role(RoleId::Custom(role)) = grant.right {
                // Shared lock: the role cannot be archived while it is given.
                let found = sqlx::query_scalar!(
                    "SELECT id FROM roles WHERE id = $1 AND status = 'active' FOR SHARE",
                    role,
                )
                .fetch_optional(&mut *connection)
                .await?;
                if found.is_none() {
                    return Err(WorkspaceError::Invalid(vec![("roles", "NOT_VALID")]));
                }
            }
        }
        self.check_seniors(grants)?;
        for grant in grants {
            for permission in permissions_of(connection, grant.right, false).await? {
                if !self.may_give(permission, grant.until) {
                    return Err(WorkspaceError::NotAllowed);
                }
            }
        }
        Ok(())
    }

    /// Whether the member may take all of this from someone, for a while or for
    /// good, or hand it back. Ownership is never taken.
    pub async fn check_taking(
        &self,
        connection: &mut PgConnection,
        grants: &[Grant],
    ) -> Result<(), WorkspaceError> {
        self.check_seniors(grants)?;
        for grant in grants {
            for permission in permissions_of(connection, grant.right, false).await? {
                if !self.allows(permission) {
                    return Err(WorkspaceError::NotAllowed);
                }
            }
        }
        Ok(())
    }

    fn check_seniors(&self, grants: &[Grant]) -> Result<(), WorkspaceError> {
        let refused =
            |grant: &Grant| grant.is_ownership() || (grant.is_senior() && !self.is_owner());
        if grants.iter().any(refused) {
            return Err(WorkspaceError::NotAllowed);
        }
        Ok(())
    }
}

/// The later of two ends. No end is the latest.
fn later(a: Option<OffsetDateTime>, b: Option<OffsetDateTime>) -> Option<OffsetDateTime> {
    Some(a?.max(b?))
}

/// What a member was given and has not ended, in a fixed order.
pub(crate) async fn grants(
    connection: &mut PgConnection,
    membership: Uuid,
    now: OffsetDateTime,
) -> Result<Vec<Grant>, sqlx::Error> {
    let roles = sqlx::query!(
        "SELECT role, role_id, expires_at FROM membership_roles
          WHERE membership_id = $1 AND (expires_at IS NULL OR expires_at > $2)",
        membership,
        now,
    )
    .fetch_all(&mut *connection)
    .await?;
    let rights = sqlx::query!(
        "SELECT permission, expires_at FROM membership_permissions
          WHERE membership_id = $1 AND (expires_at IS NULL OR expires_at > $2)",
        membership,
        now,
    )
    .fetch_all(connection)
    .await?;
    let roles = roles.into_iter().filter_map(|row| {
        Some(Grant {
            right: Right::Role(RoleId::from_columns(row.role.as_deref(), row.role_id)?),
            until: row.expires_at,
        })
    });
    let rights = rights.into_iter().filter_map(|row| {
        Some(Grant {
            right: Right::Permission(Permission::from_name(&row.permission)?),
            until: row.expires_at,
        })
    });
    let mut all: Vec<_> = roles.chain(rights).collect();
    all.sort_unstable();
    Ok(all)
}

/// What a right allows. An archived role allows nothing, but still counts in
/// full when someone wants to give or take it.
async fn permissions_of(
    connection: &mut PgConnection,
    right: Right,
    in_force: bool,
) -> Result<Vec<Permission>, sqlx::Error> {
    let role = match right {
        Right::Permission(permission) => return Ok(vec![permission]),
        Right::Role(RoleId::Default(role)) => return Ok(role.permissions().to_vec()),
        Right::Role(RoleId::Custom(role)) => role,
    };
    let names = sqlx::query_scalar!(
        "SELECT p.permission FROM role_permissions p
           JOIN roles r ON r.tenant_id = p.tenant_id AND r.id = p.role_id
          WHERE p.role_id = $1 AND (r.status = 'active' OR NOT $2)",
        role,
        in_force,
    )
    .fetch_all(connection)
    .await?;
    Ok(names
        .iter()
        .filter_map(|name| Permission::from_name(name))
        .collect())
}

impl Workspaces {
    pub async fn member_access(
        &self,
        actor: Actor,
        tenant: TenantId,
        membership: Uuid,
    ) -> Result<MemberAccess, WorkspaceError> {
        let need = Need::Permission(Permission::RolesRead);
        let (mut tx, _) = self.open(actor, tenant, need).await?;
        let member = sqlx::query!(
            "SELECT m.access_version, m.status,
                    member_name(m.status, m.former_name, u.display_name, u.first_name, u.last_name) AS name
               FROM memberships m JOIN users u ON u.id = m.user_id
              WHERE m.id = $1 AND m.status <> 'ended'",
            membership,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(WorkspaceError::NotFound)?;
        Ok(MemberAccess {
            membership,
            name: member.name.unwrap_or_default(),
            status: member.status,
            version: member.access_version,
            grants: grants(tx.connection(), membership, self.clock.now()).await?,
        })
    }

    /// Replaces a member's roles and rights.
    ///
    /// - Nobody gives or takes what they do not hold themselves, or gives it for
    ///   longer than they hold it.
    /// - Only an owner touches an administrator or another owner, or makes an
    ///   administrator.
    /// - Nobody but an owner changes their own access.
    /// - Ownership is never given or taken here. That needs both people, and the
    ///   last owner must stay.
    pub async fn set_access(
        &self,
        actor: Actor,
        tenant: TenantId,
        membership: Uuid,
        new: NewAccess,
    ) -> Result<(), WorkspaceError> {
        let need = Need::Permission(Permission::RolesAssign);
        let (mut tx, own) = self.open(actor, tenant, need).await?;
        let now = self.clock.now();
        // Locked, so that two changes to one member follow each other.
        let member = sqlx::query!(
            "SELECT user_id, access_version FROM memberships
              WHERE id = $1 AND status <> 'ended' FOR UPDATE",
            membership,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(WorkspaceError::NotFound)?;

        let old: BTreeSet<Grant> = grants(tx.connection(), membership, now)
            .await?
            .into_iter()
            .collect();
        let touches_senior = old.iter().any(Grant::is_senior);
        if !own.is_owner() && (touches_senior || member.user_id == actor.user.0) {
            return Err(WorkspaceError::NotAllowed);
        }
        if member.access_version != new.version {
            return Err(WorkspaceError::Stale);
        }

        let new = new
            .grants
            .map_err(|problem| WorkspaceError::Invalid(vec![problem]))?;
        let wanted = new.len();
        // The database keeps whole microseconds; whole seconds compare exactly.
        let new: BTreeSet<Grant> = new
            .into_iter()
            .map(|grant| Grant {
                until: grant.until.map(|end| end.truncate_to_second()),
                ..grant
            })
            .collect();
        let rights: BTreeSet<Right> = new.iter().map(|grant| grant.right).collect();
        if rights.len() != wanted {
            return Err(WorkspaceError::Invalid(vec![("roles", "REPEATED")]));
        }
        let added: Vec<Grant> = new.difference(&old).copied().collect();
        let taken: Vec<Grant> = old.difference(&new).copied().collect();
        if added
            .iter()
            .any(|grant| grant.until.is_some_and(|end| end <= now))
        {
            return Err(WorkspaceError::Invalid(vec![("expiresAt", "IN_THE_PAST")]));
        }
        own.check_giving(tx.connection(), &added).await?;
        own.check_taking(tx.connection(), &taken).await?;
        if added.is_empty() && taken.is_empty() {
            return Ok(());
        }

        for grant in &taken {
            remove(&mut tx, membership, grant.right).await?;
        }
        for grant in &added {
            // Something that ended earlier may still have its row.
            remove(&mut tx, membership, grant.right).await?;
            self.add(&mut tx, membership, grant).await?;
        }
        sqlx::query!(
            "UPDATE memberships SET access_version = access_version + 1, updated_at = now() WHERE id = $1",
            membership,
        )
        .execute(tx.connection())
        .await?;
        let list =
            |grants: &BTreeSet<Grant>| grants.iter().map(Grant::describe).collect::<Vec<_>>();
        let changes = Changes::none().field("access", list(&old), list(&new));
        let changed = self.event(actor, "access.changed", ("membership", membership), changes);
        record(&mut tx, changed).await?;
        if added.iter().chain(&taken).any(Grant::is_senior) && member.user_id != actor.user.0 {
            let notice = Notice::AdministratorChanged { membership };
            self.notify(&mut tx, actor, notice).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub(crate) async fn add(
        &self,
        tx: &mut TenantTx,
        membership: Uuid,
        grant: &Grant,
    ) -> Result<(), sqlx::Error> {
        let tenant = tx.tenant().0;
        let role = match grant.right {
            Right::Role(role) => role,
            Right::Permission(permission) => {
                sqlx::query!(
                    "INSERT INTO membership_permissions (tenant_id, membership_id, permission, expires_at)
                     VALUES ($1, $2, $3, $4)",
                    tenant,
                    membership,
                    permission.name(),
                    grant.until,
                )
                .execute(tx.connection())
                .await?;
                return Ok(());
            }
        };
        let (key, id) = columns(role);
        sqlx::query!(
            "INSERT INTO membership_roles (id, tenant_id, membership_id, role, role_id, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
            self.ids.next_id(),
            tenant,
            membership,
            key,
            id,
            grant.until,
        )
        .execute(tx.connection())
        .await?;
        Ok(())
    }
}

pub(crate) fn columns(role: RoleId) -> (Option<&'static str>, Option<Uuid>) {
    match role {
        RoleId::Default(role) => (Some(role.key()), None),
        RoleId::Custom(id) => (None, Some(id)),
    }
}

pub(crate) async fn remove(
    tx: &mut TenantTx,
    membership: Uuid,
    right: Right,
) -> Result<(), sqlx::Error> {
    match right {
        Right::Role(role) => {
            let (key, id) = columns(role);
            sqlx::query!(
                "DELETE FROM membership_roles
                  WHERE membership_id = $1 AND (role = $2 OR role_id = $3)",
                membership,
                key,
                id,
            )
            .execute(tx.connection())
            .await?;
        }
        Right::Permission(permission) => {
            sqlx::query!(
                "DELETE FROM membership_permissions WHERE membership_id = $1 AND permission = $2",
                membership,
                permission.name(),
            )
            .execute(tx.connection())
            .await?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;

    #[test]
    fn nobody_gives_for_longer_than_they_hold() {
        let friday = Some(datetime!(2027-02-19 18:00 UTC));
        let saturday = Some(datetime!(2027-02-20 18:00 UTC));
        let access = |end| Access {
            grants: Vec::new(),
            held: BTreeMap::from([(Permission::RolesRead, end)]),
        };
        for (held, given, allowed) in [
            (None, None, true),
            (None, friday, true),
            (friday, friday, true),
            (saturday, friday, true),
            (friday, saturday, false),
            (friday, None, false),
        ] {
            let held = access(held);
            assert_eq!(held.may_give(Permission::RolesRead, given), allowed);
            assert!(!held.may_give(Permission::RolesAssign, given));
        }
    }
}
