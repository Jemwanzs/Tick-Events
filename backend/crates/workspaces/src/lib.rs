//! Workspaces, and who may do what in them.
//!
//! [`Workspaces::open`] is the only way in. It confirms membership and the needed
//! permission in the transaction that does the work, so every feature passes the
//! same check and a lost right ends with the next request.

mod access;
mod invitation;
mod member;
pub mod notice;
mod ownership;
mod permission;
mod role;
mod security;

use std::sync::Arc;

use sqlx::{PgConnection, PgPool};
use thiserror::Error;
use tickevents_audit::{Changes, Event, record};
use tickevents_core::{
    clock::Clock,
    id::{IdSource, TenantId, UserId},
};
use tickevents_limits::{Decision, Limiter, Quota};
use tickevents_tenancy::{AccessError, TenantTx, UserTx};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

pub use access::{Grant, MemberAccess, NewAccess, Right, RoleId};
pub use invitation::{
    INVITED, Invitation, InvitationState, NewInvitation, OpenInvitation, add_link,
};
pub use member::{Member, MemberFilter, MemberState, Order};
pub use ownership::{Move, OFFERED, Offer};
pub use permission::{DefaultRole, Permission};
pub use role::{Custom, NewRole, Role, RoleChange};
pub use security::{Record, Security, Who};

use access::Access;
use notice::Notice;

/// Entries in one page of any list here.
pub const PAGE: usize = 50;

/// Workspaces are free to create, so this only stops a runaway script.
const CREATE: Quota = Quota {
    scope: "workspace.create",
    limit: 10,
    per: Duration::DAY,
};

#[derive(Debug, Error)]
pub enum WorkspaceError {
    /// Unknown, or not the person's. Callers must not tell them apart.
    #[error("Not found")]
    NotFound,
    /// A member, but without the right to do this.
    #[error("Not allowed")]
    NotAllowed,
    /// The right is there, and the person must first show who they are again.
    #[error("Identity must be confirmed")]
    NotConfirmed,
    /// The workspace asks its members for two-step sign-in, and the person has none.
    #[error("Two-step sign-in is needed")]
    SecondStepRequired,
    #[error("The workspace is archived")]
    ReadOnly,
    /// No such move from the state that the workspace is in.
    #[error("Not possible in this state")]
    WrongState,
    /// Nobody would be left to run the workspace.
    #[error("The last owner stays")]
    LastOwner,
    /// Unknown, used, withdrawn or too old, or its sender may no longer invite.
    #[error("The invitation does not work")]
    LinkNotValid,
    /// The invitation is for an address that is not the person's.
    #[error("The invitation is for someone else")]
    OtherAddress,
    #[error("Already a member")]
    AlreadyMember,
    /// A staff account belongs to no workspace (D-140).
    #[error("This is a staff account")]
    Staff,
    /// Someone else changed it since it was read.
    #[error("Changed in the meantime")]
    Stale,
    /// Each field that cannot be accepted, with a code for the client.
    #[error("Not valid")]
    Invalid(Vec<(&'static str, &'static str)>),
    #[error("Too many attempts")]
    TooMany(Duration),
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl From<AccessError> for WorkspaceError {
    fn from(error: AccessError) -> Self {
        match error {
            AccessError::NotFound => Self::NotFound,
            AccessError::Staff => Self::Staff,
            AccessError::Database(error) => Self::Database(error),
        }
    }
}

/// The signed-in person asking, and the request it comes with.
#[derive(Debug, Clone, Copy)]
pub struct Actor {
    pub user: UserId,
    /// Whether they showed who they are in the last minutes.
    pub confirmed: bool,
    /// When they last did.
    pub confirmed_at: OffsetDateTime,
    pub request_id: Option<Uuid>,
}

/// What a person must have to go on.
#[derive(Debug, Clone, Copy)]
enum Need {
    Membership,
    Permission(Permission),
}

/// A role a person has, as they see it themselves.
#[derive(Debug)]
pub struct OwnRole {
    pub id: RoleId,
    /// Only for the workspace's own roles. Clients translate the default ones.
    pub name: Option<String>,
}

/// One of a person's workspaces, for choosing between them.
#[derive(Debug)]
pub struct Summary {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub roles: Vec<OwnRole>,
}

/// An open workspace, as its member sees it.
#[derive(Debug)]
pub struct Workspace {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub version: i32,
    /// The caller's own membership and what it allows now.
    pub membership: Uuid,
    pub permissions: Vec<Permission>,
}

pub struct Workspaces {
    pool: PgPool,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdSource>,
    limiter: Limiter,
}

impl Workspaces {
    pub fn new(
        pool: PgPool,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdSource>,
        limiter: Limiter,
    ) -> Self {
        Self {
            pool,
            clock,
            ids,
            limiter,
        }
    }

