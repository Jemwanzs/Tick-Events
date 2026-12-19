//! Ownership, the state of a workspace, its security settings and its history,
//! through HTTP against real PostgreSQL.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_core::id::TenantId;
use tickevents_tenancy::TenantTx;
use time::Duration;

use crate::{
    accounts::Reply,
    second_step::turn_on,
    tenancy::code,
    workspaces::{Someone, Team, confirmed, create, someone},
};

fn refusal(reply: &Reply) -> (u16, &str) {
    (
        reply.status.as_u16(),
        reply.body["code"].as_str().unwrap_or_default(),
    )
}

const DONE: StatusCode = StatusCode::NO_CONTENT;

impl Team {
    async fn offer_to(&self, who: &Someone, membership: &str, stay: bool) -> Reply {
        let body = json!({ "membershipId": membership, "stay": stay });
        self.call(who, Method::POST, "/ownership", Some(body)).await
    }

    async fn offered(&self, who: &Someone, membership: &str, stay: bool) -> String {
        let reply = self.offer_to(who, membership, stay).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
        reply.body["id"].as_str().unwrap().to_owned()
    }

    async fn take(&self, who: &Someone, offer: &str) -> Reply {
        let path = format!("/ownership/{offer}/accept");
        self.call(who, Method::POST, &path, None).await
    }

    async fn end_offer(&self, who: &Someone, offer: &str) -> Reply {
        let path = format!("/ownership/{offer}");
        self.call(who, Method::DELETE, &path, None).await
    }

    /// The open offer as this person sees it.
    async fn offer_seen(&self, who: &Someone) -> Value {
        let reply = self.get(who, "/ownership").await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        reply.body["offer"].clone()
    }

    async fn roles_of(&self, membership: &str) -> Vec<String> {
        let sql = format!(
            "SELECT role FROM membership_roles WHERE membership_id = '{membership}' ORDER BY role"
        );
        let mut tx = self.tx().await;
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_all(tx.connection())
            .await
            .unwrap()
    }

    /// Past the API, as the person who created the workspace.
    async fn tx(&self) -> TenantTx {
        let user = self.site.user_id(self.owner.email).await;
        let tenant = TenantId(self.id.parse().unwrap());
        TenantTx::begin_even_archived(&self.site.database.pool, user, tenant)
            .await
            .unwrap()
    }

    async fn version(&self, who: &Someone) -> i64 {
        self.get(who, "").await.body["version"].as_i64().unwrap()
    }

    /// Archives, reopens or closes, with the version of now.
    async fn change(&self, who: &Someone, to: &str) -> Reply {
        let body = json!({ "version": self.version(&self.owner).await });
        self.call(who, Method::POST, &format!("/{to}"), Some(body))
            .await
    }

    async fn set_state(&self, state: &str) {
        let sql = format!(
            "ALTER TABLE tenants DISABLE TRIGGER tenants_status;
             UPDATE tenants SET status = '{state}' WHERE id = '{}';
             ALTER TABLE tenants ENABLE TRIGGER tenants_status;",
            self.id
        );
        self.site.database.as_admin(sql).await;
    }

    async fn require(&self, who: &Someone, required: bool) -> Reply {
        let body =
            json!({ "version": self.version(&self.owner).await, "secondStepRequired": required });
        self.call(who, Method::PUT, "/security", Some(body)).await
    }

    async fn sign_out(&self, who: &Someone, membership: &str) -> Reply {
        let path = format!("/members/{membership}/sign-out");
        self.call(who, Method::POST, &path, None).await
    }

    async fn history(&self, who: &Someone, query: &str) -> Vec<Value> {
        let reply = self.get(who, &format!("/audit{query}")).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        reply.body["items"].as_array().unwrap().clone()
    }

    async fn last_action(&self) -> String {
        self.audit().await.pop().unwrap().0
    }
}

