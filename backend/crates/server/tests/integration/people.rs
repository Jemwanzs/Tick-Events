//! Invitations and members through HTTP, against real PostgreSQL: the invitation
//! tests of SECURITY_TEST_PLAN, and who may suspend or remove whom.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_tenancy::TenantTx;
use time::Duration;

use crate::{
    accounts::{Reply, link_in},
    second_step::turn_on,
    tenancy::count,
    workspaces::{Someone, Team, confirmed, create, signed_in, someone, without_second_step},
};

const NEW: &str = "new@example.test";

impl Team {
    async fn invite(&self, who: &Someone, email: &str, roles: Value) -> Reply {
        let body = json!({ "email": email, "roles": roles });
        self.call(who, Method::POST, "/invitations", Some(body))
            .await
    }

    /// Invites an address and answers the invitation and what its link holds.
    async fn invited(&self, email: &str, roles: Value) -> (String, String) {
        let reply = self.invite(&self.owner, email, roles).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
        let id = reply.body["id"].as_str().unwrap().to_owned();
        (id, self.site.link("invitation").await)
    }

    async fn open(&self, token: &str) -> Reply {
        let body = json!({ "token": token });
        self.site.post("invitations/open", body).await
    }

    async fn accept(&self, who: &Someone, token: &str) -> Reply {
        let body = Some(json!({ "token": token }));
        self.site
            .call(Method::POST, "invitations/accept", &who.session, body)
            .await
    }

    async fn act(&self, who: &Someone, membership: &str, what: &str) -> Reply {
        let body = (what != "restore").then(|| json!({ "reason": "Because" }));
        let path = format!("/members/{membership}/{what}");
        self.call(who, Method::POST, &path, body).await
    }

    async fn leave(&self, who: &Someone) -> Reply {
        self.call(who, Method::POST, "/leave", None).await
    }

    /// The register, as the owner sees it.
    async fn register(&self, query: &str) -> Vec<Value> {
        let path = format!("/members{query}");
        let reply = self.get(&self.owner, &path).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        reply.body["items"].as_array().unwrap().clone()
    }

    async fn actions(&self) -> Vec<String> {
        self.audit().await.into_iter().map(|(a, _)| a).collect()
    }
}

fn refusal(reply: &Reply) -> (u16, &str) {
    (reply.status.as_u16(), reply.body["code"].as_str().unwrap())
}

fn problem(reply: &Reply) -> (&str, &str) {
    let found = &reply.body["errors"][0];
    (
        found["field"].as_str().unwrap(),
        found["code"].as_str().unwrap(),
    )
}

const NO_LINK: (u16, &str) = (422, "LINK_NOT_VALID");

/// Someone without an account: invitation, registration, joining.
#[tokio::test]
async fn a_new_person_joins_with_the_offered_roles() {
    let team = Team::new().await;
    let desk = team.custom_role("Desk", &["tenant.roles.read"]).await;
    let sent = team
        .invite(&team.owner, " New@Example.test ", json!(["support", desk]))
        .await;
    assert_eq!(sent.status, StatusCode::CREATED);
    let mail = team.site.mail().await;
    assert_eq!(mail.len(), 1);
    // Whoever names a workspace must not be able to write to strangers this way.
    assert!(!mail[0].contains("North"), "{}", mail[0]);
    assert!(mail[0].contains("7 days"));
    let token = link_in(&mail[0], "invitation");

    let offer = team.open(&token).await;
    assert_eq!(offer.status, StatusCode::OK);
    assert_eq!(offer.body["workspaceName"], "North");
    assert_eq!(offer.body["email"], "New@Example.test");
    assert_eq!(offer.body.as_object().unwrap().len(), 3);
    let nobody = Someone::nobody();
    let refused = team.accept(&nobody, &token).await;
    assert_eq!(refusal(&refused), (401, "NOT_SIGNED_IN"));

    // Only with two-step sign-in, as every workspace requires (D-288).
    let person = without_second_step(&team.site, NEW).await;
    let refused = team.accept(&person, &token).await;
    assert_eq!(refusal(&refused), (403, "SECOND_STEP_REQUIRED"));
    turn_on(&team.site, &person.session).await;
    assert_eq!(team.status(&person, "").await, StatusCode::NOT_FOUND);
    let joined = team.accept(&person, &token).await;
    assert_eq!(joined.status, StatusCode::OK, "{}", joined.body);
    assert_eq!(joined.body, json!({ "workspaceId": team.id }));
    assert_eq!(team.permissions(&person).await, ["tenant.roles.read"]);

    let list = team.get(&team.owner, "/invitations").await.body;
    let item = &list["items"][0];
    assert_eq!(item["status"], "accepted");
    assert_eq!(item["invitedBy"], "Ana");
    assert_eq!(
        item["roles"],
        json!([{ "id": "support" }, { "id": desk, "name": "Desk" }])
    );
    let membership = team.membership_of(&person).await;
    let (action, changes) = team.audit().await.pop().unwrap();
    assert_eq!(action, "member.joined");
    assert_eq!(
        changes["access"]["to"],
        json!(["role support", format!("role {desk}")])
    );
    // Addresses are in the invitation, not in the trail.
    for (_, changes) in team.audit().await {
        assert!(!changes.to_string().contains('@'), "{changes}");
    }
    assert_eq!(team.register("").await.len(), 2);
    assert!(team.act(&team.owner, &membership, "suspend").await.status == StatusCode::NO_CONTENT);
    team.site.close().await;
}

