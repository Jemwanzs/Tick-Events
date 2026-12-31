//! The people who run Tick'Events itself, and what they may do.
//!
//! They use accounts of their own that belong to no workspace (D-140), so a role in a
//! workspace never leads here and a mistake there never reaches the platform.
//! [`Staff::open`] is the only way in. The first platform owner is appointed on the
//! server ([`appoint_first_owner`]); everyone after that is invited (D-192), and becomes
//! staff only by accepting. Their roles change, and they are suspended and restored, in
//! [`change`] (D-193, D-194).

mod appoint;
mod approval;
mod case;
mod change;
mod discount;
mod feature;
mod integration;
mod invitation;
mod legal;
mod market;
mod member;
pub mod notice;
mod person;
mod plan;
mod quote;
mod role;
mod setting;
mod subscription;
mod support;
mod tenant;
mod verification;

use std::sync::Arc;

use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use thiserror::Error;
use tickevents_accounts::Keys;
use tickevents_core::{
    clock::Clock,
    id::{IdSource, UserId},
};
use tickevents_limits::Limiter;
use tickevents_tenancy::{AccessError, StaffTx};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

pub use appoint::{AppointError, appoint_first_owner};
pub use approval::{Allowed, Kind, Listing, Request, Status, Step};
pub use case::{
    Assigned, CASE_STATUSES, CASE_STEPS, CasePage, CaseProfile, CaseQuery, CaseRow, CaseStep,
    CaseStepInput, NewCase, Reviewer, allowed_steps, next_status, step_permission,
};
pub use change::Outcome;
pub use discount::{DISCOUNT_STATES, DiscountRow, NewDiscount, QuoteFor, is_discount_reference};
pub use feature::{
    FEATURE_RULE_TARGETS, FEATURE_STATUSES, FeatureChange, FeatureProfile, FeatureRow, FeatureRule,
    NewFeatureRule, READ_BY_THE_APPLICATION, feature_moves, is_feature_key,
};
pub use integration::{
    CATEGORIES, CredentialField, CredentialSummary, ENVIRONMENTS, IntegrationDetails,
    IntegrationProfile, IntegrationRow, WaitingCredential,
};
pub use invitation::{
    Accepting, INVITED, Invitation, InvitationStatus, InvitationStep, Invited, NewInvitation,
    OpenInvitation, add_link,
};
pub use legal::{
    LEGAL_ACCEPTANCE, LEGAL_AUDIENCES, LEGAL_KINDS, LEGAL_VERSION_STATES, LegalProfile, LegalRow,
    LegalVersion, LegalVersionSummary, NewLegalDocument, Words, is_legal_reference,
};
pub use market::{
    CurrencyRow, DIRECTIONS, LanguageRow, MARKET_STATES, MarketDetails, MarketProfile, MarketRow,
    MarketState, PREREQUISITES, Prerequisite, TRANSLATIONS, is_language_tag, moves,
};
pub use member::Member;
pub use person::{
    PERSON_STATES, PersonMembership, PersonPage, PersonProfile, PersonQuery, PersonRow, PersonSort,
};
pub use plan::{
    BILLING, Entitlement, EntitlementKind, PlanProfile, PlanRow, PlanVersion, Price, Terms,
    VERSION_STATES, VersionSummary, entitlements,
};
pub use quote::{MOST_WHAT_IFS, Quote, QuoteRequest, TicketQuote, WhatIf};
pub use role::{Permission, Role};
pub use setting::{Changed, Setting, SettingState, Unit};
pub use subscription::{
    Assignment, InForce, Offer, SUBSCRIPTION_STATES, SubscriptionChange, SubscriptionEntry,
    SubscriptionRow, WorkspacePlan,
};
pub use support::{
    SupportEvent, SupportMessage, SupportNote, SupportPage, SupportProfile, SupportQuery,
    SupportRow, SupportStepInput,
};
pub use tenant::{
    NewTenant, OWNER_INVITED, Owner, OwnerInvitation, OwnerSummary, People, STATES, Suspension,
    SuspensionKind, TenantPage, TenantProfile, TenantQuery, TenantRow, TenantSort,
};
pub use verification::{
    APPLIES_TO, CONFIGURATION_STATUSES, Circumstances, EVIDENCE_KINDS, NewOrganizerType,
    NewRequirement, ORGANIZER_GROUPS, OrganizerType, OrganizerTypeChange, Requirement,
    VerificationSetup, is_configuration_key, requirement_applies,
};

/// Entries in one page.
pub const PAGE: usize = 50;

