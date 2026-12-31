//! Routes and the rules applied to every request.

mod accounts;
mod caller;
mod governance;
mod health;
mod legal;
mod middleware;
mod passkeys;
mod people;
mod platform_discounts;
mod platform_features;
mod platform_integrations;
mod platform_legal;
mod platform_markets;
mod platform_people;
mod platform_plans;
mod platform_subscriptions;
mod platform_support;
mod platform_verification;
pub mod request_id;
mod staff;
mod status;
mod support;
mod system;
mod tenants;
mod workspaces;

use std::sync::Arc;

use axum::{
    Router,
    http::{HeaderValue, Method, header},
    middleware::from_fn_with_state,
    routing::{delete, get, post, put},
};
use sqlx::PgPool;
use tickevents_accounts::Accounts;
use tickevents_core::id::IdSource;
use tickevents_legal::Legal;
use tickevents_staff::Staff;
use tickevents_support::Support;
use tickevents_workspaces::Workspaces;
use tower_http::{catch_panic::CatchPanicLayer, cors::CorsLayer, limit::RequestBodyLimitLayer};
use utoipa::OpenApi;

use crate::{
    config::{ClientAddress, Environment, RequestLimits, WebOrigin},
    error::ApiError,
};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub environment: Environment,
    pub ids: Arc<dyn IdSource>,
    pub accounts: Arc<Accounts>,
    pub workspaces: Arc<Workspaces>,
    pub staff: Arc<Staff>,
    pub legal: Arc<Legal>,
    pub support: Arc<Support>,
    pub web_origin: WebOrigin,
    pub client_address: ClientAddress,
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Tick'Events API",
        description = "Private API for Tick'Events clients."
    ),
    paths(
        health::live,
        health::ready,
        status::status,
        system::status,
        accounts::register,
        accounts::request_verification,
        accounts::verify_email,
        accounts::request_reset,
        accounts::reset_password,
        accounts::sign_in,
        accounts::sign_out,
        accounts::sessions,
        accounts::end_session,
        accounts::end_other_sessions,
        accounts::confirm_identity,
        accounts::account,
        legal::documents,
        legal::document,
        legal::version,
        legal::account_terms,
        legal::accept,
        support::own_cases,
        support::open_own_case,
        support::own_case,
        support::reply_own_case,
        support::close_own_case,
        accounts::change_account,
        accounts::request_email_change,
        accounts::confirm_email_change,
        accounts::devices,
        accounts::name_device,
        accounts::forget_device,
        accounts::activity,
        accounts::end_all_sessions,
        accounts::change_password,
        accounts::second_step,
        accounts::prepare_second_step,
        accounts::enable_second_step,
        accounts::disable_second_step,
        accounts::renew_recovery_codes,
        passkeys::begin_passkey_sign_in,
        passkeys::finish_passkey_sign_in,
        passkeys::passkeys,
        passkeys::begin_passkey,
        passkeys::add_passkey,
        passkeys::rename_passkey,
        passkeys::remove_passkey,
        passkeys::begin_passkey_confirmation,
        passkeys::confirm_with_passkey,
        workspaces::create,
        workspaces::list,
        workspaces::open,
        workspaces::rename,
        workspaces::roles,
        workspaces::create_role,
        workspaces::change_role,
        workspaces::member_access,
        workspaces::set_member_access,
        people::members,
        people::suspend,
        people::restore,
        people::remove,
        people::leave,
        people::invitations,
        people::invite,
        people::resend,
        people::revoke_invitation,
        people::open_invitation,
        people::accept_invitation,
        governance::ownership,
        governance::offer_ownership,
        governance::accept_ownership,
        governance::end_ownership_offer,
        governance::archive,
        governance::reopen,
        governance::close,
        governance::security,
        governance::sign_out_member,
        governance::audit,
        staff::staff_access,
        staff::platform_audit,
        staff::platform_settings,
        staff::change_setting,
        staff::setting_history,
        staff::approvals,
        staff::approval,
        staff::approve,
        staff::reject,
        staff::return_approval,
        staff::cancel_approval,
        staff::resubmit_approval,
        staff::carry_out_approval,
        staff::staff_members,
        staff::staff_member,
        staff::staff_member_history,
        staff::change_staff_roles,
        staff::suspend_staff_member,
        staff::restore_staff_member,
        staff::end_staff_sessions,
        staff::staff_invitations,
        staff::invite_staff,
        staff::resend_staff_invitation,
        staff::withdraw_staff_invitation,
        staff::open_staff_invitation,
        staff::accept_staff_invitation,
        tenants::tenants,
        tenants::tenant,
        tenants::tenant_history,
        tenants::reveal_owner_email,
        tenants::suspend_tenant,
        tenants::restore_tenant,
        tenants::create_tenant,
        tenants::invite_tenant_owner,
        platform_people::people,
        platform_people::person,
        platform_people::person_history,
        platform_people::reveal_person_email,
        platform_people::restrict_person,
        platform_people::restore_person,
        platform_people::end_person_sessions,
        platform_markets::currencies,
        platform_markets::add_currency,
        platform_markets::change_currency,
        platform_markets::currency_history,
        platform_markets::languages,
        platform_markets::add_language,
        platform_markets::change_language,
        platform_markets::language_history,
        platform_markets::markets,
        platform_markets::create_market,
        platform_markets::market,
        platform_markets::change_market,
        platform_markets::set_market_state,
        platform_markets::set_market_prerequisite,
        platform_markets::market_history,
        platform_integrations::integrations,
        platform_integrations::register_integration,
        platform_integrations::integration,
        platform_integrations::change_integration,
        platform_integrations::set_integration_state,
        platform_integrations::propose_credentials,
        platform_integrations::revoke_credentials,
        platform_integrations::integration_history,
        platform_plans::plans,
        platform_plans::create_plan,
        platform_plans::plan,
        platform_plans::start_draft,
        platform_plans::plan_version,
        platform_plans::change_draft,
        platform_plans::publish_version,
        platform_plans::retire_version,
        platform_plans::archive_version,
        platform_plans::quote_version,
        platform_plans::plan_history,
        platform_subscriptions::subscriptions,
        platform_subscriptions::workspace_plan,
        platform_subscriptions::assign_plan,
        platform_subscriptions::extend_trial,
        platform_subscriptions::end_trial,
        platform_subscriptions::cancel_subscription,
        platform_features::features,
        platform_features::create_feature,
        platform_features::feature,
        platform_features::change_feature,
        platform_features::add_feature_rule,
        platform_features::remove_feature_rule,
        platform_features::feature_history,
        platform_discounts::discounts,
        platform_discounts::request_discount,
        platform_discounts::discount,
        platform_discounts::end_discount,
        platform_discounts::discount_history,
        platform_legal::legal_documents,
        platform_legal::create_legal_document,
        platform_legal::legal_document,
        platform_legal::start_legal_draft,
        platform_legal::legal_version,
        platform_legal::change_legal_draft,
        platform_verification::verification_setup,
        platform_verification::applicable_requirements,
        platform_verification::create_organizer_type,
        platform_verification::change_organizer_type,
        platform_verification::add_requirement,
        platform_verification::retire_requirement,
        platform_verification::verification_history,
        platform_verification::verification_cases,
        platform_verification::open_verification_case,
        platform_verification::verification_case,
        platform_verification::step_verification_case,
        platform_verification::verification_reviewers,
        platform_support::support_cases,
        platform_support::support_case,
        platform_support::step_support_case,
        platform_support::reply_support_case,
        platform_support::note_support_case,
        platform_support::support_agents,
        platform_legal::review_legal_draft,
        platform_legal::publish_legal_version,
        platform_legal::legal_history,
    ),
    components(schemas(crate::error::Problem))
)]
struct ApiDoc;

