//! API errors in the RFC 9457 problem format.

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;
use tickevents_accounts::AccountError;
use time::Duration;
use utoipa::ToSchema;

use crate::http::request_id;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("The request cannot be read")]
    Malformed,
    /// Each field that cannot be accepted, with a code for the client.
    #[error("Some values cannot be accepted")]
    Invalid(Vec<(&'static str, &'static str)>),
    #[error("The link does not work. It may have been used already or be too old")]
    LinkNotValid,
    #[error("Wrong email address or password, or the address is not confirmed yet")]
    WrongCredentials,
    #[error("The passkey was not accepted. Start again")]
    PasskeyRefused,
    /// The password was right. Send it again with a code.
    #[error("This account needs a code as well")]
    SecondStepNeeded,
    #[error("The code is wrong, too old or used already")]
    WrongCode,
    /// The client asks for the password, confirms, and tries again.
    #[error("Confirm who you are first")]
    NotConfirmed,
    /// Staff run Tick'Events itself. They belong to no workspace and always use
    /// two-step sign-in.
    #[error("A staff account cannot do this")]
    StaffAccount,
    /// Staff use an account that never belonged to a workspace (D-140). The client
    /// suggests registering another address.
    #[error("This account belongs, or belonged, to a workspace. Staff use a separate account")]
    WorkspaceAccount,
    #[error("Sign in first")]
    NotSignedIn,
    /// For a member without the right. Everyone else gets [`ApiError::NotFound`].
    #[error("You do not have permission to do this")]
    NotAllowed,
    #[error("This workspace is archived. Nothing in it can be changed")]
    WorkspaceReadOnly,
    /// The client leads to the account's own security page.
    #[error("This workspace asks its members for two-step sign-in. Turn it on first")]
    SecondStepRequired,
    /// Such as archiving a draft.
    #[error("The workspace cannot go from its state to that one")]
    WrongState,
    /// The workspace would have nobody left who runs it.
    #[error("The last owner cannot leave. Close the workspace, or hand it over first")]
    LastOwner,
    /// A market uses it, so it stays enabled (D-294).
    #[error("A market uses this, so it stays enabled")]
    InUse,
    /// The client offers to sign in with the invited address.
    #[error("This invitation is for another email address")]
    OtherAddress,
    #[error("You are a member of this workspace already")]
    AlreadyMember,
    #[error("Someone else changed this in the meantime. Load it again")]
    Stale,
    /// Another request to change the same thing is still open.
    #[error("A request to change this is open already")]
    RequestOpen,
    /// Such as a second click on "approve".
    #[error("The request cannot go from its state to that one")]
    RequestState,
    #[error("The request has expired. Start a new one")]
    RequestExpired,
    #[error("Someone else has to decide on your own request")]
    OwnRequest,
    /// Nobody else may approve it, and the wait of D-148 is not over.
    #[error("Your own request has to wait before you may approve it yourself")]
    StillWaiting,
    /// The request has failed and cannot be carried out.
    #[error("What the request would change has changed since. Start a new one")]
    TargetChanged,
    #[error("This page may not make changes here")]
    OriginNotAllowed,
    /// Try again after this many seconds.
    #[error("Too many attempts. Try again later")]
    TooManyAttempts(i64),
    #[error("Not found")]
    NotFound,
    #[error("Method not allowed")]
    MethodNotAllowed,
    #[error("Request too large")]
    PayloadTooLarge,
    #[error("The request took too long")]
    Timeout,
    #[error("The service is temporarily unavailable")]
    Unavailable,
    #[error("Something went wrong")]
    Internal,
}

/// The body of every error response.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    /// Short description for developers. Clients translate `code` instead.
    pub title: String,
    pub status: u16,
    /// Stable identifier for the kind of error.
    pub code: &'static str,
    /// Quote this when reporting a problem.
    pub request_id: Option<String>,
    /// Which fields to correct.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<FieldProblem>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FieldProblem {
    #[schema(example = "password")]
    pub field: &'static str,
    #[schema(example = "TOO_SHORT")]
    pub code: &'static str,
}

impl ApiError {
    /// Rounded up, so that the next attempt is not a moment too early.
    pub fn too_many(wait: Duration) -> Self {
        let part = i64::from(wait.subsec_nanoseconds() > 0);
        Self::TooManyAttempts(wait.whole_seconds() + part)
    }