/// Reused, expired, withdrawn, replaced and made-up links.
#[tokio::test]
async fn a_link_works_once_in_time_and_until_it_is_withdrawn() {
    let team = Team::new().await;
    let person = someone(&team.site, NEW).await;
    let refused = |token: String| {
        let (team, person) = (&team, &person);
        async move {
            assert_eq!(refusal(&team.open(&token).await), NO_LINK);
            assert_eq!(refusal(&team.accept(person, &token).await), NO_LINK);
        }
    };
    refused("a".repeat(64)).await;
    refused("short".to_owned()).await;

    let (id, withdrawn) = team.invited(NEW, json!([])).await;
    let path = format!("/invitations/{id}");
    let reply = team.call(&team.owner, Method::DELETE, &path, None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    refused(withdrawn).await;
    let again = team.call(&team.owner, Method::DELETE, &path, None).await;
    assert_eq!(refusal(&again), (409, "STALE_VERSION"));

    let (id, first) = team.invited(NEW, json!([])).await;
    team.site.clock.advance(Duration::days(7));
    assert_eq!(refusal(&team.open(&first).await), NO_LINK);
    let expired = team.get(&team.owner, "/invitations?status=expired").await;
    // Sessions have ended in a week. The owner signs in again.
    assert_eq!(expired.status, StatusCode::UNAUTHORIZED);
    let owner = signed_in(&team.site, &team.owner).await;
    let person = signed_in(&team.site, &person).await;
    let expired = team.get(&owner, "/invitations?status=expired").await;
    assert_eq!(expired.body["items"][0]["id"], id);
    let pending = team.get(&owner, "/invitations?status=pending").await;
    assert_eq!(pending.body["items"], json!([]));

    // Sending it again makes a new link, and only that one works.
    let path = format!("/invitations/{id}/resend");
    let mut links = Vec::new();
    for _ in 0..2 {
        let reply = team.call(&owner, Method::POST, &path, None).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT);
        links.push(team.site.link("invitation").await);
    }
    for old in [&first, &links[0]] {
        assert_eq!(refusal(&team.accept(&person, old).await), NO_LINK);
    }
    let (a, b) = tokio::join!(
        team.accept(&person, &links[1]),
        team.accept(&person, &links[1])
    );
    let mut found = [a.status.as_u16(), b.status.as_u16()];
    found.sort_unstable();
    assert_eq!(found, [200, 422], "only one of two at once");
    assert_eq!(refusal(&team.open(&links[1]).await), NO_LINK);
    let reply = team.call(&owner, Method::POST, &path, None).await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));

    let tenant = team.id.parse().map(tickevents_core::id::TenantId).unwrap();
    let user = team.site.user_id(NEW).await;
    let mut tx = TenantTx::begin(&team.site.database.pool, user, tenant)
        .await
        .unwrap();
    assert_eq!(count(tx.connection(), "invitation_links").await, 0);
    drop(tx);
    team.site.close().await;
}

