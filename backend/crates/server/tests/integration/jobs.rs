//! The job queue and the emails it sends, against real PostgreSQL.

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use serde_json::json;
use sqlx::PgPool;
use tickevents_accounts::notice;
use tickevents_core::clock::ManualClock;
use tickevents_email::{Delivery, Mailer};
use tickevents_jobs::{Failure, Job, LEASE, MAX_ATTEMPTS, NewJob, Worker, enqueue};
use tickevents_server::worker;
use tickevents_tenancy::{TenantTx, UserTx};
use time::{Duration, OffsetDateTime, macros::datetime};
use tokio::sync::{Notify, watch};
use uuid::Uuid;

use crate::{
    common::{TestDatabase, WEB_ORIGIN},
    tenancy::{ANA, BEN, NORTH, SOUTH, code, count, seeded},
};

const START: OffsetDateTime = datetime!(2027-02-20 06:00 UTC);
const KIND: &str = "test.work";

fn job(kind: &'static str) -> NewJob {
    NewJob {
        id: Uuid::now_v7(),
        kind,
        payload: json!({}),
        run_at: START,
        request_id: None,
    }
}

/// Saves a job for Ana, outside any workspace.
async fn add(pool: &PgPool, job: NewJob) -> Uuid {
    let id = job.id;
    let mut tx = UserTx::begin(pool, ANA).await.unwrap();
    enqueue(tx.connection(), job).await.unwrap();
    tx.commit().await.unwrap();
    id
}

fn clock() -> Arc<ManualClock> {
    Arc::new(ManualClock::new(START))
}

/// Runs everything that is due now, and says how much that was.
async fn drain(worker: &Worker) -> usize {
    let mut ran = 0;
    while worker.run_next().await.unwrap() {
        ran += 1;
    }
    ran
}

#[derive(Debug, PartialEq, Eq, sqlx::FromRow)]
struct Row {
    attempts: i32,
    last_error: Option<String>,
    failed: bool,
}

/// What is left in the queue, seen as the queue sees it.
async fn rows(pool: &PgPool) -> Vec<Row> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.worker', 'on', true)")
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query_as(
        "SELECT attempts, last_error, failed_at IS NOT NULL AS failed FROM jobs ORDER BY id",
    )
    .fetch_all(&mut *tx)
    .await
    .unwrap()
}

fn row(attempts: i32, last_error: &str, failed: bool) -> Row {
    Row {
        attempts,
        last_error: Some(last_error.to_owned()),
        failed,
    }
}

#[tokio::test]
async fn a_job_exists_only_if_its_change_was_saved() {
    let database = seeded().await;
    let runs = Arc::new(AtomicUsize::new(0));
    let counter = runs.clone();
    let worker = Worker::new(database.pool.clone(), clock()).handle(KIND, move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
        async { Ok(()) }
    });

    let mut undone = UserTx::begin(&database.pool, ANA).await.unwrap();
    enqueue(undone.connection(), job(KIND)).await.unwrap();
    drop(undone);
    assert_eq!(drain(&worker).await, 0);

    add(&database.pool, job(KIND)).await;
    assert_eq!(drain(&worker).await, 1);
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    assert!(rows(&database.pool).await.is_empty());
    database.drop().await;
}

#[tokio::test]
async fn a_job_waits_for_its_time_and_for_a_worker_that_knows_it() {
    let database = seeded().await;
    let clock = clock();
    let worker =
        Worker::new(database.pool.clone(), clock.clone()).handle(KIND, |_| async { Ok(()) });
    let later = NewJob {
        run_at: START + Duration::minutes(5),
        ..job(KIND)
    };
    add(&database.pool, later).await;
    add(&database.pool, job("test.newer")).await;

    assert_eq!(drain(&worker).await, 0);
    clock.advance(Duration::minutes(5));
    assert_eq!(drain(&worker).await, 1);
    // The other kind is untouched.
    let left = rows(&database.pool).await;
    assert_eq!(left.len(), 1);
    assert_eq!((left[0].attempts, left[0].failed), (0, false));
    database.drop().await;
}

#[tokio::test]
async fn competing_workers_run_each_job_once() {
    let database = seeded().await;
    let mut expected = HashMap::new();
    for _ in 0..40 {
        expected.insert(add(&database.pool, job(KIND)).await, 1);
    }
    let seen = Arc::new(Mutex::new(HashMap::new()));
    let mut workers = tokio::task::JoinSet::new();
    for _ in 0..5 {
        let seen = seen.clone();
        let worker = Worker::new(database.pool.clone(), clock()).handle(KIND, move |job| {
            *seen.lock().unwrap().entry(job.id).or_insert(0) += 1;
            async {
                tokio::task::yield_now().await;
                Ok(())
            }
        });
        workers.spawn(async move { drain(&worker).await });
    }
    let ran: usize = workers.join_all().await.into_iter().sum();
    assert_eq!(ran, 40);
    assert_eq!(*seen.lock().unwrap(), expected);
    database.drop().await;
}

