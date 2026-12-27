//! Inviting people to the staff (D-192, D-193).
//!
//! Someone with `platform.staff.manage` invites an address with roles and a reason. An
//! invitation that offers a role of D-193 first waits for a second person, as a request
//! (ADR 0008); any other goes out at once. The link in the email is not enough to get
//! in: whoever opens it must be signed in with the invited address, confirmed, with
//! two-step sign-in, on an account that never belonged to a workspace (D-140).

use std::collections::BTreeSet;

use serde_json::json;
use sqlx::PgConnection;
use tickevents_accounts::notice::{self as account_notice, Notice as AccountNotice};
use tickevents_audit::{AccountEvent, Changes, record_for_account};
use tickevents_core::id::UserId;
use tickevents_email::Address;
use tickevents_limits::{Decision, Quota};
use tickevents_tenancy::{AccessError, LookupTx};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    Actor, Event, PAGE, Permission, Role, Staff, StaffError,
    approval::{Kind, NewRequest},
    notice::{self, Notice},
    typed,
};

/// How long the link of an invitation works, from when its email goes out.
pub const INVITED: Duration = Duration::days(7);

/// What approval requests and history call an invitation.
pub(crate) const TARGET: &str = "staff_invitation";

/// Invitations one person sends.
const SEND: Quota = Quota {
    scope: "staff_invitation.person",
    limit: 50,
    per: Duration::DAY,
};
/// Of those, how many reach the same address, and how often one is sent again.
const SEND_TO_ONE: Quota = Quota {
    scope: "staff_invitation.email",
    limit: 5,
    per: Duration::DAY,
};
/// Opening and accepting links. They cannot be guessed; this limits the work caused.
const OPEN: Quota = Quota {
    scope: "staff_invitation.open",
    limit: 300,
    per: Duration::HOUR,
};

#[derive(Debug)]
pub struct NewInvitation {
    pub email: String,
    /// Keys of staff roles.
    pub roles: Vec<String>,
    pub reason: Option<String>,
}

/// What became of an invitation that was just made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invited {
    /// Its email is on the way.
    Sent(Uuid),
    /// It offers a role of D-193 and waits for this request.
    Requested { invitation: Uuid, request: Uuid },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvitationStatus {
    /// Its request is still open. No email went out.
    AwaitingApproval,
    /// Its request ended without being carried out. Nothing was sent.
    NotApproved,
    /// Sent, and the link works.
    Pending,
    /// Sent, and the link no longer works.
    Expired,
    Accepted,
    Withdrawn,
}

impl InvitationStatus {
    pub fn key(self) -> &'static str {
        match self {
            Self::AwaitingApproval => "awaiting_approval",
            Self::NotApproved => "not_approved",
            Self::Pending => "pending",
            Self::Expired => "expired",
            Self::Accepted => "accepted",
            Self::Withdrawn => "withdrawn",
        }
    }

    fn from_key(key: &str) -> Self {
        [
            Self::AwaitingApproval,
            Self::NotApproved,
            Self::Pending,
            Self::Expired,
            Self::Accepted,
            Self::Withdrawn,
        ]
        .into_iter()
        .find(|status| status.key() == key)
        .unwrap_or(Self::Withdrawn)
    }
}

/// A step the reader may take now. The API checks it again when they take it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvitationStep {
    Resend,
    Withdraw,
}

impl InvitationStep {
    pub fn key(self) -> &'static str {
        match self {
            Self::Resend => "resend",
            Self::Withdraw => "withdraw",
        }
    }
}

/// An invitation, for staff who may read the register.
#[derive(Debug)]
pub struct Invitation {
    pub id: Uuid,
    pub email: String,
    /// In the order of [`Role::ALL`].
    pub roles: Vec<Role>,
    pub status: InvitationStatus,
    pub invited_by: Option<String>,
    pub reason: String,
    /// The request it waited or waits for, if it offers a role of D-193.
    pub request: Option<Uuid>,
    pub sent_at: Option<OffsetDateTime>,
    pub expires_at: Option<OffsetDateTime>,
    /// The staff account it made.
    pub accepted_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub allowed: Vec<InvitationStep>,
}

