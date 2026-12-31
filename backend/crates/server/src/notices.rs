//! Sends the emails about a person's own account.

use std::sync::Arc;

use sqlx::PgPool;
use tickevents_accounts::{
    AccountError, Secret,
    link::{self, Purpose},
    notice::Notice,
};
use tickevents_core::{clock::Clock, id::UserId};
use tickevents_email::{Address, Mailer, Message, SendError};
use tickevents_jobs::{Failure, Job};
use tickevents_tenancy::JobTx;
use uuid::Uuid;

use crate::{config::WebOrigin, letter::Letter};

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
        let Some(to) = recipient(&mut tx, notice, user).await? else {
            return Ok(());
        };
        let device = match notice {
            Notice::NewDevice { device } => device_name(&mut tx, device).await?,
            _ => None,
        };
        let case = match notice {
            Notice::SupportReplied { case } | Notice::SupportResolved { case } => {
                // The person's own case, read as them. Gone means nothing to say.
                let Some(number) = case_number(&mut tx, case).await? else {
                    return Ok(());
                };
                Some((case, number))
            }
            _ => None,
        };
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

        let letter = self.letter(notice, secret.as_ref(), device.as_deref(), case);
        self.deliver(job.id, &to, &letter).await
    }

    /// Hands a letter to the provider. The job's id keeps a repeat from being sent
    /// twice.
    pub(crate) async fn deliver(
        &self,
        job: Uuid,
        to: &str,
        letter: &Letter,
    ) -> Result<(), Failure> {
        let to = to
            .parse()
            .map_err(|_| Failure::Permanent("address_not_valid"))?;
        self.mailer
            .send(job, &letter.to(to))
            .await
            .map_err(|error| match error {
                SendError::Temporary(code) => Failure::Retry(code),
                SendError::Permanent(code) => Failure::Permanent(code),
            })
    }

    // English only for now: the interface has no other language either. No message
    // repeats a name or an address, because a stranger may have typed it.
    fn letter(
        &self,
        notice: Notice,
        secret: Option<&Secret>,
        device: Option<&str>,
        case: Option<(Uuid, i64)>,
    ) -> Letter {
        // Not a secret: the page asks the person to sign in.
        let (case_link, reference) = case.map_or_else(
            || (String::new(), String::new()),
            |(id, number)| {
                (
                    format!("{}/account/support/{id}", self.web_origin.as_str()),
                    format!("S-{number}"),
                )
            },
        );
        // After `#`, so that the browser never sends the value to a server.
        let link = |path: &str| {
            let secret = secret.map(Secret::expose).unwrap_or_default();
            format!("{}/{path}#{secret}", self.web_origin.as_str())
        };
        match notice {
            Notice::AccountExists => Letter::new("You already have a Tick'Events account")
                .text(
                    "Someone tried to use this email address for a Tick'Events account, but \
                     you already have one.",
                )
                .text(
                    "If it was you, sign in with your existing password, or reset it if you \
                     have forgotten it.",
                )
                .text(
                    "If it was not you, you don't need to do anything. Your account has not \
                     changed.",
                ),
            Notice::VerifyEmail => Letter::new("Confirm your email address")
                .text("Confirm your email address to finish creating your Tick'Events account.")
                .button("Confirm address", link("confirm-email"))
                .text(format!(
                    "The link works once, for {} hours. You will be asked for the password you \
                     chose.",
                    Purpose::VerifyEmail.lifetime().whole_hours(),
                ))
                .text(
                    "If you did not create an account, ignore this message. Without the link \
                     the account cannot be used.",
                ),
            Notice::ResetPassword => Letter::new("Set a new Tick'Events password")
                .text("You can now set a new password for your Tick'Events account.")
                .button("Set a new password", link("reset-password"))
                .text(format!(
                    "The link works once, for {} minutes. You will then be signed out \
                     everywhere.",
                    Purpose::ResetPassword.lifetime().whole_minutes(),
                ))
                .text(
                    "If you did not ask for this, ignore this message. Your password has not \
                     changed.",
                ),
            Notice::PasswordChanged => Letter::new("Your Tick'Events password was changed")
                .text(
                    "The password of your Tick'Events account was just changed, and other \
                     devices were signed out.",
                )
                .text(
                    "If it was not you, set a new password now, and change the password of your \
                     email account too.",
                ),
            Notice::SecondStepOn => Letter::new("Two-step sign-in is on")
                .text(
                    "Signing in to your Tick'Events account now takes a code from your \
                     authenticator app as well as your password. Other devices were signed out.",
                )
                .text(
                    "Keep your recovery codes somewhere safe. You need one if you lose your \
                     phone.",
                )
                .text(NOT_YOU),
            Notice::SecondStepReplaced => Letter::new("Your authenticator app was replaced")
                .text(
                    "Signing in to your Tick'Events account now takes a code from your new \
                     authenticator app. Codes from the old one no longer work, and other devices \
                     were signed out.",
                )
                .text("You also have new recovery codes. Keep them somewhere safe.")
                .text(NOT_YOU),
            Notice::SecondStepOff => Letter::new("Two-step sign-in is off")
                .text(
                    "Signing in to your Tick'Events account now takes only your password. Your \
                     recovery codes no longer work.",
                )
                .text(NOT_YOU),
            Notice::RecoveryCodesReplaced => Letter::new("You have new recovery codes")
                .text(
                    "New recovery codes were made for your Tick'Events account. The old ones no \
                     longer work.",
                )
                .text(NOT_YOU),
            Notice::RecoveryCodeUsed => Letter::new("A recovery code was used")
                .text(
                    "One of your recovery codes was just used in place of a code from your \
                     authenticator app. It does not work again.",
                )
                .text(
                    "If you have lost your phone, set up two-step sign-in again with your new \
                     one.",
                )
                .text(NOT_YOU),
            Notice::PasskeyAdded => Letter::new("A passkey was added to your account")
                .text(
                    "A passkey was just added to your Tick'Events account. It signs in on its \
                     own, unlocked by the device's PIN, fingerprint or face.",
                )
                .text(NOT_YOU),
            Notice::PasskeyRemoved => Letter::new("A passkey was removed from your account")
                .text(
                    "A passkey was just removed from your Tick'Events account. It no longer \
                     signs in.",
                )
                .text(NOT_YOU),
            Notice::CodesGuessed => Letter::new("Several wrong codes were entered")
                .text(
                    "Someone entered several wrong codes for the second step of your \
                     Tick'Events account. They may know your password. Further attempts are \
                     slowed down.",
                )
                .text(NOT_YOU),
            Notice::NewDevice { .. } => Letter::new("New sign-in to your account")
                .text(format!(
                    "Someone just signed in to your Tick'Events account with a browser we have \
                     not seen before: {}.",
                    device.unwrap_or("an unknown one"),
                ))
                .text(
                    "If it was you, you don't need to do anything. Private windows and cleared \
                     cookies also count as new.",
                )
                .text(NOT_YOU),
            Notice::ConfirmNewAddress { change } => Letter::new("Confirm your new email address")
                .text("Confirm that your Tick'Events account should use this address from now on.")
                .button("Confirm new address", link("confirm-new-email"))
                .text(format!(
                    "The link works once, for {} hours, where you are signed in.",
                    Purpose::ChangeEmail(change).lifetime().whole_hours(),
                ))
                .text(
                    "If you did not ask for this, ignore this message. Nothing changes without \
                     the link.",
                ),
            Notice::AddressChanged { .. } => Letter::new("Your email address was changed")
                .text(
                    "Your Tick'Events account now uses another email address. This one no \
                     longer signs in or receives messages about the account.",
                )
                .text(
                    "If it was not you, someone else can use your account. Contact Tick'Events \
                     at once.",
                ),
            Notice::BecameStaff => Letter::new("Your account is now a staff account")
                .text(
                    "This account now belongs to the people who run Tick'Events, and was signed \
                     out everywhere. Sign in again to use it.",
                )
                .text(
                    "It stays signed in for 12 hours at most, and for 30 minutes without use. It \
                     always needs a code from your authenticator app, and cannot join a \
                     workspace.",
                )
                .text(
                    "If you did not expect this, tell the person responsible for Tick'Events at \
                     your company now.",
                ),
            Notice::JoinedStaff => Letter::new("You joined the Tick'Events staff")
                .text(
                    "This account accepted an invitation and now belongs to the people who run \
                     Tick'Events. It was signed out everywhere except where you accepted.",
                )
                .text(
                    "Staff sessions are short. Sign-in always needs a code from your \
                     authenticator app, and the account cannot join a workspace.",
                )
                .text(
                    "If you did not accept an invitation, someone else can use your account. \
                     Contact Tick'Events at once.",
                ),
            Notice::AccountRestricted => Letter::new("Your Tick'Events account is restricted")
                .text(
                    "Tick'Events has restricted this account. It was signed out everywhere and \
                     cannot sign in for now. The workspaces it belongs to are not changed.",
                )
                .text("If you think this is a mistake, reply to Tick'Events support."),
            Notice::AccountRestored => Letter::new("Your Tick'Events account works again").text(
                "Tick'Events has lifted the restriction on this account. You can sign in \
                     again, and your workspaces are as they were.",
            ),
            Notice::SignedOutByStaff => Letter::new("Your Tick'Events account was signed out")
                .text(
                    "Tick'Events signed this account out on every device. Sign in again to go \
                     on; nothing else changed.",
                )
                .text(
                    "If you did not ask for this, change your password and check your \
                     two-step sign-in.",
                ),
            Notice::SupportReplied { .. } => Letter::new("Tick'Events support replied")
                .text(format!(
                    "There is a new reply in your support case {reference}. Sign in to \
                         read it and to answer."
                ))
                .button("Open the case", case_link),
            Notice::SupportResolved { .. } => {
                Letter::new("Your Tick'Events support case is resolved")
                    .text(format!(
                        "Tick'Events support resolved your case {reference}. Sign in to read \
                         how. If something is still wrong, reply in the case and it opens again."
                    ))
                    .button("Open the case", case_link)
            }
        }
    }
}

