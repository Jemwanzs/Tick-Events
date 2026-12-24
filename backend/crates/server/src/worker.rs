//! The background worker: which jobs exist, and who runs them.

use std::{sync::Arc, time::Duration};

use sqlx::PgPool;
use tickevents_accounts::notice as account;
use tickevents_core::clock::Clock;
use tickevents_email::Mailer;
use tickevents_jobs::Worker;
use tickevents_staff::notice as staff;
use tickevents_workspaces::notice as workspace;
use tokio::{sync::watch, task::JoinSet};

use crate::{config::WebOrigin, notices::Notices};

/// Jobs run at once by one copy of the worker.
const AT_ONCE: usize = 4;
const CLEANING: Duration = Duration::from_secs(60 * 60);

/// Every kind of job and its handler.
pub fn jobs(pool: PgPool, clock: Arc<dyn Clock>, mailer: Mailer, web_origin: WebOrigin) -> Worker {
    let notices = Arc::new(Notices {
        pool: pool.clone(),
        clock: clock.clone(),
        mailer,
        web_origin,
    });
    let for_workspaces = notices.clone();
    let for_staff = notices.clone();
    Worker::new(pool, clock)
        .handle(account::KIND, move |job| {
            let notices = notices.clone();
            async move { notices.send(job).await }
        })
        .handle(workspace::KIND, move |job| {
            let notices = for_workspaces.clone();
            async move { notices.send_for_workspace(job).await }
        })
        .handle(staff::KIND, move |job| {
            let notices = for_staff.clone();
            async move { notices.send_for_staff(job).await }
        })
}

/// Works until told to stop, then finishes the jobs in hand.
pub async fn run(
    pool: PgPool,
    clock: Arc<dyn Clock>,
    mailer: Mailer,
    web_origin: WebOrigin,
    mut stop: watch::Receiver<bool>,
) {
    let worker = Arc::new(jobs(pool.clone(), clock.clone(), mailer, web_origin));
    let mut tasks = JoinSet::new();
    for _ in 0..AT_ONCE {
        let (worker, stop) = (worker.clone(), stop.clone());
        tasks.spawn(async move { worker.run(stop).await });
    }
    tasks.spawn(async move {
        while !*stop.borrow() {
            match tickevents_limits::purge_expired(&pool, clock.now()).await {
                Ok(removed) => tracing::info!(removed, "expired limits removed"),
                Err(error) => tracing::error!(%error, "cannot remove expired limits"),
            }
            match tickevents_accounts::purge_expired(&pool, clock.now()).await {
                Ok(removed) => tracing::info!(removed, "expired sessions and links removed"),
                Err(error) => {
                    tracing::error!(%error, "cannot remove expired sessions and links");
                }
            }
            tokio::select! {
                changed = stop.changed() => if changed.is_err() { return },
                () = tokio::time::sleep(CLEANING) => {}
            }
        }
    });
    while let Some(result) = tasks.join_next().await {
        if let Err(error) = result {
            tracing::error!(%error, "part of the worker stopped unexpectedly");
        }
    }
}