#[tokio::test]
async fn a_worker_that_dies_hands_its_job_to_the_next() {
    let database = seeded().await;
    let clock = clock();
    let id = add(&database.pool, job(KIND)).await;

    let started = Arc::new(Notify::new());
    let finished = Arc::new(AtomicUsize::new(0));
    let (signal, done) = (started.clone(), finished.clone());
    let first = Worker::new(database.pool.clone(), clock.clone()).handle(KIND, move |_| {
        let (signal, done) = (signal.clone(), done.clone());
        async move {
            signal.notify_one();
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
            done.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    });
    let task = tokio::spawn(async move { first.run_next().await });
    started.notified().await;

    let attempts = Arc::new(Mutex::new(Vec::new()));
    let list = attempts.clone();
    let second = Worker::new(database.pool.clone(), clock.clone()).handle(KIND, move |job| {
        list.lock().unwrap().push((job.id, job.attempt));
        async { Ok(()) }
    });
    // Nobody takes it while the first still has it.
    assert_eq!(drain(&second).await, 0);

    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    clock.advance(LEASE);
    assert_eq!(drain(&second).await, 1);
    assert_eq!(drain(&second).await, 0);
    assert_eq!(*attempts.lock().unwrap(), [(id, 2)]);
    assert_eq!(finished.load(Ordering::SeqCst), 0);
    assert!(rows(&database.pool).await.is_empty());
    database.drop().await;
}

#[tokio::test]
async fn a_worker_that_lost_its_job_does_not_touch_it() {
    let database = seeded().await;
    let clock = clock();
    add(&database.pool, job(KIND)).await;
    // While this runs, its time passes and another worker takes the job and fails.
    let (pool, shared) = (database.pool.clone(), clock.clone());
    let slow = Worker::new(database.pool.clone(), clock.clone()).handle(KIND, move |_| {
        let (pool, shared) = (pool.clone(), shared.clone());
        async move {
            shared.advance(LEASE);
            let other =
                Worker::new(pool, shared).handle(KIND, |_| async { Err(Failure::Retry("busy")) });
            assert!(other.run_next().await.unwrap());
            Ok(())
        }
    });
    assert!(slow.run_next().await.unwrap());
    assert_eq!(rows(&database.pool).await, [row(2, "busy", false)]);
    database.drop().await;
}

#[tokio::test]
async fn failures_are_tried_again_later_and_then_stay_visible() {
    let database = seeded().await;
    let clock = clock();
    let worker = Worker::new(database.pool.clone(), clock.clone())
        .handle(KIND, |_| async { Err(Failure::Retry("provider_busy")) });
    add(&database.pool, job(KIND)).await;

    for attempt in 1..=MAX_ATTEMPTS {
        assert_eq!(drain(&worker).await, 1, "attempt {attempt}");
        assert_eq!(
            rows(&database.pool).await,
            [row(attempt, "provider_busy", attempt == MAX_ATTEMPTS)]
        );
        // The longest delay, with its largest addition.
        clock.advance(Duration::minutes(75));
    }
    assert_eq!(drain(&worker).await, 0);
    assert_eq!(rows(&database.pool).await.len(), 1);
    database.drop().await;
}

#[tokio::test]
async fn hopeless_and_crashing_jobs_do_not_stop_the_worker() {
    let database = seeded().await;
    let worker = Worker::new(database.pool.clone(), clock())
        .handle("test.hopeless", |_| async {
            Err(Failure::Permanent("no_recipient"))
        })
        .handle("test.crash", |_| async { panic!("on purpose") })
        .handle(KIND, |_| async { Ok(()) });
    add(&database.pool, job("test.hopeless")).await;
    add(&database.pool, job("test.crash")).await;
    add(&database.pool, job(KIND)).await;
    assert_eq!(drain(&worker).await, 3);
    assert_eq!(
        rows(&database.pool).await,
        [row(1, "no_recipient", true), row(1, "crashed", false)]
    );
    database.drop().await;
}

/// A job that takes its worker down every time must not do so for ever.
#[tokio::test]
async fn a_job_that_never_reports_back_is_given_up() {
    let database = seeded().await;
    let id = add(&database.pool, job(KIND)).await;
    database
        .as_admin(format!(
            "UPDATE jobs SET attempts = {MAX_ATTEMPTS} WHERE id = '{id}'"
        ))
        .await;
    let worker = Worker::new(database.pool.clone(), clock())
        .handle(KIND, |_| async { panic!("must not run") });
    assert_eq!(drain(&worker).await, 1);
    assert_eq!(
        rows(&database.pool).await,
        [row(MAX_ATTEMPTS + 1, "abandoned", true)]
    );
    database.drop().await;
}

#[tokio::test]
async fn a_job_runs_with_the_workspace_it_was_saved_for() {
    let database = seeded().await;
    for (user, tenant) in [(ANA, NORTH), (BEN, SOUTH)] {
        let mut tx = TenantTx::begin(&database.pool, user, tenant).await.unwrap();
        enqueue(tx.connection(), job(KIND)).await.unwrap();
        tx.commit().await.unwrap();
    }
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (pool, list) = (database.pool.clone(), seen.clone());
    let worker = Worker::new(database.pool.clone(), clock()).handle(KIND, move |job: Job| {
        let (pool, list) = (pool.clone(), list.clone());
        async move {
            let mut tx = job.begin(&pool).await?;
            let visible: Vec<Uuid> =
                sqlx::query_scalar("SELECT DISTINCT tenant_id FROM memberships")
                    .fetch_all(tx.connection())
                    .await?;
            // A handler cannot see the queue.
            assert_eq!(count(tx.connection(), "jobs").await, 0);
            list.lock().unwrap().push((job.user, job.tenant, visible));
            Ok(())
        }
    });
    assert_eq!(drain(&worker).await, 2);
    assert_eq!(
        *seen.lock().unwrap(),
        [
            (Some(ANA), Some(NORTH), vec![NORTH.0]),
            (Some(BEN), Some(SOUTH), vec![SOUTH.0]),
        ]
    );
    database.drop().await;
}

#[tokio::test]
async fn only_the_queue_sees_jobs_and_nobody_adds_them_for_another() {
    let database = seeded().await;
    add(&database.pool, job(KIND)).await;

    let mut north = TenantTx::begin(&database.pool, ANA, NORTH).await.unwrap();
    assert_eq!(count(north.connection(), "jobs").await, 0);
    for statement in ["DELETE FROM jobs", "UPDATE jobs SET attempts = 0"] {
        let changed = sqlx::query(statement)
            .execute(north.connection())
            .await
            .unwrap();
        assert_eq!(changed.rows_affected(), 0, "{statement}");
    }
    drop(north);

    for (tenant, user) in [(SOUTH.0, ANA.0), (NORTH.0, BEN.0)] {
        let mut north = TenantTx::begin(&database.pool, ANA, NORTH).await.unwrap();
        let error = sqlx::query(
            "INSERT INTO jobs (id, kind, tenant_id, user_id, run_at)
             VALUES (gen_random_uuid(), 'test.work', $1, $2, now())",
        )
        .bind(tenant)
        .bind(user)
        .execute(north.connection())
        .await
        .unwrap_err();
        assert_eq!(code(&error), "42501", "{error}");
    }
    assert_eq!(rows(&database.pool).await.len(), 1);
    database.drop().await;
}

fn folder() -> PathBuf {
    std::env::temp_dir().join(format!("tickevents-mail-{}", Uuid::now_v7()))
}

fn notice() -> NewJob {
    NewJob {
        payload: serde_json::to_value(notice::Notice::AccountExists).unwrap(),
        ..job(notice::KIND)
    }
}

#[tokio::test]
async fn a_notice_without_a_usable_recipient_is_not_tried_again() {
    let database = seeded().await;
    database
        .as_admin("UPDATE users SET status = 'disabled'")
        .await;
    let mailer = Mailer::new(Delivery::Folder(folder())).unwrap();
    let work = worker::jobs(
        database.pool.clone(),
        clock(),
        mailer,
        WEB_ORIGIN.parse().unwrap(),
    );
    add(&database.pool, notice()).await;
    add(&database.pool, job(notice::KIND)).await;
    assert_eq!(drain(&work).await, 2);
    assert_eq!(
        rows(&database.pool).await,
        [
            row(1, "no_recipient", true),
            row(1, "payload_not_valid", true)
        ]
    );
    database.drop().await;
}

#[tokio::test]
async fn the_worker_clears_expired_limits_and_stops_when_told() {
    let database = TestDatabase::migrated().await;
    database
        .as_admin(
            "INSERT INTO rate_limits (scope, subject, attempts, expires_at) VALUES
               ('test.old', decode(repeat('00', 32), 'hex'), 1, '2027-02-20 05:59Z'),
               ('test.new', decode(repeat('00', 32), 'hex'), 1, '2027-02-20 06:01Z')",
        )
        .await;
    let (stop, stopped) = watch::channel(false);
    let mailer = Mailer::new(Delivery::Folder(folder())).unwrap();
    let running = tokio::spawn(worker::run(
        database.pool.clone(),
        clock(),
        mailer,
        WEB_ORIGIN.parse().unwrap(),
        stopped,
    ));
    let limit = std::time::Duration::from_secs(10);
    tokio::time::timeout(limit, async {
        loop {
            let left: Vec<String> = sqlx::query_scalar("SELECT scope FROM rate_limits")
                .fetch_all(&database.pool)
                .await
                .unwrap();
            if left == ["test.new"] {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    stop.send(true).unwrap();
    tokio::time::timeout(limit, running).await.unwrap().unwrap();
    database.drop().await;
}
