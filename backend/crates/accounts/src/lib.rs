//! People's accounts: registration, sign-in, recovery and sessions.
//!
//! Three rules hold everywhere:
//! - No answer shows whether an address has an account. Only its owner learns
//!   that, by email.
//! - An address counts only once its owner has opened a link sent to it.
//! - Attempts are counted before anything else is done with them.

mod code;
mod device;
mod figures;
pub mod link;
pub mod notice;
mod password;
mod sealed;
mod second_step;
mod secret;
mod session;

use std::sync::Arc;

use secrecy::{ExposeSecret, SecretString};
use sqlx::PgPool;
use thiserror::Error;
use tickevents_core::{
    clock::Clock,
    id::{IdSource, UserId},
};
use tickevents_email::Address;
use tickevents_limits::{Decision, Limiter, Quota};
use tickevents_tenancy::{LookupTx, UserTx};
use time::Duration;
use uuid::Uuid;

pub use device::Device;
use link::Purpose;
use notice::Notice;
use password::Passwords;
pub use sealed::Keys;
pub use second_step::SecondStep;
pub use secret::Secret;
pub use session::{CONFIRMED, IDLE, LONGEST, Session, SignedIn, purge_expired};

#[derive(Debug, Error)]
pub enum AccountError {
    /// Each field that cannot be accepted, with a code for the client.
    #[error("Not valid")]
    Invalid(Vec<(&'static str, &'static str)>),
    /// Says nothing about which part was wrong, or whether there is an account.
    #[error("Wrong credentials")]
    WrongCredentials,
    /// The password was right, and the account asks for a code as well.
    #[error("A code is needed")]
    SecondStepNeeded,
    /// Not the right code now, or used before.
    #[error("Wrong code")]
    WrongCode,
    /// The session is valid, but too much time has passed since the person
    /// showed who they are.
    #[error("Identity must be confirmed")]
    NotConfirmed,
    #[error("Two-step sign-in is on already")]
    AlreadyOn,
    /// Unknown, used already or too old.
    #[error("The link does not work")]
    LinkNotValid,
    #[error("Not found")]
    NotFound,
    #[error("Too many attempts")]
    TooMany(Duration),
    #[error("Internal error: {0}")]
    Internal(&'static str),
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Where a request comes from.
#[derive(Debug, Clone)]
pub struct Caller {
    /// The network address, for limits only.
    pub address: String,
    pub device: Device,
    /// What the browser's cookie held. Ends when someone signs in over it.
    pub previous: Option<Secret>,
    pub request_id: Option<Uuid>,
}

#[derive(Debug)]
pub struct Registration {
    pub name: String,
    pub email: String,
    pub password: SecretString,
}

/// A person's own details, for themselves.
#[derive(Debug)]
pub struct Account {
    pub id: Uuid,
    pub name: String,
    pub email: String,
}

pub struct Accounts {
    pool: PgPool,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdSource>,
    limiter: Limiter,
    passwords: Passwords,
    keys: Keys,
}

impl Accounts {
    pub fn new(
        pool: PgPool,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdSource>,
        limiter: Limiter,
        keys: Keys,
    ) -> Result<Self, AccountError> {
        Ok(Self {
            pool,
            clock,
            ids,
            limiter,
            passwords: Passwords::new()?,
            keys,
        })
    }

    /// Creates an account that works once its address is confirmed.
    ///
    /// The answer is the same for an address that is taken. An account that was
    /// never confirmed takes the new name and password: its first registrant has
    /// not shown that the address is theirs.
    pub async fn register(&self, caller: &Caller, new: Registration) -> Result<(), AccountError> {
        let (name, email) = (new.name.trim(), new.email.trim());
        let mut problems = Vec::new();
        if name.is_empty() {
            problems.push(("name", "REQUIRED"));
        } else if name.chars().count() > 200 {
            problems.push(("name", "TOO_LONG"));
        } else if name.contains(char::is_control) {
            problems.push(("name", "NOT_VALID"));
        }
        if email.parse::<Address>().is_err() {
            problems.push(("email", "NOT_VALID"));
        }
        if let Some(code) = password::problem(&new.password, Some(email)) {
            problems.push(("password", code));
        }
        if !problems.is_empty() {
            return Err(AccountError::Invalid(problems));
        }
        self.use_quota(figures::OPEN_BY_ADDRESS, &caller.address)
            .await?;
        self.use_quota(figures::REGISTER, &email.to_lowercase())
            .await?;

        let hash = self.passwords.hash(&new.password).await?;
        if let Some(user) = self.find(email).await? {
            return self.register_again(caller, user, name, &hash).await;
        }
        let user = UserId(self.ids.next_id());
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let added = sqlx::query!(
            "INSERT INTO users (id, name, email) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
            user.0,
            name,
            email,
        )
        .execute(tx.connection())
        .await?;
        if added.rows_affected() == 0 {
            // Someone registered the same address in the meantime.
            drop(tx);
            let user = self.find(email).await?;
            let user = user.ok_or(AccountError::Internal("register_conflict"))?;
            return self.register_again(caller, user, name, &hash).await;
        }
        set_password(&mut tx, &hash).await?;
        self.note(&mut tx, caller, "account.registered").await?;
        self.notify(&mut tx, caller, Notice::VerifyEmail).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn register_again(
        &self,
        caller: &Caller,
        user: UserId,
        name: &str,
        hash: &str,
    ) -> Result<(), AccountError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        // Also locks the row, so that a link opened now sees one state or the other.
        let pending = sqlx::query!(
            "UPDATE users SET name = $2, updated_at = now()
              WHERE id = $1 AND email_verified_at IS NULL AND status = 'active'",
            user.0,
            name,
        )
        .execute(tx.connection())
        .await?;
        if pending.rows_affected() == 1 {
            set_password(&mut tx, hash).await?;
            self.note(&mut tx, caller, "account.registered").await?;
            self.notify(&mut tx, caller, Notice::VerifyEmail).await?;
        } else {
            self.notify(&mut tx, caller, Notice::AccountExists).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Sends another link to confirm the address, if there is anything to confirm.
    pub async fn request_verification(
        &self,
        caller: &Caller,
        email: &str,
    ) -> Result<(), AccountError> {
        self.request_link(caller, email, figures::VERIFY, Notice::VerifyEmail)
            .await
    }

    /// Sends a link to set a new password, if there is an account.
    pub async fn request_reset(&self, caller: &Caller, email: &str) -> Result<(), AccountError> {
        self.request_link(caller, email, figures::RESET, Notice::ResetPassword)
            .await
    }

    async fn request_link(
        &self,
        caller: &Caller,
        email: &str,
        quota: Quota,
        notice: Notice,
    ) -> Result<(), AccountError> {
        let email = email.trim();
        if email.parse::<Address>().is_err() {
            return Err(AccountError::Invalid(vec![("email", "NOT_VALID")]));
        }
        self.use_quota(figures::OPEN_BY_ADDRESS, &caller.address)
            .await?;
        self.use_quota(quota, &email.to_lowercase()).await?;
        if let Some(user) = self.find(email).await? {
            let mut tx = UserTx::begin(&self.pool, user).await?;
            self.notify(&mut tx, caller, notice).await?;
            tx.commit().await?;
        }
        Ok(())
    }

    /// Confirms an address with the link sent to it, and signs in.
    ///
    /// The password is asked for as well. Otherwise someone could register
    /// another person's address, wait for them to open the link, and then use
    /// the account with the password they chose.
    pub async fn verify_email(
        &self,
        caller: &Caller,
        link: &SecretString,
        password: &SecretString,
    ) -> Result<Secret, AccountError> {
        self.use_quota(figures::LINK_BY_ADDRESS, &caller.address)
            .await?;
        let link: Secret = link
            .expose_secret()
            .parse()
            .map_err(|()| AccountError::LinkNotValid)?;
        let now = self.clock.now();
        let user = link::owner(&self.pool, &link, Purpose::VerifyEmail, now).await?;
        let subject = user.0.to_string();
        self.count_attempt(figures::LINK_PASSWORD, &subject).await?;

        let hash = self.password_of(user).await?;
        if !self.passwords.matches(password, hash.as_deref()).await? {
            return Err(AccountError::WrongCredentials);
        }
        let mut tx = UserTx::begin(&self.pool, user).await?;
        self.lock_unchanged(&mut tx, hash.as_deref()).await?;
        link::consume(&mut tx, &link, Purpose::VerifyEmail, now).await?;
        sqlx::query!(
            "UPDATE users SET email_verified_at = coalesce(email_verified_at, $2), updated_at = now()
              WHERE id = $1",
            user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        self.note(&mut tx, caller, "email.verified").await?;
        // An old link to an account that has a second step by now signs nobody in.
        let passed = self.pass_second_step(&mut tx, caller, None).await?;
        let secret = self.start_session(&mut tx, caller, passed).await?;
        tx.commit().await?;
        self.limiter
            .succeeded(figures::LINK_PASSWORD, &subject)
            .await?;
        self.end_previous(caller).await?;
        Ok(secret)
    }

    /// Signs in with an address and a password, and a code if the account has a
    /// second step. Without the code the answer is
    /// [`AccountError::SecondStepNeeded`], and all of it is sent again with one.
    ///
    /// An address that is not confirmed yet gets the answer of a wrong password.
    /// Anything else would let a stranger register an address and learn from the
    /// next sign-in whether it already had an account.
    pub async fn sign_in(
        &self,
        caller: &Caller,
        email: &str,
        password: &SecretString,
        code: Option<&SecretString>,
    ) -> Result<Secret, AccountError> {
        let email = email.trim();
        self.use_quota(figures::SIGN_IN_BY_ADDRESS, &caller.address)
            .await?;
        let account = email.to_lowercase();
        let pair = format!("{} {account}", caller.address);
        self.count_attempt(figures::SIGN_IN_PAIR, &pair).await?;
        self.count_attempt(figures::SIGN_IN_ACCOUNT, &account)
            .await?;

        let user = match email.parse::<Address>() {
            Ok(_) => self.find(email).await?,
            Err(_) => None,
        };
        let hash = match user {
            Some(user) => self.password_of(user).await?,
            None => None,
        };
        let right = self.passwords.matches(password, hash.as_deref()).await?;
        let Some(user) = user.filter(|_| right) else {
            return Err(AccountError::WrongCredentials);
        };
        self.count_code(user, code).await?;
        let outdated = hash
            .as_deref()
            .is_some_and(|hash| self.passwords.is_outdated(hash));
        let new_hash = if outdated {
            Some(self.passwords.hash(password).await?)
        } else {
            None
        };

        let mut tx = UserTx::begin(&self.pool, user).await?;
        let verified = self.lock_unchanged(&mut tx, hash.as_deref()).await?;
        if !verified {
            return Err(AccountError::WrongCredentials);
        }
        let passed = self.pass_second_step(&mut tx, caller, code).await?;
        if let Some(hash) = new_hash {
            set_password(&mut tx, &hash).await?;
        }
        let secret = self.start_session(&mut tx, caller, passed).await?;
        tx.commit().await?;
        if code.is_some() {
            let subject = user.0.to_string();
            self.limiter.succeeded(figures::CODE, &subject).await?;
        }
        self.limiter.succeeded(figures::SIGN_IN_PAIR, &pair).await?;
        self.limiter
            .succeeded(figures::SIGN_IN_ACCOUNT, &account)
            .await?;
        self.end_previous(caller).await?;
        Ok(secret)
    }

    /// Sets a new password with the link sent by email, and ends every session.
    /// Neither signs in nor changes the second step: whoever reads the email does
    /// not get past that.
    pub async fn reset_password(
        &self,
        caller: &Caller,
        link: &SecretString,
        password: &SecretString,
    ) -> Result<(), AccountError> {
        self.use_quota(figures::LINK_BY_ADDRESS, &caller.address)
            .await?;
        let link: Secret = link
            .expose_secret()
            .parse()
            .map_err(|()| AccountError::LinkNotValid)?;
        let now = self.clock.now();
        let user = link::owner(&self.pool, &link, Purpose::ResetPassword, now).await?;
        let email = self.account(user).await?.email;
        if let Some(code) = password::problem(password, Some(&email)) {
            return Err(AccountError::Invalid(vec![("password", code)]));
        }
        let hash = self.passwords.hash(password).await?;

        let mut tx = UserTx::begin(&self.pool, user).await?;
        // Opening the link shows that the address is theirs.
        let changed = sqlx::query!(
            "UPDATE users SET email_verified_at = coalesce(email_verified_at, $2), updated_at = now()
              WHERE id = $1 AND status = 'active'",
            user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        if changed.rows_affected() == 0 {
            return Err(AccountError::LinkNotValid);
        }
        link::consume(&mut tx, &link, Purpose::ResetPassword, now).await?;
        set_password(&mut tx, &hash).await?;
        sqlx::query!("DELETE FROM sessions WHERE user_id = $1", user.0)
            .execute(tx.connection())
            .await?;
        self.note(&mut tx, caller, "password.reset").await?;
        self.notify(&mut tx, caller, Notice::PasswordChanged)
            .await?;
        tx.commit().await?;
        // Guesses at the old password no longer keep the owner waiting.
        self.limiter
            .succeeded(figures::SIGN_IN_ACCOUNT, &email.to_lowercase())
            .await?;
        Ok(())
    }

    pub async fn account(&self, user: UserId) -> Result<Account, AccountError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        sqlx::query_as!(
            Account,
            "SELECT id, name, email FROM users WHERE id = $1",
            user.0
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(AccountError::NotFound)
    }

    async fn find(&self, email: &str) -> Result<Option<UserId>, sqlx::Error> {
        let mut tx = LookupTx::email(&self.pool, email).await?;
        let user =
            sqlx::query_scalar!("SELECT id FROM users WHERE lower(email) = lower($1)", email)
                .fetch_optional(tx.connection())
                .await?;
        Ok(user.map(UserId))
    }

    async fn password_of(&self, user: UserId) -> Result<Option<String>, sqlx::Error> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        sqlx::query_scalar!("SELECT hash FROM user_passwords WHERE user_id = $1", user.0)
            .fetch_optional(tx.connection())
            .await
    }

    /// Holds the account still and confirms that the password just checked is
    /// still the password. Without this, a sign-in that overlaps a reset could
    /// leave a session behind that the reset was meant to end. Answers whether
    /// the address is confirmed.
    async fn lock_unchanged(
        &self,
        tx: &mut UserTx,
        hash: Option<&str>,
    ) -> Result<bool, AccountError> {
        let user = tx.user();
        let verified = self.lock(tx).await?;
        // A separate statement, so that it sees what the lock waited for.
        let current =
            sqlx::query_scalar!("SELECT hash FROM user_passwords WHERE user_id = $1", user.0)
                .fetch_optional(tx.connection())
                .await?;
        if current.as_deref() == hash {
            Ok(verified)
        } else {
            Err(AccountError::WrongCredentials)
        }
    }

    /// Holds the account still: only one change to it, or sign-in, at a time.
    /// Answers whether the address is confirmed.
    async fn lock(&self, tx: &mut UserTx) -> Result<bool, AccountError> {
        let user = tx.user();
        sqlx::query_scalar!(
            r#"SELECT email_verified_at IS NOT NULL AS "verified!" FROM users
                WHERE id = $1 AND status = 'active' FOR UPDATE"#,
            user.0,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(AccountError::WrongCredentials)
    }

    /// A new sign-in replaces the session this browser had.
    async fn end_previous(&self, caller: &Caller) -> Result<(), AccountError> {
        let Some(previous) = &caller.previous else {
            return Ok(());
        };
        let Some(old) = self.authenticate(previous).await? else {
            return Ok(());
        };
        match self.end_session(caller, old.user, old.session).await {
            Err(AccountError::NotFound) => Ok(()),
            result => result,
        }
    }

    async fn notify(
        &self,
        tx: &mut UserTx,
        caller: &Caller,
        notice: Notice,
    ) -> Result<(), sqlx::Error> {
        let (id, now) = (self.ids.next_id(), self.clock.now());
        notice::queue(tx.connection(), notice, id, now, caller.request_id).await
    }

    async fn use_quota(&self, quota: Quota, subject: &str) -> Result<(), AccountError> {
        allowed(self.limiter.take(quota, subject, self.clock.now()).await?)
    }

    async fn count_attempt(
        &self,
        backoff: tickevents_limits::Backoff,
        subject: &str,
    ) -> Result<(), AccountError> {
        let decision = self.limiter.attempt(backoff, subject, self.clock.now());
        allowed(decision.await?)
    }
}

fn allowed(decision: Decision) -> Result<(), AccountError> {
    match decision {
        Decision::Allowed => Ok(()),
        Decision::Refused { retry_after } => Err(AccountError::TooMany(retry_after)),
    }
}

async fn set_password(tx: &mut UserTx, hash: &str) -> Result<(), sqlx::Error> {
    let user = tx.user();
    sqlx::query!(
        "INSERT INTO user_passwords (user_id, hash) VALUES ($1, $2)
         ON CONFLICT (user_id) DO UPDATE SET hash = excluded.hash, updated_at = now()",
        user.0,
        hash,
    )
    .execute(tx.connection())
    .await?;
    Ok(())
}
