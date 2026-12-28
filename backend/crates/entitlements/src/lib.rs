//! What a workspace's plan includes: the one place every module asks (P005 §16, D-150
//! check 5, D-305).
//!
//! A module that offers something a plan may include asks [`Entitlements::of_workspace`]
//! inside the workspace's own transaction, then [`Entitlements::has`] for a switch or
//! [`Entitlements::may_add`] for a limit. It never reads plans or subscriptions itself,
//! and the browser never decides: the answer is the backend's. This is one of the six
//! checks of D-150, after the workspace's state, the market and the feature flag, and
//! before the person's permission; it grants nothing those refuse.
//!
//! The answer comes from the subscription in force at the moment asked, through the
//! database function `workspace_entitlements`, which answers a workspace for itself and
//! staff for any. Without a subscription in force nothing is limited (D-305), so that
//! no organizer loses anything before plans are offered and charged (P005 §18).

use sqlx::PgConnection;
use tickevents_core::id::TenantId;
use time::OffsetDateTime;
use uuid::Uuid;

/// Whether an entitlement counts something or switches something on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Limit,
    Switch,
}

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Limit => "limit",
            Self::Switch => "switch",
        }
    }
}

/// Something a plan allows a number of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    ActiveEvents,
    OrganizerUsers,
    ScannerAgents,
}

impl Limit {
    pub const ALL: [Self; 3] = [
        Self::ActiveEvents,
        Self::OrganizerUsers,
        Self::ScannerAgents,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::ActiveEvents => "active_events",
            Self::OrganizerUsers => "organizer_users",
            Self::ScannerAgents => "scanner_agents",
        }
    }
}

/// Something a plan includes or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switch {
    AdvancedRegistrationForms,
    CustomTicketDesigns,
    DesignStudio,
    AdvancedAnalytics,
    CustomDomains,
    WhiteLabelBranding,
    ApiAccess,
    PremiumSupport,
    AdvancedCommunications,
    SponsorManagement,
    MultiEventManagement,
}

impl Switch {
    pub const ALL: [Self; 11] = [
        Self::AdvancedRegistrationForms,
        Self::CustomTicketDesigns,
        Self::DesignStudio,
        Self::AdvancedAnalytics,
        Self::CustomDomains,
        Self::WhiteLabelBranding,
        Self::ApiAccess,
        Self::PremiumSupport,
        Self::AdvancedCommunications,
        Self::SponsorManagement,
        Self::MultiEventManagement,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::AdvancedRegistrationForms => "advanced_registration_forms",
            Self::CustomTicketDesigns => "custom_ticket_designs",
            Self::DesignStudio => "design_studio",
            Self::AdvancedAnalytics => "advanced_analytics",
            Self::CustomDomains => "custom_domains",
            Self::WhiteLabelBranding => "white_label_branding",
            Self::ApiAccess => "api_access",
            Self::PremiumSupport => "premium_support",
            Self::AdvancedCommunications => "advanced_communications",
            Self::SponsorManagement => "sponsor_management",
            Self::MultiEventManagement => "multi_event_management",
        }
    }
}

/// Every key a plan version may list, in the order of P005 §16: the limits, then the
/// switches. The features they name are built in their own phases.
pub fn catalogue() -> impl Iterator<Item = (&'static str, Kind)> {
    Limit::ALL
        .into_iter()
        .map(|limit| (limit.key(), Kind::Limit))
        .chain(
            Switch::ALL
                .into_iter()
                .map(|switch| (switch.key(), Kind::Switch)),
        )
}

/// Whether a key is one plans may list, and of which kind.
pub fn kind_of(key: &str) -> Option<Kind> {
    catalogue()
        .find(|(known, _)| *known == key)
        .map(|(_, kind)| kind)
}

/// The subscription an answer comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subscription {
    pub id: Uuid,
    pub plan_version_id: Uuid,
    pub reference: String,
    pub version: i32,
    pub plan_name: String,
    pub status: String,
    pub starts_at: OffsetDateTime,
    pub trial_ends_at: Option<OffsetDateTime>,
    pub ends_at: Option<OffsetDateTime>,
}

impl Subscription {
    /// A trial whose end has passed without anyone deciding what follows. It stays in
    /// force: nothing ends by itself before billing exists (D-305).
    pub fn trial_ended(&self, at: OffsetDateTime) -> bool {
        self.status == "trial" && self.trial_ends_at.is_some_and(|end| end <= at)
    }
}

/// How much of a limit a workspace has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Allowance {
    Unlimited,
    UpTo(i32),
    /// The plan does not include it at all.
    None,
}

