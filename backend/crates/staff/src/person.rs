//! The register of people (P04-M3 part 4, D-292): every account on Tick'Events, for
//! staff. Everything comes through the console functions of migration 0020 (ADR 0010):
//! masked, and answered only in a staff transaction. A full address comes from one
//! function, which records the reveal; restricting, restoring and ending sessions from
//! two more, which record the change, tell the person and never touch a staff account.

use sqlx::PgConnection;
use tickevents_core::id::UserId;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{Actor, PAGE, Permission, Record, Staff, StaffError, records, tenant::REVEAL, typed};

/// What history calls an account.
const TARGET: &str = "user";

/// The account states staff see. `restricted` is stored as `disabled`.
pub const PERSON_STATES: [&str; 2] = ["active", "restricted"];

/// How the register is ordered.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PersonSort {
    #[default]
    Name,
    /// Newest first.
    Registered,
    /// Most recent first; never used last.
    LastActive,
}

/// What the register is asked for.
#[derive(Debug, Default)]
pub struct PersonQuery {
    /// Part of a name, or a full address.
    pub search: Option<String>,
    /// One of [`PERSON_STATES`].
    pub state: Option<String>,
    /// Only staff accounts, or only the others.
    pub staff: Option<bool>,
    pub sort: PersonSort,
    /// Counted from 1.
    pub page: u32,
}

/// One account in the register.
#[derive(Debug)]
pub struct PersonRow {
    pub id: Uuid,
    pub name: String,
    /// Masked, such as `a•••@example.com`.
    pub email: String,
    pub verified: bool,
    /// One of [`PERSON_STATES`]: the account's own state, apart from any workspace.
    pub state: String,
    pub staff: bool,
    pub second_step: bool,
    /// Workspaces the person belongs to, suspended there or not.
    pub memberships: i64,
    pub created_at: OffsetDateTime,
    pub last_active_at: Option<OffsetDateTime>,
}

#[derive(Debug)]
pub struct PersonPage {
    pub items: Vec<PersonRow>,
    /// Of all pages.
    pub total: i64,
}

/// One account: who it is, how it signs in, and where it belongs.
#[derive(Debug)]
pub struct PersonProfile {
    pub person: PersonRow,
    /// Open sessions.
    pub sessions: i64,
    pub passkeys: i64,
    /// While restricted: since when.
    pub restricted_since: Option<OffsetDateTime>,
    pub memberships: Vec<PersonMembership>,
    /// The legal versions the account accepted, newest first (D-326).
    pub acceptances: Vec<tickevents_legal::Acceptance>,
}

/// A workspace the person belongs or belonged to. Its state is the membership's, which
/// says nothing of the account's.
#[derive(Debug)]
pub struct PersonMembership {
    pub tenant_id: Uuid,
    pub tenant_name: String,
    pub tenant_state: String,
    /// `active`, `suspended` or `ended`.
    pub status: String,
    pub owner: bool,
    pub administrator: bool,
    pub joined_at: OffsetDateTime,
}

