//! Published legal documents and their acceptance (P005 §32, P04-M6 part 2, D-326).
//!
//! Staff write and publish documents in the console (D-325). This crate is what
//! everyone else sees: the published versions, which one is in force for each document,
//! and which of them an account must accept. A version is in force from its start until
//! the next version of its document starts. An account must accept the version in force
//! of each document written for everyone or for organizers that asks an account to
//! accept it, and, for a document of one country, only when the account names that
//! country. Accepting records the account, the version, the moment and the way; nothing
//! changes or removes it afterwards.
//!
//! Read these inside any transaction: published versions are readable by everyone, and
//! an acceptance only by its own account and by staff.

use std::collections::HashSet;
use std::sync::Arc;

use sqlx::{PgConnection, PgPool};
use tickevents_core::clock::Clock;
use tickevents_core::id::{IdSource, UserId};
use time::OffsetDateTime;
use uuid::Uuid;

/// One published version, without its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub document_id: Uuid,
    pub reference: String,
    /// One of the kinds of D-325, such as `terms_of_service`.
    pub kind: String,
    /// `everyone`, `organizers` or `attendees`.
    pub audience: String,
    /// The one country it applies to, if it is not for everywhere.
    pub country: Option<String>,
    pub version_id: Uuid,
    pub number: i32,
    pub title: String,
    pub change_summary: String,
    /// `none`, `account` or `workspace`.
    pub acceptance: String,
    pub effective_from: OffsetDateTime,
}

/// One published version with its words: plain text, a blank line between paragraphs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub summary: Summary,
    pub body: String,
}

/// A document as the public sees it at a moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    /// The version in force, if one has started.
    pub current: Option<Text>,
    /// Versions published to start later, soonest first.
    pub upcoming: Vec<Summary>,
    /// Versions that applied before the current one, newest first.
    pub earlier: Vec<Summary>,
}

/// How an acceptance was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// On the form that creates the account.
    Registration,
    /// When asked later, because a version came into force that the account had not
    /// accepted.
    Prompt,
}

impl Way {
    pub fn key(self) -> &'static str {
        match self {
            Self::Registration => "registration",
            Self::Prompt => "prompt",
        }
    }
}

/// Why the versions sent cannot be accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// A version that must be accepted is not among them.
    Missing,
    /// One of them is not a version that is asked for now: unknown, not in force any
    /// more, or not one an account accepts. The reader should load the texts again.
    NotAskedFor,
}

impl Refusal {
    pub fn code(self) -> &'static str {
        match self {
            Self::Missing => "REQUIRED",
            Self::NotAskedFor => "OUT_OF_DATE",
        }
    }
}

/// The published documents as anyone reads them, signed in or not.
pub struct Legal {
    pool: PgPool,
    clock: Arc<dyn Clock>,
}

impl Legal {
    pub fn new(pool: PgPool, clock: Arc<dyn Clock>) -> Self {
        Self { pool, clock }
    }

    /// The version in force of each published document.
    pub async fn in_force(&self) -> Result<Vec<Summary>, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let versions = in_force(&mut tx, self.clock.now()).await?;
        tx.commit().await?;
        Ok(versions)
    }

    /// One document, or none if nothing of it is published.
    pub async fn document(&self, reference: &str) -> Result<Option<Document>, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let found = document(&mut tx, reference, self.clock.now()).await?;
        tx.commit().await?;
        Ok(found)
    }

    /// One published version with its words.
    pub async fn version(&self, reference: &str, number: i32) -> Result<Option<Text>, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let found = version(&mut tx, reference, number).await?;
        tx.commit().await?;
        Ok(found)
    }
}

/// Every published version, oldest first within each document.
async fn published(connection: &mut PgConnection) -> Result<Vec<Summary>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT d.id AS document_id, d.reference, d.kind, d.audience, d.country,
                  v.id AS version_id, v.number, v.title, v.change_summary, v.acceptance,
                  v.effective_from AS "effective_from!"
             FROM legal_document_versions v
             JOIN legal_documents d ON d.id = v.document_id
            WHERE v.state = 'published'
            ORDER BY d.reference, v.effective_from, v.number"#
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Summary {
            document_id: row.document_id,
            reference: row.reference,
            kind: row.kind,
            audience: row.audience,
            country: row.country,
            version_id: row.version_id,
            number: row.number,
            title: row.title,
            change_summary: row.change_summary,
            acceptance: row.acceptance,
            effective_from: row.effective_from,
        })
        .collect())
}

/// The version in force of each document at `now`: the newest that has started.
pub fn in_force_of(versions: &[Summary], now: OffsetDateTime) -> Vec<Summary> {
    let mut current: Vec<Summary> = Vec::new();
    // Sorted by document, then start: the last started one of each document wins.
    for version in versions.iter().filter(|v| v.effective_from <= now) {
        match current.last_mut() {
            Some(last) if last.document_id == version.document_id => *last = version.clone(),
            _ => current.push(version.clone()),
        }
    }
    current
}

