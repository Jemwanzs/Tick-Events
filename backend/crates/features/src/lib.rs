//! Whether a feature is switched on: the one place every module asks (P005 §17, D-150
//! check 4, D-321).
//!
//! A module that offers a feature behind a flag asks [`Flags::of_workspace`] inside the
//! workspace's own transaction, then [`Flags::is_on`] with the flag's key. The browser
//! never decides. A flag only switches a feature off or limits who has it: the other
//! five checks of D-150 (the person, the workspace's state, the market, the plan and
//! the person's permission) still apply, so no flag grants a permission or skips a
//! security control. An unknown flag is off.
//!
//! The order is fixed and the database keeps at most one rule for each target, so two
//! rules never disagree: a stopped or retired flag is off; otherwise the rule for the
//! workspace, then the plan, then the country, then the general setting, each counted
//! from the moment it applies.

use sqlx::PgConnection;
use tickevents_core::id::TenantId;
use time::OffsetDateTime;

/// The keys some part of the application reads. The console shows any other flag as
/// read by nothing yet, so that switching it changes nothing anyone can see. A module
/// adds its key here when it starts asking.
pub const READ_BY_THE_APPLICATION: &[&str] = &[];

/// What decided an answer, in the order of D-150.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// No flag has the key.
    Unknown,
    /// Off for good.
    Retired,
    /// Off for everyone until resumed.
    Stopped,
    Workspace,
    Plan,
    Country,
    General,
}

impl Source {
    pub fn key(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Retired => "retired",
            Self::Stopped => "stopped",
            Self::Workspace => "workspace",
            Self::Plan => "plan",
            Self::Country => "country",
            Self::General => "general",
        }
    }
}

/// Whether a feature is on, and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answer {
    pub on: bool,
    pub by: Source,
}

impl Answer {
    /// What a refusal records as its reason (D-150).
    pub fn reason(self) -> Option<&'static str> {
        (!self.on).then_some("feature.off")
    }
}

/// One flag as it stands at a moment, with the rules that apply to one workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flag {
    pub key: String,
    /// `active`, `stopped` or `retired`.
    pub status: String,
    /// The general setting.
    pub enabled: bool,
    /// The workspace's own rule, if one applies by then.
    pub workspace: Option<bool>,
    /// The rule for the workspace's plan, if one applies by then.
    pub plan: Option<bool>,
    /// The rule for the workspace's country, if one applies by then.
    pub country: Option<bool>,
}

impl Flag {
    /// The answer, in the order of D-150.
    pub fn answer(&self) -> Answer {
        let (on, by) = match self.status.as_str() {
            "active" => match (self.workspace, self.plan, self.country) {
                (Some(on), _, _) => (on, Source::Workspace),
                (None, Some(on), _) => (on, Source::Plan),
                (None, None, Some(on)) => (on, Source::Country),
                (None, None, None) => (self.enabled, Source::General),
            },
            "stopped" => (false, Source::Stopped),
            _ => (false, Source::Retired),
        };
        Answer { on, by }
    }
}

/// Every flag as it stands for one workspace at one moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flags {
    flags: Vec<Flag>,
}

impl Flags {
    pub fn new(flags: Vec<Flag>) -> Self {
        Self { flags }
    }