/// The address to write to, if the message still makes sense.
async fn recipient(
    tx: &mut JobTx,
    notice: Notice,
    user: UserId,
) -> Result<Option<String>, Failure> {
    let person = sqlx::query!(
        r#"SELECT email, email_verified_at IS NOT NULL AS "verified!", status = 'active' AS "active!"
             FROM users WHERE id = $1"#,
        user.0
    )
    .fetch_optional(tx.connection())
    .await?
    .ok_or(Failure::Permanent("no_recipient"))?;
    // A restricted account hears only that it is restricted, and only while it is.
    match (notice, person.active) {
        (Notice::AccountRestricted, false) => return Ok(Some(person.email)),
        (Notice::AccountRestricted, true) => return Ok(None),
        (_, false) => return Err(Failure::Permanent("no_recipient")),
        (_, true) => {}
    }
    match notice {
        // Confirmed in the meantime, or asked for without need.
        Notice::VerifyEmail if person.verified => Ok(None),
        // Nothing if a newer request took its place, or it was confirmed already.
        Notice::ConfirmNewAddress { change } => Ok(sqlx::query_scalar!(
            "SELECT new_email FROM email_changes WHERE id = $1 AND confirmed_at IS NULL",
            change,
        )
        .fetch_optional(tx.connection())
        .await?),
        Notice::AddressChanged { change } => Ok(sqlx::query_scalar!(
            "SELECT old_email FROM email_changes WHERE id = $1",
            change,
        )
        .fetch_optional(tx.connection())
        .await?),
        _ => Ok(Some(person.email)),
    }
}