/// P03-A11: both people act, and ownership moves in one step.
#[tokio::test]
async fn ownership_moves_when_the_other_person_accepts() {
    let team = Team::new().await;
    let (helper, helper_id) = team.join("helper@example.test", &["support"]).await;
    let (other, _) = team.join("other@example.test", &["administrator"]).await;
    let owner_id = team.membership_of(&team.owner).await;

    let offer = team.offered(&team.owner, &helper_id, false).await;
    let mail = team.site.mail().await;
    assert_eq!(mail.len(), 1);
    assert!(mail[0].contains("To: helper@example.test"), "{}", mail[0]);
    assert!(mail[0].contains("7 days"), "{}", mail[0]);
    // Nothing has changed yet.
    assert_eq!(team.roles_of(&helper_id).await, ["support"]);
    for who in [&team.owner, &helper] {
        let seen = team.offer_seen(who).await;
        assert_eq!(seen["id"], json!(offer));
        assert_eq!(seen["toMembershipId"], json!(helper_id));
        assert_eq!(seen["stays"], false);
    }
    // It is between those two. An administrator neither sees nor answers it.
    assert_eq!(team.offer_seen(&other).await, Value::Null);
    for reply in [
        team.take(&other, &offer).await,
        team.take(&team.owner, &offer).await,
        team.end_offer(&other, &offer).await,
    ] {
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    }

    assert_eq!(team.take(&helper, &offer).await.status, DONE);
    assert_eq!(team.roles_of(&helper_id).await, ["owner", "support"]);
    assert_eq!(team.roles_of(&owner_id).await, ["administrator"]);
    let (action, changes) = team.audit().await.pop().unwrap();
    assert_eq!(action, "ownership.transferred");
    assert_eq!(changes["from"]["to"], json!(owner_id));
    let mut mail = team.site.mail().await;
    mail.sort();
    assert_eq!(mail.len(), 2, "{mail:#?}");
    let has = |address: &str, text: &str| {
        mail.iter()
            .any(|one| one.contains(&format!("To: {address}")) && one.contains(text))
    };
    assert!(has("helper@example.test", "You are now an owner"));
    assert!(has("owner@example.test", "You handed over a workspace"));

    // Used up, and the former owner has no say any more.
    let again = team.take(&helper, &offer).await;
    assert_eq!(refusal(&again), (404, "NOT_FOUND"));
    let reply = team.offer_to(&team.owner, &helper_id, false).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = team.change(&team.owner, "close").await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    team.site.close().await;
}

#[tokio::test]
async fn an_owner_may_add_another_and_stay() {
    let team = Team::new().await;
    let (helper, helper_id) = team.join("helper@example.test", &[]).await;
    let (third, third_id) = team.join("third@example.test", &[]).await;
    let owner_id = team.membership_of(&team.owner).await;
    let offer = team.offered(&team.owner, &helper_id, true).await;
    assert_eq!(team.take(&helper, &offer).await.status, DONE);
    assert_eq!(team.roles_of(&helper_id).await, ["owner"]);
    assert_eq!(team.roles_of(&owner_id).await, ["owner"]);
    let mail = team.site.mail().await;
    assert!(
        mail.iter().any(|one| one.contains("You are still one")),
        "{mail:#?}"
    );
    let reply = team.offer_to(&team.owner, &helper_id, true).await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    assert_eq!(reply.body["errors"][0]["code"], "IS_OWNER");

    // Every earlier owner hears of a new one, not only who offered.
    let offer = team.offered(&helper, &third_id, true).await;
    team.site.mail().await;
    assert_eq!(team.take(&third, &offer).await.status, DONE);
    let mail = team.site.mail().await;
    assert_eq!(mail.len(), 3, "{mail:#?}");
    team.site.close().await;
}

/// An offer is worth what its author still is, and ends in several ways.
#[tokio::test]
async fn an_offer_ends_with_time_refusal_replacement_or_its_author() {
    let team = Team::new().await;
    let (helper, helper_id) = team.join("helper@example.test", &[]).await;
    let (other, other_id) = team.join("other@example.test", &[]).await;

    let offer = team.offered(&team.owner, &helper_id, false).await;
    assert_eq!(team.end_offer(&helper, &offer).await.status, DONE);
    assert_eq!(team.last_action().await, "ownership.declined");
    assert_eq!(refusal(&team.take(&helper, &offer).await).0, 404);

    let offer = team.offered(&team.owner, &helper_id, false).await;
    assert_eq!(team.end_offer(&team.owner, &offer).await.status, DONE);
    assert_eq!(team.last_action().await, "ownership.withdrawn");
    assert_eq!(refusal(&team.take(&helper, &offer).await).0, 404);
    let gone = team.end_offer(&team.owner, &offer).await;
    assert_eq!(refusal(&gone), (404, "NOT_FOUND"));

    let first = team.offered(&team.owner, &helper_id, false).await;
    let second = team.offered(&team.owner, &other_id, false).await;
    assert_eq!(refusal(&team.take(&helper, &first).await).0, 404);
    assert_eq!(team.offer_seen(&helper).await, Value::Null);

    // The author is suspended, which no member can do to an owner, but staff can.
    let owner_id = team.membership_of(&team.owner).await;
    let set = |status: &str| {
        format!("UPDATE memberships SET status = '{status}' WHERE id = '{owner_id}'")
    };
    team.site.database.as_admin(set("suspended")).await;
    assert_eq!(refusal(&team.take(&other, &second).await).0, 404);
    team.site.database.as_admin(set("active")).await;

    // A week on.
    let old = "UPDATE ownership_offers SET expires_at = '2027-02-20 06:00+00'";
    team.site.database.as_admin(old).await;
    assert_eq!(refusal(&team.take(&other, &second).await).0, 404);
    assert_eq!(team.offer_seen(&other).await, Value::Null);
    assert_eq!(team.roles_of(&other_id).await, [""; 0]);

    let reply = team.offer_to(&team.owner, &owner_id, true).await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    let nobody = "0197d000-0000-7000-8000-000000000000";
    let reply = team.offer_to(&team.owner, nobody, true).await;
    assert_eq!(reply.body["errors"][0]["code"], "NOT_VALID");
    team.site.close().await;
}