/// An invitation, for whoever holds its link.
#[derive(Debug)]
pub struct OpenInvitation {
    /// The address an account needs to accept it.
    pub email: String,
    pub roles: Vec<Role>,
    pub expires_at: OffsetDateTime,
}

/// Someone accepting an invitation, with the session they do it in, which stays.
#[derive(Debug, Clone, Copy)]
pub struct Accepting {
    pub user: UserId,
    pub session: Uuid,
    pub request_id: Option<Uuid>,
}

/// Saves what the link of an email holds, in a staff transaction of whoever sent or
/// approved it, and answers the invited address. Nothing if the invitation can no
/// longer be accepted: then no email is needed either.
pub async fn add_link(
    connection: &mut PgConnection,
    invitation: Uuid,
    hash: &[u8; 32],
    id: Uuid,
    now: OffsetDateTime,
) -> Result<Option<(String, OffsetDateTime)>, sqlx::Error> {
    // Locked, so that it is not withdrawn at this moment and leaves the link behind.
    let found = sqlx::query!(
        r#"SELECT email, expires_at AS "expires_at!" FROM staff_invitations
            WHERE id = $1 AND status = 'pending' AND expires_at > $2 FOR UPDATE"#,
        invitation,
        now,
    )
    .fetch_optional(&mut *connection)
    .await?;
    let Some(found) = found else {
        return Ok(None);
    };
    sqlx::query!(
        "INSERT INTO staff_invitation_links (id, invitation_id, secret_hash, created_at)
         VALUES ($1, $2, $3, $4)",
        id,
        invitation,
        &hash[..],
        now,
    )
    .execute(connection)
    .await?;
    Ok(Some((found.email, found.expires_at)))
}

pub(crate) fn keys(roles: &[Role]) -> Vec<&'static str> {
    roles.iter().map(|role| role.key()).collect()
}

/// In the order of [`Role::ALL`]; unknown keys are left out.
pub(crate) fn known(keys: &[String]) -> Vec<Role> {
    Role::ALL
        .into_iter()
        .filter(|role| keys.iter().any(|key| key == role.key()))
        .collect()
}

