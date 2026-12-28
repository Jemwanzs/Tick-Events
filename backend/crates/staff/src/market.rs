//! Countries and markets, currencies and languages (P04-M4 part 1, D-294).
//!
//! Registers of the platform's own choices. Codes and decimal places are in code
//! ([`tickevents_core::country`], [`tickevents_core::money`]); the tables keep which of
//! them Tick'Events offers, and how each market is set. No market is open until staff
//! open it: a change that opens more waits for a second person, one that closes applies
//! at once. Until onboarding and events read them (P05, P06), markets limit nothing.

use serde_json::{Value, json};
use sqlx::PgConnection;
use tickevents_core::{country::is_country, id::UserId, money::Currency};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    Actor, Outcome, Permission, Record, Staff, StaffError,
    approval::{Kind, NewRequest},
    records, typed,
};

/// What history calls each register's entries.
const MARKET: &str = "market";
const CURRENCY: &str = "currency";
const LANGUAGE: &str = "language";

/// The states of a market (P005 §21), in their order of life.
pub const MARKET_STATES: [&str; 6] = [
    "planned",
    "internal_testing",
    "pilot",
    "active",
    "restricted",
    "suspended",
];

/// The country launch checklist of GLOBALIZATION, in its order.
pub const PREREQUISITES: [&str; 7] = [
    "legal_entity_and_tax",
    "payment_providers",
    "data_protection",
    "consumer_law",
    "messaging",
    "language",
    "support",
];

/// Writing directions, and the translation status staff record for a language.
pub const DIRECTIONS: [&str; 2] = ["ltr", "rtl"];
pub const TRANSLATIONS: [&str; 3] = ["planned", "translating", "reviewed"];
const STATUSES: [&str; 2] = ["enabled", "disabled"];

/// Time zones, languages and currencies one market may offer.
const MOST_IN_A_LIST: usize = 50;

/// Where a market may go from each state (D-294).
pub fn moves(from: &str) -> &'static [&'static str] {
    match from {
        "planned" => &["internal_testing"],
        "internal_testing" => &["planned", "pilot"],
        "pilot" => &["internal_testing", "active", "restricted", "suspended"],
        "active" => &["restricted", "suspended"],
        "restricted" => &["active", "suspended"],
        "suspended" => &["internal_testing", "restricted", "active"],
        _ => &[],
    }
}

/// How far a state lets the public in. Planned, internal testing and suspended let
/// nobody in; restricted lets them in within its switches.
fn openness(status: &str) -> u8 {
    match status {
        "restricted" => 1,
        "pilot" => 2,
        "active" => 3,
        _ => 0,
    }
}

/// A currency in the register.
#[derive(Debug, Clone)]
pub struct CurrencyRow {
    pub id: Uuid,
    pub code: String,
    /// From the ISO 4217 table in code.
    pub decimals: u8,
    pub status: String,
    pub version: i32,
    /// Markets that offer it.
    pub markets: i64,
    pub updated_at: OffsetDateTime,
}

/// A language in the register.
#[derive(Debug, Clone)]
pub struct LanguageRow {
    pub id: Uuid,
    pub tag: String,
    pub direction: String,
    pub translation: String,
    pub status: String,
    pub version: i32,
    pub markets: i64,
    pub updated_at: OffsetDateTime,
}

/// What a market lets people do, with its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketState {
    pub status: String,
    pub organizer_registration: bool,
    pub event_publishing: bool,
    pub paid_events: bool,
}

impl MarketState {
    fn to_json(&self) -> Value {
        json!({
            "status": self.status,
            "organizerRegistration": self.organizer_registration,
            "eventPublishing": self.event_publishing,
            "paidEvents": self.paid_events,
        })
    }

    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            status: value["status"].as_str()?.to_owned(),
            organizer_registration: value["organizerRegistration"].as_bool()?,
            event_publishing: value["eventPublishing"].as_bool()?,
            paid_events: value["paidEvents"].as_bool()?,
        })
    }

    /// Whether going from `self` to `next` lets more in: a state further open, or a
    /// switch turned on while the market is open (D-294).
    fn opens(&self, next: &Self) -> bool {
        let open = openness(&next.status);
        let switched_on = (!self.organizer_registration && next.organizer_registration)
            || (!self.event_publishing && next.event_publishing)
            || (!self.paid_events && next.paid_events);
        open > openness(&self.status) || (open > 0 && switched_on)
    }
}