/// The link alone is not enough: it is for one address.
#[tokio::test]
async fn nobody_else_can_use_an_invitation() {
    let team = Team::new().await;
    let (_, token) = team.invited(NEW, json!(["administrator"])).await;
    let other = someone(&team.site, "other@example.test").await;
    let refused = team.accept(&other, &token).await;
    assert_eq!(refusal(&refused), (403, "OTHER_ADDRESS"));
    assert_eq!(team.status(&other, "").await, StatusCode::NOT_FOUND);
    // The person themselves still can, in any spelling of the address.
    let (_, spelled) = team.invited("CAPITAL@example.test", json!([])).await;
    let capital = someone(&team.site, "capital@example.test").await;
    for (who, token) in [
        (&someone(&team.site, NEW).await, &token),
        (&capital, &spelled),
    ] {
        assert_eq!(team.accept(who, token).await.status, StatusCode::OK);
    }
    team.site.close().await;
}

#[tokio::test]
async fn one_address_is_invited_once_and_members_are_not() {
    let team = Team::new().await;
    let (_, helper) = team.join("helper@example.test", &["support"]).await;
    team.invited(NEW, json!([])).await;
    for (email, roles, expected) in [
        ("NEW@example.test", json!([]), ("email", "ALREADY_INVITED")),
        (
            "HELPER@example.test",
            json!([]),
            ("email", "ALREADY_MEMBER"),
        ),
        ("owner@example.test", json!([]), ("email", "ALREADY_MEMBER")),
        ("not an address", json!([]), ("email", "NOT_VALID")),
        ("a@example.test", json!(["boss"]), ("roles", "NOT_VALID")),
        (
            "a@example.test",
            json!(["0197d000-0000-7000-8000-000000000000"]),
            ("roles", "NOT_VALID"),
        ),
    ] {
        let reply = team.invite(&team.owner, email, roles).await;
        assert_eq!(problem(&reply), expected, "{email}");
    }
    assert!(team.site.mail().await.is_empty());
    // Suspended is still a member, and an invitation is no way around it.
    team.act(&team.owner, &helper, "suspend").await;
    let reply = team
        .invite(&team.owner, "helper@example.test", json!([]))
        .await;
    assert_eq!(problem(&reply), ("email", "ALREADY_MEMBER"));
    team.site.close().await;
}

/// A suspended person who is invited at another address, and moves their account
/// there, stays suspended.
#[tokio::test]
async fn an_invitation_does_not_lift_a_suspension() {
    let team = Team::new().await;
    let (helper, membership) = team.join("helper@example.test", &["support"]).await;
    let (_, token) = team.invited(NEW, json!(["administrator"])).await;
    team.act(&team.owner, &membership, "suspend").await;
    team.site
        .database
        .as_admin("UPDATE users SET email = 'new@example.test' WHERE email = 'helper@example.test'")
        .await;
    let refused = team.accept(&helper, &token).await;
    assert_eq!(refusal(&refused), (409, "ALREADY_MEMBER"));
    assert_eq!(team.status(&helper, "").await, StatusCode::NOT_FOUND);
    team.site.close().await;
}

