//! Limits on how often something may be tried, shared by every running copy of
//! the application through PostgreSQL.
//!
//! Each call is one statement on one row, outside the caller's transaction: a
//! rolled-back request still counts, and parallel requests cannot pass together.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allowed,
    /// Try again after this long. Always more than zero.
    Refused {
        retry_after: Duration,
    },
}

/// At most `limit` uses in each period. For ordinary traffic.
#[derive(Debug, Clone, Copy)]
pub struct Quota {
    /// Names what is limited, such as `sign_in.address`.
    pub scope: &'static str,
    pub limit: i32,
    pub per: Duration,
}

/// Growing delays between attempts. For guessing passwords and codes.
///
/// The first `free` attempts pass without a wait. After that, each one is
/// followed by a delay that doubles up to `longest`. Attempts made during a
/// delay are refused and do not lengthen it, so nobody is locked out for good.
#[derive(Debug, Clone, Copy)]
pub struct Backoff {
    pub scope: &'static str,
    pub free: i32,
    pub first: Duration,
    pub longest: Duration,
    /// Starts again from nothing after this long without an attempt.
    pub forget: Duration,
}

#[derive(Clone)]
pub struct Limiter {
    pool: PgPool,
    key: Hmac<Sha256>,
}

impl Limiter {
    /// The key must be secret, random and the same for every running copy.
    pub fn new(pool: PgPool, key: &[u8; 32]) -> Self {
        // HMAC itself fills a shorter key with zeros up to the block size.
        let mut block = [0; 64];
        block[..32].copy_from_slice(key);
        Self {
            pool,
            key: Hmac::<Sha256>::new(&block.into()),
        }
    }

    fn hash(&self, subject: &str) -> [u8; 32] {
        let mut mac = self.key.clone();
        mac.update(subject.as_bytes());
        mac.finalize().into_bytes().into()
    }

    /// Uses one of the quota, if any is left.
    pub async fn take(
        &self,
        quota: Quota,
        subject: &str,
        now: OffsetDateTime,
    ) -> Result<Decision, sqlx::Error> {
        let subject = self.hash(subject);
        let allowed = sqlx::query_scalar!(
            r#"INSERT INTO rate_limits AS r (scope, subject, attempts, expires_at)
               VALUES ($1, $2, 1, $3::timestamptz + $5::bigint * interval '1 millisecond')
               ON CONFLICT (scope, subject) DO UPDATE SET
                   attempts   = CASE WHEN r.expires_at <= $3 THEN 1 ELSE r.attempts + 1 END,
                   expires_at = CASE WHEN r.expires_at <= $3 THEN excluded.expires_at ELSE r.expires_at END
               WHERE r.expires_at <= $3 OR r.attempts < $4
               RETURNING true AS "allowed!""#,
            quota.scope,
            &subject[..],
            now,
            quota.limit,
            milliseconds(quota.per),
        )
        .fetch_optional(&self.pool)
        .await?;
        self.decide(allowed.is_some(), quota.scope, &subject, now)
            .await
    }

    /// Counts an attempt as a failure before its outcome is known. Call
    /// [`Limiter::succeeded`] if it turns out to be right.
    pub async fn attempt(
        &self,
        backoff: Backoff,
        subject: &str,
        now: OffsetDateTime,
    ) -> Result<Decision, sqlx::Error> {
        let subject = self.hash(subject);
        let allowed = sqlx::query_scalar!(
            r#"INSERT INTO rate_limits AS r (scope, subject, attempts, blocked_until, expires_at)
               SELECT $1, $2, 1, $3::timestamptz + d.wait, $3::timestamptz + greatest(d.wait, d.forget)
                 FROM (SELECT CASE WHEN $4::integer <= 1 THEN $5::bigint * interval '1 millisecond' END AS wait,
                              $7::bigint * interval '1 millisecond' AS forget) d
               ON CONFLICT (scope, subject) DO UPDATE SET
                   (attempts, blocked_until, expires_at) = (
                       SELECT n.attempts, $3 + n.wait,
                              $3 + greatest(n.wait, $7::bigint * interval '1 millisecond')
                         FROM (
                             SELECT c.attempts,
                                    CASE WHEN c.attempts >= $4 THEN
                                        least($5::bigint * (1::bigint << least(c.attempts - $4, 20)), $6::bigint)
                                        * interval '1 millisecond'
                                    END AS wait
                               FROM (SELECT CASE WHEN r.expires_at <= $3 THEN 1
                                                 ELSE least(r.attempts, 1000000) + 1 END AS attempts) c
                         ) n
                   )
               WHERE r.expires_at <= $3 OR r.blocked_until IS NULL OR r.blocked_until <= $3
               RETURNING true AS "allowed!""#,
            backoff.scope,
            &subject[..],
            now,
            backoff.free,
            milliseconds(backoff.first),
            milliseconds(backoff.longest),
            milliseconds(backoff.forget),
        )
        .fetch_optional(&self.pool)
        .await?;
        self.decide(allowed.is_some(), backoff.scope, &subject, now)
            .await
    }

    /// Forgets the failures of someone who got it right.
    pub async fn succeeded(&self, backoff: Backoff, subject: &str) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "DELETE FROM rate_limits WHERE scope = $1 AND subject = $2",
            backoff.scope,
            &self.hash(subject)[..],
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn decide(
        &self,
        allowed: bool,
        scope: &str,
        subject: &[u8],
        now: OffsetDateTime,
    ) -> Result<Decision, sqlx::Error> {
        if allowed {
            return Ok(Decision::Allowed);
        }
        let until = sqlx::query_scalar!(
            r#"SELECT coalesce(blocked_until, expires_at) AS "until!"
                 FROM rate_limits WHERE scope = $1 AND subject = $2"#,
            scope,
            subject,
        )
        .fetch_optional(&self.pool)
        .await?;
        // The row may have gone in the meantime. The refusal still stands.
        let wait = until.map_or(Duration::ZERO, |until| until - now);
        Ok(Decision::Refused {
            retry_after: wait.max(Duration::SECOND),
        })
    }
}

/// Removes counts that no longer matter. Returns how many.
pub async fn purge_expired(pool: &PgPool, now: OffsetDateTime) -> Result<u64, sqlx::Error> {
    let removed = sqlx::query!("DELETE FROM rate_limits WHERE expires_at <= $1", now)
        .execute(pool)
        .await?;
    Ok(removed.rows_affected())
}

fn milliseconds(duration: Duration) -> i64 {
    i64::try_from(duration.whole_milliseconds()).unwrap_or(i64::MAX)
}
