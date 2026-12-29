//! Discounts and commercial overrides (P04-M5 part 4b, P005 §19, D-324).
//!
//! A discount takes a percentage of what is left, or a fixed amount, off a plan's
//! subscription or off the fee on a ticket, for one plan, one country or one workspace,
//! for a period. Every discount waits for a second person: asking adds it pending with
//! a request in the approval engine, and it is in force only once the approved request
//! is carried out, from the later of its start and that moment. Its terms never change;
//! ending it early only brings its end forward. The calculator applies discounts in
//! force to quotes in the order of D-323; nothing here charges anyone or changes an
//! invoice or a settled transaction, none of which exist before P09 and P12.

use serde_json::{Value, json};
use sqlx::PgConnection;
use tickevents_core::{
    country::is_country,
    id::UserId,
    money::Currency,
    pricing::{self, Applies, Discount, Reduction},
};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    Actor, Permission, Record, Staff, StaffError,
    approval::{Kind, NewRequest},
    records, typed,
};

/// What history and requests call a discount.
const DISCOUNT: &str = "discount";

/// Where a discount stands. `pending` waits for a second person; `not_approved` is one
/// whose request ended without being carried out; `scheduled`, `in_force` and
/// `expired` follow from its period once approved; `ended` was ended early.
pub const DISCOUNT_STATES: [&str; 6] = [
    "pending",
    "not_approved",
    "scheduled",
    "in_force",
    "expired",
    "ended",
];

const LONGEST_REFERENCE: usize = 40;
const LONGEST_DESCRIPTION: usize = 500;
const HIGHEST_PRIORITY: i32 = 1000;
const MOST_USES: i32 = 1_000_000;
/// The largest amount the database takes, as for plan prices.
const LARGEST_AMOUNT: i64 = 9_007_199_254_740_991;
/// How far ahead a discount may start.
const LATEST_START: Duration = Duration::days(366);

type Problems = Vec<(&'static str, &'static str)>;

/// One discount in the register.
#[derive(Debug, Clone)]
pub struct DiscountRow {
    pub id: Uuid,
    pub reference: String,
    pub description: String,
    /// `subscription` or `ticket_fee`.
    pub applies: String,
    /// A percentage, in basis points; or else `amount`.
    pub basis_points: Option<i32>,
    /// A fixed amount in minor units of `currency`.
    pub amount: Option<i64>,
    pub currency: Option<String>,
    pub priority: i32,
    pub stacks: bool,
    pub plan_reference: Option<String>,
    pub country: Option<String>,
    pub tenant_id: Option<Uuid>,
    pub tenant_name: Option<String>,
    pub tenant_status: Option<String>,
    pub starts_at: OffsetDateTime,
    pub ends_at: Option<OffsetDateTime>,
    pub uses_limit: Option<i32>,
    pub reason: String,
    /// One of [`DISCOUNT_STATES`].
    pub state: String,
    /// The latest request to approve it.
    pub request_id: Option<Uuid>,
    pub approved_at: Option<OffsetDateTime>,
    pub ended_at: Option<OffsetDateTime>,
    pub version: i32,
    pub created_by: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// A discount to ask for. The client names a percentage or an amount in `kind`.
#[derive(Debug, Clone, Copy, Default)]
pub struct NewDiscount<'a> {
    pub reference: Option<&'a str>,
    pub description: Option<&'a str>,
    pub applies: Option<&'a str>,
    /// `percent` (basis points) or `amount` (minor units).
    pub kind: Option<&'a str>,
    pub value: Option<i64>,
    pub currency: Option<&'a str>,
    pub priority: Option<i32>,
    pub stacks: bool,
    pub plan_reference: Option<&'a str>,
    pub country: Option<&'a str>,
    pub tenant: Option<Uuid>,
    /// None for now.
    pub starts_at: Option<OffsetDateTime>,
    pub ends_at: Option<OffsetDateTime>,
    pub uses_limit: Option<i32>,
}

