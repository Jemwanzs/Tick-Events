//! What happened in a workspace, and how it is protected.

use serde_json::Value;
use tickevents_audit::{Changes, record};
use tickevents_core::id::TenantId;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{Actor, Need, PAGE, Permission, WorkspaceError, Workspaces, notice::Notice};

/// One record of the audit trail.
#[derive(Debug)]
pub struct Record {
    pub id: Uuid,
    /// Such as `member.suspended`.
    pub action: String,
    /// Nobody for what the system did by itself.
    pub by: Option<Who>,
    /// Such as `membership`.
    pub target_kind: String,
    pub target_id: Uuid,
    /// The member it was about, if it was about one.
    pub target_name: Option<String>,
    pub reason: Option<String>,
    pub changes: Value,
    pub occurred_at: OffsetDateTime,
}

#[derive(Debug)]
pub struct Who {
    pub membership: Uuid,
    pub name: String,
}

#[derive(Debug)]
pub struct Security {
    /// The version of the workspace, sent back with a change.
    pub version: i32,
    pub second_step_required: bool,
    pub active_members: i64,
    /// Active members who have two-step sign-in.
    pub with_second_step: i64,
    pub suspended_members: i64,
}

impl Workspaces {
    /// The newest first. `member` limits it to what one member did or what was done
    /// to them; `before` is the last record already seen.
    pub async fn audit(
        &self,
        actor: Actor,
        tenant: TenantId,
        member: Option<Uuid>,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, WorkspaceError> {
        let need = Need::Permission(Permission::AuditRead);
        let (mut tx, _) = self.open(actor, tenant, need).await?;
        let records = sqlx::query!(
            r#"SELECT a.id, a.action, a.target_kind, a.target_id, a.reason, a.occurred_at,
                      a.changes::text AS "changes!",
                      bm.id AS "by_membership?", member_name(bm.status, bm.former_name, bu.display_name, bu.first_name, bu.last_name) AS by_name,
                      member_name(tm.status, tm.former_name, tu.display_name, tu.first_name, tu.last_name) AS target_name
                 FROM audit_events a
                 LEFT JOIN memberships bm ON bm.user_id = a.actor_user_id
                 LEFT JOIN users bu ON bu.id = bm.user_id
                 LEFT JOIN memberships tm ON a.target_kind = 'membership' AND tm.id = a.target_id
                 LEFT JOIN users tu ON tu.id = tm.user_id
                WHERE ($1::uuid IS NULL OR bm.id = $1 OR tm.id = $1)
                  AND ($2::uuid IS NULL OR (a.occurred_at, a.id) <
                       (SELECT occurred_at, id FROM audit_events WHERE id = $2))
                ORDER BY a.occurred_at DESC, a.id DESC LIMIT $3"#,
            member,
            before,
            i64::try_from(PAGE).unwrap_or(i64::MAX),
        )
        .fetch_all(tx.connection())
        .await?;
        Ok(records
            .into_iter()
            .map(|row| Record {
                id: row.id,
                action: row.action,
                by: row.by_membership.map(|membership| Who {
                    membership,
                    name: row.by_name.unwrap_or_default(),
                }),
                target_kind: row.target_kind,
                target_id: row.target_id,
                target_name: row.target_name,
                reason: row.reason,
                changes: serde_json::from_str(&row.changes).unwrap_or_default(),
                occurred_at: row.occurred_at,
            })
            .collect())
    }

    pub async fn security(
        &self,
        actor: Actor,
        tenant: TenantId,
    ) -> Result<Security, WorkspaceError> {
        let need = Need::Permission(Permission::SecurityRead);
        let (mut tx, _) = self.open(actor, tenant, need).await?;
        let row = sqlx::query!(
            r#"SELECT t.version, t.second_step_required,
                      count(*) FILTER (WHERE m.status = 'active') AS "active!",
                      count(*) FILTER (WHERE m.status = 'active' AND u.has_second_step) AS "protected!",
                      count(*) FILTER (WHERE m.status = 'suspended') AS "suspended!"
                 FROM tenants t
                 JOIN memberships m ON m.tenant_id = t.id
                 LEFT JOIN users u ON u.id = m.user_id
                WHERE t.id = $1
                GROUP BY t.id"#,
            tenant.0,
        )
        .fetch_one(tx.connection())
        .await?;
        Ok(Security {
            version: row.version,
            second_step_required: row.second_step_required,
            active_members: row.active,
            with_second_step: row.protected,
            suspended_members: row.suspended,
        })
    }

    /// Asks every member for two-step sign-in, or no longer. Who does not have it is
    /// stopped at their next request, until they turn it on. So the person who asks
    /// for it must have it themselves.
    pub async fn require_second_step(
        &self,
        actor: Actor,
        tenant: TenantId,
        version: i32,
        required: bool,
    ) -> Result<(), WorkspaceError> {
        let need = Need::Permission(Permission::SecurityUpdate);
        let (mut tx, _) = self.open(actor, tenant, need).await?;
        let old = sqlx::query!(
            r#"SELECT t.version, t.second_step_required, u.has_second_step AS "own!"
                 FROM tenants t JOIN users u ON u.id = $2
                WHERE t.id = $1 FOR UPDATE OF t"#,
            tenant.0,
            actor.user.0,
        )
        .fetch_one(tx.connection())
        .await?;
        if old.version != version {
            return Err(WorkspaceError::Stale);
        }
        if required && !old.own {
            return Err(WorkspaceError::SecondStepRequired);
        }
        if old.second_step_required == required {
            return Ok(());
        }
        sqlx::query!(
            "UPDATE tenants SET second_step_required = $2, version = version + 1, updated_at = now()
              WHERE id = $1",
            tenant.0,
            required,
        )
        .execute(tx.connection())
        .await?;
        let changes =
            Changes::none().field("secondStepRequired", old.second_step_required, required);
        let about = ("workspace", tenant.0);
        let event = self.event(actor, "workspace.security_changed", about, changes);
        record(&mut tx, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Asks a member to show who they are before they open this workspace again. For
    /// a lost phone or a session left open. Their other workspaces and their account
    /// are their own affair, so nothing ends there.
    pub async fn sign_out_member(
        &self,
        actor: Actor,
        tenant: TenantId,
        membership: Uuid,
    ) -> Result<(), WorkspaceError> {
        let permission = Permission::MembersSuspend;
        let (mut tx, _) = self
            .member_to_change(actor, tenant, membership, permission)
            .await?;
        sqlx::query!(
            "UPDATE memberships SET signed_out_at = $2, updated_at = now() WHERE id = $1",
            membership,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let about = ("membership", membership);
        let event = self.event(actor, "member.signed_out", about, Changes::none());
        record(&mut tx, event).await?;
        self.notify(&mut tx, actor, Notice::MemberSignedOut { membership })
            .await?;
        tx.commit().await?;
        Ok(())
    }
}
