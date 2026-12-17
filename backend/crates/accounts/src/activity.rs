//! What happened to an account lately, for its owner.

use tickevents_core::id::UserId;
use tickevents_tenancy::UserTx;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{AccountError, Accounts};

pub const PAGE: usize = 50;

#[derive(Debug)]
pub struct Activity {
    pub id: Uuid,
    /// Such as `session.started` or `sign_in.wrong_password`.
    pub action: String,
    pub browser: Option<String>,
    pub system: Option<String>,
    pub occurred_at: OffsetDateTime,
}

impl Accounts {
    /// Newest first, at most [`PAGE`]. `before` is the last one already seen.
    pub async fn activity(
        &self,
        user: UserId,
        before: Option<Uuid>,
    ) -> Result<Vec<Activity>, AccountError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let events = sqlx::query_as!(
            Activity,
            "SELECT id, action, browser, system, occurred_at FROM account_events
              WHERE user_id = $1
                AND ($2::uuid IS NULL OR (occurred_at, id) <
                     (SELECT occurred_at, id FROM account_events WHERE user_id = $1 AND id = $2))
              ORDER BY occurred_at DESC, id DESC LIMIT $3",
            user.0,
            before,
            i64::try_from(PAGE).unwrap_or(i64::MAX),
        )
        .fetch_all(tx.connection())
        .await?;
        Ok(events)
    }
}