/// A market's settings that are not its state.
#[derive(Debug, Clone, Default)]
pub struct MarketDetails {
    pub default_currency: String,
    pub currencies: Vec<String>,
    pub default_language: String,
    pub languages: Vec<String>,
    pub default_timezone: String,
    pub timezones: Vec<String>,
    pub calling_code: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MarketRow {
    pub id: Uuid,
    pub country: String,
    pub state: MarketState,
    pub details: MarketDetails,
    pub version: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// One item of the launch checklist. Not met until someone marks it.
#[derive(Debug, Clone)]
pub struct Prerequisite {
    pub item: &'static str,
    pub met: bool,
    pub note: Option<String>,
    pub updated_at: Option<OffsetDateTime>,
}

#[derive(Debug, Clone)]
pub struct MarketProfile {
    pub market: MarketRow,
    pub prerequisites: Vec<Prerequisite>,
    /// A request about the market that waits for a decision or to be carried out.
    pub request_id: Option<Uuid>,
}

type Problems = Vec<(&'static str, &'static str)>;

/// Codes typed by staff, trimmed, in capitals or as BCP 47 writes them, without repeats.
fn listed(values: &[String], field: &'static str, problems: &mut Problems) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for value in values {
        let value = value.trim().to_owned();
        if !value.is_empty() && !seen.contains(&value) {
            seen.push(value);
        }
    }
    if seen.is_empty() {
        problems.push((field, "REQUIRED"));
    } else if seen.len() > MOST_IN_A_LIST {
        problems.push((field, "TOO_MANY"));
    }
    seen
}

/// Answers with every problem at once, so that a form can show them together.
fn problems_or<T>(problems: Problems, value: T) -> Result<T, StaffError> {
    if problems.is_empty() {
        Ok(value)
    } else {
        Err(StaffError::Invalid(problems))
    }
}

impl Staff {
    /// The currency register, with the decimal places of each.
    pub async fn currencies(&self, user: UserId) -> Result<Vec<CurrencyRow>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::MarketsManage)).await?;
        let rows = sqlx::query!(
            r#"SELECT c.id, c.code, c.status, c.version, c.updated_at,
                      (SELECT count(*) FROM market_currencies m WHERE m.currency = c.code)
                          AS "markets!"
                 FROM currencies c ORDER BY c.code"#
        )
        .fetch_all(tx.connection())
        .await?;
        tx.commit().await?;
        Ok(rows
            .into_iter()
            .map(|row| CurrencyRow {
                decimals: Currency::from_code(&row.code).map_or(0, Currency::decimals),
                id: row.id,
                code: row.code,
                status: row.status,
                version: row.version,
                markets: row.markets,
                updated_at: row.updated_at,
            })
            .collect())
    }

    /// Adds a currency of the ISO 4217 table to the register, enabled.
    pub async fn add_currency(
        &self,
        actor: Actor,
        code: Option<&str>,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::MarketsManage))
            .await?;
        actor.must_be_confirmed()?;
        let code = code.map(str::trim).unwrap_or_default();
        let mut problems = Problems::new();
        if code.is_empty() {
            problems.push(("code", "REQUIRED"));
        } else if Currency::from_code(code).is_err() {
            problems.push(("code", "UNKNOWN"));
        }
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM currencies WHERE code = $1) AS "exists!""#,
            code
        )
        .fetch_one(tx.connection())
        .await?;
        if exists {
            return Err(StaffError::Invalid(vec![("code", "ALREADY_EXISTS")]));
        }
        let id = self.ids.next_id();
        let now = self.clock.now();
        sqlx::query!(
            "INSERT INTO currencies (id, code, created_by, created_at, updated_by, updated_at)
             VALUES ($1, $2, $3, $4, $3, $4)",
            id,
            code,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        let event = crate::Event {
            action: "currency.added",
            target_kind: CURRENCY,
            target_id: id,
            reason: Some(reason),
            changes: json!({ "code": code }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Enables or disables a currency. One that a market offers stays enabled.
    pub async fn change_currency(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        status: Option<&str>,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::MarketsManage))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let status = choice(&mut problems, "status", status, &STATUSES);
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let current = sqlx::query!(
            r#"SELECT code, status, version,
                      EXISTS (SELECT 1 FROM market_currencies m WHERE m.currency = c.code)
                          AS "used!"
                 FROM currencies c WHERE id = $1 FOR UPDATE"#,
            id
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(StaffError::NotFound)?;
        if current.version != version {
            return Err(StaffError::Stale);
        }
        if current.status == status {
            return Err(StaffError::Invalid(vec![("status", "UNCHANGED")]));
        }
        if status == "disabled" && current.used {
            return Err(StaffError::InUse);
        }
        sqlx::query!(
            "UPDATE currencies SET status = $2, version = version + 1, updated_by = $3,
                    updated_at = $4
              WHERE id = $1",
            id,
            status,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let event = crate::Event {
            action: "currency.changed",
            target_kind: CURRENCY,
            target_id: id,
            reason: Some(reason),
            changes: json!({ "code": current.code, "status": { "from": current.status, "to": status } }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn currency_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        self.history(user, CURRENCY, id, before).await
    }

    /// The language register.
    pub async fn languages(&self, user: UserId) -> Result<Vec<LanguageRow>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::MarketsManage)).await?;
        let rows = sqlx::query_as!(
            LanguageRow,
            r#"SELECT l.id, l.tag, l.direction, l.translation, l.status, l.version, l.updated_at,
                      (SELECT count(*) FROM market_languages m WHERE m.tag = l.tag) AS "markets!"
                 FROM languages l ORDER BY l.tag"#
        )
        .fetch_all(tx.connection())
        .await?;
        tx.commit().await?;
        Ok(rows)
    }

    /// Adds a language, enabled, with its direction and translation status.
    pub async fn add_language(
        &self,
        actor: Actor,
        tag: Option<&str>,
        direction: Option<&str>,
        translation: Option<&str>,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::MarketsManage))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let tag = tag.map(str::trim).unwrap_or_default();
        if tag.is_empty() {
            problems.push(("tag", "REQUIRED"));
        } else if !is_language_tag(tag) {
            problems.push(("tag", "NOT_VALID"));
        }
        let direction = choice(&mut problems, "direction", direction, &DIRECTIONS);
        let translation = choice(&mut problems, "translation", translation, &TRANSLATIONS);
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM languages WHERE tag = $1) AS "exists!""#,
            tag
        )
        .fetch_one(tx.connection())
        .await?;
        if exists {
            return Err(StaffError::Invalid(vec![("tag", "ALREADY_EXISTS")]));
        }
        let id = self.ids.next_id();
        let now = self.clock.now();
        sqlx::query!(
            "INSERT INTO languages
                 (id, tag, direction, translation, created_by, created_at, updated_by, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $5, $6)",
            id,
            tag,
            direction,
            translation,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        let event = crate::Event {
            action: "language.added",
            target_kind: LANGUAGE,
            target_id: id,
            reason: Some(reason),
            changes: json!({ "tag": tag, "direction": direction, "translation": translation }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Changes a language's direction, translation status or status. One that a market
    /// offers stays enabled.
    #[allow(clippy::too_many_arguments)]
    pub async fn change_language(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        direction: Option<&str>,
        translation: Option<&str>,
        status: Option<&str>,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::MarketsManage))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let direction = choice(&mut problems, "direction", direction, &DIRECTIONS);
        let translation = choice(&mut problems, "translation", translation, &TRANSLATIONS);
        let status = choice(&mut problems, "status", status, &STATUSES);
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let current = sqlx::query!(
            r#"SELECT tag, direction, translation, status, version,
                      EXISTS (SELECT 1 FROM market_languages m WHERE m.tag = l.tag) AS "used!"
                 FROM languages l WHERE id = $1 FOR UPDATE"#,
            id
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(StaffError::NotFound)?;
        if current.version != version {
            return Err(StaffError::Stale);
        }
        let before = (
            current.direction.as_str(),
            current.translation.as_str(),
            current.status.as_str(),
        );
        if before == (direction, translation, status) {
            return Err(StaffError::Invalid(vec![("status", "UNCHANGED")]));
        }
        if status == "disabled" && current.status != "disabled" && current.used {
            return Err(StaffError::InUse);
        }
        sqlx::query!(
            "UPDATE languages SET direction = $2, translation = $3, status = $4,
                    version = version + 1, updated_by = $5, updated_at = $6
              WHERE id = $1",
            id,
            direction,
            translation,
            status,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let mut changes = json!({ "tag": current.tag });
        for (key, from, to) in [
            ("direction", before.0, direction),
            ("translation", before.1, translation),
            ("status", before.2, status),
        ] {
            if from != to {
                changes[key] = json!({ "from": from, "to": to });
            }
        }
        let event = crate::Event {
            action: "language.changed",
            target_kind: LANGUAGE,
            target_id: id,
            reason: Some(reason),
            changes,
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn language_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        self.history(user, LANGUAGE, id, before).await
    }

    /// Every market, by country code.
    pub async fn markets(&self, user: UserId) -> Result<Vec<MarketRow>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::MarketsManage)).await?;
        let rows = market_rows(tx.connection(), None).await?;
        tx.commit().await?;
        Ok(rows)
    }

    /// One market, its launch checklist, and any open request about it.
    pub async fn market(&self, user: UserId, id: Uuid) -> Result<MarketProfile, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::MarketsManage)).await?;
        let market = market_rows(tx.connection(), Some(id))
            .await?
            .pop()
            .ok_or(StaffError::NotFound)?;
        let marked = sqlx::query!(
            "SELECT item, met, note, updated_at FROM market_prerequisites WHERE market_id = $1",
            id
        )
        .fetch_all(tx.connection())
        .await?;
        let prerequisites = PREREQUISITES
            .into_iter()
            .map(|item| {
                let row = marked.iter().find(|row| row.item == item);
                Prerequisite {
                    item,
                    met: row.is_some_and(|row| row.met),
                    note: row.and_then(|row| row.note.clone()),
                    updated_at: row.map(|row| row.updated_at),
                }
            })
            .collect();
        let request_id = sqlx::query_scalar!(
            "SELECT id FROM approval_requests
              WHERE target_kind = $1 AND target_id = $2
                AND status IN ('pending', 'returned', 'approved')",
            MARKET,
            id
        )
        .fetch_optional(tx.connection())
        .await?;
        tx.commit().await?;
        Ok(MarketProfile {
            market,
            prerequisites,
            request_id,
        })
    }

    pub async fn market_history(
        &self,
        user: UserId,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        self.history(user, MARKET, id, before).await
    }

    /// Adds a market for a country: planned, with every switch off (D-294).
    pub async fn create_market(
        &self,
        actor: Actor,
        country: Option<&str>,
        details: MarketDetails,
        reason: Option<&str>,
    ) -> Result<Uuid, StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::MarketsManage))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let country = country.map(str::trim).unwrap_or_default();
        if country.is_empty() {
            problems.push(("country", "REQUIRED"));
        } else if !is_country(country) {
            problems.push(("country", "UNKNOWN"));
        }
        let reason = reason_or(&mut problems, reason);
        let details = checked(tx.connection(), details, &mut problems).await?;
        problems_or(problems, ())?;
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM markets WHERE country = $1) AS "exists!""#,
            country
        )
        .fetch_one(tx.connection())
        .await?;
        if exists {
            return Err(StaffError::Invalid(vec![("country", "ALREADY_EXISTS")]));
        }
        let id = self.ids.next_id();
        let now = self.clock.now();
        sqlx::query!(
            "INSERT INTO markets
                 (id, country, default_currency, default_language, default_timezone, calling_code,
                  note, created_by, created_at, updated_by, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $8, $9)",
            id,
            country,
            details.default_currency,
            details.default_language,
            details.default_timezone,
            details.calling_code,
            details.note,
            actor.user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        write_lists(tx.connection(), id, &details).await?;
        let event = crate::Event {
            action: "market.created",
            target_kind: MARKET,
            target_id: id,
            reason: Some(reason),
            changes: json!({ "country": country, "details": details_json(&details) }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Changes a market's details at once, in any state, with a reason.
    pub async fn change_market(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        details: MarketDetails,
        reason: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::MarketsManage))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        let reason = reason_or(&mut problems, reason);
        let details = checked(tx.connection(), details, &mut problems).await?;
        problems_or(problems, ())?;
        let current = hold(tx.connection(), id).await?;
        if current.version != version {
            return Err(StaffError::Stale);
        }
        let before = details_json(&current.details);
        let after = details_json(&details);
        if before == after {
            return Err(StaffError::Invalid(vec![("details", "UNCHANGED")]));
        }
        sqlx::query!("DELETE FROM market_currencies WHERE market_id = $1", id)
            .execute(tx.connection())
            .await?;
        sqlx::query!("DELETE FROM market_languages WHERE market_id = $1", id)
            .execute(tx.connection())
            .await?;
        sqlx::query!("DELETE FROM market_timezones WHERE market_id = $1", id)
            .execute(tx.connection())
            .await?;
        write_lists(tx.connection(), id, &details).await?;
        sqlx::query!(
            "UPDATE markets
                SET default_currency = $2, default_language = $3, default_timezone = $4,
                    calling_code = $5, note = $6, version = version + 1, updated_by = $7,
                    updated_at = $8
              WHERE id = $1",
            id,
            details.default_currency,
            details.default_language,
            details.default_timezone,
            details.calling_code,
            details.note,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let mut changes = json!({ "country": current.country });
        for (key, value) in after.as_object().into_iter().flatten() {
            if before[key] != *value {
                changes[key] = json!({ "from": before[key], "to": value });
            }
        }
        let event = crate::Event {
            action: "market.changed",
            target_kind: MARKET,
            target_id: id,
            reason: Some(reason),
            changes,
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Moves a market and sets its switches. A change that opens more becomes a request
    /// for a second person; one that closes applies at once (D-294).
    pub async fn set_market_state(
        &self,
        actor: Actor,
        id: Uuid,
        version: i32,
        next: MarketState,
        reason: Option<&str>,
    ) -> Result<Outcome, StaffError> {
        let (mut tx, access) = self
            .open(actor.user, Some(Permission::MarketsManage))
            .await?;
        actor.must_be_confirmed()?;
        let mut problems = Problems::new();
        if !MARKET_STATES.contains(&next.status.as_str()) {
            problems.push(("status", "NOT_VALID"));
        }
        if next.paid_events && !next.event_publishing {
            problems.push(("paidEvents", "NEEDS_PUBLISHING"));
        }
        let reason = reason_or(&mut problems, reason);
        problems_or(problems, ())?;
        let current = hold(tx.connection(), id).await?;
        if current.version != version {
            return Err(StaffError::Stale);
        }
        if current.state == next {
            return Err(StaffError::Invalid(vec![("status", "UNCHANGED")]));
        }
        if next.status != current.state.status
            && !moves(&current.state.status).contains(&next.status.as_str())
        {
            return Err(StaffError::Invalid(vec![("status", "NOT_ALLOWED_MOVE")]));
        }
        let outcome = if current.state.opens(&next) {
            if !access.permissions.contains(&Permission::MarketsActivate) {
                return Err(StaffError::NotAllowed);
            }
            let outstanding: Vec<&str> = self.market_outstanding(tx.connection(), id).await?;
            let request = NewRequest {
                kind: Kind::MarketOpen,
                target_kind: MARKET,
                target_id: id,
                change: json!({
                    "country": current.country,
                    "from": current.state.to_json(),
                    "to": next.to_json(),
                    "outstanding": outstanding,
                }),
                reason,
            };
            Outcome::Requested(self.ask(&mut tx, actor, request).await?)
        } else {
            self.apply_state(tx.connection(), actor, &current, &next, reason, None)
                .await?;
            Outcome::Done
        };
        tx.commit().await?;
        Ok(outcome)
    }

    /// Carries out an approved opening. False when the market is no longer as the
    /// request found it.
    pub(crate) async fn carry_out_market_open(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        approval: Uuid,
        id: Uuid,
        change: &Value,
        reason: &str,
    ) -> Result<bool, StaffError> {
        let (Some(from), Some(to)) = (
            MarketState::from_json(&change["from"]),
            MarketState::from_json(&change["to"]),
        ) else {
            return Ok(false);
        };
        let current = match hold(connection, id).await {
            Ok(current) => current,
            Err(StaffError::NotFound) => return Ok(false),
            Err(error) => return Err(error),
        };
        if current.state != from || !moves_or_stays(&from.status, &to.status) {
            return Ok(false);
        }
        self.apply_state(connection, actor, &current, &to, reason, Some(approval))
            .await?;
        Ok(true)
    }

    /// Marks one item of the launch checklist as met or not, with a note.
    pub async fn set_market_prerequisite(
        &self,
        actor: Actor,
        id: Uuid,
        item: &str,
        met: bool,
        note: Option<&str>,
    ) -> Result<(), StaffError> {
        let (mut tx, _) = self
            .open(actor.user, Some(Permission::MarketsManage))
            .await?;
        let Some(item) = PREREQUISITES.into_iter().find(|known| *known == item) else {
            return Err(StaffError::NotFound);
        };
        let note = typed("note", note, false)?;
        let current = hold(tx.connection(), id).await?;
        let before = sqlx::query!(
            "SELECT met, note FROM market_prerequisites WHERE market_id = $1 AND item = $2",
            id,
            item
        )
        .fetch_optional(tx.connection())
        .await?;
        let was_met = before.as_ref().is_some_and(|row| row.met);
        let was_note = before.as_ref().and_then(|row| row.note.as_deref());
        if was_met == met && was_note == note {
            return Err(StaffError::Invalid(vec![("met", "UNCHANGED")]));
        }
        sqlx::query!(
            "INSERT INTO market_prerequisites (market_id, item, met, note, updated_by, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (market_id, item)
             DO UPDATE SET met = $3, note = $4, updated_by = $5, updated_at = $6",
            id,
            item,
            met,
            note,
            actor.user.0,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let event = crate::Event {
            action: "market.prerequisite_changed",
            target_kind: MARKET,
            target_id: id,
            reason: note,
            changes: json!({ "country": current.country, "item": item, "met": { "from": was_met, "to": met } }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Items of the launch checklist that are not met yet, in its order.
    async fn market_outstanding(
        &self,
        connection: &mut PgConnection,
        id: Uuid,
    ) -> Result<Vec<&'static str>, sqlx::Error> {
        let met = sqlx::query_scalar!(
            "SELECT item FROM market_prerequisites WHERE market_id = $1 AND met",
            id
        )
        .fetch_all(connection)
        .await?;
        Ok(PREREQUISITES
            .into_iter()
            .filter(|item| !met.iter().any(|done| done == item))
            .collect())
    }

    async fn apply_state(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        current: &MarketRow,
        next: &MarketState,
        reason: &str,
        approval: Option<Uuid>,
    ) -> Result<(), StaffError> {
        sqlx::query!(
            "UPDATE markets
                SET status = $2, organizer_registration = $3, event_publishing = $4,
                    paid_events = $5, version = version + 1, updated_by = $6, updated_at = $7
              WHERE id = $1",
            current.id,
            next.status,
            next.organizer_registration,
            next.event_publishing,
            next.paid_events,
            actor.user.0,
            self.clock.now(),
        )
        .execute(&mut *connection)
        .await?;
        let event = crate::Event {
            action: "market.state_changed",
            target_kind: MARKET,
            target_id: current.id,
            reason: Some(reason),
            changes: json!({
                "country": current.country,
                "from": current.state.to_json(),
                "to": next.to_json(),
                "approval": approval,
            }),
        };
        self.record(connection, actor, event).await?;
        Ok(())
    }

    async fn history(
        &self,
        user: UserId,
        kind: &str,
        id: Uuid,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::MarketsManage)).await?;
        let exists = match kind {
            MARKET => {
                sqlx::query_scalar!(
                    r#"SELECT EXISTS (SELECT 1 FROM markets WHERE id = $1) AS "exists!""#,
                    id
                )
                .fetch_one(tx.connection())
                .await?
            }
            CURRENCY => {
                sqlx::query_scalar!(
                    r#"SELECT EXISTS (SELECT 1 FROM currencies WHERE id = $1) AS "exists!""#,
                    id
                )
                .fetch_one(tx.connection())
                .await?
            }
            _ => {
                sqlx::query_scalar!(
                    r#"SELECT EXISTS (SELECT 1 FROM languages WHERE id = $1) AS "exists!""#,
                    id
                )
                .fetch_one(tx.connection())
                .await?
            }
        };
        if !exists {
            return Err(StaffError::NotFound);
        }
        let found = records(tx.connection(), Some((kind, id)), before).await?;
        tx.commit().await?;
        Ok(found)
    }
}

/// A move the rules allow, or staying in the same state with other switches.
fn moves_or_stays(from: &str, to: &str) -> bool {
    from == to || moves(from).contains(&to)
}

/// The required reason, or the problem with it.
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

/// One of the allowed values, or the problem with it.
fn choice(
    problems: &mut Problems,
    field: &'static str,
    value: Option<&str>,
    allowed: &[&'static str],
) -> &'static str {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => {
            problems.push((field, "REQUIRED"));
            ""
        }
        Some(value) => allowed
            .iter()
            .copied()
            .find(|known| *known == value)
            .unwrap_or_else(|| {
                problems.push((field, "NOT_VALID"));
                ""
            }),
    }
}

/// A BCP 47 tag of the forms the register accepts: a language, then an optional
/// script and region, such as `sw`, `zh-Hant` or `pt-BR`.
pub fn is_language_tag(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let Some(language) = parts.next() else {
        return false;
    };
    if !(2..=3).contains(&language.len()) || !language.bytes().all(|b| b.is_ascii_lowercase()) {
        return false;
    }
    let mut rest: Vec<&str> = parts.collect();
    if let Some(script) = rest.first().copied() {
        let mut letters = script.chars();
        let script_like = script.len() == 4
            && letters.next().is_some_and(|c| c.is_ascii_uppercase())
            && letters.all(|c| c.is_ascii_lowercase());
        if script_like {
            rest.remove(0);
        }
    }
    match rest.as_slice() {
        [] => true,
        [region] => {
            (region.len() == 2 && region.bytes().all(|b| b.is_ascii_uppercase()))
                || (region.len() == 3 && region.bytes().all(|b| b.is_ascii_digit()))
        }
        _ => false,
    }
}

/// A telephone country code: a plus and one to four digits, not starting with zero.
fn is_calling_code(code: &str) -> bool {
    let Some(digits) = code.strip_prefix('+') else {
        return false;
    };
    (1..=4).contains(&digits.len())
        && digits.bytes().all(|b| b.is_ascii_digit())
        && !digits.starts_with('0')
}

/// The details as they will be saved, or the problems with them, which are added to
/// `problems`. Currencies and languages must be enabled in their registers; time zones
/// must be names the database knows.
async fn checked(
    connection: &mut PgConnection,
    details: MarketDetails,
    problems: &mut Problems,
) -> Result<MarketDetails, sqlx::Error> {
    let currencies = listed(&details.currencies, "currencies", problems);
    let languages = listed(&details.languages, "languages", problems);
    let timezones = listed(&details.timezones, "timezones", problems);
    let enabled_currencies = sqlx::query_scalar!(
        "SELECT code FROM currencies WHERE status = 'enabled' AND code = ANY ($1)",
        &currencies
    )
    .fetch_all(&mut *connection)
    .await?;
    if currencies
        .iter()
        .any(|code| !enabled_currencies.contains(code))
    {
        problems.push(("currencies", "NOT_OFFERED"));
    }
    let enabled_languages = sqlx::query_scalar!(
        "SELECT tag FROM languages WHERE status = 'enabled' AND tag = ANY ($1)",
        &languages
    )
    .fetch_all(&mut *connection)
    .await?;
    if languages.iter().any(|tag| !enabled_languages.contains(tag)) {
        problems.push(("languages", "NOT_OFFERED"));
    }
    let known_zones = sqlx::query_scalar!(
        r#"SELECT zone AS "zone!" FROM unnest($1::text[]) AS zone WHERE is_time_zone(zone)"#,
        &timezones
    )
    .fetch_all(&mut *connection)
    .await?;
    if timezones.iter().any(|zone| !known_zones.contains(zone)) {
        problems.push(("timezones", "UNKNOWN"));
    }
    let default_currency = details.default_currency.trim().to_owned();
    let default_language = details.default_language.trim().to_owned();
    let default_timezone = details.default_timezone.trim().to_owned();
    for (field, value, list) in [
        ("defaultCurrency", &default_currency, &currencies),
        ("defaultLanguage", &default_language, &languages),
        ("defaultTimezone", &default_timezone, &timezones),
    ] {
        if value.is_empty() {
            problems.push((field, "REQUIRED"));
        } else if !list.contains(value) {
            problems.push((field, "NOT_LISTED"));
        }
    }
    let calling_code = details.calling_code.trim().to_owned();
    if calling_code.is_empty() {
        problems.push(("callingCode", "REQUIRED"));
    } else if !is_calling_code(&calling_code) {
        problems.push(("callingCode", "NOT_VALID"));
    }
    let note = match typed("note", details.note.as_deref(), false) {
        Ok(note) => note.map(str::to_owned),
        Err(StaffError::Invalid(mut more)) => {
            problems.append(&mut more);
            None
        }
        Err(_) => None,
    };
    let sorted = |mut list: Vec<String>| {
        list.sort();
        list
    };
    Ok(MarketDetails {
        currencies: sorted(currencies),
        languages: sorted(languages),
        timezones: sorted(timezones),
        default_currency,
        default_language,
        default_timezone,
        calling_code,
        note,
    })
}

fn details_json(details: &MarketDetails) -> Value {
    json!({
        "defaultCurrency": details.default_currency,
        "currencies": details.currencies,
        "defaultLanguage": details.default_language,
        "languages": details.languages,
        "defaultTimezone": details.default_timezone,
        "timezones": details.timezones,
        "callingCode": details.calling_code,
        "note": details.note,
    })
}

async fn write_lists(
    connection: &mut PgConnection,
    id: Uuid,
    details: &MarketDetails,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO market_currencies (market_id, currency) SELECT $1, unnest($2::text[])",
        id,
        &details.currencies
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query!(
        "INSERT INTO market_languages (market_id, tag) SELECT $1, unnest($2::text[])",
        id,
        &details.languages
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query!(
        "INSERT INTO market_timezones (market_id, zone) SELECT $1, unnest($2::text[])",
        id,
        &details.timezones
    )
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// The market, locked until the transaction ends.
async fn hold(connection: &mut PgConnection, id: Uuid) -> Result<MarketRow, StaffError> {
    let locked = sqlx::query_scalar!("SELECT id FROM markets WHERE id = $1 FOR UPDATE", id)
        .fetch_optional(&mut *connection)
        .await?;
    if locked.is_none() {
        return Err(StaffError::NotFound);
    }
    market_rows(connection, Some(id))
        .await?
        .pop()
        .ok_or(StaffError::NotFound)
}

async fn market_rows(
    connection: &mut PgConnection,
    id: Option<Uuid>,
) -> Result<Vec<MarketRow>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT m.id, m.country, m.status, m.default_currency, m.default_language,
                  m.default_timezone, m.calling_code, m.organizer_registration,
                  m.event_publishing, m.paid_events, m.note, m.version, m.created_at,
                  m.updated_at,
                  ARRAY(SELECT currency FROM market_currencies c WHERE c.market_id = m.id
                         ORDER BY currency) AS "currencies!",
                  ARRAY(SELECT tag FROM market_languages l WHERE l.market_id = m.id
                         ORDER BY tag) AS "languages!",
                  ARRAY(SELECT zone FROM market_timezones z WHERE z.market_id = m.id
                         ORDER BY zone) AS "timezones!"
             FROM markets m
            WHERE $1::uuid IS NULL OR m.id = $1
            ORDER BY m.country"#,
        id
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| MarketRow {
            id: row.id,
            country: row.country,
            state: MarketState {
                status: row.status,
                organizer_registration: row.organizer_registration,
                event_publishing: row.event_publishing,
                paid_events: row.paid_events,
            },
            details: MarketDetails {
                default_currency: row.default_currency,
                currencies: row.currencies,
                default_language: row.default_language,
                languages: row.languages,
                default_timezone: row.default_timezone,
                timezones: row.timezones,
                calling_code: row.calling_code,
                note: row.note,
            },
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(status: &str, registration: bool, publishing: bool, paid: bool) -> MarketState {
        MarketState {
            status: status.to_owned(),
            organizer_registration: registration,
            event_publishing: publishing,
            paid_events: paid,
        }
    }

    #[test]
    fn opening_further_needs_a_second_person_and_closing_does_not() {
        let opens = |from: MarketState, to: MarketState| from.opens(&to);
        // Further along: internal testing, restricted, pilot, active.
        assert!(opens(
            state("internal_testing", true, true, false),
            state("pilot", true, true, false)
        ));
        assert!(opens(
            state("pilot", true, true, false),
            state("active", true, true, false)
        ));
        assert!(opens(
            state("restricted", true, false, false),
            state("active", true, false, false)
        ));
        assert!(opens(
            state("suspended", true, false, false),
            state("restricted", true, false, false)
        ));
        // A switch on while open.
        assert!(opens(
            state("active", true, false, false),
            state("active", true, true, false)
        ));
        // Back, or a switch off, or presetting a market nobody can reach.
        assert!(!opens(
            state("active", true, true, true),
            state("restricted", true, true, true)
        ));
        assert!(!opens(
            state("active", true, true, true),
            state("active", true, true, false)
        ));
        assert!(!opens(
            state("pilot", true, true, false),
            state("suspended", true, true, false)
        ));
        assert!(!opens(
            state("planned", false, false, false),
            state("internal_testing", true, true, true)
        ));
        assert!(!opens(
            state("suspended", true, true, true),
            state("internal_testing", true, true, true)
        ));
    }

    #[test]
    fn only_the_approved_moves_exist() {
        for from in MARKET_STATES {
            for to in moves(from) {
                assert!(MARKET_STATES.contains(to), "{from} to {to}");
                assert_ne!(from, *to);
            }
        }
        assert!(!moves("planned").contains(&"active"));
        assert!(!moves("planned").contains(&"pilot"));
        assert!(!moves("internal_testing").contains(&"active"));
        assert!(moves("other").is_empty());
    }

    #[test]
    fn tags_and_calling_codes_have_their_forms() {
        for tag in [
            "en",
            "sw",
            "fil",
            "pt-BR",
            "zh-Hant",
            "zh-Hant-TW",
            "es-419",
        ] {
            assert!(is_language_tag(tag), "{tag}");
        }
        for tag in [
            "", "EN", "e", "english", "pt-br", "pt_BR", "en-US-x", "zh-hant", "en-",
        ] {
            assert!(!is_language_tag(tag), "{tag}");
        }
        for code in ["+1", "+44", "+256", "+1684"] {
            assert!(is_calling_code(code), "{code}");
        }
        for code in ["", "44", "+", "+0", "+12345", "+4a", "++44"] {
            assert!(!is_calling_code(code), "{code}");
        }
    }
}
