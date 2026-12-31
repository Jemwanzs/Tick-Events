//! Organizer types and verification requirements (P04-M6 part 3a, P005 §11, P006 §8,
//! D-164, D-327).
//!
//! An organizer type is what an organizer says they are, inside one of four groups. A
//! requirement says what an organizer provides and what a reviewer checks, for a type, a
//! country, a plan and whether they sell tickets; a condition left empty means any. The
//! requirements that apply are those whose every condition matches, so the list is
//! never kept twice in two modules (P006 §8).
//!
//! A requirement never changes once added: staff retire it and add another, so that a
//! case keeps exactly what it was judged by. Changes apply at once with a reason and a
//! confirmed identity, as D-147 lists none of them among those that wait for a second
//! person, and each is recorded. Platform verification is not provider KYC or KYB, and
//! never regulatory approval (P005 §11).

use serde_json::json;
use sqlx::PgConnection;
use tickevents_core::id::UserId;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{Actor, Permission, Record, Staff, StaffError, records, typed};

/// What history calls a type and a requirement.
const ORGANIZER_TYPE: &str = "organizer_type";
const REQUIREMENT: &str = "verification_requirement";

/// The four groups onboarding offers first (D-164, IMG-31).
pub const ORGANIZER_GROUPS: [&str; 4] = ["individual", "business", "agency", "organization"];
/// A document to upload, a detail to type, or a statement to confirm.
pub const EVIDENCE_KINDS: [&str; 3] = ["document", "detail", "statement"];
/// Asked of everyone a requirement matches, or only of those who sell tickets.
pub const APPLIES_TO: [&str; 2] = ["all_events", "paid_events"];
pub const CONFIGURATION_STATUSES: [&str; 2] = ["active", "retired"];

const LONGEST_KEY: usize = 60;
const LONGEST_TYPE_NAME: usize = 80;
const LONGEST_TYPE_DESCRIPTION: usize = 500;
const LONGEST_REQUIREMENT_NAME: usize = 120;
const LONGEST_REQUIREMENT_DESCRIPTION: usize = 1000;

type Problems = Vec<(&'static str, &'static str)>;

/// One organizer type.
#[derive(Debug, Clone)]
pub struct OrganizerType {
    pub id: Uuid,
    pub key: String,
    pub name: String,
    pub description: String,
    pub group: String,
    pub status: String,
    pub version: i32,
    /// Active requirements that name this type.
    pub requirements: i64,
    pub updated_at: OffsetDateTime,
}

/// One requirement, active or retired.
#[derive(Debug, Clone)]
pub struct Requirement {
    pub id: Uuid,
    pub key: String,
    pub name: String,
    pub description: String,
    pub evidence: String,
    /// None for every type.
    pub organizer_type_id: Option<Uuid>,
    pub organizer_type_name: Option<String>,
    /// None for every country.
    pub country: Option<String>,
    /// None for every plan.
    pub plan_reference: Option<String>,
    pub applies_to: String,
    pub status: String,
    pub created_at: OffsetDateTime,
    pub retired_at: Option<OffsetDateTime>,
}

/// The whole configuration: types by group and name, requirements active first.
#[derive(Debug, Clone)]
pub struct VerificationSetup {
    pub types: Vec<OrganizerType>,
    pub requirements: Vec<Requirement>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NewOrganizerType<'a> {
    pub key: Option<&'a str>,
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
    pub group: Option<&'a str>,
}

/// What a change sets. Anything left out stays as it is.
#[derive(Debug, Clone, Copy, Default)]
pub struct OrganizerTypeChange<'a> {
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
    pub group: Option<&'a str>,
    pub status: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NewRequirement<'a> {
    pub key: Option<&'a str>,
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
    pub evidence: Option<&'a str>,
    pub organizer_type: Option<Uuid>,
    pub country: Option<&'a str>,
    pub plan_reference: Option<&'a str>,
    pub applies_to: Option<&'a str>,
}

/// Who an organizer is, to find what they are asked for.
#[derive(Debug, Clone, Copy, Default)]
pub struct Circumstances<'a> {
    pub organizer_type: Option<Uuid>,
    pub country: Option<&'a str>,
    /// None before a plan is chosen: then no requirement for a plan applies.
    pub plan_reference: Option<&'a str>,
    pub sells_tickets: bool,
}

/// Lowercase words joined by underscores, 2 to 60: `sole_trader`. The database checks
/// the same.
pub fn is_configuration_key(key: &str) -> bool {
    let mut characters = key.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_lowercase())
        && (2..=LONGEST_KEY).contains(&key.len())
        && characters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Whether a requirement applies, the one rule every module uses. A condition left