/// P03-A9: the sender must still be allowed to when someone joins on their word.
#[tokio::test]
async fn an_invitation_is_worth_what_its_sender_may_still_do() {
    let team = Team::new().await;
    let (lead, lead_id) = team.join("lead@example.test", &[]).await;
    let person = someone(&team.site, NEW).await;
    let reader = team.custom_role("Reader", &["tenant.roles.read"]).await;
    let full = json!([
        { "permission": "tenant.members.invite" },
        { "permission": "tenant.roles.read" },
    ]);
    let give = |rights: Value| team.give(&team.owner, &lead_id, json!([]), rights);
    give(full.clone()).await;

    // Not what they do not hold, nor what only an owner gives.
    let settings = team
        .custom_role("Settings", &["tenant.settings.update"])
        .await;
    for role in [settings.as_str(), "administrator", "owner"] {
        let reply = team.invite(&lead, NEW, json!([role])).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{role}");
    }
    let reply = team.invite(&team.owner, NEW, json!(["owner"])).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "nobody offers it");

    let sent = team.invite(&lead, NEW, json!([reader])).await;
    assert_eq!(sent.status, StatusCode::CREATED);
    let id = sent.body["id"].as_str().unwrap().to_owned();
    let token = team.site.link("invitation").await;
    let closed = || async { assert_eq!(refusal(&team.accept(&person, &token).await), NO_LINK) };
    let opens = || async { assert_eq!(team.open(&token).await.status, StatusCode::OK) };

    give(json!([{ "permission": "tenant.roles.read" }])).await;
    closed().await;
    give(json!([{ "permission": "tenant.members.invite" }])).await;
    closed().await;
    give(full).await;
    opens().await;
    team.act(&team.owner, &lead_id, "suspend").await;
    closed().await;
    team.act(&team.owner, &lead_id, "restore").await;
    opens().await;
    team.act(&team.owner, &lead_id, "remove").await;
    closed().await;

    // Someone else takes it over by sending it again.
    team.site.mail().await;
    let path = format!("/invitations/{id}/resend");
    let reply = team.call(&team.owner, Method::POST, &path, None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let token = team.site.link("invitation").await;

    // Nobody joins a workspace that is closed to everyone.
    for state in ["suspended", "archived", "closed"] {
        let set = |state: &str| {
            format!(
                "ALTER TABLE tenants DISABLE TRIGGER tenants_status;
                 UPDATE tenants SET status = '{state}';
                 ALTER TABLE tenants ENABLE TRIGGER tenants_status;"
            )
        };
        team.site.database.as_admin(set(state)).await;
        assert_eq!(refusal(&team.accept(&person, &token).await), NO_LINK);
        team.site.database.as_admin(set("draft")).await;
    }
    assert_eq!(team.accept(&person, &token).await.status, StatusCode::OK);
    team.site.close().await;
}

/// Resending and withdrawing follow the same rule as offering.
#[tokio::test]
async fn nobody_touches_an_invitation_above_their_own_rights() {
    let team = Team::new().await;
    let (admin, _) = team.join("admin@example.test", &["administrator"]).await;
    let (id, token) = team.invited(NEW, json!(["administrator"])).await;
    for (method, path) in [
        (Method::POST, format!("/invitations/{id}/resend")),
        (Method::DELETE, format!("/invitations/{id}")),
    ] {
        let reply = team.call(&admin, method, &path, None).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{path}");
    }
    assert_eq!(team.open(&token).await.status, StatusCode::OK);
    team.site.close().await;
}

#[tokio::test]
async fn invitations_are_limited() {
    let team = Team::new().await;
    let (id, _) = team.invited(NEW, json!([])).await;
    let path = format!("/invitations/{id}/resend");
    for _ in 0..5 {
        let reply = team.call(&team.owner, Method::POST, &path, None).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT);
    }
    let reply = team.call(&team.owner, Method::POST, &path, None).await;
    assert_eq!(refusal(&reply), (429, "TOO_MANY_ATTEMPTS"));
    // Withdrawing and inviting anew is no way around it.
    let withdraw = format!("/invitations/{id}");
    team.call(&team.owner, Method::DELETE, &withdraw, None)
        .await;
    for _ in 0..4 {
        let sent = team.invite(&team.owner, NEW, json!([])).await;
        let id = sent.body["id"].as_str().unwrap();
        let path = format!("/invitations/{id}");
        team.call(&team.owner, Method::DELETE, &path, None).await;
    }
    let reply = team.invite(&team.owner, NEW, json!([])).await;
    assert_eq!(refusal(&reply), (429, "TOO_MANY_ATTEMPTS"));
    let reply = team.invite(&team.owner, "b@example.test", json!([])).await;
    assert_eq!(reply.status, StatusCode::CREATED, "others are not affected");
    team.site.close().await;
}

