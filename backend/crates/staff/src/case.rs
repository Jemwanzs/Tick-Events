//! Verification cases and the review queue (P04-M6 part 3b, P005 §11, D-328).
//!
//! A case is one workspace's verification. It is opened with the circumstances that
//! decide what applies (an organizer type, a country, a plan and whether the organizer
//! sells tickets), and keeps the requirements that applied then, which never change
//! (D-327). A case with nothing to ask is not required; otherwise it waits for what was
//! asked, is reviewed, and is verified, rejected, or sent back for more information.
//! A verified case may expire. Every step names a reason or evidence where it needs one,
//! is kept in the case's history for good, and is recorded in platform history and,
//! without a name, in the workspace's own.
//!
//! Which step may follow which is decided here, in [`next_status`]; the database applies
//! a step only to the status and version it was decided on. Organizers send documents
//! from Phase 05; until then a reviewer records what was received and how. Platform
//! verification is not provider KYC or KYB, and never regulatory approval.

use std::collections::HashMap;

use serde_json::json;
use sqlx::PgConnection;
use tickevents_core::id::UserId;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    Actor, PAGE, Permission, Requirement, Role, Staff, StaffError, typed,
    verification::{Circumstances, organizer_types, requirement_applies, requirements},
};

/// What platform history calls a case.
const CASE: &str = "verification_case";

/// The statuses of P005 §11. `expired` is a verified case past its expiry.
pub const CASE_STATUSES: [&str; 8] = [
    "not_required",
    "not_submitted",
    "pending_review",
    "under_review",
    "information_required",
    "verified",
    "rejected",
    "expired",
];

/// The steps staff take on a case after opening it.
pub const CASE_STEPS: [&str; 6] = [
    "received",
    "assigned",
    "review_started",
    "information_requested",
    "verified",
    "rejected",
];

/// How far ahead a verification may expire.
const LONGEST_VALIDITY: Duration = Duration::days(5 * 366);
const LONGEST_EVIDENCE: usize = 2000;

type Problems = Vec<(&'static str, &'static str)>;

/// Where a step leads from a status, or nowhere when it may not be taken. A reviewer
/// may be named or changed while a case is open.
pub fn next_status(status: &str, step: &str) -> Option<&'static str> {
    match (status, step) {
        ("not_submitted" | "information_required", "received") => Some("pending_review"),
        ("pending_review", "review_started") => Some("under_review"),
        ("under_review", "information_requested") => Some("information_required"),
        ("under_review", "verified") => Some("verified"),
        ("under_review", "rejected") => Some("rejected"),
        ("not_submitted", "assigned") => Some("not_submitted"),
        ("pending_review", "assigned") => Some("pending_review"),
        ("under_review", "assigned") => Some("under_review"),
        ("information_required", "assigned") => Some("information_required"),
        _ => None,
    }
}

/// The permission a step needs: deciding needs the right to approve.
pub fn step_permission(step: &str) -> Permission {
    match step {
        "verified" | "rejected" => Permission::VerificationApprove,
        _ => Permission::VerificationReview,
    }
}

/// Whose cases the queue shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Assigned {
    #[default]
    Anyone,
    Me,
    Nobody,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CaseQuery<'a> {
    pub status: Option<&'a str>,
    pub assigned: Assigned,
    /// From 1.
    pub page: u32,
}

