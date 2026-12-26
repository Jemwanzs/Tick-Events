//! Changing a staff member's roles, suspending and restoring them, and ending their
//! sessions (D-193, D-194, D-196).
//!
//! Giving or taking a role of D-193 waits for a second person, and so does restoring
//! someone who holds one. Suspending and ending sessions apply at once, as containing an
//! attack does. Nobody changes their own access, only a platform owner changes another
//! owner's, and the last active platform owner keeps the role and stays unsuspended; the
//! database refuses those too. Whoever loses a right loses what they started with it:
//! their open requests of that kind end, and so do their open invitations.

use serde_json::{Value, json};
use sqlx::PgConnection;
use tickevents_tenancy::StaffTx;
use uuid::Uuid;

use crate::{
    Actor, Event, Permission, Role, Staff, StaffError,
    approval::{Kind, NewRequest},
    invitation::{self, keys, known},
    notice::{self, AccessChange, Notice},
    typed,
};

/// What approval requests and history call a staff member.
pub(crate) const TARGET: &str = "user";

/// What became of a change that may wait for a second person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Done,
    /// It waits for this request.
    Requested(Uuid),
}

/// A staff member's access as it is now, read under the lock.
struct Held {
    roles: Vec<Role>,
    suspended: bool,
}

impl Staff {
    /// Gives a staff member exactly these roles. None at all is how someone leaves; the
    /// account stays a staff account (D-194).
    pub async fn change_roles(
        &self,
        actor: Actor,
        id: Uuid,
        roles: &[String],
        reason: Option<&str>,
    ) -> Result<Outcome, StaffError> {
        let (mut tx, access) = self.open(actor.user, Some(Permission::StaffManage)).await?;
        actor.must_be_confirmed()?;
        let mut problems = Vec::new();
        let wanted = known(roles);
        let mut unique = roles.to_vec();
        unique.sort();
        unique.dedup();
        if wanted.len() != unique.len() {
            problems.push(("roles", "NOT_VALID"));
        }
        let reason = collect(typed("reason", reason, true), &mut problems)?;
        if !problems.is_empty() {
            return Err(StaffError::Invalid(problems));
        }
        let held = hold(&mut tx, actor, id).await?;
        if held.roles == wanted {
            return Err(StaffError::Invalid(vec![("roles", "UNCHANGED")]));
        }
        let changed: Vec<Role> = Role::ALL
            .into_iter()
            .filter(|role| held.roles.contains(role) != wanted.contains(role))
            .collect();
        if changed.contains(&Role::PlatformOwner) && !access.roles.contains(&Role::PlatformOwner) {
            return Err(StaffError::NotAllowed);
        }
        if changed.contains(&Role::PlatformOwner)
            && !wanted.contains(&Role::PlatformOwner)
            && !held.suspended
            && last_owner(tx.connection(), id).await?
        {
            return Err(StaffError::LastOwner);
        }
        let outcome = if changed.iter().any(|role| role.needs_second_person()) {
            let request = NewRequest {
                kind: Kind::StaffRoles,
                target_kind: TARGET,
                target_id: id,
                change: json!({ "from": keys(&held.roles), "to": keys(&wanted) }),
                reason,
            };
            Outcome::Requested(self.ask(&mut tx, actor, request).await?)
        } else {
            // A request about them would otherwise be carried out on other roles.
            if request_open(tx.connection(), id, self.clock.now()).await? {
                return Err(StaffError::RequestOpen);
            }
            self.set_roles(
                tx.connection(),
                actor,
                id,
                &held.roles,
                &wanted,
                Some(reason),
            )
            .await?;
            Outcome::Done
        };
        tx.commit().await?;
        Ok(outcome)
    }

