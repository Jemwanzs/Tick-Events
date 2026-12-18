//! Sessions. See `docs/adr/0006-server-side-sessions.md`.

use sqlx::{PgPool, Postgres, Transaction};
use tickevents_audit::{AccountEvent, Changes, record_for_account};
use tickevents_core::id::UserId;
use tickevents_tenancy::{LookupTx, UserTx};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{AccountError, Accounts, Caller, Secret, second_step::Passed};

/// A session ends after this long without use, and after the second at most (D-130).
pub const IDLE: Duration = Duration::hours(12);
pub const LONGEST: Duration = Duration::days(7);

/// For this long after giving their password, and code, a person may make
/// sensitive changes without being asked again (D-156).
pub const CONFIRMED: Duration = Duration::minutes(15);

/// The time of last use is saved this often, not on every request.
const NOTED_EVERY: Duration = Duration::minutes(1);

/// Who is making a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedIn {
    pub user: UserId,
    pub session: Uuid,
    /// Whether they showed who they are within [`CONFIRMED`].
    pub confirmed: bool,
}

impl SignedIn {
    pub(crate) fn must_be_confirmed(self) -> Result<(), AccountError> {
        if self.confirmed {
            Ok(())
        } else {
            Err(AccountError::NotConfirmed)
        }
    }
}

/// One of a person's own sessions, as shown to them.
#[derive(Debug)]
pub struct Session {
    pub id: Uuid,
    pub browser: Option<String>,
    pub system: Option<String>,
    pub created_at: OffsetDateTime,
    pub last_used_at: OffsetDateTime,
}