/// empty matches anything; a requirement for a plan never matches an organizer without
/// one.
pub fn requirement_applies(requirement: &Requirement, to: &Circumstances<'_>) -> bool {
    requirement.status == "active"
        && requirement
            .organizer_type_id
            .is_none_or(|id| Some(id) == to.organizer_type)
        && requirement
            .country
            .as_deref()
            .is_none_or(|country| Some(country) == to.country)
        && requirement
            .plan_reference
            .as_deref()
            .is_none_or(|plan| Some(plan) == to.plan_reference)
        && (requirement.applies_to == "all_events" || to.sells_tickets)
}

fn problems_or<T>(mut problems: Problems, value: T) -> Result<T, StaffError> {
    problems.sort_unstable();
    problems.dedup();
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

/// Required text, trimmed, within its length.
fn bounded<'a>(
    problems: &mut Problems,
    field: &'static str,
    text: Option<&'a str>,
    longest: usize,
) -> &'a str {
    let text = text.map(str::trim).unwrap_or_default();
    if text.is_empty() {
        problems.push((field, "REQUIRED"));
    } else if text.chars().count() > longest {
        problems.push((field, "TOO_LONG"));
    }
    text
}

/// One of a fixed list of words, required.
fn one_of(
    problems: &mut Problems,
    field: &'static str,
    value: Option<&str>,
    known: &[&'static str],
) -> &'static str {
    match value.map(str::trim) {
        None | Some("") => {
            problems.push((field, "REQUIRED"));
            ""
        }
        Some(value) => known
            .iter()
            .copied()
            .find(|word| *word == value)
            .unwrap_or_else(|| {
                problems.push((field, "NOT_VALID"));
                ""
            }),
    }
}

fn key_or<'a>(problems: &mut Problems, key: Option<&'a str>) -> &'a str {
    let key = key.map(str::trim).unwrap_or_default();
    if key.is_empty() {
        problems.push(("key", "REQUIRED"));
    } else if !is_configuration_key(key) {
        problems.push(("key", "NOT_VALID"));
    }
    key
}

