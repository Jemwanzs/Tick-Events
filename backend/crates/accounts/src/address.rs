//! Changing the address of an account. The new one counts once a link sent to it
//! was opened inside a session of the same person, and the old one is told.

use secrecy::{ExposeSecret, SecretString};
use tickevents_audit::Changes;
use tickevents_email::Address;
use tickevents_tenancy::UserTx;
use time::Duration;

use crate::{AccountError, Accounts, Caller, Secret, SignedIn, figures, notice::Notice};

/// How long both addresses are kept, so that the old one can still be told.
pub(crate) const KEPT: Duration = Duration::days(30);

impl Accounts {
    /// Sends a link to the new address. The answer is the same if it belongs to
    /// another account; only its owner is told.
    pub async fn request_email_change(
        &self,
        caller: &Caller,
        person: SignedIn,
        email: &str,
    ) -> Result<(), AccountError> {
        person.must_be_confirmed()?;
        let email = email.trim();
        if email.parse::<Address>().is_err() {
            return Err(AccountError::Invalid(vec![("email", "NOT_VALID")]));
        }
        let old = self.account(person.user).await?.email;
        if old == email {
            return Err(AccountError::Invalid(vec![("email", "UNCHANGED")]));
        }
        self.use_quota(figures::CHANGE_BY_PERSON, &person.user.0.to_string())
            .await?;
        self.use_quota(figures::CHANGE, &email.to_lowercase())
            .await?;

        // Writing one's own address in other capitals is allowed.
        let owner = self.find(email).await?.filter(|user| *user != person.user);
        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        // A new request replaces the one before, and its links.
        sqlx::query!(
            "DELETE FROM email_changes WHERE user_id = $1 AND confirmed_at IS NULL",
            person.user.0,
        )
        .execute(tx.connection())
        .await?;
        if owner.is_none() {
            let change = self.ids.next_id();
            sqlx::query!(
                "INSERT INTO email_changes (id, user_id, old_email, new_email, created_at)
                 VALUES ($1, $2, $3, $4, $5)",
                change,
                person.user.0,
                old,
                email,
                self.clock.now(),
            )
            .execute(tx.connection())
            .await?;
            self.notify(&mut tx, caller, Notice::ConfirmNewAddress { change })
                .await?;
        }
        self.note(&mut tx, caller, "email.change_requested").await?;
        tx.commit().await?;
        if let Some(owner) = owner {
            let mut tx = UserTx::begin(&self.pool, owner).await?;
            self.notify(&mut tx, caller, Notice::AccountExists).await?;
            tx.commit().await?;
        }
        Ok(())
    }

    /// Takes the new address into use. Only inside a session of the person who
    /// asked: if they mistyped it, whoever gets the link must not take over the
    /// account by opening it.
    pub async fn confirm_email_change(
        &self,
        caller: &Caller,
        person: SignedIn,
        link: &SecretString,
    ) -> Result<(), AccountError> {
        self.use_quota(figures::LINK_BY_ADDRESS, &caller.address)
            .await?;
        let link: Secret = link
            .expose_secret()
            .parse()
            .map_err(|()| AccountError::LinkNotValid)?;
        let now = self.clock.now();
        let mut tx = UserTx::begin(&self.pool, person.user).await?;
        self.lock(&mut tx).await?;
        let change = sqlx::query!(
            "SELECT c.id, c.new_email
               FROM email_tokens t
               JOIN email_changes c ON c.user_id = t.user_id AND c.id = t.email_change_id
              WHERE t.user_id = $1 AND t.secret_hash = $2 AND t.expires_at > $3
                AND c.confirmed_at IS NULL",
            person.user.0,
            &link.hash()[..],
            now,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(AccountError::LinkNotValid)?;
        sqlx::query!(
            "UPDATE users SET email = $2, email_verified_at = $3, updated_at = now() WHERE id = $1",
            person.user.0,
            change.new_email,
            now,
        )
        .execute(tx.connection())
        .await
        .map_err(|error| match error.as_database_error() {
            // Someone else registered it in the meantime.
            Some(problem) if problem.is_unique_violation() => AccountError::LinkNotValid,
            _ => error.into(),
        })?;
        sqlx::query!(
            "UPDATE email_changes SET confirmed_at = $2 WHERE id = $1",
            change.id,
            now,
        )
        .execute(tx.connection())
        .await?;
        // With it go the links sent to the old address, such as one for a new password.
        sqlx::query!("DELETE FROM email_tokens WHERE user_id = $1", person.user.0)
            .execute(tx.connection())
            .await?;
        let changes = Changes::none().hidden("email");
        self.note_changes(&mut tx, caller, "email.changed", changes)
            .await?;
        let told = Notice::AddressChanged { change: change.id };
        self.notify(&mut tx, caller, told).await?;
        tx.commit().await?;
        Ok(())
    }
}
