//! Links sent by email. Each works once and for a limited time.

use sqlx::{PgConnection, PgPool};
use tickevents_core::id::UserId;
use tickevents_tenancy::{LookupTx, UserTx};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{AccountError, Secret};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    VerifyEmail,
    ResetPassword,
    /// The change that the link confirms.
    ChangeEmail(Uuid),
}

impl Purpose {
    fn as_str(self) -> &'static str {
        match self {
            Self::VerifyEmail => "verify_email",
            Self::ResetPassword => "reset_password",
            Self::ChangeEmail(_) => "change_email",
        }
    }

    pub const fn lifetime(self) -> Duration {
        match self {
            Self::VerifyEmail | Self::ChangeEmail(_) => Duration::hours(24),
            Self::ResetPassword => Duration::hours(1),
        }
    }
}

/// Makes a link's value for the person the transaction acts for. Earlier ones
/// keep working until they expire: a repeated job may make a second one after
/// the first was sent.
pub async fn create(
    connection: &mut PgConnection,
    user: UserId,
    purpose: Purpose,
    id: Uuid,
    now: OffsetDateTime,
) -> Result<Secret, AccountError> {
    let secret = Secret::generate().map_err(|_| AccountError::Internal("random"))?;
    let change = match purpose {
        Purpose::ChangeEmail(change) => Some(change),
        Purpose::VerifyEmail | Purpose::ResetPassword => None,
    };
    sqlx::query!(
        "INSERT INTO email_tokens (id, user_id, purpose, secret_hash, expires_at, email_change_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
        id,
        user.0,
        purpose.as_str(),
        &secret.hash()[..],
        now + purpose.lifetime(),
        change,
    )
    .execute(connection)
    .await?;
    Ok(secret)
}

/// Whose link this is, if it still works. Does not use it up.
pub(crate) async fn owner(
    pool: &PgPool,
    secret: &Secret,
    purpose: Purpose,
    now: OffsetDateTime,
) -> Result<UserId, AccountError> {
    let hash = secret.hash();
    let mut tx = LookupTx::secret(pool, &hash).await?;
    let user = sqlx::query_scalar!(
        "SELECT user_id FROM email_tokens
          WHERE secret_hash = $1 AND purpose = $2 AND expires_at > $3",
        &hash[..],
        purpose.as_str(),
        now,
    )
    .fetch_optional(tx.connection())
    .await?;
    user.map(UserId).ok_or(AccountError::LinkNotValid)
}

/// Uses the link, and with it every other of its kind. Only one of several
/// parallel requests succeeds.
pub(crate) async fn consume(
    tx: &mut UserTx,
    secret: &Secret,
    purpose: Purpose,
    now: OffsetDateTime,
) -> Result<(), AccountError> {
    let used = sqlx::query!(
        "DELETE FROM email_tokens
          WHERE secret_hash = $1 AND purpose = $2 AND expires_at > $3",
        &secret.hash()[..],
        purpose.as_str(),
        now,
    )
    .execute(tx.connection())
    .await?;
    if used.rows_affected() == 0 {
        return Err(AccountError::LinkNotValid);
    }
    let user = tx.user();
    sqlx::query!(
        "DELETE FROM email_tokens WHERE user_id = $1 AND purpose = $2",
        user.0,
        purpose.as_str(),
    )
    .execute(tx.connection())
    .await?;
    Ok(())
}
