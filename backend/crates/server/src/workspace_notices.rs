//! Sends the emails about a workspace, to people who are in it or invited.

use tickevents_accounts::Secret;
use tickevents_jobs::{Failure, Job};
use tickevents_tenancy::JobTx;
use tickevents_workspaces::{INVITED, OFFERED, add_link, notice::Notice};
use uuid::Uuid;

use crate::{letter::Letter, notices::Notices};

const QUESTIONS: &str = "If you have questions, ask the people who run the workspace.";

const NOT_EXPECTED: &str = "If you did not expect this, change your password at once.";

impl Notices {
    pub async fn send_for_workspace(&self, job: Job) -> Result<(), Failure> {
        let notice: Notice = serde_json::from_value(job.payload.clone())
            .map_err(|_| Failure::Permanent("payload_not_valid"))?;
        let mut tx = job.begin(&self.pool).await?;
        let prepared = match notice {
            Notice::Invitation { invitation } => self.invitation(&mut tx, invitation).await?,
            Notice::WorkspaceOffered { invitation } => self.offer(&mut tx, invitation).await?,
            Notice::AdministratorChanged { membership }
            | Notice::MemberSuspended { membership }
            | Notice::MemberRestored { membership }
            | Notice::MemberRemoved { membership }
            | Notice::MemberSignedOut { membership }
            | Notice::OwnershipOffered { membership }
            | Notice::OwnershipTaken { membership }
            | Notice::OwnerAdded { membership }
            | Notice::WorkspaceClosed { membership }
            | Notice::WorkspaceSuspended { membership }
            | Notice::WorkspaceRestored { membership } => {
                about(&mut tx, notice, membership).await?
            }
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

    /// The invitation to own a workspace that Tick'Events set up. Staff chose its
    /// name, so unlike other invitations this one may say it.
    async fn offer(
        &self,
        tx: &mut JobTx,
        invitation: Uuid,
    ) -> Result<Option<(String, Letter)>, Failure> {
        let secret = Secret::generate().map_err(|_| Failure::Retry("no_link"))?;
        let (id, now) = (Uuid::now_v7(), self.clock.now());
        let Some(to) = add_link(tx.connection(), invitation, &secret.hash(), id, now).await? else {
            return Ok(None);
        };
        let found = sqlx::query!(
            "SELECT t.name, i.sent_at, i.expires_at
               FROM invitations i JOIN tenants t ON t.id = i.tenant_id
              WHERE i.id = $1",
            invitation,
        )
        .fetch_one(tx.connection())
        .await?;
        let days = (found.expires_at - found.sent_at).whole_days();
        let link = format!(
            "{}/invitation#{}",
            self.web_origin.as_str(),
            secret.expose()
        );
        let letter = Letter::new("Your Tick'Events workspace is ready")
            .text(format!(
                "Tick'Events has set up the workspace \"{}\" for you. Accept the invitation to \
                 become its owner.",
                found.name,
            ))
            .button("Open invitation", link)
            .text(format!(
                "You need a Tick'Events account with this email address and two-step sign-in. \
                 You can create one when you open the invitation. It works once, for {days} days.",
            ))
            .text(
                "If you did not expect this, ignore this message. Nothing happens without you, \
                 and no account was created.",
            )
            .footer("You received this message because Tick'Events set up a workspace for you.");
        Ok(Some((to, letter)))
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
        r#"SELECT m.status, t.name, t.status AS workspace, coalesce(m.former_email, u.email) AS email,
                  EXISTS (SELECT 1 FROM membership_roles r
                           WHERE r.membership_id = m.id AND r.role = 'administrator') AS "administrator!",
                  EXISTS (SELECT 1 FROM membership_roles r
                           WHERE r.membership_id = m.id AND r.role = 'owner') AS "owner!",
                  EXISTS (SELECT 1 FROM ownership_offers o
                           WHERE o.to_membership_id = m.id AND o.status = 'pending') AS "offered!"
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
        (Notice::MemberSignedOut { .. }, "active" | "suspended") => {
            Letter::new("You were signed out of a workspace")
                .text(format!(
                    "Someone who runs the workspace \"{name}\" signed you out of it. Give your \
                     password again to open it. Nothing else in your account changed."
                ))
                .text(QUESTIONS)
        }
        (Notice::OwnershipOffered { .. }, "active") if found.offered => {
            Letter::new("You are offered ownership of a workspace")
                .text(format!(
                    "An owner of the workspace \"{name}\" wants to make you an owner. Open the \
                     workspace to accept or decline. The offer ends by itself in {} days.",
                    OFFERED.whole_days(),
                ))
                .text("An owner can do everything there, including closing the workspace.")
        }
        (Notice::OwnershipTaken { .. }, "active") if found.owner => {
            Letter::new("You are now an owner of a workspace")
                .text(format!("You accepted ownership of the workspace \"{name}\"."))
                .text("Turn on two-step sign-in to protect it.")
        }
        (Notice::OwnerAdded { .. }, "active" | "suspended") if found.owner => {
            Letter::new("A workspace has a new owner")
                .text(format!(
                    "The workspace \"{name}\" has another owner now. You are still one as well."
                ))
                .text(NOT_EXPECTED)
        }
        (Notice::OwnerAdded { .. }, "active" | "suspended") => {
            Letter::new("You handed over a workspace")
                .text(format!(
                    "The workspace \"{name}\" has a new owner. You are no longer an owner, and \
                     stay a member."
                ))
                .text(NOT_EXPECTED)
        }
        (Notice::WorkspaceClosed { .. }, _) if found.workspace == "closed" => {
            Letter::new("A workspace was closed")
                .text(format!(
                    "An owner closed the workspace \"{name}\". Nobody can open it any more. Its \
                     records are kept for as long as they have to be."
                ))
                .text(NOT_EXPECTED)
        }
        (Notice::WorkspaceSuspended { .. }, "active") if found.workspace == "suspended" => {
            Letter::new("A workspace is suspended")
                .text(format!(
                    "Tick'Events has suspended the workspace \"{name}\". Nobody can open it \
                     while it is suspended. Its records are kept, and your account and your \
                     other workspaces are not affected."
                ))
                .text("You are told because you are an owner of this workspace.")
        }
        (Notice::WorkspaceRestored { .. }, "active") if found.workspace == "active" => {
            Letter::new("A workspace is open again")
                .text(format!(
                    "Tick'Events has lifted the suspension of the workspace \"{name}\". Its \
                     members can open it again, with the roles they had."
                ))
                .text("You are told because you are an owner of this workspace.")
        }
        // Something newer happened meanwhile, with its own message.
        _ => return Ok(None),
    };
    Ok(Some((to, letter)))
}