/// Whether an account with this country must accept this version when it is in force.
fn asked_of_account(version: &Summary, country: Option<&str>) -> bool {
    version.acceptance == "account"
        && matches!(version.audience.as_str(), "everyone" | "organizers")
        && version
            .country
            .as_deref()
            .is_none_or(|c| Some(c) == country)
}

/// The version in force of each published document, without the words.
pub async fn in_force(
    connection: &mut PgConnection,
    now: OffsetDateTime,
) -> Result<Vec<Summary>, sqlx::Error> {
    Ok(in_force_of(&published(connection).await?, now))
}

/// One document by its reference, or none if nothing of it is published.
pub async fn document(
    connection: &mut PgConnection,
    reference: &str,
    now: OffsetDateTime,
) -> Result<Option<Document>, sqlx::Error> {
    let versions: Vec<Summary> = published(connection)
        .await?
        .into_iter()
        .filter(|v| v.reference == reference)
        .collect();
    if versions.is_empty() {
        return Ok(None);
    }
    let current = in_force_of(&versions, now).pop();
    let current = match current {
        Some(summary) => version(connection, reference, summary.number).await?,
        None => None,
    };
    let current_number = current.as_ref().map(|c| c.summary.number);
    let upcoming = versions
        .iter()
        .filter(|v| v.effective_from > now)
        .cloned()
        .collect();
    let mut earlier: Vec<Summary> = versions
        .into_iter()
        .filter(|v| v.effective_from <= now && Some(v.number) != current_number)
        .collect();
    earlier.reverse();
    Ok(Some(Document {
        current,
        upcoming,
        earlier,
    }))
}

/// One published version of a document with its words, whether in force, upcoming or
/// earlier.
pub async fn version(
    connection: &mut PgConnection,
    reference: &str,
    number: i32,
) -> Result<Option<Text>, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT d.id AS document_id, d.reference, d.kind, d.audience, d.country,
                  v.id AS version_id, v.number, v.title, v.change_summary, v.acceptance,
                  v.effective_from AS "effective_from!", v.body
             FROM legal_document_versions v
             JOIN legal_documents d ON d.id = v.document_id
            WHERE d.reference = $1 AND v.number = $2 AND v.state = 'published'"#,
        reference,
        number,
    )
    .fetch_optional(connection)
    .await?;
    Ok(row.map(|row| Text {
        summary: Summary {
            document_id: row.document_id,
            reference: row.reference,
            kind: row.kind,
            audience: row.audience,
            country: row.country,
            version_id: row.version_id,
            number: row.number,
            title: row.title,
            change_summary: row.change_summary,
            acceptance: row.acceptance,
            effective_from: row.effective_from,
        },
        body: row.body,
    }))
}

/// The versions in force that an account with this country must accept.
pub async fn required(
    connection: &mut PgConnection,
    now: OffsetDateTime,
    country: Option<&str>,
) -> Result<Vec<Summary>, sqlx::Error> {
    Ok(in_force(connection, now)
        .await?
        .into_iter()
        .filter(|v| asked_of_account(v, country))
        .collect())
}

/// The versions the account accepted, among those given.
async fn accepted_among(
    connection: &mut PgConnection,
    user: UserId,
    versions: &[Uuid],
) -> Result<HashSet<Uuid>, sqlx::Error> {
    let rows = sqlx::query_scalar!(
        "SELECT version_id FROM legal_acceptances WHERE user_id = $1 AND version_id = ANY($2)",
        user.0,
        versions,
    )
    .fetch_all(connection)
    .await?;
    Ok(rows.into_iter().collect())
}

/// The versions in force that the account must accept and has not. Run it in the
/// account's own transaction.
pub async fn pending(
    connection: &mut PgConnection,
    user: UserId,
    now: OffsetDateTime,
    country: Option<&str>,
) -> Result<Vec<Summary>, sqlx::Error> {
    let required = required(connection, now, country).await?;
    let ids: Vec<Uuid> = required.iter().map(|v| v.version_id).collect();
    let accepted = accepted_among(connection, user, &ids).await?;
    Ok(required
        .into_iter()
        .filter(|v| !accepted.contains(&v.version_id))
        .collect())
}

/// Checks the versions sent against those asked for. On the form that creates an
/// account, `all` is true: every version asked for must be among them. Either way,
/// each one sent must be asked for now.
pub fn check(asked: &[Summary], sent: &[Uuid], all: bool) -> Result<Vec<Summary>, Refusal> {
    let sent: HashSet<Uuid> = sent.iter().copied().collect();
    let asked_ids: HashSet<Uuid> = asked.iter().map(|v| v.version_id).collect();
    if !sent.is_subset(&asked_ids) {
        return Err(Refusal::NotAskedFor);
    }
    if (all && sent.len() != asked_ids.len()) || (!all && sent.is_empty()) {
        return Err(Refusal::Missing);
    }
    Ok(asked
        .iter()
        .filter(|v| sent.contains(&v.version_id))
        .cloned()
        .collect())
}

