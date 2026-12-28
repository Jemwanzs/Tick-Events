//! The integration registry and its protected credentials (P04-M4 part 2, D-296).
//!
//! The platform's own providers, one entry per provider, purpose and environment. An
//! entry connects nothing: no adapter exists until payments and messaging (P09, P11),
//! so nothing here checks a provider or reports it working. Credentials are sealed with
//! the keys of [`Keys`] as soon as they arrive, kept apart from the register, and never
//! answered, logged or recorded; only the names of their fields are. New credentials
//! wait for a second person, and erasing them (revoking) applies at once.

use std::collections::BTreeMap;

use secrecy::{ExposeSecret, SecretString};
use serde_json::{Value, json};
use sqlx::PgConnection;
use tickevents_core::{country::is_country, id::UserId, money::Currency};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    Actor, Permission, Record, Staff, StaffError,
    approval::{Kind, NewRequest},
    records, typed,
};

/// What history and requests call an entry.
const INTEGRATION: &str = "integration";

/// What an integration does, in the groups of P005 §24.
pub const CATEGORIES: [(&str, &str); 11] = [
    ("payments", "payments"),
    ("email", "communication"),
    ("sms", "communication"),
    ("whatsapp", "communication"),
    ("push", "communication"),
    ("storage", "infrastructure"),
    ("monitoring", "infrastructure"),
    ("error_tracking", "infrastructure"),
    ("analytics", "infrastructure"),
    ("cdn", "infrastructure"),
    ("security", "infrastructure"),
];

pub const ENVIRONMENTS: [&str; 2] = ["sandbox", "production"];

/// Values one set of credentials may hold, and how long each may be.
const MOST_FIELDS: usize = 10;
const LONGEST_VALUE: usize = 4096;
const LONGEST_PROVIDER: usize = 80;
const MOST_MARKETS: usize = 250;
const MOST_CURRENCIES: usize = 200;

/// Where an entry stands: `disabled` by staff, `configured` with credentials in place,
/// otherwise `available` for configuration. Nothing further (verified, tested,
/// operational) is claimed until a provider's adapter can show it (P005 §24).
fn status(disabled: bool, configured: bool) -> &'static str {
    if disabled {
        "disabled"
    } else if configured {
        "configured"
    } else {
        "available"
    }
}

/// Credentials in use, described without their values.
#[derive(Debug, Clone)]
pub struct CredentialSummary {
    pub id: Uuid,
    /// The names of the values it holds, such as `secretKey`.
    pub fields: Vec<String>,
    pub set_by: Option<String>,
    pub activated_at: OffsetDateTime,
}

