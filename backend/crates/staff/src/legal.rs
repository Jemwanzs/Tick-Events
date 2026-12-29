//! Platform legal documents with versions (P04-M6 part 1, D-325).
//!
//! A document is a lasting reference with a kind, an audience and, for country terms, a
//! country; its words are versions. A draft is edited freely. A member of staff records
//! who reviewed it, naming the reviewer, and only a reviewed draft can be asked to
//! publish; a second person approves, and the version applies from that moment or a
//! later one chosen when asked. A published version never changes (the database refuses
//! it as well): a new draft copies it and is published after it, and the one before
//! stays readable as what applied until then (P005 §32). Acceptance arrives in part 2.

use serde_json::{Value, json};
use sqlx::PgConnection;
use tickevents_core::id::UserId;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    Actor, Permission, Record, Staff, StaffError,
    approval::{Kind, NewRequest},
    records, typed,
};

/// What history and requests call a legal document.
const LEGAL: &str = "legal";

/// The categories of P005 §32.
pub const LEGAL_KINDS: [&str; 8] = [
    "terms_of_service",
    "privacy_notice",
    "organizer_agreement",
    "acceptable_use",
    "cookie_policy",
    "refund_policy",
    "data_processing",
    "country_terms",
];

/// Who a document is written for.
pub const LEGAL_AUDIENCES: [&str; 3] = ["everyone", "organizers", "attendees"];

/// When a version is asked for: never, when an account is made, or when a workspace is
/// set up (P05).
pub const LEGAL_ACCEPTANCE: [&str; 3] = ["none", "account", "workspace"];

/// What a version is now. `scheduled` is published and starts later; `in_force` is the
/// newest that has started; `superseded` started and was followed by another.
pub const LEGAL_VERSION_STATES: [&str; 4] = ["draft", "scheduled", "in_force", "superseded"];

const LONGEST_REFERENCE: usize = 60;
const LONGEST_TITLE: usize = 120;
const LONGEST_BODY: usize = 200_000;
/// How far ahead a version may be set to start.
const FURTHEST_START: Duration = Duration::days(366);

/// What a version says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Words {
    pub title: String,
    /// Plain text: a blank line starts a paragraph.
    pub body: String,
    pub change_summary: String,
    /// One of [`LEGAL_ACCEPTANCE`].
    pub acceptance: String,
}

#[derive(Debug, Clone)]
pub struct NewLegalDocument {
    pub reference: Option<String>,
    pub kind: Option<String>,
    pub audience: Option<String>,
    pub country: Option<String>,
    pub words: Words,
}

