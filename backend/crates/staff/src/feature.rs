//! Feature flags (P04-M5 part 3, P005 §17, D-150, D-321).
//!
//! A flag says whether a feature is switched on. It has a general setting for every
//! workspace that no rule names, and rules for a plan, a country or one workspace, each
//! on or off from a moment. Stopping a flag switches it off for everyone until it is
//! resumed; retiring it does so for good. The order in which they decide is fixed and
//! kept by `tickevents-features`, which every module asks. A flag never grants a
//! permission or skips a security control (D-150).
//!
//! Changes apply at once with a reason, as D-147 lists no flag change among those that
//! wait for a second person, and each is recorded in the flag's history; a rule for one
//! workspace is recorded in that workspace's history too, without a name.

use serde_json::{Value, json};
use sqlx::PgConnection;
use tickevents_core::{country::is_country, id::UserId};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{Actor, Permission, Record, Staff, StaffError, records, typed};

/// What history calls a flag.
const FEATURE: &str = "feature";

pub const FEATURE_STATUSES: [&str; 3] = ["active", "stopped", "retired"];
pub const FEATURE_RULE_TARGETS: [&str; 3] = ["workspace", "plan", "country"];

const LONGEST_KEY: usize = 60;
const LONGEST_DESCRIPTION: usize = 500;
/// How far ahead a rule may start.
const LATEST_START: Duration = Duration::days(366);

pub use tickevents_features::READ_BY_THE_APPLICATION;

type Problems = Vec<(&'static str, &'static str)>;

/// One flag in the register.
#[derive(Debug, Clone)]
pub struct FeatureRow {
    pub id: Uuid,
    pub key: String,
    pub description: String,
    /// The general setting.
    pub enabled: bool,
    pub status: String,
    pub version: i32,
    /// Rules for a plan, a country or one workspace.
    pub rules: i64,
    /// Whether some part of the application asks for it.
    pub read: bool,
    pub updated_at: OffsetDateTime,
}

/// One rule, whatever its target.
#[derive(Debug, Clone)]
pub struct FeatureRule {
    pub id: Uuid,
    /// `workspace`, `plan` or `country`.
    pub target: String,
    pub plan_reference: Option<String>,
    pub country: Option<String>,
    pub tenant_id: Option<Uuid>,
    pub tenant_name: Option<String>,
    pub tenant_status: Option<String>,
    pub enabled: bool,
    pub effective_from: OffsetDateTime,
    pub created_at: OffsetDateTime,
}

/// A flag with its rules, in the order they decide: workspaces, plans, countries.
#[derive(Debug, Clone)]
pub struct FeatureProfile {
    pub feature: FeatureRow,
    pub rules: Vec<FeatureRule>,
}

/// What a change sets. Anything left out stays as it is.
#[derive(Debug, Clone, Copy, Default)]
pub struct FeatureChange<'a> {
    pub description: Option<&'a str>,
    pub enabled: Option<bool>,
    pub status: Option<&'a str>,
}

/// A new rule. The target names which of the three values it needs.
#[derive(Debug, Clone, Copy, Default)]
pub struct NewFeatureRule<'a> {
    pub target: Option<&'a str>,
    pub tenant: Option<Uuid>,
    pub plan_reference: Option<&'a str>,
    pub country: Option<&'a str>,
    pub enabled: Option<bool>,
    /// None for now.
    pub effective_from: Option<OffsetDateTime>,
}

