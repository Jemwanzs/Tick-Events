//! Accepting the platform's legal documents (D-326): on the form that creates an
//! account, and later when a new version that asks for it comes into force.

use serde_json::json;
use tickevents_audit::Changes;
use tickevents_core::id::UserId;
use tickevents_legal as legal;
use tickevents_tenancy::UserTx;
use uuid::Uuid;

use crate::{AccountError, Accounts, Caller};

/// What an account is asked to accept now, and what it accepted before.
#[derive(Debug)]
pub struct Terms {
    pub pending: Vec<legal::Summary>,
    pub accepted: Vec<legal::Acceptance>,
}

impl Accounts {
    /// The versions a new account must accept, checked against those the form sent.
    /// The form has no country yet, so only documents for everywhere are asked.
    pub(crate) async fn terms_for_registration(
        &self,
        sent: &[Uuid],
    ) -> Result<Vec<legal::Summary>, AccountError> {
        let mut tx = self.pool.begin().await?;
        let asked = legal::required(&mut tx, self.clock.now(), None).await?;
        tx.commit().await?;
        legal::check(&asked, sent, true)
            .map_err(|refusal| AccountError::Invalid(vec![("acceptedVersions", refusal.code())]))
    }

    /// Records acceptances in the account's own transaction, with one entry in its
    /// history naming the versions, if any of them is new.
    pub(crate) async fn record_terms(
        &self,
        tx: &mut UserTx,
        caller: &Caller,
        versions: &[legal::Summary],
        way: legal::Way,
    ) -> Result<(), AccountError> {
        if versions.is_empty() {
            return Ok(());
        }
        let user = tx.user();
        let added = legal::record(
            tx.connection(),
            &*self.ids,
            user,
            versions,
            way,
            self.clock.now(),
        )
        .await?;
        if added > 0 {
            let names: Vec<_> = versions
                .iter()
                .map(|v| json!({ "reference": v.reference, "version": v.number }))
                .collect();
            let changes = Changes::none().field("accepted", serde_json::Value::Null, names);
            self.note_changes(tx, caller, "legal.accepted", changes)
                .await?;
        }
        Ok(())
    }

    /// What the account is asked to accept now, and what it accepted before.
    pub async fn terms(&self, user: UserId) -> Result<Terms, AccountError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let country = country(&mut tx).await?;
        let now = self.clock.now();
        let pending = legal::pending(tx.connection(), user, now, country.as_deref()).await?;
        let accepted = legal::acceptances(tx.connection(), user).await?;
        tx.commit().await?;
        Ok(Terms { pending, accepted })
    }

    /// Accepts some of the versions asked of the account now. Sending one accepted
    /// before changes nothing, so a second click does no harm.
    pub async fn accept_terms(
        &self,
        caller: &Caller,
        user: UserId,
        sent: &[Uuid],
    ) -> Result<(), AccountError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let country = country(&mut tx).await?;
        let asked = legal::required(tx.connection(), self.clock.now(), country.as_deref()).await?;
        let versions = legal::check(&asked, sent, false)
            .map_err(|refusal| AccountError::Invalid(vec![("versions", refusal.code())]))?;
        self.record_terms(&mut tx, caller, &versions, legal::Way::Prompt)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

/// The country the account names, which decides whether a document for one country
/// applies to it.
async fn country(tx: &mut UserTx) -> Result<Option<String>, sqlx::Error> {
    let user = tx.user();
    sqlx::query_scalar!("SELECT country FROM users WHERE id = $1", user.0)
        .fetch_one(tx.connection())
        .await
}
