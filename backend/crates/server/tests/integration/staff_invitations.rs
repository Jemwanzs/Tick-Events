//! Inviting people to the staff (P04-M2, D-191 to D-193), through HTTP and past it,
//! against real PostgreSQL.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use tickevents_accounts::Secret;
use tickevents_tenancy::{LookupTx, StaffTx, UserTx};
use time::Duration;

use crate::{
    accounts::{Reply, Site, link_in},
    approvals::{COLLEAGUE, colleague},
    second_step::turn_on,
    staff::{OWNER, get, owner, refusal, sign_in},
    tenancy::{code, count},
    workspaces::{Team, create, someone},
};

const INVITED: &str = "invited@example.test";

async fn invite(site: &Site, session: &str, email: &str, roles: &[&str]) -> Reply {
    let body = json!({ "email": email, "roles": roles, "reason": "Joins the support team" });
    site.call(Method::POST, "staff/invitations", session, Some(body))
        .await
}

/// Invites with a role that goes out at once, and answers the invitation's id.
async fn invited(site: &Site, session: &str, email: &str) -> String {
    let reply = invite(site, session, email, &["support_administrator"]).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    assert_eq!(reply.body["outcome"], "sent");
    reply.body["invitationId"].as_str().unwrap().to_owned()
}

/// The link in the one invitation waiting in the mail.
async fn invitation_link(site: &Site) -> String {
    let mail = site.mail().await;
    let found: Vec<_> = mail
        .iter()
        .filter(|message| message.contains("/staff-invitation#"))
        .collect();
    assert_eq!(found.len(), 1, "{mail:#?}");
    link_in(found[0], "staff-invitation")
}

async fn open(site: &Site, token: &str) -> Reply {
    site.post("staff-invitations/open", json!({ "token": token }))
        .await
}

async fn accept(site: &Site, session: &str, token: &str) -> Reply {
    let body = json!({ "token": token });
    site.call(
        Method::POST,
        "staff-invitations/accept",
        session,
        Some(body),
    )
    .await
}

async fn invitations(site: &Site, session: &str) -> Vec<Value> {
    let reply = get(site, "staff/invitations", session).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["items"].as_array().unwrap().clone()
}

/// Someone registered, with two-step sign-in on and its notice read.
async fn protected(site: &Site, email: &str) -> (String, Vec<u8>) {
    let session = site.member(email).await;
    let (secret, _) = turn_on(site, &session).await;
    site.mail().await;
    (session, secret)
}