/// The answer to one question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allowed,
    NotIncluded,
    /// Adding one more would pass the plan's limit.
    LimitReached {
        limit: i32,
    },
}

impl Decision {
    pub fn is_allowed(self) -> bool {
        self == Self::Allowed
    }

    /// What a refusal records as its reason (D-150).
    pub fn reason(self) -> Option<&'static str> {
        match self {
            Self::Allowed => None,
            Self::NotIncluded => Some("entitlement.not_included"),
            Self::LimitReached { .. } => Some("entitlement.limit_reached"),
        }
    }
}

/// What a workspace's plan includes at one moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entitlements {
    /// None when no subscription is in force: then nothing is limited.
    subscription: Option<Subscription>,
    /// Each key the version includes, with its quantity: none means no limit.
    included: Vec<(String, Option<i32>)>,
}

impl Entitlements {
    /// Nothing assigned: nothing is limited (D-305).
    pub fn without_plan() -> Self {
        Self {
            subscription: None,
            included: Vec::new(),
        }
    }

    /// The terms of a subscription. Keys left out, not included or unknown include
    /// nothing.
    pub fn from_terms(
        subscription: Subscription,
        entitlements: impl IntoIterator<Item = (String, bool, Option<i32>)>,
    ) -> Self {
        let included = entitlements
            .into_iter()
            .filter(|(key, included, _)| *included && kind_of(key).is_some())
            .map(|(key, _, quantity)| (key, quantity))
            .collect();
        Self {
            subscription: Some(subscription),
            included,
        }
    }

    /// Reads what the workspace's plan includes at `at`. In a workspace transaction it
    /// answers for that workspace only, and in a staff transaction for any; anywhere
    /// else the database answers as if no plan were assigned, so call it only there.
    pub async fn of_workspace(
        connection: &mut PgConnection,
        tenant: TenantId,
        at: OffsetDateTime,
    ) -> Result<Self, sqlx::Error> {
        let rows = sqlx::query!(
            r#"SELECT subscription_id AS "subscription_id!", plan_version_id AS "plan_version_id!",
                      reference AS "reference!", version_number AS "version_number!",
                      plan_name AS "plan_name!", status AS "status!", starts_at AS "starts_at!",
                      trial_ends_at, ends_at, key, included, quantity
                 FROM workspace_entitlements($1, $2)"#,
            tenant.0,
            at,
        )
        .fetch_all(connection)
        .await?;
        let Some(first) = rows.first() else {
            return Ok(Self::without_plan());
        };
        let subscription = Subscription {
            id: first.subscription_id,
            plan_version_id: first.plan_version_id,
            reference: first.reference.clone(),
            version: first.version_number,
            plan_name: first.plan_name.clone(),
            status: first.status.clone(),
            starts_at: first.starts_at,
            trial_ends_at: first.trial_ends_at,
            ends_at: first.ends_at,
        };
        Ok(Self::from_terms(
            subscription,
            rows.into_iter()
                .filter_map(|row| Some((row.key?, row.included.unwrap_or(false), row.quantity))),
        ))
    }

    /// The subscription the answer comes from, if one is in force.
    pub fn subscription(&self) -> Option<&Subscription> {
        self.subscription.as_ref()
    }

    fn quantity(&self, key: &str) -> Option<Option<i32>> {
        self.included
            .iter()
            .find(|(known, _)| known == key)
            .map(|(_, quantity)| *quantity)
    }

    /// Whether the plan includes a switch.
    pub fn has(&self, switch: Switch) -> Decision {
        if self.subscription.is_none() || self.quantity(switch.key()).is_some() {
            Decision::Allowed
        } else {
            Decision::NotIncluded
        }
    }

    /// How many of something the plan allows.
    pub fn allowance(&self, limit: Limit) -> Allowance {
        if self.subscription.is_none() {
            return Allowance::Unlimited;
        }
        match self.quantity(limit.key()) {
            None => Allowance::None,
            Some(None) => Allowance::Unlimited,
            Some(Some(quantity)) => Allowance::UpTo(quantity),
        }
    }

    /// Whether one more may be added to the `in_use` the module counted, in the same
    /// transaction as the addition, so that two at once cannot both pass the last one.
    pub fn may_add(&self, limit: Limit, in_use: i64) -> Decision {
        match self.allowance(limit) {
            Allowance::Unlimited => Decision::Allowed,
            Allowance::None => Decision::NotIncluded,
            Allowance::UpTo(quantity) if in_use < i64::from(quantity) => Decision::Allowed,
            Allowance::UpTo(quantity) => Decision::LimitReached { limit: quantity },
        }
    }
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;

