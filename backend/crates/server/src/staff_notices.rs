//! Sends the emails to the people who run Tick'Events itself, and to those invited to.

use tickevents_accounts::Secret;
use tickevents_jobs::{Failure, Job};
use tickevents_staff::{
    INVITED, add_link,
    notice::{Notice, owner_to_tell},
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
