//! The tenant register and Organizer 360 (P04-M3, D-198). Everything here comes through
//! the console functions of migration 0017 (ADR 0010): masked, and answered only in a
//! staff transaction. A full owner address comes from one function, which records the
//! reveal in the same transaction.

use sqlx::PgConnection;
use tickevents_core::id::UserId;
use tickevents_limits::Quota;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{Actor, PAGE, Permission, Record, Staff, StaffError, records, typed};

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

/// Full addresses one staff member may see. Enough for a day's support, too few to
/// copy the register.
const REVEAL: Quota = Quota {
    scope: "tenant.reveal",
    limit: 100,
    per: Duration::DAY,
};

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
        Ok(TenantProfile {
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

async fn one(connection: &mut PgConnection, id: Uuid) -> Result<TenantRow, StaffError> {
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

fn owner(name: Option<String>, email: Option<String>) -> Option<OwnerSummary> {
    Some(OwnerSummary {
        name: name?,
        email: email?,
    })
}
