//! Registration, sign-in, recovery and sessions.

use std::time::Duration;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use tickevents_accounts::{AccountError, PAGE, Profile, Registration};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AppState,
    caller::{Anyone, Input, Person, end_cookie, open_cookies},
};
use crate::error::{ApiError, Problem};

/// Answers that could show whether an address has an account take at least this
/// long, so that small differences in the work behind them cannot be measured.
const STEADY: Duration = Duration::from_millis(500);

async fn steady<T>(work: impl Future<Output = Result<T, AccountError>>) -> Result<T, AccountError> {
    let (result, ()) = tokio::join!(work, tokio::time::sleep(STEADY));
    result
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct NewAccount {
    #[schema(max_length = 200)]
    first_name: String,
    /// Not everyone has one.
    #[schema(max_length = 200)]
    last_name: Option<String>,
    #[schema(format = "email")]
    email: String,
    /// 8 to 128 characters, and not a common breached password. Every account also
    /// has two-step sign-in before it uses a workspace (D-288).
    #[schema(value_type = String, format = "password", min_length = 8, max_length = 128)]
    password: SecretString,
    /// The published versions accepted on the form: exactly those that `GET /api/v1/legal`
    /// lists in force with `acceptance` `account`, written for everyone or organizers and
    /// for no single country. Missing ones are refused with `REQUIRED`, others with
    /// `OUT_OF_DATE`. None while none is asked.
    #[serde(default)]
    accepted_versions: Vec<Uuid>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct EmailOnly {
    #[schema(format = "email")]
    email: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Credentials {
    #[schema(format = "email")]
    email: String,
    #[schema(value_type = String, format = "password")]
    password: SecretString,
    /// From the authenticator app, or a recovery code. Asked for with
    /// `SECOND_STEP_NEEDED`; then send all of it again.
    #[schema(value_type = Option<String>, example = "123456")]
    code: Option<SecretString>,
    /// Keep the session when the browser closes. It still ends after 12 hours
    /// without use, and after 7 days.
    #[serde(default)]
    stay_signed_in: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct LinkAndPassword {
    /// The part of the link after `#`.
    #[schema(value_type = String)]
    token: SecretString,
    #[schema(value_type = String, format = "password")]
    password: SecretString,
}

/// What people say about themselves, and prefer. Send all of it: what is missing is
/// taken away.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Details {
    #[schema(max_length = 200)]
    first_name: String,
    #[schema(max_length = 200)]
    #[serde(skip_serializing_if = "Option::is_none")]
    last_name: Option<String>,
    /// What others see instead of the names.
    #[schema(max_length = 200)]
    #[serde(skip_serializing_if = "Option::is_none")]
    display_name: Option<String>,
    /// A language of the interface. Absent: decide from the browser.
    #[schema(example = "en")]
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    /// An IANA time zone. Absent: decide from the browser.
    #[schema(example = "Asia/Tokyo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    time_zone: Option<String>,
    /// ISO 3166-1 alpha-2.
    #[schema(example = "JP")]
    #[serde(skip_serializing_if = "Option::is_none")]
    country: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Account {
    id: Uuid,
    email: String,
    details: Details,
    /// Whether this person runs the platform and may open the console. The console's
    /// own routes check this again at every request.
    staff: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct LinkOnly {
    /// The part of the link after `#`.
    #[schema(value_type = String)]
    token: SecretString,
}

/// A browser the person has signed in with. A private window, or one whose cookies
/// were cleared, is a new one.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Device {
    id: Uuid,
    /// The one that makes this request.
    current: bool,
    /// Given by the person.
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[schema(example = "Firefox")]
    #[serde(skip_serializing_if = "Option::is_none")]
    browser: Option<String>,
    #[schema(example = "Android")]
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    /// Sessions still open on it.
    session_count: i64,
    #[serde(with = "time::serde::rfc3339")]
    first_signed_in_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    last_signed_in_at: OffsetDateTime,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Devices {
    items: Vec<Device>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DeviceName {
    /// Blank takes the name away.
    #[schema(max_length = 60)]
    name: String,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ActivityItem {
    /// Subject and verb. Clients translate the ones they know.
    #[schema(example = "session.started")]
    action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    browser: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    occurred_at: OffsetDateTime,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Activity {
    items: Vec<ActivityItem>,
    /// Give this as `before` for older ones. Absent at the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<Uuid>,
}

#[derive(Deserialize)]
pub(super) struct Before {
    before: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Identity {
    #[schema(value_type = String, format = "password")]
    password: SecretString,
    /// As when signing in.
    #[schema(value_type = Option<String>, example = "123456")]
    code: Option<SecretString>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct PasswordChange {
    #[schema(value_type = String, format = "password")]
    current_password: SecretString,
    /// As when signing in.
    #[schema(value_type = Option<String>, example = "123456")]
    code: Option<SecretString>,
    /// 8 to 128 characters, and not a common breached password. Every account also
    /// has two-step sign-in before it uses a workspace (D-288).
    #[schema(value_type = String, format = "password", min_length = 8, max_length = 128)]
    new_password: SecretString,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AppCode {
    #[schema(value_type = String, example = "123456")]
    code: SecretString,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SecondStep {
    enabled: bool,
    /// Recovery codes not used yet.
    recovery_codes_left: i64,
}

#[derive(Serialize, ToSchema)]
pub(super) struct AppSecret {
    /// Base32, for an authenticator app with the usual settings: SHA-1, six
    /// digits, 30 seconds. Shown once.
    secret: String,
}

#[derive(Serialize, ToSchema)]
pub(super) struct RecoveryCodes {
    /// Each works once. Shown only now.
    codes: Vec<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Session {
    id: Uuid,
    /// The one that makes this request.
    current: bool,
    /// Absent for sessions from before devices were known.
    #[serde(skip_serializing_if = "Option::is_none")]
    device_id: Option<Uuid>,
    /// The name its owner gave the device.
    #[serde(skip_serializing_if = "Option::is_none")]
    device_name: Option<String>,
    /// What the browser said about itself. Absent when it is not a known one.
    #[schema(example = "Firefox")]
    #[serde(skip_serializing_if = "Option::is_none")]
    browser: Option<String>,
    #[schema(example = "Android")]
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    /// Correct to about a minute.
    #[serde(with = "time::serde::rfc3339")]
    last_used_at: OffsetDateTime,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Sessions {
    items: Vec<Session>,
}

/// Create an account. The answer is the same if the address has one already; its
/// owner is told by email.
#[utoipa::path(
    post,
    path = "/api/v1/registrations",
    request_body = NewAccount,
    responses(
        (status = 202, description = "An email is on its way"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn register(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Input(input): Input<NewAccount>,
) -> Result<StatusCode, ApiError> {
    let new = Registration {
        first_name: input.first_name,
        last_name: input.last_name,
        email: input.email,
        password: input.password,
        accepted: input.accepted_versions,
    };
    steady(state.accounts.register(&caller, new)).await?;
    Ok(StatusCode::ACCEPTED)
}

/// Ask for another link to confirm an address. The answer never shows whether
/// there is an account.
#[utoipa::path(
    post,
    path = "/api/v1/email-verifications",
    request_body = EmailOnly,
    responses(
        (status = 202, description = "Accepted"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn request_verification(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Input(input): Input<EmailOnly>,
) -> Result<StatusCode, ApiError> {
    steady(state.accounts.request_verification(&caller, &input.email)).await?;
    Ok(StatusCode::ACCEPTED)
}

/// Confirm an address with the link sent to it and the chosen password, and sign in.
#[utoipa::path(
    post,
    path = "/api/v1/email-verifications/confirm",
    request_body = LinkAndPassword,
    responses(
        (status = 204, description = "Signed in. The session is in a cookie"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn verify_email(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Input(input): Input<LinkAndPassword>,
) -> Result<impl IntoResponse, ApiError> {
    let opened = state
        .accounts
        .verify_email(&caller, &input.token, &input.password)
        .await?;
    Ok((
        StatusCode::NO_CONTENT,
        open_cookies(state.environment, &opened)?,
    ))
}

/// Ask for a link to set a new password. The answer never shows whether there is
/// an account.
#[utoipa::path(
    post,
    path = "/api/v1/password-resets",
    request_body = EmailOnly,
    responses(
        (status = 202, description = "Accepted"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn request_reset(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Input(input): Input<EmailOnly>,
) -> Result<StatusCode, ApiError> {
    steady(state.accounts.request_reset(&caller, &input.email)).await?;
    Ok(StatusCode::ACCEPTED)
}

/// Set a new password with the link sent by email. Ends every session and does
/// not sign in.
#[utoipa::path(
    post,
    path = "/api/v1/password-resets/confirm",
    request_body = LinkAndPassword,
    responses(
        (status = 204, description = "Changed"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn reset_password(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Input(input): Input<LinkAndPassword>,
) -> Result<StatusCode, ApiError> {
    state
        .accounts
        .reset_password(&caller, &input.token, &input.password)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Sign in. One answer covers a wrong password, an unknown address and an address
/// that is not confirmed yet. With the right password, an account that uses
/// two-step sign-in answers `SECOND_STEP_NEEDED` until a code is sent too.
#[utoipa::path(
    post,
    path = "/api/v1/sessions",
    request_body = Credentials,
    responses(
        (status = 204, description = "Signed in. The session is in a cookie"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn sign_in(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Input(input): Input<Credentials>,
) -> Result<impl IntoResponse, ApiError> {
    let work = state.accounts.sign_in(
        &caller,
        &input.email,
        &input.password,
        input.code.as_ref(),
        input.stay_signed_in,
    );
    let opened = steady(work).await?;
    Ok((
        StatusCode::NO_CONTENT,
        open_cookies(state.environment, &opened)?,
    ))
}

/// Sign out of this browser. Works without a session too.
#[utoipa::path(
    delete,
    path = "/api/v1/sessions/current",
    responses((status = 204, description = "Signed out"))
)]
pub(super) async fn sign_out(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    person: Result<Person, ApiError>,
) -> Result<impl IntoResponse, ApiError> {
    match person {
        Ok(Person(person)) => {
            let (user, session) = (person.user, person.session);
            match state.accounts.end_session(&caller, user, session).await {
                // Not found: it was ended elsewhere a moment ago.
                Ok(()) | Err(AccountError::NotFound) => {}
                Err(error) => return Err(error.into()),
            }
        }
        Err(ApiError::NotSignedIn) => {}
        // Never say "signed out" when that is not certain.
        Err(error) => return Err(error),
    }
    Ok((StatusCode::NO_CONTENT, end_cookie(state.environment)?))
}

/// The person's own open sessions, most recently used first.
#[utoipa::path(
    get,
    path = "/api/v1/sessions",
    responses(
        (status = 200, body = Sessions),
        (status = 401, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn sessions(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Sessions>, ApiError> {
    let sessions = state.accounts.sessions(person.user).await?;
    let items = sessions
        .into_iter()
        .map(|session| Session {
            current: session.id == person.session,
            id: session.id,
            device_id: session.device_id,
            device_name: session.device_name,
            browser: session.browser,
            system: session.system,
            created_at: session.created_at,
            last_used_at: session.last_used_at,
        })
        .collect();
    Ok(Json(Sessions { items }))
}

/// End one of the person's own sessions.
#[utoipa::path(
    delete,
    path = "/api/v1/sessions/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Ended"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn end_session(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let id = id.parse().map_err(|_| ApiError::NotFound)?;
    state.accounts.end_session(&caller, person.user, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// End every session except this one.
#[utoipa::path(
    delete,
    path = "/api/v1/sessions/others",
    responses(
        (status = 204, description = "Ended"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn end_other_sessions(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
) -> Result<StatusCode, ApiError> {
    state.accounts.end_other_sessions(&caller, person).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The signed-in person.
#[utoipa::path(
    get,
    path = "/api/v1/account",
    responses(
        (status = 200, body = Account),
        (status = 401, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn account(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Account>, ApiError> {
    let account = state.accounts.account(person.user).await?;
    Ok(Json(Account {
        id: account.id,
        email: account.email,
        details: Details {
            first_name: account.first_name,
            last_name: account.last_name,
            display_name: account.display_name,
            language: account.language,
            time_zone: account.time_zone,
            country: account.country,
        },
        staff: account.staff,
    }))
}

/// Confirm who is using this session, before a sensitive change. Counts for 15
/// minutes, as signing in does. The session gets a new cookie.
#[utoipa::path(
    post,
    path = "/api/v1/sessions/current/confirm",
    request_body = Identity,
    responses(
        (status = 204, description = "Confirmed. The session is in a new cookie"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn confirm_identity(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Input(input): Input<Identity>,
) -> Result<impl IntoResponse, ApiError> {
    let opened = state
        .accounts
        .confirm_identity(&caller, person, &input.password, input.code.as_ref())
        .await?;
    Ok((
        StatusCode::NO_CONTENT,
        open_cookies(state.environment, &opened)?,
    ))
}

/// Change the password. Ends every other session, and gives this one a new cookie.
#[utoipa::path(
    put,
    path = "/api/v1/account/password",
    request_body = PasswordChange,
    responses(
        (status = 204, description = "Changed. The session is in a new cookie"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn change_password(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Input(input): Input<PasswordChange>,
) -> Result<impl IntoResponse, ApiError> {
    let (current, code) = (&input.current_password, input.code.as_ref());
    let opened = state
        .accounts
        .change_password(&caller, person, current, code, &input.new_password)
        .await?;
    Ok((
        StatusCode::NO_CONTENT,
        open_cookies(state.environment, &opened)?,
    ))
}

/// Whether the person uses two-step sign-in.
#[utoipa::path(
    get,
    path = "/api/v1/account/second-step",
    responses(
        (status = 200, body = SecondStep),
        (status = 401, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn second_step(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<SecondStep>, ApiError> {
    let step = state.accounts.second_step(person.user).await?;
    Ok(Json(SecondStep {
        enabled: step.enabled,
        recovery_codes_left: step.recovery_codes,
    }))
}

/// Get a secret for an authenticator app, the first one or one to replace it. Nothing
/// changes until a code from the app is confirmed. Needs a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/account/second-step",
    responses(
        (status = 200, body = AppSecret),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn prepare_second_step(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<AppSecret>, ApiError> {
    let secret = state.accounts.prepare_second_step(person).await?;
    Ok(Json(AppSecret {
        secret: secret.expose_secret().to_owned(),
    }))
}

/// Turn two-step sign-in on with a code from the app, or replace the app in use. Ends
/// every other session and returns new recovery codes. Needs a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/account/second-step/confirm",
    request_body = AppCode,
    responses(
        (status = 200, body = RecoveryCodes),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn enable_second_step(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Input(input): Input<AppCode>,
) -> Result<Json<RecoveryCodes>, ApiError> {
    let codes = state
        .accounts
        .enable_second_step(&caller, person, &input.code)
        .await?;
    Ok(Json(RecoveryCodes { codes }))
}

/// Turn two-step sign-in off. Needs a confirmed identity. Staff cannot.
#[utoipa::path(
    delete,
    path = "/api/v1/account/second-step",
    responses(
        (status = 204, description = "Off"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn disable_second_step(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
) -> Result<StatusCode, ApiError> {
    state.accounts.disable_second_step(&caller, person).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Replace the recovery codes. Needs a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/account/recovery-codes",
    responses(
        (status = 200, body = RecoveryCodes),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn renew_recovery_codes(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
) -> Result<Json<RecoveryCodes>, ApiError> {
    let codes = state.accounts.renew_recovery_codes(&caller, person).await?;
    Ok(Json(RecoveryCodes { codes }))
}

/// Change one's own details and preferences.
#[utoipa::path(
    put,
    path = "/api/v1/account",
    request_body = Details,
    responses(
        (status = 204, description = "Saved"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn change_account(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Input(input): Input<Details>,
) -> Result<StatusCode, ApiError> {
    let profile = Profile {
        first_name: input.first_name,
        last_name: input.last_name,
        display_name: input.display_name,
        language: input.language,
        time_zone: input.time_zone,
        country: input.country,
    };
    let (accounts, user) = (&state.accounts, person.user);
    accounts.change_profile(&caller, user, &profile).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Ask to use another address. A link goes to it, and nothing changes before that is
/// opened. The answer never shows whether the address has an account. Needs a
/// confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/account/email",
    request_body = EmailOnly,
    responses(
        (status = 202, description = "Accepted"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn request_email_change(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Input(input): Input<EmailOnly>,
) -> Result<StatusCode, ApiError> {
    let (accounts, email) = (&state.accounts, &input.email);
    steady(accounts.request_email_change(&caller, person, email)).await?;
    Ok(StatusCode::ACCEPTED)
}

/// Take the new address into use with the link sent to it. Works only where the same
/// person is signed in.
#[utoipa::path(
    post,
    path = "/api/v1/account/email/confirm",
    request_body = LinkOnly,
    responses(
        (status = 204, description = "Changed"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn confirm_email_change(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Input(input): Input<LinkOnly>,
) -> Result<StatusCode, ApiError> {
    let (accounts, token) = (&state.accounts, &input.token);
    accounts
        .confirm_email_change(&caller, person, token)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The browsers the person has signed in with, most recent first.
#[utoipa::path(
    get,
    path = "/api/v1/account/devices",
    responses(
        (status = 200, body = Devices),
        (status = 401, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn devices(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Devices>, ApiError> {
    let devices = state.accounts.devices(person).await?;
    let items = devices
        .into_iter()
        .map(|device| Device {
            id: device.id,
            current: device.current,
            name: device.name,
            browser: device.browser,
            system: device.system,
            session_count: device.sessions,
            first_signed_in_at: device.created_at,
            last_signed_in_at: device.last_used_at,
        })
        .collect();
    Ok(Json(Devices { items }))
}

/// Give a device a name.
#[utoipa::path(
    put,
    path = "/api/v1/account/devices/{id}",
    params(("id" = Uuid, Path)),
    request_body = DeviceName,
    responses(
        (status = 204, description = "Saved"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn name_device(
    State(state): State<AppState>,
    Person(person): Person,
    Path(id): Path<String>,
    Input(input): Input<DeviceName>,
) -> Result<StatusCode, ApiError> {
    let id = id.parse().map_err(|_| ApiError::NotFound)?;
    let accounts = &state.accounts;
    accounts.name_device(person.user, id, &input.name).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Forget a device and end every session on it.
#[utoipa::path(
    delete,
    path = "/api/v1/account/devices/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Forgotten"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn forget_device(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let id = id.parse().map_err(|_| ApiError::NotFound)?;
    let accounts = &state.accounts;
    accounts.forget_device(&caller, person.user, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What happened to the account lately, newest first: sign-ins, refused ones too, and
/// changes.
#[utoipa::path(
    get,
    path = "/api/v1/account/activity",
    params(("before" = Option<Uuid>, Query)),
    responses(
        (status = 200, body = Activity),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn activity(
    State(state): State<AppState>,
    Person(person): Person,
    Query(query): Query<Before>,
) -> Result<Json<Activity>, ApiError> {
    let before = match query.before {
        Some(before) => Some(before.parse().map_err(|_| ApiError::NotFound)?),
        None => None,
    };
    let events = state.accounts.activity(person.user, before).await?;
    let full = events.len() == PAGE;
    let next = events.last().filter(|_| full).map(|event| event.id);
    let items = events
        .into_iter()
        .map(|event| ActivityItem {
            action: event.action,
            browser: event.browser,
            system: event.system,
            occurred_at: event.occurred_at,
        })
        .collect();
    Ok(Json(Activity { items, next }))
}

/// Sign out everywhere, here too.
#[utoipa::path(
    delete,
    path = "/api/v1/sessions",
    responses(
        (status = 204, description = "Signed out everywhere"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn end_all_sessions(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
) -> Result<impl IntoResponse, ApiError> {
    let accounts = &state.accounts;
    accounts.end_all_sessions(&caller, person.user).await?;
    Ok((StatusCode::NO_CONTENT, end_cookie(state.environment)?))
}
