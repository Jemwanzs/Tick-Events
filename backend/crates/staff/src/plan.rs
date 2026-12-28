//! Plans with versions, prices and entitlements (P04-M5 part 1, D-304).
//!
//! A plan is a reference; its terms are versions. A draft is edited freely, published
//! only once a second person approves, and afterwards never changes (the database
//! refuses it as well): a new draft copies it and is published in its place, and the
//! version before is retired, still describing what was agreed under it. Nothing here
//! charges anyone, and no workspace is on a plan until subscriptions exist (part 2).
//! Amounts are whole minor units and fees whole basis points (D-149).

use serde_json::{Value, json};
use sqlx::PgConnection;
use tickevents_core::{
    country::is_country,
    id::UserId,
    money::{Currency, MAX_MINOR_UNITS},
};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    Actor, Permission, Record, Staff, StaffError,
    approval::{Kind, NewRequest},
    records, typed,
};

/// What history and requests call a plan.
const PLAN: &str = "plan";

/// How a version is paid for. `contract` terms are agreed with each organizer, so the
/// version itself has no price (P005 §14, "Enterprise: Custom").
pub const BILLING: [&str; 6] = [
    "free",
    "monthly",
    "quarterly",
    "annual",
    "per_event",
    "contract",
];

pub const VERSION_STATES: [&str; 4] = ["draft", "published", "retired", "archived"];

/// Whether an entitlement counts something or switches something on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntitlementKind {
    Limit,
    Switch,
}

impl EntitlementKind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Limit => "limit",
            Self::Switch => "switch",
        }
    }
}

/// What a plan can include, from P005 §16. Only keys: the features they name are built
/// in their own phases, and the check that uses them comes with subscriptions (part 2).
pub const ENTITLEMENTS: [(&str, EntitlementKind); 14] = [
    ("active_events", EntitlementKind::Limit),
    ("organizer_users", EntitlementKind::Limit),
    ("scanner_agents", EntitlementKind::Limit),
    ("advanced_registration_forms", EntitlementKind::Switch),
    ("custom_ticket_designs", EntitlementKind::Switch),
    ("design_studio", EntitlementKind::Switch),
    ("advanced_analytics", EntitlementKind::Switch),
    ("custom_domains", EntitlementKind::Switch),
    ("white_label_branding", EntitlementKind::Switch),
    ("api_access", EntitlementKind::Switch),
    ("premium_support", EntitlementKind::Switch),
    ("advanced_communications", EntitlementKind::Switch),
    ("sponsor_management", EntitlementKind::Switch),
    ("multi_event_management", EntitlementKind::Switch),
];

const LONGEST_NAME: usize = 80;
const LONGEST_REFERENCE: usize = 40;
const MOST_MARKETS: usize = 250;
const MOST_PRICES: usize = 50;
const MOST_TRIAL_DAYS: i32 = 365;
const MOST_GRACE_DAYS: i32 = 90;
/// 100% in basis points.
const WHOLE: i32 = 10_000;
/// The largest limit a plan may state; above it, no limit is the honest answer.
const LARGEST_QUANTITY: i32 = 1_000_000;

/// One currency's price. Amounts are whole minor units of that currency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Price {
    pub currency: String,
    /// For each billing period, or each event; zero when free.
    pub base_amount: i64,
    /// The platform's fee on each ticket sold, in basis points.
    pub fee_basis_points: i32,
    /// A fixed platform fee on each ticket sold.
    pub ticket_fee_amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entitlement {
    pub key: String,
    pub included: bool,
    /// A limit's largest number; `None` means no limit, and always for a switch.
    pub quantity: Option<i32>,
}

/// What a version says. Everything a customer would see or pay is here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Terms {
    pub name: String,
    pub description: Option<String>,
    pub billing: String,
    pub trial_days: i32,
    pub grace_days: i32,
    /// ISO 3166-1 alpha-2 codes where it may be offered.
    pub markets: Vec<String>,
    pub note: Option<String>,
    pub prices: Vec<Price>,
    pub entitlements: Vec<Entitlement>,
}