    async fn open(
        &self,
        actor: Actor,
        tenant: TenantId,
        need: Need,
    ) -> Result<(TenantTx, Access), WorkspaceError> {
        let tx = TenantTx::begin(&self.pool, actor.user, tenant).await?;
        let (tx, access) = self.enter(actor, tx).await?;
        if let Need::Permission(permission) = need {
            if !access.allows(permission) {
                return Err(WorkspaceError::NotAllowed);
            }
            if permission.changes() && tx.is_read_only() {
                return Err(WorkspaceError::ReadOnly);
            }
            if permission.is_sensitive() && !actor.confirmed {
                return Err(WorkspaceError::NotConfirmed);
            }
        }
        Ok((tx, access))
    }

    /// What holds for every member before anything else: whether they were signed out
    /// since they last showed who they are, and whether they have two-step sign-in,
    /// which every workspace requires (D-288).
    async fn enter(
        &self,
        actor: Actor,
        mut tx: TenantTx,
    ) -> Result<(TenantTx, Access), WorkspaceError> {
        let membership = tx.membership();
        let rules = sqlx::query!(
            r#"SELECT m.signed_out_at, NOT u.has_second_step AS "lacks_second_step!"
                 FROM memberships m
                 JOIN users u ON u.id = m.user_id
                WHERE m.id = $1"#,
            membership,
        )
        .fetch_one(tx.connection())
        .await?;
        if rules
            .signed_out_at
            .is_some_and(|signed_out| actor.confirmed_at <= signed_out)
        {
            return Err(WorkspaceError::NotConfirmed);
        }
        if rules.lacks_second_step {
            return Err(WorkspaceError::SecondStepRequired);
        }
        let access = Access::load(tx.connection(), membership, self.clock.now()).await?;
        Ok((tx, access))
    }

    /// Creates a workspace as a draft, owned by the person who asks, if they have
    /// two-step sign-in (D-288).
    pub async fn create(&self, actor: Actor, name: &str) -> Result<Uuid, WorkspaceError> {
        let name = checked_name(name, 200)?;
        self.use_quota(CREATE, &actor.user.0.to_string()).await?;
        let tenant = TenantId(self.ids.next_id());
        let membership = self.ids.next_id();
        let mut tx = TenantTx::create(&self.pool, actor.user, tenant, membership, name).await?;
        if !has_second_step(tx.connection(), actor.user).await? {
            return Err(WorkspaceError::SecondStepRequired);
        }
        sqlx::query!(
            "INSERT INTO membership_roles (id, tenant_id, membership_id, role) VALUES ($1, $2, $3, $4)",
            self.ids.next_id(),
            tenant.0,
            membership,
            DefaultRole::Owner.key(),
        )
        .execute(tx.connection())
        .await?;
        let target = ("workspace", tenant.0);
        let created = self.event(actor, "workspace.created", target, Changes::none());
        record(&mut tx, created).await?;
        tx.commit().await?;
        Ok(tenant.0)
    }

    /// The person's own workspaces, by name. Suspended ones are listed with their
    /// state, so that they do not seem to have vanished, but cannot be opened.
    pub async fn list(&self, user: UserId) -> Result<Vec<Summary>, WorkspaceError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let mut items: Vec<_> = sqlx::query!(
            "SELECT t.id, t.name, t.status
               FROM memberships m JOIN tenants t ON t.id = m.tenant_id
              WHERE m.status = 'active' AND t.status <> 'closed'
              ORDER BY lower(t.name), t.id",
        )
        .fetch_all(tx.connection())
        .await?
        .into_iter()
        .map(|row| Summary {
            id: row.id,
            name: row.name,
            status: row.status,
            roles: Vec::new(),
        })
        .collect();
        let roles = sqlx::query!(
            r#"SELECT r.tenant_id, r.role, r.role_id, c.name AS "name?"
                 FROM membership_roles r
                 LEFT JOIN roles c ON c.tenant_id = r.tenant_id AND c.id = r.role_id
                WHERE (r.expires_at IS NULL OR r.expires_at > $1)
                  AND (c.status IS NULL OR c.status = 'active')
                ORDER BY r.id"#,
            self.clock.now(),
        )
        .fetch_all(tx.connection())
        .await?;
        for row in roles {
            let id = RoleId::from_columns(row.role.as_deref(), row.role_id);
            let summary = items.iter_mut().find(|item| item.id == row.tenant_id);
            if let (Some(id), Some(summary)) = (id, summary) {
                let name = row.name;
                summary.roles.push(OwnRole { id, name });
            }
        }
        Ok(items)
    }

