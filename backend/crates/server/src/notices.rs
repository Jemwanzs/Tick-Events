//! Sends the emails about a person's own account.

use std::sync::Arc;

use sqlx::PgPool;
use tickevents_accounts::{
    AccountError, Secret,
    link::{self, Purpose},
    notice::Notice,
};
use tickevents_core::clock::Clock;
use tickevents_email::{Address, Mailer, Message, SendError};
use tickevents_jobs::{Failure, Job};
use uuid::Uuid;

use crate::config::WebOrigin;

const NOT_YOU: &str = "If it was not you, set a new password now: choose \"Forgot password\" \
                       where you sign in. Then check your account's security settings.";

pub struct Notices {
    pub pool: PgPool,
    pub clock: Arc<dyn Clock>,
    pub mailer: Mailer,
    pub web_origin: WebOrigin,
}

impl Notices {
    pub async fn send(&self, job: Job) -> Result<(), Failure> {
        let notice: Notice = serde_json::from_value(job.payload.clone())
            .map_err(|_| Failure::Permanent("payload_not_valid"))?;
        let user = job.user.ok_or(Failure::Permanent("no_recipient"))?;

        let mut tx = job.begin(&self.pool).await?;
        let person = sqlx::query!(
            r#"SELECT email, email_verified_at IS NOT NULL AS "verified!"
                 FROM users WHERE id = $1 AND status = 'active'"#,
            user.0
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(Failure::Permanent("no_recipient"))?;
        if notice == Notice::VerifyEmail && person.verified {
            // Confirmed in the meantime, or asked for without need.
            return Ok(());
        }
        // Made here and not when the job was saved, because a job holds no
        // secrets. If sending fails, the next attempt makes another.
        let secret = match purpose(notice) {
            Some(purpose) => {
                let (id, now) = (Uuid::now_v7(), self.clock.now());
                let made = link::create(tx.connection(), user, purpose, id, now).await;
                Some(made.map_err(|error| match error {
                    AccountError::Database(error) => error.into(),
                    _ => Failure::Retry("no_link"),
                })?)
            }
            None => None,
        };
        // Not held open while the provider answers.
        tx.commit().await?;

        let to = person
            .email
            .parse()
            .map_err(|_| Failure::Permanent("address_not_valid"))?;
        self.mailer
            .send(job.id, &self.message(notice, to, secret.as_ref()))
            .await
            .map_err(|error| match error {
                SendError::Temporary(code) => Failure::Retry(code),
                SendError::Permanent(code) => Failure::Permanent(code),
            })
    }

    // English only for now. People have no language setting yet. No message
    // repeats a name, because a stranger may have typed it.
    fn message(&self, notice: Notice, to: Address, secret: Option<&Secret>) -> Message {
        // After `#`, so that the browser never sends the value to a server.
        let link = |path: &str| {
            let secret = secret.map(Secret::expose).unwrap_or_default();
            format!("{}/{path}#{secret}", self.web_origin.as_str())
        };
        let (subject, text) = match notice {
            Notice::AccountExists => (
                "You already have a Tick'Events account",
                "Someone tried to create a Tick'Events account with this email address, \
                 but you already have one.\n\n\
                 If it was you, sign in with your existing password, or reset it if you \
                 have forgotten it.\n\n\
                 If it was not you, you don't need to do anything. Your account has not \
                 changed."
                    .to_owned(),
            ),
            Notice::VerifyEmail => (
                "Confirm your email address",
                format!(
                    "Open this link to confirm your email address and finish creating your \
                     Tick'Events account:\n\n{}\n\n\
                     The link works once, for {} hours. You will be asked for the password \
                     you chose.\n\n\
                     If you did not create an account, ignore this message. Without the \
                     link the account cannot be used.",
                    link("confirm-email"),
                    Purpose::VerifyEmail.lifetime().whole_hours(),
                ),
            ),
            Notice::ResetPassword => (
                "Set a new Tick'Events password",
                format!(
                    "Open this link to set a new password for your Tick'Events account:\
                     \n\n{}\n\n\
                     The link works once, for {} minutes. You will then be signed out \
                     everywhere.\n\n\
                     If you did not ask for this, ignore this message. Your password has \
                     not changed.",
                    link("reset-password"),
                    Purpose::ResetPassword.lifetime().whole_minutes(),
                ),
            ),
            Notice::PasswordChanged => (
                "Your Tick'Events password was changed",
                "The password of your Tick'Events account was just changed, and other \
                 devices were signed out.\n\n\
                 If it was not you, set a new password now, and change the password of \
                 your email account too."
                    .to_owned(),
            ),
            Notice::SecondStepOn => (
                "Two-step sign-in is on",
                format!(
                    "Signing in to your Tick'Events account now takes a code from your \
                     authenticator app as well as your password. Other devices were signed \
                     out.\n\n\
                     Keep your recovery codes somewhere safe. You need one if you lose your \
                     phone.\n\n{NOT_YOU}"
                ),
            ),
            Notice::SecondStepOff => (
                "Two-step sign-in is off",
                format!(
                    "Signing in to your Tick'Events account now takes only your password. \
                     Your recovery codes no longer work.\n\n{NOT_YOU}"
                ),
            ),
            Notice::RecoveryCodesReplaced => (
                "You have new recovery codes",
                format!(
                    "New recovery codes were made for your Tick'Events account. The old ones \
                     no longer work.\n\n{NOT_YOU}"
                ),
            ),
            Notice::RecoveryCodeUsed => (
                "A recovery code was used",
                format!(
                    "One of your recovery codes was just used in place of a code from your \
                     authenticator app. It does not work again.\n\n\
                     If you have lost your phone, turn two-step sign-in off and on again with \
                     your new one.\n\n{NOT_YOU}"
                ),
            ),
        };
        Message {
            to,
            subject: subject.to_owned(),
            text,
        }
    }
}

fn purpose(notice: Notice) -> Option<Purpose> {
    match notice {
        Notice::VerifyEmail => Some(Purpose::VerifyEmail),
        Notice::ResetPassword => Some(Purpose::ResetPassword),
        Notice::AccountExists
        | Notice::PasswordChanged
        | Notice::SecondStepOn
        | Notice::SecondStepOff
        | Notice::RecoveryCodesReplaced
        | Notice::RecoveryCodeUsed => None,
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