/// Credentials that wait for a second person.
#[derive(Debug, Clone)]
pub struct WaitingCredential {
    pub fields: Vec<String>,
    pub requested_by: Option<String>,
    pub requested_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct IntegrationRow {
    pub id: Uuid,
    pub provider: String,
    pub category: String,
    pub environment: String,
    pub status: &'static str,
    pub details: IntegrationDetails,
    pub version: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IntegrationDetails {
    /// ISO 3166-1 alpha-2 codes where the provider works.
    pub markets: Vec<String>,
    /// ISO 4217 codes it handles.
    pub currencies: Vec<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub struct IntegrationProfile {
    pub integration: IntegrationRow,
    pub credential: Option<CredentialSummary>,
    pub waiting: Option<WaitingCredential>,
    /// The request about the entry that waits for a decision or to be carried out.
    pub request_id: Option<Uuid>,
}

/// A value of new credentials, as typed. Its `Debug` shows no value.
#[derive(Debug)]
pub struct CredentialField {
    pub name: String,
    pub value: SecretString,
}

type Problems = Vec<(&'static str, &'static str)>;

fn problems_or<T>(problems: Problems, value: T) -> Result<T, StaffError> {
    if problems.is_empty() {
        Ok(value)
    } else {
        Err(StaffError::Invalid(problems))
    }
}

/// The required reason, or the problem with it.
fn reason_or<'a>(problems: &mut Problems, reason: Option<&'a str>) -> &'a str {
    match typed("reason", reason, true) {
        Ok(reason) => reason.unwrap_or_default(),
        Err(StaffError::Invalid(mut more)) => {
            problems.append(&mut more);
            ""
        }
        Err(_) => "",
    }
}

/// A field name a provider might use: a letter, then letters, digits or underscores.
fn is_field_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && name.len() <= 40
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The details as they will be saved, sorted and without repeats, or the problems.
fn checked(details: IntegrationDetails, problems: &mut Problems) -> IntegrationDetails {
    let mut list = |values: Vec<String>, field, most, valid: fn(&str) -> bool| {
        let mut seen: Vec<String> = values
            .into_iter()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .collect();
        seen.sort();
        seen.dedup();
        if seen.len() > most {
            problems.push((field, "TOO_MANY"));
        } else if seen.iter().any(|value| !valid(value)) {
            problems.push((field, "UNKNOWN"));
        }
        seen
    };
    let markets = list(details.markets, "markets", MOST_MARKETS, is_country);
    let currencies = list(details.currencies, "currencies", MOST_CURRENCIES, |code| {
        Currency::from_code(code).is_ok()
    });
    let note = match typed("note", details.note.as_deref(), false) {
        Ok(note) => note.map(str::to_owned),
        Err(StaffError::Invalid(mut more)) => {
            problems.append(&mut more);
            None
        }
        Err(_) => None,
    };
    IntegrationDetails {
        markets,
        currencies,
        note,
    }
}

fn details_json(details: &IntegrationDetails) -> Value {
    json!({
        "markets": details.markets,
        "currencies": details.currencies,
        "note": details.note,
    })
}

/// What a sealed value is bound to, so that it opens for no other row.
fn context(credential: Uuid, integration: Uuid) -> Vec<u8> {
    [credential.as_bytes().as_slice(), integration.as_bytes()].concat()
}

impl Staff {
    /// Every entry, by provider, purpose and environment.
    pub async fn integrations(&self, user: UserId) -> Result<Vec<IntegrationRow>, StaffError> {
        let (mut tx, _) = self
            .open(user, Some(Permission::IntegrationsConfigure))
            .await?;
        let rows = integration_rows(tx.connection(), None).await?;
        tx.commit().await?;
        Ok(rows)
    }

    /// One entry, its credentials described without values, and any request about it.
    pub async fn integration(
        &self,
        user: UserId,
        id: Uuid,
    ) -> Result<IntegrationProfile, StaffError> {
        let (mut tx, _) = self
            .open(user, Some(Permission::IntegrationsConfigure))
            .await?;
        let integration = integration_rows(tx.connection(), Some(id))
            .await?
            .pop()
            .ok_or(StaffError::NotFound)?;
        let credential = sqlx::query!(
            "SELECT c.id, c.fields, c.activated_at,
                    person_name(u.display_name, u.first_name, u.last_name) AS set_by
               FROM integration_credentials c
               LEFT JOIN users u ON u.id = c.created_by
              WHERE c.integration_id = $1 AND c.state = 'active'",
            id
        )
        .fetch_optional(tx.connection())
        .await?
        .and_then(|row| {
            Some(CredentialSummary {
                id: row.id,
                fields: row.fields,
                set_by: row.set_by,
                activated_at: row.activated_at?,
            })
        });
        let request = sqlx::query!(
            "SELECT id, status FROM approval_requests
              WHERE target_kind = $1 AND target_id = $2 AND expires_at > $3
                AND status IN ('pending', 'returned', 'approved')",
            INTEGRATION,
            id,
            self.clock.now(),
        )
        .fetch_optional(tx.connection())
        .await?;
        // A value waits only while its request is open.
        let waiting = if request.is_some() {
            sqlx::query!(
                "SELECT c.fields, c.created_at,
                        person_name(u.display_name, u.first_name, u.last_name) AS requested_by
                   FROM integration_credentials c
                   LEFT JOIN users u ON u.id = c.created_by
                  WHERE c.integration_id = $1 AND c.state = 'pending'",
                id
            )
            .fetch_optional(tx.connection())
            .await?
            .map(|row| WaitingCredential {
                fields: row.fields,
                requested_by: row.requested_by,
                requested_at: row.created_at,
            })
        } else {
            None
        };
        tx.commit().await?;
        Ok(IntegrationProfile {
            integration,
            credential,
            waiting,
            request_id: request.map(|row| row.id),
        })
    }

