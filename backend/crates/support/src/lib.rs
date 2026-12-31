//! Support cases, as the person who asks sees them (P005 §27, P04-M7 part 1, D-329).
//!
//! A case belongs to the account that opened it, optionally about one workspace that
//! account is an active member of, whatever that workspace's state. Only that person and
//! staff see it. The person opens a case with a first message, reads what Tick'Events
//! support replied, writes again, and may close it. Staff work in the console, through
//! the staff crate, which takes its rules from here: which move may follow which status
//! is decided in this file and nowhere else.
//!
//! Internal notes and the status history are never read here: the application login
//! cannot read the notes at all, and the person only adds to the history.

use std::sync::Arc;

use sqlx::{PgConnection, PgPool};
use thiserror::Error;
use tickevents_core::{
    clock::Clock,
    id::{IdSource, UserId},
};
use tickevents_limits::{Decision, Limiter, Quota};
use tickevents_tenancy::UserTx;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

/// What a case may be about now. Events, tickets, payments, refunds, admission and
/// settlements are added by the phases that build them.
pub const CATEGORIES: [&str; 6] = [
    "account_access",
    "verification",
    "commercial",
    "technical",
    "security",
    "general",
];

/// The statuses of P005 §27.
pub const STATUSES: [&str; 8] = [
    "open",
    "assigned",
    "in_progress",
    "awaiting_customer",
    "awaiting_internal_review",
    "resolved",
    "closed",
    "reopened",
];

/// Set by staff; every case opens as normal.
pub const PRIORITIES: [&str; 4] = ["low", "normal", "high", "urgent"];

/// The moves staff make on a case, besides replying and writing notes.
pub const STAFF_STEPS: [&str; 8] = [
    "assigned",
    "started",
    "awaiting_customer",
    "awaiting_review",
    "resolved",
    "reopened",
    "closed",
    "priority",
];

/// The longest subject.
pub const LONGEST_SUBJECT: usize = 150;
/// The longest message or note.
pub const LONGEST_MESSAGE: usize = 5000;
/// The longest resolution summary.
pub const LONGEST_SUMMARY: usize = 2000;

/// Cases a person may open in a day, so that a script cannot fill the queue.
const OPEN: Quota = Quota {
    scope: "support.open",
    limit: 10,
    per: Duration::DAY,
};

/// Messages a person may write in a day.
const WRITE: Quota = Quota {
    scope: "support.message",
    limit: 100,
    per: Duration::DAY,
};

/// Entries in one page of the person's cases.
pub const PAGE: usize = 50;

/// Whether a case still needs work: neither resolved nor closed.
pub fn is_active(status: &str) -> bool {
    STATUSES.contains(&status) && !matches!(status, "resolved" | "closed")
}

/// Where a staff step leads from a status, or nowhere when it may not be taken.
/// `assignee` is who has the case after the step.
pub fn staff_next(status: &str, step: &str, assignee: Option<Uuid>) -> Option<&'static str> {
    let status = STATUSES.into_iter().find(|known| *known == status)?;
    match step {
        "assigned" if is_active(status) => Some(match (status, assignee) {
            ("open" | "reopened", Some(_)) => "assigned",
            ("assigned", None) => "open",
            _ => status,
        }),
        "started"
            if matches!(
                status,
                "open" | "assigned" | "reopened" | "awaiting_customer" | "awaiting_internal_review"
            ) =>
        {
            Some("in_progress")
        }
        "awaiting_customer"
            if matches!(
                status,
                "open" | "assigned" | "in_progress" | "reopened" | "awaiting_internal_review"
            ) =>
        {
            Some("awaiting_customer")
        }
        "awaiting_review"
            if matches!(
                status,
                "open" | "assigned" | "in_progress" | "reopened" | "awaiting_customer"
            ) =>
        {
            Some("awaiting_internal_review")
        }
        "resolved" if is_active(status) => Some("resolved"),
        "reopened" if status == "resolved" => Some("reopened"),
        "closed" | "priority" if status != "closed" => {
            Some(if step == "closed" { "closed" } else { status })
        }
        _ => None,
    }
}