/// One case as the queue shows it.
#[derive(Debug, Clone)]
pub struct CaseRow {
    pub id: Uuid,
    pub number: i64,
    pub tenant_id: Uuid,
    pub tenant_name: String,
    pub tenant_status: String,
    pub organizer_type_id: Uuid,
    pub organizer_type_name: String,
    pub country: String,
    pub plan_reference: Option<String>,
    pub sells_tickets: bool,
    /// As shown: `expired` for a verified case past its expiry.
    pub status: String,
    pub assigned_to: Option<Uuid>,
    pub assigned_name: Option<String>,
    pub submitted_at: Option<OffsetDateTime>,
    pub decided_at: Option<OffsetDateTime>,
    pub expires_at: Option<OffsetDateTime>,
    pub version: i32,
    pub opened_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct CasePage {
    pub items: Vec<CaseRow>,
    /// Of all pages.
    pub total: i64,
}

/// One step in a case's history.
#[derive(Debug, Clone)]
pub struct CaseStep {
    pub id: Uuid,
    pub action: String,
    pub from_status: Option<String>,
    pub to_status: String,
    pub assigned_to: Option<Uuid>,
    pub assigned_name: Option<String>,
    pub reason: Option<String>,
    pub evidence: Option<String>,
    pub expires_at: Option<OffsetDateTime>,
    pub taken_by_name: Option<String>,
    pub taken_at: OffsetDateTime,
}

/// A case with what it asks for, its history, and the steps the reader may take now.
#[derive(Debug, Clone)]
pub struct CaseProfile {
    pub case: CaseRow,
    pub requirements: Vec<Requirement>,
    pub steps: Vec<CaseStep>,
    pub allowed: Vec<&'static str>,
}

/// A member of staff who may review cases.
#[derive(Debug, Clone)]
pub struct Reviewer {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NewCase<'a> {
    pub tenant: Option<Uuid>,
    pub organizer_type: Option<Uuid>,
    pub country: Option<&'a str>,
    pub plan_reference: Option<&'a str>,
    pub sells_tickets: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CaseStepInput<'a> {
    pub version: i32,
    pub step: Option<&'a str>,
    /// For `assigned`: none takes the reviewer off.
    pub assignee: Option<Uuid>,
    pub reason: Option<&'a str>,
    pub evidence: Option<&'a str>,
    /// For `verified`: none for no expiry.
    pub expires_at: Option<OffsetDateTime>,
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

fn text_or<'a>(
    problems: &mut Problems,
    field: &'static str,
    text: Option<&'a str>,
    required: bool,
) -> Option<&'a str> {
    match typed(field, text, required) {
        Ok(text) => text,
        Err(StaffError::Invalid(mut more)) => {
            problems.append(&mut more);
            None
        }
        Err(_) => None,
    }
}

/// Evidence as typed: up to 2000 characters, as it may list what was checked.
fn evidence_or<'a>(
    problems: &mut Problems,
    evidence: Option<&'a str>,
    required: bool,
) -> Option<&'a str> {
    let evidence = evidence.map(str::trim).filter(|text| !text.is_empty());
    match evidence {
        None if required => {
            problems.push(("evidence", "REQUIRED"));
            None
        }
        Some(text) if text.chars().count() > LONGEST_EVIDENCE => {
            problems.push(("evidence", "TOO_LONG"));
            None
        }
        text => text,
    }
}

/// The steps someone with these permissions may take on a case at this status.
pub fn allowed_steps(status: &str, permissions: &[Permission]) -> Vec<&'static str> {
    CASE_STEPS
        .into_iter()
        .filter(|step| next_status(status, step).is_some())
        .filter(|step| permissions.contains(&step_permission(step)))
        .collect()
}

impl Staff {
    /// The queue, newest first, a page at a time.
    pub async fn verification_cases(
        &self,
        user: UserId,
        query: CaseQuery<'_>,
    ) -> Result<CasePage, StaffError> {
        let (mut tx, _) = self
            .open(user, Some(Permission::VerificationReview))
            .await?;
        let status = query.status.map(str::trim).filter(|s| !s.is_empty());
        if status.is_some_and(|status| !CASE_STATUSES.contains(&status)) {
            return Err(StaffError::Invalid(vec![("status", "NOT_VALID")]));
        }
        let page = query.page.max(1);
        let offset = i32::try_from((page - 1) as usize * PAGE).unwrap_or(i32::MAX);
        let assignee = (query.assigned == Assigned::Me).then_some(user.0);
        let unassigned = query.assigned == Assigned::Nobody;
        let (items, total) = case_rows(
            tx.connection(),
            None,
            status,
            assignee,
            unassigned,
            self.clock.now(),
            offset,
        )
        .await?;
        tx.commit().await?;
        Ok(CasePage { items, total })
    }