    fn subscription() -> Subscription {
        Subscription {
            id: Uuid::nil(),
            plan_version_id: Uuid::nil(),
            reference: "growth".into(),
            version: 1,
            plan_name: "Growth".into(),
            status: "active".into(),
            starts_at: datetime!(2027-01-01 00:00 UTC),
            trial_ends_at: None,
            ends_at: None,
        }
    }

    fn on_plan(entitlements: &[(&str, bool, Option<i32>)]) -> Entitlements {
        Entitlements::from_terms(
            subscription(),
            entitlements
                .iter()
                .map(|(key, included, quantity)| ((*key).to_owned(), *included, *quantity)),
        )
    }

    #[test]
    fn the_catalogue_has_the_fourteen_keys_of_section_16_once_each() {
        let keys: Vec<_> = catalogue().map(|(key, _)| key).collect();
        assert_eq!(keys.len(), 14);
        let mut unique = keys.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), 14);
        assert!(keys.iter().all(|key| {
            (2..=60).contains(&key.len())
                && key.starts_with(|c: char| c.is_ascii_lowercase())
                && key.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        }));
        assert_eq!(kind_of("active_events"), Some(Kind::Limit));
        assert_eq!(kind_of("api_access"), Some(Kind::Switch));
        assert_eq!(kind_of("anything_else"), None);
    }

    #[test]
    fn without_a_plan_nothing_is_limited() {
        let none = Entitlements::without_plan();
        assert!(none.subscription().is_none());
        assert_eq!(none.has(Switch::ApiAccess), Decision::Allowed);
        assert_eq!(none.allowance(Limit::ActiveEvents), Allowance::Unlimited);
        assert_eq!(
            none.may_add(Limit::ScannerAgents, 10_000),
            Decision::Allowed
        );
    }

    #[test]
    fn a_switch_is_included_only_when_listed_as_included() {
        let plan = on_plan(&[("api_access", true, None), ("custom_domains", false, None)]);
        assert_eq!(plan.has(Switch::ApiAccess), Decision::Allowed);
        assert_eq!(plan.has(Switch::CustomDomains), Decision::NotIncluded);
        assert_eq!(plan.has(Switch::DesignStudio), Decision::NotIncluded);
        assert_eq!(
            plan.has(Switch::DesignStudio).reason(),
            Some("entitlement.not_included")
        );
    }

    #[test]
    fn a_limit_counts_up_to_its_quantity() {
        let plan = on_plan(&[
            ("active_events", true, Some(2)),
            ("organizer_users", true, None),
            ("scanner_agents", false, None),
        ]);
        assert_eq!(plan.allowance(Limit::ActiveEvents), Allowance::UpTo(2));
        assert_eq!(plan.may_add(Limit::ActiveEvents, 0), Decision::Allowed);
        assert_eq!(plan.may_add(Limit::ActiveEvents, 1), Decision::Allowed);
        assert_eq!(
            plan.may_add(Limit::ActiveEvents, 2),
            Decision::LimitReached { limit: 2 }
        );
        assert_eq!(
            plan.may_add(Limit::ActiveEvents, 2).reason(),
            Some("entitlement.limit_reached")
        );
        assert_eq!(plan.allowance(Limit::OrganizerUsers), Allowance::Unlimited);
        assert_eq!(plan.may_add(Limit::OrganizerUsers, 500), Decision::Allowed);
        assert_eq!(plan.allowance(Limit::ScannerAgents), Allowance::None);
        assert_eq!(plan.may_add(Limit::ScannerAgents, 0), Decision::NotIncluded);
    }

    #[test]
    fn a_limit_of_zero_allows_none() {
        let plan = on_plan(&[("active_events", true, Some(0))]);
        assert_eq!(
            plan.may_add(Limit::ActiveEvents, 0),
            Decision::LimitReached { limit: 0 }
        );
    }

    #[test]
    fn unknown_keys_include_nothing() {
        let plan = on_plan(&[("free_lunch", true, None)]);
        assert_eq!(plan.has(Switch::ApiAccess), Decision::NotIncluded);
        assert_eq!(plan.allowance(Limit::ActiveEvents), Allowance::None);
    }

    #[test]
    fn a_trial_past_its_end_is_reported_but_stays_in_force() {
        let mut trial = subscription();
        trial.status = "trial".into();
        trial.trial_ends_at = Some(datetime!(2027-01-15 00:00 UTC));
        assert!(!trial.trial_ended(datetime!(2027-01-14 23:59 UTC)));
        assert!(trial.trial_ended(datetime!(2027-01-15 00:00 UTC)));
        let plan = Entitlements::from_terms(trial, [("api_access".to_owned(), true, None)]);
        assert_eq!(plan.has(Switch::ApiAccess), Decision::Allowed);
    }
}