    pub async fn integration_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self
            .open(user, Some(Permission::IntegrationsConfigure))
            .await?;
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM integrations WHERE id = $1) AS "exists!""#,
            id
        )
        .fetch_one(tx.connection())
        .await?;
        if !exists {
            return Err(StaffError::NotFound);
        }
        let found = records(tx.connection(), Some((INTEGRATION, id)), before).await?;
        tx.commit().await?;
        Ok(found)
    }

    /// Adds a provider to the register, without credentials. It connects nothing.
    pub async fn register_integration(
        &self,
        actor: Actor,
        provider: Option<&str>,
        category: Option<&str>,
        environment: Option<&str>,
        details: IntegrationDetails,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::IntegrationsConfigure))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let provider = provider.map(str::trim).unwrap_or_default();
        if provider.is_empty() {
            problems.push(("provider", "REQUIRED"));
        } else if provider.chars().count() > LONGEST_PROVIDER {
            problems.push(("provider", "TOO_LONG"));
        }
        let category = category.map(str::trim).unwrap_or_default();
        let category = CATEGORIES
            .iter()
            .map(|(key, _)| *key)
            .find(|key| *key == category);
        if category.is_none() {
            problems.push(("category", "NOT_VALID"));
        }
        let environment = environment.map(str::trim).unwrap_or_default();
        let environment = ENVIRONMENTS.into_iter().find(|known| *known == environment);
        if environment.is_none() {
            problems.push(("environment", "NOT_VALID"));
        }
        let reason = reason_or(&mut problems, reason);
        let details = checked(details, &mut problems);
        problems_or(problems, ())?;
        let (category, environment) = (
            category.unwrap_or_default(),
            environment.unwrap_or_default(),
        );
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM integrations
                               WHERE lower(provider) = lower($1) AND category = $2
                                 AND environment = $3) AS "exists!""#,
            provider,
            category,
            environment,
        )
        .fetch_one(tx.connection())
        .await?;
        if exists {
            return Err(StaffError::Invalid(vec![("provider", "ALREADY_EXISTS")]));
        }
        let id = self.ids.next_id();
        let now = self.clock.now();
        sqlx::query!(
            "INSERT INTO integrations
                 (id, provider, category, environment, markets, currencies, note, created_by,
                  created_at, updated_by, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $8, $9)",
            id,
            provider,
            category,
            environment,
            &details.markets,
            &details.currencies,
            details.note,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        let event = crate::Event {
            action: "integration.registered",
            target_kind: INTEGRATION,
            target_id: id,
            reason: Some(reason),
            changes: json!({
                "provider": provider,
                "category": category,
                "environment": environment,
                "details": details_json(&details),
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Changes where and in what a provider works, and the note, at once.
    pub async fn change_integration(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        details: IntegrationDetails,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::IntegrationsConfigure))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = reason_or(&mut problems, reason);
        let details = checked(details, &mut problems);
        problems_or(problems, ())?;
        let current = hold(tx.connection(), id).await?;
        if current.version != version {
            return Err(StaffError::Stale);
        }
        let before = details_json(&current.details);
        let after = details_json(&details);
        if before == after {
            return Err(StaffError::Invalid(vec![("details", "UNCHANGED")]));
        }
        sqlx::query!(
            "UPDATE integrations
                SET markets = $2, currencies = $3, note = $4, version = version + 1,
                    updated_by = $5, updated_at = $6
              WHERE id = $1",
            id,
            &details.markets,
            &details.currencies,
            details.note,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let mut changes = json!({ "provider": current.provider });
        for (key, value) in after.as_object().into_iter().flatten() {
            if before[key] != *value {
                changes[key] = json!({ "from": before[key], "to": value });
            }
        }
        let event = crate::Event {
            action: "integration.changed",
            target_kind: INTEGRATION,
            target_id: id,
            reason: Some(reason),
            changes,
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Turns an entry off or on again, at once. Neither connects anything yet: the
    /// adapters that would use it arrive with P09 and P11, and with them its opening for
    /// use (D-296).
    pub async fn set_integration_disabled(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        disabled: bool,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::IntegrationsConfigure))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let current = hold(tx.connection(), id).await?;
        if current.version != version {
            return Err(StaffError::Stale);
        }
        if (current.status == "disabled") == disabled {
            return Err(StaffError::Invalid(vec![("disabled", "UNCHANGED")]));
        }
        let configured = active_credential(tx.connection(), id).await?.is_some();
        sqlx::query!(
            "UPDATE integrations
                SET disabled = $2, version = version + 1, updated_by = $3, updated_at = $4
              WHERE id = $1",
            id,
            disabled,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let event = crate::Event {
            action: if disabled {
                "integration.disabled"
            } else {
                "integration.enabled"
            },
            target_kind: INTEGRATION,
            target_id: id,
            reason: Some(reason),
            changes: json!({
                "provider": current.provider,
                "status": { "from": current.status, "to": status(disabled, configured) },
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Seals new credentials at once and asks a second person to take them into use.
    /// Nothing but the names of the fields leaves this function: not the request, not
    /// the history, not an answer.
    pub async fn propose_credentials(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        fields: Vec<CredentialField>,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::IntegrationsConfigure))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = reason_or(&mut problems, reason);
        let mut values: BTreeMap<&str, &str> = BTreeMap::new();
        for field in &fields {
            let name = field.name.trim();
            let value = field.value.expose_secret().trim();
            if !is_field_name(name) {
                problems.push(("fields", "NOT_VALID"));
            } else if values.contains_key(name) {
                problems.push(("fields", "REPEATED"));
            }
            if value.is_empty() {
                problems.push(("values", "REQUIRED"));
            } else if value.chars().count() > LONGEST_VALUE {
                problems.push(("values", "TOO_LONG"));
            }
            values.insert(name, value);
        }
        if fields.is_empty() {
            problems.push(("fields", "REQUIRED"));
        } else if fields.len() > MOST_FIELDS {
            problems.push(("fields", "TOO_MANY"));
        }
        problems.sort_unstable();
        problems.dedup();
        problems_or(problems, ())?;
        let current = hold(tx.connection(), id).await?;
        if current.version != version {
            return Err(StaffError::Stale);
        }
        let replaces = active_credential(tx.connection(), id).await?;
        let credential = self.ids.next_id();
        let names: Vec<String> = values.keys().map(|name| (*name).to_owned()).collect();
        let plain = secrecy::SecretBox::new(Box::new(
            serde_json::to_vec(&values).map_err(|_| StaffError::Internal("credentials"))?,
        ));
        drop(values);
        let sealed = self
            .keys
            .seal(&context(credential, id), plain.expose_secret())
            .map_err(|_| StaffError::Internal("encryption"))?;
        drop(plain);
        let request = NewRequest {
            kind: Kind::IntegrationCredentials,
            target_kind: INTEGRATION,
            target_id: id,
            change: json!({
                "provider": current.provider,
                "category": current.category,
                "environment": current.environment,
                "credential": credential,
                "fields": names,
                "replaces": replaces,
            }),
            reason,
        };
        // First, so that a request that ran out of time takes its waiting value away.
        let request = self.ask(&mut tx, actor, request).await?;
        sqlx::query!(
            "INSERT INTO integration_credentials
                 (id, integration_id, fields, key_id, sealed, created_by, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
            credential,
            id,
            &names,
            sealed.key_id,
            sealed.bytes,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        tx.commit().await?;
        Ok(request)
    }

    /// Takes approved credentials into use, in place of those before, whose value is
    /// erased. False when the entry is no longer as the request found it.
    pub(crate) async fn carry_out_credentials(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        approval: Uuid,
        id: Uuid,
        change: &Value,
        reason: &str,
    ) -> Result<bool, StaffError> {
        let credential: Option<Uuid> = change["credential"].as_str().and_then(|id| id.parse().ok());
        let replaces: Option<Uuid> = change["replaces"].as_str().and_then(|id| id.parse().ok());
        let Some(credential) = credential else {
            return Ok(false);
        };
        let current = match hold(connection, id).await {
            Ok(current) => current,
            Err(StaffError::NotFound) => return Ok(false),
            Err(error) => return Err(error),
        };
        let waiting = sqlx::query_scalar!(
            "SELECT fields FROM integration_credentials
              WHERE id = $1 AND integration_id = $2 AND state = 'pending'",
            credential,
            id
        )
        .fetch_optional(&mut *connection)
        .await?;
        let Some(fields) = waiting else {
            return Ok(false);
        };
        if active_credential(connection, id).await? != replaces {
            return Ok(false);
        }
        let now = self.clock.now();
        sqlx::query!(
            "UPDATE integration_credentials
                SET state = 'replaced', sealed = NULL, key_id = NULL, ended_by = $2, ended_at = $3
              WHERE integration_id = $1 AND state = 'active'",
            id,
            actor.user.0,
            now,
        )
        .execute(&mut *connection)
        .await?;
        sqlx::query!(
            "UPDATE integration_credentials SET state = 'active', activated_at = $2 WHERE id = $1",
            credential,
            now,
        )
        .execute(&mut *connection)
        .await?;
        sqlx::query!(
            "UPDATE integrations SET version = version + 1, updated_by = $2, updated_at = $3
              WHERE id = $1",
            id,
            actor.user.0,
            now,
        )
        .execute(&mut *connection)
        .await?;
        let disabled = current.status == "disabled";
        let event = crate::Event {
            action: "integration.credentials_set",
            target_kind: INTEGRATION,
            target_id: id,
            reason: Some(reason),
            changes: json!({
                "provider": current.provider,
                "fields": fields,
                "credential": credential,
                "replaces": replaces,
                "status": { "from": current.status, "to": status(disabled, true) },
                "approval": approval,
            }),
        };
        self.record(connection, actor, event).await?;
        Ok(true)
    }

    /// Erases the credentials in use, at once: whatever might be compromised stops
    /// existing. The entry becomes available for configuration again.
    pub async fn revoke_credentials(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::IntegrationsConfigure))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let current = hold(tx.connection(), id).await?;
        if current.version != version {
            return Err(StaffError::Stale);
        }
        let Some(credential) = active_credential(tx.connection(), id).await? else {
            return Err(StaffError::Invalid(vec![("credentials", "NONE")]));
        };
        let now = self.clock.now();
        sqlx::query!(
            "UPDATE integration_credentials
                SET state = 'revoked', sealed = NULL, key_id = NULL, ended_by = $2, ended_at = $3
              WHERE id = $1",
            credential,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        sqlx::query!(
            "UPDATE integrations SET version = version + 1, updated_by = $2, updated_at = $3
              WHERE id = $1",
            id,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        let disabled = current.status == "disabled";
        let event = crate::Event {
            action: "integration.credentials_revoked",
            target_kind: INTEGRATION,
            target_id: id,
            reason: Some(reason),
            changes: json!({
                "provider": current.provider,
                "credential": credential,
                "status": { "from": current.status, "to": status(disabled, false) },
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }
}

/// The id of the credentials in use.
async fn active_credential(
    connection: &mut PgConnection,
    id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT id FROM integration_credentials WHERE integration_id = $1 AND state = 'active'",
        id
    )
    .fetch_optional(connection)
    .await
}

/// The entry, locked until the transaction ends.
async fn hold(connection: &mut PgConnection, id: Uuid) -> Result<IntegrationRow, StaffError> {
    let locked = sqlx::query_scalar!("SELECT id FROM integrations WHERE id = $1 FOR UPDATE", id)
        .fetch_optional(&mut *connection)
        .await?;
    if locked.is_none() {
        return Err(StaffError::NotFound);
    }
    integration_rows(connection, Some(id))
        .await?
        .pop()
        .ok_or(StaffError::NotFound)
}

async fn integration_rows(
    connection: &mut PgConnection,
    id: Option<Uuid>,
) -> Result<Vec<IntegrationRow>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT i.id, i.provider, i.category, i.environment, i.disabled, i.markets,
                  i.currencies, i.note, i.version, i.created_at, i.updated_at,
                  EXISTS (SELECT 1 FROM integration_credentials c
                           WHERE c.integration_id = i.id AND c.state = 'active')
                      AS "configured!"
             FROM integrations i
            WHERE $1::uuid IS NULL OR i.id = $1
            ORDER BY lower(i.provider), i.category, i.environment"#,
        id
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| IntegrationRow {
            id: row.id,
            status: status(row.disabled, row.configured),
            provider: row.provider,
            category: row.category,
            environment: row.environment,
            details: IntegrationDetails {
                markets: row.markets,
                currencies: row.currencies,
                note: row.note,
            },
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_names_have_their_form() {
        for name in ["secretKey", "public_key", "a", "consumerSecret2"] {
            assert!(is_field_name(name), "{name}");
        }
        for name in [
            "",
            "2key",
            "secret-key",
            "secret key",
            "ключ",
            &"k".repeat(41),
        ] {
            assert!(!is_field_name(name), "{name}");
        }
    }

    #[test]
    fn status_claims_nothing_it_cannot_show() {
        assert_eq!(status(false, false), "available");
        assert_eq!(status(false, true), "configured");
        assert_eq!(status(true, true), "disabled");
        assert_eq!(status(true, false), "disabled");
    }

    #[test]
    fn details_are_sorted_known_and_without_repeats() {
        let mut problems = Problems::new();
        let details = checked(
            IntegrationDetails {
                markets: vec![" UG".into(), "KE".into(), "UG".into(), String::new()],
                currencies: vec!["USD".into(), "KES".into()],
                note: Some("  ".into()),
            },
            &mut problems,
        );
        assert!(problems.is_empty());
        assert_eq!(details.markets, ["KE", "UG"]);
        assert_eq!(details.currencies, ["KES", "USD"]);
        assert_eq!(details.note, None);

        checked(
            IntegrationDetails {
                markets: vec!["XX".into()],
                currencies: vec!["ABC".into()],
                note: None,
            },
            &mut problems,
        );
        assert_eq!(
            problems,
            [("markets", "UNKNOWN"), ("currencies", "UNKNOWN")]
        );
    }

    #[test]
    fn every_category_belongs_to_a_group_of_p005() {
        for (category, group) in CATEGORIES {
            assert!(
                ["payments", "communication", "infrastructure"].contains(&group),
                "{category}"
            );
        }
    }

    #[test]
    fn a_sealed_value_is_bound_to_its_row() {
        let (a, b, i) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
        assert_ne!(context(a, i), context(b, i));
        assert_ne!(context(a, i), context(i, a));
        assert_eq!(context(a, i).len(), 32);
    }
}
