//! Which plan each workspace is on (P005 §18, P04-M5 part 2, D-305).
//!
//! A subscription puts a workspace on a published plan version from a moment, now or
//! later, until it ends. Staff with `platform.subscriptions.manage` assign one, extend
//! or end a trial, and cancel, each with a reason and a confirmed identity. Everything
//! goes through the console functions of migration 0024, which lock the workspace and
//! write the change into its own history and the platform's in the same transaction.
//! Nothing here charges, renews or collects anything (P005 §18): billing is P12. What a
//! plan includes is answered by the entitlement service, which this shows as it
//! answers.

use sqlx::PgConnection;
use tickevents_core::id::{TenantId, UserId};
use tickevents_entitlements::Entitlements;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    Actor, Permission, Staff, StaffError,
    tenant::{TenantRow, one, reasoned},
};

/// The lifecycle of P005 §18. Only trial, active and cancelled are set before billing
/// exists; the others are the model that P12 fills in, so no simulated payment status
/// limits a real organizer.
pub const SUBSCRIPTION_STATES: [&str; 8] = [
    "trial",
    "active",
    "pending_renewal",
    "past_due",
    "grace_period",
    "restricted",
    "cancelled",
    "expired",
];

/// How far ahead a change of plan may be scheduled.
const FURTHEST_START: Duration = Duration::days(366);
/// How far after its start a renewal date may be recorded.
const FURTHEST_RENEWAL: Duration = Duration::days(1827);
/// The most days one extension adds to a trial; a trial lasts 365 days at most.
const LONGEST_EXTENSION: i32 = 90;

/// The subscription in force for a workspace, in the register.
#[derive(Debug, Clone)]
pub struct InForce {
    pub id: Uuid,
    pub reference: String,
    pub version: i32,
    pub plan_name: String,
    pub status: String,
    pub starts_at: OffsetDateTime,
    pub trial_ends_at: Option<OffsetDateTime>,
    pub ends_at: Option<OffsetDateTime>,
}

/// One workspace in the register of subscriptions.
#[derive(Debug, Clone)]
pub struct SubscriptionRow {
    pub tenant_id: Uuid,
    pub tenant_name: String,
    pub tenant_state: String,
    /// None: no plan, and nothing limited (D-305).
    pub in_force: Option<InForce>,
    /// Whether a change of plan starts later.
    pub scheduled: bool,
}

/// One subscription a workspace has had.
#[derive(Debug, Clone)]
pub struct SubscriptionEntry {
    pub id: Uuid,
    pub plan_id: Uuid,
    pub plan_version_id: Uuid,
    pub reference: String,
    pub version_number: i32,
    pub plan_name: String,
    pub billing: String,
    pub currency: Option<String>,
    pub status: String,
    pub starts_at: OffsetDateTime,
    pub trial_ends_at: Option<OffsetDateTime>,
    pub renews_at: Option<OffsetDateTime>,
    pub ends_at: Option<OffsetDateTime>,
    pub replaces: Option<Uuid>,
    /// Send it back with a change.
    pub version: i32,
    pub created_at: OffsetDateTime,
}

/// A published version a workspace may be put on.
#[derive(Debug, Clone)]
pub struct Offer {
    pub plan_id: Uuid,
    pub version_id: Uuid,
    pub reference: String,
    pub number: i32,
    pub name: String,
    pub billing: String,
    pub trial_days: i32,
    /// The currencies it has a price in; none for contract terms.
    pub currencies: Vec<String>,
}

/// One workspace's subscriptions and what its plan includes now.
#[derive(Debug, Clone)]
pub struct WorkspacePlan {
    pub tenant_id: Uuid,
    pub tenant_name: String,
    pub tenant_state: String,
    /// Newest start first.
    pub subscriptions: Vec<SubscriptionEntry>,
    /// As the entitlement service answers it now.
    pub entitlements: Entitlements,
    pub offers: Vec<Offer>,
    /// The moment the answer is for.
    pub at: OffsetDateTime,
}

/// Putting a workspace on a plan version.
#[derive(Debug, Clone, Copy, Default)]
pub struct Assignment<'a> {
    pub plan_version_id: Option<Uuid>,
    /// One of the version's priced currencies.
    pub currency: Option<&'a str>,
    /// None: now.
    pub starts_at: Option<OffsetDateTime>,
    /// Recorded only.
    pub renews_at: Option<OffsetDateTime>,
    pub reason: Option<&'a str>,
}

/// A change to one subscription.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubscriptionChange {
    ExtendTrial {
        days: i32,
    },
    EndTrial,
    /// None: now.
    Cancel {
        ends_at: Option<OffsetDateTime>,
    },
}

