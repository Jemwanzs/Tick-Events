//! Passkeys (D-289, D-197): a key made by the person's device, which never leaves
//! it. The device asks for its PIN, fingerprint or face before it signs, so one
//! passkey counts as both steps of a sign-in, and the device limits the tries.
//!
//! Signing in names no address: the device says which account its key is for. No
//! answer can therefore show whether an address has an account.
//!
//! Each sign-in, new passkey or confirmation is a ceremony: the server makes a
//! challenge, the device signs it, and the server checks the answer. The challenge
//! is kept in the database, is used once, and lasts [`CEREMONY`].

use secrecy::{ExposeSecret, SecretString};
use serde_json::Value;
use tickevents_core::id::UserId;
use tickevents_tenancy::{LookupTx, UserTx};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;
use webauthn_rs::prelude::{
    DiscoverableAuthentication, Passkey, PasskeyAuthentication, PasskeyRegistration,
    PublicKeyCredential, RegisterPublicKeyCredential, Url, Webauthn, WebauthnBuilder,
};

use crate::{
    AccountError, Accounts, Caller, Opened, Secret, SignedIn, figures, notice::Notice,
    profile::required_name, second_step::Passed, session::Start,
};

/// How long the device may take, and the challenge lasts.
pub const CEREMONY: Duration = Duration::minutes(5);

/// The most passkeys one account may have.
pub const MOST: i64 = 10;

/// What each ceremony is for. The database knows the same names.
#[derive(Debug, Clone, Copy)]
enum Purpose {
    SignIn,
    Add,
    Confirm,
}

impl Purpose {
    fn as_str(self) -> &'static str {
        match self {
            Self::SignIn => "sign_in",
            Self::Add => "add",
            Self::Confirm => "confirm",
        }
    }
}

/// The site the passkeys belong to. A device signs only for the site its key was
/// made for, and the browser says which page asked, so a key or an answer from
/// another site is refused.
pub struct PasskeySite(Webauthn);

impl PasskeySite {
    /// `origin` is where people open the web app, such as `https://example.com`.
    pub fn new(origin: &str) -> Result<Self, AccountError> {
        let origin = Url::parse(origin).map_err(|_| AccountError::Internal("web_origin"))?;
        let host = origin
            .host_str()
            .ok_or(AccountError::Internal("web_origin"))?;
        let webauthn = WebauthnBuilder::new(host, &origin)
            .and_then(|builder| {
                builder
                    .rp_name("Tick'Events")
                    .timeout(std::time::Duration::from_secs(300))
                    .build()
            })
            .map_err(|_| AccountError::Internal("web_origin"))?;
        Ok(Self(webauthn))
    }
}

/// A ceremony that has begun: the options for the browser to give the device, and
/// the value that the answer must come back with.
#[derive(Debug)]
pub struct Ceremony {
    pub secret: Secret,
    /// `publicKey` options, for `navigator.credentials`, with binary values in
    /// base64url.
    pub options: Value,
}

/// One of a person's passkeys, as shown to them.
#[derive(Debug)]
pub struct PasskeyItem {
    pub id: Uuid,
    pub name: String,
    pub created_at: OffsetDateTime,
    pub last_used_at: Option<OffsetDateTime>,
    /// Whether the device keeps a copy elsewhere, such as in the person's cloud
    /// account, so that their other devices have it too.
    pub synced: bool,
}

impl Accounts {
    /// Begins a sign-in with a passkey. Anyone may ask; the address is limited.
    pub async fn begin_passkey_sign_in(&self, caller: &Caller) -> Result<Ceremony, AccountError> {
        self.use_quota(figures::SIGN_IN_BY_ADDRESS, &caller.address)
            .await?;
        let (options, state) = self
            .site
            .0
            .start_discoverable_authentication()
            .map_err(|_| AccountError::Internal("passkey_options"))?;
        let mut options = options_of(&options)?;
        // A button asks for it; the library assumes a form's suggestions.
        if let Some(options) = options.as_object_mut() {
            options.remove("mediation");
        }
        let state = state_of(&state)?;
        let secret = new_secret()?;
        let mut tx = LookupTx::secret(&self.pool, &secret.hash()).await?;
        self.keep(tx.connection(), &secret, Purpose::SignIn, None, state)
            .await?;
        tx.commit().await?;
        Ok(ceremony(secret, options))
    }

