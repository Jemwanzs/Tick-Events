//! The tenant register and Organizer 360 (P04-M3, D-198), and the states staff set
//! (D-199). Everything here comes through the console functions of migrations 0017 and
//! 0018 (ADR 0010): masked, and answered only in a staff transaction. A full owner
//! address comes from one function, which records the reveal in the same transaction;
//! a change of state from another, which records it too. Creating a workspace and
//! inviting its owner (D-291) come from the functions of migration 0019.

use serde_json::{Value, json};
use sqlx::PgConnection;
use tickevents_core::id::UserId;
use tickevents_email::Address;
use tickevents_limits::Quota;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    Actor, Outcome, PAGE, Permission, Record, Staff, StaffError,
    approval::{Kind, NewRequest},
    records, typed,
};

/// What history calls a workspace.
pub(crate) const TARGET: &str = "tenant";

/// The states of D-142, in their order of life.
pub const STATES: [&str; 7] = [
    "draft",
    "pending_verification",
    "active",
    "restricted",
    "suspended",
    "archived",
    "closed",
];

/// Full addresses one staff member may see, of owners and of people together. Enough
/// for a day's support, too few to copy the register.
pub(crate) const REVEAL: Quota = Quota {
    scope: "tenant.reveal",
    limit: 100,
    per: Duration::DAY,
};

/// Workspaces one staff member sets up in a day: enough for onboarding, too few to
/// flood the register.
const CREATE: Quota = Quota {
    scope: "tenant.create",
    limit: 50,
    per: Duration::DAY,
};

/// Owner invitations one staff member sends to the same address in a day.
const INVITE_ONE: Quota = Quota {
    scope: "tenant.owner_invite",
    limit: 5,
    per: Duration::DAY,
};

/// How long an owner invitation can be accepted, as long as any workspace invitation.
pub const OWNER_INVITED: Duration = Duration::days(7);

/// Why a workspace is suspended (P005 §9, D-199). A security suspension contains an
/// attack and applies at once; an administrative one waits for a second person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuspensionKind {
    Security,
    Administrative,
}

impl SuspensionKind {
    pub const ALL: [Self; 2] = [Self::Security, Self::Administrative];

    pub fn key(self) -> &'static str {
        match self {
            Self::Security => "security",
            Self::Administrative => "administrative",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }
}

/// The states a workspace is suspended from.
const SUSPENDABLE: [&str; 2] = ["active", "restricted"];

/// How the register is ordered.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TenantSort {
    #[default]
    Name,
    /// Newest first.
    Created,
    /// Most recent first; never used last.
    LastActive,
}

/// What the register is asked for.
#[derive(Debug, Default)]
pub struct TenantQuery {
    /// Part of a workspace's name or its owner's.
    pub search: Option<String>,
    /// One of [`STATES`].
    pub state: Option<String>,
    pub sort: TenantSort,
    /// Counted from 1.
    pub page: u32,
}

/// One workspace in the register.
#[derive(Debug)]
pub struct TenantRow {
    pub id: Uuid,
    pub name: String,
    pub state: String,
    pub created_at: OffsetDateTime,
    pub last_active_at: Option<OffsetDateTime>,
    /// Active members.
    pub members: i64,
    /// The first active owner, if any is left.
    pub owner: Option<OwnerSummary>,
}

#[derive(Debug)]
pub struct OwnerSummary {
    pub name: String,
    /// Masked, such as `a•••@example.com`.
    pub email: String,
}

#[derive(Debug)]
pub struct TenantPage {
    pub items: Vec<TenantRow>,
    /// Of all pages.
    pub total: i64,
}

/// Organizer 360: what the register shows, and who belongs.
#[derive(Debug)]
pub struct TenantProfile {
    pub tenant: TenantRow,
    pub people: People,
    pub owners: Vec<Owner>,
    /// While it is suspended: why and since when.
    pub suspension: Option<Suspension>,
    /// An open request about the workspace, such as to suspend it.
    pub request: Option<Uuid>,
    /// While a workspace staff set up waits for its owner: the invitation sent.
    pub owner_invitation: Option<OwnerInvitation>,
}

/// The invitation Tick'Events sent to a workspace's future owner.
#[derive(Debug)]
pub struct OwnerInvitation {
    /// Masked.
    pub email: String,
    pub sent_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
    /// It can no longer be accepted; staff can send another.
    pub expired: bool,
}