impl SubscriptionChange {
    fn key(self) -> &'static str {
        match self {
            Self::ExtendTrial { .. } => "extend_trial",
            Self::EndTrial => "end_trial",
            Self::Cancel { .. } => "cancel",
        }
    }
}

type Problems = Vec<(&'static str, &'static str)>;

fn problems_or(mut problems: Problems) -> Result<(), StaffError> {
    problems.sort_unstable();
    problems.dedup();
    if problems.is_empty() {
        Ok(())
    } else {
        Err(StaffError::Invalid(problems))
    }
}

/// The problems with the moments of an assignment, before the database is asked.
fn moment_problems(
    starts_at: OffsetDateTime,
    renews_at: Option<OffsetDateTime>,
    now: OffsetDateTime,
) -> Problems {
    let mut problems = Problems::new();
    if starts_at < now {
        problems.push(("startsAt", "IN_PAST"));
    } else if starts_at > now + FURTHEST_START {
        problems.push(("startsAt", "TOO_FAR"));
    }
    if let Some(renews_at) = renews_at {
        if renews_at <= starts_at {
            problems.push(("renewsAt", "BEFORE_START"));
        } else if renews_at > starts_at + FURTHEST_RENEWAL {
            problems.push(("renewsAt", "TOO_FAR"));
        }
    }
    problems
}

/// The problems with a change, before the database is asked.
fn change_problems(change: SubscriptionChange, now: OffsetDateTime) -> Problems {
    match change {
        SubscriptionChange::ExtendTrial { days } if !(1..=LONGEST_EXTENSION).contains(&days) => {
            vec![("days", "OUT_OF_RANGE")]
        }
        SubscriptionChange::Cancel {
            ends_at: Some(ends_at),
        } if ends_at < now => vec![("endsAt", "IN_PAST")],
        _ => Problems::new(),
    }
}

/// What a currency must be for a version priced in `currencies`.
fn currency_problem(currencies: &[String], currency: Option<&str>) -> Option<&'static str> {
    match (currencies.is_empty(), currency) {
        (true, None) => None,
        (true, Some(_)) => Some("NOT_ALLOWED"),
        (false, None) => Some("REQUIRED"),
        (false, Some(code)) if currencies.iter().any(|known| known == code) => None,
        (false, Some(_)) => Some("NOT_PRICED"),
    }
}