fn actions(trail: &Value) -> Vec<&str> {
    trail["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| record["action"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn an_invitation_makes_someone_staff_once() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (invitee, secret) = protected(&site, INVITED).await;
    // Signed in somewhere else as well. That session ends; this one stays.
    let elsewhere = sign_in(&site, INVITED, &secret, false).await.cookie();
    let id = invited(&site, &session, "  Invited@Example.test ").await;
    let token = invitation_link(&site).await;

    // The link says what it offers, also to someone not signed in.
    let opened = open(&site, &token).await;
    assert_eq!(opened.status, StatusCode::OK, "{}", opened.body);
    assert_eq!(opened.body["email"], "Invited@Example.test");
    assert_eq!(opened.body["roles"], json!(["support_administrator"]));
    let listed = invitations(&site, &session).await;
    assert_eq!(listed[0]["id"], id.as_str());
    assert_eq!(listed[0]["status"], "pending");
    assert_eq!(listed[0]["allowed"], json!(["resend", "withdraw"]));

    // Someone else signed in cannot use it.
    let (other, _) = protected(&site, "other@example.test").await;
    assert_eq!(
        refusal(&accept(&site, &other, &token).await),
        (403, "OTHER_ADDRESS")
    );
    assert_eq!(
        refusal(&accept(&site, "", &token).await),
        (401, "NOT_SIGNED_IN")
    );
    let wrong = Secret::generate().unwrap().expose();
    assert_eq!(
        refusal(&accept(&site, &invitee, &wrong).await),
        (422, "LINK_NOT_VALID")
    );
    assert_eq!(
        refusal(&accept(&site, &invitee, "short").await),
        (422, "LINK_NOT_VALID")
    );

    let reply = accept(&site, &invitee, &token).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let access = get(&site, "staff/access", &invitee).await;
    assert_eq!(access.body["roles"], json!(["support_administrator"]));
    assert_eq!(site.status(&elsewhere).await, StatusCode::UNAUTHORIZED);
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    assert!(
        mail[0].contains("You joined the Tick'Events staff"),
        "{}",
        mail[0]
    );

    // Once only.
    assert_eq!(
        refusal(&accept(&site, &invitee, &token).await),
        (422, "LINK_NOT_VALID")
    );
    assert_eq!(refusal(&open(&site, &token).await), (422, "LINK_NOT_VALID"));
    let listed = invitations(&site, &session).await;
    let user = site.user_id(INVITED).await.0;
    assert_eq!(listed[0]["status"], "accepted");
    assert_eq!(listed[0]["acceptedBy"], user.to_string());
    assert_eq!(listed[0]["allowed"], json!([]));

    // The register lists them, and platform history tells how.
    let member = get(&site, &format!("staff/members/{user}"), &session).await;
    assert_eq!(member.body["roles"], json!(["support_administrator"]));
    let history = get(&site, &format!("staff/members/{user}/history"), &session).await;
    assert_eq!(actions(&history.body), ["staff.joined"]);
    let audit = get(&site, "staff/audit", &session).await.body;
    assert_eq!(
        actions(&audit)[..2],
        ["staff.joined", "staff.invited"],
        "{audit}"
    );
    let invited_record = &audit["items"][1];
    assert_eq!(invited_record["targetKind"], "staff_invitation");
    assert_eq!(invited_record["targetName"], "Invited@Example.test");
    assert_eq!(invited_record["reason"], "Joins the support team");
    assert!(!invited_record["changes"].to_string().contains("@"));
    site.close().await;
}

#[tokio::test]
async fn joining_needs_a_protected_account_of_its_own() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;

    // Without two-step sign-in.
    let plain = site.member(INVITED).await;
    invited(&site, &session, INVITED).await;
    let token = invitation_link(&site).await;
    assert_eq!(
        refusal(&accept(&site, &plain, &token).await),
        (403, "SECOND_STEP_REQUIRED")
    );

    // An account that belongs to a workspace stays outside the staff (D-140).
    let member = someone(&site, "member@example.test").await;
    create(&site, &member, "North").await;
    invited(&site, &session, "member@example.test").await;
    let token = invitation_link(&site).await;
    assert_eq!(
        refusal(&accept(&site, &member.session, &token).await),
        (409, "WORKSPACE_ACCOUNT")
    );
    let account = get(&site, "account", &member.session).await;
    assert_eq!(account.body["staff"], json!(false));
    // Nothing was kept: the invitation still waits.
    let listed = invitations(&site, &session).await;
    assert_eq!(listed[0]["status"], "pending");

    // Nor does a staff account join twice.
    invited(&site, &session, "again@example.test").await;
    let token = invitation_link(&site).await;
    assert_eq!(
        refusal(&accept(&site, &session, &token).await),
        (409, "STAFF_ACCOUNT")
    );
    site.close().await;
}

#[tokio::test]
async fn high_roles_wait_for_a_second_person() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (admin, _) = colleague(&site, COLLEAGUE, &["super_administrator"]).await;
    site.mail().await;

    // Only an owner offers the owner role.
    let reply = invite(&site, &admin, INVITED, &["platform_owner"]).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));

    let reply = invite(&site, &session, INVITED, &["security_administrator"]).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
    assert_eq!(reply.body["outcome"], "requested");
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    // The owner is told about the request; the address hears nothing yet.
    let mail = site.mail().await;
    assert_eq!(mail.len(), 1, "{mail:#?}");
    assert!(!mail[0].contains("/staff-invitation#"));
    let listed = invitations(&site, &session).await;
    assert_eq!(listed[0]["status"], "awaiting_approval");
    assert_eq!(listed[0]["requestId"], request.as_str());
    assert_eq!(listed[0]["allowed"], json!([]));
    let shown = get(&site, &format!("staff/approvals/{request}"), &admin).await;
    assert_eq!(shown.body["kind"], "staff.invite");
    assert_eq!(
        shown.body["change"],
        json!({ "email": INVITED, "roles": ["security_administrator"] })
    );
    // It names an address, which is not changed afterwards.
    assert!(!shown.body["allowed"].to_string().contains("resubmit"));

    // Not twice for one address while it waits.
    let again = invite(&site, &session, INVITED, &["support_administrator"]).await;
    assert_eq!(again.body["errors"][0]["code"], "ALREADY_INVITED");

    let path = |step: &str| format!("staff/approvals/{request}/{step}");
    let approve = site
        .call(Method::POST, &path("approve"), &admin, Some(json!({})))
        .await;
    assert_eq!(approve.status, StatusCode::OK, "{}", approve.body);
    let done = site
        .call(Method::POST, &path("carry-out"), &session, None)
        .await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    assert_eq!(done.body["status"], "carried_out");
    let token = invitation_link(&site).await;
    let listed = invitations(&site, &session).await;
    assert_eq!(listed[0]["status"], "pending");

    let (invitee, _) = protected(&site, INVITED).await;
    let reply = accept(&site, &invitee, &token).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let access = get(&site, "staff/access", &invitee).await;
    assert_eq!(access.body["roles"], json!(["security_administrator"]));

    // A refused one ends, and the address may be invited again.
    let reply = invite(
        &site,
        &admin,
        "later@example.test",
        &["super_administrator"],
    )
    .await;
    let request = reply.body["requestId"].as_str().unwrap().to_owned();
    let note = json!({ "note": "Not this year" });
    let path = format!("staff/approvals/{request}/reject");
    let rejected = site.call(Method::POST, &path, &session, Some(note)).await;
    assert_eq!(rejected.status, StatusCode::OK, "{}", rejected.body);
    let listed = invitations(&site, &session).await;
    assert_eq!(listed[0]["status"], "not_approved");
    site.mail().await;
    invited(&site, &admin, "later@example.test").await;
    site.close().await;
}