/// Lowercase words joined by underscores, in dotted parts: `checkout.walk_in`. The
/// database checks the same.
pub fn is_feature_key(key: &str) -> bool {
    let length = key.chars().count();
    (2..=LONGEST_KEY).contains(&length)
        && key.split('.').all(|part| {
            let mut characters = part.chars();
            characters
                .next()
                .is_some_and(|first| first.is_ascii_lowercase())
                && characters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
}

/// Where a status may go. A retired flag goes nowhere.
pub fn feature_moves(from: &str) -> &'static [&'static str] {
    match from {
        "active" => &["stopped", "retired"],
        "stopped" => &["active", "retired"],
        _ => &[],
    }
}

fn problems_or<T>(problems: Problems, value: T) -> Result<T, StaffError> {
    if problems.is_empty() {
        Ok(value)
    } else {
        Err(StaffError::Invalid(problems))
    }
}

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

/// A description: required, trimmed, and within its length.
fn description_or<'a>(problems: &mut Problems, description: Option<&'a str>) -> &'a str {
    let description = description.map(str::trim).unwrap_or_default();
    if description.is_empty() {
        problems.push(("description", "REQUIRED"));
    } else if description.chars().count() > LONGEST_DESCRIPTION {
        problems.push(("description", "TOO_LONG"));
    }
    description
}

/// What history calls the action that moves a flag to `status`.
fn status_action(status: &str) -> &'static str {
    match status {
        "stopped" => "feature.stopped",
        "active" => "feature.resumed",
        _ => "feature.retired",
    }
}