#[derive(Debug, Clone)]
pub struct LegalVersionSummary {
    pub id: Uuid,
    pub number: i32,
    /// One of [`LEGAL_VERSION_STATES`].
    pub state: &'static str,
    pub title: String,
    pub acceptance: String,
    pub effective_from: Option<OffsetDateTime>,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct LegalRow {
    pub id: Uuid,
    pub reference: String,
    pub kind: String,
    pub audience: String,
    pub country: Option<String>,
    /// The title of its newest version.
    pub title: String,
    /// The version that applies now.
    pub in_force: Option<LegalVersionSummary>,
    /// A published version that starts later.
    pub scheduled: Option<LegalVersionSummary>,
    /// The number of its draft.
    pub draft: Option<i32>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct LegalProfile {
    pub document: LegalRow,
    /// Newest first.
    pub versions: Vec<LegalVersionSummary>,
    /// The request to publish its draft, while it is open.
    pub request_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct LegalVersion {
    pub id: Uuid,
    pub document_id: Uuid,
    pub reference: String,
    pub number: i32,
    /// One of [`LEGAL_VERSION_STATES`].
    pub state: &'static str,
    pub words: Words,
    pub revision: i32,
    pub review_statement: Option<String>,
    /// The revision the review covers. Any other means the draft changed since.
    pub reviewed_revision: Option<i32>,
    pub reviewed_by: Option<String>,
    pub reviewed_at: Option<OffsetDateTime>,
    pub effective_from: Option<OffsetDateTime>,
    pub published_by: Option<String>,
    pub published_at: Option<OffsetDateTime>,
    pub updated_by: Option<String>,
    pub updated_at: OffsetDateTime,
    /// The open request to publish this version.
    pub request_id: Option<Uuid>,
    /// How many accounts accepted it (D-326).
    pub acceptances: i64,
}

type Problems = Vec<(&'static str, &'static str)>;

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

/// A reference: a lower-case letter, then letters, digits or hyphens, 2 to 60.
pub fn is_legal_reference(reference: &str) -> bool {
    let mut chars = reference.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && (2..=LONGEST_REFERENCE).contains(&reference.len())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The words as they will be saved, or the problems with them.
fn checked(words: Words, problems: &mut Problems) -> Words {
    let title = words.title.trim().to_owned();
    if title.is_empty() {
        problems.push(("title", "REQUIRED"));
    } else if title.chars().count() > LONGEST_TITLE {
        problems.push(("title", "TOO_LONG"));
    }
    // Line ends are kept as typed, but a body of nothing but spaces is empty.
    let body = words.body.trim().to_owned();
    if body.is_empty() {
        problems.push(("body", "REQUIRED"));
    } else if body.chars().count() > LONGEST_BODY {
        problems.push(("body", "TOO_LONG"));
    }
    let change_summary = text_or(
        problems,
        "changeSummary",
        Some(words.change_summary.as_str()),
        true,
    )
    .unwrap_or_default()
    .to_owned();
    let acceptance = words.acceptance.trim().to_owned();
    if !LEGAL_ACCEPTANCE.contains(&acceptance.as_str()) {
        problems.push(("acceptance", "NOT_VALID"));
    }
    Words {
        title,
        body,
        change_summary,
        acceptance,
    }
}

/// The parts of the words that differ, as `{from, to}`. The body is named, not copied,
/// since history is for who changed what, and the versions keep the words.
fn differences(before: &Words, after: &Words) -> Value {
    let mut changes = json!({});
    if before.title != after.title {
        changes["title"] = json!({ "from": before.title, "to": after.title });
    }
    if before.body != after.body {
        changes["body"] = json!({ "changed": true });
    }
    if before.change_summary != after.change_summary {
        changes["changeSummary"] =
            json!({ "from": before.change_summary, "to": after.change_summary });
    }
    if before.acceptance != after.acceptance {
        changes["acceptance"] = json!({ "from": before.acceptance, "to": after.acceptance });
    }
    changes
}

/// What each published version is at `now`, given their starts in any order.
fn states_at(
    published: &[(Uuid, OffsetDateTime)],
    now: OffsetDateTime,
) -> Vec<(Uuid, &'static str)> {
    let in_force = published
        .iter()
        .filter(|(_, from)| *from <= now)
        .max_by_key(|(_, from)| *from)
        .map(|(id, _)| *id);
    published
        .iter()
        .map(|(id, from)| {
            let state = if *from > now {
                "scheduled"
            } else if Some(*id) == in_force {
                "in_force"
            } else {
                "superseded"
            };
            (*id, state)
        })
        .collect()
}

impl Staff {
    /// Every legal document, by reference.
    pub async fn legal_documents(&self, user: UserId) -> Result<Vec<LegalRow>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::LegalManage)).await?;
        let rows = self.legal_rows(tx.connection(), None).await?;
        tx.commit().await?;
        Ok(rows)
    }

    /// One document and its versions, newest first.
    pub async fn legal_document(&self, user: UserId, id: Uuid) -> Result<LegalProfile, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::LegalManage)).await?;
        let document = self
            .legal_rows(tx.connection(), Some(id))
            .await?
            .pop()
            .ok_or(StaffError::NotFound)?;
        let versions = self.legal_summaries(tx.connection(), id).await?;
        let request_id = self.open_legal_request(tx.connection(), id).await?;
        tx.commit().await?;
        Ok(LegalProfile {
            document,
            versions,
            request_id,
        })
    }

    /// One version with its words.
    pub async fn legal_version(
        &self,
        user: UserId,
        document: Uuid,
        version: Uuid,
    ) -> Result<LegalVersion, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::LegalManage)).await?;
        let mut found = self
            .legal_version_detail(tx.connection(), document, version)
            .await?;
        if found.state == "draft" {
            found.request_id = self.open_legal_request(tx.connection(), document).await?;
        }
        tx.commit().await?;
        Ok(found)
    }

    pub async fn legal_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::LegalManage)).await?;
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM legal_documents WHERE id = $1) AS "exists!""#,
            id
        )
        .fetch_one(tx.connection())
        .await?;
        if !exists {
            return Err(StaffError::NotFound);
        }
        let found = records(tx.connection(), Some((LEGAL, id)), before).await?;
        tx.commit().await?;
        Ok(found)
    }

    /// Adds a document with its first version, a draft. Nobody reads it until a
    /// reviewed version is published.
    pub async fn create_legal_document(
        &self,
        actor: Actor,
        new: NewLegalDocument,
        reason: Option<&str>,
    ) -> Result<(Uuid, Uuid), StaffError> {
        let (mut tx, _) = self.open(actor.user, Some(Permission::LegalManage)).await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reference = new.reference.as_deref().map(str::trim).unwrap_or_default();
        if reference.is_empty() {
            problems.push(("reference", "REQUIRED"));
        } else if !is_legal_reference(reference) {
            problems.push(("reference", "NOT_VALID"));
        }
        let kind = new.kind.as_deref().map(str::trim).unwrap_or_default();
        if !LEGAL_KINDS.contains(&kind) {
            problems.push(("kind", "NOT_VALID"));
        }
        let audience = new.audience.as_deref().map(str::trim).unwrap_or_default();
        if !LEGAL_AUDIENCES.contains(&audience) {
            problems.push(("audience", "NOT_VALID"));
        }
        let country = new
            .country
            .as_deref()
            .map(str::trim)
            .filter(|country| !country.is_empty());
        if kind == "country_terms" && country.is_none() {
            problems.push(("country", "REQUIRED"));
        }
        let reason = text_or(&mut problems, "reason", reason, true).unwrap_or_default();
        let words = checked(new.words, &mut problems);
        problems_or(problems, ())?;
        if let Some(country) = country {
            let known = sqlx::query_scalar!(
                r#"SELECT EXISTS (SELECT 1 FROM markets WHERE country = $1) AS "known!""#,
                country
            )
            .fetch_one(tx.connection())
            .await?;
            if !known {
                return Err(StaffError::Invalid(vec![("country", "NOT_FOUND")]));
            }
        }
        let taken = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM legal_documents WHERE reference = $1) AS "taken!""#,
            reference
        )
        .fetch_one(tx.connection())
        .await?;
        if taken {
            return Err(StaffError::Invalid(vec![("reference", "ALREADY_EXISTS")]));
        }
        let repeated = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM legal_documents
                               WHERE kind = $1 AND audience = $2
                                 AND country IS NOT DISTINCT FROM $3) AS "repeated!""#,
            kind,
            audience,
            country,
        )
        .fetch_one(tx.connection())
        .await?;
        if repeated {
            return Err(StaffError::Invalid(vec![("kind", "ALREADY_EXISTS")]));
        }
        let (id, version) = (self.ids.next_id(), self.ids.next_id());
        let now = self.clock.now();
        sqlx::query!(
            "INSERT INTO legal_documents
                 (id, reference, kind, audience, country, created_by, created_at, updated_by,
                  updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $6, $7)",
            id,
            reference,
            kind,
            audience,
            country,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        self.insert_legal_version(tx.connection(), actor, id, version, 1, &words)
            .await?;
        let event = crate::Event {
            action: "legal.created",
            target_kind: LEGAL,
            target_id: id,
            reason: Some(reason),
            changes: json!({
                "reference": reference,
                "kind": kind,
                "audience": audience,
                "country": country,
                "version": 1,
                "title": words.title,
                "acceptance": words.acceptance,
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok((id, version))
    }

    /// Saves a draft's words as a whole. Not while a request to publish it is open, so
    /// that an approval covers what was asked. A review covers the revision it was
    /// recorded for, so any change needs a new one.
    pub async fn change_legal_draft(
        &self,
        actor: Actor,
        document: Uuid,
        version: Uuid,
        revision: i32,
        words: Words,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self.open(actor.user, Some(Permission::LegalManage)).await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = text_or(&mut problems, "reason", reason, false);
        let words = checked(words, &mut problems);
        problems_or(problems, ())?;
        let reference = hold(tx.connection(), document).await?;
        let current = self
            .legal_version_detail(tx.connection(), document, version)
            .await?;
        if current.state != "draft" {
            return Err(StaffError::Invalid(vec![("state", "NOT_DRAFT")]));
        }
        if current.revision != revision {
            return Err(StaffError::Stale);
        }
        if self
            .open_legal_request(tx.connection(), document)
            .await?
            .is_some()
        {
            return Err(StaffError::RequestOpen);
        }
        let changes = differences(&current.words, &words);
        if changes.as_object().is_none_or(serde_json::Map::is_empty) {
            return Err(StaffError::Invalid(vec![("words", "UNCHANGED")]));
        }
        let now = self.clock.now();
        sqlx::query!(
            "UPDATE legal_document_versions
                SET title = $2, body = $3, change_summary = $4, acceptance = $5,
                    revision = revision + 1, updated_by = $6, updated_at = $7
              WHERE id = $1",
            version,
            words.title,
            words.body,
            words.change_summary,
            words.acceptance,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        touch(tx.connection(), document, actor.user, now).await?;
        let event = crate::Event {
            action: "legal.draft_changed",
            target_kind: LEGAL,
            target_id: document,
            reason,
            changes: json!({
                "reference": reference,
                "version": current.number,
                "changes": changes,
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Starts a new draft copied from the newest version, unreviewed.
    pub async fn start_legal_draft(
        &self,
        actor: Actor,
        document: Uuid,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self.open(actor.user, Some(Permission::LegalManage)).await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = text_or(&mut problems, "reason", reason, false);
        problems_or(problems, ())?;
        let reference = hold(tx.connection(), document).await?;
        let versions = self.legal_summaries(tx.connection(), document).await?;
        if versions.iter().any(|version| version.state == "draft") {
            return Err(StaffError::Invalid(vec![("draft", "EXISTS")]));
        }
        let newest = versions.first().ok_or(StaffError::NotFound)?;
        let from = self
            .legal_version_detail(tx.connection(), document, newest.id)
            .await?;
        let id = self.ids.next_id();
        let number = newest.number + 1;
        self.insert_legal_version(tx.connection(), actor, document, id, number, &from.words)
            .await?;
        touch(tx.connection(), document, actor.user, self.clock.now()).await?;
        let event = crate::Event {
            action: "legal.draft_started",
            target_kind: LEGAL,
            target_id: document,
            reason,
            changes: json!({
                "reference": reference,
                "version": number,
                "copiedFrom": from.number,
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Records who reviewed a draft as it is now: a statement naming the reviewer and
    /// their capacity. Tick'Events does not judge the review; it keeps who said it was
    /// done, for which words, and when (P005 §32).
    pub async fn review_legal_draft(
        &self,
        actor: Actor,
        document: Uuid,
        version: Uuid,
        revision: i32,
        statement: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self.open(actor.user, Some(Permission::LegalManage)).await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let statement = text_or(&mut problems, "statement", statement, true).unwrap_or_default();
        problems_or(problems, ())?;
        let reference = hold(tx.connection(), document).await?;
        let current = self
            .legal_version_detail(tx.connection(), document, version)
            .await?;
        if current.state != "draft" {
            return Err(StaffError::Invalid(vec![("state", "NOT_DRAFT")]));
        }
        if current.revision != revision {
            return Err(StaffError::Stale);
        }
        if self
            .open_legal_request(tx.connection(), document)
            .await?
            .is_some()
        {
            return Err(StaffError::RequestOpen);
        }
        let now = self.clock.now();
        sqlx::query!(
            "UPDATE legal_document_versions
                SET review_statement = $2, reviewed_revision = revision, reviewed_by = $3,
                    reviewed_at = $4, updated_by = $3, updated_at = $4
              WHERE id = $1",
            version,
            statement,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        touch(tx.connection(), document, actor.user, now).await?;
        let event = crate::Event {
            action: "legal.reviewed",
            target_kind: LEGAL,
            target_id: document,
            reason: Some(statement),
            changes: json!({
                "reference": reference,
                "version": current.number,
                "revision": current.revision,
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Asks a second person to publish a reviewed draft as it is now, from the moment
    /// it is carried out or from `starts`, a later moment within a year. Each version
    /// starts after every one published before it.
    pub async fn propose_legal_publication(
        &self,
        actor: Actor,
        document: Uuid,
        version: Uuid,
        revision: i32,
        starts: Option<OffsetDateTime>,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self.open(actor.user, Some(Permission::LegalManage)).await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = text_or(&mut problems, "reason", reason, true).unwrap_or_default();
        let now = self.clock.now();
        if let Some(starts) = starts {
            if starts <= now {
                problems.push(("effectiveFrom", "IN_PAST"));
            } else if starts > now + FURTHEST_START {
                problems.push(("effectiveFrom", "TOO_FAR"));
            }
        }
        problems_or(problems, ())?;
        let reference = hold(tx.connection(), document).await?;
        let draft = self
            .legal_version_detail(tx.connection(), document, version)
            .await?;
        if draft.state != "draft" {
            return Err(StaffError::Invalid(vec![("state", "NOT_DRAFT")]));
        }
        if draft.revision != revision {
            return Err(StaffError::Stale);
        }
        if draft.reviewed_revision != Some(draft.revision) {
            return Err(StaffError::Invalid(vec![("review", "REQUIRED")]));
        }
        let latest = latest_start(tx.connection(), document).await?;
        if latest.is_some_and(|latest| starts.unwrap_or(now) <= latest) {
            return Err(StaffError::Invalid(vec![(
                "effectiveFrom",
                "BEFORE_LATEST",
            )]));
        }
        let request = NewRequest {
            kind: Kind::LegalPublish,
            target_kind: LEGAL,
            target_id: document,
            change: json!({
                "reference": reference,
                "title": draft.words.title,
                "versionId": draft.id,
                "version": draft.number,
                "revision": draft.revision,
                "effectiveFrom": starts.map(|starts| starts.unix_timestamp()),
            }),
            reason,
        };
        let request = self.ask(&mut tx, actor, request).await?;
        tx.commit().await?;
        Ok(request)
    }

    /// Publishes the approved draft. False when the draft is no longer as the request
    /// found it, its review no longer covers it, or it would no longer start after the
    /// version before it.
    pub(crate) async fn carry_out_legal_publication(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        approval: Uuid,
        document: Uuid,
        change: &Value,
        reason: &str,
    ) -> Result<bool, StaffError> {
        let version: Option<Uuid> = change["versionId"].as_str().and_then(|id| id.parse().ok());
        let revision = change["revision"].as_i64();
        let (Some(version), Some(revision)) = (version, revision) else {
            return Ok(false);
        };
        let chosen = match &change["effectiveFrom"] {
            Value::Null => None,
            value => match value
                .as_i64()
                .and_then(|seconds| OffsetDateTime::from_unix_timestamp(seconds).ok())
            {
                Some(moment) => Some(moment),
                None => return Ok(false),
            },
        };
        let reference = match hold(connection, document).await {
            Ok(reference) => reference,
            Err(StaffError::NotFound) => return Ok(false),
            Err(error) => return Err(error),
        };
        let draft = match self
            .legal_version_detail(connection, document, version)
            .await
        {
            Ok(draft) => draft,
            Err(StaffError::NotFound) => return Ok(false),
            Err(error) => return Err(error),
        };
        if draft.state != "draft"
            || i64::from(draft.revision) != revision
            || draft.reviewed_revision != Some(draft.revision)
        {
            return Ok(false);
        }
        let now = self.clock.now();
        // A start chosen for a moment that passed while the request waited is now.
        let starts = chosen.filter(|chosen| *chosen > now).unwrap_or(now);
        if latest_start(connection, document)
            .await?
            .is_some_and(|latest| starts <= latest)
        {
            return Ok(false);
        }
        sqlx::query!(
            "UPDATE legal_document_versions
                SET state = 'published', published_by = $2, published_at = $3,
                    effective_from = $4, updated_by = $2, updated_at = $3
              WHERE id = $1",
            version,
            actor.user.0,
            now,
            starts,
        )
        .execute(&mut *connection)
        .await?;
        touch(connection, document, actor.user, now).await?;
        let event = crate::Event {
            action: "legal.published",
            target_kind: LEGAL,
            target_id: document,
            reason: Some(reason),
            changes: json!({
                "reference": reference,
                "version": draft.number,
                "effectiveFrom": starts.unix_timestamp(),
                "approval": approval,
            }),
        };
        self.record(connection, actor, event).await?;
        Ok(true)
    }

    async fn insert_legal_version(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        document: Uuid,
        id: Uuid,
        number: i32,
        words: &Words,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO legal_document_versions
                 (id, document_id, number, title, body, change_summary, acceptance, created_by,
                  created_at, updated_by, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $8, $9)",
            id,
            document,
            number,
            words.title,
            words.body,
            words.change_summary,
            words.acceptance,
            actor.user.0,
            self.clock.now(),
        )
        .execute(connection)
        .await?;
        Ok(())
    }

    /// The open request to publish a document's draft.
    async fn open_legal_request(
        &self,
        connection: &mut PgConnection,
        document: Uuid,
    ) -> Result<Option<Uuid>, sqlx::Error> {
        sqlx::query_scalar!(
            "SELECT id FROM approval_requests
              WHERE target_kind = $1 AND target_id = $2 AND expires_at > $3
                AND status IN ('pending', 'returned', 'approved')",
            LEGAL,
            document,
            self.clock.now(),
        )
        .fetch_optional(connection)
        .await
    }

    /// Each version newest first, with what it is now.
    async fn legal_summaries(
        &self,
        connection: &mut PgConnection,
        document: Uuid,
    ) -> Result<Vec<LegalVersionSummary>, sqlx::Error> {
        let rows = sqlx::query!(
            "SELECT id, number, title, acceptance, effective_from, updated_at
               FROM legal_document_versions WHERE document_id = $1 ORDER BY number DESC",
            document
        )
        .fetch_all(connection)
        .await?;
        let published: Vec<_> = rows
            .iter()
            .filter_map(|row| row.effective_from.map(|from| (row.id, from)))
            .collect();
        let states = states_at(&published, self.clock.now());
        let state_of = |id: Uuid| {
            states
                .iter()
                .find(|(known, _)| *known == id)
                .map_or("draft", |(_, state)| *state)
        };
        Ok(rows
            .into_iter()
            .map(|row| LegalVersionSummary {
                id: row.id,
                number: row.number,
                state: state_of(row.id),
                title: row.title,
                acceptance: row.acceptance,
                effective_from: row.effective_from,
                updated_at: row.updated_at,
            })
            .collect())
    }

    async fn legal_version_detail(
        &self,
        connection: &mut PgConnection,
        document: Uuid,
        version: Uuid,
    ) -> Result<LegalVersion, StaffError> {
        let row = sqlx::query!(
            r#"SELECT v.id, v.document_id, d.reference, v.number, v.title, v.body,
                    v.change_summary, v.acceptance, v.revision, v.review_statement,
                    v.reviewed_revision, v.reviewed_at, v.effective_from, v.published_at,
                    v.updated_at,
                    person_name(rb.display_name, rb.first_name, rb.last_name) AS reviewed_by,
                    person_name(pb.display_name, pb.first_name, pb.last_name) AS published_by,
                    person_name(ub.display_name, ub.first_name, ub.last_name) AS updated_by,
                    (SELECT count(*) FROM legal_acceptances a
                      WHERE a.version_id = v.id) AS "acceptances!"
               FROM legal_document_versions v
               JOIN legal_documents d ON d.id = v.document_id
               LEFT JOIN users rb ON rb.id = v.reviewed_by
               LEFT JOIN users pb ON pb.id = v.published_by
               LEFT JOIN users ub ON ub.id = v.updated_by
              WHERE v.id = $1 AND v.document_id = $2"#,
            version,
            document
        )
        .fetch_optional(&mut *connection)
        .await?
        .ok_or(StaffError::NotFound)?;
        let state = if row.effective_from.is_some() {
            self.legal_summaries(connection, document)
                .await?
                .into_iter()
                .find(|summary| summary.id == version)
                .map_or("draft", |summary| summary.state)
        } else {
            "draft"
        };
        Ok(LegalVersion {
            id: row.id,
            document_id: row.document_id,
            reference: row.reference,
            number: row.number,
            state,
            words: Words {
                title: row.title,
                body: row.body,
                change_summary: row.change_summary,
                acceptance: row.acceptance,
            },
            revision: row.revision,
            review_statement: row.review_statement,
            reviewed_revision: row.reviewed_revision,
            reviewed_by: row.reviewed_by,
            reviewed_at: row.reviewed_at,
            effective_from: row.effective_from,
            published_by: row.published_by,
            published_at: row.published_at,
            updated_by: row.updated_by,
            updated_at: row.updated_at,
            request_id: None,
            acceptances: row.acceptances,
        })
    }

    async fn legal_rows(
        &self,
        connection: &mut PgConnection,
        id: Option<Uuid>,
    ) -> Result<Vec<LegalRow>, sqlx::Error> {
        let rows = sqlx::query!(
            r#"SELECT d.id, d.reference, d.kind, d.audience, d.country, d.created_at,
                      newest.title AS "title!",
                      draft.number AS "draft?"
                 FROM legal_documents d
                 JOIN LATERAL (SELECT title FROM legal_document_versions
                                WHERE document_id = d.id ORDER BY number DESC LIMIT 1) newest
                   ON true
                 LEFT JOIN legal_document_versions draft
                        ON draft.document_id = d.id AND draft.state = 'draft'
                WHERE $1::uuid IS NULL OR d.id = $1
                ORDER BY d.reference"#,
            id
        )
        .fetch_all(&mut *connection)
        .await?;
        let mut found = Vec::with_capacity(rows.len());
        for row in rows {
            let versions = self.legal_summaries(connection, row.id).await?;
            let pick = |state: &str| {
                versions
                    .iter()
                    .find(|version| version.state == state)
                    .cloned()
            };
            found.push(LegalRow {
                id: row.id,
                reference: row.reference,
                kind: row.kind,
                audience: row.audience,
                country: row.country,
                title: row.title,
                in_force: pick("in_force"),
                scheduled: pick("scheduled"),
                draft: row.draft,
                created_at: row.created_at,
            });
        }
        Ok(found)
    }
}

/// When the latest published version starts.
async fn latest_start(
    connection: &mut PgConnection,
    document: Uuid,
) -> Result<Option<OffsetDateTime>, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT max(effective_from) FROM legal_document_versions WHERE document_id = $1",
        document
    )
    .fetch_one(connection)
    .await
}

/// Records who changed the document's versions last, and when.
async fn touch(
    connection: &mut PgConnection,
    document: Uuid,
    user: UserId,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE legal_documents SET updated_by = $2, updated_at = $3 WHERE id = $1",
        document,
        user.0,
        now,
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// The document's reference, with the document locked until the transaction ends, so
/// that one change to its versions happens at a time.
async fn hold(connection: &mut PgConnection, id: Uuid) -> Result<String, StaffError> {
    sqlx::query_scalar!(
        "SELECT reference FROM legal_documents WHERE id = $1 FOR UPDATE",
        id
    )
    .fetch_optional(connection)
    .await?
    .ok_or(StaffError::NotFound)
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;

    fn words() -> Words {
        Words {
            title: "Terms of service".into(),
            body: "Paragraph one.\n\nParagraph two.".into(),
            change_summary: "First version".into(),
            acceptance: "account".into(),
        }
    }

    #[test]
    fn references_have_their_form() {
        for reference in ["terms-of-service", "country-terms-gh", "ab"] {
            assert!(is_legal_reference(reference), "{reference}");
        }
        for reference in ["", "a", "Terms", "1terms", "terms of service", "-terms"] {
            assert!(!is_legal_reference(reference), "{reference}");
        }
        assert!(is_legal_reference(&"a".repeat(60)));
        assert!(!is_legal_reference(&"a".repeat(61)));
    }

    #[test]
    fn words_are_trimmed_and_bounded() {
        let mut problems = Problems::new();
        let mut given = words();
        given.title = "  Terms of service ".into();
        given.body = "\n  Paragraph one.\n\nParagraph two.  \n".into();
        let saved = checked(given, &mut problems);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(saved.title, "Terms of service");
        assert_eq!(saved.body, "Paragraph one.\n\nParagraph two.");

        let mut problems = Problems::new();
        checked(
            Words {
                title: "x".repeat(LONGEST_TITLE + 1),
                body: "  \n ".into(),
                change_summary: String::new(),
                acceptance: "always".into(),
            },
            &mut problems,
        );
        problems.sort_unstable();
        assert_eq!(
            problems,
            [
                ("acceptance", "NOT_VALID"),
                ("body", "REQUIRED"),
                ("changeSummary", "REQUIRED"),
                ("title", "TOO_LONG"),
            ]
        );
    }

    #[test]
    fn differences_name_the_body_without_copying_it() {
        let before = words();
        let mut after = words();
        after.body = "Paragraph one, changed.".into();
        after.acceptance = "none".into();
        assert_eq!(
            differences(&before, &after),
            json!({
                "body": { "changed": true },
                "acceptance": { "from": "account", "to": "none" },
            })
        );
        assert_eq!(differences(&before, &before), json!({}));
    }

    #[test]
    fn the_newest_started_version_is_in_force() {
        let (a, b, c) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
        let now = datetime!(2027-03-01 12:00 UTC);
        let published = [
            (b, datetime!(2027-02-01 00:00 UTC)),
            (a, datetime!(2027-01-01 00:00 UTC)),
            (c, datetime!(2027-04-01 00:00 UTC)),
        ];
        assert_eq!(
            states_at(&published, now),
            [(b, "in_force"), (a, "superseded"), (c, "scheduled")]
        );
        assert_eq!(
            states_at(&published, datetime!(2026-12-01 00:00 UTC)),
            [(b, "scheduled"), (a, "scheduled"), (c, "scheduled")]
        );
        assert!(states_at(&[], now).is_empty());
    }
}