    /// One case with what it asks for, its history and what the reader may do.
    pub async fn verification_case(
        &self,
        user: UserId,
        id: Uuid,
    ) -> Result<CaseProfile, StaffError> {
        let (mut tx, access) = self
            .open(user, Some(Permission::VerificationReview))
            .await?;
        let profile = case_profile(tx.connection(), id, self.clock.now(), &access.permissions)
            .await?
            .ok_or(StaffError::NotFound)?;
        tx.commit().await?;
        Ok(profile)
    }

    /// Staff who may review cases now: their roles allow it, and they are neither
    /// suspended nor restricted.
    pub async fn verification_reviewers(&self, user: UserId) -> Result<Vec<Reviewer>, StaffError> {
        let (mut tx, _) = self
            .open(user, Some(Permission::VerificationReview))
            .await?;
        let found = staff_holding(tx.connection(), Permission::VerificationReview).await?;
        tx.commit().await?;
        Ok(found)
    }

    /// Opens a case for a workspace. What applies is decided now and kept. Answers the
    /// case's id.
    pub async fn open_verification_case(
        &self,
        actor: Actor,
        new: NewCase<'_>,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::VerificationReview))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        if new.tenant.is_none() {
            problems.push(("tenantId", "REQUIRED"));
        }
        if new.organizer_type.is_none() {
            problems.push(("organizerTypeId", "REQUIRED"));
        }
        let country = new.country.map(str::trim).filter(|c| !c.is_empty());
        if country.is_none() {
            problems.push(("country", "REQUIRED"));
        }
        let plan_reference = new.plan_reference.map(str::trim).filter(|p| !p.is_empty());
        let reason = text_or(&mut problems, "reason", reason, true).unwrap_or_default();
        problems_or(problems, ())?;
        let (Some(tenant), Some(organizer_type), Some(country)) =
            (new.tenant, new.organizer_type, country)
        else {
            return Err(StaffError::Internal("checked above"));
        };
        let mut problems = Problems::new();
        match organizer_types(tx.connection(), Some(organizer_type))
            .await?
            .first()
            .map(|t| t.status.as_str())
        {
            None => problems.push(("organizerTypeId", "NOT_FOUND")),
            Some("retired") => problems.push(("organizerTypeId", "RETIRED")),
            Some(_) => {}
        }
        let known = sqlx::query!(
            r#"SELECT EXISTS (SELECT 1 FROM markets WHERE country = $1) AS "country!",
                      EXISTS (SELECT 1 FROM plans WHERE reference = $2) AS "plan!""#,
            country,
            plan_reference,
        )
        .fetch_one(tx.connection())
        .await?;
        if !known.country {
            problems.push(("country", "NOT_FOUND"));
        }
        if plan_reference.is_some() && !known.plan {
            problems.push(("planReference", "NOT_FOUND"));
        }
        problems_or(problems, ())?;
        let circumstances = Circumstances {
            organizer_type: Some(organizer_type),
            country: Some(country),
            plan_reference,
            sells_tickets: new.sells_tickets,
        };
        let applying: Vec<Uuid> = requirements(tx.connection(), None)
            .await?
            .into_iter()
            .filter(|requirement| requirement_applies(requirement, &circumstances))
            .map(|requirement| requirement.id)
            .collect();
        let status = if applying.is_empty() {
            "not_required"
        } else {
            "not_submitted"
        };
        let (id, step, now) = (self.ids.next_id(), self.ids.next_id(), self.clock.now());
        let answer = sqlx::query_scalar!(
            "SELECT console_open_verification_case($1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
                                                   $11, $12, $13)",
            id,
            tenant,
            organizer_type,
            country,
            plan_reference,
            new.sells_tickets,
            &applying,
            status,
            actor.user.0,
            step,
            reason,
            now,
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await?;
        match answer.as_deref() {
            Some("done") => {}
            Some("not_found") => return Err(StaffError::Invalid(vec![("tenantId", "NOT_FOUND")])),
            Some("closed") => return Err(StaffError::Invalid(vec![("tenantId", "CLOSED")])),
            Some("open") => return Err(StaffError::Invalid(vec![("tenantId", "CASE_OPEN")])),
            _ => return Err(StaffError::NotFound),
        }
        let number = sqlx::query_scalar!(
            r#"SELECT number AS "number!"
                 FROM console_verification_cases($1, NULL, NULL, false, $2, 1, 0)"#,
            id,
            now,
        )
        .fetch_one(tx.connection())
        .await?;
        let event = crate::Event {
            action: "verification.opened",
            target_kind: CASE,
            target_id: id,
            reason: Some(reason),
            changes: json!({
                "number": number,
                "tenant": tenant,
                "status": { "from": null, "to": status },
                "requirements": applying.len(),
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Takes one step on a case: records what was received, names a reviewer, starts
    /// the review, asks for more information, verifies or rejects. Deciding needs the
    /// right to approve; every step needs a confirmed identity.
    pub async fn step_verification_case(
        &self,
        actor: Actor,
        id: Uuid,
        input: CaseStepInput<'_>,
    ) -> Result<(), StaffError> {
        let (mut tx, access) = self
            .open(actor.user, Some(Permission::VerificationReview))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let step = match input.step.map(str::trim) {
            None | Some("") => {
                problems.push(("step", "REQUIRED"));
                ""
            }
            Some(step) => CASE_STEPS
                .into_iter()
                .find(|known| *known == step)
                .unwrap_or_else(|| {
                    problems.push(("step", "NOT_VALID"));
                    ""
                }),
        };
        let reason = text_or(
            &mut problems,
            "reason",
            input.reason,
            matches!(step, "information_requested" | "verified" | "rejected"),
        );
        let evidence = evidence_or(
            &mut problems,
            input.evidence,
            matches!(step, "received" | "verified"),
        );
        let now = self.clock.now();
        let expires_at = if step == "verified" {
            input.expires_at
        } else {
            None
        };
        if let Some(at) = expires_at
            && (at <= now || at > now + LONGEST_VALIDITY)
        {
            problems.push(("expiresAt", "NOT_VALID"));
        }
        problems_or(problems, ())?;
        if !access.permissions.contains(&step_permission(step)) {
            return Err(StaffError::NotAllowed);
        }
        let case = case_rows(tx.connection(), Some(id), None, None, false, now, 0)
            .await?
            .0
            .pop()
            .ok_or(StaffError::NotFound)?;
        if case.version != input.version {
            return Err(StaffError::Stale);
        }
        let Some(next) = next_status(&case.status, step) else {
            return Err(StaffError::Invalid(vec![("step", "NOT_ALLOWED")]));
        };
        let assignee = match step {
            "assigned" => {
                if let Some(chosen) = input.assignee
                    && !staff_holding(tx.connection(), Permission::VerificationReview)
                        .await?
                        .iter()
                        .any(|r| r.id == chosen)
                {
                    return Err(StaffError::Invalid(vec![("assigneeId", "NOT_A_REVIEWER")]));
                }
                if input.assignee == case.assigned_to {
                    return Err(StaffError::Invalid(vec![("assigneeId", "UNCHANGED")]));
                }
                input.assignee
            }
            // Whoever starts a review takes it, unless someone has it already.
            "review_started" => case.assigned_to.or(Some(actor.user.0)),
            _ => case.assigned_to,
        };
        let step_id = self.ids.next_id();
        let answer = sqlx::query_scalar!(
            "SELECT console_step_verification_case($1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
                                                   $11, $12, $13)",
            id,
            case.version,
            case.status,
            step,
            next,
            assignee,
            reason,
            evidence,
            expires_at,
            actor.user.0,
            step_id,
            now,
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await?;
        match answer.as_deref() {
            Some("done") => {}
            Some("stale") => return Err(StaffError::Stale),
            _ => return Err(StaffError::NotFound),
        }
        let mut changes = json!({
            "number": case.number,
            "tenant": case.tenant_id,
            "status": { "from": case.status, "to": next },
        });
        if step == "assigned" || assignee != case.assigned_to {
            changes["assignee"] = json!({ "from": case.assigned_to, "to": assignee });
        }
        if let Some(at) = expires_at {
            changes["expiresAt"] = json!(at);
        }
        let event = crate::Event {
            action: step_action(step),
            target_kind: CASE,
            target_id: id,
            reason,
            changes,
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }
}

/// What platform history calls a step.
fn step_action(step: &str) -> &'static str {
    match step {
        "received" => "verification.received",
        "assigned" => "verification.assigned",
        "review_started" => "verification.review_started",
        "information_requested" => "verification.information_requested",
        "verified" => "verification.verified",
        _ => "verification.rejected",
    }
}

/// Staff who hold a permission now: their roles allow it, and they are neither
/// suspended nor restricted.
pub(crate) async fn staff_holding(
    connection: &mut PgConnection,
    permission: Permission,
) -> Result<Vec<Reviewer>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT h.user_id AS "user_id!", h.role AS "role!",
                  person_name(u.display_name, u.first_name, u.last_name) AS "name!"
             FROM staff_role_holders() h
             JOIN users u ON u.id = h.user_id
            WHERE u.status = 'active'
              AND NOT EXISTS (SELECT 1 FROM staff_suspensions s WHERE s.user_id = h.user_id)"#
    )
    .fetch_all(connection)
    .await?;
    let mut people: HashMap<Uuid, (String, Vec<Role>)> = HashMap::new();
    for row in rows {
        if let Some(role) = Role::from_key(&row.role) {
            people
                .entry(row.user_id)
                .or_insert_with(|| (row.name.clone(), Vec::new()))
                .1
                .push(role);
        }
    }
    let mut found: Vec<Reviewer> = people
        .into_iter()
        .filter(|(_, (_, roles))| roles.iter().any(|role| role.allows(permission)))
        .map(|(id, (name, _))| Reviewer { id, name })
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
    Ok(found)
}

/// Cases from the console function, with the count of all that match.
async fn case_rows(
    connection: &mut PgConnection,
    one: Option<Uuid>,
    status: Option<&str>,
    assignee: Option<Uuid>,
    unassigned: bool,
    at: OffsetDateTime,
    offset: i32,
) -> Result<(Vec<CaseRow>, i64), sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT id AS "id!", number AS "number!", tenant_id AS "tenant_id!",
                  tenant_name AS "tenant_name!", tenant_status AS "tenant_status!",
                  organizer_type_id AS "organizer_type_id!",
                  organizer_type_name AS "organizer_type_name!", country AS "country!",
                  plan_reference, sells_tickets AS "sells_tickets!", status AS "status!",
                  assigned_to, assigned_name, submitted_at, decided_at, expires_at,
                  version AS "version!", opened_at AS "opened_at!", updated_at AS "updated_at!",
                  total AS "total!"
             FROM console_verification_cases($1, $2, $3, $4, $5, $6, $7)"#,
        one,
        status,
        assignee,
        unassigned,
        at,
        i32::try_from(PAGE).unwrap_or(i32::MAX),
        offset,
    )
    .fetch_all(connection)
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    let items = rows
        .into_iter()
        .map(|row| CaseRow {
            id: row.id,
            number: row.number,
            tenant_id: row.tenant_id,
            tenant_name: row.tenant_name,
            tenant_status: row.tenant_status,
            organizer_type_id: row.organizer_type_id,
            organizer_type_name: row.organizer_type_name,
            country: row.country,
            plan_reference: row.plan_reference,
            sells_tickets: row.sells_tickets,
            status: row.status,
            assigned_to: row.assigned_to,
            assigned_name: row.assigned_name,
            submitted_at: row.submitted_at,
            decided_at: row.decided_at,
            expires_at: row.expires_at,
            version: row.version,
            opened_at: row.opened_at,
            updated_at: row.updated_at,
        })
        .collect();
    Ok((items, total))
}