    /// Reads every flag for the workspace at `at`. Call it in the workspace's own
    /// transaction: elsewhere the database shows no rule for a single workspace, and
    /// the answers leave them out.
    pub async fn of_workspace(
        connection: &mut PgConnection,
        tenant: TenantId,
        at: OffsetDateTime,
    ) -> Result<Self, sqlx::Error> {
        // Workspaces record no country until onboarding asks for one (P05), so no
        // country rule matches any workspace yet.
        let country: Option<&str> = None;
        let rows = sqlx::query!(
            r#"WITH plan AS (SELECT reference FROM workspace_entitlements($1, $2) LIMIT 1)
               SELECT f.key, f.status, f.enabled,
                      (SELECT w.enabled FROM workspace_feature_rules w
                        WHERE w.flag_id = f.id AND w.tenant_id = $1
                          AND w.effective_from <= $2) AS workspace,
                      (SELECT r.enabled FROM feature_flag_rules r
                        WHERE r.flag_id = f.id AND r.target = 'plan'
                          AND r.plan_reference = (SELECT reference FROM plan)
                          AND r.effective_from <= $2) AS plan,
                      (SELECT r.enabled FROM feature_flag_rules r
                        WHERE r.flag_id = f.id AND r.target = 'country'
                          AND r.country = $3 AND r.effective_from <= $2) AS country
                 FROM feature_flags f
                ORDER BY f.key"#,
            tenant.0,
            at,
            country,
        )
        .fetch_all(connection)
        .await?;
        Ok(Self::new(
            rows.into_iter()
                .map(|row| Flag {
                    key: row.key,
                    status: row.status,
                    enabled: row.enabled,
                    workspace: row.workspace,
                    plan: row.plan,
                    country: row.country,
                })
                .collect(),
        ))
    }

    /// The answer for one key. An unknown key is off.
    pub fn answer(&self, key: &str) -> Answer {
        self.flags.iter().find(|flag| flag.key == key).map_or(
            Answer {
                on: false,
                by: Source::Unknown,
            },
            Flag::answer,
        )
    }

    pub fn is_on(&self, key: &str) -> bool {
        self.answer(key).on
    }
}

#[cfg(test)]
mod tests {
    use super::{Answer, Flag, Flags, Source};

    fn flag(status: &str, enabled: bool) -> Flag {
        Flag {
            key: "checkout.walk_in".into(),
            status: status.into(),
            enabled,
            workspace: None,
            plan: None,
            country: None,
        }
    }

    fn answer(flag: &Flag) -> (bool, Source) {
        let Answer { on, by } = flag.answer();
        (on, by)
    }

    #[test]
    fn an_unknown_flag_is_off() {
        let flags = Flags::new(vec![flag("active", true)]);
        assert!(!flags.is_on("checkout.other"));
        assert_eq!(flags.answer("checkout.other").by, Source::Unknown);
        assert_eq!(flags.answer("checkout.other").reason(), Some("feature.off"));
        assert!(flags.is_on("checkout.walk_in"));
    }

    #[test]
    fn without_rules_the_general_setting_answers() {
        assert_eq!(answer(&flag("active", false)), (false, Source::General));
        assert_eq!(answer(&flag("active", true)), (true, Source::General));
    }

    #[test]
    fn the_workspace_then_the_plan_then_the_country_decide() {
        let mut every = flag("active", false);
        every.workspace = Some(false);
        every.plan = Some(true);
        every.country = Some(true);
        assert_eq!(answer(&every), (false, Source::Workspace));
        every.workspace = None;
        assert_eq!(answer(&every), (true, Source::Plan));
        every.plan = Some(false);
        assert_eq!(answer(&every), (false, Source::Plan));
        every.plan = None;
        assert_eq!(answer(&every), (true, Source::Country));
        every.country = None;
        assert_eq!(answer(&every), (false, Source::General));
    }

    #[test]
    fn stopped_and_retired_are_off_whatever_the_rules_say() {
        for status in ["stopped", "retired"] {
            let mut every = flag(status, true);
            every.workspace = Some(true);
            every.plan = Some(true);
            every.country = Some(true);
            let (on, by) = answer(&every);
            assert!(!on);
            assert_eq!(
                by,
                if status == "stopped" {
                    Source::Stopped
                } else {
                    Source::Retired
                }
            );
        }
    }

    #[test]
    fn a_status_nobody_knows_is_off() {
        let mut odd = flag("paused", true);
        odd.workspace = Some(true);
        assert!(!odd.answer().on);
    }
}
