//! Requests that someone else approves before they are carried out (ADR 0008, D-147).
//!
//! Every step locks the request's row and checks its state first, so two clicks give
//! one result. Approving changes nothing yet: carrying out is a step of its own, which
//! checks again that the person may still do it and that the target has not changed.

use std::collections::HashMap;

use serde_json::{Value, json};
use sqlx::PgConnection;
use tickevents_core::id::UserId;
use tickevents_tenancy::StaffTx;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    Access, Actor, Event, PAGE, Permission, Role, Staff, StaffError,
    notice::{self, Notice},
    setting::{self, Setting, parse_change},
    typed,
};

/// The note on a request that ended because the person who asked lost the right to it.
const RIGHT_LOST: &str = "right_lost";

/// What a request would do. Each kind names the permission it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A platform setting that loosens a rule.
    SettingChange,
    /// An invitation to the staff that offers a role of D-193. Carrying it out sends
    /// the email.
    StaffInvite,
    /// Giving or taking a role of D-193 from a staff member.
    StaffRoles,
    /// Ending the suspension of someone who holds a role of D-193.
    StaffRestore,
    /// Suspending a workspace for administrative reasons (D-199).
    TenantSuspend,
    /// Opening a market further (D-294).
    MarketOpen,
    /// Taking new credentials for an integration into use (D-296). The request names
    /// the waiting credentials, never their values.
    IntegrationCredentials,
    /// Publishing a plan's draft, which retires the version before it (D-304).
    PlanPublish,
    /// Putting a discount into force (D-324). Its terms are fixed when it is asked.
    DiscountGrant,
    /// Publishing a reviewed draft of a legal document (D-325).
    LegalPublish,
}

impl Kind {
    pub const ALL: [Self; 10] = [
        Self::SettingChange,
        Self::StaffInvite,
        Self::StaffRoles,
        Self::StaffRestore,
        Self::TenantSuspend,
        Self::MarketOpen,
        Self::IntegrationCredentials,
        Self::PlanPublish,
        Self::DiscountGrant,
        Self::LegalPublish,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::SettingChange => "setting.change",
            Self::StaffInvite => "staff.invite",
            Self::StaffRoles => "staff.roles",
            Self::StaffRestore => "staff.restore",
            Self::TenantSuspend => "tenant.suspend",
            Self::MarketOpen => "market.open",
            Self::IntegrationCredentials => "integration.credentials",
            Self::PlanPublish => "plan.publish",
            Self::DiscountGrant => "discount.grant",
            Self::LegalPublish => "legal.publish",
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }

    /// Needed to ask and to carry out, and to decide unless [`Kind::decision`] names
    /// another.
    pub fn permission(self) -> Permission {
        match self {
            Self::SettingChange => Permission::SettingsManage,
            Self::StaffInvite | Self::StaffRoles | Self::StaffRestore => Permission::StaffManage,
            Self::TenantSuspend => Permission::TenantsSuspend,
            Self::MarketOpen => Permission::MarketsActivate,
            Self::IntegrationCredentials => Permission::IntegrationsConfigure,
            Self::PlanPublish => Permission::PlansPublish,
            Self::DiscountGrant => Permission::DiscountsRequest,
            Self::LegalPublish => Permission::LegalManage,
        }
    }

    /// Needed to decide, besides reviewing. A discount is asked for with one right and
    /// approved with another (P005 §19).
    pub fn decision(self) -> Permission {
        match self {
            Self::DiscountGrant => Permission::DiscountsApprove,
            _ => self.permission(),
        }
    }

    /// Whether it changes a staff member's access. They take no part in deciding it:
    /// nobody changes their own access (D-193).
    fn about_member(self) -> bool {
        matches!(self, Self::StaffRoles | Self::StaffRestore)
    }

