//! What only an owner does: hand over the workspace, archive it, open it again, and
//! close it.

use tickevents_audit::{Changes, record};
use tickevents_core::id::TenantId;
use tickevents_limits::Quota;
use tickevents_tenancy::TenantTx;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    Actor, DefaultRole, Grant, Need, Right, RoleId, WorkspaceError, Workspaces, access::Access,
    access::remove, notice::Notice,
};

/// How long an offer can be accepted.
pub const OFFERED: Duration = Duration::days(7);

/// Each offer sends an email.
const OFFER: Quota = Quota {
    scope: "ownership.offer",
    limit: 10,
    per: Duration::DAY,
};

/// An open offer, for an owner or the member it was made to.
#[derive(Debug)]
pub struct Offer {
    pub id: Uuid,
    pub from: String,
    pub to: String,
    pub to_membership: Uuid,
    /// Whether the one who offers remains an owner too.
    pub stays: bool,
    pub expires_at: OffsetDateTime,
}

/// A change of state that an owner may make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    /// Read only from now on.
    Archive,
    /// Out of the archive.
    Reopen,
    /// For good. Nobody gets in any more, and the data stays for its time.
    Close,
}

impl Move {
    fn to(self) -> &'static str {
        match self {
            Self::Archive => "archived",
            Self::Reopen => "active",
            Self::Close => "closed",
        }
    }

    /// The states it starts from. The database has the same list.
    fn from(self) -> &'static [&'static str] {
        match self {
            Self::Archive => &["active"],
            Self::Reopen => &["archived"],
            Self::Close => &["draft", "pending_verification", "active", "archived"],
        }
    }

    fn action(self) -> &'static str {
        match self {
            Self::Archive => "workspace.archived",
            Self::Reopen => "workspace.reopened",
            Self::Close => "workspace.closed",
        }
    }
}

impl Workspaces {
    /// The open offer, if this person is part of it.
    pub async fn offer(
        &self,
        actor: Actor,
        tenant: TenantId,
    ) -> Result<Option<Offer>, WorkspaceError> {
        let (mut tx, own) = self.open(actor, tenant, Need::Membership).await?;
        let membership = tx.membership();
        let offer = sqlx::query!(
            r#"SELECT o.id, o.to_membership_id, o.stays, o.expires_at,
                      member_name(f.status, f.former_name, fu.display_name, fu.first_name, fu.last_name) AS from_name, member_name(t.status, t.former_name, tu.display_name, tu.first_name, tu.last_name) AS to_name
                 FROM ownership_offers o
                 JOIN memberships f ON f.id = o.from_membership_id
                 LEFT JOIN users fu ON fu.id = f.user_id
                 JOIN memberships t ON t.id = o.to_membership_id
                 LEFT JOIN users tu ON tu.id = t.user_id
                WHERE o.status = 'pending' AND o.expires_at > $1
                  AND ($2 OR o.to_membership_id = $3)"#,
            self.clock.now(),
            own.is_owner(),
            membership,
        )
        .fetch_optional(tx.connection())
        .await?;
        Ok(offer.map(|row| Offer {
            id: row.id,
            from: row.from_name.unwrap_or_default(),
            to: row.to_name.unwrap_or_default(),
            to_membership: row.to_membership_id,
            stays: row.stays,
            expires_at: row.expires_at,
        }))
    }