#[tokio::test]
async fn suspending_pauses_and_removing_ends_a_membership() {
    let team = Team::new().await;
    let (helper, id) = team.join("helper@example.test", &["administrator"]).await;
    assert_eq!(team.permissions(&helper).await.len(), 11);
    let act = |what: &'static str| team.act(&team.owner, &id, what);

    assert_eq!(act("suspend").await.status, StatusCode::NO_CONTENT);
    assert_eq!(team.status(&helper, "").await, StatusCode::NOT_FOUND);
    let own = team
        .site
        .call(Method::GET, "workspaces", &helper.session, None)
        .await;
    assert_eq!(own.body["items"], json!([]));
    assert_eq!(refusal(&act("suspend").await), (409, "STALE_VERSION"));
    let mail = team.site.mail().await;
    assert_eq!(mail.len(), 1);
    assert!(mail[0].contains("\"North\" for now"), "{}", mail[0]);
    // Their rights can be changed before they come back.
    let path = format!("/members/{id}/access");
    let access = team.get(&team.owner, &path).await;
    assert_eq!(access.status, StatusCode::OK);
    assert_eq!(access.body["status"], "suspended");
    assert_eq!(access.body["name"], "Ana");

    assert_eq!(act("restore").await.status, StatusCode::NO_CONTENT);
    assert_eq!(team.permissions(&helper).await.len(), 11, "as before");
    assert_eq!(refusal(&act("restore").await), (409, "STALE_VERSION"));
    assert!(team.site.mail().await[0].contains("again, with the roles"));

    assert_eq!(act("remove").await.status, StatusCode::NO_CONTENT);
    assert_eq!(team.status(&helper, "").await, StatusCode::NOT_FOUND);
    let mail = team.site.mail().await;
    assert!(mail[0].contains("no longer a member"), "{}", mail[0]);
    for what in ["remove", "suspend", "restore"] {
        assert_eq!(act(what).await.status, StatusCode::NOT_FOUND, "{what}");
    }
    assert_eq!(team.status(&team.owner, &path).await, StatusCode::NOT_FOUND);
    let (action, changes) = team.audit().await.pop().unwrap();
    assert_eq!(action, "member.removed");
    assert_eq!(changes["access"]["from"], json!(["role administrator"]));

    // Gone, but on record as they were. What they change now is their own affair.
    let body = json!({ "firstName": "Renamed" });
    let site = &team.site;
    site.call(Method::PUT, "account", &helper.session, Some(body))
        .await;
    assert_eq!(team.register("").await.len(), 1);
    let former = team.register("?status=ended").await;
    assert_eq!(former[0]["name"], "Ana");
    assert_eq!(former[0]["email"], "helper@example.test");
    assert!(former[0]["endedAt"].is_string());

    // They may come back, without what they once had.
    let (_, token) = team.invited("helper@example.test", json!([])).await;
    assert_eq!(team.accept(&helper, &token).await.status, StatusCode::OK);
    assert_eq!(team.membership_of(&helper).await, id);
    assert!(team.permissions(&helper).await.is_empty());
    let back = team.register("?search=renamed").await;
    assert_eq!(back.len(), 1);
    assert!(back[0].get("endedAt").is_none());
    assert_eq!(
        team.actions().await,
        [
            "workspace.created",
            "member.suspended",
            "member.restored",
            "member.removed",
            "invitation.sent",
            "member.joined"
        ]
    );
    team.site.close().await;
}

/// P03-A10: who may act on whom.
#[tokio::test]
async fn nobody_suspends_or_removes_above_their_own_rights() {
    let team = Team::new().await;
    let (admin, admin_id) = team.join("admin@example.test", &["administrator"]).await;
    let (_, second_id) = team.join("second@example.test", &["administrator"]).await;
    let (lead, lead_id) = team.join("lead@example.test", &[]).await;
    let (_, helper_id) = team.join("helper@example.test", &["support"]).await;
    let (_, strong_id) = team.join("strong@example.test", &[]).await;
    let owner_id = team.membership_of(&team.owner).await;
    let rights = json!([
        { "permission": "tenant.members.suspend" },
        { "permission": "tenant.members.revoke" },
    ]);
    team.give(&team.owner, &lead_id, json!([]), rights).await;
    let more = json!([{ "permission": "tenant.settings.update" }]);
    team.give(&team.owner, &strong_id, json!([]), more).await;

    for (who, target) in [
        (&lead, &strong_id),
        (&lead, &admin_id),
        (&lead, &owner_id),
        (&lead, &lead_id),
        (&admin, &second_id),
        (&admin, &owner_id),
        (&admin, &admin_id),
        (&team.owner, &owner_id),
    ] {
        for what in ["suspend", "restore", "remove"] {
            let reply = team.act(who, target, what).await;
            let label = format!("{} {what} {target}", who.email);
            assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{label}");
        }
    }
    // Not even another owner touches an owner.
    let made = format!(
        "INSERT INTO membership_roles (id, tenant_id, membership_id, role)
         VALUES (gen_random_uuid(), '{}', '{second_id}', 'owner')",
        team.id
    );
    team.site.database.as_admin(made).await;
    let reply = team.act(&team.owner, &second_id, "remove").await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));

    for (who, target) in [(&lead, &helper_id), (&admin, &lead_id)] {
        let reply = team.act(who, target, "remove").await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    }
    let reply = team.act(&team.owner, &admin_id, "suspend").await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    team.site.close().await;
}

