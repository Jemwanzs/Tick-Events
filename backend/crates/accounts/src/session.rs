//! Sessions. See `docs/adr/0006-server-side-sessions.md`.

use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use tickevents_audit::{AccountEvent, Changes, record_for_account};
use tickevents_core::id::UserId;
use tickevents_tenancy::{LookupTx, UserTx};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    AccountError, Accounts, Caller, REMEMBERED, Secret, address, notice::Notice,
    second_step::Passed,
};

/// A session ends after this long without use, and after the second at most (D-130).
const IDLE: Duration = Duration::hours(12);
pub const LONGEST: Duration = Duration::days(7);

/// For staff, both are platform settings, in minutes and hours. The staff crate keeps
/// them within their limits; the migration that made them holds the first values.
pub const STAFF_IDLE_MINUTES: &str = "security.staff_idle_minutes";
pub const STAFF_SESSION_HOURS: &str = "security.staff_session_hours";

/// How long one person's sessions last.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Limits {
    pub staff: bool,
    pub active: bool,
    pub idle: Duration,
    pub longest: Duration,
}

/// Read in the transaction that uses them, so that a change applies to the next request.
pub(crate) async fn limits(
    connection: &mut PgConnection,
    user: UserId,
) -> Result<Limits, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT u.is_staff, u.status = 'active' AS "active!",
                  (SELECT (value #>> '{}')::integer FROM platform_settings WHERE key = $2)
                      AS "idle!",
                  (SELECT (value #>> '{}')::integer FROM platform_settings WHERE key = $3)
                      AS "longest!"
             FROM users u WHERE u.id = $1"#,
        user.0,
        STAFF_IDLE_MINUTES,
        STAFF_SESSION_HOURS,
    )
    .fetch_one(connection)
    .await?;
    Ok(if row.is_staff {
        Limits {
            staff: true,
            active: row.active,
            idle: Duration::minutes(row.idle.into()),
            longest: Duration::hours(row.longest.into()),
        }
    } else {
        Limits {
            staff: false,
            active: row.active,
            idle: IDLE,
            longest: LONGEST,
        }
    })
}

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
    /// When they last did: at sign-in, or since.
    pub confirmed_at: OffsetDateTime,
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

/// What the browser keeps after a sign-in, or after confirming who someone is.
#[derive(Debug)]
pub struct Opened {
    pub secret: Secret,
    /// Whether to keep it when the browser closes.
    pub persistent: bool,
    /// The value that the device is known by, after a sign-in.
    pub known_device: Option<Secret>,
}

/// How a session starts.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Start {
    /// The person asked to stay signed in.
    pub stay: bool,
    /// Tell them if the device is new.
    pub tell: bool,
}

/// One of a person's own sessions, as shown to them.
#[derive(Debug)]
pub struct Session {
    pub id: Uuid,
    pub device_id: Option<Uuid>,
    /// The name its owner gave the device.
    pub device_name: Option<String>,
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
        let limits = limits(tx.connection(), user).await?;
        if !limits.active || now - row.last_used_at >= limits.idle {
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
            confirmed_at: row.confirmed_at,
        }))
    }

    /// The sessions still open, most recently used first.
    pub async fn sessions(&self, user: UserId) -> Result<Vec<Session>, AccountError> {
        let now = self.clock.now();
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let idle = limits(tx.connection(), user).await?.idle;
        let sessions = sqlx::query_as!(
            Session,
            r#"SELECT s.id, s.device_id, d.name AS "device_name?", s.browser, s.system,
                      s.created_at, s.last_used_at
                 FROM sessions s
                 LEFT JOIN devices d ON d.user_id = s.user_id AND d.id = s.device_id
                WHERE s.user_id = $1 AND s.expires_at > $2 AND s.last_used_at > $3
                ORDER BY s.last_used_at DESC, s.id DESC"#,
            user.0,
            now,
            now - idle,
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

    /// Signs out everywhere, here too.
    pub async fn end_all_sessions(
        &self,
        caller: &Caller,
        user: UserId,
    ) -> Result<(), AccountError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        sqlx::query!("DELETE FROM sessions WHERE user_id = $1", user.0)
            .execute(tx.connection())
            .await?;
        self.note(&mut tx, caller, "session.all_ended").await?;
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
    ) -> Result<Opened, AccountError> {
        let secret = Secret::generate().map_err(|_| AccountError::Internal("random"))?;
        let user = tx.user();
        let persistent = sqlx::query_scalar!(
            "UPDATE sessions SET secret_hash = $3, confirmed_at = $4
              WHERE id = $1 AND user_id = $2 RETURNING persistent",
            session,
            user.0,
            &secret.hash()[..],
            self.clock.now(),
        )
        .fetch_optional(tx.connection())
        .await?
        // It was ended a moment ago.
        .ok_or(AccountError::NotFound)?;
        Ok(Opened {
            secret,
            persistent,
            known_device: None,
        })
    }

    /// Starts a session in the caller's transaction, always with a new value.
    pub(crate) async fn start_session(
        &self,
        tx: &mut UserTx,
        caller: &Caller,
        _passed: Passed,
        start: Start,
    ) -> Result<Opened, AccountError> {
        let now = self.clock.now();
        // Appointing someone ends their sessions, so this holds for each one they have.
        let user = tx.user();
        let limits = limits(tx.connection(), user).await?;
        // Staff do not stay signed in when they close the browser (D-173).
        let persistent = start.stay && !limits.staff;
        let device = self.recognize(tx, caller).await?;
        let secret = Secret::generate().map_err(|_| AccountError::Internal("random"))?;
        sqlx::query!(
            "INSERT INTO sessions
                 (id, user_id, secret_hash, browser, system,
                  created_at, last_used_at, confirmed_at, expires_at, device_id, persistent)
             VALUES ($1, $2, $3, $4, $5, $6, $6, $6, $7, $8, $9)",
            self.ids.next_id(),
            user.0,
            &secret.hash()[..],
            caller.device.browser,
            caller.device.system,
            now,
            now + limits.longest,
            device.id,
            persistent,
        )
        .execute(tx.connection())
        .await?;
        self.note(tx, caller, "session.started").await?;
        if device.new && start.tell {
            let notice = Notice::NewDevice { device: device.id };
            self.notify(tx, caller, notice).await?;
        }
        Ok(Opened {
            secret,
            persistent,
            known_device: Some(device.secret),
        })
    }

    /// Adds a record by itself, when what it tells of changed nothing else.
    pub(crate) async fn note_alone(
        &self,
        user: UserId,
        caller: &Caller,
        action: &'static str,
    ) -> Result<(), sqlx::Error> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        self.note(&mut tx, caller, action).await?;
        tx.commit().await
    }

    /// Adds a record to the person's own account.
    pub(crate) async fn note(
        &self,
        tx: &mut UserTx,
        caller: &Caller,
        action: &'static str,
    ) -> Result<(), sqlx::Error> {
        self.note_changes(tx, caller, action, Changes::none()).await
    }

    pub(crate) async fn note_changes(
        &self,
        tx: &mut UserTx,
        caller: &Caller,
        action: &'static str,
        changes: Changes,
    ) -> Result<(), sqlx::Error> {
        let event = AccountEvent {
            id: self.ids.next_id(),
            action,
            changes,
            browser: caller.device.browser,
            system: caller.device.system,
            request_id: caller.request_id,
        };
        record_for_account(tx, event).await
    }
}

/// Removes expired sessions, links, devices and passkey ceremonies, and old changes of
/// address. Returns how many. For the worker.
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
    let devices = sqlx::query!(
        "DELETE FROM devices WHERE last_used_at <= $1",
        now - REMEMBERED
    )
    .execute(&mut *tx)
    .await?;
    let changes = sqlx::query!(
        "DELETE FROM email_changes WHERE created_at <= $1",
        now - address::KEPT
    )
    .execute(&mut *tx)
    .await?;
    let ceremonies = sqlx::query!("DELETE FROM passkey_challenges WHERE expires_at <= $1", now)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok([sessions, links, devices, changes, ceremonies]
        .iter()
        .map(|removed| removed.rows_affected())
        .sum())
}
