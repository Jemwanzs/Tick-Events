//! Platform settings (P005 §37): typed, checked here, and kept with their history.
//!
//! Only settings that something reads are here; each arrives with the code that uses it.
//! What needs a deployment or a secret, such as addresses of services and keys, stays in
//! the environment and is never edited through the application.

use serde_json::{Value, json};
use sqlx::PgConnection;
use tickevents_accounts::{STAFF_IDLE_MINUTES, STAFF_SESSION_HOURS};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    Actor, Event, Permission, Staff, StaffError,
    approval::{Kind, NewRequest},
    typed,
};

/// What the number of a setting counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Minutes,
    Hours,
    Days,
}

impl Unit {
    pub fn key(self) -> &'static str {
        match self {
            Self::Minutes => "minutes",
            Self::Hours => "hours",
            Self::Days => "days",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    /// Staff are signed out after this long without use (D-130).
    StaffIdleMinutes,
    /// And after this long at most. Applies to sessions that start after a change.
    StaffSessionHours,
    /// How long a request may stay open, waiting for a decision or for being carried out.
    RequestDays,
    /// With nobody else who may approve, the person who asked waits this long (D-148).
    SingleApproverHours,
}

impl Setting {
    pub const ALL: [Self; 4] = [
        Self::StaffIdleMinutes,
        Self::StaffSessionHours,
        Self::RequestDays,
        Self::SingleApproverHours,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::StaffIdleMinutes => STAFF_IDLE_MINUTES,
            Self::StaffSessionHours => STAFF_SESSION_HOURS,
            Self::RequestDays => "approvals.request_days",
            Self::SingleApproverHours => "approvals.single_approver_hours",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|setting| setting.key() == key)
    }

    pub fn unit(self) -> Unit {
        match self {
            Self::StaffIdleMinutes => Unit::Minutes,
            Self::StaffSessionHours | Self::SingleApproverHours => Unit::Hours,
            Self::RequestDays => Unit::Days,
        }
    }

    /// The smallest and largest value allowed (D-189). The longest wait stays within the
    /// shortest life of a request, so that a request never expires before it may be
    /// approved.
    pub fn range(self) -> (i64, i64) {
        match self {
            Self::StaffIdleMinutes => (5, 60),
            Self::StaffSessionHours => (1, 24),
            Self::RequestDays => (3, 30),
            Self::SingleApproverHours => (24, 72),
        }
    }

    /// Whether going from one value to the other makes the platform less safe. Such a
    /// change waits for someone else's approval (D-147); the opposite applies at once.
    pub fn loosens(self, from: i64, to: i64) -> bool {
        match self {
            Self::StaffIdleMinutes | Self::StaffSessionHours => to > from,
            Self::SingleApproverHours => to < from,
            Self::RequestDays => false,
        }
    }

    pub(crate) fn check(self, value: i64) -> Result<(), StaffError> {
        let (least, most) = self.range();
        if (least..=most).contains(&value) {
            Ok(())
        } else {
            Err(StaffError::Invalid(vec![("value", "OUT_OF_RANGE")]))
        }
    }
}

/// A setting as it is now.
#[derive(Debug)]
pub struct SettingState {
    pub setting: Setting,
    pub value: i64,
    pub version: i32,
    /// Nobody until someone changes it.
    pub updated_by: Option<String>,
    pub updated_at: OffsetDateTime,
    /// The request to change it that is still open, if there is one.
    pub open_request: Option<Uuid>,
}

/// What became of a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Changed {
    Done,
    /// It loosens a rule, so it waits for approval as this request.
    Requested(Uuid),
}

