//! Workspaces, roles and permissions through HTTP, against real PostgreSQL: S-1,
//! S-2 and TEN-2 for every endpoint inside a workspace.

use std::collections::BTreeMap;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_core::{clock::Clock, id::TenantId};
use tickevents_tenancy::{AccessError, TenantTx};
use tickevents_workspaces::{DefaultRole, Permission};
use time::{Duration, format_description::well_known::Rfc3339};
use uuid::Uuid;

use crate::{
    accounts::{PASSWORD, Reply, Site},
    second_step::{app_code, turn_on},
    tenancy::code,
};

/// Who may use an endpoint. Every endpoint of the API is listed here, so adding
/// one without deciding this fails the build (S-2).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Access {
    Public,
    SignedIn,
    Member,
    Owner,
    /// A part in the offer that the address names.
    Offered,
    Needs(Permission),
    /// Those who run Tick'Events itself. `staff.rs` and `approvals.rs` test the refusals.
    PlatformStaff,
}

use Access::{Member, Needs, Offered, Owner, PlatformStaff, Public, SignedIn};

const INSIDE: &str = "/api/v1/workspaces/{workspaceId}";
const LEAVE: &str = "/api/v1/workspaces/{workspaceId}/leave";

const ENDPOINTS: [(&str, &str, Access); 199] = [
    ("get", "/health/live", Public),
    ("get", "/health/ready", Public),
    ("get", "/api/v1/status", Public),
    // Does not exist in production.
    ("get", "/api/v1/system/status", Public),
    ("post", "/api/v1/registrations", Public),
    // Published legal documents are for everyone (D-326).
    ("get", "/api/v1/legal", Public),
    ("get", "/api/v1/legal/{reference}", Public),
    ("get", "/api/v1/legal/{reference}/versions/{number}", Public),
    ("post", "/api/v1/email-verifications", Public),
    ("post", "/api/v1/email-verifications/confirm", Public),
    ("post", "/api/v1/password-resets", Public),
    ("post", "/api/v1/password-resets/confirm", Public),
    ("post", "/api/v1/sessions", Public),
    // A passkey says whose it is; nobody is signed in yet.
    ("post", "/api/v1/passkey-sign-ins", Public),
    ("post", "/api/v1/passkey-sign-ins/confirm", Public),
    // Signing out works without a session too.
    ("delete", "/api/v1/sessions/current", Public),
    ("get", "/api/v1/sessions", SignedIn),
    ("delete", "/api/v1/sessions", SignedIn),
    ("delete", "/api/v1/sessions/others", SignedIn),
    ("delete", "/api/v1/sessions/{id}", SignedIn),
    ("post", "/api/v1/sessions/current/confirm", SignedIn),
    ("post", "/api/v1/sessions/current/passkey", SignedIn),
    ("post", "/api/v1/sessions/current/passkey/confirm", SignedIn),
    ("get", "/api/v1/account", SignedIn),
    ("put", "/api/v1/account", SignedIn),
    ("get", "/api/v1/account/legal", SignedIn),
    ("post", "/api/v1/account/legal/acceptances", SignedIn),
    ("get", "/api/v1/support/cases", SignedIn),
    ("post", "/api/v1/support/cases", SignedIn),
    ("get", "/api/v1/support/cases/{id}", SignedIn),
    ("post", "/api/v1/support/cases/{id}/messages", SignedIn),
    ("post", "/api/v1/support/cases/{id}/close", SignedIn),
    ("post", "/api/v1/account/email", SignedIn),
    ("post", "/api/v1/account/email/confirm", SignedIn),
    ("get", "/api/v1/account/devices", SignedIn),
    ("put", "/api/v1/account/devices/{id}", SignedIn),
    ("delete", "/api/v1/account/devices/{id}", SignedIn),
    ("get", "/api/v1/account/activity", SignedIn),
    ("put", "/api/v1/account/password", SignedIn),
    ("get", "/api/v1/account/second-step", SignedIn),
    ("post", "/api/v1/account/second-step", SignedIn),
    ("delete", "/api/v1/account/second-step", SignedIn),
    ("post", "/api/v1/account/second-step/confirm", SignedIn),
    ("post", "/api/v1/account/recovery-codes", SignedIn),
    ("get", "/api/v1/account/passkeys", SignedIn),
    ("post", "/api/v1/account/passkeys", SignedIn),
    ("post", "/api/v1/account/passkeys/confirm", SignedIn),
    ("put", "/api/v1/account/passkeys/{id}", SignedIn),
    ("delete", "/api/v1/account/passkeys/{id}", SignedIn),
    ("get", "/api/v1/workspaces", SignedIn),
    ("post", "/api/v1/workspaces", SignedIn),
    ("get", "/api/v1/workspaces/{workspaceId}", Member),
    (
        "put",
        "/api/v1/workspaces/{workspaceId}",
        Needs(Permission::SettingsUpdate),
    ),
    (
        "get",
        "/api/v1/workspaces/{workspaceId}/roles",
        Needs(Permission::RolesRead),
    ),
    (
        "post",
        "/api/v1/workspaces/{workspaceId}/roles",
        Needs(Permission::RolesCreate),
    ),
    (
        "put",
        "/api/v1/workspaces/{workspaceId}/roles/{roleId}",
        Needs(Permission::RolesUpdate),
    ),
    (
        "get",
        "/api/v1/workspaces/{workspaceId}/members/{membershipId}/access",
        Needs(Permission::RolesRead),
    ),
    (
        "put",
        "/api/v1/workspaces/{workspaceId}/members/{membershipId}/access",
        Needs(Permission::RolesAssign),
    ),
    (
        "get",
        "/api/v1/workspaces/{workspaceId}/members",
        Needs(Permission::MembersRead),
    ),
    (
        "post",
        "/api/v1/workspaces/{workspaceId}/members/{membershipId}/suspend",
        Needs(Permission::MembersSuspend),
    ),
    (
        "post",
        "/api/v1/workspaces/{workspaceId}/members/{membershipId}/restore",
        Needs(Permission::MembersSuspend),
    ),
    (
        "post",
        "/api/v1/workspaces/{workspaceId}/members/{membershipId}/remove",
        Needs(Permission::MembersRevoke),
    ),
    ("post", LEAVE, Member),
    (
        "get",
        "/api/v1/workspaces/{workspaceId}/invitations",
        Needs(Permission::MembersRead),
    ),
    (
        "post",
        "/api/v1/workspaces/{workspaceId}/invitations",
        Needs(Permission::MembersInvite),
    ),
    (
        "post",
        "/api/v1/workspaces/{workspaceId}/invitations/{invitationId}/resend",
        Needs(Permission::MembersInvite),
    ),
    (
        "delete",
        "/api/v1/workspaces/{workspaceId}/invitations/{invitationId}",
        Needs(Permission::MembersInvite),
    ),
    ("get", "/api/v1/workspaces/{workspaceId}/ownership", Member),
    ("post", "/api/v1/workspaces/{workspaceId}/ownership", Owner),
    (
        "post",
        "/api/v1/workspaces/{workspaceId}/ownership/{offerId}/accept",
        Offered,
    ),
    (
        "delete",
        "/api/v1/workspaces/{workspaceId}/ownership/{offerId}",
        Offered,
    ),
    ("post", "/api/v1/workspaces/{workspaceId}/archive", Owner),
    ("post", "/api/v1/workspaces/{workspaceId}/reopen", Owner),
    ("post", "/api/v1/workspaces/{workspaceId}/close", Owner),
    (
        "get",
        "/api/v1/workspaces/{workspaceId}/security",
        Needs(Permission::SecurityRead),
    ),
    (
        "post",
        "/api/v1/workspaces/{workspaceId}/members/{membershipId}/sign-out",
        Needs(Permission::MembersSuspend),
    ),
    (
        "get",
        "/api/v1/workspaces/{workspaceId}/audit",
        Needs(Permission::AuditRead),
    ),
    ("post", "/api/v1/invitations/open", Public),
    ("post", "/api/v1/invitations/accept", SignedIn),
    ("post", "/api/v1/staff-invitations/open", Public),
    ("post", "/api/v1/staff-invitations/accept", SignedIn),
    ("get", "/api/v1/staff/access", PlatformStaff),
    ("get", "/api/v1/staff/audit", PlatformStaff),
    ("get", "/api/v1/staff/settings", PlatformStaff),
    ("put", "/api/v1/staff/settings/{key}", PlatformStaff),
    ("get", "/api/v1/staff/settings/{key}/history", PlatformStaff),
    ("get", "/api/v1/staff/members", PlatformStaff),
    ("get", "/api/v1/staff/members/{id}", PlatformStaff),
    ("get", "/api/v1/staff/members/{id}/history", PlatformStaff),
    ("get", "/api/v1/staff/approvals", PlatformStaff),
    ("get", "/api/v1/staff/approvals/{id}", PlatformStaff),
    (
        "post",
        "/api/v1/staff/approvals/{id}/approve",
        PlatformStaff,
    ),
    ("post", "/api/v1/staff/approvals/{id}/reject", PlatformStaff),
    ("post", "/api/v1/staff/approvals/{id}/return", PlatformStaff),
    ("post", "/api/v1/staff/approvals/{id}/cancel", PlatformStaff),
    (
        "post",
        "/api/v1/staff/approvals/{id}/resubmit",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/approvals/{id}/carry-out",
        PlatformStaff,
    ),
    ("post", "/api/v1/staff/members/{id}/roles", PlatformStaff),
    ("post", "/api/v1/staff/members/{id}/suspend", PlatformStaff),
    ("post", "/api/v1/staff/members/{id}/restore", PlatformStaff),
    (
        "post",
        "/api/v1/staff/members/{id}/end-sessions",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/tenants", PlatformStaff),
    ("post", "/api/v1/staff/tenants", PlatformStaff),
    ("get", "/api/v1/staff/tenants/{id}", PlatformStaff),
    ("get", "/api/v1/staff/tenants/{id}/history", PlatformStaff),
    (
        "post",
        "/api/v1/staff/tenants/{id}/owner-email",
        PlatformStaff,
    ),
    ("post", "/api/v1/staff/tenants/{id}/suspend", PlatformStaff),
    ("post", "/api/v1/staff/tenants/{id}/restore", PlatformStaff),
    (
        "post",
        "/api/v1/staff/tenants/{id}/owner-invitation",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/people", PlatformStaff),
    ("get", "/api/v1/staff/people/{id}", PlatformStaff),
    ("get", "/api/v1/staff/people/{id}/history", PlatformStaff),
    ("post", "/api/v1/staff/people/{id}/email", PlatformStaff),
    ("post", "/api/v1/staff/people/{id}/restrict", PlatformStaff),
    ("post", "/api/v1/staff/people/{id}/restore", PlatformStaff),
    ("post", "/api/v1/staff/people/{id}/sign-out", PlatformStaff),
    ("get", "/api/v1/staff/currencies", PlatformStaff),
    ("post", "/api/v1/staff/currencies", PlatformStaff),
    (
        "post",
        "/api/v1/staff/currencies/{id}/status",
        PlatformStaff,
    ),
    (
        "get",
        "/api/v1/staff/currencies/{id}/history",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/languages", PlatformStaff),
    ("post", "/api/v1/staff/languages", PlatformStaff),
    ("put", "/api/v1/staff/languages/{id}", PlatformStaff),
    ("get", "/api/v1/staff/languages/{id}/history", PlatformStaff),
    ("get", "/api/v1/staff/markets", PlatformStaff),
    ("post", "/api/v1/staff/markets", PlatformStaff),
    ("get", "/api/v1/staff/markets/{id}", PlatformStaff),
    ("put", "/api/v1/staff/markets/{id}", PlatformStaff),
    ("post", "/api/v1/staff/markets/{id}/state", PlatformStaff),
    (
        "put",
        "/api/v1/staff/markets/{id}/prerequisites/{item}",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/markets/{id}/history", PlatformStaff),
    ("get", "/api/v1/staff/integrations", PlatformStaff),
    ("post", "/api/v1/staff/integrations", PlatformStaff),
    ("get", "/api/v1/staff/integrations/{id}", PlatformStaff),
    ("put", "/api/v1/staff/integrations/{id}", PlatformStaff),
    (
        "post",
        "/api/v1/staff/integrations/{id}/state",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/integrations/{id}/credentials",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/integrations/{id}/credentials/revoke",
        PlatformStaff,
    ),
    (
        "get",
        "/api/v1/staff/integrations/{id}/history",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/plans", PlatformStaff),
    ("post", "/api/v1/staff/plans", PlatformStaff),
    ("get", "/api/v1/staff/plans/{id}", PlatformStaff),
    ("post", "/api/v1/staff/plans/{id}/versions", PlatformStaff),
    (
        "get",
        "/api/v1/staff/plans/{id}/versions/{version}",
        PlatformStaff,
    ),
    (
        "put",
        "/api/v1/staff/plans/{id}/versions/{version}",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/plans/{id}/versions/{version}/publish",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/plans/{id}/versions/{version}/retire",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/plans/{id}/versions/{version}/archive",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/plans/{id}/versions/{version}/quote",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/plans/{id}/history", PlatformStaff),
    ("get", "/api/v1/staff/subscriptions", PlatformStaff),
    ("get", "/api/v1/staff/subscriptions/{tenant}", PlatformStaff),
    (
        "post",
        "/api/v1/staff/subscriptions/{tenant}",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/subscriptions/{tenant}/{id}/extend-trial",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/subscriptions/{tenant}/{id}/end-trial",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/subscriptions/{tenant}/{id}/cancel",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/features", PlatformStaff),
    ("post", "/api/v1/staff/features", PlatformStaff),
    ("get", "/api/v1/staff/features/{id}", PlatformStaff),
    ("put", "/api/v1/staff/features/{id}", PlatformStaff),
    ("post", "/api/v1/staff/features/{id}/rules", PlatformStaff),
    (
        "post",
        "/api/v1/staff/features/{id}/rules/{rule}/remove",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/features/{id}/history", PlatformStaff),
    ("get", "/api/v1/staff/discounts", PlatformStaff),
    ("post", "/api/v1/staff/discounts", PlatformStaff),
    ("get", "/api/v1/staff/discounts/{id}", PlatformStaff),
    ("post", "/api/v1/staff/discounts/{id}/end", PlatformStaff),
    ("get", "/api/v1/staff/discounts/{id}/history", PlatformStaff),
    ("get", "/api/v1/staff/legal", PlatformStaff),
    ("post", "/api/v1/staff/legal", PlatformStaff),
    ("get", "/api/v1/staff/legal/{id}", PlatformStaff),
    ("post", "/api/v1/staff/legal/{id}/versions", PlatformStaff),
    (
        "get",
        "/api/v1/staff/legal/{id}/versions/{version}",
        PlatformStaff,
    ),
    (
        "put",
        "/api/v1/staff/legal/{id}/versions/{version}",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/legal/{id}/versions/{version}/review",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/legal/{id}/versions/{version}/publish",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/legal/{id}/history", PlatformStaff),
    ("get", "/api/v1/staff/verification", PlatformStaff),
    (
        "get",
        "/api/v1/staff/verification/applicable",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/verification/organizer-types",
        PlatformStaff,
    ),
    (
        "put",
        "/api/v1/staff/verification/organizer-types/{id}",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/verification/requirements",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/verification/requirements/{id}/retire",
        PlatformStaff,
    ),
    (
        "get",
        "/api/v1/staff/verification/history/{id}",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/verification/cases", PlatformStaff),
    ("post", "/api/v1/staff/verification/cases", PlatformStaff),
    (
        "get",
        "/api/v1/staff/verification/cases/{id}",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/verification/cases/{id}/steps",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/verification/reviewers", PlatformStaff),
    ("get", "/api/v1/staff/support/cases", PlatformStaff),
    ("get", "/api/v1/staff/support/cases/{id}", PlatformStaff),
    (
        "post",
        "/api/v1/staff/support/cases/{id}/steps",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/support/cases/{id}/replies",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/support/cases/{id}/notes",
        PlatformStaff,
    ),
    ("get", "/api/v1/staff/support/agents", PlatformStaff),
    ("get", "/api/v1/staff/invitations", PlatformStaff),
    ("post", "/api/v1/staff/invitations", PlatformStaff),
    (
        "post",
        "/api/v1/staff/invitations/{id}/resend",
        PlatformStaff,
    ),
    (
        "post",
        "/api/v1/staff/invitations/{id}/withdraw",
        PlatformStaff,
    ),
];

/// A signed-in person. Everyone who uses a workspace has two-step sign-in
/// (D-288); `secret` makes their codes, and is empty for those without it.
pub struct Someone {
    pub email: &'static str,
    pub session: String,
    pub secret: Vec<u8>,
}

impl Someone {
    /// Nobody signed in.
    pub fn nobody() -> Self {
        Self {
            email: "",
            session: String::new(),
            secret: Vec::new(),
        }
    }

    /// A code from their app, the next one along, so that it was never used.
    pub fn code(&self, site: &Site) -> String {
        site.clock.advance(Duration::seconds(30));
        app_code(site, &self.secret)
    }
}

/// A workspace and the people in it. Members are added past the API, which is
/// faster. `people.rs` invites them.
pub struct Team {
    pub site: Site,
    pub id: String,
    pub owner: Someone,
}

impl Team {
    pub async fn new() -> Self {
        let site = Site::open().await;
        let owner = someone(&site, "owner@example.test").await;
        let id = create(&site, &owner, "North").await;
        Self { site, id, owner }
    }

    /// Adds a person with these default roles and returns their membership.
    pub async fn join(&self, email: &'static str, roles: &[&str]) -> (Someone, String) {
        let person = someone(&self.site, email).await;
        let membership = self.add(&person, roles).await;
        (person, membership)
    }

    /// Makes this person a member with these default roles.
    pub async fn add(&self, person: &Someone, roles: &[&str]) -> String {
        let membership = Uuid::now_v7().to_string();
        let user = self.site.user_id(person.email).await.0;
        let tenant = &self.id;
        let mut sql = format!(
            "INSERT INTO memberships (id, tenant_id, user_id)
             VALUES ('{membership}', '{tenant}', '{user}');"
        );
        for role in roles {
            sql += &format!(
                "INSERT INTO membership_roles (id, tenant_id, membership_id, role)
                 VALUES (gen_random_uuid(), '{tenant}', '{membership}', '{role}');"
            );
        }
        self.site.database.as_admin(sql).await;
        membership
    }

    pub async fn call(
        &self,
        who: &Someone,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Reply {
        let path = format!("workspaces/{}{path}", self.id);
        self.site.call(method, &path, &who.session, body).await
    }

    pub async fn get(&self, who: &Someone, path: &str) -> Reply {
        self.call(who, Method::GET, path, None).await
    }

    pub async fn status(&self, who: &Someone, path: &str) -> StatusCode {
        self.get(who, path).await.status
    }

    /// What this person may do now.
    pub async fn permissions(&self, who: &Someone) -> Vec<String> {
        let body = self.get(who, "").await.body;
        let items = body["permissions"].as_array().unwrap().iter();
        items
            .map(|item| item.as_str().unwrap().to_owned())
            .collect()
    }

    pub async fn membership_of(&self, who: &Someone) -> String {
        let body = self.get(who, "").await.body;
        body["membershipId"].as_str().unwrap().to_owned()
    }

    async fn new_role(&self, who: &Someone, name: &str, permissions: &[&str]) -> Reply {
        let body = json!({ "name": name, "permissions": permissions });
        self.call(who, Method::POST, "/roles", Some(body)).await
    }

    pub async fn custom_role(&self, name: &str, permissions: &[&str]) -> String {
        let reply = self.new_role(&self.owner, name, permissions).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
        reply.body["id"].as_str().unwrap().to_owned()
    }

    /// Gives a member exactly this, with the version they have now.
    pub async fn give(
        &self,
        who: &Someone,
        membership: &str,
        roles: Value,
        rights: Value,
    ) -> Reply {
        let path = format!("/members/{membership}/access");
        let version = self.get(&self.owner, &path).await.body["version"].clone();
        let body = json!({ "version": version, "roles": roles, "permissions": rights });
        self.call(who, Method::PUT, &path, Some(body)).await
    }

    pub async fn audit(&self) -> Vec<(String, Value)> {
        let tenant = TenantId(self.id.parse().unwrap());
        let user = self.site.user_id(self.owner.email).await;
        let mut tx = TenantTx::begin(&self.site.database.pool, user, tenant)
            .await
            .unwrap();
        sqlx::query_as::<_, (String, String)>(
            "SELECT action, changes::text FROM audit_events
              WHERE request_id IS NOT NULL ORDER BY id",
        )
        .fetch_all(tx.connection())
        .await
        .unwrap()
        .into_iter()
        .map(|(action, changes)| (action, serde_json::from_str(&changes).unwrap()))
        .collect()
    }
}

/// A new account with two-step sign-in, as every workspace requires (D-288).
pub async fn someone(site: &Site, email: &'static str) -> Someone {
    let session = site.member(email).await;
    let (secret, _) = turn_on(site, &session).await;
    // The notice that it is on, which the tests do not need.
    assert_eq!(site.mail().await.len(), 1);
    Someone {
        email,
        session,
        secret,
    }
}

/// A new account that has not turned on two-step sign-in.
pub async fn without_second_step(site: &Site, email: &'static str) -> Someone {
    let session = site.member(email).await;
    Someone {
        email,
        session,
        secret: Vec::new(),
    }
}

/// The same person, after giving their password and a code again.
pub async fn confirmed(site: &Site, who: &Someone) -> Someone {
    let body = Some(json!({ "password": PASSWORD, "code": who.code(site) }));
    let path = "sessions/current/confirm";
    let reply = site.call(Method::POST, path, &who.session, body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    Someone {
        email: who.email,
        session: reply.cookie(),
        secret: who.secret.clone(),
    }
}

/// The same person in a new session.
pub async fn signed_in(site: &Site, who: &Someone) -> Someone {
    let body = json!({ "email": who.email, "password": PASSWORD, "code": who.code(site) });
    let reply = site.post("sessions", body).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    Someone {
        email: who.email,
        session: reply.cookie(),
        secret: who.secret.clone(),
    }
}

pub async fn create(site: &Site, who: &Someone, name: &str) -> String {
    let body = Some(json!({ "name": name }));
    let reply = site
        .call(Method::POST, "workspaces", &who.session, body)
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    reply.body["id"].as_str().unwrap().to_owned()
}

fn role(id: &str) -> Value {
    json!([{ "role": id }])
}

fn right(permission: Permission) -> Value {
    json!([{ "permission": permission.name() }])
}

/// A body that the endpoint would accept from someone allowed to send it.
fn body_for(method: &str, path: &str) -> Option<Value> {
    let without = ["/restore", "/leave", "/resend", "/accept", "/sign-out"];
    if ["get", "delete"].contains(&method) || without.iter().any(|end| path.ends_with(end)) {
        return None;
    }
    Some(match path.rsplit('/').next().unwrap() {
        "{workspaceId}" => json!({ "version": 1, "name": "Taken" }),
        "invitations" => json!({ "email": "new@example.test", "roles": [] }),
        "ownership" => json!({ "membershipId": Uuid::nil(), "stay": true }),
        "archive" | "reopen" | "close" => json!({ "version": 1 }),
        "security" => json!({ "version": 1, "secondStepRequired": true }),
        "suspend" | "remove" => json!({ "reason": null }),
        "roles" => json!({ "name": "Taken", "permissions": [] }),
        "{roleId}" => json!({
            "version": 1, "archived": false, "name": "Taken", "description": "", "permissions": []
        }),
        "access" => json!({ "version": 1, "roles": role("auditor"), "permissions": [] }),
        other => panic!("no body for {other}"),
    })
}

#[tokio::test]
async fn s_2_every_endpoint_says_who_may_use_it() {
    let document: Value =
        serde_json::from_str(&tickevents_server::http::openapi_json().unwrap()).unwrap();
    let paths = document["paths"].as_object().unwrap();
    let mut documented = Vec::new();
    for (path, operations) in paths {
        for method in operations.as_object().unwrap().keys() {
            documented.push((method.as_str(), path.as_str()));
        }
    }
    documented.sort_unstable();
    let mut listed: Vec<_> = ENDPOINTS
        .iter()
        .map(|(method, path, _)| (*method, *path))
        .collect();
    listed.sort_unstable();
    assert_eq!(documented, listed);

    // Nothing is served that the document leaves out.
    let source = include_str!("../../src/http/mod.rs");
    let served: Vec<&str> = source
        .split('"')
        .filter(|text| text.starts_with("/api/") || text.starts_with("/health/"))
        .collect();
    assert_eq!(served.len(), paths.len());
    for path in served {
        assert!(paths.contains_key(path), "{path}");
    }
}

/// S-1 and TEN-2: for each endpoint, a stranger, the owner of another workspace
/// and a member without rights.
#[tokio::test]
async fn s_1_every_workspace_endpoint_refuses_everyone_else() {
    let team = Team::new().await;
    let stranger = someone(&team.site, "stranger@example.test").await;
    create(&team.site, &stranger, "South").await;
    let (helper, membership) = team.join("helper@example.test", &["support"]).await;
    let custom = team.custom_role("Desk", &[]).await;
    let body = json!({ "email": "later@example.test", "roles": [] });
    let invited = team
        .call(&team.owner, Method::POST, "/invitations", Some(body))
        .await;
    let invitation = invited.body["id"].as_str().unwrap().to_owned();
    let before = team.audit().await.len();
    let nobody = Someone::nobody();
    let address = |path: &str| {
        path.strip_prefix(INSIDE).map(|rest| {
            rest.replace("{roleId}", &custom)
                .replace("{membershipId}", &membership)
                .replace("{invitationId}", &invitation)
                .replace("{offerId}", &invitation)
        })
    };

    let mut checked = 0;
    for (method, path, access) in ENDPOINTS {
        let Some(address) = address(path) else {
            continue;
        };
        let label = format!("{method} {path}");
        let verb: Method = method.to_uppercase().parse().unwrap();
        let expected_of_helper = match access {
            Needs(_) | Owner => (StatusCode::FORBIDDEN, json!("NOT_ALLOWED")),
            Offered => (StatusCode::NOT_FOUND, json!("NOT_FOUND")),
            Member => (StatusCode::OK, Value::Null),
            Public | SignedIn | PlatformStaff => panic!("{label} is inside a workspace"),
        };
        for (who, expected) in [
            (&nobody, (StatusCode::UNAUTHORIZED, json!("NOT_SIGNED_IN"))),
            (&stranger, (StatusCode::NOT_FOUND, json!("NOT_FOUND"))),
            (&helper, expected_of_helper),
        ] {
            if path == LEAVE && who.email == helper.email {
                // Would work. `people.rs` tests it.
                continue;
            }
            let body = body_for(method, path);
            let reply = team.call(who, verb.clone(), &address, body).await;
            let found = (reply.status, reply.body["code"].clone());
            assert_eq!(found, expected, "{label}");
        }
        checked += 1;
    }
    assert_eq!(checked, 26);
    assert_eq!(team.audit().await.len(), before, "nothing was changed");

    // The one permission an endpoint names is enough for it, and no other is.
    for (method, path, access) in ENDPOINTS {
        let (Needs(needed), Some(address)) = (access, address(path)) else {
            continue;
        };
        for permission in Permission::ALL {
            let given = team
                .give(&team.owner, &membership, json!([]), right(permission))
                .await;
            assert_eq!(given.status, StatusCode::NO_CONTENT);
            // Never acceptable, so that nothing really changes.
            let body = body_for(method, path).map(|mut body| {
                if body.get("version").is_some() {
                    body["version"] = json!(-1);
                } else if body.get("email").is_some() {
                    body["email"] = json!("");
                } else if body.get("name").is_some() {
                    body["name"] = json!("");
                }
                body
            });
            let verb: Method = method.to_uppercase().parse().unwrap();
            let reply = team.call(&helper, verb, &address, body).await;
            let refused = reply.body["code"] == "NOT_ALLOWED";
            // The helper asks about their own membership, which nobody changes.
            let own = matches!(
                needed,
                Permission::RolesAssign | Permission::MembersSuspend | Permission::MembersRevoke
            );
            assert_eq!(
                refused,
                permission != needed || own,
                "{method} {path} with {}",
                permission.name()
            );
        }
    }
    team.site.close().await;
}

#[tokio::test]
async fn ten_2_records_of_another_workspace_do_not_exist_here() {
    let team = Team::new().await;
    let south = someone(&team.site, "south@example.test").await;
    let other = create(&team.site, &south, "South").await;
    let custom = team.custom_role("Desk", &[]).await;
    let membership = team.membership_of(&team.owner).await;
    let (_, helper) = team.join("helper@example.test", &["support"]).await;
    let body = json!({ "email": "later@example.test", "roles": [] });
    let invited = team
        .call(&team.owner, Method::POST, "/invitations", Some(body))
        .await;
    let invitation = invited.body["id"].as_str().unwrap().to_owned();
    let body = json!({ "membershipId": helper, "stay": true });
    let offered = team
        .call(&team.owner, Method::POST, "/ownership", Some(body))
        .await;
    assert_eq!(offered.status, StatusCode::CREATED, "{}", offered.body);
    let offer = offered.body["id"].as_str().unwrap().to_owned();
    let before = team.audit().await.len();

    // South's owner asks at their own address for North's records.
    let ask = |method: Method, rest: String, body: Option<Value>| {
        let path = format!("workspaces/{other}{rest}");
        let session = south.session.clone();
        let site = &team.site;
        async move { site.call(method, &path, &session, body).await }
    };
    // Every endpoint that names a record, so that a new one is never left out.
    let mut checked = 0;
    for (method, path, _) in ENDPOINTS {
        let Some(rest) = path.strip_prefix(INSIDE) else {
            continue;
        };
        if !rest.contains('{') {
            continue;
        }
        let rest = rest
            .replace("{roleId}", &custom)
            .replace("{membershipId}", &membership)
            .replace("{invitationId}", &invitation)
            .replace("{offerId}", &offer);
        assert!(
            !rest.contains('{'),
            "{method} {path} names a record this test lacks"
        );
        let verb: Method = method.to_uppercase().parse().unwrap();
        let reply = ask(verb, rest, body_for(method, path)).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{method} {path}");
        checked += 1;
    }
    assert!(checked >= 11, "only {checked} endpoints name a record");
    for rest in ["/members/not-an-id/access", "x"] {
        let reply = ask(Method::GET, rest.to_owned(), None).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{rest}");
    }
    // And cannot give North's role to their own member.
    let own = ask(Method::GET, String::new(), None).await;
    let own = own.body["membershipId"].as_str().unwrap().to_owned();
    let body = json!({
        "version": 1, "permissions": [], "roles": [{ "role": "owner" }, { "role": custom }]
    });
    let reply = ask(Method::PUT, format!("/members/{own}/access"), Some(body)).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    for list in ["/members", "/members?status=ended", "/invitations"] {
        let reply = ask(Method::GET, list.to_owned(), None).await;
        assert_eq!(reply.status, StatusCode::OK);
        let text = reply.body.to_string();
        assert!(!text.contains("owner@example.test"), "{list}");
        assert!(!text.contains("later@example.test"), "{list}");
    }
    let roles = ask(Method::GET, "/roles".to_owned(), None).await;
    assert_eq!(roles.status, StatusCode::OK);
    assert!(!roles.body.to_string().contains(&custom));
    assert_eq!(team.audit().await.len(), before);
    team.site.close().await;
}

#[tokio::test]
async fn a_new_workspace_is_a_draft_with_one_owner() {
    let site = Site::open().await;
    let owner = someone(&site, "owner@example.test").await;
    let id = create(&site, &owner, "  Zebra Nights ").await;
    create(&site, &owner, "apple fair").await;
    let team = Team { site, id, owner };
    let outside = |method: Method, body: Option<Value>| {
        team.site
            .call(method, "workspaces", &team.owner.session, body)
    };

    let list = outside(Method::GET, None).await.body;
    assert_eq!(list["items"][0]["name"], "apple fair");
    assert_eq!(
        list["items"][1],
        json!({
            "id": team.id, "name": "Zebra Nights", "status": "draft", "roles": [{ "id": "owner" }]
        })
    );
    assert_eq!(team.permissions(&team.owner).await.len(), 11);

    for (name, problem) in [
        ("  ".to_owned(), "REQUIRED"),
        ("a".repeat(201), "TOO_LONG"),
        ("a\u{7}b".to_owned(), "NOT_VALID"),
    ] {
        let reply = outside(Method::POST, Some(json!({ "name": name }))).await;
        assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(reply.body["errors"][0]["code"], problem);
    }

    // Renaming needs the version that was read.
    let rename = |name: &str| {
        let body = json!({ "version": 1, "name": name });
        team.call(&team.owner, Method::PUT, "", Some(body))
    };
    assert_eq!(rename("Zebra").await.status, StatusCode::NO_CONTENT);
    let stale = rename("Lion").await;
    assert_eq!(stale.status, StatusCode::CONFLICT);
    assert_eq!(stale.body["code"], "STALE_VERSION");
    assert_eq!(team.get(&team.owner, "").await.body["name"], "Zebra");
    assert_eq!(
        team.audit().await,
        [
            ("workspace.created".to_owned(), json!({})),
            (
                "workspace.renamed".to_owned(),
                json!({ "name": { "from": "Zebra Nights", "to": "Zebra" } })
            ),
        ]
    );

    // Ten a day: two exist, and the refused names did not count.
    for number in 0..8 {
        create(&team.site, &team.owner, &format!("More {number}")).await;
    }
    let reply = outside(Method::POST, Some(json!({ "name": "Too many" }))).await;
    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
    team.site.close().await;
}

/// The approved matrix, as far as its features exist.
#[tokio::test]
async fn the_default_roles_allow_what_the_matrix_says() {
    let team = Team::new().await;
    let (person, membership) = team.join("person@example.test", &[]).await;
    assert!(team.permissions(&person).await.is_empty());
    let full = [
        "tenant.settings.update",
        "tenant.roles.read",
        "tenant.roles.create",
        "tenant.roles.update",
        "tenant.roles.assign",
        "tenant.members.read",
        "tenant.members.invite",
        "tenant.members.suspend",
        "tenant.members.revoke",
        "tenant.audit.read",
        "tenant.security.read",
    ];
    assert_eq!(team.permissions(&team.owner).await, full);
    for default in DefaultRole::ALL {
        if default == DefaultRole::Owner {
            continue;
        }
        let given = team
            .give(&team.owner, &membership, role(default.key()), json!([]))
            .await;
        assert_eq!(given.status, StatusCode::NO_CONTENT, "{default:?}");
        let expected: &[&str] = match default {
            DefaultRole::Administrator => &full,
            _ => &[],
        };
        assert_eq!(team.permissions(&person).await, expected, "{default:?}");
    }
    team.site.close().await;
}

#[tokio::test]
async fn an_own_role_works_changes_and_ends_at_the_next_request() {
    let team = Team::new().await;
    let (person, membership) = team.join("person@example.test", &["support"]).await;
    let desk = team.custom_role("Front desk", &["tenant.roles.read"]).await;
    let both = json!([{ "role": "support" }, { "role": desk }]);
    let given = team.give(&team.owner, &membership, both, json!([])).await;
    assert_eq!(given.status, StatusCode::NO_CONTENT);
    assert_eq!(team.permissions(&person).await, ["tenant.roles.read"]);

    // The person sees the role by name in their own list.
    let list = team
        .site
        .call(Method::GET, "workspaces", &person.session, None)
        .await;
    let roles = list.body["items"][0]["roles"].as_array().unwrap();
    assert_eq!(roles.len(), 2);
    assert!(roles.contains(&json!({ "id": desk, "name": "Front desk" })));
    assert!(roles.contains(&json!({ "id": "support" })));

    let listed = team.get(&person, "/roles").await.body;
    let items = listed["items"].as_array().unwrap();
    assert_eq!(items.len(), DefaultRole::ALL.len() + 1);
    let counts: BTreeMap<_, _> = items
        .iter()
        .map(|item| (item["id"].as_str().unwrap(), item["memberCount"].clone()))
        .collect();
    for (id, count) in [
        ("owner", 1),
        ("support", 1),
        (desk.as_str(), 1),
        ("auditor", 0),
    ] {
        assert_eq!(counts[id], count, "{id}");
    }

    let path = format!("/roles/{desk}");
    let put = |version: i32, archived: bool| {
        let body = json!({
            "version": version, "archived": archived, "name": "Front desk", "description": "Door",
            "permissions": ["tenant.roles.read", "tenant.settings.update"]
        });
        team.call(&team.owner, Method::PUT, &path, Some(body))
    };
    assert_eq!(put(1, false).await.status, StatusCode::NO_CONTENT);
    assert_eq!(team.permissions(&person).await.len(), 2);
    assert_eq!(put(1, true).await.status, StatusCode::CONFLICT);
    assert_eq!(put(2, true).await.status, StatusCode::NO_CONTENT);
    assert!(team.permissions(&person).await.is_empty(), "archived");
    let ending = json!([{ "role": desk, "expiresAt": "2027-03-01T00:00:00Z" }]);
    let refused = team.give(&team.owner, &membership, ending, json!([])).await;
    assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(put(3, false).await.status, StatusCode::NO_CONTENT);
    assert_eq!(team.permissions(&person).await.len(), 2, "restored");

    let actions: Vec<_> = team.audit().await.into_iter().map(|(a, _)| a).collect();
    assert_eq!(
        actions,
        [
            "workspace.created",
            "role.created",
            "access.changed",
            "role.changed",
            "role.changed",
            "role.changed"
        ]
    );
    team.site.close().await;
}

#[tokio::test]
async fn a_role_needs_a_free_name_and_known_permissions() {
    let team = Team::new().await;
    team.custom_role("Desk", &[]).await;
    for (name, permissions, field, problem) in [
        ("desk", vec![], "name", "TAKEN"),
        ("Event Manager", vec![], "name", "TAKEN"),
        ("", vec![], "name", "REQUIRED"),
        (
            "Pay",
            vec!["payments.refund.approve"],
            "permissions",
            "NOT_VALID",
        ),
    ] {
        let reply = team.new_role(&team.owner, name, &permissions).await;
        assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY, "{name}");
        let found = &reply.body["errors"][0];
        assert_eq!(*found, json!({ "field": field, "code": problem }));
    }
    // Another workspace may use the same name.
    let south = someone(&team.site, "south@example.test").await;
    let other = create(&team.site, &south, "South").await;
    let body = Some(json!({ "name": "Desk", "permissions": [] }));
    let path = format!("workspaces/{other}/roles");
    let reply = team
        .site
        .call(Method::POST, &path, &south.session, body)
        .await;
    assert_eq!(reply.status, StatusCode::CREATED);

    let many = format!(
        "INSERT INTO roles (id, tenant_id, name)
         SELECT gen_random_uuid(), '{}', 'r' || n FROM generate_series(1, 49) AS n",
        team.id
    );
    team.site.database.as_admin(many).await;
    let reply = team.new_role(&team.owner, "One more", &[]).await;
    assert_eq!(reply.body["errors"][0]["code"], "TOO_MANY_ROLES");
    team.site.close().await;
}

/// The rules about who may give what (P03-A10).
#[tokio::test]
async fn nobody_gives_or_takes_more_than_they_hold() {
    let team = Team::new().await;
    let (admin, admin_id) = team.join("admin@example.test", &["administrator"]).await;
    let (second, second_id) = team.join("second@example.test", &["administrator"]).await;
    let (lead, lead_id) = team.join("lead@example.test", &[]).await;
    let (_, helper) = team.join("helper@example.test", &[]).await;
    let owner_id = team.membership_of(&team.owner).await;
    let none = || json!([]);

    // The lead may assign and write roles, but not change settings.
    let delegated = json!([
        { "permission": "tenant.roles.assign" },
        { "permission": "tenant.roles.create" },
        { "permission": "tenant.roles.update" },
    ]);
    let given = team.give(&admin, &lead_id, none(), delegated.clone()).await;
    assert_eq!(given.status, StatusCode::NO_CONTENT, "an admin delegates");
    let settings = team
        .custom_role("Settings", &["tenant.settings.update"])
        .await;
    let editor = team.custom_role("Editor", &["tenant.roles.create"]).await;

    let ending = json!([{ "role": "owner", "expiresAt": "2027-03-01T00:00:00Z" }]);
    let read = right(Permission::RolesRead);
    let refused = [
        // What the giver does not hold, directly or inside a role.
        (&lead, &helper, none(), right(Permission::SettingsUpdate)),
        (&lead, &helper, role(&settings), none()),
        // Administrators are made and changed by owners only.
        (&lead, &helper, role("administrator"), none()),
        (&admin, &helper, role("administrator"), none()),
        (&admin, &second_id, none(), none()),
        // Not even when their role stays as it is.
        (&admin, &second_id, role("administrator"), read.clone()),
        (&lead, &admin_id, none(), none()),
        // Nobody changes their own access.
        (&admin, &admin_id, role("administrator"), read),
        (&lead, &lead_id, role(&editor), delegated),
        // Ownership does not move here, in either direction, and gets no end.
        (&team.owner, &helper, role("owner"), none()),
        (&team.owner, &owner_id, none(), none()),
        (&team.owner, &owner_id, ending, none()),
        (&admin, &owner_id, none(), none()),
        (&admin, &helper, role("owner"), none()),
    ];
    for (number, (who, target, roles, rights)) in refused.into_iter().enumerate() {
        let reply = team.give(who, target, roles, rights).await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "case {number}");
    }

    // Writing a role follows the same rule.
    let reply = team
        .new_role(&lead, "Sneaky", &["tenant.settings.update"])
        .await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN);
    for (id, name, permissions) in [
        (&settings, "Settings", json!([])),
        (&editor, "Editor", json!(["tenant.settings.update"])),
    ] {
        let body = json!({
            "version": 1, "archived": false, "name": name, "description": "",
            "permissions": permissions
        });
        let path = format!("/roles/{id}");
        let reply = team.call(&lead, Method::PUT, &path, Some(body)).await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{name}");
    }

    // What the lead does hold, they may give. What they lack, they cannot take.
    let reply = team.give(&lead, &helper, role(&editor), none()).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let both = json!([{ "role": editor }, { "role": settings }]);
    let reply = team.give(&admin, &helper, both, none()).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let reply = team.give(&lead, &helper, role(&editor), none()).await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN);

    // An owner makes and unmakes administrators.
    let reply = team.give(&team.owner, &second_id, none(), none()).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(team.status(&second, "/roles").await, StatusCode::FORBIDDEN);
    team.site.close().await;
}

#[tokio::test]
async fn a_grant_with_an_end_stops_by_itself() {
    let team = Team::new().await;
    let (lead, lead_id) = team.join("lead@example.test", &[]).await;
    let (helper, helper_id) = team.join("helper@example.test", &[]).await;
    let start = team.site.clock.now();
    let at = |hours: i64| (start + Duration::hours(hours)).format(&Rfc3339).unwrap();
    let read_until =
        |hours: i64| json!([{ "permission": "tenant.roles.read", "expiresAt": at(hours) }]);
    let rights = json!([
        { "permission": "tenant.roles.assign", "expiresAt": at(5) },
        { "permission": "tenant.roles.read", "expiresAt": at(5) },
        { "permission": "tenant.roles.create", "expiresAt": at(5) },
    ]);
    let given = team.give(&team.owner, &lead_id, json!([]), rights).await;
    assert_eq!(given.status, StatusCode::NO_CONTENT);

    let give = |rights: Value| team.give(&lead, &helper_id, json!([]), rights);
    // Not for longer than the lead has it, and no role that would outlive it.
    for rights in [read_until(6), right(Permission::RolesRead)] {
        assert_eq!(give(rights).await.status, StatusCode::FORBIDDEN);
    }
    let reply = team
        .new_role(&lead, "Lasting", &["tenant.roles.read"])
        .await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN);
    let reply = give(read_until(-1)).await;
    assert_eq!(reply.body["errors"][0]["code"], "IN_THE_PAST");

    assert_eq!(give(read_until(2)).await.status, StatusCode::NO_CONTENT);
    team.site.clock.advance(Duration::minutes(119));
    assert_eq!(team.status(&helper, "/roles").await, StatusCode::OK);
    team.site.clock.advance(Duration::minutes(1));
    assert_eq!(team.status(&helper, "/roles").await, StatusCode::FORBIDDEN);
    // It can be given again although the old one was never removed.
    let lead = confirmed(&team.site, &lead).await;
    let reply = team.give(&lead, &helper_id, json!([]), read_until(4)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(team.status(&helper, "/roles").await, StatusCode::OK);

    let (_, last) = team.audit().await.pop().unwrap();
    let given = format!("tenant.roles.read until {}", at(4));
    assert_eq!(last, json!({ "access": { "from": [], "to": [given] } }));
    team.site.close().await;
}

#[tokio::test]
async fn of_two_changes_at_once_the_second_must_look_again() {
    let team = Team::new().await;
    let (_, helper) = team.join("helper@example.test", &[]).await;
    let path = format!("/members/{helper}/access");
    let send = |role: &str| {
        let body = json!({ "version": 1, "roles": [{ "role": role }], "permissions": [] });
        team.call(&team.owner, Method::PUT, &path, Some(body))
    };
    let (a, b) = tokio::join!(send("support"), send("auditor"));
    let mut found = [a.status, b.status];
    found.sort();
    assert_eq!(found, [StatusCode::NO_CONTENT, StatusCode::CONFLICT]);
    let access = team.get(&team.owner, &path).await.body;
    assert_eq!(access["roles"].as_array().unwrap().len(), 1);
    assert_eq!(access["version"], 2);
    // A page about them can say who it is, opened from its address alone.
    assert_eq!(access["status"], "active");
    assert!(access["name"].as_str().is_some_and(|name| !name.is_empty()));

    // The same right twice would leave its end unclear.
    let twice = json!([
        { "role": "support" },
        { "role": "support", "expiresAt": "2027-03-01T00:00:00Z" }
    ]);
    let reply = team.give(&team.owner, &helper, twice, json!([])).await;
    assert_eq!(reply.body["errors"][0]["code"], "REPEATED");
    team.site.close().await;
}

const STATES: [&str; 7] = [
    "draft",
    "pending_verification",
    "active",
    "restricted",
    "suspended",
    "archived",
    "closed",
];

#[tokio::test]
async fn each_state_opens_or_closes_the_workspace() {
    let team = Team::new().await;
    let user = team.site.user_id(team.owner.email).await;
    let tenant = TenantId(team.id.parse().unwrap());
    for state in STATES {
        // Past the rule about moves, which the next test covers.
        let sql = format!(
            "ALTER TABLE tenants DISABLE TRIGGER tenants_status;
             UPDATE tenants SET status = '{state}';
             ALTER TABLE tenants ENABLE TRIGGER tenants_status;"
        );
        team.site.database.as_admin(sql).await;
        let (opens, changes) = match state {
            "suspended" | "closed" => (StatusCode::NOT_FOUND, StatusCode::NOT_FOUND),
            "archived" => (StatusCode::OK, StatusCode::CONFLICT),
            _ => (StatusCode::OK, StatusCode::CREATED),
        };
        assert_eq!(team.status(&team.owner, "/roles").await, opens, "{state}");
        let made = team
            .new_role(&team.owner, &format!("In {state}"), &[])
            .await;
        assert_eq!(made.status, changes, "{state}");

        let list = team
            .site
            .call(Method::GET, "workspaces", &team.owner.session, None)
            .await;
        let shown = list.body["items"].as_array().unwrap().len();
        assert_eq!(shown, usize::from(state != "closed"), "{state}");

        let open = TenantTx::begin(&team.site.database.pool, user, tenant).await;
        if state == "archived" {
            // Not only the service: the database refuses as well.
            let mut open = open.unwrap();
            let error = sqlx::query("UPDATE tenants SET name = 'Changed'")
                .execute(open.connection())
                .await
                .unwrap_err();
            assert_eq!(code(&error), "25006");
        } else if opens == StatusCode::NOT_FOUND {
            assert!(matches!(open, Err(AccessError::NotFound)));
        }
    }
    team.site.close().await;
}

#[tokio::test]
async fn only_the_approved_moves_between_states_are_possible() {
    let team = Team::new().await;
    let moves: [(&str, &[&str]); 7] = [
        ("draft", &["pending_verification", "active", "closed"]),
        ("pending_verification", &["active", "draft", "closed"]),
        ("active", &["restricted", "suspended", "archived", "closed"]),
        ("restricted", &["active", "suspended"]),
        ("suspended", &["active", "restricted", "closed"]),
        ("archived", &["active", "closed"]),
        ("closed", &[]),
    ];
    for (from, allowed) in moves {
        for to in STATES {
            let expected = from == to || allowed.contains(&to);
            let sql = format!(
                "ALTER TABLE tenants DISABLE TRIGGER tenants_status;
                 UPDATE tenants SET status = '{from}';
                 ALTER TABLE tenants ENABLE TRIGGER tenants_status;
                 DO $$ DECLARE worked boolean := true; BEGIN
                   BEGIN
                     UPDATE tenants SET status = '{to}';
                   EXCEPTION WHEN check_violation THEN
                     worked := false;
                   END;
                   ASSERT worked = {expected}, '{from} to {to}';
                 END $$;"
            );
            team.site.database.as_admin(sql).await;
        }
    }
    team.site.close().await;
}

#[tokio::test]
async fn the_database_knows_exactly_the_permissions_of_the_code() {
    let site = Site::open().await;
    let source: String = sqlx::query_scalar("SELECT pg_get_functiondef('is_permission'::regproc)")
        .fetch_one(&site.database.pool)
        .await
        .unwrap();
    let mut listed: Vec<&str> = source
        .split('\'')
        .filter(|text| text.starts_with("tenant."))
        .collect();
    listed.sort_unstable();
    let mut known: Vec<&str> = Permission::ALL.iter().map(|one| one.name()).collect();
    known.sort_unstable();
    assert_eq!(listed, known);
    site.close().await;
}

/// Changing what people may do needs a recent proof of identity. Looking does not,
/// and nobody is asked to prove who they are only to be refused afterwards.
#[tokio::test]
async fn changing_roles_asks_who_you_are_again() {
    let team = Team::new().await;
    let (member, membership) = team.join("ben@example.test", &["support"]).await;
    let stranger = someone(&team.site, "eve@example.test").await;
    let role = team.custom_role("Door", &[]).await;
    team.site.clock.advance(Duration::minutes(15));

    let changed = json!({
        "version": 1, "archived": false, "name": "Gate", "description": "", "permissions": []
    });
    let access = json!({ "version": 1, "roles": [], "permissions": [] });
    let calls = [
        (
            Method::POST,
            "/roles".to_owned(),
            json!({ "name": "New", "permissions": [] }),
        ),
        (Method::PUT, format!("/roles/{role}"), changed),
        (Method::PUT, format!("/members/{membership}/access"), access),
        (
            Method::POST,
            "/invitations".to_owned(),
            json!({ "email": "new@example.test", "roles": [] }),
        ),
        (
            Method::POST,
            format!("/members/{membership}/suspend"),
            json!({}),
        ),
        (
            Method::POST,
            format!("/members/{membership}/remove"),
            json!({}),
        ),
    ];
    for (method, path, body) in &calls {
        for (who, code) in [
            (&team.owner, "NOT_CONFIRMED"),
            (&member, "NOT_ALLOWED"),
            (&stranger, "NOT_FOUND"),
        ] {
            let reply = team
                .call(who, method.clone(), path, Some(body.clone()))
                .await;
            assert_eq!(reply.body["code"], code, "{method} {path} {}", who.email);
        }
    }
    assert_eq!(team.status(&team.owner, "/roles").await, StatusCode::OK);

    let owner = confirmed(&team.site, &team.owner).await;
    for (method, path, body) in calls {
        let reply = team.call(&owner, method, &path, Some(body)).await;
        assert!(reply.status.is_success(), "{path} {}", reply.body);
    }
    team.site.close().await;
}