async fn case_profile(
    connection: &mut PgConnection,
    id: Uuid,
    at: OffsetDateTime,
    permissions: &[Permission],
) -> Result<Option<CaseProfile>, sqlx::Error> {
    let Some(case) = case_rows(&mut *connection, Some(id), None, None, false, at, 0)
        .await?
        .0
        .pop()
    else {
        return Ok(None);
    };
    let asked = sqlx::query_scalar!(
        r#"SELECT requirement_id AS "requirement_id!"
             FROM console_verification_case_requirements($1)"#,
        id
    )
    .fetch_all(&mut *connection)
    .await?;
    let requirements = requirements(&mut *connection, None)
        .await?
        .into_iter()
        .filter(|requirement| asked.contains(&requirement.id))
        .collect();
    let steps = sqlx::query!(
        r#"SELECT id AS "id!", action AS "action!", from_status, to_status AS "to_status!",
                  assigned_to, assigned_name, reason, evidence, expires_at, taken_by_name,
                  taken_at AS "taken_at!"
             FROM console_verification_case_steps($1)"#,
        id
    )
    .fetch_all(&mut *connection)
    .await?
    .into_iter()
    .map(|row| CaseStep {
        id: row.id,
        action: row.action,
        from_status: row.from_status,
        to_status: row.to_status,
        assigned_to: row.assigned_to,
        assigned_name: row.assigned_name,
        reason: row.reason,
        evidence: row.evidence,
        expires_at: row.expires_at,
        taken_by_name: row.taken_by_name,
        taken_at: row.taken_at,
    })
    .collect();
    let allowed = allowed_steps(&case.status, permissions);
    Ok(Some(CaseProfile {
        case,
        requirements,
        steps,
        allowed,
    }))
}