    /// Signs in with the device's answer. Every refusal is the same one, whether
    /// the key is unknown, from another site, or its answer is wrong.
    pub async fn finish_passkey_sign_in(
        &self,
        caller: &Caller,
        ceremony: &SecretString,
        answer: Value,
        stay: bool,
    ) -> Result<Opened, AccountError> {
        self.count_attempt(figures::PASSKEY_BY_ADDRESS, &caller.address)
            .await?;
        let state = self.take(ceremony, Purpose::SignIn, None).await?;
        let state: DiscoverableAuthentication = from_state(state)?;
        let answer: PublicKeyCredential =
            serde_json::from_value(answer).map_err(|_| AccountError::PasskeyRefused)?;
        let (user, credential_id) = self
            .site
            .0
            .identify_discoverable_authentication(&answer)
            .map_err(|_| AccountError::PasskeyRefused)?;
        let user = UserId(user);

        let mut tx = UserTx::begin(&self.pool, user).await?;
        // The account first, as everywhere else, then its passkey.
        let verified = self
            .lock(&mut tx)
            .await
            .map_err(|_| AccountError::PasskeyRefused)?;
        let found = self.passkey_by_credential(&mut tx, credential_id).await?;
        let (Some((id, mut passkey)), true) = (found, verified) else {
            return Err(AccountError::PasskeyRefused);
        };
        let checked = self
            .site
            .0
            .finish_discoverable_authentication_v2(&answer, state, &passkey);
        let result = match checked {
            Ok(result) if result.user_verified() => result,
            _ => {
                drop(tx);
                self.note_alone(user, caller, "passkey.refused").await?;
                return Err(AccountError::PasskeyRefused);
            }
        };
        passkey.update_credential(&result);
        self.used(&mut tx, id, &passkey).await?;
        let passed = Passed::by_passkey();
        let start = Start { stay, tell: true };
        let opened = self.start_session(&mut tx, caller, passed, start).await?;
        tx.commit().await?;
        self.limiter
            .succeeded(figures::PASSKEY_BY_ADDRESS, &caller.address)
            .await?;
        self.end_previous(caller).await?;
        Ok(opened)
    }