/// P03-A11: a session left open is not enough on either side.
#[tokio::test]
async fn both_sides_show_who_they_are() {
    let team = Team::new().await;
    let (helper, helper_id) = team.join("helper@example.test", &[]).await;
    team.site.clock.advance(Duration::minutes(15));
    let reply = team.offer_to(&team.owner, &helper_id, false).await;
    assert_eq!(refusal(&reply), (403, "NOT_CONFIRMED"));
    for to in ["archive", "close"] {
        let reply = team.change(&team.owner, to).await;
        assert_eq!(refusal(&reply), (403, "NOT_CONFIRMED"), "{to}");
    }
    let owner = confirmed(&team.site, &team.owner).await;
    let offer = team.offered(&owner, &helper_id, false).await;
    let reply = team.take(&helper, &offer).await;
    assert_eq!(refusal(&reply), (403, "NOT_CONFIRMED"));
    let helper = confirmed(&team.site, &helper).await;
    assert_eq!(team.take(&helper, &offer).await.status, DONE);
    team.site.close().await;
}

/// Whatever happens at the same moment, someone still owns the workspace.
#[tokio::test]
async fn an_owner_always_remains() {
    let team = Team::new().await;
    let site = &team.site;
    for (round, email) in ["a@example.test", "b@example.test", "c@example.test"]
        .into_iter()
        .enumerate()
    {
        let id = create(site, &team.owner, &format!("Round {round}")).await;
        let person = someone(site, email).await;
        let membership = uuid::Uuid::now_v7().to_string();
        let user = site.user_id(email).await.0;
        let sql = format!(
            "INSERT INTO memberships (id, tenant_id, user_id)
             VALUES ('{membership}', '{id}', '{user}')"
        );
        site.database.as_admin(sql).await;
        let call = |who: &Someone, method: Method, path: String, body: Option<Value>| {
            let (path, session) = (format!("workspaces/{id}{path}"), who.session.clone());
            async move { site.call(method, &path, &session, body).await }
        };
        let body = json!({ "membershipId": membership, "stay": false });
        let made = call(&team.owner, Method::POST, "/ownership".into(), Some(body)).await;
        let offer = made.body["id"].as_str().unwrap().to_owned();
        tokio::join!(
            call(
                &person,
                Method::POST,
                format!("/ownership/{offer}/accept"),
                None
            ),
            call(&person, Method::POST, "/leave".into(), None),
            call(&team.owner, Method::POST, "/leave".into(), None),
        );
        let check = format!(
            "DO $$ BEGIN ASSERT (
                 SELECT count(*) FROM membership_roles r JOIN memberships m ON m.id = r.membership_id
                  WHERE r.role = 'owner' AND m.status = 'active' AND m.tenant_id = '{id}') >= 1;
             END $$;"
        );
        site.database.as_admin(check).await;
        site.mail().await;
    }
    team.site.close().await;
}

#[tokio::test]
async fn offers_are_limited() {
    let team = Team::new().await;
    let (helper, helper_id) = team.join("helper@example.test", &[]).await;
    for _ in 0..10 {
        team.offered(&team.owner, &helper_id, true).await;
    }
    let reply = team.offer_to(&team.owner, &helper_id, true).await;
    assert_eq!(refusal(&reply), (429, "TOO_MANY_ATTEMPTS"));
    // Whoever may not do it uses nothing up and hears the real reason.
    for _ in 0..11 {
        let reply = team.offer_to(&helper, &helper_id, true).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    }
    team.site.close().await;
}

