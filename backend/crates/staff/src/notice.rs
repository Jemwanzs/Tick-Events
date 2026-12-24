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

/// The address to write to, read in a staff transaction of the person who asked. None
/// when the owner is no longer one, or the request is no longer waiting.
pub async fn recipient(tx: &mut StaffTx, notice: Notice) -> Result<Option<String>, sqlx::Error> {
    match notice {
        Notice::ApprovalRequested { request, owner } => {
            sqlx::query_scalar!(
                r#"SELECT u.email FROM users u
                    WHERE u.id = $1 AND u.status = 'active'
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
    }
}
