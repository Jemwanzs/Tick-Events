//! The background worker: which jobs exist, and who runs them.

use std::{sync::Arc, time::Duration};

use sqlx::PgPool;
use tickevents_core::clock::Clock;
use tickevents_email::Mailer;
use tickevents_jobs::Worker;
use tokio::{sync::watch, task::JoinSet};

use crate::notices;

/// Jobs run at once by one copy of the worker.
const AT_ONCE: usize = 4;
const CLEANING: Duration = Duration::from_secs(60 * 60);

/// Every kind of job and its handler.
pub fn jobs(pool: PgPool, clock: Arc<dyn Clock>, mailer: Mailer) -> Worker {
    let mailer = Arc::new(mailer);
    Worker::new(pool.clone(), clock).handle(notices::KIND, move |job| {
        notices::send(pool.clone(), mailer.clone(), job)
    })
}

/// Works until told to stop, then finishes the jobs in hand.
pub async fn run(
    pool: PgPool,
    clock: Arc<dyn Clock>,
    mailer: Mailer,
    mut stop: watch::Receiver<bool>,
) {
    let worker = Arc::new(jobs(pool.clone(), clock.clone(), mailer));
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
