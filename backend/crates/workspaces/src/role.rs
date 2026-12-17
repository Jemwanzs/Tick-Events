//! Roles that an organizer defines.

use std::collections::BTreeSet;

use tickevents_audit::{Changes, record};
use tickevents_core::id::{TenantId, UserId};
use tickevents_tenancy::TenantTx;
use uuid::Uuid;

use crate::{
    Actor, DefaultRole, Need, Permission, RoleId, WorkspaceError, Workspaces, access::Access,
    checked_name,
};

/// More than any real team needs, and few enough to choose from.
const MOST_ROLES: i64 = 50;

#[derive(Debug)]
pub struct Role {
    pub id: RoleId,
    pub permissions: BTreeSet<Permission>,
    /// Active members who have it now.
    pub members: i64,
    /// Absent for the default roles, which nobody can change.
    pub custom: Option<Custom>,
}

#[derive(Debug)]
pub struct Custom {
    pub name: String,
    pub description: String,
    pub archived: bool,
    pub version: i32,
}

#[derive(Debug)]
pub struct NewRole {
    pub name: String,
    pub description: String,
    pub permissions: Vec<String>,
}

#[derive(Debug)]
pub struct RoleChange {
    pub version: i32,
    pub archived: bool,
    pub role: NewRole,
}

/// A role whose fields have been checked.
struct Checked<'a> {
    name: &'a str,
    description: &'a str,
    permissions: BTreeSet<Permission>,
}

impl NewRole {
    fn check(&self) -> Result<Checked<'_>, WorkspaceError> {
        let mut problems = Vec::new();
        let name = match checked_name(&self.name, 60) {
            Ok(name) => name,
            Err(WorkspaceError::Invalid(found)) => {
                problems.extend(found);
                ""
            }
            Err(error) => return Err(error),
        };
        // "Owner" for a role that is not the owner's would mislead.
        let key = name.to_lowercase().replace(' ', "_");
        if DefaultRole::from_key(&key).is_some() {
            problems.push(("name", "TAKEN"));
        }
        let description = self.description.trim();
        if description.chars().count() > 300 {
            problems.push(("description", "TOO_LONG"));
        } else if description.contains(char::is_control) {
            problems.push(("description", "NOT_VALID"));
        }
        let permissions: Option<BTreeSet<_>> = self
            .permissions
            .iter()
            .map(|name| Permission::from_name(name))
            .collect();
        if permissions.is_none() {
            problems.push(("permissions", "NOT_VALID"));
        }
        if !problems.is_empty() {
            return Err(WorkspaceError::Invalid(problems));
        }
        Ok(Checked {
            name,
            description,
            permissions: permissions.unwrap_or_default(),
        })
    }
}

impl Access {
    /// A role outlives the grants of whoever writes it, so each permission in it
    /// must be one they hold without an end.
    fn may_write(&self, permissions: &BTreeSet<Permission>) -> Result<(), WorkspaceError> {
        if permissions.iter().all(|one| self.may_give(*one, None)) {
            Ok(())
        } else {
            Err(WorkspaceError::NotAllowed)
        }
    }
}

impl Workspaces {
    /// The default roles, then the workspace's own by name.
    pub async fn roles(&self, user: UserId, tenant: TenantId) -> Result<Vec<Role>, WorkspaceError> {
        let need = Need::Permission(Permission::RolesRead);
        let (mut tx, _) = self.open(user, tenant, need).await?;
        let now = self.clock.now();
        let counts = sqlx::query!(
            r#"SELECT r.role, r.role_id, count(*) AS "members!"
                 FROM membership_roles r
                 JOIN memberships m ON m.tenant_id = r.tenant_id AND m.id = r.membership_id
                WHERE m.status = 'active' AND (r.expires_at IS NULL OR r.expires_at > $1)
                GROUP BY r.role, r.role_id"#,
            now,
        )
        .fetch_all(tx.connection())
        .await?;
        let members = |id: RoleId| {
            counts
                .iter()
                .find(|row| RoleId::from_columns(row.role.as_deref(), row.role_id) == Some(id))
                .map_or(0, |row| row.members)
        };
        let own = sqlx::query!(
            r#"SELECT r.id, r.name, r.description, r.status, r.version,
                      ARRAY(SELECT p.permission FROM role_permissions p
                             WHERE p.tenant_id = r.tenant_id AND p.role_id = r.id) AS "permissions!"
                 FROM roles r ORDER BY lower(r.name)"#,
        )
        .fetch_all(tx.connection())
        .await?;
        let defaults = DefaultRole::ALL.into_iter().map(|role| Role {
            id: RoleId::Default(role),
            permissions: role.permissions().iter().copied().collect(),
            members: members(RoleId::Default(role)),
            custom: None,
        });
        let own = own.into_iter().map(|row| Role {
            id: RoleId::Custom(row.id),
            permissions: known(&row.permissions),
            members: members(RoleId::Custom(row.id)),
            custom: Some(Custom {
                name: row.name,
                description: row.description,
                archived: row.status == "archived",
                version: row.version,
            }),
        });
        Ok(defaults.chain(own).collect())
    }