    fn parts(&self) -> (StatusCode, &'static str) {
        match self {
            Self::Malformed => (StatusCode::BAD_REQUEST, "MALFORMED"),
            Self::Invalid(_) => (StatusCode::UNPROCESSABLE_ENTITY, "NOT_VALID"),
            Self::LinkNotValid => (StatusCode::UNPROCESSABLE_ENTITY, "LINK_NOT_VALID"),
            Self::WrongCredentials => (StatusCode::UNAUTHORIZED, "WRONG_CREDENTIALS"),
            Self::PasskeyRefused => (StatusCode::UNAUTHORIZED, "PASSKEY_REFUSED"),
            Self::SecondStepNeeded => (StatusCode::UNAUTHORIZED, "SECOND_STEP_NEEDED"),
            Self::WrongCode => (StatusCode::UNPROCESSABLE_ENTITY, "WRONG_CODE"),
            Self::NotConfirmed => (StatusCode::FORBIDDEN, "NOT_CONFIRMED"),
            Self::StaffAccount => (StatusCode::CONFLICT, "STAFF_ACCOUNT"),
            Self::WorkspaceAccount => (StatusCode::CONFLICT, "WORKSPACE_ACCOUNT"),
            Self::NotSignedIn => (StatusCode::UNAUTHORIZED, "NOT_SIGNED_IN"),
            Self::NotAllowed => (StatusCode::FORBIDDEN, "NOT_ALLOWED"),
            Self::WorkspaceReadOnly => (StatusCode::CONFLICT, "WORKSPACE_READ_ONLY"),
            Self::SecondStepRequired => (StatusCode::FORBIDDEN, "SECOND_STEP_REQUIRED"),
            Self::WrongState => (StatusCode::CONFLICT, "WRONG_STATE"),
            Self::LastOwner => (StatusCode::CONFLICT, "LAST_OWNER"),
            Self::InUse => (StatusCode::CONFLICT, "IN_USE"),
            Self::OtherAddress => (StatusCode::FORBIDDEN, "OTHER_ADDRESS"),
            Self::AlreadyMember => (StatusCode::CONFLICT, "ALREADY_MEMBER"),
            Self::Stale => (StatusCode::CONFLICT, "STALE_VERSION"),
            Self::RequestOpen => (StatusCode::CONFLICT, "REQUEST_OPEN"),
            Self::RequestState => (StatusCode::CONFLICT, "WRONG_REQUEST_STATE"),
            Self::RequestExpired => (StatusCode::CONFLICT, "REQUEST_EXPIRED"),
            Self::OwnRequest => (StatusCode::FORBIDDEN, "OWN_REQUEST"),
            Self::StillWaiting => (StatusCode::CONFLICT, "STILL_WAITING"),
            Self::TargetChanged => (StatusCode::CONFLICT, "TARGET_CHANGED"),
            Self::OriginNotAllowed => (StatusCode::FORBIDDEN, "ORIGIN_NOT_ALLOWED"),
            Self::TooManyAttempts(_) => (StatusCode::TOO_MANY_REQUESTS, "TOO_MANY_ATTEMPTS"),
            Self::NotFound => (StatusCode::NOT_FOUND, "NOT_FOUND"),
            Self::MethodNotAllowed => (StatusCode::METHOD_NOT_ALLOWED, "METHOD_NOT_ALLOWED"),
            Self::PayloadTooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "PAYLOAD_TOO_LARGE"),
            Self::Timeout => (StatusCode::SERVICE_UNAVAILABLE, "TIMEOUT"),
            Self::Unavailable => (StatusCode::SERVICE_UNAVAILABLE, "UNAVAILABLE"),
            Self::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL"),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = self.parts();
        let title = self.to_string();
        let retry_after = match &self {
            Self::TooManyAttempts(seconds) => Some(HeaderValue::from(*seconds)),
            _ => None,
        };
        let errors = match self {
            Self::Invalid(fields) => Some(
                fields
                    .into_iter()
                    .map(|(field, code)| FieldProblem { field, code })
                    .collect(),
            ),
            _ => None,
        };
        let problem = Problem {
            title,
            status: status.as_u16(),
            code,
            request_id: request_id::current().map(|id| id.to_string()),
            errors,
        };
        let mut response = (status, Json(problem)).into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );
        if let Some(seconds) = retry_after {
            response.headers_mut().insert(header::RETRY_AFTER, seconds);
        }
        response
    }
}

impl From<AccountError> for ApiError {
    fn from(error: AccountError) -> Self {
        match error {
            AccountError::Invalid(fields) => Self::Invalid(fields),
            AccountError::WrongCredentials => Self::WrongCredentials,
            AccountError::PasskeyRefused => Self::PasskeyRefused,
            AccountError::SecondStepNeeded => Self::SecondStepNeeded,
            AccountError::WrongCode => Self::WrongCode,
            AccountError::NotConfirmed => Self::NotConfirmed,
            AccountError::Staff => Self::StaffAccount,
            AccountError::LinkNotValid => Self::LinkNotValid,
            AccountError::NotFound => Self::NotFound,
            AccountError::TooMany(wait) => Self::too_many(wait),
            AccountError::Internal(code) => {
                tracing::error!(code, "account error");
                Self::Internal
            }
            AccountError::Database(error) => error.into(),
        }
    }
}

impl From<sqlx::Error> for ApiError {
    /// Logs the detail and returns none of it.
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(%error, "database error");
        match error {
            sqlx::Error::Io(_) | sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => {
                Self::Unavailable
            }
            _ => Self::Internal,
        }
    }
}
