//! Identifiers. Database keys and request IDs are UUID version 7, which sort by
//! creation time.
//!
//! These values are guessable in part. Never use them as admission credentials,
//! session tokens or any other secret.

use std::sync::atomic::{AtomicU64, Ordering};

use uuid::{NoContext, Timestamp, Uuid};

use crate::clock::Clock;

/// A workspace. A separate type, so it cannot be swapped with a person's id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TenantId(pub Uuid);

/// A person who can sign in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub Uuid);

pub trait IdSource: Send + Sync {
    fn next_id(&self) -> Uuid;
}

/// Produces UUID version 7 values stamped with the time from a [`Clock`].
#[derive(Debug, Default, Clone, Copy)]
pub struct TimeOrderedIds<C>(pub C);

impl<C: Clock> IdSource for TimeOrderedIds<C> {
    fn next_id(&self) -> Uuid {
        let now = self.0.now();
        let seconds = u64::try_from(now.unix_timestamp()).unwrap_or_default();
        Uuid::new_v7(Timestamp::from_unix(NoContext, seconds, now.nanosecond()))
    }
}

/// Produces 1, 2, 3 and so on. For tests.
#[derive(Debug, Default)]
pub struct SequentialIds(AtomicU64);

impl IdSource for SequentialIds {
    fn next_id(&self) -> Uuid {
        Uuid::from_u128(u128::from(self.0.fetch_add(1, Ordering::Relaxed)) + 1)
    }
}

#[cfg(test)]
mod tests {
    use time::{Duration, macros::datetime};

    use super::*;
    use crate::clock::ManualClock;

    #[test]
    fn ids_are_version_7_and_sort_by_time() {
        let ids = TimeOrderedIds(ManualClock::new(datetime!(2027-02-20 06:00 UTC)));
        let first = ids.next_id();
        ids.0.advance(Duration::milliseconds(1));
        let second = ids.next_id();
        assert_eq!(first.get_version_num(), 7);
        assert!(first < second);
    }

    #[test]
    fn ids_created_at_the_same_instant_differ() {
        let ids = TimeOrderedIds(ManualClock::new(datetime!(2027-02-20 06:00 UTC)));
        assert_ne!(ids.next_id(), ids.next_id());
    }

    #[test]
    fn sequential_ids_are_predictable() {
        let ids = SequentialIds::default();
        assert_eq!(ids.next_id(), Uuid::from_u128(1));
        assert_eq!(ids.next_id(), Uuid::from_u128(2));
    }
}