impl Staff {
    /// Invites an address. A role of D-193 makes it a request for a second person;
    /// only a platform owner offers the owner role. Needs a confirmed identity.
    pub async fn invite(&self, actor: Actor, new: NewInvitation) -> Result<Invited, StaffError> {
        // Opened twice: whoever may not invite hears that first, and no transaction
        // waits while the attempt is counted.
        let (_, access) = self.open(actor.user, Some(Permission::StaffManage)).await?;
        actor.must_be_confirmed()?;
        let email = new.email.trim();
        let mut problems = Vec::new();
        if email.parse::<Address>().is_err() {
            problems.push(("email", "NOT_VALID"));
        }
        let wanted: BTreeSet<&str> = new.roles.iter().map(String::as_str).collect();
        let roles = known(&new.roles);
        if roles.is_empty() {
            problems.push(("roles", "REQUIRED"));
        } else if roles.len() != wanted.len() {
            problems.push(("roles", "NOT_VALID"));
        }
        let reason = match typed("reason", new.reason.as_deref(), true) {
            Ok(reason) => reason.unwrap_or_default(),
            Err(StaffError::Invalid(mut more)) => {
                problems.append(&mut more);
                ""
            }
            Err(error) => return Err(error),
        };
        if !problems.is_empty() {
            return Err(StaffError::Invalid(problems));
        }
        if roles.contains(&Role::PlatformOwner) && !access.roles.contains(&Role::PlatformOwner) {
            return Err(StaffError::NotAllowed);
        }
        self.count_sending(actor, &email.to_lowercase()).await?;

        let (mut tx, _) = self.open(actor.user, Some(Permission::StaffManage)).await?;
        // Two invitations to one address at once would both find none. Held until the
        // transaction ends.
        sqlx::query!(
            "SELECT pg_advisory_xact_lock(hashtextextended('staff_invitation ' || lower($1), 0))",
            email,
        )
        .fetch_one(tx.connection())
        .await?;
        // Staff see each other's accounts and nobody else's, so this tells nothing
        // about whether the address has an account.
        let staff = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM users WHERE is_staff AND lower(email) = lower($1))
                   AS "found!""#,
            email,
        )
        .fetch_one(tx.connection())
        .await?;
        if staff {
            return Err(StaffError::Invalid(vec![("email", "ALREADY_STAFF")]));
        }
        let now = self.clock.now();
        let open = sqlx::query_scalar!(
            r#"SELECT EXISTS (
                   SELECT 1 FROM staff_invitations i
                    WHERE lower(i.email) = lower($1)
                      AND ((i.status = 'pending' AND i.expires_at > $2)
                           OR (i.status = 'awaiting_approval' AND EXISTS (
                                   SELECT 1 FROM approval_requests r
                                    WHERE r.target_kind = $3 AND r.target_id = i.id
                                      AND r.status IN ('pending', 'returned', 'approved')
                                      AND r.expires_at > $2)))) AS "found!""#,
            email,
            now,
            TARGET,
        )
        .fetch_one(tx.connection())
        .await?;
        if open {
            return Err(StaffError::Invalid(vec![("email", "ALREADY_INVITED")]));
        }

        let second = roles.iter().any(|role| role.needs_second_person());
        let id = self.ids.next_id();
        let (status, sent_at, expires_at) = if second {
            ("awaiting_approval", None, None)
        } else {
            ("pending", Some(now), Some(now + INVITED))
        };
        sqlx::query!(
            "INSERT INTO staff_invitations
                 (id, email, invited_by, reason, status, sent_at, expires_at, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8)",
            id,
            email,
            actor.user.0,
            reason,
            status,
            sent_at,
            expires_at,
            now,
        )
        .execute(tx.connection())
        .await?;
        for role in &roles {
            sqlx::query!(
                "INSERT INTO staff_invitation_roles (invitation_id, role) VALUES ($1, $2)",
                id,
                role.key(),
            )
            .execute(tx.connection())
            .await?;
        }
        // The address stays out of the trail. The invitation has it.
        let event = Event {
            action: "staff.invited",
            target_kind: TARGET,
            target_id: id,
            reason: Some(reason),
            changes: json!({ "roles": { "from": [], "to": keys(&roles) } }),
        };
        self.record(tx.connection(), actor, event).await?;
        let invited = if second {
            let request = NewRequest {
                kind: Kind::StaffInvite,
                target_kind: TARGET,
                target_id: id,
                change: json!({ "email": email, "roles": keys(&roles) }),
                reason,
            };
            let request = self.ask(&mut tx, actor, request).await?;
            Invited::Requested {
                invitation: id,
                request,
            }
        } else {
            self.send(tx.connection(), actor, id).await?;
            Invited::Sent(id)
        };
        tx.commit().await?;
        Ok(invited)
    }

    /// Queues the email. The worker makes the link, as whoever queued it.
    async fn send(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        invitation: Uuid,
    ) -> Result<(), sqlx::Error> {
        let notice = Notice::Invitation { invitation };
        let (id, now) = (self.ids.next_id(), self.clock.now());
        notice::queue(connection, notice, id, now, actor.request_id).await
    }

    /// Sends an approved invitation, once: the step that carrying out its request
    /// takes. False when it is no longer waiting, such as after it was withdrawn.
    pub(crate) async fn release(
        &self,
        connection: &mut PgConnection,
        actor: Actor,
        invitation: Uuid,
    ) -> Result<bool, sqlx::Error> {
        let now = self.clock.now();
        let released = sqlx::query!(
            "UPDATE staff_invitations
                SET status = 'pending', sent_at = $2, expires_at = $3, updated_at = $2
              WHERE id = $1 AND status = 'awaiting_approval'",
            invitation,
            now,
            now + INVITED,
        )
        .execute(&mut *connection)
        .await?;
        if released.rows_affected() == 0 {
            return Ok(false);
        }
        let event = Event {
            action: "staff.invitation_sent",
            target_kind: TARGET,
            target_id: invitation,
            reason: None,
            changes: json!({}),
        };
        self.record(&mut *connection, actor, event).await?;
        self.send(connection, actor, invitation).await?;
        Ok(true)
    }

    /// The newest first, 50 at a time. `before` is the last one already seen.
    pub async fn invitations(
        &self,
        user: UserId,
        before: Option<Uuid>,
    ) -> Result<Vec<Invitation>, StaffError> {
        let (mut tx, access) = self.open(user, Some(Permission::StaffRead)).await?;
        let manages = access.permissions.contains(&Permission::StaffManage);
        let now = self.clock.now();
        let rows = sqlx::query!(
            r#"SELECT i.id, i.email, i.reason, i.status, i.sent_at, i.expires_at,
                      i.accepted_by, i.created_at, r.id AS "request?",
                      r.status IN ('pending', 'returned', 'approved') AND r.expires_at > $1
                          AS "request_open?",
                      person_name(u.display_name, u.first_name, u.last_name) AS invited_by,
                      coalesce(array_agg(x.role ORDER BY x.role), '{}') AS "roles!: Vec<String>"
                 FROM staff_invitations i
                 LEFT JOIN users u ON u.id = i.invited_by
                 LEFT JOIN approval_requests r ON r.target_kind = $2 AND r.target_id = i.id
                 LEFT JOIN staff_invitation_roles x ON x.invitation_id = i.id
                WHERE $3::uuid IS NULL OR (i.created_at, i.id) <
                      (SELECT created_at, id FROM staff_invitations WHERE id = $3)
                GROUP BY i.id, r.id, u.id
                ORDER BY i.created_at DESC, i.id DESC LIMIT $4"#,
            now,
            TARGET,
            before,
            i64::try_from(PAGE).unwrap_or(i64::MAX),
        )
        .fetch_all(tx.connection())
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let status = match row.status.as_str() {
                    "awaiting_approval" if row.request_open == Some(true) => {
                        InvitationStatus::AwaitingApproval
                    }
                    "awaiting_approval" => InvitationStatus::NotApproved,
                    "pending" if row.expires_at.is_some_and(|at| at > now) => {
                        InvitationStatus::Pending
                    }
                    "pending" => InvitationStatus::Expired,
                    other => InvitationStatus::from_key(other),
                };
                let allowed = if manages && status == InvitationStatus::Pending {
                    vec![InvitationStep::Resend, InvitationStep::Withdraw]
                } else {
                    Vec::new()
                };
                Invitation {
                    id: row.id,
                    email: row.email,
                    roles: known(&row.roles),
                    status,
                    invited_by: row.invited_by,
                    reason: row.reason,
                    request: row.request,
                    sent_at: row.sent_at,
                    expires_at: row.expires_at,
                    accepted_by: row.accepted_by,
                    created_at: row.created_at,
                    allowed,
                }
            })
            .collect())
    }

    /// Sends a waiting invitation again, with a new link. The old one stops working;
    /// the time it may be accepted stays as it was.
    pub async fn resend_invitation(&self, actor: Actor, id: Uuid) -> Result<(), StaffError> {
        self.open(actor.user, Some(Permission::StaffManage)).await?;
        self.count_sending(actor, &id.to_string()).await?;
        let (mut tx, _) = self.open(actor.user, Some(Permission::StaffManage)).await?;
        let now = self.clock.now();
        let pending = hold(tx.connection(), id).await?;
        if pending.is_none_or(|expires_at| expires_at <= now) {
            return Err(StaffError::Stale);
        }
        drop_links(tx.connection(), id).await?;
        let event = Event {
            action: "staff.invitation_resent",
            target_kind: TARGET,
            target_id: id,
            reason: None,
            changes: json!({}),
        };
        self.record(tx.connection(), actor, event).await?;
        self.send(tx.connection(), actor, id).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Withdraws a sent invitation. Its link stops working at once. One that waits for
    /// approval ends with its request instead.
    pub async fn withdraw_invitation(&self, actor: Actor, id: Uuid) -> Result<(), StaffError> {
        let (mut tx, _) = self.open(actor.user, Some(Permission::StaffManage)).await?;
        if hold(tx.connection(), id).await?.is_none() {
            return Err(StaffError::Stale);
        }
        sqlx::query!(
            "UPDATE staff_invitations SET status = 'withdrawn', updated_at = $2 WHERE id = $1",
            id,
            self.clock.now(),
        )
        .execute(tx.connection())
        .await?;
        drop_links(tx.connection(), id).await?;
        let event = Event {
            action: "staff.invitation_withdrawn",
            target_kind: TARGET,
            target_id: id,
            reason: None,
            changes: json!({ "status": { "from": "pending", "to": "withdrawn" } }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn count_sending(&self, actor: Actor, to: &str) -> Result<(), StaffError> {
        let person = actor.user.0;
        self.use_quota(SEND, &person.to_string()).await?;
        self.use_quota(SEND_TO_ONE, &format!("{person} {to}")).await
    }

    pub(crate) async fn use_quota(&self, quota: Quota, subject: &str) -> Result<(), StaffError> {
        match self.limiter.take(quota, subject, self.clock.now()).await? {
            Decision::Allowed => Ok(()),
            Decision::Refused { retry_after } => Err(StaffError::TooMany(retry_after)),
        }
    }

    /// What a link offers, for whoever holds it, signed in or not. `address` is the
    /// network address it is asked from.
    pub async fn open_invitation(
        &self,
        address: &str,
        link: &[u8; 32],
    ) -> Result<OpenInvitation, StaffError> {
        self.use_quota(OPEN, address).await?;
        let mut tx = LookupTx::secret(&self.pool, link).await?;
        let found = sqlx::query!(
            r#"SELECT i.email, i.expires_at AS "expires_at!",
                      coalesce(array_agg(x.role), '{}') AS "roles!: Vec<String>"
                 FROM staff_invitations i
                 LEFT JOIN staff_invitation_roles x ON x.invitation_id = i.id
                WHERE i.id = linked_staff_invitation() AND i.status = 'pending'
                  AND i.expires_at > $1
                GROUP BY i.id"#,
            self.clock.now(),
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(StaffError::LinkNotValid)?;
        Ok(OpenInvitation {
            email: found.email,
            roles: known(&found.roles),
            expires_at: found.expires_at,
        })
    }

    /// Joins the staff with the roles offered. The person must have the invited
    /// address, confirmed, as their own, two-step sign-in, and an account that never
    /// belonged to a workspace. Their other sessions end; this one stays.
    pub async fn accept_invitation(
        &self,
        who: Accepting,
        link: &[u8; 32],
    ) -> Result<(), StaffError> {
        self.use_quota(OPEN, &who.user.0.to_string()).await?;
        let user = who.user;
        let tx = LookupTx::secret(&self.pool, link).await?;
        let mut tx = tx.into_user(user).await?;
        let now = self.clock.now();
        let invitation = sqlx::query!(
            "SELECT id, email FROM staff_invitations
              WHERE id = linked_staff_invitation() AND status = 'pending' AND expires_at > $1
                FOR UPDATE",
            now,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(StaffError::LinkNotValid)?;
        // Held still, so that a sign-in or a change of the second step comes before or after.
        let account = sqlx::query!(
            r#"SELECT lower(email) = lower($2) AND status = 'active'
                      AND email_verified_at IS NOT NULL AS "own!",
                      has_second_step, is_staff
                 FROM users WHERE id = $1 FOR UPDATE"#,
            user.0,
            invitation.email,
        )
        .fetch_one(tx.connection())
        .await?;
        if account.is_staff {
            return Err(StaffError::StaffAccount);
        }
        if !account.own {
            return Err(StaffError::OtherAddress);
        }
        if !account.has_second_step {
            return Err(StaffError::SecondStepRequired);
        }
        sqlx::query!(
            "UPDATE staff_invitations
                SET status = 'accepted', accepted_by = $2, accepted_at = $3, updated_at = $3
              WHERE id = $1",
            invitation.id,
            user.0,
            now,
        )
        .execute(tx.connection())
        .await?;
        sqlx::query!(
            "UPDATE users SET is_staff = true, updated_at = now() WHERE id = $1",
            user.0,
        )
        .execute(tx.connection())
        .await
        .map_err(|error| {
            let constraint = error.as_database_error().and_then(|e| e.constraint());
            if constraint == Some("memberships_not_staff_fkey") {
                StaffError::WorkspaceAccount
            } else {
                error.into()
            }
        })?;
        let offered = sqlx::query_scalar!(
            "SELECT role FROM staff_invitation_roles WHERE invitation_id = $1",
            invitation.id,
        )
        .fetch_all(tx.connection())
        .await?;
        let roles = known(&offered);
        for role in &roles {
            sqlx::query!(
                "INSERT INTO staff_roles (user_id, role) VALUES ($1, $2)",
                user.0,
                role.key(),
            )
            .execute(tx.connection())
            .await?;
        }
        // The next session follows the rules for staff from its start.
        sqlx::query!(
            "DELETE FROM sessions WHERE user_id = $1 AND id <> $2",
            user.0,
            who.session,
        )
        .execute(tx.connection())
        .await?;
        let event = AccountEvent {
            id: self.ids.next_id(),
            action: "account.became_staff",
            changes: Changes::none(),
            browser: None,
            system: None,
            request_id: who.request_id,
        };
        record_for_account(&mut tx, event).await?;
        let (id, now) = (self.ids.next_id(), self.clock.now());
        account_notice::queue(
            tx.connection(),
            AccountNotice::JoinedStaff,
            id,
            now,
            who.request_id,
        )
        .await?;

        let mut tx = tx.into_staff().await.map_err(|error| match error {
            AccessError::Database(error) => StaffError::Database(error),
            AccessError::NotFound | AccessError::Staff => StaffError::LinkNotValid,
        })?;
        drop_links(tx.connection(), invitation.id).await?;
        let actor = Actor {
            user,
            confirmed: false,
            request_id: who.request_id,
        };
        let event = Event {
            action: "staff.joined",
            target_kind: "user",
            target_id: user.0,
            reason: None,
            changes: json!({
                "roles": { "from": [], "to": keys(&roles) },
                "invitation": { "from": null, "to": invitation.id },
            }),
        };
        self.record(tx.connection(), actor, event).await?;
        tx.commit().await?;
        Ok(())
    }
}

/// Locks an invitation and answers when it expires, if it was sent and nobody has
/// accepted or withdrawn it.
async fn hold(
    connection: &mut PgConnection,
    id: Uuid,
) -> Result<Option<OffsetDateTime>, StaffError> {
    let row = sqlx::query!(
        "SELECT status, expires_at FROM staff_invitations WHERE id = $1 FOR UPDATE",
        id,
    )
    .fetch_optional(connection)
    .await?
    .ok_or(StaffError::NotFound)?;
    Ok(row.expires_at.filter(|_| row.status == "pending"))
}

/// Withdraws every open invitation someone sent, or asked to send, when they lose
/// `platform.staff.manage` (D-195). Recorded under the name of whoever took it away.
pub(crate) async fn withdraw_all_from(
    staff: &Staff,
    connection: &mut PgConnection,
    actor: Actor,
    invited_by: Uuid,
) -> Result<(), sqlx::Error> {
    let withdrawn = sqlx::query!(
        r#"UPDATE staff_invitations i SET status = 'withdrawn', updated_at = $2
             FROM staff_invitations old
            WHERE i.id = old.id AND i.invited_by = $1
              AND i.status IN ('pending', 'awaiting_approval')
        RETURNING i.id AS "id!", old.status AS "from!""#,
        invited_by,
        staff.clock.now(),
    )
    .fetch_all(&mut *connection)
    .await?;
    for invitation in withdrawn {
        drop_links(&mut *connection, invitation.id).await?;
        let event = Event {
            action: "staff.invitation_withdrawn",
            target_kind: TARGET,
            target_id: invitation.id,
            reason: None,
            changes: json!({
                "status": { "from": invitation.from, "to": "withdrawn" },
                "rightLost": { "from": false, "to": true },
            }),
        };
        staff.record(&mut *connection, actor, event).await?;
    }
    Ok(())
}

async fn drop_links(connection: &mut PgConnection, invitation: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM staff_invitation_links WHERE invitation_id = $1",
        invitation,
    )
    .execute(connection)
    .await?;
    Ok(())
}