    /// Opens one workspace: what it is, and what the person may do there.
    pub async fn get(&self, actor: Actor, tenant: TenantId) -> Result<Workspace, WorkspaceError> {
        let (mut tx, access) = self.open(actor, tenant, Need::Membership).await?;
        let row = sqlx::query!(
            "SELECT name, status, version FROM tenants WHERE id = $1",
            tenant.0,
        )
        .fetch_one(tx.connection())
        .await?;
        let workspace = Workspace {
            id: tenant.0,
            name: row.name,
            status: row.status,
            version: row.version,
            membership: tx.membership(),
            permissions: access.permissions(),
        };
        if !tx.is_read_only() {
            member::seen(&mut tx, self.clock.now()).await?;
            tx.commit().await?;
        }
        Ok(workspace)
    }

    pub async fn rename(
        &self,
        actor: Actor,
        tenant: TenantId,
        version: i32,
        name: &str,
    ) -> Result<(), WorkspaceError> {
        let need = Need::Permission(Permission::SettingsUpdate);
        let (mut tx, _) = self.open(actor, tenant, need).await?;
        let name = checked_name(name, 200)?;
        let old = sqlx::query!(
            "SELECT name, version FROM tenants WHERE id = $1 FOR UPDATE",
            tenant.0,
        )
        .fetch_one(tx.connection())
        .await?;
        if old.version != version {
            return Err(WorkspaceError::Stale);
        }
        if old.name == name {
            return Ok(());
        }
        sqlx::query!(
            "UPDATE tenants SET name = $2, version = version + 1, updated_at = now() WHERE id = $1",
            tenant.0,
            name,
        )
        .execute(tx.connection())
        .await?;
        let changes = Changes::none().field("name", old.name, name);
        let target = ("workspace", tenant.0);
        let renamed = self.event(actor, "workspace.renamed", target, changes);
        record(&mut tx, renamed).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn use_quota(&self, quota: Quota, subject: &str) -> Result<(), WorkspaceError> {
        match self.limiter.take(quota, subject, self.clock.now()).await? {
            Decision::Allowed => Ok(()),
            Decision::Refused { retry_after } => Err(WorkspaceError::TooMany(retry_after)),
        }
    }

    async fn notify(
        &self,
        tx: &mut TenantTx,
        actor: Actor,
        notice: Notice,
    ) -> Result<(), sqlx::Error> {
        let (id, now) = (self.ids.next_id(), self.clock.now());
        notice::queue(tx.connection(), notice, id, now, actor.request_id).await
    }

    fn event(
        &self,
        actor: Actor,
        action: &'static str,
        (target_kind, target_id): (&'static str, Uuid),
        changes: Changes,
    ) -> Event<'static> {
        Event {
            id: self.ids.next_id(),
            action,
            target_kind,
            target_id,
            reason: None,
            changes,
            request_id: actor.request_id,
        }
    }
}

/// Whether the person signs in with two steps, which every workspace requires of
/// those who create, join or use it (D-288).
pub(crate) async fn has_second_step(
    connection: &mut PgConnection,
    user: UserId,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!("SELECT has_second_step FROM users WHERE id = $1", user.0)
        .fetch_one(connection)
        .await
}

/// A name as it will be stored, or why it cannot be.
fn checked_name(name: &str, longest: usize) -> Result<&str, WorkspaceError> {
    let name = name.trim();
    let code = if name.is_empty() {
        "REQUIRED"
    } else if name.chars().count() > longest {
        "TOO_LONG"
    } else if name.contains(char::is_control) {
        "NOT_VALID"
    } else {
        return Ok(name);
    };
    Err(WorkspaceError::Invalid(vec![("name", code)]))
}
