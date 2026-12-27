//! Emails to people about a workspace. A job names what happened, and belongs to
//! whoever did it. The address, the text and any link are made when it runs, so
//! none of them is ever queued.

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use tickevents_jobs::{NewJob, enqueue};
use time::OffsetDateTime;
use uuid::Uuid;

pub const KIND: &str = "workspace.email";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "notice", rename_all = "snake_case")]
pub enum Notice {
    /// The link to join, for the invited address.
    Invitation {
        invitation: Uuid,
    },
    /// The link to take ownership of a workspace Tick'Events set up, for the invited
    /// address. Queued by the database function that creates it (migration 0019).
    WorkspaceOffered {
        invitation: Uuid,
    },
    /// Someone made this member an administrator, or no longer one.
    AdministratorChanged {
        membership: Uuid,
    },
    MemberSuspended {
        membership: Uuid,
    },
    MemberRestored {
        membership: Uuid,
    },
    MemberRemoved {
        membership: Uuid,
    },
    MemberSignedOut {
        membership: Uuid,
    },
    /// An owner offers this member ownership.
    OwnershipOffered {
        membership: Uuid,
    },
    /// This member is an owner now.
    OwnershipTaken {
        membership: Uuid,
    },
    /// Someone else became an owner, for everyone who was one until then.
    OwnerAdded {
        membership: Uuid,
    },
    WorkspaceClosed {
        membership: Uuid,
    },
    /// Tick'Events suspended the workspace, for each active owner. Queued by the
    /// database function that suspends it (migration 0018, D-199).
    WorkspaceSuspended {
        membership: Uuid,
    },
    /// Tick'Events lifted the suspension, for each active owner.
    WorkspaceRestored {
        membership: Uuid,
    },
}

/// Saves the notice with the caller's change.
pub(crate) async fn queue(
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
