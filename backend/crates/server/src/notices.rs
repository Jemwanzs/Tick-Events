//! Emails to a person about their own account.
//!
//! A job names the notice, and the person is the one the job belongs to. The
//! address and the text are looked up when it runs, so neither is ever queued.

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tickevents_email::{Address, Mailer, Message, SendError};
use tickevents_jobs::{Failure, Job};

pub const KIND: &str = "account.email";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "notice", rename_all = "snake_case")]
pub enum Notice {
    /// Someone tried to register an address that already has an account. The
    /// screen does not say so; only the owner is told.
    AccountExists,
}

pub async fn send(pool: PgPool, mailer: Arc<Mailer>, job: Job) -> Result<(), Failure> {
    let notice: Notice = serde_json::from_value(job.payload.clone())
        .map_err(|_| Failure::Permanent("payload_not_valid"))?;
    let user = job.user.ok_or(Failure::Permanent("no_recipient"))?;

    let mut tx = job.begin(&pool).await?;
    let email = sqlx::query_scalar!(
        "SELECT email FROM users WHERE id = $1 AND status = 'active'",
        user.0
    )
    .fetch_optional(tx.connection())
    .await?
    .ok_or(Failure::Permanent("no_recipient"))?;
    // Not held open while the provider answers.
    tx.commit().await?;

    let to = email
        .parse()
        .map_err(|_| Failure::Permanent("address_not_valid"))?;
    mailer
        .send(job.id, &text(notice, to))
        .await
        .map_err(|error| match error {
            SendError::Temporary(code) => Failure::Retry(code),
            SendError::Permanent(code) => Failure::Permanent(code),
        })
}

// English only for now. People have no language setting yet.

fn text(notice: Notice, to: Address) -> Message {
    let (subject, text) = match notice {
        Notice::AccountExists => (
            "You already have a Tick'Events account",
            "Someone tried to create a Tick'Events account with this email address, \
             but you already have one.\n\n\
             If it was you, sign in with your existing password, or reset it if you \
             have forgotten it.\n\n\
             If it was not you, you don't need to do anything. Your account has not \
             changed.",
        ),
    };
    Message {
        to,
        subject: subject.to_owned(),
        text: text.to_owned(),
    }
}

/// The message of the `email-check` command.
pub fn check(to: Address) -> Message {
    Message {
        to,
        subject: "Tick'Events email check".to_owned(),
        text: "Email from Tick'Events is set up correctly.".to_owned(),
    }
}