impl Staff {
    /// Every flag, by key.
    pub async fn features(&self, user: UserId) -> Result<Vec<FeatureRow>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::FeaturesManage)).await?;
        let rows = feature_rows(tx.connection(), None).await?;
        tx.commit().await?;
        Ok(rows)
    }

    /// One flag and its rules.
    pub async fn feature(&self, user: UserId, id: Uuid) -> Result<FeatureProfile, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::FeaturesManage)).await?;
        let feature = feature_rows(tx.connection(), Some(id))
            .await?
            .pop()
            .ok_or(StaffError::NotFound)?;
        let mut rules: Vec<FeatureRule> = sqlx::query!(
            r#"SELECT id AS "id!", tenant_id AS "tenant_id!", tenant_name AS "tenant_name!",
                      tenant_status AS "tenant_status!", enabled AS "enabled!",
                      effective_from AS "effective_from!", created_at AS "created_at!"
                 FROM console_workspace_feature_rules($1)"#,
            id
        )
        .fetch_all(tx.connection())
        .await?
        .into_iter()
        .map(|row| FeatureRule {
            id: row.id,
            target: "workspace".into(),
            plan_reference: None,
            country: None,
            tenant_id: Some(row.tenant_id),
            tenant_name: Some(row.tenant_name),
            tenant_status: Some(row.tenant_status),
            enabled: row.enabled,
            effective_from: row.effective_from,
            created_at: row.created_at,
        })
        .collect();
        let others = sqlx::query!(
            "SELECT id, target, plan_reference, country, enabled, effective_from, created_at
               FROM feature_flag_rules WHERE flag_id = $1
              ORDER BY target = 'country', plan_reference, country",
            id
        )
        .fetch_all(tx.connection())
        .await?;
        rules.extend(others.into_iter().map(|row| FeatureRule {
            id: row.id,
            target: row.target,
            plan_reference: row.plan_reference,
            country: row.country,
            tenant_id: None,
            tenant_name: None,
            tenant_status: None,
            enabled: row.enabled,
            effective_from: row.effective_from,
            created_at: row.created_at,
        }));
        tx.commit().await?;
        Ok(FeatureProfile { feature, rules })
    }

    pub async fn feature_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::FeaturesManage)).await?;
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM feature_flags WHERE id = $1) AS "exists!""#,
            id
        )
        .fetch_one(tx.connection())
        .await?;
        if !exists {
            return Err(StaffError::NotFound);
        }
        let found = records(tx.connection(), Some((FEATURE, id)), before).await?;
        tx.commit().await?;
        Ok(found)
    }

    /// Adds a flag, active and off for everyone.
    pub async fn create_feature(
        &self,
        actor: Actor,
        key: Option<&str>,
        description: Option<&str>,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::FeaturesManage))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let key = key.map(str::trim).unwrap_or_default();
        if key.is_empty() {
            problems.push(("key", "REQUIRED"));
        } else if !is_feature_key(key) {
            problems.push(("key", "NOT_VALID"));
        }
        let description = description_or(&mut problems, description);
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM feature_flags WHERE key = $1) AS "exists!""#,
            key
        )
        .fetch_one(tx.connection())
        .await?;
        if exists {
            return Err(StaffError::Invalid(vec![("key", "ALREADY_EXISTS")]));
        }
        let id = self.ids.next_id();
        let now = self.clock.now();
        sqlx::query!(
            "INSERT INTO feature_flags
                 (id, key, description, created_by, created_at, updated_by, updated_at)
             VALUES ($1, $2, $3, $4, $5, $4, $5)",
            id,
            key,
            description,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        let event = crate::Event {
            action: "feature.created",
            target_kind: FEATURE,
            target_id: id,
            reason: Some(reason),
            changes: json!({ "key": key, "description": description, "enabled": false }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Changes the description, the general setting or the status of a flag, at once.
    pub async fn change_feature(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        change: FeatureChange<'_>,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::FeaturesManage))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let description = change
            .description
            .is_some()
            .then(|| description_or(&mut problems, change.description));
        let status = match change.status.map(str::trim) {
            Some(status) if FEATURE_STATUSES.contains(&status) => Some(status),
            Some(_) => {
                problems.push(("status", "NOT_VALID"));
                None
            }
            None => None,
        };
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let current = sqlx::query!(
            "SELECT key, description, enabled, status, version
               FROM feature_flags WHERE id = $1 FOR UPDATE",
            id
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(StaffError::NotFound)?;
        if current.version != version {
            return Err(StaffError::Stale);
        }
        if current.status == "retired" {
            return Err(StaffError::Invalid(vec![("status", "RETIRED")]));
        }
        let description = description.unwrap_or(&current.description);
        let enabled = change.enabled.unwrap_or(current.enabled);
        let status = status.unwrap_or(&current.status);
        if status != current.status && !feature_moves(&current.status).contains(&status) {
            return Err(StaffError::Invalid(vec![("status", "NOT_ALLOWED")]));
        }
        let mut changes = json!({ "key": current.key });
        if description != current.description {
            changes["description"] = json!({ "from": current.description, "to": description });
        }
        if enabled != current.enabled {
            changes["enabled"] = json!({ "from": current.enabled, "to": enabled });
        }
        if status != current.status {
            changes["status"] = json!({ "from": current.status, "to": status });
        }
        if changes.as_object().is_some_and(|fields| fields.len() == 1) {
            return Err(StaffError::Invalid(vec![("change", "UNCHANGED")]));
        }
        sqlx::query!(
            "UPDATE feature_flags
                SET description = $2, enabled = $3, status = $4, version = version + 1,
                    updated_by = $5, updated_at = $6
              WHERE id = $1",
            id,
            description,
            enabled,
            status,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let action = if status == current.status {
            "feature.changed"
        } else {
            status_action(status)
        };
        let event = crate::Event {
            action,
            target_kind: FEATURE,
            target_id: id,
            reason: Some(reason),
            changes,
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Adds a rule for one workspace, a plan or a country, from now or a later moment.
    /// There is at most one rule for each target.
    pub async fn add_feature_rule(
        &self,
        actor: Actor,
        id: Uuid,
        rule: NewFeatureRule<'_>,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::FeaturesManage))
            .await?;
        actor.must_be_confirmed()?;
        let now = self.clock.now();
        let mut problems = Problems::new();
        let target = match rule.target.map(str::trim) {
            None | Some("") => {
                problems.push(("target", "REQUIRED"));
                ""
            }
            Some(target) => FEATURE_RULE_TARGETS
                .into_iter()
                .find(|known| *known == target)
                .unwrap_or_else(|| {
                    problems.push(("target", "NOT_VALID"));
                    ""
                }),
        };
        let plan_reference = rule.plan_reference.map(str::trim).unwrap_or_default();
        let country = rule.country.map(str::trim).unwrap_or_default();
        match target {
            "workspace" if rule.tenant.is_none() => problems.push(("tenantId", "REQUIRED")),
            "plan" if plan_reference.is_empty() => problems.push(("planReference", "REQUIRED")),
            "country" if country.is_empty() => problems.push(("country", "REQUIRED")),
            "country" if !is_country(country) => problems.push(("country", "NOT_VALID")),
            _ => {}
        }
        if rule.enabled.is_none() {
            problems.push(("enabled", "REQUIRED"));
        }
        let effective = rule.effective_from.unwrap_or(now);
        if effective < now {
            problems.push(("effectiveFrom", "IN_PAST"));
        } else if effective > now + LATEST_START {
            problems.push(("effectiveFrom", "TOO_FAR"));
        }
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let enabled = rule.enabled.unwrap_or(false);
        let new = self.ids.next_id();
        let event_id = self.ids.next_id();
        if target == "workspace" {
            let tenant = rule.tenant.unwrap_or_default();
            let outcome = sqlx::query_scalar!(
                "SELECT console_add_workspace_feature_rule($1, $2, $3, $4, $5, $6, $7, $8, $9)",
                new,
                tenant,
                id,
                enabled,
                effective,
                now,
                reason,
                event_id,
                actor.request_id,
            )
            .fetch_one(tx.connection())
            .await?;
            match outcome.as_deref() {
                Some("done") => {}
                Some("retired") => return Err(StaffError::Invalid(vec![("status", "RETIRED")])),
                Some("closed") => return Err(StaffError::Invalid(vec![("tenantId", "CLOSED")])),
                Some("exists") => return Err(StaffError::Invalid(vec![("target", "EXISTS")])),
                Some("not_found") if self.feature_exists(tx.connection(), id).await? => {
                    return Err(StaffError::Invalid(vec![("tenantId", "NOT_FOUND")]));
                }
                _ => return Err(StaffError::NotFound),
            }
            tx.commit().await?;
            return Ok(new);
        }
        let flag = sqlx::query!(
            "SELECT key, status FROM feature_flags WHERE id = $1 FOR UPDATE",
            id
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(StaffError::NotFound)?;
        if flag.status == "retired" {
            return Err(StaffError::Invalid(vec![("status", "RETIRED")]));
        }
        let (plan_reference, country) = if target == "plan" {
            let known = sqlx::query_scalar!(
                r#"SELECT EXISTS (SELECT 1 FROM plans WHERE reference = $1) AS "exists!""#,
                plan_reference
            )
            .fetch_one(tx.connection())
            .await?;
            if !known {
                return Err(StaffError::Invalid(vec![("planReference", "NOT_FOUND")]));
            }
            (Some(plan_reference), None)
        } else {
            let known = sqlx::query_scalar!(
                r#"SELECT EXISTS (SELECT 1 FROM markets WHERE country = $1) AS "exists!""#,
                country
            )
            .fetch_one(tx.connection())
            .await?;
            if !known {
                return Err(StaffError::Invalid(vec![("country", "NOT_FOUND")]));
            }
            (None, Some(country))
        };
        let taken = sqlx::query_scalar!(
            r#"SELECT EXISTS (
                   SELECT 1 FROM feature_flag_rules
                    WHERE flag_id = $1 AND (plan_reference = $2 OR country = $3)) AS "exists!""#,
            id,
            plan_reference,
            country,
        )
        .fetch_one(tx.connection())
        .await?;
        if taken {
            return Err(StaffError::Invalid(vec![("target", "EXISTS")]));
        }
        sqlx::query!(
            "INSERT INTO feature_flag_rules
                 (id, flag_id, target, plan_reference, country, enabled, effective_from,
                  created_by, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
            new,
            id,
            target,
            plan_reference,
            country,
            enabled,
            effective,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        let event = crate::Event {
            action: "feature.rule_added",
            target_kind: FEATURE,
            target_id: id,
            reason: Some(reason),
            changes: rule_json(
                &flag.key,
                new,
                target,
                plan_reference,
                country,
                enabled,
                effective,
            ),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(new)
    }

    /// Removes a rule. What it decided falls to the next level in the order.
    pub async fn remove_feature_rule(
        &self,
        actor: Actor,
        id: Uuid,
        rule: Uuid,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::FeaturesManage))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let flag = sqlx::query!(
            "SELECT key, status FROM feature_flags WHERE id = $1 FOR UPDATE",
            id
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(StaffError::NotFound)?;
        if flag.status == "retired" {
            return Err(StaffError::Invalid(vec![("status", "RETIRED")]));
        }
        let removed = sqlx::query!(
            "DELETE FROM feature_flag_rules WHERE id = $1 AND flag_id = $2
             RETURNING target, plan_reference, country, enabled, effective_from",
            rule,
            id
        )
        .fetch_optional(tx.connection())
        .await?;
        if let Some(removed) = removed {
            let event = crate::Event {
                action: "feature.rule_removed",
                target_kind: FEATURE,
                target_id: id,
                reason: Some(reason),
                changes: rule_json(
                    &flag.key,
                    rule,
                    &removed.target,
                    removed.plan_reference.as_deref(),
                    removed.country.as_deref(),
                    removed.enabled,
                    removed.effective_from,
                ),
            };
            self.record(tx.connection(), actor, event).await?;
            tx.commit().await?;
            return Ok(());
        }
        let outcome = sqlx::query_scalar!(
            "SELECT console_remove_workspace_feature_rule($1, $2, $3, $4, $5, $6)",
            rule,
            id,
            self.clock.now(),
            reason,
            self.ids.next_id(),
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await?;
        match outcome.as_deref() {
            Some("done") => {
                tx.commit().await?;
                Ok(())
            }
            _ => Err(StaffError::NotFound),
        }
    }

    async fn feature_exists(
        &self,
        connection: &mut PgConnection,
        id: Uuid,
    ) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM feature_flags WHERE id = $1) AS "exists!""#,
            id
        )
        .fetch_one(connection)
        .await
    }
}

/// What history records about a plan or country rule.
fn rule_json(
    key: &str,
    rule: Uuid,
    target: &str,
    plan_reference: Option<&str>,
    country: Option<&str>,
    enabled: bool,
    effective_from: OffsetDateTime,
) -> Value {
    json!({
        "key": key,
        "rule": rule,
        "target": target,
        "planReference": plan_reference,
        "country": country,
        "enabled": enabled,
        "effectiveFrom": effective_from,
    })
}

/// Flags with the number of their rules, all or one.
async fn feature_rows(
    connection: &mut PgConnection,
    id: Option<Uuid>,
) -> Result<Vec<FeatureRow>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT f.id, f.key, f.description, f.enabled, f.status, f.version, f.updated_at,
                  (SELECT count(*) FROM feature_flag_rules r WHERE r.flag_id = f.id)
                  + (SELECT count(*) FROM console_workspace_feature_rules(f.id)) AS "rules!"
             FROM feature_flags f
            WHERE $1::uuid IS NULL OR f.id = $1
            ORDER BY f.key"#,
        id
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| FeatureRow {
            read: READ_BY_THE_APPLICATION.contains(&row.key.as_str()),
            id: row.id,
            key: row.key,
            description: row.description,
            enabled: row.enabled,
            status: row.status,
            version: row.version,
            rules: row.rules,
            updated_at: row.updated_at,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::{feature_moves, is_feature_key};

    #[test]
    fn keys_are_lowercase_words_in_dotted_parts() {
        for good in ["ab", "checkout.walk_in", "scanner.v2", "a.b.c"] {
            assert!(is_feature_key(good), "{good}");
        }
        for bad in [
            "",
            "a",
            "Checkout",
            "walk-in",
            "1st",
            "checkout.",
            ".checkout",
            "checkout..walk",
            "checkout._x",
            "with space",
            &"a".repeat(61),
        ] {
            assert!(!is_feature_key(bad), "{bad}");
        }
    }

    #[test]
    fn retired_goes_nowhere() {
        assert_eq!(feature_moves("active"), ["stopped", "retired"]);
        assert_eq!(feature_moves("stopped"), ["active", "retired"]);
        assert!(feature_moves("retired").is_empty());
    }
}