/// D-142: an owner archives, reopens and closes, and nothing else.
#[tokio::test]
async fn an_owner_archives_reopens_and_closes() {
    let team = Team::new().await;
    let (admin, _) = team.join("admin@example.test", &["administrator"]).await;
    let reply = team.change(&team.owner, "archive").await;
    assert_eq!(refusal(&reply), (409, "WRONG_STATE"), "a draft");
    team.set_state("active").await;
    for to in ["archive", "reopen", "close"] {
        let reply = team.change(&admin, to).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"), "{to}");
    }
    let body = Some(json!({ "version": 99 }));
    let reply = team.call(&team.owner, Method::POST, "/archive", body).await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));

    assert_eq!(team.change(&team.owner, "archive").await.status, DONE);
    assert_eq!(team.get(&team.owner, "").await.body["status"], "archived");
    let again = team.change(&team.owner, "archive").await;
    assert_eq!(refusal(&again), (409, "WRONG_STATE"));
    // Still readable, and nothing else can be changed.
    let actions = team.history(&admin, "").await;
    assert_eq!(actions[0]["action"], "workspace.archived");
    let reply = team.require(&admin, true).await;
    assert_eq!(refusal(&reply), (409, "WORKSPACE_READ_ONLY"));
    let own = team.membership_of(&admin).await;
    let reply = team.offer_to(&team.owner, &own, true).await;
    assert_eq!(refusal(&reply), (409, "WORKSPACE_READ_ONLY"));

    assert_eq!(team.change(&team.owner, "reopen").await.status, DONE);
    assert_eq!(team.get(&team.owner, "").await.body["status"], "active");
    let again = team.change(&team.owner, "reopen").await;
    assert_eq!(refusal(&again), (409, "WRONG_STATE"));

    assert_eq!(team.change(&team.owner, "archive").await.status, DONE);
    assert!(team.site.mail().await.is_empty());
    assert_eq!(team.change(&team.owner, "close").await.status, DONE);
    let mail = team.site.mail().await;
    assert_eq!(mail.len(), 1);
    assert!(mail[0].contains("A workspace was closed"), "{}", mail[0]);
    for who in [&team.owner, &admin] {
        assert_eq!(team.status(who, "").await, StatusCode::NOT_FOUND);
    }
    // Its records are all still there.
    let kept = format!(
        "DO $$ BEGIN ASSERT (SELECT count(*) FROM memberships WHERE tenant_id = '{0}') = 2
                        AND (SELECT count(*) FROM audit_events WHERE tenant_id = '{0}') = 5; END $$;",
        team.id
    );
    team.site.database.as_admin(kept).await;
    team.site.close().await;
}

/// An owner cannot lift what staff imposed, even past the service.
#[tokio::test]
async fn only_staff_open_restrict_and_suspend() {
    let team = Team::new().await;
    for (from, to) in [
        ("draft", "active"),
        ("draft", "pending_verification"),
        ("pending_verification", "active"),
        ("pending_verification", "draft"),
        ("active", "restricted"),
        ("active", "suspended"),
        ("restricted", "active"),
        ("restricted", "suspended"),
    ] {
        team.set_state(from).await;
        let mut tx = team.tx().await;
        let error = sqlx::query("UPDATE tenants SET status = $1")
            .bind(to)
            .execute(tx.connection())
            .await
            .unwrap_err();
        assert_eq!(code(&error), "42501", "{from} to {to}");
    }
    team.set_state("restricted").await;
    for to in ["archive", "reopen", "close"] {
        let reply = team.change(&team.owner, to).await;
        assert_eq!(refusal(&reply), (409, "WRONG_STATE"), "{to}");
    }
    team.site.close().await;
}