/// The steps staff may take on a case at this status.
pub fn staff_steps(status: &str) -> Vec<&'static str> {
    STAFF_STEPS
        .into_iter()
        .filter(|step| staff_next(status, step, None).is_some())
        .collect()
}

/// Where a reply from staff leads: to awaiting the customer when they ask for it and the
/// case is active, otherwise nowhere new. None for a closed case.
pub fn staff_reply_next(status: &str, await_customer: bool) -> Option<&'static str> {
    let status = STATUSES.into_iter().find(|known| *known == status)?;
    match status {
        "closed" => None,
        _ if await_customer && is_active(status) => Some("awaiting_customer"),
        _ => Some(status),
    }
}

/// Where a reply from the person leads: a resolved case opens again, and a case that
/// waited for them goes back to whoever has it. None for a closed case.
pub fn requester_reply_next(status: &str, assigned: bool) -> Option<&'static str> {
    let status = STATUSES.into_iter().find(|known| *known == status)?;
    match status {
        "closed" => None,
        "resolved" => Some("reopened"),
        "awaiting_customer" if assigned => Some("in_progress"),
        "awaiting_customer" => Some("open"),
        _ => Some(status),
    }
}

#[derive(Debug, Error)]
pub enum SupportError {
    /// Unknown, or not the person's. Callers must not tell them apart.
    #[error("Not found")]
    NotFound,
    /// Staff ask each other, in the console, not here.
    #[error("This is a staff account")]
    Staff,
    /// Each field that cannot be accepted, with a code for the client.
    #[error("Not valid")]
    Invalid(Vec<(&'static str, &'static str)>),
    /// Someone else changed it since it was read.
    #[error("Changed in the meantime")]
    Stale,
    #[error("Too many attempts")]
    TooMany(Duration),
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// One of the person's cases.
#[derive(Debug, Clone)]
pub struct OwnCase {
    pub id: Uuid,
    pub number: i64,
    pub workspace_id: Option<Uuid>,
    /// None when the person no longer belongs to it.
    pub workspace_name: Option<String>,
    pub category: String,
    pub subject: String,
    pub status: String,
    /// What staff wrote when they resolved it.
    pub resolution: Option<String>,
    pub resolved_at: Option<OffsetDateTime>,
    pub closed_at: Option<OffsetDateTime>,
    pub version: i32,
    pub opened_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// A message in one of the person's cases. Staff sign as Tick'Events support.
#[derive(Debug, Clone)]
pub struct OwnMessage {
    pub id: Uuid,
    pub from_staff: bool,
    pub body: String,
    pub sent_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct OwnCasePage {
    pub items: Vec<OwnCase>,
    pub total: i64,
}

/// A case with its messages, oldest first.
#[derive(Debug, Clone)]
pub struct OwnCaseDetail {
    pub case: OwnCase,
    pub messages: Vec<OwnMessage>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NewCase<'a> {
    pub category: Option<&'a str>,
    pub subject: Option<&'a str>,
    /// The first message.
    pub body: Option<&'a str>,
    pub workspace: Option<Uuid>,
}

type Problems = Vec<(&'static str, &'static str)>;

/// Words as they will be stored, or why not: required, at most `longest` characters.
pub fn words_or<'a>(
    problems: &mut Problems,
    field: &'static str,
    text: Option<&'a str>,
    longest: usize,
) -> Option<&'a str> {
    match text.map(str::trim).filter(|text| !text.is_empty()) {
        None => {
            problems.push((field, "REQUIRED"));
            None
        }
        Some(text) if text.chars().count() > longest => {
            problems.push((field, "TOO_LONG"));
            None
        }
        Some(text) => Some(text),
    }
}

fn problems_or(mut problems: Problems) -> Result<(), SupportError> {
    problems.sort_unstable();
    problems.dedup();
    if problems.is_empty() {
        Ok(())
    } else {
        Err(SupportError::Invalid(problems))
    }
}

pub struct Support {
    pool: PgPool,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdSource>,
    limiter: Limiter,
}

impl Support {
    pub fn new(
        pool: PgPool,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdSource>,
        limiter: Limiter,
    ) -> Self {
        Self {
            pool,
            clock,
            ids,
            limiter,
        }
    }

