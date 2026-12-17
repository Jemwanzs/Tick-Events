//! Workspace (tenant) access. See `docs/04-architecture/MULTI_TENANCY.md`.
//!
//! Tenant-owned rows are reachable only through a [`TenantTx`], and the only way
//! to open one for a person is to be an active member. The database enforces the
//! same boundary again with row-level security.

use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use thiserror::Error;
use tickevents_core::id::{TenantId, UserId};

#[derive(Debug, Error)]
pub enum AccessError {
    /// No such workspace, or no access to it. Callers must not tell them apart.
    #[error("Workspace not found")]
    NotFound,
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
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
}

/// A transaction for one member inside one workspace. Dropping it rolls back.
#[derive(Debug)]
pub struct TenantTx {
    tx: Transaction<'static, Postgres>,
    tenant: TenantId,
    user: UserId,
}

impl TenantTx {
    /// Confirms membership in the same transaction that uses it, so that removed
    /// access ends with the next request.
    pub async fn begin(pool: &PgPool, user: UserId, tenant: TenantId) -> Result<Self, AccessError> {
        let mut tx = pool.begin().await?;
        set_context(&mut tx, Some(user), Some(tenant)).await?;
        let allowed = sqlx::query_scalar!(
            r#"SELECT EXISTS (
                   SELECT 1
                     FROM memberships m
                     JOIN tenants t ON t.id = m.tenant_id
                     JOIN users u ON u.id = m.user_id
                    WHERE m.tenant_id = $1 AND m.user_id = $2
                      AND m.status = 'active' AND t.status = 'active' AND u.status = 'active'
               ) AS "allowed!""#,
            tenant.0,
            user.0,
        )
        .fetch_one(&mut *tx)
        .await?;
        if allowed {
            Ok(Self { tx, tenant, user })
        } else {
            Err(AccessError::NotFound)
        }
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
