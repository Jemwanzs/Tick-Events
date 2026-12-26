//! Emails to staff, sent by the worker.

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use tickevents_jobs::{NewJob, enqueue};
use tickevents_tenancy::StaffTx;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::Role;

pub const KIND: &str = "staff.email";

/// What happened. References only: the worker reads the rest when it sends.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "notice", rename_all = "snake_case")]
pub enum Notice {
    /// A request waits for a decision. Every platform owner is told, the person who
    /// asked too when they are one, so that a request they did not make stands out
    /// (D-148).
    ApprovalRequested { request: Uuid, owner: Uuid },
    /// An invitation to the staff goes out. The worker makes its link, in a staff
    /// transaction of whoever sent or approved it (D-192).
    Invitation { invitation: Uuid },
    /// Someone changed this staff member's access. Read in a staff transaction of
    /// whoever changed it.
    AccessChanged { user: Uuid, change: AccessChange },
}

/// What was done to a staff member's access.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessChange {
    Roles,
    Suspended,
    Restored,
    SessionsEnded,
}

/// One job for each person, so that each message has its own key with the provider.
pub(crate) async fn queue(
    connection: &mut PgConnection,
    notice: Notice,
    id: Uuid,
    now: OffsetDateTime,
    request_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    let payload =
        serde_json::to_value(notice).map_err(|error| sqlx::Error::Encode(error.into()))?;
    let job = NewJob {
        id,
        kind: KIND,
        payload,
        run_at: now,
        request_id,
    };
    enqueue(connection, job).await
}

/// The owner to tell about a request, read in a staff transaction of the person who
/// asked. None when the owner is no longer one, or the request is no longer waiting.
pub async fn owner_to_tell(
    tx: &mut StaffTx,
    request: Uuid,
    owner: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT u.email FROM users u
                    WHERE u.id = $1 AND u.status = 'active'
                      AND NOT EXISTS (SELECT 1 FROM staff_suspensions s WHERE s.user_id = u.id)
                      AND EXISTS (SELECT 1 FROM staff_role_holders() h
                                   WHERE h.user_id = u.id AND h.role = $2)
                      AND EXISTS (SELECT 1 FROM approval_requests r
                                   WHERE r.id = $3 AND r.status = 'pending')"#,
        owner,
        Role::PlatformOwner.key(),
        request,
    )
    .fetch_optional(tx.connection())
    .await
}

/// The address of the staff member whose access changed, and their roles now. None when
/// they are no longer a staff account the sender can see.
pub async fn member_to_tell(
    tx: &mut StaffTx,
    user: Uuid,
) -> Result<Option<(String, Vec<String>)>, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT u.email AS "email!",
                  coalesce(array_agg(r.role ORDER BY r.role) FILTER (WHERE r.role IS NOT NULL),
                           '{}') AS "roles!: Vec<String>"
             FROM users u
             LEFT JOIN staff_roles r ON r.user_id = u.id
            WHERE u.id = $1 AND u.is_staff
            GROUP BY u.id"#,
        user,
    )
    .fetch_optional(tx.connection())
    .await?;
    Ok(row.map(|row| (row.email, row.roles)))
}