    /// A transaction of a person who is not staff.
    async fn begin(&self, user: UserId) -> Result<UserTx, SupportError> {
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let staff = sqlx::query_scalar!("SELECT is_staff FROM users WHERE id = $1", user.0)
            .fetch_optional(tx.connection())
            .await?;
        match staff {
            Some(false) => Ok(tx),
            Some(true) => Err(SupportError::Staff),
            None => Err(SupportError::NotFound),
        }
    }

    async fn use_quota(&self, quota: Quota, user: UserId) -> Result<(), SupportError> {
        match self
            .limiter
            .take(quota, &user.0.to_string(), self.clock.now())
            .await?
        {
            Decision::Allowed => Ok(()),
            Decision::Refused { retry_after } => Err(SupportError::TooMany(retry_after)),
        }
    }

    /// The person's cases, most recently changed first, a page at a time.
    pub async fn cases(&self, user: UserId, page: u32) -> Result<OwnCasePage, SupportError> {
        let mut tx = self.begin(user).await?;
        let offset = i64::from(page.max(1) - 1) * PAGE as i64;
        let (items, total) = own_cases(tx.connection(), None, offset).await?;
        tx.commit().await?;
        Ok(OwnCasePage { items, total })
    }

    /// One of the person's cases with its messages.
    pub async fn case(&self, user: UserId, id: Uuid) -> Result<OwnCaseDetail, SupportError> {
        let mut tx = self.begin(user).await?;
        let case = own_cases(tx.connection(), Some(id), 0)
            .await?
            .0
            .pop()
            .ok_or(SupportError::NotFound)?;
        let messages = sqlx::query!(
            r#"SELECT id, from_staff, body, sent_at FROM support_case_messages
                WHERE case_id = $1 ORDER BY sent_at, id"#,
            id,
        )
        .fetch_all(tx.connection())
        .await?
        .into_iter()
        .map(|row| OwnMessage {
            id: row.id,
            from_staff: row.from_staff,
            body: row.body,
            sent_at: row.sent_at,
        })
        .collect();
        tx.commit().await?;
        Ok(OwnCaseDetail { case, messages })
    }