    /// Whether the person who asked may change it and send it again. An invitation
    /// names an address, and a change of access the roles it starts from, which are not
    /// changed afterwards: they take it back and ask again.
    fn resubmits(self) -> bool {
        matches!(self, Self::SettingChange)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,
    Returned,
    Approved,
    Rejected,
    Cancelled,
    Expired,
    CarriedOut,
    Failed,
}

impl Status {
    const ALL: [Self; 8] = [
        Self::Pending,
        Self::Returned,
        Self::Approved,
        Self::Rejected,
        Self::Cancelled,
        Self::Expired,
        Self::CarriedOut,
        Self::Failed,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Returned => "returned",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
            Self::CarriedOut => "carried_out",
            Self::Failed => "failed",
        }
    }

    fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|status| status.key() == key)
            .unwrap_or(Self::Failed)
    }

    /// Still waiting for something. The rest are final: start a new request.
    pub fn is_open(self) -> bool {
        matches!(self, Self::Pending | Self::Returned | Self::Approved)
    }
}

/// A step the reader may take now. The API checks it again when they take it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Allowed {
    Approve,
    Reject,
    Return,
    Cancel,
    Resubmit,
    CarryOut,
}

impl Allowed {
    pub fn key(self) -> &'static str {
        match self {
            Self::Approve => "approve",
            Self::Reject => "reject",
            Self::Return => "return",
            Self::Cancel => "cancel",
            Self::Resubmit => "resubmit",
            Self::CarryOut => "carry_out",
        }
    }
}

/// Which requests to list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listing {
    Open,
    Closed,
}

/// One step in a request's history.
#[derive(Debug)]
pub struct Step {
    pub action: String,
    /// Nobody when it ran out of time.
    pub by: Option<String>,
    pub note: Option<String>,
    pub occurred_at: OffsetDateTime,
}

#[derive(Debug)]
pub struct Request {
    pub id: Uuid,
    /// Such as `setting.change`.
    pub kind: String,
    pub target_kind: String,
    pub target_id: Uuid,
    /// What it changes, with the value before.
    pub change: Value,
    pub reason: String,
    pub requested_by: Option<String>,
    /// Whether the reader asked for it.
    pub mine: bool,
    pub status: Status,
    pub decided_by: Option<String>,
    pub decided_at: Option<OffsetDateTime>,
    /// D-148: nobody else could approve it, so the person who asked did.
    pub no_second_person: bool,
    /// Nobody but the person who asked may approve it now.
    pub single_approver: bool,
    pub wait_until: OffsetDateTime,
    pub expires_at: OffsetDateTime,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    pub allowed: Vec<Allowed>,
    /// Only for one request, not in lists.
    pub steps: Vec<Step>,
}

/// A request about to be made.
pub(crate) struct NewRequest<'a> {
    pub kind: Kind,
    pub target_kind: &'static str,
    pub target_id: Uuid,
    pub change: Value,
    pub reason: &'a str,
}

/// A decision on a request, or taking it back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decision {
    Approve,
    Reject,
    Return,
    Cancel,
}

/// A request's row, held until the transaction ends.
struct Held {
    kind: Option<Kind>,
    target_id: Uuid,
    change: Value,
    reason: String,
    requested_by: Uuid,
    status: Status,
    decided_by: Option<Uuid>,
    wait_until: OffsetDateTime,
    expires_at: OffsetDateTime,
}

