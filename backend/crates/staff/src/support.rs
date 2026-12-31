//! The support queue (P005 §27, P04-M7 part 1, D-329).
//!
//! Staff with `platform.support.manage` read every case, reply to the person who asked,
//! write internal notes for each other, name who has a case, and change its priority and
//! status. Which move may follow which comes from the support crate, the one place that
//! decides it; the database applies a move only to the status and version it was
//! decided on. Every step is recorded in platform history with its reason, never with
//! the words of a message or a note. Staff see the person's name and the workspace's
//! name and state, and nothing else of either: support access to a workspace's data
//! (§28) is not built.

use serde_json::json;
use sqlx::PgConnection;
use tickevents_core::id::UserId;
use tickevents_support::{
    CATEGORIES, LONGEST_MESSAGE, LONGEST_SUMMARY, PRIORITIES, STAFF_STEPS, STATUSES, staff_next,
    staff_reply_next, staff_steps, words_or,
};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    Actor, PAGE, Permission, Reviewer, Staff, StaffError, case::Assigned, case::staff_holding,
    typed,
};

/// What platform history calls a case.
const CASE: &str = "support_case";

type Problems = Vec<(&'static str, &'static str)>;

#[derive(Debug, Clone, Copy, Default)]
pub struct SupportQuery<'a> {
    /// One of the statuses, or `active` for every one not resolved or closed.
    pub status: Option<&'a str>,
    pub category: Option<&'a str>,
    pub priority: Option<&'a str>,
    pub assigned: Assigned,
    /// Words in the subject, or the reference.
    pub words: Option<&'a str>,
    /// From 1.
    pub page: u32,
}

