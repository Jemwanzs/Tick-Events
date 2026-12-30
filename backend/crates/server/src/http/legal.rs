//! Published legal documents for everyone, and accepting them (P04-M6 part 2, D-326).
//!
//! Anyone reads the published versions, signed in or not; drafts stay in the console.
//! A signed-in person sees which versions in force they are asked to accept and
//! accepts them. The form that creates an account sends its acceptances with the
//! registration itself.

use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use tickevents_legal::{Acceptance, Summary, Text};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AppState,
    caller::{Anyone, Input, Person},
};
use crate::error::{ApiError, Problem};

/// One published version, without its words.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PublishedVersion {
    /// What the version accepted names.
    version_id: Uuid,
    #[schema(example = "terms-of-service")]
    reference: String,
    /// One of the kinds of legal document, such as `terms_of_service`.
    #[schema(example = "terms_of_service")]
    kind: String,
    /// `everyone`, `organizers` or `attendees`.
    #[schema(example = "everyone")]
    audience: String,
    /// The one country it applies to, if it is not for everywhere.
    #[schema(example = "KE")]
    country: Option<String>,
    #[schema(example = 2)]
    number: i32,
    #[schema(example = "Terms of service")]
    title: String,
    change_summary: String,
    /// `none`, `account` (asked of every account) or `workspace` (asked when a
    /// workspace is set up, later).
    #[schema(example = "account")]
    acceptance: String,
    #[serde(with = "time::serde::rfc3339")]
    effective_from: OffsetDateTime,
}

impl From<Summary> for PublishedVersion {
    fn from(v: Summary) -> Self {
        Self {
            version_id: v.version_id,
            reference: v.reference,
            kind: v.kind,
            audience: v.audience,
            country: v.country,
            number: v.number,
            title: v.title,
            change_summary: v.change_summary,
            acceptance: v.acceptance,
            effective_from: v.effective_from,
        }
    }
}

/// One published version with its words.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PublishedText {
    #[serde(flatten)]
    version: PublishedVersion,
    /// Plain text. A blank line starts a paragraph.
    body: String,
}

impl From<Text> for PublishedText {
    fn from(text: Text) -> Self {
        Self {
            version: text.summary.into(),
            body: text.body,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct PublishedVersions {
    items: Vec<PublishedVersion>,
}

/// A document as it stands now.
#[derive(Serialize, ToSchema)]
pub(super) struct PublishedDocument {
    /// The version in force, if one has started.
    current: Option<PublishedText>,
    /// Versions published to start later, soonest first.
    upcoming: Vec<PublishedVersion>,
    /// Versions that applied before, newest first.
    earlier: Vec<PublishedVersion>,
}

/// The version in force of each published legal document.
#[utoipa::path(
    get,
    path = "/api/v1/legal",
    responses((status = 200, body = PublishedVersions))
)]
pub(super) async fn documents(
    State(state): State<AppState>,
) -> Result<Json<PublishedVersions>, ApiError> {
    let items = state.legal.in_force().await?;
    Ok(Json(PublishedVersions {
        items: items.into_iter().map(Into::into).collect(),
    }))
}

/// One legal document: the version in force, any published to start later, and those
/// that applied before. A document with nothing published does not exist here.
#[utoipa::path(
    get,
    path = "/api/v1/legal/{reference}",
    params(("reference" = String, Path)),
    responses(
        (status = 200, body = PublishedDocument),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn document(
    State(state): State<AppState>,
    path: Result<Path<String>, PathRejection>,
) -> Result<Json<PublishedDocument>, ApiError> {
    let Ok(Path(reference)) = path else {
        return Err(ApiError::NotFound);
    };
    let found = state.legal.document(&reference).await?;
    let document = found.ok_or(ApiError::NotFound)?;
    Ok(Json(PublishedDocument {
        current: document.current.map(Into::into),
        upcoming: document.upcoming.into_iter().map(Into::into).collect(),
        earlier: document.earlier.into_iter().map(Into::into).collect(),
    }))
}

/// One published version of a legal document, with its words.
#[utoipa::path(
    get,
    path = "/api/v1/legal/{reference}/versions/{number}",
    params(("reference" = String, Path), ("number" = i32, Path)),
    responses(
        (status = 200, body = PublishedText),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn version(
    State(state): State<AppState>,
    path: Result<Path<(String, i32)>, PathRejection>,
) -> Result<Json<PublishedText>, ApiError> {
    let Ok(Path((reference, number))) = path else {
        return Err(ApiError::NotFound);
    };
    let found = state.legal.version(&reference, number).await?;
    Ok(Json(found.ok_or(ApiError::NotFound)?.into()))
}

/// A version the person accepted.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct AcceptedVersion {
    #[schema(example = "terms-of-service")]
    reference: String,
    #[schema(example = 1)]
    number: i32,
    #[schema(example = "Terms of service")]
    title: String,
    /// `registration` or `prompt`.
    #[schema(example = "registration")]
    way: String,
    #[serde(with = "time::serde::rfc3339")]
    accepted_at: OffsetDateTime,
}

impl From<Acceptance> for AcceptedVersion {
    fn from(a: Acceptance) -> Self {
        Self {
            reference: a.reference,
            number: a.number,
            title: a.title,
            way: a.way,
            accepted_at: a.accepted_at,
        }
    }
}

/// What the person is asked to accept now, and what they accepted before.
#[derive(Serialize, ToSchema)]
pub(super) struct AccountTerms {
    /// Versions in force they have not accepted yet.
    pending: Vec<PublishedVersion>,
    /// Newest first.
    accepted: Vec<AcceptedVersion>,
}

/// The legal documents the signed-in person is asked to accept, and those they did.
#[utoipa::path(
    get,
    path = "/api/v1/account/legal",
    responses(
        (status = 200, body = AccountTerms),
        (status = 401, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn account_terms(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<AccountTerms>, ApiError> {
    let terms = state.accounts.terms(person.user).await?;
    Ok(Json(AccountTerms {
        pending: terms.pending.into_iter().map(Into::into).collect(),
        accepted: terms.accepted.into_iter().map(Into::into).collect(),
    }))
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Accepting {
    /// Versions asked of the person now. One accepted before changes nothing.
    versions: Vec<Uuid>,
}

/// Accept versions in force that the person is asked to accept. A version no longer in
/// force is refused with `OUT_OF_DATE`, so the reader loads the texts again.
#[utoipa::path(
    post,
    path = "/api/v1/account/legal/acceptances",
    request_body = Accepting,
    responses(
        (status = 204, description = "Recorded"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn accept(
    State(state): State<AppState>,
    Anyone(caller): Anyone,
    Person(person): Person,
    Input(input): Input<Accepting>,
) -> Result<StatusCode, ApiError> {
    state
        .accounts
        .accept_terms(&caller, person.user, &input.versions)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
