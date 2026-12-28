//! Two-step sign-in, and confirming who someone is inside a session.
//!
//! A session cannot start without a [`Passed`]. Only [`Accounts::pass_second_step`]
//! makes one, and [`Passed::by_passkey`] for a verified passkey, so no way in can
//! forget the second step.

use secrecy::SecretString;
use tickevents_core::id::UserId;
use tickevents_limits::Decision;
use tickevents_tenancy::UserTx;

use crate::{
    AccountError, Accounts, Caller, Opened, SignedIn,
    code::{self, Code},
    figures,
    notice::Notice,
    sealed::Sealed,
};

const RECOVERY_CODES: usize = 10;

/// The second step was passed, or the account has none.
pub(crate) struct Passed(());

impl Passed {
    /// A passkey that its device unlocked with a PIN, fingerprint or face counts as
    /// both steps (D-289). Only for an answer the passkey library accepted with the
    /// person verified.
    pub(crate) fn by_passkey() -> Self {
        Self(())
    }
}

/// Whether a person uses two-step sign-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecondStep {
    pub enabled: bool,
    /// Recovery codes not used yet.
    pub recovery_codes: i64,
}

impl Accounts {
    pub async fn second_step(&self, user: UserId) -> Result<SecondStep, AccountError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let row = sqlx::query!(
            r#"SELECT EXISTS (SELECT 1 FROM user_factors
                               WHERE user_id = $1 AND enabled_at IS NOT NULL) AS "enabled!",
                      (SELECT count(*) FROM recovery_codes WHERE user_id = $1) AS "codes!""#,
            user.0,
        )
        .fetch_one(tx.connection())
        .await?;
        Ok(SecondStep {
            enabled: row.enabled,
            recovery_codes: row.codes,
        })
    }

    /// Makes the secret to add to an authenticator app, in base32. Nothing
    /// changes until a code from the app is given: an app in use keeps working until
    /// then. Starting again replaces the secret.
    pub async fn prepare_second_step(
        &self,
        person: SignedIn,
    ) -> Result<SecretString, AccountError> {
        person.must_be_confirmed()?;
        let secret = code::new_app_secret().map_err(|_| AccountError::Internal("random"))?;
        let sealed = self.keys.seal(person.user.0.as_bytes(), &secret)?;
        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        self.lock(&mut tx).await?;
        let beside = sqlx::query!(
            "UPDATE user_factors SET next_secret = $2, next_key_id = $3
              WHERE user_id = $1 AND enabled_at IS NOT NULL",
            person.user.0,
            sealed.bytes,
            sealed.key_id,
        )
        .execute(tx.connection())
        .await?;
        if beside.rows_affected() == 0 {
            sqlx::query!(
                "INSERT INTO user_factors (user_id, secret, key_id) VALUES ($1, $2, $3)
                 ON CONFLICT (user_id) DO UPDATE SET secret = excluded.secret, key_id = excluded.key_id",
                person.user.0,
                sealed.bytes,
                sealed.key_id,
            )
            .execute(tx.connection())
            .await?;
        }
        tx.commit().await?;
        Ok(code::base32(&secret).into())
    }

    /// Takes the prepared app into use with a first code from it, in place of the one
    /// before if there was one. Ends every other session: they started without it.
    /// Returns the recovery codes, which are never shown again.
    pub async fn enable_second_step(
        &self,
        caller: &Caller,
        person: SignedIn,
        code: &SecretString,
    ) -> Result<Vec<String>, AccountError> {
        person.must_be_confirmed()?;
        let subject = person.user.0.to_string();
        self.count_attempt(figures::CODE, &subject).await?;
        let Some(Code::App(code)) = Code::read(code) else {
            return Err(AccountError::WrongCode);
        };

        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        // Waits for a sign-in under way, whose session is then ended below.
        self.lock(&mut tx).await?;
        let replaced = sqlx::query!(
            "UPDATE user_factors
                SET secret = next_secret, key_id = next_key_id, last_step = 0,
                    next_secret = NULL, next_key_id = NULL
              WHERE user_id = $1 AND next_secret IS NOT NULL",
            person.user.0,
        )
        .execute(tx.connection())
        .await?
        .rows_affected()
            > 0;
        // Otherwise it is the first app, and must be one that is not in use yet.
        sqlx::query!(
            "SELECT user_id FROM user_factors
              WHERE user_id = $1 AND (enabled_at IS NULL OR $2)",
            person.user.0,
            replaced,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(AccountError::NotFound)?;
        self.use_app_code(&mut tx, code).await?;
        sqlx::query!(
            "UPDATE user_factors SET enabled_at = $2 WHERE user_id = $1",
            person.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let codes = self.replace_recovery_codes(&mut tx).await?;
        self.delete_other_sessions(&mut tx, person.session).await?;
        let (action, notice) = if replaced {
            ("second_step.replaced", Notice::SecondStepReplaced)
        } else {
            ("second_step.enabled", Notice::SecondStepOn)
        };
        self.note(&mut tx, caller, action).await?;
        self.notify(&mut tx, caller, notice).await?;
        tx.commit().await?;
        self.limiter.succeeded(figures::CODE, &subject).await?;
        Ok(codes)
    }

    /// Not for staff, who move to a new app without a moment in between.
    pub async fn disable_second_step(
        &self,
        caller: &Caller,
        person: SignedIn,
    ) -> Result<(), AccountError> {
        person.must_be_confirmed()?;
        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        self.lock(&mut tx).await?;
        if self.is_staff(&mut tx).await? {
            return Err(AccountError::Staff);
        }
        let removed = sqlx::query!(
            "DELETE FROM user_factors WHERE user_id = $1 AND enabled_at IS NOT NULL",
            person.user.0,
        )
        .execute(tx.connection())
        .await?;
        if removed.rows_affected() == 0 {
            return Err(AccountError::NotFound);
        }
        sqlx::query!(
            "DELETE FROM recovery_codes WHERE user_id = $1",
            person.user.0
        )
        .execute(tx.connection())
        .await?;
        self.note(&mut tx, caller, "second_step.disabled").await?;
        self.notify(&mut tx, caller, Notice::SecondStepOff).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Makes new recovery codes. The old ones stop working.
    pub async fn renew_recovery_codes(
        &self,
        caller: &Caller,
        person: SignedIn,
    ) -> Result<Vec<String>, AccountError> {
        person.must_be_confirmed()?;
        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        self.lock(&mut tx).await?;
        sqlx::query!(
            "SELECT user_id FROM user_factors WHERE user_id = $1 AND enabled_at IS NOT NULL",
            person.user.0,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(AccountError::NotFound)?;
        let codes = self.replace_recovery_codes(&mut tx).await?;
        self.note(&mut tx, caller, "recovery_codes.replaced")
            .await?;
        self.notify(&mut tx, caller, Notice::RecoveryCodesReplaced)
            .await?;
        tx.commit().await?;
        Ok(codes)
    }

    /// Confirms who is using a session, for the next minutes. The session gets a
    /// new value, so that a copy of the old one does not become trusted too.
    pub async fn confirm_identity(
        &self,
        caller: &Caller,
        person: SignedIn,
        password: &SecretString,
        code: Option<&SecretString>,
    ) -> Result<Opened, AccountError> {
        let mut tx = self.prove(caller, person, password, code).await?;
        let opened = self.renew_session(&mut tx, person.session).await?;
        tx.commit().await?;
        self.proven(person.user).await?;
        Ok(opened)
    }

    /// Sets a new password, and ends every other session. The current one is
    /// always asked for, however recently the person signed in.
    pub async fn change_password(
        &self,
        caller: &Caller,
        person: SignedIn,
        current: &SecretString,
        code: Option<&SecretString>,
        new: &SecretString,
    ) -> Result<Opened, AccountError> {
        let email = self.account(person.user).await?.email;
        if let Some(code) = crate::password::problem(new, Some(&email)) {
            return Err(AccountError::Invalid(vec![("newPassword", code)]));
        }
        let hash = self.passwords.hash(new).await?;
        let mut tx = self.prove(caller, person, current, code).await?;
        crate::set_password(&mut tx, &hash).await?;
        // A link asked for earlier would undo the change.
        sqlx::query!(
            "DELETE FROM email_tokens WHERE user_id = $1 AND purpose = 'reset_password'",
            person.user.0,
        )
        .execute(tx.connection())
        .await?;
        self.delete_other_sessions(&mut tx, person.session).await?;
        let opened = self.renew_session(&mut tx, person.session).await?;
        self.note(&mut tx, caller, "password.changed").await?;
        self.notify(&mut tx, caller, Notice::PasswordChanged)
            .await?;
        tx.commit().await?;
        self.proven(person.user).await?;
        Ok(opened)
    }

    /// Checks the password, and the code if there is a second step. Returns a
    /// transaction in which neither can change any more.
    async fn prove(
        &self,
        caller: &Caller,
        person: SignedIn,
        password: &SecretString,
        code: Option<&SecretString>,
    ) -> Result<UserTx, AccountError> {
        let subject = person.user.0.to_string();
        self.count_attempt(figures::CONFIRM, &subject).await?;
        self.count_code(caller, person.user, code).await?;
        let hash = self.password_of(person.user).await?;
        if !self.passwords.matches(password, hash.as_deref()).await? {
            self.note_alone(person.user, caller, "identity.wrong_password")
                .await?;
            return Err(AccountError::WrongCredentials);
        }
        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        self.lock_unchanged(&mut tx, hash.as_deref()).await?;
        match self.pass_second_step(&mut tx, caller, code).await {
            Err(AccountError::WrongCode) => {
                drop(tx);
                self.note_alone(person.user, caller, "identity.wrong_code")
                    .await?;
                Err(AccountError::WrongCode)
            }
            result => result.map(|_| tx),
        }
    }

    /// After a commit: earlier mistakes no longer count.
    async fn proven(&self, user: UserId) -> Result<(), AccountError> {
        let subject = user.0.to_string();
        self.limiter.succeeded(figures::CONFIRM, &subject).await?;
        self.limiter.succeeded(figures::CODE, &subject).await?;
        Ok(())
    }

    /// Counts a try before anything is known about it. Call it outside a
    /// transaction, because a failed one would take the count back. Too many tries
    /// mean that someone may have the password, so the owner is told, once a day.
    pub(crate) async fn count_code(
        &self,
        caller: &Caller,
        user: UserId,
        code: Option<&SecretString>,
    ) -> Result<(), AccountError> {
        if code.is_none() {
            return Ok(());
        }
        let subject = user.0.to_string();
        let counted = self.count_attempt(figures::CODE, &subject).await;
        if matches!(counted, Err(AccountError::TooMany(_))) {
            let now = self.clock.now();
            let untold = self.limiter.take(figures::CODES_GUESSED, &subject, now);
            if matches!(untold.await?, Decision::Allowed) {
                let mut tx = UserTx::begin(&self.pool, user).await?;
                self.notify(&mut tx, caller, Notice::CodesGuessed).await?;
                tx.commit().await?;
            }
        }
        counted
    }

    /// Uses the code up, if the account has a second step. The account must be
    /// locked.
    pub(crate) async fn pass_second_step(
        &self,
        tx: &mut UserTx,
        caller: &Caller,
        code: Option<&SecretString>,
    ) -> Result<Passed, AccountError> {
        let user = tx.user();
        let enabled = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM user_factors
                               WHERE user_id = $1 AND enabled_at IS NOT NULL) AS "enabled!""#,
            user.0,
        )
        .fetch_one(tx.connection())
        .await?;
        if !enabled {
            return Ok(Passed(()));
        }
        let code = code.ok_or(AccountError::SecondStepNeeded)?;
        match Code::read(code).ok_or(AccountError::WrongCode)? {
            Code::App(code) => self.use_app_code(tx, code).await?,
            Code::Recovery(hash) => {
                let used = sqlx::query!(
                    "DELETE FROM recovery_codes WHERE user_id = $1 AND code_hash = $2",
                    user.0,
                    &hash[..],
                )
                .execute(tx.connection())
                .await?;
                if used.rows_affected() == 0 {
                    return Err(AccountError::WrongCode);
                }
                self.note(tx, caller, "recovery_code.used").await?;
                self.notify(tx, caller, Notice::RecoveryCodeUsed).await?;
            }
        }
        Ok(Passed(()))
    }

    /// Accepts each code once. Encrypts the secret again, so that it moves to the
    /// newest key by being used.
    async fn use_app_code(&self, tx: &mut UserTx, code: u32) -> Result<(), AccountError> {
        let user = tx.user();
        let factor = sqlx::query!(
            "SELECT secret, key_id, last_step FROM user_factors WHERE user_id = $1 FOR UPDATE",
            user.0,
        )
        .fetch_one(tx.connection())
        .await?;
        let sealed = Sealed {
            key_id: factor.key_id,
            bytes: factor.secret,
        };
        let secret = self.keys.open(user.0.as_bytes(), &sealed)?;
        let step = code::matching_step(&secret, code, factor.last_step, self.clock.now())
            .ok_or(AccountError::WrongCode)?;
        let sealed = self.keys.seal(user.0.as_bytes(), &secret)?;
        sqlx::query!(
            "UPDATE user_factors SET last_step = $2, secret = $3, key_id = $4 WHERE user_id = $1",
            user.0,
            step,
            sealed.bytes,
            sealed.key_id,
        )
        .execute(tx.connection())
        .await?;
        Ok(())
    }

    async fn replace_recovery_codes(&self, tx: &mut UserTx) -> Result<Vec<String>, AccountError> {
        let user = tx.user();
        let mut shown = Vec::with_capacity(RECOVERY_CODES);
        let mut hashes = Vec::with_capacity(RECOVERY_CODES);
        for _ in 0..RECOVERY_CODES {
            let (code, hash) =
                code::new_recovery_code().map_err(|_| AccountError::Internal("random"))?;
            shown.push(code);
            hashes.push(hash.to_vec());
        }
        sqlx::query!("DELETE FROM recovery_codes WHERE user_id = $1", user.0)
            .execute(tx.connection())
            .await?;
        sqlx::query!(
            "INSERT INTO recovery_codes (user_id, code_hash) SELECT $1, unnest($2::bytea[])",
            user.0,
            &hashes,
        )
        .execute(tx.connection())
        .await?;
        Ok(shown)
    }
}