    pub async fn create_role(
        &self,
        actor: Actor,
        tenant: TenantId,
        new: NewRole,
    ) -> Result<Uuid, WorkspaceError> {
        let need = Need::Permission(Permission::RolesCreate);
        let (mut tx, access) = self.open(actor.user, tenant, need).await?;
        let new = new.check()?;
        access.may_write(&new.permissions)?;
        // One at a time in a workspace, so that the count below is right.
        sqlx::query_scalar!("SELECT id FROM tenants WHERE id = $1 FOR UPDATE", tenant.0)
            .fetch_one(tx.connection())
            .await?;
        let roles = sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM roles"#)
            .fetch_one(tx.connection())
            .await?;
        if roles >= MOST_ROLES {
            return Err(WorkspaceError::Invalid(vec![("name", "TOO_MANY_ROLES")]));
        }
        let id = self.ids.next_id();
        sqlx::query!(
            "INSERT INTO roles (id, tenant_id, name, description) VALUES ($1, $2, $3, $4)",
            id,
            tenant.0,
            new.name,
            new.description,
        )
        .execute(tx.connection())
        .await
        .map_err(name_taken)?;
        add_permissions(&mut tx, id, &new.permissions).await?;
        let changes = Changes::none().field("name", None::<&str>, new.name).field(
            "permissions",
            None::<&str>,
            names(&new.permissions),
        );
        let created = self.event(actor, "role.created", ("role", id), changes);
        record(&mut tx, created).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Takes effect for everyone who has the role, from their next request.
    pub async fn change_role(
        &self,
        actor: Actor,
        tenant: TenantId,
        id: Uuid,
        change: RoleChange,
    ) -> Result<(), WorkspaceError> {
        let need = Need::Permission(Permission::RolesUpdate);
        let (mut tx, access) = self.open(actor.user, tenant, need).await?;
        let new = change.role.check()?;
        let old = sqlx::query!(
            "SELECT name, description, status, version FROM roles WHERE id = $1 FOR UPDATE",
            id,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(WorkspaceError::NotFound)?;
        let had = sqlx::query_scalar!(
            "SELECT permission FROM role_permissions WHERE role_id = $1",
            id,
        )
        .fetch_all(tx.connection())
        .await?;
        let had = known(&had);
        // Taking away counts too: nobody weakens a role above their own.
        access.may_write(&had)?;
        access.may_write(&new.permissions)?;
        if old.version != change.version {
            return Err(WorkspaceError::Stale);
        }

        let status = if change.archived {
            "archived"
        } else {
            "active"
        };
        let mut changes = Changes::none();
        let mut changed = false;
        for (field, from, to) in [
            ("name", old.name.as_str(), new.name),
            ("description", old.description.as_str(), new.description),
            ("status", old.status.as_str(), status),
        ] {
            if from != to {
                changes = changes.field(field, from, to);
                changed = true;
            }
        }
        if had != new.permissions {
            changes = changes.field("permissions", names(&had), names(&new.permissions));
            changed = true;
        }
        if !changed {
            return Ok(());
        }
        sqlx::query!(
            "UPDATE roles SET name = $2, description = $3, status = $4,
                    version = version + 1, updated_at = now()
              WHERE id = $1",
            id,
            new.name,
            new.description,
            status,
        )
        .execute(tx.connection())
        .await
        .map_err(name_taken)?;
        sqlx::query!("DELETE FROM role_permissions WHERE role_id = $1", id)
            .execute(tx.connection())
            .await?;
        add_permissions(&mut tx, id, &new.permissions).await?;
        let event = self.event(actor, "role.changed", ("role", id), changes);
        record(&mut tx, event).await?;
        tx.commit().await?;
        Ok(())
    }
}

async fn add_permissions(
    tx: &mut TenantTx,
    role: Uuid,
    permissions: &BTreeSet<Permission>,
) -> Result<(), sqlx::Error> {
    let tenant = tx.tenant().0;
    sqlx::query!(
        "INSERT INTO role_permissions (tenant_id, role_id, permission)
         SELECT $1, $2, name FROM unnest($3::text[]) AS name",
        tenant,
        role,
        &names(permissions) as _,
    )
    .execute(tx.connection())
    .await?;
    Ok(())
}

fn names(permissions: &BTreeSet<Permission>) -> Vec<&'static str> {
    permissions.iter().map(|one| one.name()).collect()
}

fn known(names: &[String]) -> BTreeSet<Permission> {
    names
        .iter()
        .filter_map(|name| Permission::from_name(name))
        .collect()
}

fn name_taken(error: sqlx::Error) -> WorkspaceError {
    match error.as_database_error() {
        Some(found) if found.is_unique_violation() => {
            WorkspaceError::Invalid(vec![("name", "TAKEN")])
        }
        _ => error.into(),
    }
}
