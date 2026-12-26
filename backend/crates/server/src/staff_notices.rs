//! Sends the emails to the people who run Tick'Events itself, and to those invited to.

use tickevents_accounts::Secret;
use tickevents_jobs::{Failure, Job};
use tickevents_staff::{
    INVITED, Role, add_link,
    notice::{AccessChange, Notice, member_to_tell, owner_to_tell},
};
use tickevents_tenancy::{AccessError, StaffTx};
use uuid::Uuid;

use crate::{letter::Letter, notices::Notices};

impl Notices {
    /// Read as whoever queued it, in a staff transaction like theirs. Someone who is
    /// no longer staff has no request left to tell anyone about, and sends no
    /// invitation.
    pub async fn send_for_staff(&self, job: Job) -> Result<(), Failure> {
        let notice: Notice = serde_json::from_value(job.payload.clone())
            .map_err(|_| Failure::Permanent("payload_not_valid"))?;
        let user = job.user.ok_or(Failure::Permanent("no_sender"))?;
        let mut tx = match StaffTx::begin(&self.pool, user).await {
            Ok(tx) => tx,
            Err(AccessError::NotFound | AccessError::Staff) => return Ok(()),
            Err(AccessError::Database(error)) => return Err(error.into()),
        };
        let prepared = match notice {
            Notice::ApprovalRequested { request, owner } => {
                let to = owner_to_tell(&mut tx, request, owner).await?;
                to.map(|to| (to, self.approval_requested(request)))
            }
            Notice::Invitation { invitation } => self.staff_invitation(&mut tx, invitation).await?,
            Notice::AccessChanged { user, change } => member_to_tell(&mut tx, user)
                .await?
                .map(|(to, roles)| (to, self.access_changed(change, &roles))),
        };
        // Not held open while the provider answers.
        tx.commit().await?;
        match prepared {
            Some((to, letter)) => self.deliver(job.id, &to, &letter).await,
            None => Ok(()),
        }
    }

    fn approval_requested(&self, request: Uuid) -> Letter {
        let link = format!("{}/console/approvals/{request}", self.web_origin.as_str());
        Letter::new("A request waits for a decision")
            .text(
                "Someone on the Tick'Events staff has asked for a change that needs approval. \
                 Open the console to see what it would change and why.",
            )
            .text(
                "You are told as a platform owner, also when you asked for it yourself. If you \
                 did not expect this request, check who asked for it.",
            )
            .button("Open the request", link)
            .footer("You received this message because you are a Tick'Events platform owner.")
    }

    /// To the staff member whose access changed, so that a change they did not expect
    /// stands out. Roles by name; who changed it and why are in the console.
    fn access_changed(&self, change: AccessChange, roles: &[String]) -> Letter {
        let footer = "You received this message because you are on the Tick'Events staff.";
        let check = "If you did not expect this, tell a platform owner at once.";
        match change {
            AccessChange::Roles => {
                let names: Vec<&str> = roles
                    .iter()
                    .filter_map(|key| Role::from_key(key))
                    .map(role_name)
                    .collect();
                let now = if names.is_empty() {
                    "You no longer hold any staff role, so you have no access to the console. \
                     Your account stays a staff account."
                        .to_owned()
                } else {
                    format!("Your roles are now: {}.", names.join(", "))
                };
                Letter::new("Your Tick'Events staff roles changed")
                    .text(now)
                    .text(check)
                    .footer(footer)
            }
            AccessChange::Suspended => Letter::new("Your Tick'Events staff access is suspended")
                .text(
                    "Someone who runs Tick'Events suspended your staff access and signed you \
                     out everywhere. Your roles are kept until your access is restored.",
                )
                .text(check)
                .footer(footer),
            AccessChange::Restored => Letter::new("Your Tick'Events staff access is restored")
                .text("Your staff access is restored, with the roles you held before.")
                .text(check)
                .footer(footer),
            AccessChange::SessionsEnded => Letter::new("You were signed out of Tick'Events")
                .text(
                    "Someone who runs Tick'Events signed you out on every device. Sign in \
                     again to continue; your access has not changed.",
                )
                .text(check)
                .footer(footer),
        }
    }

    async fn staff_invitation(
        &self,
        tx: &mut StaffTx,
        invitation: Uuid,
    ) -> Result<Option<(String, Letter)>, Failure> {
        // Made here and not when the job was saved, because a job holds no secrets.
        let secret = Secret::generate().map_err(|_| Failure::Retry("no_link"))?;
        let (id, now) = (Uuid::now_v7(), self.clock.now());
        let found = add_link(tx.connection(), invitation, &secret.hash(), id, now).await?;
        let Some((to, _)) = found else {
            return Ok(None);
        };
        // After `#`, so that the browser never sends the value to a server.
        let link = format!(
            "{}/staff-invitation#{}",
            self.web_origin.as_str(),
            secret.expose()
        );
        let letter = Letter::new("You are invited to join the Tick'Events staff")
            .text(
                "Someone who runs Tick'Events has invited you to help run the platform. Open the \
                 invitation to see the roles it offers.",
            )
            .button("Open invitation", link)
            .text(format!(
                "You accept it while signed in with this email address, confirmed, and with \
                 two-step sign-in turned on. Staff use an account of their own: if this \
                 address already belongs to a workspace, it cannot join the staff. The link \
                 works once, for up to {} days.",
                INVITED.whole_days(),
            ))
            .text("If you did not expect this, ignore this message. Nothing happens without you.")
            .footer("You received this message because someone entered this email address.");
        Ok(Some((to, letter)))
    }
}

/// As the console names them. Emails are in English until letters are translated.
fn role_name(role: Role) -> &'static str {
    match role {
        Role::PlatformOwner => "Platform owner",
        Role::SuperAdministrator => "Super administrator",
        Role::OperationsAdministrator => "Operations administrator",
        Role::SecurityAdministrator => "Security administrator",
        Role::FinanceAdministrator => "Finance administrator",
        Role::SupportAdministrator => "Support administrator",
        Role::ComplianceAdministrator => "Compliance administrator",
        Role::PlatformAuditor => "Platform auditor",
    }
}
