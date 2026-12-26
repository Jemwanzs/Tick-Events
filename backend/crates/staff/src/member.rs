//! The staff register: who runs the platform, with which roles, and what was done to
//! their access. Changing it is in `change`.

use sqlx::PgConnection;
use tickevents_core::id::UserId;
use uuid::Uuid;

use crate::{Permission, Record, Role, Staff, StaffError, records};

/// One staff account. Someone whose last role ended stays listed, with none.
#[derive(Debug)]
pub struct Member {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    /// In the order of [`Role::ALL`].
    pub roles: Vec<Role>,
    /// A disabled account cannot sign in, whatever its roles.
    pub active: bool,
    /// Suspended staff keep their roles and have no staff access (D-194).
    pub suspended: bool,
}

impl Staff {
    /// Every staff account, by name.
    pub async fn members(&self, user: UserId) -> Result<Vec<Member>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::StaffRead)).await?;
        read(tx.connection(), None).await
    }

    /// One staff account. Anyone else answers like a missing one.
    pub async fn member(&self, user: UserId, id: Uuid) -> Result<Member, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::StaffRead)).await?;
        read(tx.connection(), Some(id))
            .await?
            .into_iter()
            .next()
            .ok_or(StaffError::NotFound)
    }

    /// What was done to one staff member's access, newest first.
    pub async fn member_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::StaffRead)).await?;
        if read(tx.connection(), Some(id)).await?.is_empty() {
            return Err(StaffError::NotFound);
        }
        Ok(records(tx.connection(), Some(("user", id)), before).await?)
    }
}

/// Staff accounts are visible to staff (`fellow_staff`); their roles come from
/// `staff_role_holders()`, which answers only in a staff transaction (D-190).
async fn read(connection: &mut PgConnection, id: Option<Uuid>) -> Result<Vec<Member>, StaffError> {
    let rows = sqlx::query!(
        r#"SELECT u.id AS "id!", u.email AS "email!", u.status = 'active' AS "active!",
                  coalesce(person_name(u.display_name, u.first_name, u.last_name), u.email)
                      AS "name!",
                  coalesce(array_agg(h.role) FILTER (WHERE h.role IS NOT NULL), '{}')
                      AS "roles!: Vec<String>",
                  EXISTS (SELECT 1 FROM staff_suspensions s WHERE s.user_id = u.id)
                      AS "suspended!"
             FROM users u
             LEFT JOIN staff_role_holders() h ON h.user_id = u.id
            WHERE u.is_staff AND ($1::uuid IS NULL OR u.id = $1)
            GROUP BY u.id
            ORDER BY 4, u.id"#,
        id,
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Member {
            id: row.id,
            name: row.name,
            email: row.email,
            roles: Role::ALL
                .into_iter()
                .filter(|role| row.roles.iter().any(|key| key == role.key()))
                .collect(),
            active: row.active,
            suspended: row.suspended,
        })
        .collect())
}