impl Staff {
    /// Saves a request in the caller's transaction, with the first step of its history,
    /// and tells every platform owner (D-148).
    pub(crate) async fn ask(
        &self,
        tx: &mut StaffTx,
        actor: Actor,
        request: NewRequest<'_>,
    ) -> Result<Uuid, StaffError> {
        let now = self.clock.now();
        // One that ran out of time without anyone looking still holds its place.
        let gone = sqlx::query_scalar!(
            "UPDATE approval_requests SET status = 'expired', updated_at = $3
              WHERE target_kind = $1 AND target_id = $2
                AND status IN ('pending', 'returned', 'approved') AND expires_at <= $3
          RETURNING id",
            request.target_kind,
            request.target_id,
            now,
        )
        .fetch_optional(tx.connection())
        .await?;
        if let Some(gone) = gone {
            self.step(tx.connection(), gone, None, "expired", None)
                .await?;
        }
        let (wait_until, expires_at) = self.times(tx.connection()).await?;
        let id = self.ids.next_id();
        sqlx::query!(
            "INSERT INTO approval_requests
                 (id, kind, target_kind, target_id, change, reason, requested_by, wait_until,
                  expires_at, created_at, updated_at, request_id)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10, $11)",
            id,
            request.kind.key(),
            request.target_kind,
            request.target_id,
            request.change,
            request.reason,
            actor.user.0,
            wait_until,
            expires_at,
            now,
            actor.request_id,
        )
        .execute(tx.connection())
        .await
        .map_err(|error| {
            let constraint = error.as_database_error().and_then(|e| e.constraint());
            if constraint == Some("approval_requests_open_target_key") {
                StaffError::RequestOpen
            } else {
                error.into()
            }
        })?;
        self.step(tx.connection(), id, Some(actor.user), "requested", None)
            .await?;
        let event = Event {
            action: "approval.requested",
            target_kind: "approval",
            target_id: id,
            reason: Some(request.reason),
            changes: json!({ "kind": { "from": null, "to": request.kind.key() } }),
        };
        self.record(tx.connection(), actor, event).await?;
        self.tell_owners(tx.connection(), actor, id).await?;
        Ok(id)
    }

    /// When the person who asked may approve it alone, and when it expires.
    async fn times(
        &self,
        connection: &mut PgConnection,
    ) -> Result<(OffsetDateTime, OffsetDateTime), sqlx::Error> {
        let now = self.clock.now();
        let hours = setting::number(connection, Setting::SingleApproverHours).await?;
        let days = setting::number(connection, Setting::RequestDays).await?;
        Ok((now + Duration::hours(hours), now + Duration::days(days)))
    }

    async fn tell_owners(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        request: Uuid,
    ) -> Result<(), sqlx::Error> {
        let owners = sqlx::query_scalar!(
            r#"SELECT h.user_id AS "user_id!" FROM staff_role_holders() h
                 JOIN users u ON u.id = h.user_id
                WHERE h.role = $1 AND u.status = 'active'
                  AND NOT EXISTS (SELECT 1 FROM staff_suspensions s WHERE s.user_id = h.user_id)"#,
            Role::PlatformOwner.key(),
        )
        .fetch_all(&mut *connection)
        .await?;
        for owner in owners {
            let notice = Notice::ApprovalRequested { request, owner };
            let (id, now) = (self.ids.next_id(), self.clock.now());
            notice::queue(&mut *connection, notice, id, now, actor.request_id).await?;
        }
        Ok(())
    }

    async fn step(
        &self,
        connection: &mut PgConnection,
        request: Uuid,
        actor: Option<UserId>,
        action: &str,
        note: Option<&str>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO approval_actions (id, request_id, actor_user_id, action, note, occurred_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
            self.ids.next_id(),
            request,
            actor.map(|user| user.0),
            action,
            note,
            self.clock.now(),
        )
        .execute(connection)
        .await?;
        Ok(())
    }

    /// Requests, newest first. Reviewers see all of them, anyone else their own.
    pub async fn requests(
        &self,
        user: UserId,
        listing: Listing,
        before: Option<Uuid>,
    ) -> Result<Vec<Request>, StaffError> {
        let (mut tx, access) = self.open(user, None).await?;
        self.read(&mut tx, &access, user, Some(listing), None, before)
            .await
    }

    /// One request, with its history.
    pub async fn request(&self, user: UserId, id: Uuid) -> Result<Request, StaffError> {
        let (mut tx, access) = self.open(user, None).await?;
        let found = self
            .read(&mut tx, &access, user, None, Some(id), None)
            .await?;
        let mut request = found.into_iter().next().ok_or(StaffError::NotFound)?;
        request.steps = sqlx::query_as!(
            Step,
            r#"SELECT s.action AS "action!", s.note, s.occurred_at AS "occurred_at!",
                      person_name(u.display_name, u.first_name, u.last_name) AS by
                 FROM approval_actions s
                 LEFT JOIN users u ON u.id = s.actor_user_id
                WHERE s.request_id = $1
                ORDER BY s.occurred_at, s.id"#,
            id,
        )
        .fetch_all(tx.connection())
        .await?;
        Ok(request)
    }

    async fn read(
        &self,
        tx: &mut StaffTx,
        access: &Access,
        user: UserId,
        listing: Option<Listing>,
        id: Option<Uuid>,
        before: Option<Uuid>,
    ) -> Result<Vec<Request>, StaffError> {
        let now = self.clock.now();
        let reviewer = access.permissions.contains(&Permission::ApprovalsReview);
        let only = (!reviewer).then_some(user.0);
        let open = listing.map(|listing| listing == Listing::Open);
        let rows = sqlx::query!(
            r#"SELECT r.id AS "id!", r.kind AS "kind!", r.target_kind AS "target_kind!",
                      r.target_id AS "target_id!", r.change::text AS "change!",
                      r.reason AS "reason!", r.requested_by AS "requested_by!",
                      r.decided_by, r.decided_at, r.no_second_person AS "no_second_person!",
                      r.wait_until AS "wait_until!", r.expires_at AS "expires_at!",
                      r.created_at AS "created_at!", r.updated_at AS "updated_at!",
                      CASE WHEN r.status IN ('pending', 'returned', 'approved')
                                AND r.expires_at <= $1 THEN 'expired'
                           ELSE r.status END AS "status!",
                      person_name(a.display_name, a.first_name, a.last_name) AS requested_by_name,
                      person_name(d.display_name, d.first_name, d.last_name) AS decided_by_name
                 FROM approval_requests r
                 LEFT JOIN users a ON a.id = r.requested_by
                 LEFT JOIN users d ON d.id = r.decided_by
                WHERE ($2::uuid IS NULL OR r.requested_by = $2)
                  AND ($3::uuid IS NULL OR r.id = $3)
                  AND ($4::boolean IS NULL OR $4 = (r.status IN ('pending', 'returned', 'approved')
                                                   AND r.expires_at > $1))
                  AND ($5::uuid IS NULL OR (r.created_at, r.id) <
                       (SELECT created_at, id FROM approval_requests WHERE id = $5))
                ORDER BY r.created_at DESC, r.id DESC LIMIT $6"#,
            now,
            only,
            id,
            open,
            before,
            i64::try_from(PAGE).unwrap_or(i64::MAX),
        )
        .fetch_all(tx.connection())
        .await?;
        let mut alone: HashMap<(&'static str, Uuid, Option<Uuid>), bool> = HashMap::new();
        let mut requests = Vec::with_capacity(rows.len());
        for row in rows {
            let kind = Kind::from_key(&row.kind);
            let single = match kind {
                Some(kind) => {
                    let target = kind.about_member().then_some(row.target_id);
                    let key = (kind.key(), row.requested_by, target);
                    match alone.get(&key) {
                        Some(single) => *single,
                        None => {
                            let single = !others_may_approve(
                                tx.connection(),
                                row.requested_by,
                                target,
                                kind,
                            )
                            .await?;
                            alone.insert(key, single);
                            single
                        }
                    }
                }
                None => false,
            };
            let status = Status::from_key(&row.status);
            let mine = row.requested_by == user.0;
            let mut request = Request {
                id: row.id,
                kind: row.kind,
                target_kind: row.target_kind,
                target_id: row.target_id,
                change: serde_json::from_str(&row.change).unwrap_or_default(),
                reason: row.reason,
                requested_by: row.requested_by_name,
                mine,
                status,
                decided_by: row.decided_by_name,
                decided_at: row.decided_at,
                no_second_person: row.no_second_person,
                single_approver: single,
                wait_until: row.wait_until,
                expires_at: row.expires_at,
                created_at: row.created_at,
                updated_at: row.updated_at,
                allowed: Vec::new(),
                steps: Vec::new(),
            };
            let decided = row.decided_by == Some(user.0);
            let about_reader = kind.is_some_and(Kind::about_member) && row.target_id == user.0;
            request.allowed = if about_reader {
                // Only taking back their own request, which cannot be about them.
                Vec::new()
            } else {
                allowed(access, kind, &request, decided, now)
            };
            requests.push(request);
        }
        Ok(requests)
    }

    pub async fn approve(
        &self,
        actor: Actor,
        id: Uuid,
        note: Option<&str>,
    ) -> Result<Request, StaffError> {
        self.decide(actor, id, Decision::Approve, note).await
    }

    pub async fn reject(
        &self,
        actor: Actor,
        id: Uuid,
        note: Option<&str>,
    ) -> Result<Request, StaffError> {
        self.decide(actor, id, Decision::Reject, note).await
    }

    /// Back to the person who asked, to change it and send it again.
    pub async fn send_back(
        &self,
        actor: Actor,
        id: Uuid,
        note: Option<&str>,
    ) -> Result<Request, StaffError> {
        self.decide(actor, id, Decision::Return, note).await
    }

    pub async fn cancel(&self, actor: Actor, id: Uuid) -> Result<Request, StaffError> {
        self.decide(actor, id, Decision::Cancel, None).await
    }

    async fn decide(
        &self,
        actor: Actor,
        id: Uuid,
        decision: Decision,
        note: Option<&str>,
    ) -> Result<Request, StaffError> {
        let (mut tx, access) = self.open(actor.user, None).await?;
        let Some(held) = self.hold(&mut tx, &access, actor.user, id).await? else {
            tx.commit().await?;
            return Err(StaffError::RequestExpired);
        };
        let kind = held.kind.ok_or(StaffError::RequestState)?;
        let mine = held.requested_by == actor.user.0;
        if kind.about_member() && held.target_id == actor.user.0 && decision != Decision::Cancel {
            return Err(StaffError::NotAllowed);
        }
        let reviews = access.permissions.contains(&Permission::ApprovalsReview)
            && access.permissions.contains(&kind.decision());
        let now = self.clock.now();
        let mut alone = false;
        let (status, action) = match decision {
            Decision::Approve => {
                if !reviews {
                    return Err(StaffError::NotAllowed);
                }
                actor.must_be_confirmed()?;
                if held.status != Status::Pending {
                    return Err(StaffError::RequestState);
                }
                if mine {
                    let target = kind.about_member().then_some(held.target_id);
                    if others_may_approve(tx.connection(), held.requested_by, target, kind).await? {
                        return Err(StaffError::OwnRequest);
                    }
                    if now < held.wait_until {
                        return Err(StaffError::StillWaiting);
                    }
                    alone = true;
                }
                (Status::Approved, "approved")
            }
            Decision::Reject | Decision::Return => {
                if !reviews {
                    return Err(StaffError::NotAllowed);
                }
                if held.status != Status::Pending {
                    return Err(StaffError::RequestState);
                }
                // Their own request they take back instead.
                if mine {
                    return Err(StaffError::OwnRequest);
                }
                if decision == Decision::Reject {
                    (Status::Rejected, "rejected")
                } else {
                    (Status::Returned, "returned")
                }
            }
            Decision::Cancel => {
                if !mine {
                    return Err(StaffError::NotAllowed);
                }
                if !matches!(held.status, Status::Pending | Status::Returned) {
                    return Err(StaffError::RequestState);
                }
                (Status::Cancelled, "cancelled")
            }
        };
        // Required for a refusal or a return, so that the person who asked learns why.
        let note = typed(
            "note",
            note,
            matches!(decision, Decision::Reject | Decision::Return),
        )?;
        let decides = matches!(decision, Decision::Approve | Decision::Reject);
        sqlx::query!(
            "UPDATE approval_requests
                SET status = $2, updated_at = $3,
                    decided_by = CASE WHEN $4 THEN $5::uuid ELSE decided_by END,
                    decided_at = CASE WHEN $4 THEN $3 ELSE decided_at END,
                    no_second_person = $6
              WHERE id = $1",
            id,
            status.key(),
            now,
            decides,
            actor.user.0,
            alone,
        )
        .execute(tx.connection())
        .await?;
        self.step(tx.connection(), id, Some(actor.user), action, note)
            .await?;
        let changes = if alone {
            json!({ "noSecondPerson": { "from": false, "to": true } })
        } else {
            json!({})
        };
        let event = Event {
            action: match decision {
                Decision::Approve => "approval.approved",
                Decision::Reject => "approval.rejected",
                Decision::Return => "approval.returned",
                Decision::Cancel => "approval.cancelled",
            },
            target_kind: "approval",
            target_id: id,
            reason: note,
            changes,
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        self.request(actor.user, id).await
    }

    /// The person who asked sends a returned request again, changed.
    pub async fn resubmit(
        &self,
        actor: Actor,
        id: Uuid,
        value: i64,
        reason: Option<&str>,
    ) -> Result<Request, StaffError> {
        let (mut tx, access) = self.open(actor.user, None).await?;
        let Some(held) = self.hold(&mut tx, &access, actor.user, id).await? else {
            tx.commit().await?;
            return Err(StaffError::RequestExpired);
        };
        if held.requested_by != actor.user.0 {
            return Err(StaffError::NotAllowed);
        }
        if held.status != Status::Returned {
            return Err(StaffError::RequestState);
        }
        let kind = held.kind.ok_or(StaffError::RequestState)?;
        if !kind.resubmits() {
            return Err(StaffError::RequestState);
        }
        if !access.permissions.contains(&kind.permission()) {
            return Err(StaffError::NotAllowed);
        }
        actor.must_be_confirmed()?;
        let reason = typed("reason", reason, true)?.unwrap_or_default();
        let change = match kind {
            Kind::SettingChange => {
                let (setting, _, _) = parse_change(&held.change).ok_or(StaffError::RequestState)?;
                setting.check(value)?;
                let current = setting::current(tx.connection(), setting).await?;
                if current.value == value {
                    return Err(StaffError::Invalid(vec![("value", "UNCHANGED")]));
                }
                json!({ "key": setting.key(), "from": current.value, "to": value })
            }
            Kind::StaffInvite
            | Kind::StaffRoles
            | Kind::StaffRestore
            | Kind::TenantSuspend
            | Kind::MarketOpen
            | Kind::IntegrationCredentials
            | Kind::PlanPublish
            | Kind::DiscountGrant
            | Kind::LegalPublish => {
                return Err(StaffError::RequestState);
            }
        };
        // A changed request waits again from the start, like a new one.
        let (wait_until, expires_at) = self.times(tx.connection()).await?;
        sqlx::query!(
            "UPDATE approval_requests
                SET status = 'pending', change = $2, reason = $3, wait_until = $4,
                    expires_at = $5, updated_at = $6
              WHERE id = $1",
            id,
            change,
            reason,
            wait_until,
            expires_at,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        self.step(tx.connection(), id, Some(actor.user), "resubmitted", None)
            .await?;
        let event = Event {
            action: "approval.resubmitted",
            target_kind: "approval",
            target_id: id,
            reason: Some(reason),
            changes: json!({}),
        };
        self.record(tx.connection(), actor, event).await?;
        self.tell_owners(tx.connection(), actor, id).await?;
        tx.commit().await?;
        self.request(actor.user, id).await
    }

    /// Makes the approved change, once. The person who asked or who approved does it,
    /// with the right to make the change themselves at that moment.
    pub async fn carry_out(&self, actor: Actor, id: Uuid) -> Result<Request, StaffError> {
        let (mut tx, access) = self.open(actor.user, None).await?;
        let Some(held) = self.hold(&mut tx, &access, actor.user, id).await? else {
            tx.commit().await?;
            return Err(StaffError::RequestExpired);
        };
        let kind = held.kind.ok_or(StaffError::RequestState)?;
        let involved = held.requested_by == actor.user.0 || held.decided_by == Some(actor.user.0);
        let about_them = kind.about_member() && held.target_id == actor.user.0;
        if !involved || about_them || !access.permissions.contains(&kind.permission()) {
            return Err(StaffError::NotAllowed);
        }
        if held.status != Status::Approved {
            return Err(StaffError::RequestState);
        }
        actor.must_be_confirmed()?;
        let done = match kind {
            Kind::SettingChange => match parse_change(&held.change) {
                Some((setting, from, to)) if setting.check(to).is_ok() => {
                    let current = setting::current(tx.connection(), setting).await?;
                    if current.value == from {
                        self.apply(
                            tx.connection(),
                            actor,
                            setting,
                            from,
                            to,
                            Some(&held.reason),
                        )
                        .await?;
                        true
                    } else {
                        false
                    }
                }
                _ => false,
            },
            Kind::StaffInvite => self.release(tx.connection(), actor, held.target_id).await?,
            Kind::StaffRoles => {
                self.carry_out_roles(&mut tx, actor, held.target_id, &held.change, &held.reason)
                    .await?
            }
            Kind::StaffRestore => {
                self.carry_out_restore(&mut tx, actor, held.target_id, &held.reason)
                    .await?
            }
            Kind::TenantSuspend => {
                self.carry_out_suspension(
                    tx.connection(),
                    actor,
                    id,
                    held.target_id,
                    &held.change,
                    &held.reason,
                )
                .await?
            }
            Kind::MarketOpen => {
                self.carry_out_market_open(
                    tx.connection(),
                    actor,
                    id,
                    held.target_id,
                    &held.change,
                    &held.reason,
                )
                .await?
            }
            Kind::IntegrationCredentials => {
                self.carry_out_credentials(
                    tx.connection(),
                    actor,
                    id,
                    held.target_id,
                    &held.change,
                    &held.reason,
                )
                .await?
            }
            Kind::PlanPublish => {
                self.carry_out_publication(
                    tx.connection(),
                    actor,
                    id,
                    held.target_id,
                    &held.change,
                    &held.reason,
                )
                .await?
            }
            Kind::DiscountGrant => {
                self.carry_out_discount(
                    tx.connection(),
                    actor,
                    id,
                    held.target_id,
                    &held.change,
                    &held.reason,
                )
                .await?
            }
            Kind::LegalPublish => {
                self.carry_out_legal_publication(
                    tx.connection(),
                    actor,
                    id,
                    held.target_id,
                    &held.change,
                    &held.reason,
                )
                .await?
            }
        };
        let (status, action) = if done {
            (Status::CarriedOut, "carried_out")
        } else {
            (Status::Failed, "failed")
        };
        sqlx::query!(
            "UPDATE approval_requests SET status = $2, updated_at = $3 WHERE id = $1",
            id,
            status.key(),
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        let note = (!done).then_some("target_changed");
        self.step(tx.connection(), id, Some(actor.user), action, note)
            .await?;
        if !done {
            let event = Event {
                action: "approval.failed",
                target_kind: "approval",
                target_id: id,
                reason: None,
                changes: json!({}),
            };
            self.record(tx.connection(), actor, event).await?;
        }
        tx.commit().await?;
        if done {
            self.request(actor.user, id).await
        } else {
            Err(StaffError::TargetChanged)
        }
    }

    /// Ends someone's open requests of these kinds, because they lost the right to them
    /// (D-195). Recorded under the name of whoever took the right away.
    pub(crate) async fn cancel_requests_of(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        requested_by: Uuid,
        kinds: &[&str],
    ) -> Result<(), sqlx::Error> {
        let cancelled = sqlx::query_scalar!(
            "UPDATE approval_requests SET status = 'cancelled', updated_at = $3
              WHERE requested_by = $1 AND kind = ANY($2)
                AND status IN ('pending', 'returned', 'approved')
          RETURNING id",
            requested_by,
            kinds as &[&str],
            self.clock.now(),
        )
        .fetch_all(&mut *connection)
        .await?;
        for id in cancelled {
            self.step(
                &mut *connection,
                id,
                Some(actor.user),
                "cancelled",
                Some(RIGHT_LOST),
            )
            .await?;
            let event = Event {
                action: "approval.cancelled",
                target_kind: "approval",
                target_id: id,
                reason: None,
                changes: json!({ "rightLost": { "from": false, "to": true } }),
            };
            self.record(&mut *connection, actor, event).await?;
        }
        Ok(())
    }

    /// Locks a request the reader may see. `None` means it ran out of time just now,
    /// which this records: commit, then say so.
    async fn hold(
        &self,
        tx: &mut StaffTx,
        access: &Access,
        user: UserId,
        id: Uuid,
    ) -> Result<Option<Held>, StaffError> {
        let row = sqlx::query!(
            "SELECT kind, target_id, change, reason, requested_by, status, decided_by, wait_until,
                    expires_at
               FROM approval_requests WHERE id = $1 FOR UPDATE",
            id,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(StaffError::NotFound)?;
        let reviewer = access.permissions.contains(&Permission::ApprovalsReview);
        if !reviewer && row.requested_by != user.0 {
            return Err(StaffError::NotFound);
        }
        let held = Held {
            kind: Kind::from_key(&row.kind),
            target_id: row.target_id,
            change: row.change,
            reason: row.reason,
            requested_by: row.requested_by,
            status: Status::from_key(&row.status),
            decided_by: row.decided_by,
            wait_until: row.wait_until,
            expires_at: row.expires_at,
        };
        let now = self.clock.now();
        if held.status.is_open() && held.expires_at <= now {
            sqlx::query!(
                "UPDATE approval_requests SET status = 'expired', updated_at = $2 WHERE id = $1",
                id,
                now,
            )
            .execute(tx.connection())
            .await?;
            self.step(tx.connection(), id, None, "expired", None)
                .await?;
            return Ok(None);
        }
        Ok(Some(held))
    }
}

/// Whether anyone but the person who asked, and the member a change is about, holds
/// both rights a decision needs, and may act as staff now.
async fn others_may_approve(
    connection: &mut PgConnection,
    requested_by: Uuid,
    target: Option<Uuid>,
    kind: Kind,
) -> Result<bool, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT h.user_id AS "user_id!", h.role AS "role!" FROM staff_role_holders() h
             JOIN users u ON u.id = h.user_id
            WHERE h.user_id <> $1 AND h.user_id IS DISTINCT FROM $2 AND u.status = 'active'
              AND NOT EXISTS (SELECT 1 FROM staff_suspensions s WHERE s.user_id = h.user_id)"#,
        requested_by,
        target,
    )
    .fetch_all(connection)
    .await?;
    let mut people: HashMap<Uuid, Vec<Role>> = HashMap::new();
    for row in rows {
        if let Some(role) = Role::ALL.into_iter().find(|role| role.key() == row.role) {
            people.entry(row.user_id).or_default().push(role);
        }
    }
    let holds = |roles: &[Role], permission| roles.iter().any(|role| role.allows(permission));
    Ok(people
        .values()
        .any(|roles| holds(roles, Permission::ApprovalsReview) && holds(roles, kind.decision())))
}

/// What the reader may do with a request now, as the steps above will check it.
fn allowed(
    access: &Access,
    kind: Option<Kind>,
    request: &Request,
    decided: bool,
    now: OffsetDateTime,
) -> Vec<Allowed> {
    let Some(kind) = kind else { return Vec::new() };
    let may_change = access.permissions.contains(&kind.permission());
    let reviews = access.permissions.contains(&kind.decision())
        && access.permissions.contains(&Permission::ApprovalsReview);
    let mut allowed = Vec::new();
    match request.status {
        Status::Pending => {
            let alone_and_waited = request.single_approver && now >= request.wait_until;
            if reviews && (!request.mine || alone_and_waited) {
                allowed.push(Allowed::Approve);
            }
            if reviews && !request.mine {
                allowed.extend([Allowed::Reject, Allowed::Return]);
            }
            if request.mine {
                allowed.push(Allowed::Cancel);
            }
        }
        Status::Returned if request.mine => {
            if may_change && kind.resubmits() {
                allowed.push(Allowed::Resubmit);
            }
            allowed.push(Allowed::Cancel);
        }
        Status::Approved if may_change && (request.mine || decided) => {
            allowed.push(Allowed::CarryOut);
        }
        _ => {}
    }
    allowed
}