    /// Stops all staff access at once and ends every session of the account. The roles
    /// stay, for when they are restored.
    pub async fn suspend(
        &self,
        actor: Actor,
        id: Uuid,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, access) = self.open(actor.user, Some(Permission::StaffManage)).await?;
        actor.must_be_confirmed()?;
        let reason = typed("reason", reason, true)?.unwrap_or_default();
        let held = hold(&mut tx, actor, id).await?;
        if held.suspended {
            return Err(StaffError::Stale);
        }
        let owner = held.roles.contains(&Role::PlatformOwner);
        if owner && !access.roles.contains(&Role::PlatformOwner) {
            return Err(StaffError::NotAllowed);
        }
        if owner && last_owner(tx.connection(), id).await? {
            return Err(StaffError::LastOwner);
        }
        sqlx::query!(
            "INSERT INTO staff_suspensions (user_id, suspended_by, reason, suspended_at)
             VALUES ($1, $2, $3, $4)",
            id,
            actor.user.0,
            reason,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await
        .map_err(last_owner_refused)?;
        end_sessions(tx.connection(), id).await?;
        let event = Event {
            action: "staff.suspended",
            target_kind: TARGET,
            target_id: id,
            reason: Some(reason),
            changes: json!({ "suspended": { "from": false, "to": true } }),
        };
        self.record(tx.connection(), actor, event).await?;
        self.lose_rights(tx.connection(), actor, id, &held.roles, &[])
            .await?;
        self.tell(tx.connection(), actor, id, AccessChange::Suspended)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Ends a suspension. Someone with a role of D-193 waits for a second person.
    pub async fn restore(
        &self,
        actor: Actor,
        id: Uuid,
        reason: Option<&str>,
    ) -> Result<Outcome, StaffError> {
        let (mut tx, access) = self.open(actor.user, Some(Permission::StaffManage)).await?;
        actor.must_be_confirmed()?;
        let reason = typed("reason", reason, true)?.unwrap_or_default();
        let held = hold(&mut tx, actor, id).await?;
        if !held.suspended {
            return Err(StaffError::Stale);
        }
        if held.roles.contains(&Role::PlatformOwner) && !access.roles.contains(&Role::PlatformOwner)
        {
            return Err(StaffError::NotAllowed);
        }
        let outcome = if held.roles.iter().any(|role| role.needs_second_person()) {
            let request = NewRequest {
                kind: Kind::StaffRestore,
                target_kind: TARGET,
                target_id: id,
                change: json!({ "suspended": { "from": true, "to": false }, "roles": keys(&held.roles) }),
                reason,
            };
            Outcome::Requested(self.ask(&mut tx, actor, request).await?)
        } else {
            self.lift(tx.connection(), actor, id, Some(reason)).await?;
            Outcome::Done
        };
        tx.commit().await?;
        Ok(outcome)
    }

    /// Signs a staff member out everywhere, at once (D-194). Their own sessions they
    /// end from their account.
    pub async fn end_member_sessions(
        &self,
        actor: Actor,
        id: Uuid,
        reason: Option<&str>,
    ) -> Result<u64, StaffError> {
        let (mut tx, _) = self.open(actor.user, Some(Permission::StaffManage)).await?;
        actor.must_be_confirmed()?;
        let reason = typed("reason", reason, true)?.unwrap_or_default();
        hold(&mut tx, actor, id).await?;
        let ended = end_sessions(tx.connection(), id).await?;
        let event = Event {
            action: "staff.sessions_ended",
            target_kind: TARGET,
            target_id: id,
            reason: Some(reason),
            changes: json!({ "sessions": { "from": ended, "to": 0 } }),
        };
        self.record(tx.connection(), actor, event).await?;
        self.tell(tx.connection(), actor, id, AccessChange::SessionsEnded)
            .await?;
        tx.commit().await?;
        Ok(ended)
    }

    /// Carries out an approved change of roles. False when the roles are no longer the
    /// ones it was asked for, or the member is out of reach.
    pub(crate) async fn carry_out_roles(
        &self,
        tx: &mut StaffTx,
        actor: Actor,
        id: Uuid,
        change: &Value,
        reason: &str,
    ) -> Result<bool, StaffError> {
        let (Some(from), Some(to)) = (role_list(&change["from"]), role_list(&change["to"])) else {
            return Ok(false);
        };
        let Some(held) = hold_quietly(tx, actor, id).await? else {
            return Ok(false);
        };
        if held.roles != from {
            return Ok(false);
        }
        self.set_roles(tx.connection(), actor, id, &from, &to, Some(reason))
            .await?;
        Ok(true)
    }

    /// Carries out an approved restoring. False when they are no longer suspended.
    pub(crate) async fn carry_out_restore(
        &self,
        tx: &mut StaffTx,
        actor: Actor,
        id: Uuid,
        reason: &str,
    ) -> Result<bool, StaffError> {
        match hold_quietly(tx, actor, id).await? {
            Some(held) if held.suspended => {
                self.lift(tx.connection(), actor, id, Some(reason)).await?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    async fn set_roles(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        id: Uuid,
        from: &[Role],
        to: &[Role],
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let taken: Vec<&str> = keys(from)
            .into_iter()
            .filter(|key| !to.iter().any(|role| role.key() == *key))
            .collect();
        let given: Vec<&str> = keys(to)
            .into_iter()
            .filter(|key| !from.iter().any(|role| role.key() == *key))
            .collect();
        sqlx::query!(
            "DELETE FROM staff_roles WHERE user_id = $1 AND role = ANY($2)",
            id,
            &taken as &[&str],
        )
        .execute(&mut *connection)
        .await
        .map_err(last_owner_refused)?;
        sqlx::query!(
            "INSERT INTO staff_roles (user_id, role) SELECT $1, unnest($2::text[])",
            id,
            &given as &[&str],
        )
        .execute(&mut *connection)
        .await?;
        let event = Event {
            action: "staff.roles_changed",
            target_kind: TARGET,
            target_id: id,
            reason,
            changes: json!({ "roles": { "from": keys(from), "to": keys(to) } }),
        };
        self.record(&mut *connection, actor, event).await?;
        self.lose_rights(&mut *connection, actor, id, from, to)
            .await?;
        self.tell(connection, actor, id, AccessChange::Roles)
            .await?;
        Ok(())
    }

    async fn lift(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        id: Uuid,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        sqlx::query!("DELETE FROM staff_suspensions WHERE user_id = $1", id)
            .execute(&mut *connection)
            .await?;
        let event = Event {
            action: "staff.restored",
            target_kind: TARGET,
            target_id: id,
            reason,
            changes: json!({ "suspended": { "from": true, "to": false } }),
        };
        self.record(&mut *connection, actor, event).await?;
        self.tell(connection, actor, id, AccessChange::Restored)
            .await?;
        Ok(())
    }

    /// Ends what someone started with a right they no longer hold (D-195): their open
    /// requests of a kind that needs it, and, without `platform.staff.manage`, their
    /// open invitations. `after` is empty for a suspension.
    async fn lose_rights(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        id: Uuid,
        before: &[Role],
        after: &[Role],
    ) -> Result<(), StaffError> {
        let holds = |roles: &[Role], permission| roles.iter().any(|role| role.allows(permission));
        let lost: Vec<&str> = Kind::ALL
            .into_iter()
            .filter(|kind| holds(before, kind.permission()) && !holds(after, kind.permission()))
            .map(Kind::key)
            .collect();
        if lost.is_empty() {
            return Ok(());
        }
        self.cancel_requests_of(&mut *connection, actor, id, &lost)
            .await?;
        if holds(before, Permission::StaffManage) && !holds(after, Permission::StaffManage) {
            invitation::withdraw_all_from(self, connection, actor, id).await?;
        }
        Ok(())
    }

    async fn tell(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        id: Uuid,
        change: AccessChange,
    ) -> Result<(), sqlx::Error> {
        let notice = Notice::AccessChanged { user: id, change };
        let (job, now) = (self.ids.next_id(), self.clock.now());
        notice::queue(connection, notice, job, now, actor.request_id).await
    }
}

/// A typed field, its problem added to the others.
fn collect<'a>(
    result: Result<Option<&'a str>, StaffError>,
    problems: &mut Vec<(&'static str, &'static str)>,
) -> Result<&'a str, StaffError> {
    match result {
        Ok(text) => Ok(text.unwrap_or_default()),
        Err(StaffError::Invalid(mut more)) => {
            problems.append(&mut more);
            Ok("")
        }
        Err(error) => Err(error),
    }
}

/// Serialises every change to staff access, so that two cannot both leave the platform
/// without an owner. The database takes the same lock before it counts.
async fn lock(connection: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::query!("SELECT pg_advisory_xact_lock(hashtextextended('staff_access', 0))")
        .fetch_one(connection)
        .await?;
    Ok(())
}

/// Takes the lock and reads the member. Nobody changes their own access; anyone who is
/// not a staff account answers like a missing one.
async fn hold(tx: &mut StaffTx, actor: Actor, id: Uuid) -> Result<Held, StaffError> {
    if id == actor.user.0 {
        return Err(StaffError::NotAllowed);
    }
    hold_quietly(tx, actor, id)
        .await?
        .ok_or(StaffError::NotFound)
}

async fn hold_quietly(
    tx: &mut StaffTx,
    actor: Actor,
    id: Uuid,
) -> Result<Option<Held>, StaffError> {
    if id == actor.user.0 {
        return Ok(None);
    }
    lock(tx.connection()).await?;
    let row = sqlx::query!(
        r#"SELECT coalesce(array_agg(r.role) FILTER (WHERE r.role IS NOT NULL), '{}')
                      AS "roles!: Vec<String>",
                  EXISTS (SELECT 1 FROM staff_suspensions s WHERE s.user_id = u.id)
                      AS "suspended!"
             FROM users u
             LEFT JOIN staff_roles r ON r.user_id = u.id
            WHERE u.id = $1 AND u.is_staff
            GROUP BY u.id"#,
        id,
    )
    .fetch_optional(tx.connection())
    .await?;
    Ok(row.map(|row| Held {
        roles: known(&row.roles),
        suspended: row.suspended,
    }))
}

/// Whether a request about this member is still open.
async fn request_open(
    connection: &mut PgConnection,
    id: Uuid,
    now: time::OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM approval_requests
                WHERE target_kind = $1 AND target_id = $2
                  AND status IN ('pending', 'returned', 'approved') AND expires_at > $3
           ) AS "found!""#,
        TARGET,
        id,
        now,
    )
    .fetch_one(connection)
    .await
}