impl Accounts {
    /// The person a session value belongs to. Checked on every request, so that
    /// an ended session or a disabled account stops at once.
    pub async fn authenticate(&self, secret: &Secret) -> Result<Option<SignedIn>, AccountError> {
        let now = self.clock.now();
        let hash = secret.hash();
        let mut tx = LookupTx::secret(&self.pool, &hash).await?;
        let row = sqlx::query!(
            "SELECT id, user_id, last_used_at, confirmed_at FROM sessions
              WHERE secret_hash = $1 AND expires_at > $2 AND last_used_at > $3",
            &hash[..],
            now,
            now - IDLE,
        )
        .fetch_optional(tx.connection())
        .await?;
        let Some(row) = row else { return Ok(None) };

        let user = UserId(row.user_id);
        let mut tx = tx.into_user(user).await?;
        let active = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM users WHERE id = $1 AND status = 'active') AS "active!""#,
            user.0,
        )
        .fetch_one(tx.connection())
        .await?;
        if !active {
            return Ok(None);
        }
        if now - row.last_used_at >= NOTED_EVERY {
            // Nothing to update means that the session ended a moment ago.
            let noted = sqlx::query!(
                "UPDATE sessions SET last_used_at = greatest(last_used_at, $2) WHERE id = $1",
                row.id,
                now,
            )
            .execute(tx.connection())
            .await?;
            if noted.rows_affected() == 0 {
                return Ok(None);
            }
            tx.commit().await?;
        }
        Ok(Some(SignedIn {
            user,
            session: row.id,
            confirmed: now - row.confirmed_at < CONFIRMED,
        }))
    }

    /// The sessions still open, most recently used first.
    pub async fn sessions(&self, user: UserId) -> Result<Vec<Session>, AccountError> {
        let now = self.clock.now();
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let sessions = sqlx::query_as!(
            Session,
            "SELECT id, browser, system, created_at, last_used_at FROM sessions
              WHERE user_id = $1 AND expires_at > $2 AND last_used_at > $3
              ORDER BY last_used_at DESC, id DESC",
            user.0,
            now,
            now - IDLE,
        )
        .fetch_all(tx.connection())
        .await?;
        Ok(sessions)
    }

    /// Ends one of the person's own sessions. Someone else's is not found.
    pub async fn end_session(
        &self,
        caller: &Caller,
        user: UserId,
        session: Uuid,
    ) -> Result<(), AccountError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let ended = sqlx::query!(
            "DELETE FROM sessions WHERE id = $1 AND user_id = $2",
            session,
            user.0
        )
        .execute(tx.connection())
        .await?;
        if ended.rows_affected() == 0 {
            return Err(AccountError::NotFound);
        }
        self.note(&mut tx, caller, "session.ended").await?;
        tx.commit().await?;
        Ok(())
    }

    /// Ends every session except the one in use.
    pub async fn end_other_sessions(
        &self,
        caller: &Caller,
        current: SignedIn,
    ) -> Result<(), AccountError> {
        let mut tx = UserTx::begin(&self.pool, current.user).await?;
        let ended = self.delete_other_sessions(&mut tx, current.session).await?;
        if ended > 0 {
            self.note(&mut tx, caller, "session.others_ended").await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Returns how many there were.
    pub(crate) async fn delete_other_sessions(
        &self,
        tx: &mut UserTx,
        current: Uuid,
    ) -> Result<u64, sqlx::Error> {
        let user = tx.user();
        let ended = sqlx::query!(
            "DELETE FROM sessions WHERE user_id = $1 AND id <> $2",
            user.0,
            current,
        )
        .execute(tx.connection())
        .await?;
        Ok(ended.rows_affected())
    }

    /// Gives a session a new value and marks its person as confirmed now.
    pub(crate) async fn renew_session(
        &self,
        tx: &mut UserTx,
        session: Uuid,
    ) -> Result<Secret, AccountError> {
        let secret = Secret::generate().map_err(|_| AccountError::Internal("random"))?;
        let user = tx.user();
        let renewed = sqlx::query!(
            "UPDATE sessions SET secret_hash = $3, confirmed_at = $4 WHERE id = $1 AND user_id = $2",
            session,
            user.0,
            &secret.hash()[..],
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        if renewed.rows_affected() == 0 {
            // It was ended a moment ago.
            return Err(AccountError::NotFound);
        }
        Ok(secret)
    }

    /// Starts a session in the caller's transaction, always with a new value.
    pub(crate) async fn start_session(
        &self,
        tx: &mut UserTx,
        caller: &Caller,
        _passed: Passed,
    ) -> Result<Secret, AccountError> {
        let now = self.clock.now();
        let secret = Secret::generate().map_err(|_| AccountError::Internal("random"))?;
        let user = tx.user();
        sqlx::query!(
            "INSERT INTO sessions
                 (id, user_id, secret_hash, browser, system,
                  created_at, last_used_at, confirmed_at, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6, $6, $6, $7)",
            self.ids.next_id(),
            user.0,
            &secret.hash()[..],
            caller.device.browser,
            caller.device.system,
            now,
            now + LONGEST,
        )
        .execute(tx.connection())
        .await?;
        self.note(tx, caller, "session.started").await?;
        Ok(secret)
    }

    /// Adds a record to the person's own account.
    pub(crate) async fn note(
        &self,
        tx: &mut UserTx,
        caller: &Caller,
        action: &'static str,
    ) -> Result<(), sqlx::Error> {
        let event = AccountEvent {
            id: self.ids.next_id(),
            action,
            changes: Changes::none(),
            request_id: caller.request_id,
        };
        record_for_account(tx, event).await
    }
}

/// Removes expired sessions and links. Returns how many. For the worker.
pub async fn purge_expired(pool: &PgPool, now: OffsetDateTime) -> Result<u64, sqlx::Error> {
    let mut tx: Transaction<'static, Postgres> = pool.begin().await?;
    sqlx::query!("SELECT set_config('app.worker', 'on', true) AS worker")
        .fetch_one(&mut *tx)
        .await?;
    let sessions = sqlx::query!(
        "DELETE FROM sessions WHERE expires_at <= $1 OR last_used_at <= $2",
        now,
        now - IDLE,
    )
    .execute(&mut *tx)
    .await?;
    let links = sqlx::query!("DELETE FROM email_tokens WHERE expires_at <= $1", now)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(sessions.rows_affected() + links.rows_affected())
}