    /// The person's passkeys, newest first.
    pub async fn passkeys(&self, user: UserId) -> Result<Vec<PasskeyItem>, AccountError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let rows = sqlx::query!(
            r#"SELECT id, name, created_at, last_used_at,
                      coalesce((credential #>> '{cred,backup_state}')::boolean, false) AS "synced!"
                 FROM passkeys WHERE user_id = $1
                ORDER BY created_at DESC, id DESC"#,
            user.0,
        )
        .fetch_all(tx.connection())
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| PasskeyItem {
                id: row.id,
                name: row.name,
                created_at: row.created_at,
                last_used_at: row.last_used_at,
                synced: row.synced,
            })
            .collect())
    }

    /// Begins adding a passkey for this account. Needs a confirmed identity.
    pub async fn begin_passkey(&self, person: SignedIn) -> Result<Ceremony, AccountError> {
        person.must_be_confirmed()?;
        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        let account = sqlx::query!(
            "SELECT email, first_name, display_name FROM users WHERE id = $1",
            person.user.0,
        )
        .fetch_one(tx.connection())
        .await?;
        let existing = self.all_passkeys(&mut tx).await?;
        drop(tx);
        if existing.len() as i64 >= MOST {
            return Err(AccountError::Invalid(vec![("passkeys", "TOO_MANY")]));
        }
        // The same device does not make a second key for the account.
        let exclude = existing
            .iter()
            .map(|(_, passkey)| passkey.cred_id().clone())
            .collect();
        let shown = account
            .display_name
            .as_deref()
            .unwrap_or(&account.first_name);
        let (options, state) = self
            .site
            .0
            .start_passkey_registration(person.user.0, &account.email, shown, Some(exclude))
            .map_err(|_| AccountError::Internal("passkey_options"))?;
        let mut options = options_of(&options)?;
        // Kept on the device, so that it can sign in without an address (D-197).
        if let Some(selection) = options.pointer_mut("/publicKey/authenticatorSelection") {
            selection["residentKey"] = Value::from("required");
            selection["requireResidentKey"] = Value::from(true);
        }
        let state = state_of(&state)?;
        self.keep_for(person, Purpose::Add, state, options).await
    }

    /// Adds the passkey the device made. Needs a confirmed identity, in the session
    /// that began it.
    pub async fn add_passkey(
        &self,
        caller: &Caller,
        person: SignedIn,
        ceremony: &SecretString,
        answer: Value,
        name: &str,
    ) -> Result<Uuid, AccountError> {
        person.must_be_confirmed()?;
        let name = required_name("name", name, 60)
            .map_err(|problem| AccountError::Invalid(vec![problem]))?;
        let state = self.take(ceremony, Purpose::Add, Some(person)).await?;
        let state: PasskeyRegistration = from_state(state)?;
        let answer: RegisterPublicKeyCredential =
            serde_json::from_value(answer).map_err(|_| AccountError::PasskeyRefused)?;
        let passkey = self
            .site
            .0
            .finish_passkey_registration(&answer, &state)
            .map_err(|_| AccountError::PasskeyRefused)?;
        let credential =
            serde_json::to_value(&passkey).map_err(|_| AccountError::Internal("passkey"))?;

        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        self.lock(&mut tx).await?;
        let count = sqlx::query_scalar!(
            r#"SELECT count(*) AS "count!" FROM passkeys WHERE user_id = $1"#,
            person.user.0,
        )
        .fetch_one(tx.connection())
        .await?;
        if count >= MOST {
            return Err(AccountError::Invalid(vec![("passkeys", "TOO_MANY")]));
        }
        let id = self.ids.next_id();
        let added = sqlx::query!(
            "INSERT INTO passkeys (id, user_id, credential_id, credential, name, created_at)
             VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (credential_id) DO NOTHING",
            id,
            person.user.0,
            &passkey.cred_id()[..],
            credential,
            name,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        // Already one of the account's own, or another account's: devices make a new
        // value for each key, so this is no device the person should be using.
        if added.rows_affected() == 0 {
            return Err(AccountError::PasskeyRefused);
        }
        self.note(&mut tx, caller, "passkey.added").await?;
        self.notify(&mut tx, caller, Notice::PasskeyAdded).await?;
        tx.commit().await?;
        Ok(id)
    }

    pub async fn rename_passkey(
        &self,
        user: UserId,
        id: Uuid,
        name: &str,
    ) -> Result<(), AccountError> {
        let name = required_name("name", name, 60)
            .map_err(|problem| AccountError::Invalid(vec![problem]))?;
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let renamed = sqlx::query!(
            "UPDATE passkeys SET name = $3 WHERE id = $1 AND user_id = $2",
            id,
            user.0,
            name,
        )
        .execute(tx.connection())
        .await?;
        if renamed.rows_affected() == 0 {
            return Err(AccountError::NotFound);
        }
        tx.commit().await?;
        Ok(())
    }

    /// Removes a passkey. Needs a confirmed identity. Sessions stay: the person
    /// may have removed it because the device is gone, and ends those separately.
    pub async fn remove_passkey(
        &self,
        caller: &Caller,
        person: SignedIn,
        id: Uuid,
    ) -> Result<(), AccountError> {
        person.must_be_confirmed()?;
        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        let removed = sqlx::query!(
            "DELETE FROM passkeys WHERE id = $1 AND user_id = $2",
            id,
            person.user.0,
        )
        .execute(tx.connection())
        .await?;
        if removed.rows_affected() == 0 {
            return Err(AccountError::NotFound);
        }
        self.note(&mut tx, caller, "passkey.removed").await?;
        self.notify(&mut tx, caller, Notice::PasskeyRemoved).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Begins confirming who is using the session with one of their passkeys, in
    /// place of the password and code. Not found when they have none.
    pub async fn begin_passkey_confirmation(
        &self,
        person: SignedIn,
    ) -> Result<Ceremony, AccountError> {
        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        let passkeys: Vec<Passkey> = self
            .all_passkeys(&mut tx)
            .await?
            .into_iter()
            .map(|(_, passkey)| passkey)
            .collect();
        drop(tx);
        if passkeys.is_empty() {
            return Err(AccountError::NotFound);
        }
        let (options, state) = self
            .site
            .0
            .start_passkey_authentication(&passkeys)
            .map_err(|_| AccountError::Internal("passkey_options"))?;
        let options = options_of(&options)?;
        let state = state_of(&state)?;
        self.keep_for(person, Purpose::Confirm, state, options)
            .await
    }

    /// Confirms who is using the session, as the password and code do. The session
    /// gets a new value.
    pub async fn confirm_with_passkey(
        &self,
        caller: &Caller,
        person: SignedIn,
        ceremony: &SecretString,
        answer: Value,
    ) -> Result<Opened, AccountError> {
        let subject = person.user.0.to_string();
        self.count_attempt(figures::CONFIRM, &subject).await?;
        let state = self.take(ceremony, Purpose::Confirm, Some(person)).await?;
        let state: PasskeyAuthentication = from_state(state)?;
        let answer: PublicKeyCredential =
            serde_json::from_value(answer).map_err(|_| AccountError::PasskeyRefused)?;

        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        self.lock(&mut tx).await?;
        let checked = self.site.0.finish_passkey_authentication(&answer, &state);
        let result = match checked {
            Ok(result) if result.user_verified() => result,
            _ => {
                drop(tx);
                self.note_alone(person.user, caller, "passkey.refused")
                    .await?;
                return Err(AccountError::PasskeyRefused);
            }
        };
        // Removed since the ceremony began.
        let Some((id, mut passkey)) = self
            .passkey_by_credential(&mut tx, result.cred_id())
            .await?
        else {
            return Err(AccountError::PasskeyRefused);
        };
        passkey.update_credential(&result);
        self.used(&mut tx, id, &passkey).await?;
        let opened = self.renew_session(&mut tx, person.session).await?;
        tx.commit().await?;
        self.limiter.succeeded(figures::CONFIRM, &subject).await?;
        Ok(opened)
    }

    async fn keep_for(
        &self,
        person: SignedIn,
        purpose: Purpose,
        state: Value,
        options: Value,
    ) -> Result<Ceremony, AccountError> {
        let secret = new_secret()?;
        let tx = LookupTx::secret(&self.pool, &secret.hash()).await?;
        let mut tx = tx.into_user(person.user).await?;
        self.keep(tx.connection(), &secret, purpose, Some(person), state)
            .await?;
        tx.commit().await?;
        Ok(ceremony(secret, options))
    }

    async fn keep(
        &self,
        connection: &mut sqlx::PgConnection,
        secret: &Secret,
        purpose: Purpose,
        person: Option<SignedIn>,
        state: Value,
    ) -> Result<(), AccountError> {
        sqlx::query!(
            "INSERT INTO passkey_challenges
                 (secret_hash, purpose, user_id, session_id, state, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
            &secret.hash()[..],
            purpose.as_str(),
            person.map(|person| person.user.0),
            person.map(|person| person.session),
            state,
            self.clock.now() + CEREMONY,
        )
        .execute(connection)
        .await?;
        Ok(())
    }

    /// Uses the ceremony up, whatever happens next: an answer is checked once.
    async fn take(
        &self,
        ceremony: &SecretString,
        purpose: Purpose,
        person: Option<SignedIn>,
    ) -> Result<Value, AccountError> {
        let secret: Secret = ceremony
            .expose_secret()
            .parse()
            .map_err(|()| AccountError::PasskeyRefused)?;
        let mut tx = LookupTx::secret(&self.pool, &secret.hash()).await?;
        let row = sqlx::query!(
            "DELETE FROM passkey_challenges WHERE secret_hash = $1 RETURNING
                 purpose, user_id, session_id, state, expires_at",
            &secret.hash()[..],
        )
        .fetch_optional(tx.connection())
        .await?;
        tx.commit().await?;
        let row = row.ok_or(AccountError::PasskeyRefused)?;
        let same_session = match person {
            Some(person) => {
                row.user_id == Some(person.user.0) && row.session_id == Some(person.session)
            }
            None => row.user_id.is_none(),
        };
        if row.purpose != purpose.as_str() || !same_session || row.expires_at <= self.clock.now() {
            return Err(AccountError::PasskeyRefused);
        }
        Ok(row.state)
    }

    async fn all_passkeys(&self, tx: &mut UserTx) -> Result<Vec<(Uuid, Passkey)>, AccountError> {
        let user = tx.user();
        let rows = sqlx::query!(
            "SELECT id, credential FROM passkeys WHERE user_id = $1",
            user.0
        )
        .fetch_all(tx.connection())
        .await?;
        rows.into_iter()
            .map(|row| Ok((row.id, read_passkey(row.credential)?)))
            .collect()
    }

    async fn passkey_by_credential(
        &self,
        tx: &mut UserTx,
        credential_id: &[u8],
    ) -> Result<Option<(Uuid, Passkey)>, AccountError> {
        let user = tx.user();
        let row = sqlx::query!(
            "SELECT id, credential FROM passkeys
              WHERE user_id = $1 AND credential_id = $2 FOR UPDATE",
            user.0,
            credential_id,
        )
        .fetch_optional(tx.connection())
        .await?;
        row.map(|row| Ok((row.id, read_passkey(row.credential)?)))
            .transpose()
    }

    /// Saves the counter the device gave, which the next answer must pass: a copy
    /// of the key that answers with an older count is refused.
    async fn used(&self, tx: &mut UserTx, id: Uuid, passkey: &Passkey) -> Result<(), AccountError> {
        let credential =
            serde_json::to_value(passkey).map_err(|_| AccountError::Internal("passkey"))?;
        sqlx::query!(
            "UPDATE passkeys SET credential = $2, last_used_at = $3 WHERE id = $1",
            id,
            credential,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        Ok(())
    }
}

fn new_secret() -> Result<Secret, AccountError> {
    Secret::generate().map_err(|_| AccountError::Internal("random"))
}

fn ceremony(secret: Secret, options: Value) -> Ceremony {
    Ceremony { secret, options }
}

fn options_of(options: &impl serde::Serialize) -> Result<Value, AccountError> {
    serde_json::to_value(options).map_err(|_| AccountError::Internal("passkey_options"))
}

fn state_of(state: &impl serde::Serialize) -> Result<Value, AccountError> {
    serde_json::to_value(state).map_err(|_| AccountError::Internal("passkey_state"))
}

fn from_state<T: serde::de::DeserializeOwned>(state: Value) -> Result<T, AccountError> {
    serde_json::from_value(state).map_err(|_| AccountError::Internal("passkey_state"))
}

fn read_passkey(credential: Value) -> Result<Passkey, AccountError> {
    serde_json::from_value(credential).map_err(|_| AccountError::Internal("passkey"))
}