/// One case as the queue shows it.
#[derive(Debug, Clone)]
pub struct SupportRow {
    pub id: Uuid,
    pub number: i64,
    pub requester_id: Uuid,
    pub requester_name: String,
    pub workspace_id: Option<Uuid>,
    pub workspace_name: Option<String>,
    pub workspace_status: Option<String>,
    pub category: String,
    pub subject: String,
    pub priority: String,
    pub status: String,
    pub assigned_to: Option<Uuid>,
    pub assigned_name: Option<String>,
    pub resolution: Option<String>,
    pub resolved_at: Option<OffsetDateTime>,
    pub closed_at: Option<OffsetDateTime>,
    pub version: i32,
    pub opened_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct SupportPage {
    pub items: Vec<SupportRow>,
    pub total: i64,
}

/// A message between the person and staff. Staff see who wrote it.
#[derive(Debug, Clone)]
pub struct SupportMessage {
    pub id: Uuid,
    pub from_staff: bool,
    pub author_name: String,
    pub body: String,
    pub sent_at: OffsetDateTime,
}

/// What staff wrote for each other.
#[derive(Debug, Clone)]
pub struct SupportNote {
    pub id: Uuid,
    pub author_name: String,
    pub body: String,
    pub written_at: OffsetDateTime,
}

/// One change of status, assignee or priority.
#[derive(Debug, Clone)]
pub struct SupportEvent {
    pub id: Uuid,
    pub action: String,
    pub from_status: Option<String>,
    pub to_status: String,
    pub assigned_to: Option<Uuid>,
    pub assigned_name: Option<String>,
    pub from_priority: Option<String>,
    pub to_priority: Option<String>,
    pub reason: Option<String>,
    pub taken_by_name: String,
    pub taken_at: OffsetDateTime,
}

/// A case with everything staff see of it, and the steps they may take now.
#[derive(Debug, Clone)]
pub struct SupportProfile {
    pub case: SupportRow,
    pub messages: Vec<SupportMessage>,
    pub notes: Vec<SupportNote>,
    pub events: Vec<SupportEvent>,
    pub allowed: Vec<&'static str>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SupportStepInput<'a> {
    pub version: i32,
    pub step: Option<&'a str>,
    /// For `assigned`: none takes whoever has it off.
    pub assignee: Option<Uuid>,
    /// For `priority`.
    pub priority: Option<&'a str>,
    /// For `resolved`: what the person reads.
    pub resolution: Option<&'a str>,
    /// For everyone at SyncScore; needed to close.
    pub reason: Option<&'a str>,
}

fn problems_or(mut problems: Problems) -> Result<(), StaffError> {
    problems.sort_unstable();
    problems.dedup();
    if problems.is_empty() {
        Ok(())
    } else {
        Err(StaffError::Invalid(problems))
    }
}

/// One of `known`, or a problem with `field`.
fn one_of(
    problems: &mut Problems,
    field: &'static str,
    value: Option<&str>,
    known: &[&'static str],
) -> Option<&'static str> {
    let value = value.map(str::trim).filter(|value| !value.is_empty())?;
    let found = known.iter().copied().find(|known| *known == value);
    if found.is_none() {
        problems.push((field, "NOT_VALID"));
    }
    found
}

impl Staff {
    /// The queue, most recently changed first, a page at a time.
    pub async fn support_cases(
        &self,
        user: UserId,
        query: SupportQuery<'_>,
    ) -> Result<SupportPage, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::SupportManage)).await?;
        let mut problems = Problems::new();
        let mut statuses = STATUSES.to_vec();
        statuses.push("active");
        let status = one_of(&mut problems, "status", query.status, &statuses);
        let category = one_of(&mut problems, "category", query.category, &CATEGORIES);
        let priority = one_of(&mut problems, "priority", query.priority, &PRIORITIES);
        problems_or(problems)?;
        let words = query
            .words
            .map(str::trim)
            .filter(|words| !words.is_empty())
            .map(|words| words.chars().take(100).collect::<String>());
        let page = query.page.max(1);
        let offset = i32::try_from((page - 1) as usize * PAGE).unwrap_or(i32::MAX);
        let filter = Filter {
            one: None,
            status,
            category,
            priority,
            assignee: (query.assigned == Assigned::Me).then_some(user.0),
            unassigned: query.assigned == Assigned::Nobody,
            words: words.as_deref(),
            offset,
        };
        let (items, total) = support_rows(tx.connection(), filter).await?;
        tx.commit().await?;
        Ok(SupportPage { items, total })
    }

    /// One case with its messages, notes and history.
    pub async fn support_case(&self, user: UserId, id: Uuid) -> Result<SupportProfile, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::SupportManage)).await?;
        let case = one_case(tx.connection(), id).await?;
        let connection = tx.connection();
        let messages = sqlx::query!(
            r#"SELECT id AS "id!", from_staff AS "from_staff!", author_name AS "author_name!",
                      body AS "body!", sent_at AS "sent_at!"
                 FROM console_support_case_messages($1)"#,
            id
        )
        .fetch_all(&mut *connection)
        .await?
        .into_iter()
        .map(|row| SupportMessage {
            id: row.id,
            from_staff: row.from_staff,
            author_name: row.author_name,
            body: row.body,
            sent_at: row.sent_at,
        })
        .collect();
        let notes = sqlx::query!(
            r#"SELECT id AS "id!", author_name AS "author_name!", body AS "body!",
                      written_at AS "written_at!"
                 FROM console_support_case_notes($1)"#,
            id
        )
        .fetch_all(&mut *connection)
        .await?
        .into_iter()
        .map(|row| SupportNote {
            id: row.id,
            author_name: row.author_name,
            body: row.body,
            written_at: row.written_at,
        })
        .collect();
        let events = sqlx::query!(
            r#"SELECT id AS "id!", action AS "action!", from_status, to_status AS "to_status!",
                      assigned_to, assigned_name, from_priority, to_priority, reason,
                      taken_by_name AS "taken_by_name!", taken_at AS "taken_at!"
                 FROM console_support_case_events($1)"#,
            id
        )
        .fetch_all(&mut *connection)
        .await?
        .into_iter()
        .map(|row| SupportEvent {
            id: row.id,
            action: row.action,
            from_status: row.from_status,
            to_status: row.to_status,
            assigned_to: row.assigned_to,
            assigned_name: row.assigned_name,
            from_priority: row.from_priority,
            to_priority: row.to_priority,
            reason: row.reason,
            taken_by_name: row.taken_by_name,
            taken_at: row.taken_at,
        })
        .collect();
        tx.commit().await?;
        let allowed = staff_steps(&case.status);
        Ok(SupportProfile {
            case,
            messages,
            notes,
            events,
            allowed,
        })
    }

    /// Staff who may take a case now.
    pub async fn support_agents(&self, user: UserId) -> Result<Vec<Reviewer>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::SupportManage)).await?;
        let found = staff_holding(tx.connection(), Permission::SupportManage).await?;
        tx.commit().await?;
        Ok(found)
    }

    /// Takes one step on a case: names who has it, starts work, waits for the person or
    /// for an internal review, resolves, reopens, closes, or changes the priority.
    pub async fn step_support_case(
        &self,
        actor: Actor,
        id: Uuid,
        input: SupportStepInput<'_>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::SupportManage))
            .await?;
        let mut problems = Problems::new();
        let step = match input.step.map(str::trim) {
            None | Some("") => {
                problems.push(("step", "REQUIRED"));
                ""
            }
            Some(step) => STAFF_STEPS
                .into_iter()
                .find(|known| *known == step)
                .unwrap_or_else(|| {
                    problems.push(("step", "NOT_VALID"));
                    ""
                }),
        };
        let reason = match typed("reason", input.reason, step == "closed") {
            Ok(reason) => reason,
            Err(StaffError::Invalid(mut more)) => {
                problems.append(&mut more);
                None
            }
            Err(error) => return Err(error),
        };
        let resolution = if step == "resolved" {
            words_or(
                &mut problems,
                "resolution",
                input.resolution,
                LONGEST_SUMMARY,
            )
        } else {
            None
        };
        let priority = if step == "priority" {
            let chosen = one_of(&mut problems, "priority", input.priority, &PRIORITIES);
            if chosen.is_none() && input.priority.is_none_or(|p| p.trim().is_empty()) {
                problems.push(("priority", "REQUIRED"));
            }
            chosen
        } else {
            None
        };
        problems_or(problems)?;
        let case = one_case(tx.connection(), id).await?;
        if case.version != input.version {
            return Err(StaffError::Stale);
        }
        let assignee = match step {
            "assigned" => {
                if let Some(chosen) = input.assignee
                    && !staff_holding(tx.connection(), Permission::SupportManage)
                        .await?
                        .iter()
                        .any(|agent| agent.id == chosen)
                {
                    return Err(StaffError::Invalid(vec![("assigneeId", "NOT_AN_AGENT")]));
                }
                if input.assignee == case.assigned_to {
                    return Err(StaffError::Invalid(vec![("assigneeId", "UNCHANGED")]));
                }
                input.assignee
            }
            // Whoever starts work takes the case, unless someone has it already.
            "started" => case.assigned_to.or(Some(actor.user.0)),
            _ => case.assigned_to,
        };
        let Some(next) = staff_next(&case.status, step, assignee) else {
            return Err(StaffError::Invalid(vec![("step", "NOT_ALLOWED")]));
        };
        let next_priority = priority.unwrap_or(&case.priority);
        if step == "priority" && next_priority == case.priority {
            return Err(StaffError::Invalid(vec![("priority", "UNCHANGED")]));
        }
        let now = self.clock.now();
        let answer = sqlx::query_scalar!(
            "SELECT console_step_support_case($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11,
                                              $12, $13)",
            id,
            case.version,
            case.status,
            step,
            next,
            assignee,
            next_priority,
            resolution,
            reason,
            actor.user.0,
            self.ids.next_id(),
            now,
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await?;
        settled(answer.as_deref())?;
        let mut changes = json!({
            "number": case.number,
            "status": { "from": case.status, "to": next },
        });
        if assignee != case.assigned_to {
            changes["assignee"] = json!({ "from": case.assigned_to, "to": assignee });
        }
        if next_priority != case.priority {
            changes["priority"] = json!({ "from": case.priority, "to": next_priority });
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

    /// Replies to the person, who reads it signed as Tick'Events support and gets an
    /// email that names the case. Waits for them afterwards when asked to.
    pub async fn reply_support_case(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        body: Option<&str>,
        await_customer: bool,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::SupportManage))
            .await?;
        let mut problems = Problems::new();
        let body = words_or(&mut problems, "body", body, LONGEST_MESSAGE);
        problems_or(problems)?;
        let case = one_case(tx.connection(), id).await?;
        if case.version != version {
            return Err(StaffError::Stale);
        }
        let (Some(next), Some(body)) = (staff_reply_next(&case.status, await_customer), body)
        else {
            return Err(StaffError::Invalid(vec![("status", "CLOSED")]));
        };
        let answer = sqlx::query_scalar!(
            "SELECT console_reply_support_case($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
            id,
            case.version,
            case.status,
            next,
            body,
            actor.user.0,
            self.ids.next_id(),
            self.ids.next_id(),
            self.clock.now(),
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await?;
        settled(answer.as_deref())?;
        let event = crate::Event {
            action: "support.replied",
            target_kind: CASE,
            target_id: id,
            reason: None,
            changes: json!({
                "number": case.number,
                "status": { "from": case.status, "to": next },
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Writes a note for other staff, in any status. The person never sees it.
    pub async fn note_support_case(
        &self,
        actor: Actor,
        id: Uuid,
        body: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::SupportManage))
            .await?;
        let mut problems = Problems::new();
        let body = words_or(&mut problems, "body", body, LONGEST_MESSAGE);
        problems_or(problems)?;
        let Some(body) = body else {
            return Err(StaffError::Invalid(vec![("body", "REQUIRED")]));
        };
        let case = one_case(tx.connection(), id).await?;
        let answer = sqlx::query_scalar!(
            "SELECT console_note_support_case($1, $2, $3, $4, $5)",
            id,
            body,
            actor.user.0,
            self.ids.next_id(),
            self.clock.now(),
        )
        .fetch_one(tx.connection())
        .await?;
        settled(answer.as_deref())?;
        let event = crate::Event {
            action: "support.noted",
            target_kind: CASE,
            target_id: id,
            reason: None,
            changes: json!({ "number": case.number }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }
}

/// What a console function answered, as an error unless it was done.
fn settled(answer: Option<&str>) -> Result<(), StaffError> {
    match answer {
        Some("done") => Ok(()),
        Some("stale") => Err(StaffError::Stale),
        Some("closed") => Err(StaffError::Invalid(vec![("status", "CLOSED")])),
        _ => Err(StaffError::NotFound),
    }
}

/// What platform history calls a step.
fn step_action(step: &str) -> &'static str {
    match step {
        "assigned" => "support.assigned",
        "started" => "support.started",
        "awaiting_customer" => "support.awaiting_customer",
        "awaiting_review" => "support.awaiting_review",
        "resolved" => "support.resolved",
        "reopened" => "support.reopened",
        "closed" => "support.closed",
        _ => "support.priority",
    }
}

/// What the queue is filtered by.
#[derive(Debug, Clone, Copy)]
struct Filter<'a> {
    one: Option<Uuid>,
    status: Option<&'a str>,
    category: Option<&'a str>,
    priority: Option<&'a str>,
    assignee: Option<Uuid>,
    unassigned: bool,
    words: Option<&'a str>,
    offset: i32,
}

async fn one_case(connection: &mut PgConnection, id: Uuid) -> Result<SupportRow, StaffError> {
    let filter = Filter {
        one: Some(id),
        status: None,
        category: None,
        priority: None,
        assignee: None,
        unassigned: false,
        words: None,
        offset: 0,
    };
    support_rows(connection, filter)
        .await?
        .0
        .pop()
        .ok_or(StaffError::NotFound)
}

/// Cases from the console function, with the count of all that match.
async fn support_rows(
    connection: &mut PgConnection,
    filter: Filter<'_>,
) -> Result<(Vec<SupportRow>, i64), sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT id AS "id!", number AS "number!", requester_id AS "requester_id!",
                  requester_name AS "requester_name!", workspace_id, workspace_name,
                  workspace_status, category AS "category!", subject AS "subject!",
                  priority AS "priority!", status AS "status!", assigned_to, assigned_name,
                  resolution, resolved_at, closed_at, version AS "version!",
                  opened_at AS "opened_at!", updated_at AS "updated_at!", total AS "total!"
             FROM console_support_cases($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
        filter.one,
        filter.status,
        filter.category,
        filter.priority,
        filter.assignee,
        filter.unassigned,
        filter.words,
        i32::try_from(PAGE).unwrap_or(i32::MAX),
        filter.offset,
    )
    .fetch_all(connection)
    .await?;
    let total = rows.first().map_or(0, |row| row.total);
    let items = rows
        .into_iter()
        .map(|row| SupportRow {
            id: row.id,
            number: row.number,
            requester_id: row.requester_id,
            requester_name: row.requester_name,
            workspace_id: row.workspace_id,
            workspace_name: row.workspace_name,
            workspace_status: row.workspace_status,
            category: row.category,
            subject: row.subject,
            priority: row.priority,
            status: row.status,
            assigned_to: row.assigned_to,
            assigned_name: row.assigned_name,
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
