//! Workspace (tenant) access. See `docs/04-architecture/MULTI_TENANCY.md`.
//!
//! Tenant-owned rows are reachable only through a [`TenantTx`], and the only way
//! to open one for a person is to be an active member. The database enforces the
//! same boundary again with row-level security.

use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use thiserror::Error;
use tickevents_core::id::{TenantId, UserId};
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum AccessError {
    /// No such workspace, or no access to it. Callers must not tell them apart.
    #[error("Workspace not found")]
    NotFound,
    /// A staff account belongs to no workspace (D-140).
    #[error("This is a staff account")]
    Staff,
    #[error("Database error: {0}")]
    Database(sqlx::Error),
}

impl From<sqlx::Error> for AccessError {
    fn from(error: sqlx::Error) -> Self {
        let constraint = error.as_database_error().and_then(|e| e.constraint());
        if constraint == Some("memberships_not_staff_fkey") {
            Self::Staff
        } else {
            Self::Database(error)
        }
    }
}

/// A transaction for one signed-in person, outside any workspace. It reaches
/// their own account, memberships and workspaces.
#[derive(Debug)]
pub struct UserTx {
    tx: Transaction<'static, Postgres>,
    user: UserId,
}

impl UserTx {
    pub async fn begin(pool: &PgPool, user: UserId) -> Result<Self, sqlx::Error> {
        let mut tx = pool.begin().await?;
        set_context(&mut tx, Some(user), None).await?;
        Ok(Self { tx, user })
    }

    pub fn user(&self) -> UserId {
        self.user
    }

