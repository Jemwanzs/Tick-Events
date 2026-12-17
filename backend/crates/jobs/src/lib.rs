//! Background jobs in PostgreSQL. See `docs/adr/0007-background-jobs-in-postgresql.md`.
//!
//! [`enqueue`] saves a job in the caller's transaction, so it exists only if the
//! change behind it was saved. A [`Worker`] runs it at least once: a crash or a
//! lost connection can repeat it, so every handler must be safe to repeat.

use std::{collections::HashMap, fmt, pin::Pin, sync::Arc};

use serde_json::Value;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use tickevents_core::{
    clock::Clock,
    id::{TenantId, UserId},
};
use tickevents_tenancy::JobTx;
use time::{Duration, OffsetDateTime};
use tokio::{sync::watch, task::JoinSet};
use uuid::Uuid;

/// Runs before a job is given up. With the delays below, about three hours.
pub const MAX_ATTEMPTS: i32 = 10;
const FIRST_DELAY: Duration = Duration::seconds(30);
const LONGEST_DELAY: Duration = Duration::hours(1);

/// A handler is stopped after this long.
const TIME_LIMIT: std::time::Duration = std::time::Duration::from_secs(60);
/// Another worker may take over a job after this long. Well above the time
/// limit, so that two never run it at once unless their clocks disagree.
pub const LEASE: Duration = Duration::seconds(150);

const IDLE_PAUSE: std::time::Duration = std::time::Duration::from_secs(1);
const TROUBLE_PAUSE: std::time::Duration = std::time::Duration::from_secs(5);

#[derive(Debug)]
pub struct NewJob {
    pub id: Uuid,
    /// Subject and verb, such as `account.email`.
    pub kind: &'static str,
    /// References only. Never a secret, an address or the text of a message.
    pub payload: Value,
    pub run_at: OffsetDateTime,
    pub request_id: Option<Uuid>,
}

/// Adds a job to the caller's transaction. It belongs to the person and the
/// workspace that the transaction acts for.
pub async fn enqueue(connection: &mut PgConnection, job: NewJob) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO jobs (id, kind, tenant_id, user_id, payload, run_at, request_id)
         VALUES ($1, $2, current_tenant_id(), current_user_id(), $3, $4, $5)",
        job.id,
        job.kind,
        job.payload,
        job.run_at,
        job.request_id,
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// A job being run.
#[derive(Clone)]
pub struct Job {
    /// The same on every attempt. Use it as the idempotency key of outside calls.
    pub id: Uuid,
    pub kind: String,
    pub payload: Value,
    pub tenant: Option<TenantId>,
    pub user: Option<UserId>,
    /// 1 on the first run.
    pub attempt: i32,
    pub request_id: Option<Uuid>,
}

impl Job {
    /// Opens a transaction for the person and workspace of this job. Do not hold
    /// it open during an outside call.
    pub async fn begin(&self, pool: &PgPool) -> Result<JobTx, sqlx::Error> {
        JobTx::begin(pool, self.tenant, self.user).await
    }
}

impl fmt::Debug for Job {
    /// Leaves the payload out of logs.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Job")
            .field("id", &self.id)
            .field("kind", &self.kind)
            .field("attempt", &self.attempt)
            .finish_non_exhaustive()
    }
}

/// Why a job did not work. Codes are fixed lower-case text such as
/// `provider_busy`, because they are stored and logged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// May work later.
    Retry(&'static str),
    /// Cannot work, however often it is tried.
    Permanent(&'static str),
}

impl From<sqlx::Error> for Failure {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(%error, "database error in a job");
        Self::Retry("database")
    }
}

type Running = Pin<Box<dyn Future<Output = Result<(), Failure>> + Send>>;
type Handler = Arc<dyn Fn(Job) -> Running + Send + Sync>;

pub struct Worker {
    pool: PgPool,
    clock: Arc<dyn Clock>,
    handlers: HashMap<&'static str, Handler>,
}

impl Worker {
    pub fn new(pool: PgPool, clock: Arc<dyn Clock>) -> Self {
        Self {
            pool,
            clock,
            handlers: HashMap::new(),
        }
    }

