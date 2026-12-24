//! Sends the emails to the people who run Tick'Events itself.

use tickevents_jobs::{Failure, Job};
use tickevents_staff::notice::{Notice, recipient};
use tickevents_tenancy::{AccessError, StaffTx};

use crate::{letter::Letter, notices::Notices};

impl Notices {
    /// Read as the person who asked, in a staff transaction like theirs. Someone who is
    /// no longer staff has no request left to tell anyone about.
    pub async fn send_for_staff(&self, job: Job) -> Result<(), Failure> {
        let notice: Notice = serde_json::from_value(job.payload.clone())
            .map_err(|_| Failure::Permanent("payload_not_valid"))?;
        let user = job.user.ok_or(Failure::Permanent("no_sender"))?;
        let mut tx = match StaffTx::begin(&self.pool, user).await {
            Ok(tx) => tx,
            Err(AccessError::NotFound | AccessError::Staff) => return Ok(()),
            Err(AccessError::Database(error)) => return Err(error.into()),
        };
        let to = recipient(&mut tx, notice).await?;
        // Not held open while the provider answers.
        drop(tx);
        let Some(to) = to else { return Ok(()) };
        let letter = match notice {
            Notice::ApprovalRequested { request, .. } => {
                let link = format!("{}/console/approvals/{request}", self.web_origin.as_str());
                Letter::new("A request waits for a decision")
                    .text(
                        "Someone on the Tick'Events staff has asked for a change that needs \
                         approval. Open the console to see what it would change and why.",
                    )
                    .text(
                        "You are told as a platform owner, also when you asked for it yourself. \
                         If you did not expect this request, check who asked for it.",
                    )
                    .button("Open the request", link)
                    .footer(
                        "You received this message because you are a Tick'Events platform owner.",
                    )
            }
        };
        self.deliver(job.id, &to, &letter).await
    }
}