#[cfg(test)]
mod tests {
    use super::{CASE_STEPS, allowed_steps, next_status};
    use crate::Permission;

    /// The way through a case, and nothing else.
    #[test]
    fn steps_follow_the_review() {
        assert_eq!(
            next_status("not_submitted", "received"),
            Some("pending_review")
        );
        assert_eq!(
            next_status("information_required", "received"),
            Some("pending_review")
        );
        assert_eq!(
            next_status("pending_review", "review_started"),
            Some("under_review")
        );
        assert_eq!(next_status("under_review", "verified"), Some("verified"));
        assert_eq!(next_status("under_review", "rejected"), Some("rejected"));
        assert_eq!(
            next_status("under_review", "information_requested"),
            Some("information_required")
        );
        // No decision without a review, and nothing after a decision.
        assert_eq!(next_status("pending_review", "verified"), None);
        assert_eq!(next_status("not_submitted", "verified"), None);
        for closed in ["not_required", "verified", "rejected", "expired"] {
            for step in CASE_STEPS {
                assert_eq!(next_status(closed, step), None, "{closed} {step}");
            }
        }
    }

    #[test]
    fn deciding_needs_the_right_to_approve() {
        let review = [Permission::VerificationReview];
        assert_eq!(
            allowed_steps("under_review", &review),
            ["assigned", "information_requested"]
        );
        let both = [
            Permission::VerificationReview,
            Permission::VerificationApprove,
        ];
        assert_eq!(
            allowed_steps("under_review", &both),
            ["assigned", "information_requested", "verified", "rejected"]
        );
    }
}