    /// Runs jobs of this kind with `handler`. Kinds without one are left waiting,
    /// so an older worker does not spoil the jobs of a newer release.
    #[must_use]
    pub fn handle<F, R>(mut self, kind: &'static str, handler: F) -> Self
    where
        F: Fn(Job) -> R + Send + Sync + 'static,
        R: Future<Output = Result<(), Failure>> + Send + 'static,
    {
        self.handlers
            .insert(kind, Arc::new(move |job| Box::pin(handler(job))));
        self
    }

    /// Runs jobs until told to stop, and finishes the one in hand first.
    pub async fn run(&self, mut stop: watch::Receiver<bool>) {
        while !*stop.borrow() {
            let pause = match self.run_next().await {
                Ok(true) => continue,
                Ok(false) => IDLE_PAUSE,
                Err(error) => {
                    tracing::error!(%error, "cannot reach the job queue");
                    TROUBLE_PAUSE
                }
            };
            tokio::select! {
                changed = stop.changed() => if changed.is_err() { return },
                () = tokio::time::sleep(pause) => {}
            }
        }
    }

    /// Runs the job that has been due longest. `false` means none is due.
    pub async fn run_next(&self) -> Result<bool, sqlx::Error> {
        let Some(job) = self.claim().await? else {
            return Ok(false);
        };
        let outcome = if job.attempt > MAX_ATTEMPTS {
            // Its last run never reported back, so it may be what stops workers.
            Err(Failure::Permanent("abandoned"))
        } else {
            self.run_one(job.clone()).await
        };
        match outcome {
            Ok(()) => self.finish(&job).await?,
            Err(Failure::Retry(code)) if job.attempt < MAX_ATTEMPTS => {
                self.postpone(&job, code).await?;
            }
            Err(Failure::Retry(code) | Failure::Permanent(code)) => {
                self.give_up(&job, code).await?;
            }
        }
        Ok(true)
    }

    async fn run_one(&self, job: Job) -> Result<(), Failure> {
        let Some(handler) = self.handlers.get(job.kind.as_str()) else {
            return Err(Failure::Retry("no_handler"));
        };
        // A separate task keeps a panic away from the worker. Dropping the set
        // stops the task.
        let mut task = JoinSet::new();
        task.spawn(handler(job));
        match tokio::time::timeout(TIME_LIMIT, task.join_next()).await {
            Ok(Some(Ok(outcome))) => outcome,
            Ok(_) => Err(Failure::Retry("crashed")),
            Err(_) => Err(Failure::Retry("too_slow")),
        }
    }

    /// Takes one job. Moving `run_at` on is what keeps others away from it, and
    /// what hands it on if this worker dies.
    async fn claim(&self) -> Result<Option<Job>, sqlx::Error> {
        let kinds: Vec<String> = self
            .handlers
            .keys()
            .map(|kind| (*kind).to_owned())
            .collect();
        let now = self.clock.now();
        let mut tx = self.queue().await?;
        let row = sqlx::query!(
            "UPDATE jobs SET attempts = attempts + 1, run_at = $2
              WHERE id = (
                  SELECT id FROM jobs
                   WHERE failed_at IS NULL AND run_at <= $1 AND kind = ANY ($3)
                   ORDER BY run_at
                   LIMIT 1
                   FOR UPDATE SKIP LOCKED)
              RETURNING id, kind, payload, tenant_id, user_id, attempts, request_id",
            now,
            now + LEASE,
            &kinds,
        )
        .fetch_optional(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(row.map(|row| Job {
            id: row.id,
            kind: row.kind,
            payload: row.payload,
            tenant: row.tenant_id.map(TenantId),
            user: row.user_id.map(UserId),
            attempt: row.attempts,
            request_id: row.request_id,
        }))
    }

    // The attempt number in each statement below leaves a job alone that another
    // worker has taken over in the meantime.

    async fn finish(&self, job: &Job) -> Result<(), sqlx::Error> {
        let mut tx = self.queue().await?;
        sqlx::query!(
            "DELETE FROM jobs WHERE id = $1 AND attempts = $2",
            job.id,
            job.attempt
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        tracing::info!(job_id = %job.id, kind = job.kind, attempt = job.attempt, request_id = ?job.request_id, "job done");
        Ok(())
    }

    async fn postpone(&self, job: &Job, code: &str) -> Result<(), sqlx::Error> {
        let wait = delay(job);
        let mut tx = self.queue().await?;
        sqlx::query!(
            "UPDATE jobs SET run_at = $3, last_error = $4 WHERE id = $1 AND attempts = $2",
            job.id,
            job.attempt,
            self.clock.now() + wait,
            code,
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        tracing::warn!(job_id = %job.id, kind = job.kind, attempt = job.attempt, request_id = ?job.request_id, code, wait_seconds = wait.whole_seconds(), "job will be tried again");
        Ok(())
    }

    async fn give_up(&self, job: &Job, code: &str) -> Result<(), sqlx::Error> {
        let mut tx = self.queue().await?;
        sqlx::query!(
            "UPDATE jobs SET failed_at = $3, last_error = $4 WHERE id = $1 AND attempts = $2",
            job.id,
            job.attempt,
            self.clock.now(),
            code,
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        tracing::error!(job_id = %job.id, kind = job.kind, attempt = job.attempt, request_id = ?job.request_id, code, "job failed for good");
        Ok(())
    }

    /// A transaction that may read and change the queue, and nothing of any
    /// person or workspace.
    async fn queue(&self) -> Result<Transaction<'static, Postgres>, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!("SELECT set_config('app.worker', 'on', true) AS worker")
            .fetch_one(&mut *tx)
            .await?;
        Ok(tx)
    }
}

/// Doubles each time, up to the longest. Up to a quarter more, depending on the
/// job, so that jobs that failed together do not all return together.
fn delay(job: &Job) -> Duration {
    let doublings = u32::try_from(job.attempt - 1).unwrap_or(0).min(20);
    let wait = (FIRST_DELAY * 2_i32.pow(doublings)).min(LONGEST_DELAY);
    let share = i32::from(job.id.as_bytes()[15]);
    wait + wait * share / 1024
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(id: u128, attempt: i32) -> Job {
        Job {
            id: Uuid::from_u128(id),
            kind: "test.kind".to_owned(),
            payload: serde_json::json!({ "note": "do-not-print" }),
            tenant: None,
            user: None,
            attempt,
            request_id: None,
        }
    }

    #[test]
    fn delays_double_up_to_an_hour() {
        let seconds: Vec<i64> = (1..=9).map(|n| delay(&job(0, n)).whole_seconds()).collect();
        assert_eq!(seconds, [30, 60, 120, 240, 480, 960, 1920, 3600, 3600]);
    }

    #[test]
    fn delays_differ_between_jobs() {
        let longest = delay(&job(255, 1));
        assert!(longest > Duration::seconds(37) && longest < Duration::seconds(38));
    }

    #[test]
    fn a_payload_is_not_printed() {
        assert!(!format!("{:?}", job(1, 1)).contains("do-not-print"));
    }
}