#[tokio::test]
async fn anyone_may_leave_except_the_last_owner() {
    let team = Team::new().await;
    let (helper, _) = team.join("helper@example.test", &["support"]).await;
    let (second, second_id) = team.join("second@example.test", &["owner"]).await;
    team.act(&team.owner, &second_id, "suspend").await;

    // Leaving is final, so it takes a recent proof of who one is.
    team.site.clock.advance(Duration::minutes(15));
    assert_eq!(refusal(&team.leave(&helper).await), (403, "NOT_CONFIRMED"));
    let helper = confirmed(&team.site, &helper).await;
    assert_eq!(team.leave(&helper).await.status, StatusCode::NO_CONTENT);
    assert_eq!(team.status(&helper, "").await, StatusCode::NOT_FOUND);
    assert_eq!(team.leave(&helper).await.status, StatusCode::NOT_FOUND);

    // Two owners at once: one of them stays.
    let owner = confirmed(&team.site, &team.owner).await;
    let second = confirmed(&team.site, &second).await;
    let (a, b) = tokio::join!(team.leave(&owner), team.leave(&second));
    let mut found = [a.status.as_u16(), b.status.as_u16()];
    found.sort_unstable();
    assert_eq!(found, [204, 409]);
    let last = if a.status == StatusCode::CONFLICT {
        assert_eq!(refusal(&a), (409, "LAST_OWNER"));
        &owner
    } else {
        assert_eq!(refusal(&b), (409, "LAST_OWNER"));
        &second
    };
    assert_eq!(refusal(&team.leave(last).await), (409, "LAST_OWNER"));
    assert_eq!(team.permissions(last).await.len(), 11);
    team.site.close().await;
}