/// A workspace for staff to set up (D-291).
#[derive(Debug)]
pub struct NewTenant<'a> {
    pub name: Option<&'a str>,
    /// Who is invited to own it.
    pub email: Option<&'a str>,
    pub reason: Option<&'a str>,
    /// Made by the form once; a retry with it returns the same workspace.
    pub key: Uuid,
}

#[derive(Debug)]
pub struct Suspension {
    /// A key of [`SuspensionKind`].
    pub kind: String,
    pub since: OffsetDateTime,
}

#[derive(Debug)]
pub struct People {
    pub active: i64,
    pub suspended: i64,
    pub owners: i64,
    pub administrators: i64,
    /// Sent and neither used, withdrawn nor expired.
    pub invitations: i64,
}

#[derive(Debug)]
pub struct Owner {
    pub id: Uuid,
    pub name: String,
    /// Masked.
    pub email: String,
    pub since: OffsetDateTime,
}

impl Staff {
    /// The register, 50 a page.
    pub async fn tenants(
        &self,
        user: UserId,
        query: TenantQuery,
    ) -> Result<TenantPage, StaffError> {
        let state = match query.state {
            Some(state) if !STATES.contains(&state.as_str()) => {
                return Err(StaffError::Invalid(vec![("state", "UNKNOWN")]));
            }
            state => state,
        };
        let search = query
            .search
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty());
        if search
            .as_ref()
            .is_some_and(|text| text.chars().count() > 200)
        {
            return Err(StaffError::Invalid(vec![("search", "TOO_LONG")]));
        }
        let sort = match query.sort {
            TenantSort::Name => "name",
            TenantSort::Created => "created",
            TenantSort::LastActive => "last_active",
        };
        let page = i64::from(query.page.max(1));
        let size = i64::try_from(PAGE).unwrap_or(i64::MAX);
        let (mut tx, _) = self.open(user, Some(Permission::TenantsRead)).await?;
        let rows = sqlx::query!(
            r#"SELECT t.id AS "id!", t.name AS "name!", t.status AS "status!",
                      t.created_at AS "created_at!", t.last_active_at, t.members AS "members!",
                      t.owner_name, t.owner_email, count(*) OVER () AS "total!"
                 FROM console_tenants() t
                WHERE ($1::text IS NULL OR t.status = $1)
                  AND ($2::text IS NULL
                       OR strpos(lower(t.name), lower($2)) > 0
                       OR strpos(lower(coalesce(t.owner_name, '')), lower($2)) > 0)
                ORDER BY CASE WHEN $3 = 'name' THEN lower(t.name) END,
                         CASE WHEN $3 = 'created' THEN t.created_at END DESC,
                         CASE WHEN $3 = 'last_active' THEN t.last_active_at END DESC NULLS LAST,
                         t.id
                LIMIT $4 OFFSET $5"#,
            state,
            search,
            sort,
            size,
            (page - 1) * size,
        )
        .fetch_all(tx.connection())
        .await?;
        let total = rows.first().map_or(0, |row| row.total);
        let items = rows
            .into_iter()
            .map(|row| TenantRow {
                id: row.id,
                name: row.name,
                state: row.status,
                created_at: row.created_at,
                last_active_at: row.last_active_at,
                members: row.members,
                owner: owner(row.owner_name, row.owner_email),
            })
            .collect();
        Ok(TenantPage { items, total })
    }

    /// One workspace. A missing one, and one nobody may see, answer alike.
    pub async fn tenant(&self, user: UserId, id: Uuid) -> Result<TenantProfile, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::TenantsRead)).await?;
        let tenant = one(tx.connection(), id).await?;
        let people = sqlx::query!(
            r#"SELECT active AS "active!", suspended AS "suspended!", owners AS "owners!",
                      administrators AS "administrators!", invitations AS "invitations!"
                 FROM console_tenant_people($1)"#,
            id,
        )
        .fetch_one(tx.connection())
        .await?;
        let owners = sqlx::query!(
            r#"SELECT user_id AS "id!", name AS "name!", email AS "email!", since AS "since!"
                 FROM console_tenant_owners($1)"#,
            id,
        )
        .fetch_all(tx.connection())
        .await?
        .into_iter()
        .map(|row| Owner {
            id: row.id,
            name: row.name,
            email: row.email,
            since: row.since,
        })
        .collect();
        let suspension = if tenant.state == "suspended" {
            sqlx::query!(
                r#"SELECT changes->>'kind' AS "kind!", occurred_at FROM platform_events
                    WHERE target_kind = $1 AND target_id = $2 AND action = 'tenant.suspended'
                      AND changes ? 'kind'
                    ORDER BY occurred_at DESC, id DESC LIMIT 1"#,
                TARGET,
                id,
            )
            .fetch_optional(tx.connection())
            .await?
            .map(|row| Suspension {
                kind: row.kind,
                since: row.occurred_at,
            })
        } else {
            None
        };
        let request = sqlx::query_scalar!(
            "SELECT id FROM approval_requests
              WHERE target_kind = $1 AND target_id = $2
                AND status IN ('pending', 'returned', 'approved') AND expires_at > $3",
            TARGET,
            id,
            self.clock.now(),
        )
        .fetch_optional(tx.connection())
        .await?;
        let owner_invitation = sqlx::query!(
            r#"SELECT email AS "email!", sent_at AS "sent_at!", expires_at AS "expires_at!"
                 FROM console_tenant_owner_invitation($1)"#,
            id,
        )
        .fetch_optional(tx.connection())
        .await?
        .map(|row| OwnerInvitation {
            expired: row.expires_at <= self.clock.now(),
            email: row.email,
            sent_at: row.sent_at,
            expires_at: row.expires_at,
        });
        Ok(TenantProfile {
            suspension,
            request,
            owner_invitation,
            tenant,
            people: People {
                active: people.active,
                suspended: people.suspended,
                owners: people.owners,
                administrators: people.administrators,
                invitations: people.invitations,
            },
            owners,
        })
    }

    /// Sets up a draft workspace for an organizer and invites its owner by email
    /// (D-291). Nobody belongs to it until the invited person accepts with a confirmed
    /// account and two-step sign-in. A retry with the same key returns the same
    /// workspace.
    pub async fn create_tenant(
        &self,
        actor: Actor,
        new: NewTenant<'_>,
    ) -> Result<Uuid, StaffError> {
        let (tx, _) = self
            .open(actor.user, Some(Permission::TenantsCreate))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Vec::new();
        let name = named(new.name, &mut problems);
        let email = address(new.email, &mut problems);
        let reason = reasoned(new.reason, &mut problems)?;
        if !problems.is_empty() {
            return Err(StaffError::Invalid(problems));
        }
        drop(tx);
        let person = actor.user.0;
        self.use_quota(CREATE, &person.to_string()).await?;
        self.use_quota(INVITE_ONE, &format!("{person} {}", email.to_lowercase()))
            .await?;
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::TenantsCreate))
            .await?;
        let now = self.clock.now();
        let made = sqlx::query_scalar!(
            "SELECT console_create_tenant($1, $2, $3, $4, $5, $6, $7, $8, $9)",
            self.ids.next_id(),
            name,
            email,
            self.ids.next_id(),
            now + OWNER_INVITED,
            reason,
            new.key,
            self.ids.next_id(),
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await
        .map_err(|error| match &error {
            sqlx::Error::Database(found) if found.constraint() == Some("tenant_owner_pending") => {
                StaffError::Invalid(vec![("name", "ALREADY_PENDING")])
            }
            _ => error.into(),
        })?
        .ok_or(StaffError::NotFound)?;
        tx.commit().await?;
        Ok(made)
    }

    /// Invites an owner again, to the same address or another, for a workspace staff set
    /// up that nobody has accepted yet. The invitation before stops working.
    pub async fn invite_tenant_owner(
        &self,
        actor: Actor,
        id: Uuid,
        email: Option<&str>,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (tx, _) = self
            .open(actor.user, Some(Permission::TenantsCreate))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Vec::new();
        let email = address(email, &mut problems);
        let reason = reasoned(reason, &mut problems)?;
        if !problems.is_empty() {
            return Err(StaffError::Invalid(problems));
        }
        drop(tx);
        let person = actor.user.0;
        self.use_quota(INVITE_ONE, &format!("{person} {}", email.to_lowercase()))
            .await?;
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::TenantsCreate))
            .await?;
        one(tx.connection(), id).await?;
        sqlx::query_scalar!(
            "SELECT console_invite_tenant_owner($1, $2, $3, $4, $5, $6, $7)",
            id,
            email,
            self.ids.next_id(),
            self.clock.now() + OWNER_INVITED,
            reason,
            self.ids.next_id(),
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await?
        .ok_or(StaffError::Stale)?;
        tx.commit().await?;
        Ok(())
    }

    /// What staff did to one workspace, newest first.
    pub async fn tenant_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::TenantsRead)).await?;
        one(tx.connection(), id).await?;
        Ok(records(tx.connection(), Some((TARGET, id)), before).await?)
    }

    /// Suspends an active or restricted workspace, with a kind and a reason (D-199). Its
    /// members lose access at their next request. A security suspension applies at
    /// once, as containing an attack does (D-147); an administrative one becomes a
    /// request for a second person.
    pub async fn suspend_tenant(
        &self,
        actor: Actor,
        id: Uuid,
        kind: Option<&str>,
        reason: Option<&str>,
    ) -> Result<Outcome, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::TenantsSuspend))
            .await?;
        actor.must_be_confirmed()?;
        let kind = match kind.map(str::trim).filter(|kind| !kind.is_empty()) {
            None => Err(("kind", "REQUIRED")),
            Some(key) => SuspensionKind::from_key(key).ok_or(("kind", "NOT_VALID")),
        };
        let reason = typed("reason", reason, true);
        let (kind, reason) = match (kind, reason) {
            (Ok(kind), Ok(reason)) => (kind, reason.unwrap_or_default()),
            (kind, reason) => {
                let mut problems: Vec<_> = kind.err().into_iter().collect();
                match reason {
                    Err(StaffError::Invalid(mut more)) => problems.append(&mut more),
                    Err(error) => return Err(error),
                    Ok(_) => {}
                }
                return Err(StaffError::Invalid(problems));
            }
        };
        let tenant = one(tx.connection(), id).await?;
        if !SUSPENDABLE.contains(&tenant.state.as_str()) {
            return Err(StaffError::Stale);
        }
        let outcome = match kind {
            SuspensionKind::Security => {
                let change = Change {
                    from: &tenant.state,
                    to: "suspended",
                    kind: Some(kind),
                };
                self.set_state(tx.connection(), actor, id, change, reason, None)
                    .await?
                    .ok_or(StaffError::Stale)?;
                Outcome::Done
            }
            SuspensionKind::Administrative => {
                let request = NewRequest {
                    kind: Kind::TenantSuspend,
                    target_kind: TARGET,
                    target_id: id,
                    // The name, so that whoever decides sees which workspace it is.
                    change: json!({
                        "state": { "from": tenant.state, "to": "suspended" },
                        "kind": kind.key(),
                        "name": tenant.name,
                    }),
                    reason,
                };
                Outcome::Requested(self.ask(&mut tx, actor, request).await?)
            }
        };
        tx.commit().await?;
        Ok(outcome)
    }

    /// Lifts a suspension at once, with a reason: the workspace is active again.
    pub async fn restore_tenant(
        &self,
        actor: Actor,
        id: Uuid,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::TenantsRestore))
            .await?;
        actor.must_be_confirmed()?;
        let reason = typed("reason", reason, true)?.unwrap_or_default();
        let tenant = one(tx.connection(), id).await?;
        if tenant.state != "suspended" {
            return Err(StaffError::Stale);
        }
        let change = Change {
            from: "suspended",
            to: "active",
            kind: None,
        };
        self.set_state(tx.connection(), actor, id, change, reason, None)
            .await?
            .ok_or(StaffError::Stale)?;
        tx.commit().await?;
        Ok(())
    }

    /// Carries out an approved suspension. False when the workspace is no longer in
    /// the state it was asked for.
    pub(crate) async fn carry_out_suspension(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        approval: Uuid,
        id: Uuid,
        change: &Value,
        reason: &str,
    ) -> Result<bool, StaffError> {
        let from = change["state"]["from"].as_str();
        let kind = change["kind"].as_str().and_then(SuspensionKind::from_key);
        let (Some(from), Some(kind)) = (from, kind) else {
            return Ok(false);
        };
        if !SUSPENDABLE.contains(&from) {
            return Ok(false);
        }
        let change = Change {
            from,
            to: "suspended",
            kind: Some(kind),
        };
        let told = self
            .set_state(connection, actor, id, change, reason, Some(approval))
            .await?;
        Ok(told.is_some())
    }

    /// Makes the move through the database, which records it, writes it into the
    /// workspace's history and queues the owners' emails. None when the workspace is
    /// not in `from` any more.
    async fn set_state(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        id: Uuid,
        change: Change<'_>,
        reason: &str,
        approval: Option<Uuid>,
    ) -> Result<Option<i32>, sqlx::Error> {
        sqlx::query_scalar!(
            "SELECT console_set_tenant_state($1, $2, $3, $4, $5, $6, $7, $8)",
            id,
            change.from,
            change.to,
            change.kind.map(SuspensionKind::key),
            reason,
            approval,
            self.ids.next_id(),
            actor.request_id,
        )
        .fetch_one(connection)
        .await
    }

    /// The full address of one of a workspace's active owners, for a reason that is
    /// recorded with it (P04-A6).
    pub async fn reveal_owner_email(
        &self,
        actor: Actor,
        tenant: Uuid,
        owner: Uuid,
        reason: Option<&str>,
    ) -> Result<String, StaffError> {
        let reason = typed("reason", reason, true)?;
        let (mut tx, access) = self.open(actor.user, Some(Permission::TenantsRead)).await?;
        if !access.permissions.contains(&Permission::UsersReveal) {
            return Err(StaffError::NotAllowed);
        }
        self.use_quota(REVEAL, &actor.user.0.to_string()).await?;
        let address = sqlx::query_scalar!(
            "SELECT console_reveal_owner_email($1, $2, $3, $4, $5)",
            tenant,
            owner,
            reason,
            self.ids.next_id(),
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await?
        .ok_or(StaffError::NotFound)?;
        tx.commit().await?;
        Ok(address)
    }
}

