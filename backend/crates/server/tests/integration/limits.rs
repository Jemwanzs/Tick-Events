//! Limits on attempts (SEC-007), against real PostgreSQL.

use tickevents_limits::{Backoff, Decision, Limiter, Quota};
use time::{Duration, OffsetDateTime, macros::datetime};
use tokio::task::JoinSet;

use crate::common::TestDatabase;

const START: OffsetDateTime = datetime!(2027-02-20 06:00 UTC);
const KEY: [u8; 32] = [7; 32];

const QUOTA: Quota = Quota {
    scope: "test.quota",
    limit: 3,
    per: Duration::minutes(1),
};
const BACKOFF: Backoff = Backoff {
    scope: "test.backoff",
    free: 3,
    first: Duration::seconds(2),
    longest: Duration::seconds(10),
    forget: Duration::hours(1),
};

const fn refused(seconds: i64) -> Decision {
    Decision::Refused {
        retry_after: Duration::seconds(seconds),
    }
}

#[tokio::test]
async fn a_quota_refuses_the_rest_and_starts_again() {
    let database = TestDatabase::migrated().await;
    let limiter = Limiter::new(database.pool.clone(), &KEY);
    for _ in 0..3 {
        assert_eq!(
            limiter.take(QUOTA, "a", START).await.unwrap(),
            Decision::Allowed
        );
    }
    let later = START + Duration::seconds(20);
    assert_eq!(limiter.take(QUOTA, "a", later).await.unwrap(), refused(40));
    // Someone else, and the same subject under another rule, are not affected.
    assert_eq!(
        limiter.take(QUOTA, "b", later).await.unwrap(),
        Decision::Allowed
    );
    let other = Quota {
        scope: "test.other",
        ..QUOTA
    };
    assert_eq!(
        limiter.take(other, "a", later).await.unwrap(),
        Decision::Allowed
    );

    let next = START + Duration::minutes(1);
    assert_eq!(
        limiter.take(QUOTA, "a", next).await.unwrap(),
        Decision::Allowed
    );
    database.drop().await;
}

#[tokio::test]
async fn delays_grow_to_a_limit_and_waiting_is_always_enough() {
    let database = TestDatabase::migrated().await;
    let limiter = Limiter::new(database.pool.clone(), &KEY);
    let mut now = START;
    // The third attempt is the last free one, and starts the first delay.
    for _ in 0..3 {
        assert_eq!(
            limiter.attempt(BACKOFF, "a", now).await.unwrap(),
            Decision::Allowed
        );
    }
    for seconds in [2, 4, 8, 10, 10, 10] {
        // Trying during a delay does not lengthen it.
        for _ in 0..3 {
            assert_eq!(
                limiter.attempt(BACKOFF, "a", now).await.unwrap(),
                refused(seconds)
            );
        }
        now += Duration::seconds(seconds);
        assert_eq!(
            limiter.attempt(BACKOFF, "a", now).await.unwrap(),
            Decision::Allowed
        );
    }
    now += BACKOFF.forget;
    for _ in 0..3 {
        assert_eq!(
            limiter.attempt(BACKOFF, "a", now).await.unwrap(),
            Decision::Allowed
        );
    }
    assert_eq!(
        limiter.attempt(BACKOFF, "a", now).await.unwrap(),
        refused(2)
    );

    limiter.succeeded(BACKOFF, "a").await.unwrap();
    assert_eq!(
        limiter.attempt(BACKOFF, "a", now).await.unwrap(),
        Decision::Allowed
    );
    database.drop().await;
}

#[tokio::test]
async fn a_rule_with_one_free_attempt_delays_at_once() {
    let database = TestDatabase::migrated().await;
    let limiter = Limiter::new(database.pool.clone(), &KEY);
    let strict = Backoff { free: 1, ..BACKOFF };
    assert_eq!(
        limiter.attempt(strict, "a", START).await.unwrap(),
        Decision::Allowed
    );
    assert_eq!(
        limiter.attempt(strict, "a", START).await.unwrap(),
        refused(2)
    );
    database.drop().await;
}

#[tokio::test]
async fn parallel_requests_do_not_slip_through() {
    let database = TestDatabase::migrated().await;
    let limiter = Limiter::new(database.pool.clone(), &KEY);
    let mut tasks = JoinSet::new();
    for number in 0..40 {
        let limiter = limiter.clone();
        tasks.spawn(async move {
            // Copies of the application do not agree on the time to the millisecond.
            let now = START + Duration::milliseconds(number % 5);
            (
                limiter.take(QUOTA, "a", now).await.unwrap(),
                limiter.attempt(BACKOFF, "a", now).await.unwrap(),
            )
        });
    }
    let results = tasks.join_all().await;
    let allowed = |decision: Decision| decision == Decision::Allowed;
    assert_eq!(results.iter().filter(|r| allowed(r.0)).count(), 3);
    assert_eq!(results.iter().filter(|r| allowed(r.1)).count(), 3);
    database.drop().await;
}

#[tokio::test]
async fn subjects_are_stored_only_as_keyed_hashes() {
    let database = TestDatabase::migrated().await;
    for key in [KEY, [8; 32]] {
        let limiter = Limiter::new(database.pool.clone(), &key);
        limiter.take(QUOTA, "192.0.2.1", START).await.unwrap();
    }
    let stored: Vec<String> =
        sqlx::query_scalar("SELECT encode(subject, 'escape') FROM rate_limits")
            .fetch_all(&database.pool)
            .await
            .unwrap();
    // The same address under two keys gives two different values.
    assert_eq!(stored.len(), 2);
    assert!(stored.iter().all(|value| !value.contains("192.0.2.1")));
    database.drop().await;
}
