//! Sends the emails about a workspace, to people who are in it or invited.

use tickevents_accounts::Secret;
use tickevents_jobs::{Failure, Job};
use tickevents_tenancy::JobTx;
use tickevents_workspaces::{INVITED, add_link, notice::Notice};
use uuid::Uuid;

use crate::{letter::Letter, notices::Notices};

const QUESTIONS: &str = "If you have questions, ask the people who run the workspace.";

impl Notices {
    pub async fn send_for_workspace(&self, job: Job) -> Result<(), Failure> {
        let notice: Notice = serde_json::from_value(job.payload.clone())
            .map_err(|_| Failure::Permanent("payload_not_valid"))?;
        let mut tx = job.begin(&self.pool).await?;
        let prepared = match notice {
            Notice::Invitation { invitation } => self.invitation(&mut tx, invitation).await?,
            Notice::AdministratorChanged { membership }
            | Notice::MemberSuspended { membership }
            | Notice::MemberRestored { membership }
            | Notice::MemberRemoved { membership } => about(&mut tx, notice, membership).await?,
        };
        // Not held open while the provider answers.
        tx.commit().await?;
        match prepared {
            Some((to, letter)) => self.deliver(job.id, &to, &letter).await,
            None => Ok(()),
        }
    }

    async fn invitation(
        &self,
        tx: &mut JobTx,
        invitation: Uuid,
    ) -> Result<Option<(String, Letter)>, Failure> {
        // Made here and not when the job was saved, because a job holds no secrets.
        let secret = Secret::generate().map_err(|_| Failure::Retry("no_link"))?;
        let (id, now) = (Uuid::now_v7(), self.clock.now());
        let to = add_link(tx.connection(), invitation, &secret.hash(), id, now).await?;
        // After `#`, so that the browser never sends the value to a server. The
        // message does not name the workspace: anyone can give one any name, and
        // would otherwise have us send their words to any address.
        let link = format!(
            "{}/invitation#{}",
            self.web_origin.as_str(),
            secret.expose()
        );
        let letter = Letter::new("You are invited to a Tick'Events workspace")
            .text(
                "Someone who organizes events with Tick'Events wants to work with you. Open the \
                 invitation to see which workspace it is for.",
            )
            .button("Open invitation", link)
            .text(format!(
                "You need a Tick'Events account with this email address. You can create one when \
                 you open the invitation. It works once, for {} days.",
                INVITED.whole_days(),
            ))
            .text(
                "If you did not expect this, ignore this message. Nothing happens without you, \
                 and no account was created.",
            )
            .footer("You received this message because someone entered this email address.");
        Ok(to.map(|to| (to, letter)))
    }
}

/// A message to a member about their own place in the workspace. They belong or
/// belonged to it, so its name is nothing new to them.
async fn about(
    tx: &mut JobTx,
    notice: Notice,
    membership: Uuid,
) -> Result<Option<(String, Letter)>, Failure> {
    let found = sqlx::query!(
        r#"SELECT m.status, t.name, coalesce(m.former_email, u.email) AS email,
                  EXISTS (SELECT 1 FROM membership_roles r
                           WHERE r.membership_id = m.id AND r.role = 'administrator') AS "administrator!"
             FROM memberships m
             JOIN tenants t ON t.id = m.tenant_id
             LEFT JOIN users u ON u.id = m.user_id
            WHERE m.id = $1"#,
        membership,
    )
    .fetch_optional(tx.connection())
    .await?
    .ok_or(Failure::Permanent("no_recipient"))?;
    let Some(to) = found.email else {
        return Ok(None);
    };
    let name = found.name;
    let letter = match (notice, found.status.as_str()) {
        (Notice::MemberSuspended { .. }, "suspended") => {
            Letter::new("Your access to a workspace is paused")
                .text(format!(
                    "You can't open the workspace \"{name}\" for now. Your Tick'Events account \
                     and your other workspaces are not affected."
                ))
                .text(QUESTIONS)
        }
        (Notice::MemberRestored { .. }, "active") => {
            Letter::new("You can open a workspace again")
                .text(format!(
                    "You have access to the workspace \"{name}\" again, with the roles you had."
                ))
                .text(QUESTIONS)
        }
        (Notice::MemberRemoved { .. }, "ended") => Letter::new("You were removed from a workspace")
            .text(format!(
                "You are no longer a member of the workspace \"{name}\". Your Tick'Events account \
                 and your other workspaces are not affected."
            ))
            .text(QUESTIONS),
        (Notice::AdministratorChanged { .. }, "active" | "suspended") if found.administrator => {
            Letter::new("You are now an administrator")
                .text(format!(
                    "An owner made you an administrator of the workspace \"{name}\". You can now \
                     change its settings, its people and what they may do."
                ))
                .text("Turn on two-step sign-in to protect it. Tell an owner if you did not expect this.")
        }
        (Notice::AdministratorChanged { .. }, "active" | "suspended") => {
            Letter::new("You are no longer an administrator")
                .text(format!(
                    "An owner changed your role in the workspace \"{name}\". You are still a member."
                ))
                .text(QUESTIONS)
        }
        // Something newer happened meanwhile, with its own message.
        _ => return Ok(None),
    };
    Ok(Some((to, letter)))
}