impl Staff {
    /// Every workspace with the plan in force now.
    pub async fn subscriptions(&self, user: UserId) -> Result<Vec<SubscriptionRow>, StaffError> {
        let (mut tx, _) = self
            .open(user, Some(Permission::SubscriptionsManage))
            .await?;
        let rows = sqlx::query!(
            r#"SELECT tenant_id AS "tenant_id!", tenant_name AS "tenant_name!",
                      tenant_status AS "tenant_status!", subscription_id, reference,
                      version_number, plan_name, status, starts_at, trial_ends_at, ends_at,
                      scheduled AS "scheduled!"
                 FROM console_subscriptions($1)"#,
            self.clock.now(),
        )
        .fetch_all(tx.connection())
        .await?;
        tx.commit().await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let in_force = match (
                    row.subscription_id,
                    row.reference,
                    row.version_number,
                    row.plan_name,
                    row.status,
                    row.starts_at,
                ) {
                    (
                        Some(id),
                        Some(reference),
                        Some(version),
                        Some(plan_name),
                        Some(status),
                        Some(starts_at),
                    ) => Some(InForce {
                        id,
                        reference,
                        version,
                        plan_name,
                        status,
                        starts_at,
                        trial_ends_at: row.trial_ends_at,
                        ends_at: row.ends_at,
                    }),
                    _ => None,
                };
                SubscriptionRow {
                    tenant_id: row.tenant_id,
                    tenant_name: row.tenant_name,
                    tenant_state: row.tenant_status,
                    in_force,
                    scheduled: row.scheduled,
                }
            })
            .collect())
    }

    /// One workspace's subscriptions, what its plan includes now, and the versions it
    /// may be put on.
    pub async fn workspace_plan(
        &self,
        user: UserId,
        tenant: Uuid,
    ) -> Result<WorkspacePlan, StaffError> {
        let (mut tx, _) = self
            .open(user, Some(Permission::SubscriptionsManage))
            .await?;
        let TenantRow {
            id, name, state, ..
        } = one(tx.connection(), tenant).await?;
        let subscriptions = entries(tx.connection(), id).await?;
        let at = self.clock.now();
        let entitlements = Entitlements::of_workspace(tx.connection(), TenantId(id), at).await?;
        let offers = offers(tx.connection()).await?;
        tx.commit().await?;
        Ok(WorkspacePlan {
            tenant_id: id,
            tenant_name: name,
            tenant_state: state,
            subscriptions,
            entitlements,
            offers,
            at,
        })
    }

    /// Puts a workspace on a published plan version, now or from a later moment. What
    /// is in force then ends at that moment. Nothing is charged.
    pub async fn assign_plan(
        &self,
        actor: Actor,
        tenant: Uuid,
        assignment: Assignment<'_>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::SubscriptionsManage))
            .await?;
        actor.must_be_confirmed()?;
        let now = self.clock.now();
        let starts_at = assignment.starts_at.unwrap_or(now);
        let mut problems = moment_problems(starts_at, assignment.renews_at, now);
        let reason = reasoned(assignment.reason, &mut problems)?;
        let currency = assignment
            .currency
            .map(str::trim)
            .filter(|code| !code.is_empty());
        match assignment.plan_version_id {
            None => problems.push(("planVersionId", "REQUIRED")),
            Some(version) => match published_currencies(tx.connection(), version).await? {
                None => problems.push(("planVersionId", "NOT_PUBLISHED")),
                Some(currencies) => {
                    if let Some(code) = currency_problem(&currencies, currency) {
                        problems.push(("currency", code));
                    }
                }
            },
        }
        problems_or(problems)?;
        let id = self.ids.next_id();
        let answer = sqlx::query_scalar!(
            "SELECT console_assign_plan($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
            id,
            tenant,
            assignment.plan_version_id,
            currency,
            starts_at,
            assignment.renews_at,
            now,
            reason,
            self.ids.next_id(),
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await?;
        match answer.as_deref() {
            Some("done") => {}
            Some("closed") => return Err(StaffError::Invalid(vec![("workspace", "CLOSED")])),
            Some("not_published") => {
                return Err(StaffError::Invalid(vec![(
                    "planVersionId",
                    "NOT_PUBLISHED",
                )]));
            }
            Some("currency") => return Err(StaffError::Invalid(vec![("currency", "NOT_PRICED")])),
            Some("scheduled") => return Err(StaffError::Invalid(vec![("scheduled", "EXISTS")])),
            _ => return Err(StaffError::NotFound),
        }
        tx.commit().await?;
        Ok(id)
    }

    /// Extends or ends a trial, or cancels, for one of a workspace's subscriptions as
    /// read at `version`.
    pub async fn change_subscription(
        &self,
        actor: Actor,
        tenant: Uuid,
        subscription: Uuid,
        version: i32,
        change: SubscriptionChange,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::SubscriptionsManage))
            .await?;
        actor.must_be_confirmed()?;
        let now = self.clock.now();
        let mut problems = change_problems(change, now);
        let reason = reasoned(reason, &mut problems)?;
        problems_or(problems)?;
        let (days, ends_at) = match change {
            SubscriptionChange::ExtendTrial { days } => (Some(days), None),
            SubscriptionChange::EndTrial => (None, None),
            SubscriptionChange::Cancel { ends_at } => (None, ends_at),
        };
        let answer = sqlx::query_scalar!(
            "SELECT console_change_subscription($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
            subscription,
            tenant,
            version,
            change.key(),
            days,
            ends_at,
            now,
            reason,
            self.ids.next_id(),
            actor.request_id,
        )
        .fetch_one(tx.connection())
        .await?;
        match answer.as_deref() {
            Some("done") => {}
            Some("stale") => return Err(StaffError::Stale),
            Some("state") => return Err(StaffError::Invalid(vec![("state", "NOT_VALID")])),
            Some("too_long") => return Err(StaffError::Invalid(vec![("days", "TOO_LONG")])),
            Some("after_end") => return Err(StaffError::Invalid(vec![("endsAt", "AFTER_END")])),
            _ => return Err(StaffError::NotFound),
        }
        tx.commit().await?;
        Ok(())
    }
}

/// The currencies of a published version, or None when it is not published.
async fn published_currencies(
    connection: &mut PgConnection,
    version: Uuid,
) -> Result<Option<Vec<String>>, sqlx::Error> {
    let published = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM plan_versions WHERE id = $1 AND state = 'published')
               AS "published!""#,
        version
    )
    .fetch_one(&mut *connection)
    .await?;
    if !published {
        return Ok(None);
    }
    let currencies = sqlx::query_scalar!(
        "SELECT currency FROM plan_prices WHERE plan_version_id = $1 ORDER BY currency",
        version
    )
    .fetch_all(connection)
    .await?;
    Ok(Some(currencies))
}