impl Staff {
    pub async fn settings(
        &self,
        user: tickevents_core::id::UserId,
    ) -> Result<Vec<SettingState>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::SettingsManage)).await?;
        let now = self.clock.now();
        let rows = sqlx::query!(
            r#"SELECT s.key AS "key!", (s.value #>> '{}')::bigint AS "value!",
                      s.version AS "version!", s.updated_at AS "updated_at!",
                      person_name(u.display_name, u.first_name, u.last_name) AS updated_by,
                      r.id AS "open_request?"
                 FROM platform_settings s
                 LEFT JOIN users u ON u.id = s.updated_by
                 LEFT JOIN approval_requests r ON r.target_kind = 'setting' AND r.target_id = s.id
                      AND r.status IN ('pending', 'returned', 'approved') AND r.expires_at > $1"#,
            now,
        )
        .fetch_all(tx.connection())
        .await?;
        // In the order of the code, which groups them.
        Ok(Setting::ALL
            .into_iter()
            .filter_map(|setting| {
                let row = rows.iter().find(|row| row.key == setting.key())?;
                Some(SettingState {
                    setting,
                    value: row.value,
                    version: row.version,
                    updated_by: row.updated_by.clone(),
                    updated_at: row.updated_at,
                    open_request: row.open_request,
                })
            })
            .collect())
    }

    /// Every change to one setting, newest first.
    pub async fn setting_history(
        &self,
        user: tickevents_core::id::UserId,
        setting: Setting,
        before: Option<Uuid>,
    ) -> Result<Vec<crate::Record>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::SettingsManage)).await?;
        let id = sqlx::query_scalar!(
            "SELECT id FROM platform_settings WHERE key = $1",
            setting.key()
        )
        .fetch_one(tx.connection())
        .await?;
        Ok(crate::records(tx.connection(), Some(("setting", id)), before).await?)
    }

    /// Applies a change that makes the platform safer, or asks for one that does not.
    pub async fn change_setting(
        &self,
        actor: Actor,
        setting: Setting,
        version: i32,
        value: i64,
        reason: Option<&str>,
    ) -> Result<Changed, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::SettingsManage))
            .await?;
        actor.must_be_confirmed()?;
        let reason = typed("reason", reason, true)?;
        setting.check(value)?;
        let current = current(tx.connection(), setting).await?;
        if current.version != version {
            return Err(StaffError::Stale);
        }
        if current.value == value {
            return Err(StaffError::Invalid(vec![("value", "UNCHANGED")]));
        }
        if setting.loosens(current.value, value) {
            let change = json!({ "key": setting.key(), "from": current.value, "to": value });
            let request = NewRequest {
                kind: Kind::SettingChange,
                target_kind: "setting",
                target_id: current.id,
                change,
                reason: reason.unwrap_or_default(),
            };
            let id = self.ask(&mut tx, actor, request).await?;
            tx.commit().await?;
            return Ok(Changed::Requested(id));
        }
        self.apply(
            tx.connection(),
            actor,
            setting,
            current.value,
            value,
            reason,
        )
        .await?;
        tx.commit().await?;
        Ok(Changed::Done)
    }

    /// Makes the change and records it, with the value before.
    pub(crate) async fn apply(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        setting: Setting,
        from: i64,
        to: i64,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let id = sqlx::query_scalar!(
            "UPDATE platform_settings
                SET value = $2, version = version + 1, updated_by = $3, updated_at = $4
              WHERE key = $1
          RETURNING id",
            setting.key(),
            json!(to),
            actor.user.0,
            self.clock.now(),
        )
        .fetch_one(&mut *connection)
        .await?;
        let event = Event {
            action: "setting.changed",
            target_kind: "setting",
            target_id: id,
            reason,
            changes: json!({ "value": { "from": from, "to": to } }),
        };
        self.record(connection, actor, event).await?;
        Ok(())
    }
}

pub(crate) struct Current {
    pub id: Uuid,
    pub value: i64,
    pub version: i32,
}

/// Held until the transaction ends, so that two changes come one after the other.
pub(crate) async fn current(
    connection: &mut PgConnection,
    setting: Setting,
) -> Result<Current, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT id, (value #>> '{}')::bigint AS "value!", version
             FROM platform_settings WHERE key = $1 FOR UPDATE"#,
        setting.key(),
    )
    .fetch_one(connection)
    .await?;
    Ok(Current {
        id: row.id,
        value: row.value,
        version: row.version,
    })
}

/// A whole number of hours or days, as the approval engine uses them.
pub(crate) async fn number(
    connection: &mut PgConnection,
    setting: Setting,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT (value #>> '{}')::bigint AS "value!" FROM platform_settings WHERE key = $1"#,
        setting.key(),
    )
    .fetch_one(connection)
    .await
}

/// The change a setting request holds, as the engine reads it back.
pub(crate) fn parse_change(change: &Value) -> Option<(Setting, i64, i64)> {
    let setting = Setting::from_key(change.get("key")?.as_str()?)?;
    let from = change.get("from")?.as_i64()?;
    let to = change.get("to")?.as_i64()?;
    Some((setting, from, to))
}