impl Staff {
    /// The register, 50 a page.
    pub async fn people(&self, user: UserId, query: PersonQuery) -> Result<PersonPage, StaffError> {
        let state = match query.state.as_deref() {
            None => None,
            Some("active") => Some("active"),
            Some("restricted") => Some("disabled"),
            Some(_) => return Err(StaffError::Invalid(vec![("state", "UNKNOWN")])),
        };
        let search = query
            .search
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty());
        if search
            .as_ref()
            .is_some_and(|text| text.chars().count() > 254)
        {
            return Err(StaffError::Invalid(vec![("search", "TOO_LONG")]));
        }
        // An address is looked up whole, never in parts.
        let (address, name) = match search {
            Some(text) if text.contains('@') => (Some(text), None),
            other => (None, other),
        };
        let sort = match query.sort {
            PersonSort::Name => "name",
            PersonSort::Registered => "registered",
            PersonSort::LastActive => "last_active",
        };
        let page = i64::from(query.page.max(1));
        let size = i64::try_from(PAGE).unwrap_or(i64::MAX);
        let (mut tx, _) = self.open(user, Some(Permission::UsersRead)).await?;
        let rows = sqlx::query!(
            r#"SELECT u.id AS "id!", u.name AS "name!", u.email AS "email!",
                      u.verified AS "verified!", u.status AS "status!", u.staff AS "staff!",
                      u.second_step AS "second_step!", u.memberships AS "memberships!",
                      u.created_at AS "created_at!", u.last_active_at,
                      count(*) OVER () AS "total!"
                 FROM console_users($1) u
                WHERE ($2::text IS NULL OR u.status = $2)
                  AND ($3::boolean IS NULL OR u.staff = $3)
                  AND ($4::text IS NULL OR strpos(lower(u.name), lower($4)) > 0)
                ORDER BY CASE WHEN $5 = 'name' THEN lower(u.name) END,
                         CASE WHEN $5 = 'registered' THEN u.created_at END DESC,
                         CASE WHEN $5 = 'last_active' THEN u.last_active_at END DESC NULLS LAST,
                         u.id
                LIMIT $6 OFFSET $7"#,
            address,
            state,
            query.staff,
            name,
            sort,
            size,
            (page - 1) * size,
        )
        .fetch_all(tx.connection())
        .await?;
        let total = rows.first().map_or(0, |row| row.total);
        let items = rows
            .into_iter()
            .map(|row| PersonRow {
                id: row.id,
                name: row.name,
                email: row.email,
                verified: row.verified,
                state: shown_state(&row.status),
                staff: row.staff,
                second_step: row.second_step,
                memberships: row.memberships,
                created_at: row.created_at,
                last_active_at: row.last_active_at,
            })
            .collect();
        Ok(PersonPage { items, total })
    }

    /// One account. A missing one, and one nobody may see, answer alike.
    pub async fn person(&self, user: UserId, id: Uuid) -> Result<PersonProfile, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::UsersRead)).await?;
        let person = one(tx.connection(), id).await?;
        let security = sqlx::query!(
            r#"SELECT sessions AS "sessions!", passkeys AS "passkeys!"
                 FROM console_user_security($1)"#,
            id,
        )
        .fetch_one(tx.connection())
        .await?;
        let memberships = sqlx::query!(
            r#"SELECT tenant_id AS "tenant_id!", tenant_name AS "tenant_name!",
                      tenant_status AS "tenant_status!", status AS "status!",
                      owner AS "owner!", administrator AS "administrator!",
                      joined_at AS "joined_at!"
                 FROM console_user_memberships($1)"#,
            id,
        )
        .fetch_all(tx.connection())
        .await?
        .into_iter()
        .map(|row| PersonMembership {
            tenant_id: row.tenant_id,
            tenant_name: row.tenant_name,
            tenant_state: row.tenant_status,
            status: row.status,
            owner: row.owner,
            administrator: row.administrator,
            joined_at: row.joined_at,
        })
        .collect();
        let restricted_since = if person.state == "restricted" {
            sqlx::query_scalar!(
                "SELECT occurred_at FROM platform_events
                  WHERE target_kind = $1 AND target_id = $2 AND action = 'user.restricted'
                  ORDER BY occurred_at DESC, id DESC LIMIT 1",
                TARGET,
                id,
            )
            .fetch_optional(tx.connection())
            .await?
        } else {
            None
        };
        let acceptances = tickevents_legal::acceptances(tx.connection(), UserId(id)).await?;
        Ok(PersonProfile {
            person,
            sessions: security.sessions,
            passkeys: security.passkeys,
            restricted_since,
            memberships,
            acceptances,
        })
    }

    /// What staff did to one account, newest first.
    pub async fn person_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::UsersRead)).await?;
        one(tx.connection(), id).await?;
        Ok(records(tx.connection(), Some((TARGET, id)), before).await?)
    }

    /// The full address of an account, for a reason that is recorded with it (P04-A6).
    pub async fn reveal_person_email(
        &self,
        actor: Actor,
        id: Uuid,
        reason: Option<&str>,
    ) -> Result<String, StaffError> {
        let reason = typed("reason", reason, true)?;
        let (mut tx, access) = self.open(actor.user, Some(Permission::UsersRead)).await?;
        if !access.permissions.contains(&Permission::UsersReveal) {
            return Err(StaffError::NotAllowed);
        }
        self.use_quota(REVEAL, &actor.user.0.to_string()).await?;
        let address = sqlx::query_scalar!(
            "SELECT console_reveal_user_email($1, $2, $3, $4)",
            id,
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

    /// Restricts an active account at once, with a reason: it cannot sign in, every
    /// session ends, and the person is told by email. Its memberships stay as they
    /// are. Answers how many sessions ended.
    pub async fn restrict_person(
        &self,
        actor: Actor,
        id: Uuid,
        reason: Option<&str>,
    ) -> Result<i32, StaffError> {
        self.set_person_state(actor, id, ("active", "disabled"), reason)
            .await
    }

    /// Restores a restricted account at once, with a reason. Its owner signs in again.
    pub async fn restore_person(
        &self,
        actor: Actor,
        id: Uuid,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        self.set_person_state(actor, id, ("disabled", "active"), reason)
            .await
            .map(|_| ())
    }

    /// Ends every session of an account, with a reason. It stays usable: its owner
    /// signs in again. Answers how many ended.
    pub async fn end_person_sessions(
        &self,
        actor: Actor,
        id: Uuid,
        reason: Option<&str>,
    ) -> Result<i32, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::UsersRestrict))
            .await?;
        actor.must_be_confirmed()?;
        let reason = typed("reason", reason, true)?.unwrap_or_default();
        let person = one(tx.connection(), id).await?;
        if person.staff {
            return Err(StaffError::StaffAccount);
        }
        let ended = sqlx::query_scalar!(
            "SELECT console_end_user_sessions($1, $2, $3, $4)",
            id,
            reason,
            self.ids.next_id(),
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await?
        .ok_or(StaffError::Stale)?;
        tx.commit().await?;
        Ok(ended)
    }

    async fn set_person_state(
        &self,
        actor: Actor,
        id: Uuid,
        (from, to): (&str, &str),
        reason: Option<&str>,
    ) -> Result<i32, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::UsersRestrict))
            .await?;
        actor.must_be_confirmed()?;
        let reason = typed("reason", reason, true)?.unwrap_or_default();
        let person = one(tx.connection(), id).await?;
        // Staff are suspended under Staff, where the rules of D-193 and D-194 hold.
        if person.staff {
            return Err(StaffError::StaffAccount);
        }
        if person.state != shown_state(from) {
            return Err(StaffError::Stale);
        }
        let ended = sqlx::query_scalar!(
            "SELECT console_set_user_status($1, $2, $3, $4, $5, $6)",
            id,
            from,
            to,
            reason,
            self.ids.next_id(),
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await?
        .ok_or(StaffError::Stale)?;
        tx.commit().await?;
        Ok(ended)
    }
}

async fn one(connection: &mut PgConnection, id: Uuid) -> Result<PersonRow, StaffError> {
    let row = sqlx::query!(
        r#"SELECT u.id AS "id!", u.name AS "name!", u.email AS "email!",
                  u.verified AS "verified!", u.status AS "status!", u.staff AS "staff!",
                  u.second_step AS "second_step!", u.memberships AS "memberships!",
                  u.created_at AS "created_at!", u.last_active_at
             FROM console_users(NULL) u WHERE u.id = $1"#,
        id,
    )
    .fetch_optional(connection)
    .await?
    .ok_or(StaffError::NotFound)?;
    Ok(PersonRow {
        id: row.id,
        name: row.name,
        email: row.email,
        verified: row.verified,
        state: shown_state(&row.status),
        staff: row.staff,
        second_step: row.second_step,
        memberships: row.memberships,
        created_at: row.created_at,
        last_active_at: row.last_active_at,
    })
}

/// What staff call a stored state.
fn shown_state(stored: &str) -> String {
    match stored {
        "disabled" => "restricted",
        other => other,
    }
    .to_owned()
}