#[derive(Debug, Clone)]
pub struct VersionSummary {
    pub id: Uuid,
    pub number: i32,
    pub state: String,
    pub name: String,
    pub billing: String,
    pub effective_from: Option<OffsetDateTime>,
    pub retired_at: Option<OffsetDateTime>,
    pub archived_at: Option<OffsetDateTime>,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct PlanRow {
    pub id: Uuid,
    pub reference: String,
    /// The name of its newest version.
    pub name: String,
    /// The version that applies now, if one is published.
    pub published: Option<VersionSummary>,
    /// The number of the draft, if there is one.
    pub draft: Option<i32>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct PlanProfile {
    pub plan: PlanRow,
    /// Newest first.
    pub versions: Vec<VersionSummary>,
    /// The request to publish its draft, while it is open.
    pub request_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct PlanVersion {
    pub id: Uuid,
    pub plan_id: Uuid,
    pub reference: String,
    pub number: i32,
    pub state: String,
    pub terms: Terms,
    pub revision: i32,
    pub effective_from: Option<OffsetDateTime>,
    pub published_by: Option<String>,
    pub retired_by: Option<String>,
    pub retired_at: Option<OffsetDateTime>,
    pub archived_by: Option<String>,
    pub archived_at: Option<OffsetDateTime>,
    pub updated_by: Option<String>,
    pub updated_at: OffsetDateTime,
    /// The open request to publish this version.
    pub request_id: Option<Uuid>,
}

type Problems = Vec<(&'static str, &'static str)>;

fn problems_or<T>(mut problems: Problems, value: T) -> Result<T, StaffError> {
    problems.sort_unstable();
    problems.dedup();
    if problems.is_empty() {
        Ok(value)
    } else {
        Err(StaffError::Invalid(problems))
    }
}

/// A reason or note as typed, or the problem with it.
fn text_or<'a>(
    problems: &mut Problems,
    field: &'static str,
    text: Option<&'a str>,
    required: bool,
) -> Option<&'a str> {
    match typed(field, text, required) {
        Ok(text) => text,
        Err(StaffError::Invalid(mut more)) => {
            problems.append(&mut more);
            None
        }
        Err(_) => None,
    }
}

/// A reference: a lower-case letter, then letters, digits or hyphens.
fn is_reference(reference: &str) -> bool {
    let mut chars = reference.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && (2..=LONGEST_REFERENCE).contains(&reference.len())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn entitlement_kind(key: &str) -> Option<EntitlementKind> {
    ENTITLEMENTS
        .iter()
        .find(|(known, _)| *known == key)
        .map(|(_, kind)| *kind)
}

/// The terms as they will be saved, in a fixed order and without repeats, or the
/// problems with them. Whether they are complete enough to publish is
/// [`publication_problems`].
fn checked(terms: Terms, problems: &mut Problems) -> Terms {
    let name = terms.name.trim().to_owned();
    if name.is_empty() {
        problems.push(("name", "REQUIRED"));
    } else if name.chars().count() > LONGEST_NAME {
        problems.push(("name", "TOO_LONG"));
    }
    let description =
        text_or(problems, "description", terms.description.as_deref(), false).map(str::to_owned);
    let note = text_or(problems, "note", terms.note.as_deref(), false).map(str::to_owned);
    let billing = terms.billing.trim().to_owned();
    if !BILLING.contains(&billing.as_str()) {
        problems.push(("billing", "NOT_VALID"));
    }
    if !(0..=MOST_TRIAL_DAYS).contains(&terms.trial_days) {
        problems.push(("trialDays", "OUT_OF_RANGE"));
    }
    if !(0..=MOST_GRACE_DAYS).contains(&terms.grace_days) {
        problems.push(("graceDays", "OUT_OF_RANGE"));
    }
    let mut markets: Vec<String> = terms
        .markets
        .into_iter()
        .map(|code| code.trim().to_owned())
        .filter(|code| !code.is_empty())
        .collect();
    markets.sort();
    markets.dedup();
    if markets.len() > MOST_MARKETS {
        problems.push(("markets", "TOO_MANY"));
    } else if markets.iter().any(|code| !is_country(code)) {
        problems.push(("markets", "UNKNOWN"));
    }

    let mut prices = terms.prices;
    for price in &mut prices {
        price.currency = price.currency.trim().to_owned();
        if Currency::from_code(&price.currency).is_err() {
            problems.push(("prices", "UNKNOWN_CURRENCY"));
        }
        let amounts = 0..=MAX_MINOR_UNITS;
        if !amounts.contains(&price.base_amount) || !amounts.contains(&price.ticket_fee_amount) {
            problems.push(("prices", "OUT_OF_RANGE"));
        }
        if !(0..=WHOLE).contains(&price.fee_basis_points) {
            problems.push(("prices", "FEE_OUT_OF_RANGE"));
        }
    }
    prices.sort_by(|a, b| a.currency.cmp(&b.currency));
    if prices
        .windows(2)
        .any(|pair| pair[0].currency == pair[1].currency)
    {
        problems.push(("prices", "REPEATED"));
    }
    if prices.len() > MOST_PRICES {
        problems.push(("prices", "TOO_MANY"));
    }

    let mut entitlements = Vec::new();
    for entitlement in terms.entitlements {
        let key = entitlement.key.trim().to_owned();
        let Some(kind) = entitlement_kind(&key) else {
            problems.push(("entitlements", "UNKNOWN"));
            continue;
        };
        if entitlements
            .iter()
            .any(|seen: &Entitlement| seen.key == key)
        {
            problems.push(("entitlements", "REPEATED"));
            continue;
        }
        let quantity = match (kind, entitlement.included, entitlement.quantity) {
            (EntitlementKind::Switch, _, Some(_)) | (_, false, Some(_)) => {
                problems.push(("entitlements", "QUANTITY_NOT_ALLOWED"));
                None
            }
            (EntitlementKind::Limit, true, Some(quantity))
                if !(0..=LARGEST_QUANTITY).contains(&quantity) =>
            {
                problems.push(("entitlements", "OUT_OF_RANGE"));
                None
            }
            (_, _, quantity) => quantity,
        };
        entitlements.push(Entitlement {
            key,
            included: entitlement.included,
            quantity,
        });
    }
    let order = |key: &str| ENTITLEMENTS.iter().position(|(known, _)| *known == key);
    entitlements.sort_by_key(|entitlement| order(&entitlement.key));

    Terms {
        name,
        description,
        billing,
        trial_days: terms.trial_days,
        grace_days: terms.grace_days,
        markets,
        note,
        prices,
        entitlements,
    }
}

/// What keeps checked terms from being published. `enabled` holds the currencies the
/// register allows now (D-294).
fn publication_problems(terms: &Terms, enabled: &[String]) -> Problems {
    let mut problems = Problems::new();
    if terms.markets.is_empty() {
        problems.push(("markets", "REQUIRED"));
    }
    match terms.billing.as_str() {
        "contract" if !terms.prices.is_empty() => problems.push(("prices", "CONTRACT_PRICED")),
        "contract" => {}
        _ if terms.prices.is_empty() => problems.push(("prices", "REQUIRED")),
        "free" if terms.prices.iter().any(|price| price.base_amount != 0) => {
            problems.push(("prices", "FREE_HAS_PRICE"));
        }
        _ => {}
    }
    if terms
        .prices
        .iter()
        .any(|price| !enabled.contains(&price.currency))
    {
        problems.push(("prices", "CURRENCY_DISABLED"));
    }
    problems
}

fn terms_json(terms: &Terms) -> Value {
    json!({
        "name": terms.name,
        "description": terms.description,
        "billing": terms.billing,
        "trialDays": terms.trial_days,
        "graceDays": terms.grace_days,
        "markets": terms.markets,
        "note": terms.note,
        "prices": terms.prices.iter().map(|price| json!({
            "currency": price.currency,
            "baseAmount": price.base_amount,
            "feeBasisPoints": price.fee_basis_points,
            "ticketFeeAmount": price.ticket_fee_amount,
        })).collect::<Vec<_>>(),
        "entitlements": terms.entitlements.iter().map(|entitlement| json!({
            "key": entitlement.key,
            "included": entitlement.included,
            "quantity": entitlement.quantity,
        })).collect::<Vec<_>>(),
    })
}

/// Each part that differs, as `{from, to}`.
fn differences(before: &Terms, after: &Terms) -> Value {
    let (before, after) = (terms_json(before), terms_json(after));
    let mut changes = json!({});
    for (key, value) in after.as_object().into_iter().flatten() {
        if before[key] != *value {
            changes[key] = json!({ "from": before[key], "to": value });
        }
    }
    changes
}

impl Staff {
    /// Every plan, by reference.
    pub async fn plans(&self, user: UserId) -> Result<Vec<PlanRow>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::PlansRead)).await?;
        let rows = plan_rows(tx.connection(), None).await?;
        tx.commit().await?;
        Ok(rows)
    }

    /// One plan and its versions, newest first.
    pub async fn plan(&self, user: UserId, id: Uuid) -> Result<PlanProfile, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::PlansRead)).await?;
        let plan = plan_rows(tx.connection(), Some(id))
            .await?
            .pop()
            .ok_or(StaffError::NotFound)?;
        let versions = summaries(tx.connection(), id).await?;
        let request_id = self.open_request(tx.connection(), id).await?;
        tx.commit().await?;
        Ok(PlanProfile {
            plan,
            versions,
            request_id,
        })
    }

    /// One version with all its terms.
    pub async fn plan_version(
        &self,
        user: UserId,
        plan: Uuid,
        version: Uuid,
    ) -> Result<PlanVersion, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::PlansRead)).await?;
        let mut found = version_detail(tx.connection(), plan, version).await?;
        if found.state == "draft" {
            found.request_id = self.open_request(tx.connection(), plan).await?;
        }
        tx.commit().await?;
        Ok(found)
    }

    pub async fn plan_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::PlansRead)).await?;
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM plans WHERE id = $1) AS "exists!""#,
            id
        )
        .fetch_one(tx.connection())
        .await?;
        if !exists {
            return Err(StaffError::NotFound);
        }
        let found = records(tx.connection(), Some((PLAN, id)), before).await?;
        tx.commit().await?;
        Ok(found)
    }

    /// Adds a plan with its first version, a draft. It is offered to nobody.
    pub async fn create_plan(
        &self,
        actor: Actor,
        reference: Option<&str>,
        terms: Terms,
        reason: Option<&str>,
    ) -> Result<(Uuid, Uuid), StaffError> {
        let (mut tx, _) = self.open(actor.user, Some(Permission::PlansCreate)).await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reference = reference.map(str::trim).unwrap_or_default();
        if reference.is_empty() {
            problems.push(("reference", "REQUIRED"));
        } else if !is_reference(reference) {
            problems.push(("reference", "NOT_VALID"));
        }
        let reason = text_or(&mut problems, "reason", reason, true).unwrap_or_default();
        let terms = checked(terms, &mut problems);
        problems_or(problems, ())?;
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM plans WHERE reference = $1) AS "exists!""#,
            reference
        )
        .fetch_one(tx.connection())
        .await?;
        if exists {
            return Err(StaffError::Invalid(vec![("reference", "ALREADY_EXISTS")]));
        }
        let (id, version) = (self.ids.next_id(), self.ids.next_id());
        let now = self.clock.now();
        sqlx::query!(
            "INSERT INTO plans (id, reference, created_by, created_at, updated_by, updated_at)
             VALUES ($1, $2, $3, $4, $3, $4)",
            id,
            reference,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        self.insert_version(tx.connection(), actor, id, version, 1, &terms)
            .await?;
        let event = crate::Event {
            action: "plan.created",
            target_kind: PLAN,
            target_id: id,
            reason: Some(reason),
            changes: json!({
                "reference": reference,
                "version": 1,
                "terms": terms_json(&terms),
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok((id, version))
    }

    /// Saves a draft's terms as a whole. Not while a request to publish it is open, so
    /// that an approval covers what was asked.
    pub async fn change_draft(
        &self,
        actor: Actor,
        plan: Uuid,
        version: Uuid,
        revision: i32,
        terms: Terms,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self.open(actor.user, Some(Permission::PlansCreate)).await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = text_or(&mut problems, "reason", reason, false);
        let terms = checked(terms, &mut problems);
        problems_or(problems, ())?;
        let reference = hold(tx.connection(), plan).await?;
        let current = version_detail(tx.connection(), plan, version).await?;
        if current.state != "draft" {
            return Err(StaffError::Invalid(vec![("state", "NOT_DRAFT")]));
        }
        if current.revision != revision {
            return Err(StaffError::Stale);
        }
        if self.open_request(tx.connection(), plan).await?.is_some() {
            return Err(StaffError::RequestOpen);
        }
        let changes = differences(&current.terms, &terms);
        if changes.as_object().is_none_or(serde_json::Map::is_empty) {
            return Err(StaffError::Invalid(vec![("terms", "UNCHANGED")]));
        }
        sqlx::query!(
            "UPDATE plan_versions
                SET name = $2, description = $3, billing = $4, trial_days = $5, grace_days = $6,
                    markets = $7, note = $8, revision = revision + 1, updated_by = $9,
                    updated_at = $10
              WHERE id = $1",
            version,
            terms.name,
            terms.description,
            terms.billing,
            terms.trial_days,
            terms.grace_days,
            &terms.markets,
            terms.note,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        sqlx::query!(
            "DELETE FROM plan_prices WHERE plan_version_id = $1",
            version
        )
        .execute(tx.connection())
        .await?;
        sqlx::query!(
            "DELETE FROM plan_entitlements WHERE plan_version_id = $1",
            version
        )
        .execute(tx.connection())
        .await?;
        insert_terms(tx.connection(), version, &terms).await?;
        touch(tx.connection(), plan, actor.user, self.clock.now()).await?;
        let event = crate::Event {
            action: "plan.draft_changed",
            target_kind: PLAN,
            target_id: plan,
            reason,
            changes: json!({
                "reference": reference,
                "version": current.number,
                "changes": changes,
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Starts a new draft from the newest version, to change terms that were published.
    pub async fn start_draft(
        &self,
        actor: Actor,
        plan: Uuid,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self.open(actor.user, Some(Permission::PlansCreate)).await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = text_or(&mut problems, "reason", reason, false);
        problems_or(problems, ())?;
        let reference = hold(tx.connection(), plan).await?;
        let versions = summaries(tx.connection(), plan).await?;
        if versions.iter().any(|version| version.state == "draft") {
            return Err(StaffError::Invalid(vec![("draft", "EXISTS")]));
        }
        let newest = versions.first().ok_or(StaffError::NotFound)?;
        let from = version_detail(tx.connection(), plan, newest.id).await?;
        let id = self.ids.next_id();
        let number = newest.number + 1;
        self.insert_version(tx.connection(), actor, plan, id, number, &from.terms)
            .await?;
        touch(tx.connection(), plan, actor.user, self.clock.now()).await?;
        let event = crate::Event {
            action: "plan.draft_started",
            target_kind: PLAN,
            target_id: plan,
            reason,
            changes: json!({
                "reference": reference,
                "version": number,
                "copiedFrom": from.number,
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Asks a second person to publish a draft as it is now (D-304).
    pub async fn propose_publication(
        &self,
        actor: Actor,
        plan: Uuid,
        version: Uuid,
        revision: i32,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::PlansPublish))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = text_or(&mut problems, "reason", reason, true).unwrap_or_default();
        problems_or(problems, ())?;
        let reference = hold(tx.connection(), plan).await?;
        let draft = version_detail(tx.connection(), plan, version).await?;
        if draft.state != "draft" {
            return Err(StaffError::Invalid(vec![("state", "NOT_DRAFT")]));
        }
        if draft.revision != revision {
            return Err(StaffError::Stale);
        }
        let enabled = enabled_currencies(tx.connection()).await?;
        problems_or(publication_problems(&draft.terms, &enabled), ())?;
        let replaces = summaries(tx.connection(), plan)
            .await?
            .into_iter()
            .find(|version| version.state == "published")
            .map(|version| version.number);
        let request = NewRequest {
            kind: Kind::PlanPublish,
            target_kind: PLAN,
            target_id: plan,
            change: json!({
                "reference": reference,
                "name": draft.terms.name,
                "versionId": draft.id,
                "version": draft.number,
                "revision": draft.revision,
                "replaces": replaces,
            }),
            reason,
        };
        let request = self.ask(&mut tx, actor, request).await?;
        tx.commit().await?;
        Ok(request)
    }

    /// Publishes the approved draft and retires the version it replaces. False when the
    /// draft is no longer as the request found it or can no longer be published.
    pub(crate) async fn carry_out_publication(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        approval: Uuid,
        plan: Uuid,
        change: &Value,
        reason: &str,
    ) -> Result<bool, StaffError> {
        let version: Option<Uuid> = change["versionId"].as_str().and_then(|id| id.parse().ok());
        let revision = change["revision"].as_i64();
        let (Some(version), Some(revision)) = (version, revision) else {
            return Ok(false);
        };
        let reference = match hold(connection, plan).await {
            Ok(reference) => reference,
            Err(StaffError::NotFound) => return Ok(false),
            Err(error) => return Err(error),
        };
        let draft = match version_detail(connection, plan, version).await {
            Ok(draft) => draft,
            Err(StaffError::NotFound) => return Ok(false),
            Err(error) => return Err(error),
        };
        if draft.state != "draft" || i64::from(draft.revision) != revision {
            return Ok(false);
        }
        let enabled = enabled_currencies(connection).await?;
        if !publication_problems(&draft.terms, &enabled).is_empty() {
            return Ok(false);
        }
        let now = self.clock.now();
        let retired = sqlx::query_scalar!(
            "UPDATE plan_versions
                SET state = 'retired', retired_by = $2, retired_at = $3, updated_by = $2,
                    updated_at = $3
              WHERE plan_id = $1 AND state = 'published'
          RETURNING number",
            plan,
            actor.user.0,
            now,
        )
        .fetch_optional(&mut *connection)
        .await?;
        sqlx::query!(
            "UPDATE plan_versions
                SET state = 'published', published_by = $2, published_at = $3,
                    effective_from = $3, updated_by = $2, updated_at = $3
              WHERE id = $1",
            version,
            actor.user.0,
            now,
        )
        .execute(&mut *connection)
        .await?;
        touch(connection, plan, actor.user, now).await?;
        let event = crate::Event {
            action: "plan.published",
            target_kind: PLAN,
            target_id: plan,
            reason: Some(reason),
            changes: json!({
                "reference": reference,
                "version": draft.number,
                "retired": retired,
                "approval": approval,
            }),
        };
        self.record(connection, actor, event).await?;
        Ok(true)
    }

    /// Stops offering a published version, at once. What was agreed under it stays as it
    /// was; with no published version, the plan is offered to nobody.
    pub async fn retire_version(
        &self,
        actor: Actor,
        plan: Uuid,
        version: Uuid,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        self.move_version(actor, plan, version, "published", "retired", reason)
            .await
    }

    /// Moves a retired version out of the ordinary list. It is kept, unchanged.
    pub async fn archive_version(
        &self,
        actor: Actor,
        plan: Uuid,
        version: Uuid,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        self.move_version(actor, plan, version, "retired", "archived", reason)
            .await
    }

    async fn move_version(
        &self,
        actor: Actor,
        plan: Uuid,
        version: Uuid,
        from: &'static str,
        to: &'static str,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::PlansPublish))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = text_or(&mut problems, "reason", reason, true).unwrap_or_default();
        problems_or(problems, ())?;
        let reference = hold(tx.connection(), plan).await?;
        let current = version_detail(tx.connection(), plan, version).await?;
        if current.state != from {
            return Err(StaffError::Invalid(vec![("state", "NOT_VALID")]));
        }
        let now = self.clock.now();
        if to == "retired" {
            sqlx::query!(
                "UPDATE plan_versions
                    SET state = 'retired', retired_by = $2, retired_at = $3, updated_by = $2,
                        updated_at = $3
                  WHERE id = $1",
                version,
                actor.user.0,
                now,
            )
            .execute(tx.connection())
            .await?;
        } else {
            sqlx::query!(
                "UPDATE plan_versions
                    SET state = 'archived', archived_by = $2, archived_at = $3, updated_by = $2,
                        updated_at = $3
                  WHERE id = $1",
                version,
                actor.user.0,
                now,
            )
            .execute(tx.connection())
            .await?;
        }
        touch(tx.connection(), plan, actor.user, now).await?;
        let event = crate::Event {
            action: if to == "retired" {
                "plan.retired"
            } else {
                "plan.archived"
            },
            target_kind: PLAN,
            target_id: plan,
            reason: Some(reason),
            changes: json!({ "reference": reference, "version": current.number }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn insert_version(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        plan: Uuid,
        id: Uuid,
        number: i32,
        terms: &Terms,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO plan_versions
                 (id, plan_id, number, name, description, billing, trial_days, grace_days,
                  markets, note, created_by, created_at, updated_by, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $11, $12)",
            id,
            plan,
            number,
            terms.name,
            terms.description,
            terms.billing,
            terms.trial_days,
            terms.grace_days,
            &terms.markets,
            terms.note,
            actor.user.0,
            self.clock.now(),
        )
        .execute(&mut *connection)
        .await?;
        insert_terms(connection, id, terms).await
    }

    /// The open request to publish a plan's draft.
    async fn open_request(
        &self,
        connection: &mut PgConnection,
        plan: Uuid,
    ) -> Result<Option<Uuid>, sqlx::Error> {
        sqlx::query_scalar!(
            "SELECT id FROM approval_requests
              WHERE target_kind = $1 AND target_id = $2 AND expires_at > $3
                AND status IN ('pending', 'returned', 'approved')",
            PLAN,
            plan,
            self.clock.now(),
        )
        .fetch_optional(connection)
        .await
    }
}

async fn insert_terms(
    connection: &mut PgConnection,
    version: Uuid,
    terms: &Terms,
) -> Result<(), sqlx::Error> {
    for price in &terms.prices {
        sqlx::query!(
            "INSERT INTO plan_prices
                 (plan_version_id, currency, base_amount, fee_basis_points, ticket_fee_amount)
             VALUES ($1, $2, $3, $4, $5)",
            version,
            price.currency,
            price.base_amount,
            price.fee_basis_points,
            price.ticket_fee_amount,
        )
        .execute(&mut *connection)
        .await?;
    }
    for entitlement in &terms.entitlements {
        sqlx::query!(
            "INSERT INTO plan_entitlements (plan_version_id, key, included, quantity)
             VALUES ($1, $2, $3, $4)",
            version,
            entitlement.key,
            entitlement.included,
            entitlement.quantity,
        )
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}

/// Records who changed the plan's versions last, and when.
async fn touch(
    connection: &mut PgConnection,
    plan: Uuid,
    user: UserId,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE plans SET updated_by = $2, updated_at = $3 WHERE id = $1",
        plan,
        user.0,
        now,
    )
    .execute(connection)
    .await?;
    Ok(())
}

async fn enabled_currencies(connection: &mut PgConnection) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar!("SELECT code FROM currencies WHERE status = 'enabled'")
        .fetch_all(connection)
        .await
}

/// The plan's reference, with the plan locked until the transaction ends, so that one
/// change to its versions happens at a time.
async fn hold(connection: &mut PgConnection, id: Uuid) -> Result<String, StaffError> {
    sqlx::query_scalar!("SELECT reference FROM plans WHERE id = $1 FOR UPDATE", id)
        .fetch_optional(connection)
        .await?
        .ok_or(StaffError::NotFound)
}

async fn summaries(
    connection: &mut PgConnection,
    plan: Uuid,
) -> Result<Vec<VersionSummary>, sqlx::Error> {
    let rows = sqlx::query!(
        "SELECT id, number, state, name, billing, effective_from, retired_at, archived_at,
                updated_at
           FROM plan_versions WHERE plan_id = $1 ORDER BY number DESC",
        plan
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| VersionSummary {
            id: row.id,
            number: row.number,
            state: row.state,
            name: row.name,
            billing: row.billing,
            effective_from: row.effective_from,
            retired_at: row.retired_at,
            archived_at: row.archived_at,
            updated_at: row.updated_at,
        })
        .collect())
}

async fn version_detail(
    connection: &mut PgConnection,
    plan: Uuid,
    version: Uuid,
) -> Result<PlanVersion, StaffError> {
    let row = sqlx::query!(
        "SELECT v.id, v.plan_id, p.reference, v.number, v.state, v.name, v.description,
                v.billing, v.trial_days, v.grace_days, v.markets, v.note, v.revision,
                v.effective_from, v.retired_at, v.archived_at, v.updated_at,
                person_name(pb.display_name, pb.first_name, pb.last_name) AS published_by,
                person_name(rb.display_name, rb.first_name, rb.last_name) AS retired_by,
                person_name(ab.display_name, ab.first_name, ab.last_name) AS archived_by,
                person_name(ub.display_name, ub.first_name, ub.last_name) AS updated_by
           FROM plan_versions v
           JOIN plans p ON p.id = v.plan_id
           LEFT JOIN users pb ON pb.id = v.published_by
           LEFT JOIN users rb ON rb.id = v.retired_by
           LEFT JOIN users ab ON ab.id = v.archived_by
           LEFT JOIN users ub ON ub.id = v.updated_by
          WHERE v.id = $1 AND v.plan_id = $2",
        version,
        plan
    )
    .fetch_optional(&mut *connection)
    .await?
    .ok_or(StaffError::NotFound)?;
    let prices = sqlx::query_as!(
        Price,
        "SELECT currency, base_amount, fee_basis_points, ticket_fee_amount
           FROM plan_prices WHERE plan_version_id = $1 ORDER BY currency",
        version
    )
    .fetch_all(&mut *connection)
    .await?;
    let mut entitlements = sqlx::query_as!(
        Entitlement,
        "SELECT key, included, quantity FROM plan_entitlements WHERE plan_version_id = $1",
        version
    )
    .fetch_all(&mut *connection)
    .await?;
    let order = |key: &str| ENTITLEMENTS.iter().position(|(known, _)| *known == key);
    entitlements.sort_by_key(|entitlement| order(&entitlement.key));
    Ok(PlanVersion {
        id: row.id,
        plan_id: row.plan_id,
        reference: row.reference,
        number: row.number,
        state: row.state,
        terms: Terms {
            name: row.name,
            description: row.description,
            billing: row.billing,
            trial_days: row.trial_days,
            grace_days: row.grace_days,
            markets: row.markets,
            note: row.note,
            prices,
            entitlements,
        },
        revision: row.revision,
        effective_from: row.effective_from,
        published_by: row.published_by,
        retired_by: row.retired_by,
        retired_at: row.retired_at,
        archived_by: row.archived_by,
        archived_at: row.archived_at,
        updated_by: row.updated_by,
        updated_at: row.updated_at,
        request_id: None,
    })
}

async fn plan_rows(
    connection: &mut PgConnection,
    id: Option<Uuid>,
) -> Result<Vec<PlanRow>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT p.id, p.reference, p.created_at,
                  newest.name AS "name!",
                  draft.number AS "draft?",
                  live.id AS "live_id?", live.number AS "live_number?",
                  live.name AS "live_name?", live.billing AS "live_billing?",
                  live.effective_from AS "live_effective_from?",
                  live.updated_at AS "live_updated_at?"
             FROM plans p
             JOIN LATERAL (SELECT name FROM plan_versions
                            WHERE plan_id = p.id ORDER BY number DESC LIMIT 1) newest ON true
             LEFT JOIN plan_versions draft ON draft.plan_id = p.id AND draft.state = 'draft'
             LEFT JOIN plan_versions live ON live.plan_id = p.id AND live.state = 'published'
            WHERE $1::uuid IS NULL OR p.id = $1
            ORDER BY p.reference"#,
        id
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let published = match (row.live_id, row.live_number, row.live_updated_at) {
                (Some(id), Some(number), Some(updated_at)) => Some(VersionSummary {
                    id,
                    number,
                    state: "published".to_owned(),
                    name: row.live_name.unwrap_or_default(),
                    billing: row.live_billing.unwrap_or_default(),
                    effective_from: row.live_effective_from,
                    retired_at: None,
                    archived_at: None,
                    updated_at,
                }),
                _ => None,
            };
            PlanRow {
                id: row.id,
                reference: row.reference,
                name: row.name,
                published,
                draft: row.draft,
                created_at: row.created_at,
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terms() -> Terms {
        Terms {
            name: "Growth".into(),
            billing: "monthly".into(),
            markets: vec!["GH".into()],
            prices: vec![Price {
                currency: "GHS".into(),
                base_amount: 25_000,
                fee_basis_points: 250,
                ticket_fee_amount: 0,
            }],
            ..Terms::default()
        }
    }

    #[test]
    fn references_have_their_form() {
        for reference in ["growth", "pro-2027", "ab"] {
            assert!(is_reference(reference), "{reference}");
        }
        for reference in [
            "",
            "a",
            "Growth",
            "2growth",
            "growth plan",
            "-growth",
            "ü-plan",
        ] {
            assert!(!is_reference(reference), "{reference}");
        }
        assert!(!is_reference(&"a".repeat(41)));
    }

    #[test]
    fn terms_are_ordered_and_without_repeats() {
        let mut problems = Problems::new();
        let mut given = terms();
        given.markets = vec![" NG".into(), "GH".into(), "NG".into(), String::new()];
        given.entitlements = vec![
            Entitlement {
                key: "design_studio".into(),
                included: true,
                quantity: None,
            },
            Entitlement {
                key: "active_events".into(),
                included: true,
                quantity: Some(5),
            },
        ];
        let saved = checked(given, &mut problems);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(saved.markets, ["GH", "NG"]);
        assert_eq!(saved.entitlements[0].key, "active_events");
    }

    #[test]
    fn terms_outside_their_bounds_are_refused() {
        let mut problems = Problems::new();
        let mut given = terms();
        given.name = " ".into();
        given.billing = "weekly".into();
        given.trial_days = 366;
        given.grace_days = -1;
        given.markets = vec!["XX".into()];
        given.prices.push(Price {
            currency: "GHS".into(),
            base_amount: -1,
            fee_basis_points: 10_001,
            ticket_fee_amount: 0,
        });
        given.prices.push(Price {
            currency: "ABC".into(),
            base_amount: 0,
            fee_basis_points: 0,
            ticket_fee_amount: MAX_MINOR_UNITS + 1,
        });
        given.entitlements = vec![
            Entitlement {
                key: "time_travel".into(),
                included: true,
                quantity: None,
            },
            Entitlement {
                key: "design_studio".into(),
                included: true,
                quantity: Some(3),
            },
            Entitlement {
                key: "active_events".into(),
                included: false,
                quantity: Some(3),
            },
            Entitlement {
                key: "scanner_agents".into(),
                included: true,
                quantity: Some(LARGEST_QUANTITY + 1),
            },
        ];
        checked(given, &mut problems);
        problems.sort_unstable();
        problems.dedup();
        assert_eq!(
            problems,
            [
                ("billing", "NOT_VALID"),
                ("entitlements", "OUT_OF_RANGE"),
                ("entitlements", "QUANTITY_NOT_ALLOWED"),
                ("entitlements", "UNKNOWN"),
                ("graceDays", "OUT_OF_RANGE"),
                ("markets", "UNKNOWN"),
                ("name", "REQUIRED"),
                ("prices", "FEE_OUT_OF_RANGE"),
                ("prices", "OUT_OF_RANGE"),
                ("prices", "REPEATED"),
                ("prices", "UNKNOWN_CURRENCY"),
                ("trialDays", "OUT_OF_RANGE"),
            ]
        );
    }

    #[test]
    fn what_may_be_published() {
        let enabled = vec!["GHS".to_owned()];
        assert!(publication_problems(&terms(), &enabled).is_empty());

        let mut nowhere = terms();
        nowhere.markets.clear();
        assert_eq!(
            publication_problems(&nowhere, &enabled),
            [("markets", "REQUIRED")]
        );

        let mut unpriced = terms();
        unpriced.prices.clear();
        assert_eq!(
            publication_problems(&unpriced, &enabled),
            [("prices", "REQUIRED")]
        );

        let mut free = terms();
        free.billing = "free".into();
        assert_eq!(
            publication_problems(&free, &enabled),
            [("prices", "FREE_HAS_PRICE")]
        );
        free.prices[0].base_amount = 0;
        assert!(publication_problems(&free, &enabled).is_empty());

        let mut contract = terms();
        contract.billing = "contract".into();
        assert_eq!(
            publication_problems(&contract, &enabled),
            [("prices", "CONTRACT_PRICED")]
        );
        contract.prices.clear();
        assert!(publication_problems(&contract, &enabled).is_empty());

        assert_eq!(
            publication_problems(&terms(), &[]),
            [("prices", "CURRENCY_DISABLED")]
        );
    }

    #[test]
    fn differences_name_only_what_changed() {
        let before = terms();
        let mut after = terms();
        after.trial_days = 14;
        let changes = differences(&before, &after);
        assert_eq!(changes, json!({ "trialDays": { "from": 0, "to": 14 } }));
        assert_eq!(differences(&before, &before), json!({}));
    }

    #[test]
    fn every_entitlement_key_has_the_stored_form() {
        for (key, _) in ENTITLEMENTS {
            assert!(
                key.chars().all(|c| c.is_ascii_lowercase() || c == '_') && key.len() <= 60,
                "{key}"
            );
        }
    }
}
