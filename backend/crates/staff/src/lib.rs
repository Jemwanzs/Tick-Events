//! The people who run Tick'Events itself, and what they may do.
//!
//! They use accounts of their own that belong to no workspace (D-140), so a role in a
//! workspace never leads here and a mistake there never reaches the platform.
//! [`Staff::open`] is the only way in. The application can read who is staff and cannot
//! change it: see [`appoint_first_owner`].

mod appoint;
mod role;

use serde_json::Value;
use sqlx::PgPool;
use thiserror::Error;
use tickevents_core::id::UserId;
use tickevents_tenancy::{AccessError, StaffTx};
use time::OffsetDateTime;
use uuid::Uuid;

pub use appoint::{AppointError, appoint_first_owner};
pub use role::{Permission, Role};

/// Entries in one page.
pub const PAGE: usize = 50;

#[derive(Debug, Error)]
pub enum StaffError {
    /// Not staff. Nobody else learns that there is anything here.
    #[error("Not found")]
    NotFound,
    /// Staff, but without the right to do this.
    #[error("Not allowed")]
    NotAllowed,
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// What someone may do now.
#[derive(Debug)]
pub struct Access {
    pub roles: Vec<Role>,
    pub permissions: Vec<Permission>,
}

/// One record of what was done to the platform.
#[derive(Debug)]
pub struct Record {
    pub id: Uuid,
    /// Such as `staff.appointed`.
    pub action: String,
    /// Nobody for what was done on the server.
    pub by: Option<String>,
    /// Such as `user`.
    pub target_kind: String,
    pub target_id: Uuid,
    /// The staff member it was about, if it was about one.
    pub target_name: Option<String>,
    pub reason: Option<String>,
    pub changes: Value,
    pub occurred_at: OffsetDateTime,
}

pub struct Staff {
    pool: PgPool,
}

impl Staff {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Confirms the roles and the needed permission in the transaction that does the
    /// work. The second step needs no check here: the database keeps no staff account
    /// without one, and a session starts only after it.
    async fn open(
        &self,
        user: UserId,
        need: Option<Permission>,
    ) -> Result<(StaffTx, Access), StaffError> {
        let tx = StaffTx::begin(&self.pool, user)
            .await
            .map_err(|error| match error {
                AccessError::NotFound | AccessError::Staff => StaffError::NotFound,
                AccessError::Database(error) => StaffError::Database(error),
            })?;
        let names = tx.roles();
        let roles: Vec<Role> = Role::ALL
            .into_iter()
            .filter(|role| names.iter().any(|name| name == role.key()))
            .collect();
        let permissions: Vec<Permission> = Permission::ALL
            .into_iter()
            .filter(|permission| roles.iter().any(|role| role.allows(*permission)))
            .collect();
        if need.is_some_and(|need| !permissions.contains(&need)) {
            return Err(StaffError::NotAllowed);
        }
        Ok((tx, Access { roles, permissions }))
    }

    pub async fn access(&self, user: UserId) -> Result<Access, StaffError> {
        let (_, access) = self.open(user, None).await?;
        Ok(access)
    }

    /// What was done to the platform, newest first. `before` is the last record seen.
    pub async fn audit(
        &self,
        user: UserId,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::AuditRead)).await?;
        let records = sqlx::query!(
            r#"SELECT e.id, e.action, e.target_kind, e.target_id, e.reason, e.occurred_at,
                      e.changes::text AS "changes!",
                      coalesce(a.display_name, concat_ws(' ', a.first_name, a.last_name)) AS by_name,
                      a.id IS NOT NULL AS "by_someone!",
                      coalesce(t.display_name, concat_ws(' ', t.first_name, t.last_name)) AS target_name,
                      t.id IS NOT NULL AS "about_someone!"
                 FROM platform_events e
                 LEFT JOIN users a ON a.id = e.actor_user_id
                 LEFT JOIN users t ON e.target_kind = 'user' AND t.id = e.target_id
                WHERE $1::uuid IS NULL OR (e.occurred_at, e.id) <
                      (SELECT occurred_at, id FROM platform_events WHERE id = $1)
                ORDER BY e.occurred_at DESC, e.id DESC LIMIT $2"#,
            before,
            i64::try_from(PAGE).unwrap_or(i64::MAX),
        )
        .fetch_all(tx.connection())
        .await?;
        Ok(records
            .into_iter()
            .map(|row| Record {
                id: row.id,
                action: row.action,
                by: row.by_name.filter(|_| row.by_someone),
                target_kind: row.target_kind,
                target_id: row.target_id,
                target_name: row.target_name.filter(|_| row.about_someone),
                reason: row.reason,
                changes: serde_json::from_str(&row.changes).unwrap_or_default(),
                occurred_at: row.occurred_at,
            })
            .collect())
    }
}
