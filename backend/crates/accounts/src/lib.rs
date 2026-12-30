//! People's accounts: registration, sign-in with a password or a passkey, recovery
//! and sessions.
//!
//! Three rules hold everywhere:
//! - No answer shows whether an address has an account. Only its owner learns
//!   that, by email.
//! - An address counts only once its owner has opened a link sent to it.
//! - Attempts are counted before anything else is done with them.

mod activity;
mod address;
mod code;
mod device;
mod figures;
mod known_device;
pub mod link;
pub mod notice;
mod passkey;
mod password;
mod profile;
mod sealed;
mod second_step;
mod secret;
mod session;
mod terms;

use std::sync::Arc;

use secrecy::{ExposeSecret, SecretString};
use sqlx::PgPool;
use thiserror::Error;
use tickevents_core::{
    clock::Clock,
    id::{IdSource, UserId},
};
use tickevents_email::Address;
use tickevents_legal as legal;
use tickevents_limits::{Decision, Limiter, Quota};
use tickevents_tenancy::{LookupTx, UserTx};
use time::Duration;
use uuid::Uuid;

pub use activity::{Activity, PAGE};
pub use device::Device;
pub use known_device::{KnownDevice, REMEMBERED};
use link::Purpose;
use notice::Notice;
pub use passkey::{Ceremony, PasskeyItem, PasskeySite};
use password::Passwords;
pub use profile::Profile;
pub use sealed::{Keys, Sealed};
pub use second_step::SecondStep;
pub use secret::Secret;
use session::Start;
pub use session::{
    CONFIRMED, LONGEST, Opened, STAFF_IDLE_MINUTES, STAFF_SESSION_HOURS, Session, SignedIn,
    purge_expired,
};
pub use terms::Terms;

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
    /// Staff always use two-step sign-in (D-140).
    #[error("This is a staff account")]
    Staff,
    /// A passkey was not accepted: unknown, made for another site, answered wrongly,
    /// or its ceremony was unknown, used already or too old. Says nothing more.
    #[error("Passkey refused")]
    PasskeyRefused,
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
    /// What the cookie of a known device held.
    pub known_device: Option<Secret>,
    pub request_id: Option<Uuid>,
}

#[derive(Debug)]
pub struct Registration {
    pub first_name: String,
    pub last_name: Option<String>,
    pub email: String,
    pub password: SecretString,
    /// The published versions the person accepted on the form: exactly those asked of
    /// a new account now (D-326).
    pub accepted: Vec<Uuid>,
}

/// A person's own details, for themselves.
#[derive(Debug)]
pub struct Account {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: Option<String>,
    pub display_name: Option<String>,
    pub email: String,
    pub language: Option<String>,
    pub time_zone: Option<String>,
    pub country: Option<String>,
    /// Whether they run the platform now: a staff account with at least one role.
    pub staff: bool,
}

pub struct Accounts {
    pool: PgPool,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdSource>,
    limiter: Limiter,
    passwords: Passwords,
    keys: Keys,
    site: PasskeySite,
}

impl Accounts {
    pub fn new(
        pool: PgPool,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdSource>,
        limiter: Limiter,
        keys: Keys,
        site: PasskeySite,
    ) -> Result<Self, AccountError> {
        Ok(Self {
            pool,
            clock,
            ids,
            limiter,
            passwords: Passwords::new()?,
            keys,
            site,
        })
    }