#[tokio::test]
async fn a_workspace_can_ask_for_two_step_sign_in() {
    let team = Team::new().await;
    let (helper, helper_id) = team.join("helper@example.test", &["support"]).await;
    let read = || async { team.get(&team.owner, "/security").await.body };
    let before = read().await;
    assert_eq!(before["secondStepRequired"], false);
    assert_eq!(before["activeMembers"], 2);
    assert_eq!(before["withSecondStep"], 0);

    // Nobody locks themselves out.
    let reply = team.require(&team.owner, true).await;
    assert_eq!(refusal(&reply), (403, "SECOND_STEP_REQUIRED"));
    turn_on(&team.site, &team.owner.session).await;
    assert_eq!(team.require(&team.owner, true).await.status, DONE);
    let (action, changes) = team.audit().await.pop().unwrap();
    assert_eq!(action, "workspace.security_changed");
    assert_eq!(
        changes["secondStepRequired"],
        json!({ "from": false, "to": true })
    );
    let now = read().await;
    assert_eq!(now["secondStepRequired"], true);
    assert_eq!(now["withSecondStep"], 1);

    // From the next request, whatever it is. The way out is their own account.
    for path in ["", "/ownership", "/roles"] {
        let reply = team.get(&helper, path).await;
        assert_eq!(refusal(&reply), (403, "SECOND_STEP_REQUIRED"), "{path:?}");
    }
    let leave = team.call(&helper, Method::POST, "/leave", None).await;
    assert_eq!(refusal(&leave), (403, "SECOND_STEP_REQUIRED"));
    turn_on(&team.site, &helper.session).await;
    assert_eq!(team.status(&helper, "").await, StatusCode::OK);

    // Someone who replaces their app is out only until the new one is on.
    let off = team
        .site
        .call(Method::DELETE, "account/second-step", &helper.session, None)
        .await;
    assert_eq!(off.status, DONE, "{}", off.body);
    assert_eq!(team.status(&helper, "").await, StatusCode::FORBIDDEN);
    turn_on(&team.site, &helper.session).await;
    assert_eq!(team.status(&helper, "").await, StatusCode::OK);

    // The register says who has it, to those who look after security.
    let second_step = |items: Value| {
        let items = items["items"].as_array().unwrap().clone();
        let one = items
            .iter()
            .find(|one| one["membershipId"] == json!(helper_id));
        one.unwrap().get("secondStep").cloned()
    };
    let list = team.get(&team.owner, "/members").await.body;
    assert_eq!(second_step(list), Some(json!(true)));
    let rights = json!([{ "permission": "tenant.members.read" }]);
    team.give(&team.owner, &helper_id, json!([]), rights).await;
    let list = team.get(&helper, "/members").await.body;
    assert_eq!(second_step(list), None);
    assert_eq!(team.require(&team.owner, false).await.status, DONE);
    team.site.close().await;
}

/// The workspace learns whether, never what.
#[tokio::test]
async fn nobody_reaches_the_second_step_of_someone_else() {
    let team = Team::new().await;
    let (helper, _) = team.join("helper@example.test", &[]).await;
    turn_on(&team.site, &helper.session).await;
    let mut tx = team.tx().await;
    let seen: i64 = sqlx::query_scalar("SELECT count(*) FROM user_factors")
        .fetch_one(tx.connection())
        .await
        .unwrap();
    assert_eq!(seen, 0);
    let changed = sqlx::query("UPDATE users SET has_second_step = false WHERE has_second_step")
        .execute(tx.connection())
        .await
        .unwrap();
    assert_eq!(changed.rows_affected(), 0);
    drop(tx);
    team.site.close().await;
}

#[tokio::test]
async fn a_member_is_signed_out_of_this_workspace_only() {
    let team = Team::new().await;
    let (helper, helper_id) = team.join("helper@example.test", &["support"]).await;
    let (admin, admin_id) = team.join("admin@example.test", &["administrator"]).await;
    let (_, second_id) = team.join("second@example.test", &["administrator"]).await;
    let own = create(&team.site, &helper, "Own").await;
    let owner_id = team.membership_of(&team.owner).await;
    for (who, target) in [
        (&admin, &second_id),
        (&admin, &owner_id),
        (&admin, &admin_id),
    ] {
        let reply = team.sign_out(who, target).await;
        assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    }

    assert_eq!(team.sign_out(&admin, &helper_id).await.status, DONE);
    assert_eq!(team.last_action().await, "member.signed_out");
    for path in ["", "/ownership"] {
        let reply = team.get(&helper, path).await;
        assert_eq!(refusal(&reply), (403, "NOT_CONFIRMED"), "{path:?}");
    }
    let mail = team.site.mail().await;
    assert!(mail[0].contains("signed you out of it"), "{}", mail[0]);
    // Their account and their other workspaces are their own affair.
    assert_eq!(team.site.status(&helper.session).await, StatusCode::OK);
    let path = format!("workspaces/{own}");
    let other = team
        .site
        .call(Method::GET, &path, &helper.session, None)
        .await;
    assert_eq!(other.status, StatusCode::OK);

    team.site.clock.advance(Duration::seconds(1));
    let helper = confirmed(&team.site, &helper).await;
    assert_eq!(team.status(&helper, "").await, StatusCode::OK);
    team.site.close().await;
}

