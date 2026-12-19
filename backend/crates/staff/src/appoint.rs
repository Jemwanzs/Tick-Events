//! Appointing the first platform owner, on the server.

use sqlx::PgPool;
use thiserror::Error;
use tickevents_accounts::notice::{self, Notice};
use tickevents_audit::{AccountEvent, Changes, record_for_account};
use tickevents_core::{clock::Clock, id::IdSource, id::UserId};
use tickevents_tenancy::LookupTx;

use crate::Role;

#[derive(Debug, Error)]
pub enum AppointError {
    #[error("No account uses this address. Register it first, like anyone else")]
    NoAccount,
    #[error("The account is disabled")]
    Disabled,
    #[error("Confirm the address of this account first, with the link sent to it")]
    NotConfirmed,
    #[error("Turn on two-step sign-in for this account first")]
    NoSecondStep,
    #[error(
        "This account belongs, or belonged, to a workspace. Staff use a separate account: \
         register another address"
    )]
    Member,
    #[error("There is a platform owner already. This command only appoints the first one")]
    OwnerExists,
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Makes an existing account the first platform owner. `pool` must use the login of the
/// migrations: the application's own login has no right to do this.
///
/// The person registers, confirms their address and turns on two-step sign-in like
/// anyone else, so no password is ever chosen, typed or sent by someone else. All their
/// sessions end, so that the next one follows the rules for staff.
pub async fn appoint_first_owner(
    pool: &PgPool,
    email: &str,
    clock: &dyn Clock,
    ids: &dyn IdSource,
) -> Result<(), AppointError> {
    let mut tx = LookupTx::email(pool, email.trim()).await?;
    // Two commands at once would both find no owner.
    sqlx::query("LOCK TABLE staff_roles IN SHARE ROW EXCLUSIVE MODE")
        .execute(tx.connection())
        .await?;
    let exists = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM staff_roles WHERE role = $1) AS "exists!""#,
        Role::PlatformOwner.key(),
    )
    .fetch_one(tx.connection())
    .await?;
    if exists {
        return Err(AppointError::OwnerExists);
    }
    let user = sqlx::query_scalar!(
        "SELECT id FROM users WHERE lower(email) = lower($1)",
        email.trim(),
    )
    .fetch_optional(tx.connection())
    .await?
    .ok_or(AppointError::NoAccount)?;

    let mut tx = tx.into_user(UserId(user)).await?;
    // Held still, so that a sign-in or a change of the second step comes before or after.
    let account = sqlx::query!(
        r#"SELECT status = 'active' AS "active!", email_verified_at IS NOT NULL AS "confirmed!",
                  has_second_step
             FROM users WHERE id = $1 FOR UPDATE"#,
        user,
    )
    .fetch_one(tx.connection())
    .await?;
    if !account.active {
        return Err(AppointError::Disabled);
    }
    if !account.confirmed {
        return Err(AppointError::NotConfirmed);
    }
    if !account.has_second_step {
        return Err(AppointError::NoSecondStep);
    }
    sqlx::query!(
        "UPDATE users SET is_staff = true, updated_at = now() WHERE id = $1",
        user,
    )
    .execute(tx.connection())
    .await
    .map_err(|error| {
        let constraint = error.as_database_error().and_then(|e| e.constraint());
        if constraint == Some("memberships_not_staff_fkey") {
            AppointError::Member
        } else {
            error.into()
        }
    })?;
    sqlx::query!(
        "INSERT INTO staff_roles (user_id, role) VALUES ($1, $2)",
        user,
        Role::PlatformOwner.key(),
    )
    .execute(tx.connection())
    .await?;
    sqlx::query!("DELETE FROM sessions WHERE user_id = $1", user)
        .execute(tx.connection())
        .await?;

    let changes = Changes::none().field("role", None::<&str>, Role::PlatformOwner.key());
    let changes = serde_json::to_value(changes).map_err(|e| sqlx::Error::Encode(e.into()))?;
    sqlx::query!(
        "INSERT INTO platform_events (id, action, target_kind, target_id, changes)
         VALUES ($1, 'staff.appointed', 'user', $2, $3)",
        ids.next_id(),
        user,
        changes,
    )
    .execute(tx.connection())
    .await?;
    let event = AccountEvent {
        id: ids.next_id(),
        action: "account.became_staff",
        changes: Changes::none(),
        browser: None,
        system: None,
        request_id: None,
    };
    record_for_account(&mut tx, event).await?;
    let (id, now) = (ids.next_id(), clock.now());
    notice::queue(tx.connection(), Notice::BecameStaff, id, now, None).await?;
    tx.commit().await?;
    Ok(())
}