#[tokio::test]
async fn only_staff_managers_invite() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (auditor, _) = colleague(&site, COLLEAGUE, &["platform_auditor"]).await;
    let (support, _) = colleague(&site, "support@example.test", &["support_administrator"]).await;

    // The register's readers see invitations; only managers send them.
    assert_eq!(invitations(&site, &auditor).await.len(), 0);
    let reply = invite(&site, &auditor, INVITED, &["platform_auditor"]).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));
    let reply = get(&site, "staff/invitations", &support).await;
    assert_eq!(refusal(&reply), (403, "NOT_ALLOWED"));

    // Everyone else learns nothing, a workspace owner included.
    let team = Team::new().await;
    for path in ["staff/invitations", "staff/invitations?before=x"] {
        let reply = team
            .site
            .call(Method::GET, path, &team.owner.session, None)
            .await;
        assert_eq!(refusal(&reply), (404, "NOT_FOUND"), "{path}");
    }
    let body = json!({ "email": INVITED, "roles": ["platform_owner"], "reason": "x" });
    let reply = team
        .site
        .call(
            Method::POST,
            "staff/invitations",
            &team.owner.session,
            Some(body),
        )
        .await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));
    team.site.close().await;

    // What cannot be accepted, one field at a time.
    let fields = |reply: &Reply| -> Vec<(String, String)> {
        reply.body["errors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| (e["field"].to_string(), e["code"].to_string()))
            .collect()
    };
    let body = json!({ "email": "not an address", "roles": [], "reason": " " });
    let reply = site
        .call(Method::POST, "staff/invitations", &session, Some(body))
        .await;
    assert_eq!(refusal(&reply), (422, "NOT_VALID"));
    assert_eq!(
        fields(&reply),
        [
            ("\"email\"".into(), "\"NOT_VALID\"".into()),
            ("\"roles\"".into(), "\"REQUIRED\"".into()),
            ("\"reason\"".into(), "\"REQUIRED\"".into())
        ]
    );
    let reply = invite(
        &site,
        &session,
        INVITED,
        &["support_administrator", "ruler"],
    )
    .await;
    assert_eq!(
        fields(&reply),
        [("\"roles\"".into(), "\"NOT_VALID\"".into())]
    );
    let reply = invite(&site, &session, COLLEAGUE, &["support_administrator"]).await;
    assert_eq!(reply.body["errors"][0]["code"], "ALREADY_STAFF");
    invited(&site, &session, INVITED).await;
    let reply = invite(
        &site,
        &session,
        "INVITED@example.test",
        &["platform_auditor"],
    )
    .await;
    assert_eq!(reply.body["errors"][0]["code"], "ALREADY_INVITED");

    // With a confirmed identity only.
    site.clock.advance(Duration::minutes(16));
    let reply = invite(&site, &session, "late@example.test", &["platform_auditor"]).await;
    assert_eq!(refusal(&reply), (403, "NOT_CONFIRMED"));
    site.close().await;
}