#[tokio::test]
async fn the_history_names_people_is_filtered_and_paged() {
    let team = Team::new().await;
    let (_, helper_id) = team.join("helper@example.test", &["support"]).await;
    let (_, other_id) = team.join("other@example.test", &["support"]).await;
    for id in [&helper_id, &other_id] {
        let path = format!("/members/{id}/suspend");
        let body = Some(json!({ "reason": "On holiday" }));
        let reply = team.call(&team.owner, Method::POST, &path, body).await;
        assert_eq!(reply.status, DONE);
    }
    let path = format!("/members/{helper_id}/remove");
    let body = Some(json!({ "reason": null }));
    team.call(&team.owner, Method::POST, &path, body).await;

    let actions = |items: &[Value]| -> Vec<String> {
        let names = items.iter().map(|one| one["action"].as_str().unwrap());
        names.map(str::to_owned).collect()
    };
    let all = team.history(&team.owner, "").await;
    assert_eq!(
        actions(&all),
        [
            "member.removed",
            "member.suspended",
            "member.suspended",
            "workspace.created"
        ]
    );
    let owner_id = team.membership_of(&team.owner).await;
    assert_eq!(
        all[2]["by"],
        json!({ "membershipId": owner_id, "name": "Ana" })
    );
    assert_eq!(all[2]["reason"], "On holiday");
    // Someone who has left keeps the name they had here.
    assert_eq!(all[2]["targetId"], json!(helper_id));
    assert_eq!(all[2]["targetName"], "Ana");
    assert!(all[3].get("targetName").is_none());

    let one = team
        .history(&team.owner, &format!("?member={helper_id}"))
        .await;
    assert_eq!(actions(&one), ["member.removed", "member.suspended"]);
    let one = team
        .history(&team.owner, &format!("?member={owner_id}"))
        .await;
    assert_eq!(one.len(), 4, "what they did");

    // What another workspace did does not show, not even by the same person.
    create(&team.site, &team.owner, "Second").await;
    assert_eq!(team.history(&team.owner, "").await.len(), 4);

    let many = format!(
        "INSERT INTO audit_events (id, tenant_id, action, target_kind, target_id, occurred_at)
         SELECT gen_random_uuid(), '{0}', 'test.made', 'workspace', '{0}', '2020-01-01'
           FROM generate_series(1, 60)",
        team.id
    );
    team.site.database.as_admin(many).await;
    let first = team.get(&team.owner, "/audit").await.body;
    assert_eq!(first["more"], true);
    assert!(first["items"][49].get("by").is_none(), "the system");
    let last = first["items"][49]["id"].as_str().unwrap();
    let second = team
        .get(&team.owner, &format!("/audit?before={last}"))
        .await
        .body;
    assert_eq!(second["more"], false);
    let mut ids: Vec<String> = [&first, &second]
        .iter()
        .flat_map(|page| page["items"].as_array().unwrap())
        .map(|one| one["id"].to_string())
        .collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 64);
    for query in ["?member=me", "?page=2"] {
        let reply = team.get(&team.owner, &format!("/audit{query}")).await;
        assert_eq!(refusal(&reply), (400, "MALFORMED"));
    }
    team.site.close().await;
}

/// The same without luck: while one change of owners is under way, the next waits for
/// its result instead of counting an owner who is about to go.
#[tokio::test]
async fn a_change_of_owners_waits_for_the_one_before() {
    let team = Team::new().await;
    let (_, second_id) = team.join("second@example.test", &["owner"]).await;
    let mut tx = team.tx().await;
    sqlx::query("SELECT id FROM tenants FOR NO KEY UPDATE")
        .execute(tx.connection())
        .await
        .unwrap();
    sqlx::query("UPDATE memberships SET status = 'suspended' WHERE id = $1::uuid")
        .bind(&second_id)
        .execute(tx.connection())
        .await
        .unwrap();
    let (left, ()) = tokio::join!(
        team.call(&team.owner, Method::POST, "/leave", None),
        async {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            tx.commit().await.unwrap();
        }
    );
    assert_eq!(refusal(&left), (409, "LAST_OWNER"));
    team.site.close().await;
}
