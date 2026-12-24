//! Browsers a person has signed in with (D-144). Each is known by a random value
//! in a cookie. Clearing cookies, or a private window, makes it a new one, and two
//! browsers on one phone are two devices: this names browsers, not hardware.

use tickevents_core::id::UserId;
use tickevents_tenancy::UserTx;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{AccountError, Accounts, Caller, Secret, SignedIn, profile::optional_name};

/// Forgotten after this long without a sign-in.
pub const REMEMBERED: Duration = Duration::days(180);

/// As its owner sees it.
#[derive(Debug)]
pub struct KnownDevice {
    pub id: Uuid,
    pub name: Option<String>,
    pub browser: Option<String>,
    pub system: Option<String>,
    pub created_at: OffsetDateTime,
    pub last_used_at: OffsetDateTime,
    /// Sessions still open on it.
    pub sessions: i64,
    /// Whether the request comes from it.
    pub current: bool,
}

pub(crate) struct Recognized {
    pub id: Uuid,
    /// For the cookie.
    pub secret: Secret,
    pub new: bool,
}

impl Accounts {
    /// Finds the device a sign-in comes from, or remembers it from now on.
    pub(crate) async fn recognize(
        &self,
        tx: &mut UserTx,
        caller: &Caller,
    ) -> Result<Recognized, AccountError> {
        let (user, now) = (tx.user(), self.clock.now());
        let secret = match &caller.known_device {
            // Another person may use this browser too, so its value is kept.
            Some(secret) => secret.clone(),
            None => Secret::generate().map_err(|_| AccountError::Internal("random"))?,
        };
        let hash = secret.hash();
        // One that should have been forgotten by now counts as new.
        sqlx::query!(
            "DELETE FROM devices WHERE user_id = $1 AND secret_hash = $2 AND last_used_at <= $3",
            user.0,
            &hash[..],
            now - REMEMBERED,
        )
        .execute(tx.connection())
        .await?;
        let id = self.ids.next_id();
        let known = sqlx::query_scalar!(
            "INSERT INTO devices
                 (id, user_id, secret_hash, browser, system, created_at, last_used_at)
             VALUES ($1, $2, $3, $4, $5, $6, $6)
             ON CONFLICT (user_id, secret_hash) DO UPDATE
                SET last_used_at = excluded.last_used_at,
                    browser = excluded.browser, system = excluded.system
             RETURNING id",
            id,
            user.0,
            &hash[..],
            caller.device.browser,
            caller.device.system,
            now,
        )
        .fetch_one(tx.connection())
        .await?;
        Ok(Recognized {
            id: known,
            secret,
            new: known == id,
        })
    }

    /// Most recently used first.
    pub async fn devices(&self, person: SignedIn) -> Result<Vec<KnownDevice>, AccountError> {
        let now = self.clock.now();
        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        let idle = crate::session::limits(tx.connection(), person.user)
            .await?
            .idle;
        let devices = sqlx::query_as!(
            KnownDevice,
            r#"SELECT d.id, d.name, d.browser, d.system, d.created_at, d.last_used_at,
                      count(s.id) AS "sessions!",
                      coalesce(bool_or(s.id = $2), false) AS "current!"
                 FROM devices d
                 LEFT JOIN sessions s ON s.user_id = d.user_id AND s.device_id = d.id
                      AND s.expires_at > $3 AND s.last_used_at > $4
                WHERE d.user_id = $1 AND d.last_used_at > $5
                GROUP BY d.id
                ORDER BY d.last_used_at DESC, d.id DESC"#,
            person.user.0,
            person.session,
            now,
            now - idle,
            now - REMEMBERED,
        )
        .fetch_all(tx.connection())
        .await?;
        Ok(devices)
    }

    /// Blank takes the name away.
    pub async fn name_device(
        &self,
        user: UserId,
        device: Uuid,
        name: &str,
    ) -> Result<(), AccountError> {
        let name = optional_name("name", Some(name), 60)
            .map_err(|problem| AccountError::Invalid(vec![problem]))?;
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let named = sqlx::query!(
            "UPDATE devices SET name = $3 WHERE id = $1 AND user_id = $2",
            device,
            user.0,
            name,
        )
        .execute(tx.connection())
        .await?;
        if named.rows_affected() == 0 {
            return Err(AccountError::NotFound);
        }
        tx.commit().await?;
        Ok(())
    }

    /// Ends every session on a device. If someone signs in with it again, it is a
    /// new one, and the owner is told.
    pub async fn forget_device(
        &self,
        caller: &Caller,
        user: UserId,
        device: Uuid,
    ) -> Result<(), AccountError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        // Its sessions go with it (foreign key).
        let removed = sqlx::query!(
            "DELETE FROM devices WHERE id = $1 AND user_id = $2",
            device,
            user.0,
        )
        .execute(tx.connection())
        .await?;
        if removed.rows_affected() == 0 {
            return Err(AccountError::NotFound);
        }
        self.note(&mut tx, caller, "device.removed").await?;
        tx.commit().await?;
        Ok(())
    }
}