/// What a discount is for, when quoting: a workspace, a country, or neither.
#[derive(Debug, Clone, Copy, Default)]
pub struct QuoteFor<'a> {
    pub tenant: Option<Uuid>,
    pub country: Option<&'a str>,
}

/// Uppercase letters, digits and hyphens, starting with a letter or digit: LAUNCH-2027.
/// The database checks the same.
pub fn is_discount_reference(reference: &str) -> bool {
    let mut characters = reference.chars();
    (2..=LONGEST_REFERENCE).contains(&reference.chars().count())
        && characters
            .next()
            .is_some_and(|first| first.is_ascii_uppercase() || first.is_ascii_digit())
        && characters.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
}

fn problems_or<T>(problems: Problems, value: T) -> Result<T, StaffError> {
    if problems.is_empty() {
        Ok(value)
    } else {
        Err(StaffError::Invalid(problems))
    }
}

fn reason_or<'a>(problems: &mut Problems, reason: Option<&'a str>) -> &'a str {
    match typed("reason", reason, true) {
        Ok(reason) => reason.unwrap_or_default(),
        Err(StaffError::Invalid(mut more)) => {
            problems.append(&mut more);
            ""
        }
        Err(_) => "",
    }
}

/// A discount's terms, checked. Lookups in the database come afterwards.
struct Checked<'a> {
    reference: &'a str,
    description: &'a str,
    applies: &'static str,
    basis_points: Option<i32>,
    amount: Option<i64>,
    currency: Option<&'a str>,
    priority: i32,
    plan_reference: Option<&'a str>,
    country: Option<&'a str>,
    starts_at: OffsetDateTime,
}

fn check<'a>(new: &NewDiscount<'a>, now: OffsetDateTime, problems: &mut Problems) -> Checked<'a> {
    let reference = new.reference.map(str::trim).unwrap_or_default();
    if reference.is_empty() {
        problems.push(("reference", "REQUIRED"));
    } else if !is_discount_reference(reference) {
        problems.push(("reference", "NOT_VALID"));
    }
    let description = new.description.map(str::trim).unwrap_or_default();
    if description.is_empty() {
        problems.push(("description", "REQUIRED"));
    } else if description.chars().count() > LONGEST_DESCRIPTION {
        problems.push(("description", "TOO_LONG"));
    }
    let applies = match new.applies.map(str::trim) {
        Some("subscription") => "subscription",
        Some("ticket_fee") => "ticket_fee",
        None | Some("") => {
            problems.push(("applies", "REQUIRED"));
            ""
        }
        Some(_) => {
            problems.push(("applies", "NOT_VALID"));
            ""
        }
    };
    let currency = new.currency.map(str::trim).filter(|code| !code.is_empty());
    if currency.is_some_and(|code| Currency::from_code(code).is_err()) {
        problems.push(("currency", "NOT_VALID"));
    }
    let (basis_points, amount) = match (new.kind, new.value) {
        (Some("percent"), Some(bp)) if (1..=i64::from(pricing::WHOLE)).contains(&bp) => {
            (i32::try_from(bp).ok(), None)
        }
        (Some("amount"), Some(amount)) if (1..=LARGEST_AMOUNT).contains(&amount) => {
            if currency.is_none() {
                problems.push(("currency", "REQUIRED"));
            }
            (None, Some(amount))
        }
        (Some("percent" | "amount"), _) => {
            problems.push(("value", "NOT_VALID"));
            (None, None)
        }
        _ => {
            problems.push(("kind", "NOT_VALID"));
            (None, None)
        }
    };
    let priority = new.priority.unwrap_or(0);
    if !(0..=HIGHEST_PRIORITY).contains(&priority) {
        problems.push(("priority", "NOT_VALID"));
    }
    let plan_reference = new
        .plan_reference
        .map(str::trim)
        .filter(|reference| !reference.is_empty());
    let country = new.country.map(str::trim).filter(|code| !code.is_empty());
    if country.is_some_and(|code| !is_country(code)) {
        problems.push(("country", "NOT_VALID"));
    }
    if country.is_some() && new.tenant.is_some() {
        problems.push(("target", "NOT_VALID"));
    } else if plan_reference.is_none() && country.is_none() && new.tenant.is_none() {
        problems.push(("target", "REQUIRED"));
    }
    let starts_at = new.starts_at.unwrap_or(now);
    if starts_at < now {
        problems.push(("startsAt", "IN_PAST"));
    } else if starts_at > now + LATEST_START {
        problems.push(("startsAt", "TOO_FAR"));
    }
    if new.ends_at.is_some_and(|ends| ends <= starts_at) {
        problems.push(("endsAt", "BEFORE_START"));
    }
    if new
        .uses_limit
        .is_some_and(|uses| !(1..=MOST_USES).contains(&uses))
    {
        problems.push(("usesLimit", "NOT_VALID"));
    }
    Checked {
        reference,
        description,
        applies,
        basis_points,
        amount,
        currency,
        priority,
        plan_reference,
        country,
        starts_at,
    }
}