#[derive(Debug, Error)]
pub enum StaffError {
    /// Not staff. Nobody else learns that there is anything here.
    #[error("Not found")]
    NotFound,
    /// Staff, but without the right to do this.
    #[error("Not allowed")]
    NotAllowed,
    /// The client asks for the password and code, and tries again.
    #[error("Confirm who you are first")]
    NotConfirmed,
    /// Each field that cannot be accepted, with a code for the client.
    #[error("Some values cannot be accepted")]
    Invalid(Vec<(&'static str, &'static str)>),
    /// Someone else changed it since it was read.
    #[error("Changed in the meantime")]
    Stale,
    /// Another request for the same thing is still open.
    #[error("A request for this is open already")]
    RequestOpen,
    /// The request is past the state that allows this, such as a second click.
    #[error("The request cannot go from its state to that one")]
    RequestState,
    #[error("The request has expired")]
    RequestExpired,
    /// Somebody else has to decide on it.
    #[error("Someone else has to approve this request")]
    OwnRequest,
    /// Nobody else may approve it, and the wait of D-148 is not over.
    #[error("The request has to wait before you may approve it yourself")]
    StillWaiting,
    /// What it would change is no longer as it was. The request has failed.
    #[error("What the request changes has changed since")]
    TargetChanged,
    /// The link of an invitation is unknown, used, withdrawn or too old.
    #[error("The link does not work")]
    LinkNotValid,
    /// Signed in with another address than the invitation's.
    #[error("The invitation is for another address")]
    OtherAddress,
    /// Staff always use two-step sign-in.
    #[error("Turn on two-step sign-in first")]
    SecondStepRequired,
    /// Staff use an account that never belonged to a workspace (D-140).
    #[error("This account belongs, or belonged, to a workspace")]
    WorkspaceAccount,
    /// The account is staff already.
    #[error("This is a staff account already")]
    StaffAccount,
    /// The last active platform owner keeps the role and is not suspended (D-193).
    #[error("The last platform owner stays one")]
    LastOwner,
    /// A market uses it, so it stays enabled.
    #[error("A market uses this")]
    InUse,
    /// Something that should not fail did, such as encryption. The code is logged.
    #[error("Internal error: {0}")]
    Internal(&'static str),
    /// Try again after this long.
    #[error("Too many attempts")]
    TooMany(Duration),
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// The staff member asking, and the request it comes with.
#[derive(Debug, Clone, Copy)]
pub struct Actor {
    pub user: UserId,
    /// Whether they showed who they are in the last minutes.
    pub confirmed: bool,
    pub request_id: Option<Uuid>,
}

impl Actor {
    fn must_be_confirmed(self) -> Result<(), StaffError> {
        if self.confirmed {
            Ok(())
        } else {
            Err(StaffError::NotConfirmed)
        }
    }
}

/// What someone may do now.
#[derive(Debug)]
pub struct Access {
    pub roles: Vec<Role>,
    pub permissions: Vec<Permission>,
}

/// One record of what was done to the platform.
#[derive(Debug)]
pub struct Record {
    pub id: Uuid,
    /// Such as `staff.appointed`.
    pub action: String,
    /// Nobody for what was done on the server.
    pub by: Option<String>,
    /// Such as `user`.
    pub target_kind: String,
    pub target_id: Uuid,
    /// The staff member it was about, the key of the setting, or the address invited.
    pub target_name: Option<String>,
    pub reason: Option<String>,
    pub changes: Value,
    pub occurred_at: OffsetDateTime,
}

pub struct Staff {
    pool: PgPool,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdSource>,
    limiter: Limiter,
    /// Seal integration credentials (D-296).
    keys: Keys,
}

impl Staff {
    pub fn new(
        pool: PgPool,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdSource>,
        limiter: Limiter,
        keys: Keys,
    ) -> Self {
        Self {
            pool,
            clock,
            ids,
            limiter,
            keys,
        }
    }

    /// Confirms the roles and the needed permission in the transaction that does the
    /// work. The second step needs no check here: the database keeps no staff account
    /// without one, and a session starts only after it.
    async fn open(
        &self,
        user: UserId,
        need: Option<Permission>,
    ) -> Result<(StaffTx, Access), StaffError> {
        let tx = StaffTx::begin(&self.pool, user)
            .await
            .map_err(|error| match error {
                AccessError::NotFound | AccessError::Staff => StaffError::NotFound,
                AccessError::Database(error) => StaffError::Database(error),
            })?;
        let names = tx.roles();
        let roles: Vec<Role> = Role::ALL
            .into_iter()
            .filter(|role| names.iter().any(|name| name == role.key()))
            .collect();
        let permissions: Vec<Permission> = Permission::ALL
            .into_iter()
            .filter(|permission| roles.iter().any(|role| role.allows(*permission)))
            .collect();
        if need.is_some_and(|need| !permissions.contains(&need)) {
            return Err(StaffError::NotAllowed);
        }
        Ok((tx, Access { roles, permissions }))
    }

    pub async fn access(&self, user: UserId) -> Result<Access, StaffError> {
        let (_, access) = self.open(user, None).await?;
        Ok(access)
    }

    /// What was done to the platform, newest first. `before` is the last record seen.
    pub async fn audit(
        &self,
        user: UserId,
        before: Option<Uuid>,
    ) -> Result<Vec<Record>, StaffError> {
        let (mut tx, _) = self.open(user, Some(Permission::AuditRead)).await?;
        Ok(records(tx.connection(), None, before).await?)
    }
}

/// Platform history, newest first: all of it, or what was done to one thing.
pub(crate) async fn records(
    connection: &mut PgConnection,
    target: Option<(&str, Uuid)>,
    before: Option<Uuid>,
) -> Result<Vec<Record>, sqlx::Error> {
    let (kind, id) = target.unzip();
    let records = sqlx::query!(
        r#"SELECT e.id AS "id!", e.action AS "action!", e.target_kind AS "target_kind!",
                  e.target_id AS "target_id!", e.reason, e.occurred_at AS "occurred_at!",
                  e.changes::text AS "changes!",
                  person_name(a.display_name, a.first_name, a.last_name) AS by_name,
                  coalesce(person_name(t.display_name, t.first_name, t.last_name), s.key, i.email,
                           mk.country, cu.code, la.tag, ig.provider, pl.reference, ff.key,
                           ca.reference, ld.reference, ot.key, vr.key)
                      AS target_name
             FROM platform_events e
             LEFT JOIN users a ON a.id = e.actor_user_id
             LEFT JOIN users t ON e.target_kind = 'user' AND t.id = e.target_id
             LEFT JOIN platform_settings s ON e.target_kind = 'setting' AND s.id = e.target_id
             LEFT JOIN staff_invitations i
                    ON e.target_kind = 'staff_invitation' AND i.id = e.target_id
             LEFT JOIN markets mk ON e.target_kind = 'market' AND mk.id = e.target_id
             LEFT JOIN currencies cu ON e.target_kind = 'currency' AND cu.id = e.target_id
             LEFT JOIN languages la ON e.target_kind = 'language' AND la.id = e.target_id
             LEFT JOIN integrations ig ON e.target_kind = 'integration' AND ig.id = e.target_id
             LEFT JOIN plans pl ON e.target_kind = 'plan' AND pl.id = e.target_id
             LEFT JOIN feature_flags ff ON e.target_kind = 'feature' AND ff.id = e.target_id
             LEFT JOIN commercial_adjustments ca
                    ON e.target_kind = 'discount' AND ca.id = e.target_id
             LEFT JOIN legal_documents ld ON e.target_kind = 'legal' AND ld.id = e.target_id
             LEFT JOIN organizer_types ot
                    ON e.target_kind = 'organizer_type' AND ot.id = e.target_id
             LEFT JOIN verification_requirements vr
                    ON e.target_kind = 'verification_requirement' AND vr.id = e.target_id
            WHERE ($1::text IS NULL OR (e.target_kind = $1 AND e.target_id = $2))
              AND ($3::uuid IS NULL OR (e.occurred_at, e.id) <
                   (SELECT occurred_at, id FROM platform_events WHERE id = $3))
            ORDER BY e.occurred_at DESC, e.id DESC LIMIT $4"#,
        kind,
        id,
        before,
        i64::try_from(PAGE).unwrap_or(i64::MAX),
    )
    .fetch_all(connection)
    .await?;
    Ok(records
        .into_iter()
        .map(|row| Record {
            id: row.id,
            action: row.action,
            by: row.by_name,
            target_kind: row.target_kind,
            target_id: row.target_id,
            target_name: row.target_name,
            reason: row.reason,
            changes: serde_json::from_str(&row.changes).unwrap_or_default(),
            occurred_at: row.occurred_at,
        })
        .collect())
}

/// A record of what was done to the platform, under the name of whoever does it.
pub(crate) struct Event<'a> {
    pub action: &'static str,
    pub target_kind: &'static str,
    pub target_id: Uuid,
    pub reason: Option<&'a str>,
    pub changes: Value,
}

impl Staff {
    pub(crate) async fn record(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        event: Event<'_>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO platform_events
                 (id, actor_user_id, action, target_kind, target_id, reason, changes, request_id,
                  occurred_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
            self.ids.next_id(),
            actor.user.0,
            event.action,
            event.target_kind,
            event.target_id,
            event.reason,
            event.changes,
            actor.request_id,
            self.clock.now(),
        )
        .execute(connection)
        .await?;
        Ok(())
    }
}

/// A reason or note that someone typed: trimmed, and within 1000 characters.
pub(crate) fn typed<'a>(
    field: &'static str,
    text: Option<&'a str>,
    required: bool,
) -> Result<Option<&'a str>, StaffError> {
    let text = text.map(str::trim).filter(|text| !text.is_empty());
    match text {
        None if required => Err(StaffError::Invalid(vec![(field, "REQUIRED")])),
        Some(text) if text.chars().count() > 1000 => {
            Err(StaffError::Invalid(vec![(field, "TOO_LONG")]))
        }
        text => Ok(text),
    }
}