/// The number of the person's own case, if it is theirs.
async fn case_number(tx: &mut JobTx, case: Uuid) -> Result<Option<i64>, Failure> {
    Ok(
        sqlx::query_scalar!("SELECT number FROM support_cases WHERE id = $1", case)
            .fetch_optional(tx.connection())
            .await?,
    )
}

/// Such as `Firefox on Android`.
async fn device_name(tx: &mut JobTx, device: Uuid) -> Result<Option<String>, Failure> {
    let device = sqlx::query!("SELECT browser, system FROM devices WHERE id = $1", device)
        .fetch_optional(tx.connection())
        .await?;
    Ok(
        device.and_then(|device| match (device.browser, device.system) {
            (Some(browser), Some(system)) => Some(format!("{browser} on {system}")),
            (one, other) => one.or(other),
        }),
    )
}

fn purpose(notice: Notice) -> Option<Purpose> {
    match notice {
        Notice::VerifyEmail => Some(Purpose::VerifyEmail),
        Notice::ResetPassword => Some(Purpose::ResetPassword),
        Notice::ConfirmNewAddress { change } => Some(Purpose::ChangeEmail(change)),
        Notice::AccountExists
        | Notice::PasswordChanged
        | Notice::SecondStepOn
        | Notice::SecondStepReplaced
        | Notice::SecondStepOff
        | Notice::RecoveryCodesReplaced
        | Notice::RecoveryCodeUsed
        | Notice::PasskeyAdded
        | Notice::PasskeyRemoved
        | Notice::CodesGuessed
        | Notice::NewDevice { .. }
        | Notice::AddressChanged { .. }
        | Notice::BecameStaff
        | Notice::JoinedStaff
        | Notice::AccountRestricted
        | Notice::AccountRestored
        | Notice::SignedOutByStaff
        | Notice::SupportReplied { .. }
        | Notice::SupportResolved { .. } => None,
    }
}

/// The message of the `email-check` command.
pub fn check(to: Address) -> Message {
    Letter::new("Tick'Events email check")
        .text("Email from Tick'Events is set up correctly.")
        .to(to)
}