pub(crate) async fn one(connection: &mut PgConnection, id: Uuid) -> Result<TenantRow, StaffError> {
    let row = sqlx::query!(
        r#"SELECT t.id AS "id!", t.name AS "name!", t.status AS "status!",
                  t.created_at AS "created_at!", t.last_active_at, t.members AS "members!",
                  t.owner_name, t.owner_email
             FROM console_tenants() t WHERE t.id = $1"#,
        id,
    )
    .fetch_optional(connection)
    .await?
    .ok_or(StaffError::NotFound)?;
    Ok(TenantRow {
        id: row.id,
        name: row.name,
        state: row.status,
        created_at: row.created_at,
        last_active_at: row.last_active_at,
        members: row.members,
        owner: owner(row.owner_name, row.owner_email),
    })
}

/// A move staff make, as the database function takes it.
struct Change<'a> {
    from: &'a str,
    to: &'static str,
    kind: Option<SuspensionKind>,
}

/// A workspace's name, as the workspace itself takes one.
fn named<'a>(name: Option<&'a str>, problems: &mut Vec<(&'static str, &'static str)>) -> &'a str {
    let name = name.map(str::trim).unwrap_or_default();
    if name.is_empty() {
        problems.push(("name", "REQUIRED"));
    } else if name.chars().count() > 200 {
        problems.push(("name", "TOO_LONG"));
    }
    name
}

fn address<'a>(
    email: Option<&'a str>,
    problems: &mut Vec<(&'static str, &'static str)>,
) -> &'a str {
    let email = email.map(str::trim).unwrap_or_default();
    if email.is_empty() {
        problems.push(("email", "REQUIRED"));
    } else if email.parse::<Address>().is_err() {
        problems.push(("email", "NOT_VALID"));
    }
    email
}

pub(crate) fn reasoned<'a>(
    reason: Option<&'a str>,
    problems: &mut Vec<(&'static str, &'static str)>,
) -> Result<&'a str, StaffError> {
    match typed("reason", reason, true) {
        Ok(reason) => Ok(reason.unwrap_or_default()),
        Err(StaffError::Invalid(mut more)) => {
            problems.append(&mut more);
            Ok("")
        }
        Err(error) => Err(error),
    }
}

fn owner(name: Option<String>, email: Option<String>) -> Option<OwnerSummary> {
    Some(OwnerSummary {
        name: name?,
        email: email?,
    })
}