    /// Opens a case with its first message. Answers its id.
    pub async fn open(&self, user: UserId, new: NewCase<'_>) -> Result<Uuid, SupportError> {
        let mut tx = self.begin(user).await?;
        let mut problems = Problems::new();
        let category = match new.category.map(str::trim) {
            None | Some("") => {
                problems.push(("category", "REQUIRED"));
                None
            }
            Some(category) => CATEGORIES
                .into_iter()
                .find(|known| *known == category)
                .or_else(|| {
                    problems.push(("category", "NOT_VALID"));
                    None
                }),
        };
        let subject = words_or(&mut problems, "subject", new.subject, LONGEST_SUBJECT);
        let body = words_or(&mut problems, "body", new.body, LONGEST_MESSAGE);
        if let Some(workspace) = new.workspace {
            let member = sqlx::query_scalar!(
                r#"SELECT EXISTS (SELECT 1 FROM memberships
                                   WHERE tenant_id = $1 AND user_id = $2
                                     AND status = 'active') AS "member!""#,
                workspace,
                user.0,
            )
            .fetch_one(tx.connection())
            .await?;
            if !member {
                problems.push(("workspaceId", "NOT_FOUND"));
            }
        }
        problems_or(problems)?;
        let (Some(category), Some(subject), Some(body)) = (category, subject, body) else {
            return Err(SupportError::Invalid(vec![("body", "REQUIRED")]));
        };
        self.use_quota(OPEN, user).await?;
        let (id, now) = (self.ids.next_id(), self.clock.now());
        sqlx::query!(
            "INSERT INTO support_cases
                 (id, requester_id, workspace_id, category, subject, opened_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $6)",
            id,
            user.0,
            new.workspace,
            category,
            subject,
            now,
        )
        .execute(tx.connection())
        .await?;
        add_message(tx.connection(), self.ids.next_id(), id, user, body, now).await?;
        add_event(
            tx.connection(),
            self.ids.next_id(),
            id,
            ("opened", None, "open"),
            user,
            now,
        )
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Writes again in one of the person's cases. A resolved case opens again.
    pub async fn reply(
        &self,
        user: UserId,
        id: Uuid,
        version: i32,
        body: Option<&str>,
    ) -> Result<(), SupportError> {
        let mut tx = self.begin(user).await?;
        let mut problems = Problems::new();
        let body = words_or(&mut problems, "body", body, LONGEST_MESSAGE);
        problems_or(problems)?;
        let held = held(tx.connection(), id).await?;
        if held.version != version {
            return Err(SupportError::Stale);
        }
        let Some(next) = requester_reply_next(&held.status, held.assigned) else {
            return Err(SupportError::Invalid(vec![("status", "CLOSED")]));
        };
        let Some(body) = body else {
            return Err(SupportError::Invalid(vec![("body", "REQUIRED")]));
        };
        self.use_quota(WRITE, user).await?;
        let now = self.clock.now();
        add_message(tx.connection(), self.ids.next_id(), id, user, body, now).await?;
        move_case(tx.connection(), id, version, next, None, now).await?;
        if next != held.status {
            let step = ("replied", Some(held.status.as_str()), next);
            add_event(tx.connection(), self.ids.next_id(), id, step, user, now).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Closes one of the person's cases: they need nothing more.
    pub async fn close(&self, user: UserId, id: Uuid, version: i32) -> Result<(), SupportError> {
        let mut tx = self.begin(user).await?;
        let held = held(tx.connection(), id).await?;
        if held.version != version {
            return Err(SupportError::Stale);
        }
        if held.status == "closed" {
            return Err(SupportError::Invalid(vec![("status", "CLOSED")]));
        }
        let now = self.clock.now();
        move_case(tx.connection(), id, version, "closed", Some(now), now).await?;
        let step = ("closed", Some(held.status.as_str()), "closed");
        add_event(tx.connection(), self.ids.next_id(), id, step, user, now).await?;
        tx.commit().await?;
        Ok(())
    }
}

/// What a move by the person needs to know about their case. The move itself applies
/// only at the version read here, so two moves never both apply.
struct Held {
    status: String,
    version: i32,
    assigned: bool,
}

async fn held(connection: &mut PgConnection, id: Uuid) -> Result<Held, SupportError> {
    let row = sqlx::query!(
        r#"SELECT status, version, assigned_to IS NOT NULL AS "assigned!"
             FROM support_cases WHERE id = $1"#,
        id,
    )
    .fetch_optional(connection)
    .await?
    .ok_or(SupportError::NotFound)?;
    Ok(Held {
        status: row.status,
        version: row.version,
        assigned: row.assigned,
    })
}

async fn move_case(
    connection: &mut PgConnection,
    id: Uuid,
    version: i32,
    status: &str,
    closed_at: Option<OffsetDateTime>,
    now: OffsetDateTime,
) -> Result<(), SupportError> {
    let moved = sqlx::query!(
        "UPDATE support_cases
            SET status = $3, closed_at = $4, version = version + 1, updated_at = $5
          WHERE id = $1 AND version = $2",
        id,
        version,
        status,
        closed_at,
        now,
    )
    .execute(connection)
    .await?;
    if moved.rows_affected() == 1 {
        Ok(())
    } else {
        Err(SupportError::Stale)
    }
}

async fn add_message(
    connection: &mut PgConnection,
    id: Uuid,
    case: Uuid,
    user: UserId,
    body: &str,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO support_case_messages (id, case_id, author_id, from_staff, body, sent_at)
         VALUES ($1, $2, $3, false, $4, $5)",
        id,
        case,
        user.0,
        body,
        now,
    )
    .execute(connection)
    .await?;
    Ok(())
}

async fn add_event(
    connection: &mut PgConnection,
    id: Uuid,
    case: Uuid,
    (action, from, to): (&str, Option<&str>, &str),
    user: UserId,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO support_case_events
             (id, case_id, action, from_status, to_status, taken_by, taken_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        id,
        case,
        action,
        from,
        to,
        user.0,
        now,
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// The person's cases, or one of them, with the count of all.
async fn own_cases(
    connection: &mut PgConnection,
    one: Option<Uuid>,
    offset: i64,
) -> Result<(Vec<OwnCase>, i64), sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT c.id, c.number, c.workspace_id, t.name AS "workspace_name?", c.category,
                  c.subject, c.status, c.resolution, c.resolved_at, c.closed_at, c.version,
                  c.opened_at, c.updated_at, count(*) OVER () AS "total!"
             FROM support_cases c
             LEFT JOIN tenants t ON t.id = c.workspace_id
            WHERE $1::uuid IS NULL OR c.id = $1
            ORDER BY c.updated_at DESC, c.id DESC
            LIMIT $2 OFFSET $3"#,
        one,
        PAGE as i64,
        offset,
    )
    .fetch_all(connection)
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    let items = rows
        .into_iter()
        .map(|row| OwnCase {
            id: row.id,
            number: row.number,
            workspace_id: row.workspace_id,
            workspace_name: row.workspace_name,
            category: row.category,
            subject: row.subject,
            status: row.status,
            resolution: row.resolution,
            resolved_at: row.resolved_at,
            closed_at: row.closed_at,
            version: row.version,
            opened_at: row.opened_at,
            updated_at: row.updated_at,
        })
        .collect();
    Ok((items, total))
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::{
        STAFF_STEPS, STATUSES, requester_reply_next, staff_next, staff_reply_next, staff_steps,
    };

    #[test]
    fn naming_someone_moves_only_an_open_case() {
        let someone = Some(Uuid::nil());
        assert_eq!(staff_next("open", "assigned", someone), Some("assigned"));
        assert_eq!(
            staff_next("reopened", "assigned", someone),
            Some("assigned")
        );
        assert_eq!(staff_next("assigned", "assigned", None), Some("open"));
        assert_eq!(
            staff_next("in_progress", "assigned", someone),
            Some("in_progress")
        );
        assert_eq!(staff_next("resolved", "assigned", someone), None);
        assert_eq!(staff_next("closed", "assigned", someone), None);
    }

    #[test]
    fn a_closed_case_takes_no_step() {
        for step in STAFF_STEPS {
            assert_eq!(staff_next("closed", step, None), None, "{step}");
        }
        assert_eq!(staff_reply_next("closed", false), None);
        assert_eq!(requester_reply_next("closed", true), None);
        assert!(staff_steps("closed").is_empty());
    }

    #[test]
    fn resolving_reopening_and_closing() {
        for status in STATUSES {
            let active = !matches!(status, "resolved" | "closed");
            assert_eq!(
                staff_next(status, "resolved", None).is_some(),
                active,
                "{status}"
            );
            assert_eq!(
                staff_next(status, "closed", None).is_some(),
                status != "closed",
                "{status}"
            );
        }
        assert_eq!(staff_next("resolved", "reopened", None), Some("reopened"));
        assert_eq!(staff_next("in_progress", "reopened", None), None);
        assert_eq!(staff_steps("resolved"), ["reopened", "closed", "priority"]);
    }

    #[test]
    fn replies_move_the_case_to_whoever_must_act() {
        assert_eq!(
            staff_reply_next("in_progress", true),
            Some("awaiting_customer")
        );
        assert_eq!(staff_reply_next("in_progress", false), Some("in_progress"));
        assert_eq!(staff_reply_next("resolved", true), Some("resolved"));
        assert_eq!(
            requester_reply_next("awaiting_customer", true),
            Some("in_progress")
        );
        assert_eq!(
            requester_reply_next("awaiting_customer", false),
            Some("open")
        );
        assert_eq!(requester_reply_next("resolved", false), Some("reopened"));
        assert_eq!(requester_reply_next("assigned", true), Some("assigned"));
        assert_eq!(requester_reply_next("unknown", true), None);
    }
}