/// Records that the account accepted these versions, as checked by [`check`]. A version
/// it accepted before is left as it was. Answers how many are new. Run it in the
/// account's own transaction.
pub async fn record(
    connection: &mut PgConnection,
    ids: &dyn IdSource,
    user: UserId,
    versions: &[Summary],
    way: Way,
    now: OffsetDateTime,
) -> Result<u64, sqlx::Error> {
    let mut added = 0;
    for version in versions {
        added += sqlx::query!(
            "INSERT INTO legal_acceptances (id, user_id, version_id, way, accepted_at)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (user_id, version_id) DO NOTHING",
            ids.next_id(),
            user.0,
            version.version_id,
            way.key(),
            now,
        )
        .execute(&mut *connection)
        .await?
        .rows_affected();
    }
    Ok(added)
}

/// One acceptance, as the account itself or staff read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acceptance {
    pub reference: String,
    pub number: i32,
    pub title: String,
    pub way: String,
    pub accepted_at: OffsetDateTime,
}

/// What an account accepted, newest first. Its own transaction, or staff's.
pub async fn acceptances(
    connection: &mut PgConnection,
    user: UserId,
) -> Result<Vec<Acceptance>, sqlx::Error> {
    sqlx::query_as!(
        Acceptance,
        "SELECT d.reference, v.number, v.title, a.way, a.accepted_at
           FROM legal_acceptances a
           JOIN legal_document_versions v ON v.id = a.version_id
           JOIN legal_documents d ON d.id = v.document_id
          WHERE a.user_id = $1
          ORDER BY a.accepted_at DESC, d.reference",
        user.0,
    )
    .fetch_all(connection)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    fn version(document: u128, number: i32, starts: OffsetDateTime) -> Summary {
        Summary {
            document_id: Uuid::from_u128(document),
            reference: format!("doc-{document}"),
            kind: "terms_of_service".into(),
            audience: "everyone".into(),
            country: None,
            version_id: Uuid::from_u128(document * 100 + number as u128),
            number,
            title: "Terms".into(),
            change_summary: "First".into(),
            acceptance: "account".into(),
            effective_from: starts,
        }
    }

    #[test]
    fn the_newest_started_version_of_each_document_is_in_force() {
        let now = datetime!(2027-01-10 0:00 UTC);
        let versions = vec![
            version(1, 1, datetime!(2027-01-01 0:00 UTC)),
            version(1, 2, datetime!(2027-01-05 0:00 UTC)),
            version(1, 3, datetime!(2027-02-01 0:00 UTC)),
            version(2, 1, datetime!(2027-03-01 0:00 UTC)),
        ];
        let current = in_force_of(&versions, now);
        assert_eq!(current.len(), 1);
        assert_eq!(current[0].number, 2);
    }

    #[test]
    fn only_documents_for_accounts_in_their_country_are_asked_for() {
        let now = datetime!(2027-01-10 0:00 UTC);
        let mut everyone = version(1, 1, now);
        assert!(asked_of_account(&everyone, None));
        everyone.acceptance = "none".into();
        assert!(!asked_of_account(&everyone, None));
        let mut attendees = version(2, 1, now);
        attendees.audience = "attendees".into();
        assert!(!asked_of_account(&attendees, None));
        let mut country = version(3, 1, now);
        country.country = Some("KE".into());
        assert!(!asked_of_account(&country, None));
        assert!(!asked_of_account(&country, Some("UG")));
        assert!(asked_of_account(&country, Some("KE")));
        let mut workspace = version(4, 1, now);
        workspace.acceptance = "workspace".into();
        assert!(!asked_of_account(&workspace, None));
    }

    #[test]
    fn registration_needs_every_version_and_nothing_else() {
        let now = datetime!(2027-01-10 0:00 UTC);
        let asked = vec![version(1, 1, now), version(2, 1, now)];
        let both = [asked[0].version_id, asked[1].version_id];
        assert_eq!(check(&asked, &both, true).map(|v| v.len()), Ok(2));
        assert_eq!(check(&asked, &both[..1], true), Err(Refusal::Missing));
        let stale = [both[0], both[1], Uuid::from_u128(999)];
        assert_eq!(check(&asked, &stale, true), Err(Refusal::NotAskedFor));
        assert_eq!(check(&[], &[], true), Ok(vec![]));
    }

    #[test]
    fn a_prompt_takes_some_but_not_none() {
        let now = datetime!(2027-01-10 0:00 UTC);
        let asked = vec![version(1, 1, now), version(2, 1, now)];
        assert_eq!(
            check(&asked, &[asked[1].version_id], false).map(|v| v[0].number),
            Ok(1)
        );
        assert_eq!(check(&asked, &[], false), Err(Refusal::Missing));
        assert_eq!(
            check(&asked, &[Uuid::from_u128(7)], false),
            Err(Refusal::NotAskedFor)
        );
    }
}