impl Staff {
    /// Opens a transaction for someone who may ask for discounts or approve them.
    async fn open_discounts(
        &self,
        user: UserId,
    ) -> Result<(tickevents_tenancy::StaffTx, crate::Access), StaffError> {
        let (tx, access) = self.open(user, None).await?;
        let reads = [Permission::DiscountsRequest, Permission::DiscountsApprove]
            .iter()
            .any(|need| access.permissions.contains(need));
        if !reads {
            return Err(StaffError::NotAllowed);
        }
        Ok((tx, access))
    }

    /// Every discount, newest first.
    pub async fn discounts(&self, user: UserId) -> Result<Vec<DiscountRow>, StaffError> {
        let (mut tx, _) = self.open_discounts(user).await?;
        let rows = discount_rows(tx.connection(), None, self.clock.now()).await?;
        tx.commit().await?;
        Ok(rows)
    }

    pub async fn discount(&self, user: UserId, id: Uuid) -> Result<DiscountRow, StaffError> {
        let (mut tx, _) = self.open_discounts(user).await?;
        let row = discount_rows(tx.connection(), Some(id), self.clock.now())
            .await?
            .pop()
            .ok_or(StaffError::NotFound)?;
        tx.commit().await?;
        Ok(row)
    }

    pub async fn discount_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self.open_discounts(user).await?;
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM commercial_adjustments WHERE id = $1) AS "exists!""#,
            id
        )
        .fetch_one(tx.connection())
        .await?;
        if !exists {
            return Err(StaffError::NotFound);
        }
        let found = records(tx.connection(), Some((DISCOUNT, id)), before).await?;
        tx.commit().await?;
        Ok(found)
    }

    /// Adds a discount, pending, and asks a second person to approve it. Answers the
    /// discount and the request.
    pub async fn request_discount(
        &self,
        actor: Actor,
        new: NewDiscount<'_>,
        reason: Option<&str>,
    ) -> Result<(Uuid, Uuid), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::DiscountsRequest))
            .await?;
        actor.must_be_confirmed()?;
        let now = self.clock.now();
        let mut problems = Problems::new();
        let checked = check(&new, now, &mut problems);
        let reason = reason_or(&mut problems, reason);
        problems.sort_unstable();
        problems.dedup();
        problems_or(problems, ())?;
        let connection = tx.connection();
        let taken = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM commercial_adjustments WHERE reference = $1)
                   AS "exists!""#,
            checked.reference
        )
        .fetch_one(&mut *connection)
        .await?;
        if taken {
            return Err(StaffError::Invalid(vec![("reference", "ALREADY_EXISTS")]));
        }
        if let Some(plan) = checked.plan_reference {
            self.check_plan(connection, plan, &checked).await?;
        }
        if let Some(country) = checked.country {
            let known = sqlx::query_scalar!(
                r#"SELECT EXISTS (SELECT 1 FROM markets WHERE country = $1) AS "exists!""#,
                country
            )
            .fetch_one(&mut *connection)
            .await?;
            if !known {
                return Err(StaffError::Invalid(vec![("country", "NOT_FOUND")]));
            }
        }
        let id = self.ids.next_id();
        sqlx::query!(
            "INSERT INTO commercial_adjustments
                 (id, reference, description, applies, basis_points, amount, currency, priority,
                  stacks, plan_reference, country, for_workspace, starts_at, ends_at,
                  uses_limit, reason, created_by, created_at, updated_by, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
                     $17, $18, $17, $18)",
            id,
            checked.reference,
            checked.description,
            checked.applies,
            checked.basis_points,
            checked.amount,
            checked.currency,
            checked.priority,
            new.stacks,
            checked.plan_reference,
            checked.country,
            new.tenant.is_some(),
            checked.starts_at,
            new.ends_at,
            new.uses_limit,
            reason,
            actor.user.0,
            now,
        )
        .execute(&mut *connection)
        .await?;
        let mut workspace = Value::Null;
        if let Some(tenant) = new.tenant {
            let outcome = sqlx::query_scalar!(
                "SELECT console_link_workspace_adjustment($1, $2, $3, $4)",
                self.ids.next_id(),
                id,
                tenant,
                now,
            )
            .fetch_one(&mut *connection)
            .await?;
            match outcome.as_deref() {
                Some("done") => {}
                Some("closed") => return Err(StaffError::Invalid(vec![("tenantId", "CLOSED")])),
                _ => return Err(StaffError::Invalid(vec![("tenantId", "NOT_FOUND")])),
            }
            let name = sqlx::query_scalar!(
                r#"SELECT tenant_name AS "name!" FROM console_adjustment_workspaces($1, NULL)"#,
                id
            )
            .fetch_one(&mut *connection)
            .await?;
            workspace = json!({ "id": tenant, "name": name });
        }
        let terms = json!({
            "reference": checked.reference,
            "description": checked.description,
            "applies": checked.applies,
            "basisPoints": checked.basis_points,
            "amount": checked.amount,
            "currency": checked.currency,
            "priority": checked.priority,
            "stacks": new.stacks,
            "planReference": checked.plan_reference,
            "country": checked.country,
            "workspace": workspace,
            "startsAt": checked.starts_at,
            "endsAt": new.ends_at,
            "usesLimit": new.uses_limit,
        });
        let event = crate::Event {
            action: "discount.requested",
            target_kind: DISCOUNT,
            target_id: id,
            reason: Some(reason),
            changes: terms.clone(),
        };
        self.record(&mut *connection, actor, event).await?;
        let mut change = terms;
        change["version"] = json!(1);
        let request = NewRequest {
            kind: Kind::DiscountGrant,
            target_kind: DISCOUNT,
            target_id: id,
            change,
            reason,
        };
        let request = self.ask(&mut tx, actor, request).await?;
        tx.commit().await?;
        Ok((id, request))
    }

    /// The plan must exist. A fixed amount off its subscription may not be more than
    /// the price of its published version in that currency, so that the mistake shows
    /// when it is made rather than when a quote is refused.
    async fn check_plan(
        &self,
        connection: &mut PgConnection,
        plan: &str,
        checked: &Checked<'_>,
    ) -> Result<(), StaffError> {
        let known = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM plans WHERE reference = $1) AS "exists!""#,
            plan
        )
        .fetch_one(&mut *connection)
        .await?;
        if !known {
            return Err(StaffError::Invalid(vec![("planReference", "NOT_FOUND")]));
        }
        if let (Some(amount), Some(currency), "subscription") =
            (checked.amount, checked.currency, checked.applies)
        {
            let base = sqlx::query_scalar!(
                "SELECT pr.base_amount FROM plan_prices pr
                   JOIN plan_versions v ON v.id = pr.plan_version_id
                   JOIN plans p ON p.id = v.plan_id
                  WHERE p.reference = $1 AND v.state = 'published' AND pr.currency = $2",
                plan,
                currency
            )
            .fetch_optional(&mut *connection)
            .await?;
            if base.is_some_and(|base| amount > base) {
                return Err(StaffError::Invalid(vec![("value", "ABOVE_PRICE")]));
            }
        }
        Ok(())
    }

    /// Puts the approved discount into force. False when it is no longer as the request
    /// found it, or its period is over.
    pub(crate) async fn carry_out_discount(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        approval: Uuid,
        id: Uuid,
        change: &Value,
        reason: &str,
    ) -> Result<bool, StaffError> {
        let Some(version) = change["version"].as_i64() else {
            return Ok(false);
        };
        let now = self.clock.now();
        let held = sqlx::query!(
            "SELECT reference, status, version, ends_at, for_workspace
               FROM commercial_adjustments WHERE id = $1 FOR UPDATE",
            id
        )
        .fetch_optional(&mut *connection)
        .await?;
        let Some(held) = held else {
            return Ok(false);
        };
        if held.status != "pending"
            || i64::from(held.version) != version
            || held.ends_at.is_some_and(|ends| ends <= now)
        {
            return Ok(false);
        }
        sqlx::query!(
            "UPDATE commercial_adjustments
                SET status = 'approved', approval_id = $2, approved_at = $3,
                    version = version + 1, updated_by = $4, updated_at = $3
              WHERE id = $1",
            id,
            approval,
            now,
            actor.user.0,
        )
        .execute(&mut *connection)
        .await?;
        if held.for_workspace {
            self.workspace_history(connection, actor, id, "discount.approved")
                .await?;
        }
        let event = crate::Event {
            action: "discount.approved",
            target_kind: DISCOUNT,
            target_id: id,
            reason: Some(reason),
            changes: json!({ "reference": held.reference, "approval": approval }),
        };
        self.record(connection, actor, event).await?;
        Ok(true)
    }

    /// Ends an approved discount now, or, before it starts, so that it never applies.
    pub async fn end_discount(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::DiscountsRequest))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let now = self.clock.now();
        let held = sqlx::query!(
            "SELECT reference, status, version, starts_at, ends_at, for_workspace
               FROM commercial_adjustments WHERE id = $1 FOR UPDATE",
            id
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(StaffError::NotFound)?;
        if held.version != version {
            return Err(StaffError::Stale);
        }
        if held.status != "approved" {
            return Err(StaffError::Invalid(vec![("state", "NOT_APPROVED")]));
        }
        if held.ends_at.is_some_and(|ends| ends <= now) {
            return Err(StaffError::Invalid(vec![("state", "EXPIRED")]));
        }
        let ends = now.max(held.starts_at);
        sqlx::query!(
            "UPDATE commercial_adjustments
                SET status = 'ended', ends_at = $2, ended_by = $3, ended_at = $4,
                    version = version + 1, updated_by = $3, updated_at = $4
              WHERE id = $1",
            id,
            ends,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        if held.for_workspace {
            self.workspace_history(tx.connection(), actor, id, "discount.ended")
                .await?;
        }
        let event = crate::Event {
            action: "discount.ended",
            target_kind: DISCOUNT,
            target_id: id,
            reason: Some(reason),
            changes: json!({
                "reference": held.reference,
                "endsAt": { "from": held.ends_at, "to": ends },
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn workspace_history(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        id: Uuid,
        action: &str,
    ) -> Result<(), StaffError> {
        let outcome = sqlx::query_scalar!(
            "SELECT console_record_workspace_adjustment($1, $2, $3, $4)",
            id,
            action,
            self.clock.now(),
            actor.request_id,
        )
        .fetch_one(connection)
        .await?;
        match outcome.as_deref() {
            Some("done") => Ok(()),
            _ => Err(StaffError::Internal("discount_workspace_history")),
        }
    }
}

/// The discounts in force at `now` for a plan in one currency, and for whom the quote
/// is: those for the plan alone, and those for the workspace or the country named.
pub(crate) async fn discounts_in_force(
    connection: &mut PgConnection,
    plan_reference: &str,
    currency: Currency,
    whom: QuoteFor<'_>,
    now: OffsetDateTime,
) -> Result<Vec<Discount>, sqlx::Error> {
    let rows = sqlx::query!(
        "SELECT a.reference, a.applies, a.basis_points, a.amount, a.priority, a.stacks
           FROM commercial_adjustments a
          WHERE a.status = 'approved' AND greatest(a.starts_at, a.approved_at) <= $1
            AND (a.ends_at IS NULL OR a.ends_at > $1)
            AND (a.plan_reference IS NULL OR a.plan_reference = $2)
            AND (a.currency IS NULL OR a.currency = $3)
            AND ((NOT a.for_workspace AND a.country IS NULL)
                 OR a.country = $4
                 OR ($5::uuid IS NOT NULL AND a.for_workspace AND a.id IN (
                         SELECT adjustment_id FROM console_adjustment_workspaces(NULL, $5))))
          ORDER BY a.reference",
        now,
        plan_reference,
        currency.code(),
        whom.country,
        whom.tenant,
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let applies = match row.applies.as_str() {
                "subscription" => Applies::Subscription,
                _ => Applies::TicketFee,
            };
            let reduction = match (row.basis_points, row.amount) {
                (Some(bp), _) => Reduction::Percent {
                    basis_points: u32::try_from(bp).ok()?,
                },
                (None, Some(amount)) => Reduction::Amount { amount, currency },
                (None, None) => return None,
            };
            Some(Discount {
                reference: row.reference,
                applies,
                reduction,
                priority: row.priority,
                stacks: row.stacks,
            })
        })
        .collect())
}

/// Discounts with their workspace and state, all or one, newest first.
async fn discount_rows(
    connection: &mut PgConnection,
    id: Option<Uuid>,
    now: OffsetDateTime,
) -> Result<Vec<DiscountRow>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT a.id, a.reference, a.description, a.applies, a.basis_points, a.amount,
                  a.currency, a.priority, a.stacks, a.plan_reference, a.country, a.starts_at,
                  a.ends_at, a.uses_limit, a.reason, a.approved_at, a.ended_at, a.version,
                  a.created_at, a.updated_at, r.id AS "request_id?",
                  person_name(c.display_name, c.first_name, c.last_name) AS created_by_name,
                  w.tenant_id AS "tenant_id?", w.tenant_name AS "tenant_name?",
                  w.tenant_status AS "tenant_status?",
                  CASE WHEN a.status = 'ended' THEN 'ended'
                       WHEN a.status = 'pending' THEN
                           CASE WHEN r.status IN ('pending', 'returned', 'approved')
                                     AND r.expires_at > $2 THEN 'pending'
                                ELSE 'not_approved' END
                       WHEN a.ends_at IS NOT NULL AND a.ends_at <= $2 THEN 'expired'
                       WHEN greatest(a.starts_at, a.approved_at) > $2 THEN 'scheduled'
                       ELSE 'in_force' END AS "state!"
             FROM commercial_adjustments a
             LEFT JOIN users c ON c.id = a.created_by
             LEFT JOIN LATERAL (
                 SELECT q.id, q.status, q.expires_at FROM approval_requests q
                  WHERE q.target_kind = 'discount' AND q.target_id = a.id
                  ORDER BY q.created_at DESC, q.id DESC LIMIT 1) r ON true
             LEFT JOIN console_adjustment_workspaces($1, NULL) w ON w.adjustment_id = a.id
            WHERE $1::uuid IS NULL OR a.id = $1
            ORDER BY a.created_at DESC, a.id DESC"#,
        id,
        now,
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| DiscountRow {
            id: row.id,
            reference: row.reference,
            description: row.description,
            applies: row.applies,
            basis_points: row.basis_points,
            amount: row.amount,
            currency: row.currency,
            priority: row.priority,
            stacks: row.stacks,
            plan_reference: row.plan_reference,
            country: row.country,
            tenant_id: row.tenant_id,
            tenant_name: row.tenant_name,
            tenant_status: row.tenant_status,
            starts_at: row.starts_at,
            ends_at: row.ends_at,
            uses_limit: row.uses_limit,
            reason: row.reason,
            state: row.state,
            request_id: row.request_id,
            approved_at: row.approved_at,
            ended_at: row.ended_at,
            version: row.version,
            created_by: row.created_by_name,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::{NewDiscount, Problems, check, is_discount_reference};
    use time::{Duration, OffsetDateTime};

    #[test]
    fn references_are_uppercase_words_with_hyphens() {
        for good in ["AB", "LAUNCH-2027", "2027-PILOT", "X1"] {
            assert!(is_discount_reference(good), "{good}");
        }
        for bad in [
            "",
            "A",
            "launch",
            "-LAUNCH",
            "LAUNCH_2027",
            "WITH SPACE",
            &"A".repeat(41),
        ] {
            assert!(!is_discount_reference(bad), "{bad}");
        }
    }

    fn problems(new: NewDiscount<'_>) -> Problems {
        let mut problems = Problems::new();
        check(&new, OffsetDateTime::UNIX_EPOCH, &mut problems);
        problems.sort_unstable();
        problems
    }

    fn good() -> NewDiscount<'static> {
        NewDiscount {
            reference: Some("LAUNCH-2027"),
            description: Some("Launch offer"),
            applies: Some("subscription"),
            kind: Some("percent"),
            value: Some(1000),
            plan_reference: Some("growth"),
            ..NewDiscount::default()
        }
    }

    #[test]
    fn a_complete_discount_passes() {
        assert!(problems(good()).is_empty());
    }

    #[test]
    fn nothing_below_zero_and_nothing_for_everyone() {
        // A percentage above 100%, a fixed amount of nothing, and no currency for an
        // amount are refused, so no discount can push a price or fee below zero.
        let over = NewDiscount {
            value: Some(10_001),
            ..good()
        };
        assert_eq!(problems(over), [("value", "NOT_VALID")]);
        let nothing = NewDiscount {
            kind: Some("amount"),
            value: Some(0),
            currency: Some("KES"),
            ..good()
        };
        assert_eq!(problems(nothing), [("value", "NOT_VALID")]);
        let no_currency = NewDiscount {
            kind: Some("amount"),
            value: Some(500),
            ..good()
        };
        assert_eq!(problems(no_currency), [("currency", "REQUIRED")]);
        // A discount names who it is for.
        let everyone = NewDiscount {
            plan_reference: None,
            ..good()
        };
        assert_eq!(problems(everyone), [("target", "REQUIRED")]);
        let both = NewDiscount {
            country: Some("KE"),
            tenant: Some(uuid::Uuid::nil()),
            ..good()
        };
        assert_eq!(problems(both), [("target", "NOT_VALID")]);
    }

    #[test]
    fn its_period_starts_now_or_later_and_ends_after_it_starts() {
        let start = OffsetDateTime::UNIX_EPOCH;
        let past = NewDiscount {
            starts_at: Some(start - Duration::seconds(1)),
            ..good()
        };
        assert_eq!(problems(past), [("startsAt", "IN_PAST")]);
        let far = NewDiscount {
            starts_at: Some(start + Duration::days(367)),
            ..good()
        };
        assert_eq!(problems(far), [("startsAt", "TOO_FAR")]);
        let backwards = NewDiscount {
            ends_at: Some(start),
            ..good()
        };
        assert_eq!(problems(backwards), [("endsAt", "BEFORE_START")]);
    }
}
