//! Emails to a person about their own account. A job names the notice, and the
//! person is the one the job belongs to. The address, the text and any link are
//! made when it runs, so none of them is ever queued.

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

use tickevents_jobs::{NewJob, enqueue};

pub const KIND: &str = "account.email";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "notice", rename_all = "snake_case")]
pub enum Notice {
    /// Someone tried to register, or move their account to, an address that already has an account. The
    /// screen does not say so; only the owner is told.
    AccountExists,
    /// A link that confirms the address.
    VerifyEmail,
    /// A link that sets a new password.
    ResetPassword,
    // The rest are so that the owner notices a change they did not make.
    PasswordChanged,
    SecondStepOn,
    /// Another authenticator app took the place of the one before.
    SecondStepReplaced,
    SecondStepOff,
    RecoveryCodesReplaced,
    /// Someone signed in, or confirmed who they are, with a recovery code.
    RecoveryCodeUsed,
    /// A passkey was added, or removed (D-197).
    PasskeyAdded,
    PasskeyRemoved,
    /// Someone has the password and is guessing codes.
    CodesGuessed,
    /// A sign-in from a browser not seen before.
    NewDevice {
        device: Uuid,
    },
    /// A link, sent to the new address, that takes it into use.
    ConfirmNewAddress {
        change: Uuid,
    },
    /// Sent to the address that was replaced.
    AddressChanged {
        change: Uuid,
    },
    /// The account now runs Tick'Events itself, appointed on the server.
    BecameStaff,
    /// The account accepted an invitation to the staff (D-192).
    JoinedStaff,
    /// Tick'Events restricted the account, which cannot sign in now. Queued by the
    /// database function that restricts it (migration 0020, D-292).
    AccountRestricted,
    /// Tick'Events restored it.
    AccountRestored,
    /// Tick'Events ended every session of the account.
    SignedOutByStaff,
    /// Tick'Events support replied in one of the person's cases (D-329). Queued by the
    /// database function that adds the reply (migration 0031). The email names the case,
    /// never the words of the reply.
    SupportReplied {
        case: Uuid,
    },
    /// Tick'Events support resolved one of the person's cases.
    SupportResolved {
        case: Uuid,
    },
}

/// Saves the notice with the caller's change, for the person it acts for.
pub async fn queue(
    connection: &mut PgConnection,
    notice: Notice,
    id: Uuid,
    now: OffsetDateTime,
    request_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    let payload =
        serde_json::to_value(notice).map_err(|error| sqlx::Error::Encode(error.into()))?;
    let job = NewJob {
        id,
        kind: KIND,
        payload,
        run_at: now,
        request_id,
    };
    enqueue(connection, job).await
}
