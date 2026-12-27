//! Passkeys: signing in with one, keeping them, and confirming who one is with
//! one (D-289, D-197).
//!
//! Each use is a ceremony of two requests. The first returns options for
//! `navigator.credentials` and a `ceremony` value; the second sends what the
//! device answered, with that value. A ceremony works once, for five minutes.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tickevents_accounts::Ceremony;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AppState,
    caller::{Anyone, Input, Person, open_cookies},
    workspaces::Created,
};
use crate::error::{ApiError, Problem};

/// A ceremony that has begun.
#[derive(Serialize, ToSchema)]
pub(super) struct PasskeyCeremony {
    /// Send it back with the answer. Works once, for five minutes.
    ceremony: String,
    /// The `publicKey` options for `navigator.credentials.create` or `.get`, with
    /// binary values in base64url without padding.
    #[schema(value_type = std::collections::HashMap<String, serde_json::Value>)]
    options: Value,
}

impl From<Ceremony> for PasskeyCeremony {
    fn from(ceremony: Ceremony) -> Self {
        Self {
            ceremony: ceremony.secret.expose(),
            options: ceremony.options,
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct PasskeySignIn {
    #[schema(value_type = String)]
    ceremony: SecretString,
    /// What `navigator.credentials.get` gave, as `PublicKeyCredential.toJSON()` writes
    /// it.
    #[schema(value_type = std::collections::HashMap<String, serde_json::Value>)]
    credential: Value,
    /// As when signing in with a password.
    #[serde(default)]
    stay_signed_in: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PasskeyAnswer {
    #[schema(value_type = String)]
    ceremony: SecretString,
    /// What `navigator.credentials.get` gave, as `PublicKeyCredential.toJSON()` writes
    /// it.
    #[schema(value_type = std::collections::HashMap<String, serde_json::Value>)]
    credential: Value,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewPasskey {
    #[schema(value_type = String)]
    ceremony: SecretString,
    /// What `navigator.credentials.create` gave, as `PublicKeyCredential.toJSON()`
    /// writes it.
    #[schema(value_type = std::collections::HashMap<String, serde_json::Value>)]
    credential: Value,
    /// So that the person can tell their passkeys apart.
    #[schema(max_length = 60)]
    name: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PasskeyName {
    #[schema(max_length = 60)]
    name: String,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PasskeyItem {
    id: Uuid,
    name: String,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    /// Absent until it is first used to sign in or confirm.
    #[serde(with = "time::serde::rfc3339::option")]
    #[serde(skip_serializing_if = "Option::is_none")]
    last_used_at: Option<OffsetDateTime>,
    /// The device keeps a copy elsewhere, such as in the person's cloud account, so
    /// their other devices may have it too.
    synced: bool,
}

#[derive(Serialize, ToSchema)]
pub(super) struct Passkeys {
    items: Vec<PasskeyItem>,
}

/// Begin signing in with a passkey. No address is asked for: the device says which
/// account its passkey belongs to.
#[utoipa::path(
    post,
    path = "/api/v1/passkey-sign-ins",
    responses(
        (status = 200, body = PasskeyCeremony),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn begin_passkey_sign_in(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
) -> Result<Json<PasskeyCeremony>, ApiError> {
    let ceremony = state.accounts.begin_passkey_sign_in(&caller).await?;
    Ok(Json(ceremony.into()))
}

/// Sign in with what the device answered. A passkey counts as both steps of two-step
/// sign-in. One answer covers every refusal: an unknown passkey, one made for
/// another site, a wrong answer, or a ceremony that is used or too old.
#[utoipa::path(
    post,
    path = "/api/v1/passkey-sign-ins/confirm",
    request_body = PasskeySignIn,
    responses(
        (status = 204, description = "Signed in. The session is in a cookie"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn finish_passkey_sign_in(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Input(input): Input<PasskeySignIn>,
) -> Result<impl IntoResponse, ApiError> {
    let opened = state
        .accounts
        .finish_passkey_sign_in(
            &caller,
            &input.ceremony,
            input.credential,
            input.stay_signed_in,
        )
        .await?;
    Ok((
        StatusCode::NO_CONTENT,
        open_cookies(state.environment, &opened)?,
    ))
}

/// The person's own passkeys, newest first.
#[utoipa::path(
    get,
    path = "/api/v1/account/passkeys",
    responses(
        (status = 200, body = Passkeys),
        (status = 401, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn passkeys(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<Passkeys>, ApiError> {
    let items = state
        .accounts
        .passkeys(person.user)
        .await?
        .into_iter()
        .map(|passkey| PasskeyItem {
            id: passkey.id,
            name: passkey.name,
            created_at: passkey.created_at,
            last_used_at: passkey.last_used_at,
            synced: passkey.synced,
        })
        .collect();
    Ok(Json(Passkeys { items }))
}

/// Begin adding a passkey. Needs a confirmed identity. At most ten; with ten, the
/// answer is 422 with `TOO_MANY` for `passkeys`.
#[utoipa::path(
    post,
    path = "/api/v1/account/passkeys",
    responses(
        (status = 200, body = PasskeyCeremony),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn begin_passkey(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<PasskeyCeremony>, ApiError> {
    let ceremony = state.accounts.begin_passkey(person).await?;
    Ok(Json(ceremony.into()))
}

/// Add the passkey the device made, in the session that began the ceremony. Needs a
/// confirmed identity. The owner is told by email.
#[utoipa::path(
    post,
    path = "/api/v1/account/passkeys/confirm",
    request_body = NewPasskey,
    responses(
        (status = 201, body = Created),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn add_passkey(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Input(input): Input<NewPasskey>,
) -> Result<impl IntoResponse, ApiError> {
    let id = state
        .accounts
        .add_passkey(
            &caller,
            person,
            &input.ceremony,
            input.credential,
            &input.name,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

/// Rename one of the person's passkeys.
#[utoipa::path(
    put,
    path = "/api/v1/account/passkeys/{id}",
    params(("id" = Uuid, Path)),
    request_body = PasskeyName,
    responses(
        (status = 204, description = "Saved"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn rename_passkey(
    State(state): State<AppState>,
    Person(person): Person,
    Path(id): Path<String>,
    Input(input): Input<PasskeyName>,
) -> Result<StatusCode, ApiError> {
    let id = id.parse().map_err(|_| ApiError::NotFound)?;
    let accounts = &state.accounts;
    accounts
        .rename_passkey(person.user, id, &input.name)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove one of the person's passkeys. Needs a confirmed identity. The owner is told
/// by email. Sessions stay; end them separately.
#[utoipa::path(
    delete,
    path = "/api/v1/account/passkeys/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn remove_passkey(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let id = id.parse().map_err(|_| ApiError::NotFound)?;
    state.accounts.remove_passkey(&caller, person, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Begin confirming who is using this session with one of their passkeys, in place of
/// the password and code. 404 when they have none.
#[utoipa::path(
    post,
    path = "/api/v1/sessions/current/passkey",
    responses(
        (status = 200, body = PasskeyCeremony),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn begin_passkey_confirmation(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<PasskeyCeremony>, ApiError> {
    let ceremony = state.accounts.begin_passkey_confirmation(person).await?;
    Ok(Json(ceremony.into()))
}

/// Confirm who is using this session with what the device answered. Counts for 15
/// minutes, as the password does. The session gets a new cookie.
#[utoipa::path(
    post,
    path = "/api/v1/sessions/current/passkey/confirm",
    request_body = PasskeyAnswer,
    responses(
        (status = 204, description = "Confirmed. The session is in a new cookie"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 429, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn confirm_with_passkey(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Input(input): Input<PasskeyAnswer>,
) -> Result<impl IntoResponse, ApiError> {
    let opened = state
        .accounts
        .confirm_with_passkey(&caller, person, &input.ceremony, input.credential)
        .await?;
    Ok((
        StatusCode::NO_CONTENT,
        open_cookies(state.environment, &opened)?,
    ))
}
