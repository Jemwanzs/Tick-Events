//! The audit trail. Records are written in the transaction of the change they
//! describe, so neither exists without the other. The database refuses to
//! change or remove them, and sets their time and actor itself.

use serde::Serialize;
use serde_json::{Map, Value, json};
use sqlx::types::Json;
use tickevents_tenancy::{TenantTx, UserTx};
use uuid::Uuid;

/// What changed, field by field. Never put a secret, or personal data that the
/// record does not need, in a value: use [`Changes::hidden`].
#[derive(Debug, Default, Clone, Serialize)]
#[serde(transparent)]
pub struct Changes(Map<String, Value>);

impl Changes {
    pub fn none() -> Self {
        Self::default()
    }

    /// Records the old and the new value.
    #[must_use]
    pub fn field(
        mut self,
        name: &'static str,
        from: impl Into<Value>,
        to: impl Into<Value>,
    ) -> Self {
        self.0.insert(
            name.to_owned(),
            json!({ "from": from.into(), "to": to.into() }),
        );
        self
    }

    /// Records that a field changed, and nothing about its value.
    #[must_use]
    pub fn hidden(mut self, name: &'static str) -> Self {
        self.0.insert(name.to_owned(), json!({ "hidden": true }));
        self
    }
}

/// Something done in a workspace.
#[derive(Debug)]
pub struct Event<'a> {
    pub id: Uuid,
    /// Subject and verb, such as `member.removed`.
    pub action: &'static str,
    /// The kind of record acted on, such as `membership`.
    pub target_kind: &'static str,
    pub target_id: Uuid,
    pub reason: Option<&'a str>,
    pub changes: Changes,
    pub request_id: Option<Uuid>,
}

/// Adds a record to the open workspace. The actor is the person using it.
pub async fn record(tx: &mut TenantTx, event: Event<'_>) -> Result<(), sqlx::Error> {
    let (tenant, user) = (tx.tenant(), tx.user());
    sqlx::query!(
        "INSERT INTO audit_events
             (id, tenant_id, actor_user_id, action, target_kind, target_id, reason, changes, request_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        event.id,
        tenant.0,
        user.0,
        event.action,
        event.target_kind,
        event.target_id,
        event.reason,
        Json(event.changes) as _,
        event.request_id,
    )
    .execute(tx.connection())
    .await?;
    Ok(())
}

/// Something that happened to a person's own account.
#[derive(Debug)]
pub struct AccountEvent {
    pub id: Uuid,
    /// Subject and verb, such as `session.started`.
    pub action: &'static str,
    pub changes: Changes,
    /// Names such as Firefox and Android, as the browser gives them.
    pub browser: Option<&'static str>,
    pub system: Option<&'static str>,
    pub request_id: Option<Uuid>,
}

/// Adds a record to the account the transaction acts for.
pub async fn record_for_account(tx: &mut UserTx, event: AccountEvent) -> Result<(), sqlx::Error> {
    let user = tx.user();
    sqlx::query!(
        "INSERT INTO account_events (id, user_id, action, changes, browser, system, request_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        event.id,
        user.0,
        event.action,
        Json(event.changes) as _,
        event.browser,
        event.system,
        event.request_id,
    )
    .execute(tx.connection())
    .await?;
    Ok(())
}