/// Whether this member is the only active platform owner who is not suspended.
async fn last_owner(connection: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    let others = sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM staff_roles r JOIN users u ON u.id = r.user_id
                WHERE r.role = $1 AND r.user_id <> $2 AND u.status = 'active'
                  AND NOT EXISTS (SELECT 1 FROM staff_suspensions s WHERE s.user_id = r.user_id)
           ) AS "found!""#,
        Role::PlatformOwner.key(),
        id,
    )
    .fetch_one(connection)
    .await?;
    Ok(!others)
}

fn last_owner_refused(error: sqlx::Error) -> StaffError {
    let constraint = error.as_database_error().and_then(|e| e.constraint());
    if constraint == Some("staff_last_owner") {
        StaffError::LastOwner
    } else {
        error.into()
    }
}

async fn end_sessions(connection: &mut PgConnection, id: Uuid) -> Result<u64, sqlx::Error> {
    let ended = sqlx::query!("DELETE FROM sessions WHERE user_id = $1", id)
        .execute(connection)
        .await?;
    Ok(ended.rows_affected())
}

/// Roles as a request stores them. None when any is unknown.
fn role_list(value: &Value) -> Option<Vec<Role>> {
    let list: Vec<String> = value
        .as_array()?
        .iter()
        .map(|key| key.as_str().map(str::to_owned))
        .collect::<Option<_>>()?;
    let roles = known(&list);
    (roles.len() == list.len()).then_some(roles)
}