async fn entries(
    connection: &mut PgConnection,
    tenant: Uuid,
) -> Result<Vec<SubscriptionEntry>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT id AS "id!", plan_id AS "plan_id!", plan_version_id AS "plan_version_id!",
                  reference AS "reference!", version_number AS "version_number!",
                  plan_name AS "plan_name!", billing AS "billing!", currency,
                  status AS "status!", starts_at AS "starts_at!", trial_ends_at, renews_at,
                  ends_at, replaces, version AS "version!", created_at AS "created_at!"
             FROM console_tenant_subscriptions($1)"#,
        tenant
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| SubscriptionEntry {
            id: row.id,
            plan_id: row.plan_id,
            plan_version_id: row.plan_version_id,
            reference: row.reference,
            version_number: row.version_number,
            plan_name: row.plan_name,
            billing: row.billing,
            currency: row.currency,
            status: row.status,
            starts_at: row.starts_at,
            trial_ends_at: row.trial_ends_at,
            renews_at: row.renews_at,
            ends_at: row.ends_at,
            replaces: row.replaces,
            version: row.version,
            created_at: row.created_at,
        })
        .collect())
}

async fn offers(connection: &mut PgConnection) -> Result<Vec<Offer>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT v.id, v.plan_id, p.reference, v.number, v.name, v.billing, v.trial_days,
                  coalesce(array_agg(pr.currency ORDER BY pr.currency)
                               FILTER (WHERE pr.currency IS NOT NULL), '{}') AS "currencies!"
             FROM plan_versions v
             JOIN plans p ON p.id = v.plan_id
             LEFT JOIN plan_prices pr ON pr.plan_version_id = v.id
            WHERE v.state = 'published'
            GROUP BY v.id, p.reference
            ORDER BY p.reference"#
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Offer {
            plan_id: row.plan_id,
            version_id: row.id,
            reference: row.reference,
            number: row.number,
            name: row.name,
            billing: row.billing,
            trial_days: row.trial_days,
            currencies: row.currencies,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;

    const NOW: OffsetDateTime = datetime!(2027-03-01 09:00 UTC);

    #[test]
    fn a_start_is_now_or_within_a_year() {
        assert!(moment_problems(NOW, None, NOW).is_empty());
        assert_eq!(
            moment_problems(NOW - Duration::minutes(1), None, NOW),
            [("startsAt", "IN_PAST")]
        );
        assert!(moment_problems(NOW + Duration::days(366), None, NOW).is_empty());
        assert_eq!(
            moment_problems(NOW + Duration::days(367), None, NOW),
            [("startsAt", "TOO_FAR")]
        );
    }

    #[test]
    fn a_renewal_comes_after_the_start() {
        assert_eq!(
            moment_problems(NOW, Some(NOW), NOW),
            [("renewsAt", "BEFORE_START")]
        );
        assert!(moment_problems(NOW, Some(NOW + Duration::days(30)), NOW).is_empty());
        assert_eq!(
            moment_problems(NOW, Some(NOW + Duration::days(1828)), NOW),
            [("renewsAt", "TOO_FAR")]
        );
    }

    #[test]
    fn an_extension_adds_one_to_ninety_days() {
        for days in [0, -1, 91] {
            assert_eq!(
                change_problems(SubscriptionChange::ExtendTrial { days }, NOW),
                [("days", "OUT_OF_RANGE")]
            );
        }
        for days in [1, 90] {
            assert!(change_problems(SubscriptionChange::ExtendTrial { days }, NOW).is_empty());
        }
    }

    #[test]
    fn a_cancellation_does_not_end_in_the_past() {
        let past = Some(NOW - Duration::seconds(1));
        assert_eq!(
            change_problems(SubscriptionChange::Cancel { ends_at: past }, NOW),
            [("endsAt", "IN_PAST")]
        );
        assert!(change_problems(SubscriptionChange::Cancel { ends_at: None }, NOW).is_empty());
        assert!(change_problems(SubscriptionChange::EndTrial, NOW).is_empty());
    }

    #[test]
    fn the_currency_follows_the_prices() {
        let priced = ["GHS".to_owned(), "UGX".to_owned()];
        assert_eq!(currency_problem(&priced, Some("UGX")), None);
        assert_eq!(currency_problem(&priced, Some("KES")), Some("NOT_PRICED"));
        assert_eq!(currency_problem(&priced, None), Some("REQUIRED"));
        assert_eq!(currency_problem(&[], None), None);
        assert_eq!(currency_problem(&[], Some("UGX")), Some("NOT_ALLOWED"));
    }
}