pub fn openapi_json() -> Result<String, serde_json::Error> {
    ApiDoc::openapi().to_pretty_json()
}

pub fn router(state: AppState, allowed_origins: &[HeaderValue], limits: RequestLimits) -> Router {
    let mut routes = Router::new()
        .route("/health/live", get(health::live))
        .route("/health/ready", get(health::ready))
        .route("/api/v1/status", get(status::status))
        .route("/api/v1/registrations", post(accounts::register))
        .route("/api/v1/legal", get(legal::documents))
        .route("/api/v1/legal/{reference}", get(legal::document))
        .route(
            "/api/v1/legal/{reference}/versions/{number}",
            get(legal::version),
        )
        .route("/api/v1/account/legal", get(legal::account_terms))
        .route("/api/v1/account/legal/acceptances", post(legal::accept))
        .route(
            "/api/v1/support/cases",
            get(support::own_cases).post(support::open_own_case),
        )
        .route("/api/v1/support/cases/{id}", get(support::own_case))
        .route(
            "/api/v1/support/cases/{id}/messages",
            post(support::reply_own_case),
        )
        .route(
            "/api/v1/support/cases/{id}/close",
            post(support::close_own_case),
        )
        .route(
            "/api/v1/email-verifications",
            post(accounts::request_verification),
        )
        .route(
            "/api/v1/email-verifications/confirm",
            post(accounts::verify_email),
        )
        .route("/api/v1/password-resets", post(accounts::request_reset))
        .route(
            "/api/v1/password-resets/confirm",
            post(accounts::reset_password),
        )
        .route(
            "/api/v1/sessions",
            get(accounts::sessions)
                .post(accounts::sign_in)
                .delete(accounts::end_all_sessions),
        )
        .route("/api/v1/sessions/current", delete(accounts::sign_out))
        .route(
            "/api/v1/sessions/others",
            delete(accounts::end_other_sessions),
        )
        .route("/api/v1/sessions/{id}", delete(accounts::end_session))
        .route(
            "/api/v1/sessions/current/confirm",
            post(accounts::confirm_identity),
        )
        .route(
            "/api/v1/sessions/current/passkey",
            post(passkeys::begin_passkey_confirmation),
        )
        .route(
            "/api/v1/sessions/current/passkey/confirm",
            post(passkeys::confirm_with_passkey),
        )
        .route(
            "/api/v1/passkey-sign-ins",
            post(passkeys::begin_passkey_sign_in),
        )
        .route(
            "/api/v1/passkey-sign-ins/confirm",
            post(passkeys::finish_passkey_sign_in),
        )
        .route(
            "/api/v1/account/passkeys",
            get(passkeys::passkeys).post(passkeys::begin_passkey),
        )
        .route(
            "/api/v1/account/passkeys/confirm",
            post(passkeys::add_passkey),
        )
        .route(
            "/api/v1/account/passkeys/{id}",
            put(passkeys::rename_passkey).delete(passkeys::remove_passkey),
        )
        .route(
            "/api/v1/account",
            get(accounts::account).put(accounts::change_account),
        )
        .route(
            "/api/v1/account/email",
            post(accounts::request_email_change),
        )
        .route(
            "/api/v1/account/email/confirm",
            post(accounts::confirm_email_change),
        )
        .route("/api/v1/account/devices", get(accounts::devices))
        .route(
            "/api/v1/account/devices/{id}",
            put(accounts::name_device).delete(accounts::forget_device),
        )
        .route("/api/v1/account/activity", get(accounts::activity))
        .route("/api/v1/account/password", put(accounts::change_password))
        .route(
            "/api/v1/account/second-step",
            get(accounts::second_step)
                .post(accounts::prepare_second_step)
                .delete(accounts::disable_second_step),
        )
        .route(
            "/api/v1/account/second-step/confirm",
            post(accounts::enable_second_step),
        )
        .route(
            "/api/v1/account/recovery-codes",
            post(accounts::renew_recovery_codes),
        )
        .route(
            "/api/v1/workspaces",
            get(workspaces::list).post(workspaces::create),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}",
            get(workspaces::open).put(workspaces::rename),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/roles",
            get(workspaces::roles).post(workspaces::create_role),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/roles/{roleId}",
            put(workspaces::change_role),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/members/{membershipId}/access",
            get(workspaces::member_access).put(workspaces::set_member_access),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/members",
            get(people::members),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/members/{membershipId}/suspend",
            post(people::suspend),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/members/{membershipId}/restore",
            post(people::restore),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/members/{membershipId}/remove",
            post(people::remove),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/leave",
            post(people::leave),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/invitations",
            get(people::invitations).post(people::invite),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/invitations/{invitationId}",
            delete(people::revoke_invitation),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/invitations/{invitationId}/resend",
            post(people::resend),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/ownership",
            get(governance::ownership).post(governance::offer_ownership),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/ownership/{offerId}",
            delete(governance::end_ownership_offer),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/ownership/{offerId}/accept",
            post(governance::accept_ownership),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/archive",
            post(governance::archive),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/reopen",
            post(governance::reopen),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/close",
            post(governance::close),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/security",
            get(governance::security),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/members/{membershipId}/sign-out",
            post(governance::sign_out_member),
        )
        .route(
            "/api/v1/workspaces/{workspaceId}/audit",
            get(governance::audit),
        )
        .route("/api/v1/invitations/open", post(people::open_invitation))
        .route(
            "/api/v1/invitations/accept",
            post(people::accept_invitation),
        )
        .route("/api/v1/staff/access", get(staff::staff_access))
        .route("/api/v1/staff/audit", get(staff::platform_audit))
        .route("/api/v1/staff/settings", get(staff::platform_settings))
        .route("/api/v1/staff/settings/{key}", put(staff::change_setting))
        .route(
            "/api/v1/staff/settings/{key}/history",
            get(staff::setting_history),
        )
        .route("/api/v1/staff/members", get(staff::staff_members))
        .route("/api/v1/staff/members/{id}", get(staff::staff_member))
        .route(
            "/api/v1/staff/members/{id}/history",
            get(staff::staff_member_history),
        )
        .route(
            "/api/v1/staff/members/{id}/roles",
            post(staff::change_staff_roles),
        )
        .route(
            "/api/v1/staff/members/{id}/suspend",
            post(staff::suspend_staff_member),
        )
        .route(
            "/api/v1/staff/members/{id}/restore",
            post(staff::restore_staff_member),
        )
        .route(
            "/api/v1/staff/members/{id}/end-sessions",
            post(staff::end_staff_sessions),
        )
        .route(
            "/api/v1/staff/tenants",
            get(tenants::tenants).post(tenants::create_tenant),
        )
        .route("/api/v1/staff/tenants/{id}", get(tenants::tenant))
        .route(
            "/api/v1/staff/tenants/{id}/history",
            get(tenants::tenant_history),
        )
        .route(
            "/api/v1/staff/tenants/{id}/owner-email",
            post(tenants::reveal_owner_email),
        )
        .route(
            "/api/v1/staff/tenants/{id}/suspend",
            post(tenants::suspend_tenant),
        )
        .route(
            "/api/v1/staff/tenants/{id}/restore",
            post(tenants::restore_tenant),
        )
        .route(
            "/api/v1/staff/tenants/{id}/owner-invitation",
            post(tenants::invite_tenant_owner),
        )
        .route("/api/v1/staff/people", get(platform_people::people))
        .route("/api/v1/staff/people/{id}", get(platform_people::person))
        .route(
            "/api/v1/staff/people/{id}/history",
            get(platform_people::person_history),
        )
        .route(
            "/api/v1/staff/people/{id}/email",
            post(platform_people::reveal_person_email),
        )
        .route(
            "/api/v1/staff/people/{id}/restrict",
            post(platform_people::restrict_person),
        )
        .route(
            "/api/v1/staff/people/{id}/restore",
            post(platform_people::restore_person),
        )
        .route(
            "/api/v1/staff/people/{id}/sign-out",
            post(platform_people::end_person_sessions),
        )
        .route(
            "/api/v1/staff/currencies",
            get(platform_markets::currencies).post(platform_markets::add_currency),
        )
        .route(
            "/api/v1/staff/currencies/{id}/status",
            post(platform_markets::change_currency),
        )
        .route(
            "/api/v1/staff/currencies/{id}/history",
            get(platform_markets::currency_history),
        )
        .route(
            "/api/v1/staff/languages",
            get(platform_markets::languages).post(platform_markets::add_language),
        )
        .route(
            "/api/v1/staff/languages/{id}",
            put(platform_markets::change_language),
        )
        .route(
            "/api/v1/staff/languages/{id}/history",
            get(platform_markets::language_history),
        )
        .route(
            "/api/v1/staff/markets",
            get(platform_markets::markets).post(platform_markets::create_market),
        )
        .route(
            "/api/v1/staff/markets/{id}",
            get(platform_markets::market).put(platform_markets::change_market),
        )
        .route(
            "/api/v1/staff/markets/{id}/state",
            post(platform_markets::set_market_state),
        )
        .route(
            "/api/v1/staff/markets/{id}/prerequisites/{item}",
            put(platform_markets::set_market_prerequisite),
        )
        .route(
            "/api/v1/staff/markets/{id}/history",
            get(platform_markets::market_history),
        )
        .route(
            "/api/v1/staff/integrations",
            get(platform_integrations::integrations)
                .post(platform_integrations::register_integration),
        )
        .route(
            "/api/v1/staff/integrations/{id}",
            get(platform_integrations::integration).put(platform_integrations::change_integration),
        )
        .route(
            "/api/v1/staff/integrations/{id}/state",
            post(platform_integrations::set_integration_state),
        )
        .route(
            "/api/v1/staff/integrations/{id}/credentials",
            post(platform_integrations::propose_credentials),
        )
        .route(
            "/api/v1/staff/integrations/{id}/credentials/revoke",
            post(platform_integrations::revoke_credentials),
        )
        .route(
            "/api/v1/staff/integrations/{id}/history",
            get(platform_integrations::integration_history),
        )
        .route(
            "/api/v1/staff/plans",
            get(platform_plans::plans).post(platform_plans::create_plan),
        )
        .route("/api/v1/staff/plans/{id}", get(platform_plans::plan))
        .route(
            "/api/v1/staff/plans/{id}/versions",
            post(platform_plans::start_draft),
        )
        .route(
            "/api/v1/staff/plans/{id}/versions/{version}",
            get(platform_plans::plan_version).put(platform_plans::change_draft),
        )
        .route(
            "/api/v1/staff/plans/{id}/versions/{version}/publish",
            post(platform_plans::publish_version),
        )
        .route(
            "/api/v1/staff/plans/{id}/versions/{version}/retire",
            post(platform_plans::retire_version),
        )
        .route(
            "/api/v1/staff/plans/{id}/versions/{version}/archive",
            post(platform_plans::archive_version),
        )
        .route(
            "/api/v1/staff/plans/{id}/versions/{version}/quote",
            post(platform_plans::quote_version),
        )
        .route(
            "/api/v1/staff/plans/{id}/history",
            get(platform_plans::plan_history),
        )
        .route(
            "/api/v1/staff/subscriptions",
            get(platform_subscriptions::subscriptions),
        )
        .route(
            "/api/v1/staff/subscriptions/{tenant}",
            get(platform_subscriptions::workspace_plan).post(platform_subscriptions::assign_plan),
        )
        .route(
            "/api/v1/staff/subscriptions/{tenant}/{id}/extend-trial",
            post(platform_subscriptions::extend_trial),
        )
        .route(
            "/api/v1/staff/subscriptions/{tenant}/{id}/end-trial",
            post(platform_subscriptions::end_trial),
        )
        .route(
            "/api/v1/staff/subscriptions/{tenant}/{id}/cancel",
            post(platform_subscriptions::cancel_subscription),
        )
        .route(
            "/api/v1/staff/features",
            get(platform_features::features).post(platform_features::create_feature),
        )
        .route(
            "/api/v1/staff/features/{id}",
            get(platform_features::feature).put(platform_features::change_feature),
        )
        .route(
            "/api/v1/staff/features/{id}/rules",
            post(platform_features::add_feature_rule),
        )
        .route(
            "/api/v1/staff/features/{id}/rules/{rule}/remove",
            post(platform_features::remove_feature_rule),
        )
        .route(
            "/api/v1/staff/features/{id}/history",
            get(platform_features::feature_history),
        )
        .route(
            "/api/v1/staff/discounts",
            get(platform_discounts::discounts).post(platform_discounts::request_discount),
        )
        .route(
            "/api/v1/staff/discounts/{id}",
            get(platform_discounts::discount),
        )
        .route(
            "/api/v1/staff/discounts/{id}/end",
            post(platform_discounts::end_discount),
        )
        .route(
            "/api/v1/staff/discounts/{id}/history",
            get(platform_discounts::discount_history),
        )
        .route(
            "/api/v1/staff/verification",
            get(platform_verification::verification_setup),
        )
        .route(
            "/api/v1/staff/verification/applicable",
            get(platform_verification::applicable_requirements),
        )
        .route(
            "/api/v1/staff/verification/organizer-types",
            post(platform_verification::create_organizer_type),
        )
        .route(
            "/api/v1/staff/verification/organizer-types/{id}",
            put(platform_verification::change_organizer_type),
        )
        .route(
            "/api/v1/staff/verification/requirements",
            post(platform_verification::add_requirement),
        )
        .route(
            "/api/v1/staff/verification/requirements/{id}/retire",
            post(platform_verification::retire_requirement),
        )
        .route(
            "/api/v1/staff/verification/history/{id}",
            get(platform_verification::verification_history),
        )
        .route(
            "/api/v1/staff/verification/cases",
            get(platform_verification::verification_cases)
                .post(platform_verification::open_verification_case),
        )
        .route(
            "/api/v1/staff/verification/cases/{id}",
            get(platform_verification::verification_case),
        )
        .route(
            "/api/v1/staff/verification/cases/{id}/steps",
            post(platform_verification::step_verification_case),
        )
        .route(
            "/api/v1/staff/verification/reviewers",
            get(platform_verification::verification_reviewers),
        )
        .route(
            "/api/v1/staff/support/cases",
            get(platform_support::support_cases),
        )
        .route(
            "/api/v1/staff/support/cases/{id}",
            get(platform_support::support_case),
        )
        .route(
            "/api/v1/staff/support/cases/{id}/steps",
            post(platform_support::step_support_case),
        )
        .route(
            "/api/v1/staff/support/cases/{id}/replies",
            post(platform_support::reply_support_case),
        )
        .route(
            "/api/v1/staff/support/cases/{id}/notes",
            post(platform_support::note_support_case),
        )
        .route(
            "/api/v1/staff/support/agents",
            get(platform_support::support_agents),
        )
        .route(
            "/api/v1/staff/legal",
            get(platform_legal::legal_documents).post(platform_legal::create_legal_document),
        )
        .route(
            "/api/v1/staff/legal/{id}",
            get(platform_legal::legal_document),
        )
        .route(
            "/api/v1/staff/legal/{id}/versions",
            post(platform_legal::start_legal_draft),
        )
        .route(
            "/api/v1/staff/legal/{id}/versions/{version}",
            get(platform_legal::legal_version).put(platform_legal::change_legal_draft),
        )
        .route(
            "/api/v1/staff/legal/{id}/versions/{version}/review",
            post(platform_legal::review_legal_draft),
        )
        .route(
            "/api/v1/staff/legal/{id}/versions/{version}/publish",
            post(platform_legal::publish_legal_version),
        )
        .route(
            "/api/v1/staff/legal/{id}/history",
            get(platform_legal::legal_history),
        )
        .route(
            "/api/v1/staff/invitations",
            get(staff::staff_invitations).post(staff::invite_staff),
        )
        .route(
            "/api/v1/staff/invitations/{id}/resend",
            post(staff::resend_staff_invitation),
        )
        .route(
            "/api/v1/staff/invitations/{id}/withdraw",
            post(staff::withdraw_staff_invitation),
        )
        .route(
            "/api/v1/staff-invitations/open",
            post(staff::open_staff_invitation),
        )
        .route(
            "/api/v1/staff-invitations/accept",
            post(staff::accept_staff_invitation),
        )
        .route("/api/v1/staff/approvals", get(staff::approvals))
        .route("/api/v1/staff/approvals/{id}", get(staff::approval))
        .route("/api/v1/staff/approvals/{id}/approve", post(staff::approve))
        .route("/api/v1/staff/approvals/{id}/reject", post(staff::reject))
        .route(
            "/api/v1/staff/approvals/{id}/return",
            post(staff::return_approval),
        )
        .route(
            "/api/v1/staff/approvals/{id}/cancel",
            post(staff::cancel_approval),
        )
        .route(
            "/api/v1/staff/approvals/{id}/resubmit",
            post(staff::resubmit_approval),
        )
        .route(
            "/api/v1/staff/approvals/{id}/carry-out",
            post(staff::carry_out_approval),
        );

    // A developer tool. It does not exist in production.
    if state.environment != Environment::Production {
        routes = routes.route("/api/v1/system/status", get(system::status));
    }

    let mut routes = routes
        .fallback(|| async { ApiError::NotFound })
        .method_not_allowed_fallback(|| async { ApiError::MethodNotAllowed })
        .layer(from_fn_with_state(state.clone(), middleware::same_origin))
        .layer(RequestBodyLimitLayer::new(limits.body_bytes))
        .layer(from_fn_with_state(limits.time, middleware::time_limit))
        .layer(CatchPanicLayer::custom(middleware::panic_response));

    if !allowed_origins.is_empty() {
        routes = routes.layer(
            CorsLayer::new()
                .allow_origin(allowed_origins.to_vec())
                .allow_methods([Method::GET])
                .allow_headers([header::CONTENT_TYPE]),
        );
    }

    // Outermost, so that every response gets headers, an ID and a log line.
    routes
        .layer(from_fn_with_state(
            state.clone(),
            middleware::security_headers,
        ))
        .layer(from_fn_with_state(state.clone(), middleware::trace))
        .with_state(state)
}