/// An optional value given as text: empty means none.
fn given(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

impl Staff {
    /// Every organizer type and every requirement.
    pub async fn verification_setup(&self, user: UserId) -> Result<VerificationSetup, StaffError> {
        let (mut tx, _) = self
            .open(user, Some(Permission::VerificationReview))
            .await?;
        let types = organizer_types(tx.connection(), None).await?;
        let requirements = requirements(tx.connection(), None).await?;
        tx.commit().await?;
        Ok(VerificationSetup {
            types,
            requirements,
        })
    }

    /// The active requirements an organizer in these circumstances is asked for. The
    /// type must exist; the country and plan need not, so that staff can check a case
    /// before a market opens.
    pub async fn applicable_requirements(
        &self,
        user: UserId,
        circumstances: Circumstances<'_>,
    ) -> Result<Vec<Requirement>, StaffError> {
        let (mut tx, _) = self
            .open(user, Some(Permission::VerificationReview))
            .await?;
        let Some(organizer_type) = circumstances.organizer_type else {
            return Err(StaffError::Invalid(vec![("organizerType", "REQUIRED")]));
        };
        if organizer_types(tx.connection(), Some(organizer_type))
            .await?
            .is_empty()
        {
            return Err(StaffError::Invalid(vec![("organizerType", "NOT_FOUND")]));
        }
        let circumstances = Circumstances {
            country: given(circumstances.country),
            plan_reference: given(circumstances.plan_reference),
            ..circumstances
        };
        let applicable = requirements(tx.connection(), None)
            .await?
            .into_iter()
            .filter(|requirement| requirement_applies(requirement, &circumstances))
            .collect();
        tx.commit().await?;
        Ok(applicable)
    }

    /// What was done to one type or one requirement, newest first.
    pub async fn verification_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self
            .open(user, Some(Permission::VerificationReview))
            .await?;
        let kind = sqlx::query_scalar!(
            r#"SELECT CASE
                        WHEN EXISTS (SELECT 1 FROM organizer_types WHERE id = $1)
                            THEN 'organizer_type'
                        WHEN EXISTS (SELECT 1 FROM verification_requirements WHERE id = $1)
                            THEN 'verification_requirement'
                      END AS kind"#,
            id
        )
        .fetch_one(tx.connection())
        .await?
        .ok_or(StaffError::NotFound)?;
        let found = records(tx.connection(), Some((kind.as_str(), id)), before).await?;
        tx.commit().await?;
        Ok(found)
    }

    /// Adds an organizer type, active.
    pub async fn create_organizer_type(
        &self,
        actor: Actor,
        new: NewOrganizerType<'_>,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::VerificationApprove))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let key = key_or(&mut problems, new.key);
        let name = bounded(&mut problems, "name", new.name, LONGEST_TYPE_NAME);
        let description = bounded(
            &mut problems,
            "description",
            new.description,
            LONGEST_TYPE_DESCRIPTION,
        );
        let group = one_of(&mut problems, "group", new.group, &ORGANIZER_GROUPS);
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let taken = sqlx::query!(
            r#"SELECT EXISTS (SELECT 1 FROM organizer_types WHERE key = $1) AS "key!",
                      EXISTS (SELECT 1 FROM organizer_types WHERE lower(name) = lower($2))
                          AS "name!""#,
            key,
            name,
        )
        .fetch_one(tx.connection())
        .await?;
        let mut problems = Problems::new();
        if taken.key {
            problems.push(("key", "ALREADY_EXISTS"));
        }
        if taken.name {
            problems.push(("name", "ALREADY_EXISTS"));
        }
        problems_or(problems, ())?;
        let id = self.ids.next_id();
        let now = self.clock.now();
        sqlx::query!(
            r#"INSERT INTO organizer_types
                   (id, key, name, description, "group", created_by, created_at, updated_by,
                    updated_at)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $6, $7)"#,
            id,
            key,
            name,
            description,
            group,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        let event = crate::Event {
            action: "organizer_type.created",
            target_kind: ORGANIZER_TYPE,
            target_id: id,
            reason: Some(reason),
            changes: json!({
                "key": key,
                "name": name,
                "description": description,
                "group": group,
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Changes a type's words or group, or retires or restores it, at once. Its key never
    /// changes, so what organizers chose keeps its meaning.
    pub async fn change_organizer_type(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        change: OrganizerTypeChange<'_>,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::VerificationApprove))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let name = change
            .name
            .is_some()
            .then(|| bounded(&mut problems, "name", change.name, LONGEST_TYPE_NAME));
        let description = change.description.is_some().then(|| {
            bounded(
                &mut problems,
                "description",
                change.description,
                LONGEST_TYPE_DESCRIPTION,
            )
        });
        let group = change
            .group
            .is_some()
            .then(|| one_of(&mut problems, "group", change.group, &ORGANIZER_GROUPS));
        let status = change.status.is_some().then(|| {
            one_of(
                &mut problems,
                "status",
                change.status,
                &CONFIGURATION_STATUSES,
            )
        });
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let current = sqlx::query!(
            r#"SELECT key, name, description, "group", status, version
                 FROM organizer_types WHERE id = $1 FOR UPDATE"#,
            id
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(StaffError::NotFound)?;
        if current.version != version {
            return Err(StaffError::Stale);
        }
        let name = name.unwrap_or(&current.name);
        let description = description.unwrap_or(&current.description);
        let group = group.unwrap_or(&current.group);
        let status = status.unwrap_or(&current.status);
        let mut changes = json!({ "key": current.key });
        if name != current.name {
            let taken = sqlx::query_scalar!(
                r#"SELECT EXISTS (SELECT 1 FROM organizer_types
                                   WHERE lower(name) = lower($1) AND id <> $2) AS "taken!""#,
                name,
                id,
            )
            .fetch_one(tx.connection())
            .await?;
            if taken {
                return Err(StaffError::Invalid(vec![("name", "ALREADY_EXISTS")]));
            }
            changes["name"] = json!({ "from": current.name, "to": name });
        }
        if description != current.description {
            changes["description"] = json!({ "from": current.description, "to": description });
        }
        if group != current.group {
            changes["group"] = json!({ "from": current.group, "to": group });
        }
        if status != current.status {
            changes["status"] = json!({ "from": current.status, "to": status });
        }
        if changes.as_object().is_some_and(|fields| fields.len() == 1) {
            return Err(StaffError::Invalid(vec![("change", "UNCHANGED")]));
        }
        sqlx::query!(
            r#"UPDATE organizer_types
                  SET name = $2, description = $3, "group" = $4, status = $5,
                      version = version + 1, updated_by = $6, updated_at = $7
                WHERE id = $1"#,
            id,
            name,
            description,
            group,
            status,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let action = match (current.status.as_str(), status) {
            ("active", "retired") => "organizer_type.retired",
            ("retired", "active") => "organizer_type.restored",
            _ => "organizer_type.changed",
        };
        let event = crate::Event {
            action,
            target_kind: ORGANIZER_TYPE,
            target_id: id,
            reason: Some(reason),
            changes,
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Adds a requirement, active from now. It never changes after this.
    pub async fn add_requirement(
        &self,
        actor: Actor,
        new: NewRequirement<'_>,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::VerificationApprove))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let key = key_or(&mut problems, new.key);
        let name = bounded(&mut problems, "name", new.name, LONGEST_REQUIREMENT_NAME);
        let description = bounded(
            &mut problems,
            "description",
            new.description,
            LONGEST_REQUIREMENT_DESCRIPTION,
        );
        let evidence = one_of(&mut problems, "evidence", new.evidence, &EVIDENCE_KINDS);
        let applies_to = one_of(&mut problems, "appliesTo", new.applies_to, &APPLIES_TO);
        let country = given(new.country);
        let plan_reference = given(new.plan_reference);
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let found = sqlx::query!(
            r#"SELECT EXISTS (SELECT 1 FROM verification_requirements WHERE key = $1) AS "taken!",
                      (SELECT status FROM organizer_types WHERE id = $2) AS type_status,
                      (SELECT name FROM organizer_types WHERE id = $2) AS type_name,
                      EXISTS (SELECT 1 FROM markets WHERE country = $3) AS "country!",
                      EXISTS (SELECT 1 FROM plans WHERE reference = $4) AS "plan!""#,
            key,
            new.organizer_type,
            country,
            plan_reference,
        )
        .fetch_one(tx.connection())
        .await?;
        let mut problems = Problems::new();
        if found.taken {
            problems.push(("key", "ALREADY_EXISTS"));
        }
        if new.organizer_type.is_some() {
            match found.type_status.as_deref() {
                None => problems.push(("organizerTypeId", "NOT_FOUND")),
                Some("retired") => problems.push(("organizerTypeId", "RETIRED")),
                Some(_) => {}
            }
        }
        if country.is_some() && !found.country {
            problems.push(("country", "NOT_FOUND"));
        }
        if plan_reference.is_some() && !found.plan {
            problems.push(("planReference", "NOT_FOUND"));
        }
        problems_or(problems, ())?;
        let id = self.ids.next_id();
        sqlx::query!(
            "INSERT INTO verification_requirements
                 (id, key, name, description, evidence, organizer_type_id, country,
                  plan_reference, applies_to, created_by, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
            id,
            key,
            name,
            description,
            evidence,
            new.organizer_type,
            country,
            plan_reference,
            applies_to,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let event = crate::Event {
            action: "verification_requirement.added",
            target_kind: REQUIREMENT,
            target_id: id,
            reason: Some(reason),
            changes: json!({
                "key": key,
                "name": name,
                "description": description,
                "evidence": evidence,
                "organizerType": found.type_name,
                "country": country,
                "planReference": plan_reference,
                "appliesTo": applies_to,
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Retires a requirement for good: nobody new is asked for it. Cases judged by it
    /// keep it (part 3b).
    pub async fn retire_requirement(
        &self,
        actor: Actor,
        id: Uuid,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::VerificationApprove))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        // Not FOR UPDATE: that would apply the update policy, which hides a retired
        // row. The update below takes only an active one, so two retirements never both
        // happen.
        let current = sqlx::query!(
            "SELECT key, status FROM verification_requirements WHERE id = $1",
            id
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(StaffError::NotFound)?;
        if current.status == "retired" {
            return Err(StaffError::Invalid(vec![("status", "RETIRED")]));
        }
        let retired = sqlx::query!(
            "UPDATE verification_requirements
                SET status = 'retired', retired_by = $2, retired_at = $3
              WHERE id = $1 AND status = 'active'",
            id,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        if retired.rows_affected() == 0 {
            return Err(StaffError::Invalid(vec![("status", "RETIRED")]));
        }
        let event = crate::Event {
            action: "verification_requirement.retired",
            target_kind: REQUIREMENT,
            target_id: id,
            reason: Some(reason),
            changes: json!({ "key": current.key, "status": { "from": "active", "to": "retired" } }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }
}

/// Types with the number of active requirements naming each, all or one.
pub(crate) async fn organizer_types(
    connection: &mut PgConnection,
    id: Option<Uuid>,
) -> Result<Vec<OrganizerType>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT t.id, t.key, t.name, t.description, t."group", t.status, t.version,
                  t.updated_at,
                  (SELECT count(*) FROM verification_requirements r
                    WHERE r.organizer_type_id = t.id AND r.status = 'active') AS "requirements!"
             FROM organizer_types t
            WHERE $1::uuid IS NULL OR t.id = $1
            ORDER BY array_position(ARRAY['individual', 'business', 'agency', 'organization'],
                                    t."group"),
                     t.status, lower(t.name)"#,
        id
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| OrganizerType {
            id: row.id,
            key: row.key,
            name: row.name,
            description: row.description,
            group: row.group,
            status: row.status,
            version: row.version,
            requirements: row.requirements,
            updated_at: row.updated_at,
        })
        .collect())
}

/// Requirements, active first, then by name.
pub(crate) async fn requirements(
    connection: &mut PgConnection,
    id: Option<Uuid>,
) -> Result<Vec<Requirement>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT r.id, r.key, r.name, r.description, r.evidence, r.organizer_type_id,
                  t.name AS "organizer_type_name?", r.country, r.plan_reference, r.applies_to,
                  r.status, r.created_at, r.retired_at
             FROM verification_requirements r
             LEFT JOIN organizer_types t ON t.id = r.organizer_type_id
            WHERE $1::uuid IS NULL OR r.id = $1
            ORDER BY r.status, lower(r.name), r.created_at"#,
        id
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Requirement {
            id: row.id,
            key: row.key,
            name: row.name,
            description: row.description,
            evidence: row.evidence,
            organizer_type_id: row.organizer_type_id,
            organizer_type_name: row.organizer_type_name,
            country: row.country,
            plan_reference: row.plan_reference,
            applies_to: row.applies_to,
            status: row.status,
            created_at: row.created_at,
            retired_at: row.retired_at,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;
    use uuid::Uuid;

    use super::{Circumstances, Requirement, is_configuration_key, requirement_applies};

    #[test]
    fn keys_are_lowercase_words() {
        for good in ["ab", "sole_trader", "ngo2", "certificate_of_incorporation"] {
            assert!(is_configuration_key(good), "{good}");
        }
        for bad in [
            "",
            "a",
            "Sole",
            "sole-trader",
            "1st",
            "_x",
            "a b",
            &"a".repeat(61),
        ] {
            assert!(!is_configuration_key(bad), "{bad}");
        }
    }

    fn requirement(
        organizer_type: Option<Uuid>,
        country: Option<&str>,
        plan: Option<&str>,
        applies_to: &str,
    ) -> Requirement {
        Requirement {
            id: Uuid::nil(),
            key: "r".into(),
            name: "R".into(),
            description: "D".into(),
            evidence: "document".into(),
            organizer_type_id: organizer_type,
            organizer_type_name: None,
            country: country.map(Into::into),
            plan_reference: plan.map(Into::into),
            applies_to: applies_to.into(),
            status: "active".into(),
            created_at: OffsetDateTime::UNIX_EPOCH,
            retired_at: None,
        }
    }

    /// Every condition must match, an empty one matches anything, and a requirement for
    /// paid events leaves a free organizer alone (P006 §8).
    #[test]
    fn a_requirement_applies_when_every_condition_matches() {
        let company = Uuid::from_u128(1);
        let person = Uuid::from_u128(2);
        let free_person = Circumstances {
            organizer_type: Some(person),
            country: Some("GH"),
            plan_reference: None,
            sells_tickets: false,
        };
        let selling_company = Circumstances {
            organizer_type: Some(company),
            country: Some("GH"),
            plan_reference: Some("growth"),
            sells_tickets: true,
        };
        let everyone = requirement(None, None, None, "all_events");
        let papers = requirement(Some(company), None, None, "all_events");
        let ghana_sellers = requirement(None, Some("GH"), None, "paid_events");
        let other_country = requirement(None, Some("NG"), None, "all_events");
        let growth = requirement(None, None, Some("growth"), "all_events");
        assert!(requirement_applies(&everyone, &free_person));
        assert!(!requirement_applies(&papers, &free_person));
        assert!(requirement_applies(&papers, &selling_company));
        assert!(!requirement_applies(&ghana_sellers, &free_person));
        assert!(requirement_applies(&ghana_sellers, &selling_company));
        assert!(!requirement_applies(&other_country, &selling_company));
        assert!(!requirement_applies(&growth, &free_person));
        assert!(requirement_applies(&growth, &selling_company));
        let retired = Requirement {
            status: "retired".into(),
            ..everyone
        };
        assert!(!requirement_applies(&retired, &free_person));
    }
}