    pub fn connection(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    pub async fn commit(self) -> Result<(), sqlx::Error> {
        self.tx.commit().await
    }

    /// Goes on as staff, in the same transaction, once the person holds a role: for
    /// someone who has just accepted a staff invitation.
    pub async fn into_staff(self) -> Result<StaffTx, AccessError> {
        StaffTx::enter(self.tx, self.user).await
    }
}

/// A transaction for someone who is not signed in yet. It sees the one row that
/// matches what they presented, and nothing else. Use it to find out who they
/// are, and then go on as that person with [`UserTx`].
#[derive(Debug)]
pub struct LookupTx(Transaction<'static, Postgres>);

impl LookupTx {
    /// Sees the person with this address. Capitals make no difference.
    pub async fn email(pool: &PgPool, email: &str) -> Result<Self, sqlx::Error> {
        let mut tx = pool.begin().await?;
        sqlx::query!("SELECT set_config('app.email', $1, true) AS email", email)
            .fetch_one(&mut *tx)
            .await?;
        Ok(Self(tx))
    }

    /// Sees the session, or the link sent by email, with this hash.
    pub async fn secret(pool: &PgPool, hash: &[u8; 32]) -> Result<Self, sqlx::Error> {
        let mut tx = pool.begin().await?;
        sqlx::query!(
            "SELECT set_config('app.secret', encode($1, 'hex'), true) AS secret",
            &hash[..],
        )
        .fetch_one(&mut *tx)
        .await?;
        Ok(Self(tx))
    }

    pub fn connection(&mut self) -> &mut PgConnection {
        &mut self.0
    }

    /// Keeps what was changed: only rows that the named value opens, such as a
    /// passkey ceremony created or used up under its own hash.
    pub async fn commit(self) -> Result<(), sqlx::Error> {
        self.0.commit().await
    }

    /// Goes on as the person the row belongs to, in the same transaction.
    pub async fn into_user(mut self, user: UserId) -> Result<UserTx, sqlx::Error> {
        set_context(&mut self.0, Some(user), None).await?;
        Ok(UserTx { tx: self.0, user })
    }
}

/// A transaction for one member inside one workspace. Dropping it rolls back.
#[derive(Debug)]
pub struct TenantTx {
    tx: Transaction<'static, Postgres>,
    tenant: TenantId,
    user: UserId,
    membership: Uuid,
    read_only: bool,
}

impl TenantTx {
    /// Confirms membership in the same transaction that uses it, so that removed
    /// access ends with the next request. Suspended and closed workspaces do not
    /// open. In an archived one the database refuses every change.
    pub async fn begin(pool: &PgPool, user: UserId, tenant: TenantId) -> Result<Self, AccessError> {
        let mut open = Self::begin_even_archived(pool, user, tenant).await?;
        if open.read_only {
            sqlx::query("SET TRANSACTION READ ONLY")
                .execute(&mut *open.tx)
                .await?;
        }
        Ok(open)
    }

    /// Like [`TenantTx::begin`], but an archived workspace takes changes. Use it only
    /// to bring one out of the archive or to close it.
    pub async fn begin_even_archived(
        pool: &PgPool,
        user: UserId,
        tenant: TenantId,
    ) -> Result<Self, AccessError> {
        let mut tx = pool.begin().await?;
        set_context(&mut tx, Some(user), Some(tenant)).await?;
        let member = sqlx::query!(
            "SELECT m.id, t.status
               FROM memberships m
               JOIN tenants t ON t.id = m.tenant_id
               JOIN users u ON u.id = m.user_id
              WHERE m.tenant_id = $1 AND m.user_id = $2
                AND m.status = 'active' AND u.status = 'active'
                AND t.status IN ('draft', 'pending_verification', 'active', 'restricted', 'archived')",
            tenant.0,
            user.0,
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AccessError::NotFound)?;
        Ok(Self {
            tx,
            tenant,
            user,
            membership: member.id,
            read_only: member.status == "archived",
        })
    }

    /// Adds a workspace with this person as its only member, and opens it.
    pub async fn create(
        pool: &PgPool,
        user: UserId,
        tenant: TenantId,
        membership: Uuid,
        name: &str,
    ) -> Result<Self, AccessError> {
        let mut tx = pool.begin().await?;
        set_context(&mut tx, Some(user), Some(tenant)).await?;
        sqlx::query!(
            "INSERT INTO tenants (id, name) VALUES ($1, $2)",
            tenant.0,
            name,
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "INSERT INTO memberships (id, tenant_id, user_id) VALUES ($1, $2, $3)",
            membership,
            tenant.0,
            user.0,
        )
        .execute(&mut *tx)
        .await?;
        Ok(Self {
            tx,
            tenant,
            user,
            membership,
            read_only: false,
        })
    }

    /// The membership that let this person in.
    pub fn membership(&self) -> Uuid {
        self.membership
    }

    /// Whether the workspace is archived.
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    pub fn tenant(&self) -> TenantId {
        self.tenant
    }

    pub fn user(&self) -> UserId {
        self.user
    }

    pub fn connection(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    pub async fn commit(self) -> Result<(), sqlx::Error> {
        self.tx.commit().await
    }
}

/// A transaction for someone holding the link of an invitation. The link leads to
/// one workspace, whose rows are then in reach although nobody is a member yet. Use
/// it only to look at that invitation, and to let its person in.
#[derive(Debug)]
pub struct InvitedTx {
    tx: Transaction<'static, Postgres>,
    tenant: TenantId,
    invitation: Uuid,
}

impl InvitedTx {
    /// Finds the invitation by the hash of its link. Workspaces that take no changes
    /// take no members either.
    pub async fn begin(
        pool: &PgPool,
        hash: &[u8; 32],
        user: Option<UserId>,
    ) -> Result<Self, AccessError> {
        let LookupTx(mut tx) = LookupTx::secret(pool, hash).await?;
        let link = sqlx::query!(
            "SELECT tenant_id, invitation_id FROM invitation_links WHERE secret_hash = $1",
            &hash[..],
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AccessError::NotFound)?;
        let tenant = TenantId(link.tenant_id);
        set_context(&mut tx, user, Some(tenant)).await?;
        sqlx::query_scalar!(
            "SELECT id FROM tenants
              WHERE id = $1 AND status IN ('draft', 'pending_verification', 'active', 'restricted')",
            tenant.0,
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AccessError::NotFound)?;
        Ok(Self {
            tx,
            tenant,
            invitation: link.invitation_id,
        })
    }

    pub fn tenant(&self) -> TenantId {
        self.tenant
    }

    pub fn invitation(&self) -> Uuid {
        self.invitation
    }

    pub fn connection(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    /// Makes the person a member, and opens the workspace for them. Nothing if they
    /// are one already, even a suspended one. Who left or was removed gets their old
    /// membership back, without anything it once allowed.
    ///
    /// Call this only once the invitation has been checked.
    pub async fn join(
        mut self,
        user: UserId,
        membership: Uuid,
    ) -> Result<Option<TenantTx>, AccessError> {
        set_context(&mut self.tx, Some(user), Some(self.tenant)).await?;
        let joined = sqlx::query_scalar!(
            "INSERT INTO memberships (id, tenant_id, user_id) VALUES ($1, $2, $3)
             ON CONFLICT (tenant_id, user_id) DO UPDATE
                SET status = 'active', joined_at = now(), last_active_at = NULL,
                    ended_at = NULL, former_name = NULL, former_email = NULL,
                    access_version = memberships.access_version + 1, updated_at = now()
              WHERE memberships.status = 'ended'
             RETURNING id",
            membership,
            self.tenant.0,
            user.0,
        )
        .fetch_optional(&mut *self.tx)
        .await?;
        Ok(joined.map(|membership| TenantTx {
            tx: self.tx,
            tenant: self.tenant,
            user,
            membership,
            read_only: false,
        }))
    }
}

/// A transaction for someone who runs Tick'Events itself. It reaches the platform's own
/// records and the names of fellow staff, and no workspace.
#[derive(Debug)]
pub struct StaffTx {
    tx: Transaction<'static, Postgres>,
    roles: Vec<String>,
}

impl StaffTx {
    /// Reads the roles in the same transaction that uses them, so that a lost role or a
    /// suspension ends access with the next request. Nobody else learns that there is anything here.
    pub async fn begin(pool: &PgPool, user: UserId) -> Result<Self, AccessError> {
        let mut tx = pool.begin().await?;
        set_context(&mut tx, Some(user), None).await?;
        Self::enter(tx, user).await
    }

    async fn enter(
        mut tx: Transaction<'static, Postgres>,
        user: UserId,
    ) -> Result<Self, AccessError> {
        sqlx::query!("SELECT set_config('app.staff', 'on', true) AS staff")
            .fetch_one(&mut *tx)
            .await?;
        let roles = sqlx::query_scalar!(
            "SELECT r.role FROM staff_roles r
               JOIN users u ON u.id = r.user_id
              WHERE r.user_id = $1 AND u.status = 'active'
                AND NOT EXISTS (SELECT 1 FROM staff_suspensions s WHERE s.user_id = r.user_id)
              ORDER BY r.role",
            user.0,
        )
        .fetch_all(&mut *tx)
        .await?;
        if roles.is_empty() {
            return Err(AccessError::NotFound);
        }
        Ok(Self { tx, roles })
    }

    /// The names of their roles.
    pub fn roles(&self) -> &[String] {
        &self.roles
    }

    pub fn connection(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    /// Without this, nothing done in it is kept.
    pub async fn commit(self) -> Result<(), sqlx::Error> {
        self.tx.commit().await
    }
}

/// A transaction for background work. It reaches what the person or workspace
/// that asked for the work could reach.
///
/// Membership was confirmed when the job was saved and is not checked again: a
/// receipt must go out even if its sender has left since. Open one only with the
/// values stored on a job.
#[derive(Debug)]
pub struct JobTx(Transaction<'static, Postgres>);

impl JobTx {
    pub async fn begin(
        pool: &PgPool,
        tenant: Option<TenantId>,
        user: Option<UserId>,
    ) -> Result<Self, sqlx::Error> {
        let mut tx = pool.begin().await?;
        set_context(&mut tx, user, tenant).await?;
        Ok(Self(tx))
    }

    pub fn connection(&mut self) -> &mut PgConnection {
        &mut self.0
    }

    pub async fn commit(self) -> Result<(), sqlx::Error> {
        self.0.commit().await
    }
}

/// Sets both values every time. `true` limits them to this transaction, so
/// nothing is left on a pooled connection.
async fn set_context(
    connection: &mut PgConnection,
    user: Option<UserId>,
    tenant: Option<TenantId>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "SELECT set_config('app.user_id', $1, true) AS user_id,
                set_config('app.tenant_id', $2, true) AS tenant_id",
        user.map(|id| id.0.to_string()).unwrap_or_default(),
        tenant.map(|id| id.0.to_string()).unwrap_or_default(),
    )
    .fetch_one(connection)
    .await?;
    Ok(())
}