#[tokio::test]
async fn the_register_is_searched_filtered_sorted_and_paged() {
    let team = Team::new().await;
    let (helper, helper_id) = team.join("helper@example.test", &["support"]).await;
    let desk = team.custom_role("Desk", &[]).await;
    let many = format!(
        "INSERT INTO users (id, first_name, last_name, email)
         SELECT gen_random_uuid(), 'Person', lpad(n::text, 2, '0'), 'p' || n || '@example.test'
           FROM generate_series(1, 60) AS n;
         INSERT INTO memberships (id, tenant_id, user_id, joined_at)
         SELECT gen_random_uuid(), '{0}', id, now() - make_interval(days => last_name::int)
           FROM users WHERE first_name = 'Person';
         INSERT INTO membership_roles (id, tenant_id, membership_id, role_id)
         SELECT gen_random_uuid(), '{0}', m.id, '{desk}'
           FROM memberships m JOIN users u ON u.id = m.user_id WHERE u.last_name = '07';
         UPDATE users SET display_name = 'Zoe' WHERE email = 'p1@example.test';",
        team.id
    );
    team.site.database.as_admin(many).await;

    for sort in ["name", "joined", "lastActive"] {
        let path = format!("/members?sort={sort}");
        let first = team.get(&team.owner, &path).await.body;
        assert_eq!(first["items"].as_array().unwrap().len(), 50);
        assert_eq!(first["more"], true);
        let last = first["items"][49]["membershipId"].as_str().unwrap();
        let path = format!("{path}&after={last}");
        let second = team.get(&team.owner, &path).await.body;
        assert_eq!(second["more"], false);
        let both = [&first, &second].map(|page| page["items"].as_array().unwrap().clone());
        let mut ids: Vec<_> = both
            .concat()
            .iter()
            .map(|one| one["membershipId"].to_string())
            .collect();
        assert_eq!(ids.len(), 62, "{sort}");
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 62, "{sort}: nobody twice");
    }
    let names = |items: Vec<Value>| -> Vec<String> {
        let names = items.iter().map(|one| one["name"].as_str().unwrap());
        names.map(str::to_owned).collect()
    };
    let by_name = names(team.register("").await);
    assert_eq!(by_name[..4], ["Ana", "Ana", "Person 02", "Person 03"]);
    let by_date = names(team.register("?sort=joined&search=person").await);
    assert_eq!(by_date[..2], ["Person 02", "Person 03"]);

    // Opening the workspace counts as being active, to the hour.
    team.get(&helper, "").await;
    let seen = || async {
        let items = team.register("?sort=lastActive").await;
        (
            items[0]["membershipId"].clone(),
            items[0]["lastActiveAt"].clone(),
        )
    };
    let before = seen().await;
    assert_eq!(before.0, json!(helper_id));
    team.site.clock.advance(Duration::minutes(59));
    team.get(&helper, "").await;
    assert_eq!(seen().await, before);
    team.site.clock.advance(Duration::minutes(1));
    team.get(&helper, "").await;
    assert_ne!(seen().await.1, before.1);

    for (query, expected) in [
        ("?search=ZOE", 1),
        ("?search=p1@example", 1),
        // Not a pattern.
        ("?search=%25", 0),
        ("?role=support", 1),
        ("?role=owner", 1),
        (&format!("?role={desk}"), 1),
        ("?status=suspended", 0),
        ("?status=ended", 0),
        ("?search=helper&role=support&status=active", 1),
    ] {
        assert_eq!(team.register(query).await.len(), expected, "{query}");
    }
    let item = &team.register(&format!("?role={desk}")).await[0];
    assert_eq!(item["roles"], json!([{ "id": desk, "name": "Desk" }]));
    for query in ["?sort=email", "?status=gone", "?role=boss", "?page=2"] {
        let path = format!("/members{query}");
        let reply = team.get(&team.owner, &path).await;
        assert_eq!(refusal(&reply), (400, "MALFORMED"), "{query}");
    }
    team.site.close().await;
}

/// A workspace sees its people while they belong to it, and nobody else.
#[tokio::test]
async fn people_are_visible_only_to_their_workspaces() {
    let team = Team::new().await;
    let (_, helper) = team.join("helper@example.test", &[]).await;
    let stranger = someone(&team.site, "stranger@example.test").await;
    create(&team.site, &stranger, "South").await;
    let tenant = team.id.parse().map(tickevents_core::id::TenantId).unwrap();
    let owner = team.site.user_id(team.owner.email).await;
    let visible = || async {
        let pool = &team.site.database.pool;
        let mut tx = TenantTx::begin(pool, owner, tenant).await.unwrap();
        count(tx.connection(), "users").await
    };
    assert_eq!(visible().await, 2);
    team.act(&team.owner, &helper, "suspend").await;
    assert_eq!(visible().await, 2);
    team.act(&team.owner, &helper, "remove").await;
    assert_eq!(visible().await, 1);
    team.site.close().await;
}

#[tokio::test]
async fn a_new_or_former_administrator_is_told() {
    let team = Team::new().await;
    let (_, helper) = team.join("helper@example.test", &[]).await;
    let give = |role: &str| {
        let roles = json!([{ "role": role }]);
        team.give(&team.owner, &helper, roles, json!([]))
    };
    give("support").await;
    assert!(team.site.mail().await.is_empty(), "not for every change");
    for (role, text) in [
        ("administrator", "made you an administrator"),
        ("support", "You are still a member"),
    ] {
        give(role).await;
        let mail = team.site.mail().await;
        assert_eq!(mail.len(), 1);
        assert!(mail[0].contains("To: helper@example.test"), "{}", mail[0]);
        assert!(mail[0].contains(text), "{}", mail[0]);
    }
    // Overtaken by something newer, with its own message.
    give("administrator").await;
    team.act(&team.owner, &helper, "remove").await;
    let mail = team.site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    assert!(mail[0].contains("no longer a member"));
    team.site.close().await;
}