    /// Offers ownership to an active member. Takes the place of an earlier offer.
    pub async fn offer_ownership(
        &self,
        actor: Actor,
        tenant: TenantId,
        to: Uuid,
        stays: bool,
    ) -> Result<Uuid, WorkspaceError> {
        // Opened twice: whoever may not do this hears that first, and no transaction
        // waits while the attempt is counted.
        self.open_as_owner(actor, tenant).await?;
        self.use_quota(OFFER, &actor.user.0.to_string()).await?;
        let mut tx = self.open_as_owner(actor, tenant).await?;
        lock_workspace(&mut tx).await?;
        let access = match self.access_of(&mut tx, to).await {
            Err(WorkspaceError::NotFound) => {
                return Err(WorkspaceError::Invalid(vec![("membershipId", "NOT_VALID")]));
            }
            other => other?,
        };
        if access.is_owner() {
            return Err(WorkspaceError::Invalid(vec![("membershipId", "IS_OWNER")]));
        }
        sqlx::query!(
            "UPDATE ownership_offers SET status = 'withdrawn', updated_at = now()
              WHERE status = 'pending'",
        )
        .execute(tx.connection())
        .await?;
        let (id, from) = (self.ids.next_id(), tx.membership());
        sqlx::query!(
            "INSERT INTO ownership_offers
                 (id, tenant_id, from_membership_id, to_membership_id, stays, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
            id,
            tenant.0,
            from,
            to,
            stays,
            self.clock.now() + OFFERED,
        )
        .execute(tx.connection())
        .await?;
        let changes = Changes::none().field("stays", None::<bool>, stays);
        let event = self.event(actor, "ownership.offered", ("membership", to), changes);
        record(&mut tx, event).await?;
        self.notify(&mut tx, actor, Notice::OwnershipOffered { membership: to })
            .await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Makes the member an owner. The one who offered must still be one, and becomes
    /// an administrator unless they said that they stay.
    pub async fn accept_ownership(
        &self,
        actor: Actor,
        tenant: TenantId,
        offer: Uuid,
    ) -> Result<(), WorkspaceError> {
        let (mut tx, _) = self.open(actor, tenant, Need::Membership).await?;
        if tx.is_read_only() {
            return Err(WorkspaceError::ReadOnly);
        }
        lock_workspace(&mut tx).await?;
        let to = tx.membership();
        let found = sqlx::query!(
            "SELECT from_membership_id, stays FROM ownership_offers
              WHERE id = $1 AND to_membership_id = $2 AND status = 'pending' AND expires_at > $3
                FOR UPDATE",
            offer,
            to,
            self.clock.now(),
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(WorkspaceError::NotFound)?;
        if !actor.confirmed {
            return Err(WorkspaceError::NotConfirmed);
        }
        let from = found.from_membership_id;
        if !self.access_of(&mut tx, from).await?.is_owner() {
            return Err(WorkspaceError::NotFound);
        }
        self.access_of(&mut tx, to).await?;
        let owners = owners(&mut tx).await?;

        self.give_role(&mut tx, to, DefaultRole::Owner).await?;
        if !found.stays {
            let owner = Right::Role(RoleId::Default(DefaultRole::Owner));
            remove(&mut tx, from, owner).await?;
            self.give_role(&mut tx, from, DefaultRole::Administrator)
                .await?;
        }
        sqlx::query!(
            "UPDATE memberships SET access_version = access_version + 1, updated_at = now()
              WHERE id = ANY ($1)",
            &[from, to][..],
        )
        .execute(tx.connection())
        .await?;
        end_offer(&mut tx, offer, "accepted").await?;
        let changes = Changes::none()
            .field("from", None::<&str>, from.to_string())
            .field("stays", None::<bool>, found.stays);
        let event = self.event(actor, "ownership.transferred", ("membership", to), changes);
        record(&mut tx, event).await?;
        self.notify(&mut tx, actor, Notice::OwnershipTaken { membership: to })
            .await?;
        for membership in owners {
            self.notify(&mut tx, actor, Notice::OwnerAdded { membership })
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Takes the offer back, or turns it down. Either ends it.
    pub async fn end_ownership_offer(
        &self,
        actor: Actor,
        tenant: TenantId,
        offer: Uuid,
    ) -> Result<(), WorkspaceError> {
        let (mut tx, own) = self.open(actor, tenant, Need::Membership).await?;
        if tx.is_read_only() {
            return Err(WorkspaceError::ReadOnly);
        }
        let to = sqlx::query_scalar!(
            "SELECT to_membership_id FROM ownership_offers
              WHERE id = $1 AND status = 'pending' FOR UPDATE",
            offer,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(WorkspaceError::NotFound)?;
        let (status, action) = if to == tx.membership() {
            ("declined", "ownership.declined")
        } else if own.is_owner() {
            ("withdrawn", "ownership.withdrawn")
        } else {
            return Err(WorkspaceError::NotFound);
        };
        end_offer(&mut tx, offer, status).await?;
        let event = self.event(actor, action, ("membership", to), Changes::none());
        record(&mut tx, event).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Moves the workspace to another state. `version` is the one that was read.
    pub async fn change_state(
        &self,
        actor: Actor,
        tenant: TenantId,
        version: i32,
        to: Move,
    ) -> Result<(), WorkspaceError> {
        // Not `open`, which makes an archived workspace read only.
        let tx = TenantTx::begin_even_archived(&self.pool, actor.user, tenant).await?;
        let mut tx = self.as_owner(actor, tx).await?;
        let old = sqlx::query!(
            "SELECT status, version FROM tenants WHERE id = $1 FOR UPDATE",
            tenant.0,
        )
        .fetch_one(tx.connection())
        .await?;
        if old.version != version {
            return Err(WorkspaceError::Stale);
        }
        if !to.from().contains(&old.status.as_str()) {
            return Err(WorkspaceError::WrongState);
        }
        sqlx::query!(
            "UPDATE tenants SET status = $2, version = version + 1, updated_at = now() WHERE id = $1",
            tenant.0,
            to.to(),
        )
        .execute(tx.connection())
        .await?;
        let changes = Changes::none().field("status", old.status, to.to());
        let event = self.event(actor, to.action(), ("workspace", tenant.0), changes);
        record(&mut tx, event).await?;
        if to == Move::Close {
            for membership in owners(&mut tx).await? {
                self.notify(&mut tx, actor, Notice::WorkspaceClosed { membership })
                    .await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }

    async fn open_as_owner(
        &self,
        actor: Actor,
        tenant: TenantId,
    ) -> Result<TenantTx, WorkspaceError> {
        let tx = TenantTx::begin(&self.pool, actor.user, tenant).await?;
        let read_only = tx.is_read_only();
        let tx = self.as_owner(actor, tx).await?;
        if read_only {
            return Err(WorkspaceError::ReadOnly);
        }
        Ok(tx)
    }

    /// Goes on only for an owner who has shown who they are.
    async fn as_owner(&self, actor: Actor, tx: TenantTx) -> Result<TenantTx, WorkspaceError> {
        let (tx, own) = self.enter(actor, tx).await?;
        if !own.is_owner() {
            return Err(WorkspaceError::NotAllowed);
        }
        if !actor.confirmed {
            return Err(WorkspaceError::NotConfirmed);
        }
        Ok(tx)
    }

    /// What an active member has. Holds them still, so that they are not suspended or
    /// removed while ownership moves.
    async fn access_of(
        &self,
        tx: &mut TenantTx,
        membership: Uuid,
    ) -> Result<Access, WorkspaceError> {
        sqlx::query_scalar!(
            "SELECT m.id FROM memberships m JOIN users u ON u.id = m.user_id
              WHERE m.id = $1 AND m.status = 'active' AND u.status = 'active'
                FOR UPDATE OF m",
            membership,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(WorkspaceError::NotFound)?;
        Ok(Access::load(tx.connection(), membership, self.clock.now()).await?)
    }

    /// Without an end, whatever they had before.
    async fn give_role(
        &self,
        tx: &mut TenantTx,
        membership: Uuid,
        role: DefaultRole,
    ) -> Result<(), sqlx::Error> {
        let right = Right::Role(RoleId::Default(role));
        remove(tx, membership, right).await?;
        self.add(tx, membership, &Grant { right, until: None })
            .await
    }
}

/// Held by everything that changes who owns the workspace, so that those follow each
/// other and an owner always remains. Not a lock on the key: whoever holds a member
/// and then writes a record that names the workspace would wait for this one, and
/// this one for them.
pub(crate) async fn lock_workspace(tx: &mut TenantTx) -> Result<(), sqlx::Error> {
    let tenant = tx.tenant().0;
    sqlx::query_scalar!(
        "SELECT id FROM tenants WHERE id = $1 FOR NO KEY UPDATE",
        tenant
    )
    .fetch_one(tx.connection())
    .await?;
    Ok(())
}

/// The memberships of everyone who owns the workspace now.
pub(crate) async fn owners(tx: &mut TenantTx) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT m.id FROM membership_roles r
           JOIN memberships m ON m.tenant_id = r.tenant_id AND m.id = r.membership_id
           JOIN users u ON u.id = m.user_id
          WHERE r.role = 'owner' AND m.status = 'active' AND u.status = 'active'",
    )
    .fetch_all(tx.connection())
    .await
}

async fn end_offer(tx: &mut TenantTx, offer: Uuid, status: &str) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE ownership_offers SET status = $2, updated_at = now() WHERE id = $1",
        offer,
        status,
    )
    .execute(tx.connection())
    .await?;
    Ok(())
}
