//! Registration, sign-in, recovery and sessions.

use std::time::Duration;

use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderName, HeaderValue, StatusCode, header},
    response::{AppendHeaders, IntoResponse},
};
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use tickevents_accounts::{AccountError, Registration, Secret};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AppState,
    caller::{Anyone, Input, Person, session_cookie},
};
use crate::error::{ApiError, Problem};

/// Answers that could show whether an address has an account take at least this
/// long, so that small differences in the work behind them cannot be measured.
const STEADY: Duration = Duration::from_millis(500);

async fn steady<T>(work: impl Future<Output = Result<T, AccountError>>) -> Result<T, AccountError> {
    let (result, ()) = tokio::join!(work, tokio::time::sleep(STEADY));
    result
}

type Cookie = AppendHeaders<[(HeaderName, HeaderValue); 1]>;

fn cookie(state: &AppState, secret: Option<&Secret>) -> Result<Cookie, ApiError> {
    let value = session_cookie(state.environment, secret)?;
    Ok(AppendHeaders([(header::SET_COOKIE, value)]))
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewAccount {
    #[schema(max_length = 200)]
    name: String,
    #[schema(format = "email")]
    email: String,
    /// 12 to 128 characters, and not a common breached password.
    #[schema(value_type = String, format = "password", min_length = 12, max_length = 128)]
    password: SecretString,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct EmailOnly {
    #[schema(format = "email")]
    email: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Credentials {
    #[schema(format = "email")]
    email: String,
    #[schema(value_type = String, format = "password")]
    password: SecretString,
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

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Account {
    id: Uuid,
    name: String,
    email: String,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Session {
    id: Uuid,
    /// The one that makes this request.
    current: bool,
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
        name: input.name,
        email: input.email,
        password: input.password,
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
    let secret = state
        .accounts
        .verify_email(&caller, &input.token, &input.password)
        .await?;
    Ok((StatusCode::NO_CONTENT, cookie(&state, Some(&secret))?))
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
/// that is not confirmed yet.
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
    let work = state
        .accounts
        .sign_in(&caller, &input.email, &input.password);
    let secret = steady(work).await?;
    Ok((StatusCode::NO_CONTENT, cookie(&state, Some(&secret))?))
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
    Ok((StatusCode::NO_CONTENT, cookie(&state, None)?))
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
        name: account.name,
        email: account.email,
    }))
}