#[tokio::test]
async fn withdrawn_resent_and_old_links_stop_working() {
    let site = Site::open().await;
    let (session, secret) = owner(&site).await;
    let id = invited(&site, &session, INVITED).await;
    let first = invitation_link(&site).await;
    let step = |name: &str| format!("staff/invitations/{id}/{name}");

    // Sent again: a new link, and the old one stops working.
    let reply = site
        .call(Method::POST, &step("resend"), &session, None)
        .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    let second = invitation_link(&site).await;
    assert_ne!(first, second);
    assert_eq!(refusal(&open(&site, &first).await), (422, "LINK_NOT_VALID"));
    assert_eq!(open(&site, &second).await.status, StatusCode::OK);

    let reply = site
        .call(Method::POST, &step("withdraw"), &session, None)
        .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(
        refusal(&open(&site, &second).await),
        (422, "LINK_NOT_VALID")
    );
    let listed = invitations(&site, &session).await;
    assert_eq!(listed[0]["status"], "withdrawn");
    for name in ["resend", "withdraw"] {
        let reply = site.call(Method::POST, &step(name), &session, None).await;
        assert_eq!(refusal(&reply), (409, "STALE_VERSION"), "{name}");
    }
    let unknown = format!("staff/invitations/{}/withdraw", uuid::Uuid::nil());
    let reply = site.call(Method::POST, &unknown, &session, None).await;
    assert_eq!(refusal(&reply), (404, "NOT_FOUND"));

    // After seven days the link no longer works, and is not sent again.
    let id = invited(&site, &session, "later@example.test").await;
    let token = invitation_link(&site).await;
    site.clock.advance(Duration::days(7));
    assert_eq!(refusal(&open(&site, &token).await), (422, "LINK_NOT_VALID"));
    // Staff sessions end long before that.
    let session = sign_in(&site, OWNER, &secret, false).await.cookie();
    let listed = invitations(&site, &session).await;
    assert_eq!(listed[0]["status"], "expired");
    let path = format!("staff/invitations/{id}/resend");
    let reply = site.call(Method::POST, &path, &session, None).await;
    assert_eq!(refusal(&reply), (409, "STALE_VERSION"));
    site.close().await;
}

#[tokio::test]
async fn the_database_makes_staff_only_by_accepting() {
    let site = Site::open().await;
    let (session, _) = owner(&site).await;
    let (_, _) = protected(&site, INVITED).await;
    invited(&site, &session, INVITED).await;
    let token = invitation_link(&site).await;
    let hash = token.parse::<Secret>().unwrap().hash();
    let user = site.user_id(INVITED).await;
    let pool = &site.database.pool;

    // Holding the link, before accepting: nothing makes them staff.
    for statement in [
        "UPDATE users SET is_staff = true",
        "INSERT INTO staff_roles (user_id, role)
         SELECT current_user_id(), 'support_administrator'",
        "UPDATE staff_invitations SET status = 'accepted', accepted_by = gen_random_uuid(),
                accepted_at = now()",
    ] {
        let mut tx = LookupTx::secret(pool, &hash)
            .await
            .unwrap()
            .into_user(user)
            .await
            .unwrap();
        let error = sqlx::query(statement)
            .execute(tx.connection())
            .await
            .unwrap_err();
        assert!(
            ["23514", "42501", "23503"].contains(&code(&error).as_str()),
            "{statement}: {error}"
        );
    }
    // Nor a role that was not offered, after accepting.
    let mut tx = LookupTx::secret(pool, &hash)
        .await
        .unwrap()
        .into_user(user)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE staff_invitations SET status = 'accepted', accepted_by = current_user_id(),
                accepted_at = now()",
    )
    .execute(tx.connection())
    .await
    .unwrap();
    sqlx::query("UPDATE users SET is_staff = true")
        .execute(tx.connection())
        .await
        .unwrap();
    let error = sqlx::query(
        "INSERT INTO staff_roles (user_id, role) SELECT current_user_id(), 'platform_owner'",
    )
    .execute(tx.connection())
    .await
    .unwrap_err();
    assert_eq!(code(&error), "42501", "{error}");
    drop(tx);

    // Without the link, a person sees no invitation, and staff cannot accept for them.
    let mut tx = UserTx::begin(pool, user).await.unwrap();
    assert_eq!(count(tx.connection(), "staff_invitations").await, 0);
    assert_eq!(count(tx.connection(), "staff_invitation_links").await, 0);
    drop(tx);
    let owner = site.user_id(OWNER).await;
    let mut tx = StaffTx::begin(pool, owner).await.unwrap();
    let error = sqlx::query(
        "UPDATE staff_invitations SET status = 'accepted', accepted_by = $1, accepted_at = now()",
    )
    .bind(user.0)
    .execute(tx.connection())
    .await
    .unwrap_err();
    assert_eq!(code(&error), "42501", "{error}");
    drop(tx);
    let mut tx = StaffTx::begin(pool, owner).await.unwrap();
    let error = sqlx::query(
        "INSERT INTO staff_invitations (id, email, invited_by, reason, status)
         VALUES (gen_random_uuid(), 'x@example.test', $1, 'x', 'awaiting_approval')",
    )
    .bind(user.0)
    .execute(tx.connection())
    .await
    .unwrap_err();
    assert_eq!(code(&error), "42501", "{error}");
    drop(tx);

    // And nobody stops being staff through the application.
    let mut tx = UserTx::begin(pool, owner).await.unwrap();
    let error = sqlx::query("UPDATE users SET is_staff = false")
        .execute(tx.connection())
        .await
        .unwrap_err();
    assert_eq!(code(&error), "23514", "{error}");
    drop(tx);
    site.close().await;
}