    /// Creates an account that works once its address is confirmed.
    ///
    /// The answer is the same for an address that is taken. An account that was
    /// never confirmed takes the new name and password: its first registrant has
    /// not shown that the address is theirs.
    pub async fn register(&self, caller: &Caller, new: Registration) -> Result<(), AccountError> {
        let email = new.email.trim();
        let first = profile::required_name("firstName", &new.first_name, 200);
        let last = profile::optional_name("lastName", new.last_name.as_deref(), 200);
        let mut problems: Vec<_> = [first.err(), last.err()].into_iter().flatten().collect();
        if email.parse::<Address>().is_err() {
            problems.push(("email", "NOT_VALID"));
        }
        if let Some(code) = password::problem(&new.password, Some(email)) {
            problems.push(("password", code));
        }
        let (Ok(first), Ok(last), true) = (first, last, problems.is_empty()) else {
            return Err(AccountError::Invalid(problems));
        };
        let name = (first, last);
        self.use_quota(figures::OPEN_BY_ADDRESS, &caller.address)
            .await?;
        self.use_quota(figures::REGISTER, &email.to_lowercase())
            .await?;
        // Checked before the address is looked up, so the answer stays the same
        // whether or not it has an account.
        let accepted = self.terms_for_registration(&new.accepted).await?;

        let hash = self.passwords.hash(&new.password).await?;
        if let Some(user) = self.find(email).await? {
            return self
                .register_again(caller, user, name, &hash, &accepted)
                .await;
        }
        let user = UserId(self.ids.next_id());
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let added = sqlx::query!(
            "INSERT INTO users (id, first_name, last_name, email) VALUES ($1, $2, $3, $4)
             ON CONFLICT DO NOTHING",
            user.0,
            first,
            last,
            email,
        )
        .execute(tx.connection())
        .await?;
        if added.rows_affected() == 0 {
            // Someone registered the same address in the meantime.
            drop(tx);
            let user = self.find(email).await?;
            let user = user.ok_or(AccountError::Internal("register_conflict"))?;
            return self
                .register_again(caller, user, name, &hash, &accepted)
                .await;
        }
        set_password(&mut tx, &hash).await?;
        self.note(&mut tx, caller, "account.registered").await?;
        self.record_terms(&mut tx, caller, &accepted, legal::Way::Registration)
            .await?;
        self.notify(&mut tx, caller, Notice::VerifyEmail).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn register_again(
        &self,
        caller: &Caller,
        user: UserId,
        (first, last): (&str, Option<&str>),
        hash: &str,
        accepted: &[legal::Summary],
    ) -> Result<(), AccountError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        // Also locks the row, so that a link opened now sees one state or the other.
        let pending = sqlx::query!(
            "UPDATE users SET first_name = $2, last_name = $3, updated_at = now()
              WHERE id = $1 AND email_verified_at IS NULL AND status = 'active'",
            user.0,
            first,
            last,
        )
        .execute(tx.connection())
        .await?;
        if pending.rows_affected() == 1 {
            set_password(&mut tx, hash).await?;
            self.note(&mut tx, caller, "account.registered").await?;
            self.record_terms(&mut tx, caller, accepted, legal::Way::Registration)
                .await?;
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
    ) -> Result<Opened, AccountError> {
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
        // Nobody needs telling that the device they just registered with is new.
        let start = Start {
            stay: false,
            tell: false,
        };
        let opened = self.start_session(&mut tx, caller, passed, start).await?;
        tx.commit().await?;
        self.limiter
            .succeeded(figures::LINK_PASSWORD, &subject)
            .await?;
        self.end_previous(caller).await?;
        Ok(opened)
    }

    /// Signs in with an address and a password, and a code if the account has a
    /// second step. Without the code the answer is
    /// [`AccountError::SecondStepNeeded`], and all of it is sent again with one.
    /// `stay` keeps the session when the browser closes (D-143).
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
        stay: bool,
    ) -> Result<Opened, AccountError> {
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
        let Some(user) = user else {
            return Err(AccountError::WrongCredentials);
        };
        if !right {
            self.note_alone(user, caller, "sign_in.wrong_password")
                .await?;
            return Err(AccountError::WrongCredentials);
        }
        self.count_code(caller, user, code).await?;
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
        let passed = match self.pass_second_step(&mut tx, caller, code).await {
            Err(AccountError::WrongCode) => {
                drop(tx);
                self.note_alone(user, caller, "sign_in.wrong_code").await?;
                return Err(AccountError::WrongCode);
            }
            result => result?,
        };
        if let Some(hash) = new_hash {
            set_password(&mut tx, &hash).await?;
        }
        let start = Start { stay, tell: true };
        let opened = self.start_session(&mut tx, caller, passed, start).await?;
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
        Ok(opened)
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
            r#"SELECT id, first_name, last_name, display_name, email, language, time_zone, country,
                      is_staff AND EXISTS (SELECT 1 FROM staff_roles r WHERE r.user_id = users.id)
                          AND NOT EXISTS (SELECT 1 FROM staff_suspensions s
                                           WHERE s.user_id = users.id)
                          AS "staff!"
                 FROM users WHERE id = $1"#,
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

    async fn is_staff(&self, tx: &mut UserTx) -> Result<bool, sqlx::Error> {
        let user = tx.user();
        sqlx::query_scalar!("SELECT is_staff FROM users WHERE id = $1", user.0)
            .fetch_one(tx.connection())
            .await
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
