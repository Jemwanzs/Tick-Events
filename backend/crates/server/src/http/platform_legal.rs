//! Platform legal documents in the console (P04-M6 part 1, D-325). Everything needs
//! `platform.legal.manage`. Staff record who reviewed a draft before it can be asked to
//! publish, and publishing waits for a second person. A published version never
//! changes. Everyone else gets the answer of an address that does not exist.

use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use tickevents_accounts::SignedIn;
use tickevents_staff::{
    LEGAL_ACCEPTANCE, LEGAL_AUDIENCES, LEGAL_KINDS, LegalProfile, LegalRow, LegalVersion,
    LegalVersionSummary, NewLegalDocument, Outcome, Words,
};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AppState,
    caller::{Input, Person},
    platform_markets::MadeEntry,
    staff::{
        PlatformAuditQuery, PlatformRecords, StaffChangeOutcome, actor, id_in, page_of, readable,
    },
};
use crate::error::{ApiError, Problem};

/// What a version says.
#[derive(Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WordsBody {
    /// 1 to 120 characters.
    #[schema(example = "Terms of service")]
    title: String,
    /// Plain text, up to 200 000 characters. A blank line starts a paragraph.
    body: String,
    /// What changed, up to 1 000 characters.
    #[schema(example = "First version")]
    change_summary: String,
    /// One of `catalogue.acceptance`: when it is asked for.
    #[schema(example = "account")]
    acceptance: String,
}

impl From<WordsBody> for Words {
    fn from(body: WordsBody) -> Self {
        Self {
            title: body.title,
            body: body.body,
            change_summary: body.change_summary,
            acceptance: body.acceptance,
        }
    }
}

impl From<Words> for WordsBody {
    fn from(words: Words) -> Self {
        Self {
            title: words.title,
            body: words.body,
            change_summary: words.change_summary,
            acceptance: words.acceptance,
        }
    }
}

/// What a document and its versions may say.
#[derive(Serialize, ToSchema)]
pub(super) struct LegalCatalogue {
    #[schema(example = json!(["terms_of_service", "privacy_notice"]))]
    kinds: [&'static str; 8],
    #[schema(example = json!(["everyone", "organizers", "attendees"]))]
    audiences: [&'static str; 3],
    #[schema(example = json!(["none", "account", "workspace"]))]
    acceptance: [&'static str; 3],
}

fn catalogue() -> LegalCatalogue {
    LegalCatalogue {
        kinds: LEGAL_KINDS,
        audiences: LEGAL_AUDIENCES,
        acceptance: LEGAL_ACCEPTANCE,
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct LegalVersionEntry {
    id: Uuid,
    #[schema(example = 2)]
    number: i32,
    /// `draft`, `scheduled`, `in_force` or `superseded`.
    #[schema(example = "in_force")]
    state: &'static str,
    #[schema(example = "Terms of service")]
    title: String,
    #[schema(example = "account")]
    acceptance: String,
    /// When it applies from. None for a draft.
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    effective_from: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<LegalVersionSummary> for LegalVersionEntry {
    fn from(summary: LegalVersionSummary) -> Self {
        Self {
            id: summary.id,
            number: summary.number,
            state: summary.state,
            title: summary.title,
            acceptance: summary.acceptance,
            effective_from: summary.effective_from,
            updated_at: summary.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct LegalEntry {
    id: Uuid,
    #[schema(example = "terms-of-service")]
    reference: String,
    #[schema(example = "terms_of_service")]
    kind: String,
    #[schema(example = "everyone")]
    audience: String,
    /// ISO 3166-1 alpha-2, or none for everywhere.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "GH")]
    country: Option<String>,
    /// The title of its newest version.
    #[schema(example = "Terms of service")]
    title: String,
    /// The version that applies now. Without one, nobody is shown the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    in_force: Option<LegalVersionEntry>,
    /// A published version that starts later.
    #[serde(skip_serializing_if = "Option::is_none")]
    scheduled: Option<LegalVersionEntry>,
    /// The number of its draft.
    #[serde(skip_serializing_if = "Option::is_none")]
    draft: Option<i32>,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
}

impl From<LegalRow> for LegalEntry {
    fn from(row: LegalRow) -> Self {
        Self {
            id: row.id,
            reference: row.reference,
            kind: row.kind,
            audience: row.audience,
            country: row.country,
            title: row.title,
            in_force: row.in_force.map(LegalVersionEntry::from),
            scheduled: row.scheduled.map(LegalVersionEntry::from),
            draft: row.draft,
            created_at: row.created_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub(super) struct LegalDocuments {
    items: Vec<LegalEntry>,
    catalogue: LegalCatalogue,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct LegalProfileBody {
    document: LegalEntry,
    /// Newest first.
    versions: Vec<LegalVersionEntry>,
    /// The open request to publish its draft.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

impl From<LegalProfile> for LegalProfileBody {
    fn from(profile: LegalProfile) -> Self {
        Self {
            document: profile.document.into(),
            versions: profile
                .versions
                .into_iter()
                .map(LegalVersionEntry::from)
                .collect(),
            request_id: profile.request_id,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct LegalVersionBody {
    id: Uuid,
    document_id: Uuid,
    #[schema(example = "terms-of-service")]
    reference: String,
    #[schema(example = 2)]
    number: i32,
    /// `draft`, `scheduled`, `in_force` or `superseded`. Only a draft changes.
    #[schema(example = "draft")]
    state: &'static str,
    words: WordsBody,
    /// Send it back with a change, a review or a request to publish. Another change
    /// since gives 409 `STALE_VERSION`.
    revision: i32,
    /// Who reviewed it, as staff recorded it.
    #[serde(skip_serializing_if = "Option::is_none")]
    review_statement: Option<String>,
    /// The revision the review covers. Another means the draft changed since.
    #[serde(skip_serializing_if = "Option::is_none")]
    reviewed_revision: Option<i32>,
    /// The member of staff who recorded the review.
    #[serde(skip_serializing_if = "Option::is_none")]
    reviewed_by: Option<String>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    reviewed_at: Option<OffsetDateTime>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    effective_from: Option<OffsetDateTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    published_by: Option<String>,
    #[serde(
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    published_at: Option<OffsetDateTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    updated_by: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
    /// The open request to publish this draft. It cannot be changed meanwhile.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
    /// How many accounts accepted this version.
    acceptances: i64,
    catalogue: LegalCatalogue,
}

impl From<LegalVersion> for LegalVersionBody {
    fn from(version: LegalVersion) -> Self {
        Self {
            id: version.id,
            document_id: version.document_id,
            reference: version.reference,
            number: version.number,
            state: version.state,
            words: version.words.into(),
            revision: version.revision,
            review_statement: version.review_statement,
            reviewed_revision: version.reviewed_revision,
            reviewed_by: version.reviewed_by,
            reviewed_at: version.reviewed_at,
            effective_from: version.effective_from,
            published_by: version.published_by,
            published_at: version.published_at,
            updated_by: version.updated_by,
            updated_at: version.updated_at,
            request_id: version.request_id,
            acceptances: version.acceptances,
            catalogue: catalogue(),
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewLegal {
    /// A lower-case letter, then letters, digits or hyphens, 2 to 60. Never changes.
    #[schema(example = "terms-of-service")]
    reference: Option<String>,
    /// One of `catalogue.kinds`.
    #[schema(example = "terms_of_service")]
    kind: Option<String>,
    /// One of `catalogue.audiences`.
    #[schema(example = "everyone")]
    audience: Option<String>,
    /// A country in the market register, or none for everywhere. Required for
    /// `country_terms`.
    country: Option<String>,
    words: WordsBody,
    /// Kept in the platform history.
    reason: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MadeLegal {
    id: Uuid,
    /// Its first version, a draft.
    version_id: Uuid,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct LegalDraftChange {
    revision: i32,
    words: WordsBody,
    /// Optional for a draft, which nobody reads.
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewLegalDraft {
    reason: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct LegalReview {
    revision: i32,
    /// Who reviewed it and in what capacity, up to 1 000 characters.
    #[schema(example = "Reviewed by Sample Name, counsel, on 10 January 2027")]
    statement: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct LegalPublication {
    revision: i32,
    /// A later moment within a year from which it applies, or none for the moment it
    /// is carried out.
    #[serde(default, with = "time::serde::rfc3339::option")]
    effective_from: Option<OffsetDateTime>,
    reason: Option<String>,
}

/// A document and one of its versions from the address.
async fn ids_in(
    state: &AppState,
    person: SignedIn,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<(Uuid, Uuid), ApiError> {
    let ids = path.map(|Path(ids)| ids).map_err(|_| ApiError::NotFound);
    readable(state, person, ids).await
}

/// Every legal document, with what they may say. Needs `platform.legal.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/legal",
    responses(
        (status = 200, body = LegalDocuments),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn legal_documents(
    State(state): State<AppState>,
    Person(person): Person,
) -> Result<Json<LegalDocuments>, ApiError> {
    let items = state.staff.legal_documents(person.user).await?;
    Ok(Json(LegalDocuments {
        items: items.into_iter().map(LegalEntry::from).collect(),
        catalogue: catalogue(),
    }))
}

/// Adds a document with its first version as a draft, which nobody reads, with a
/// reason. 422 `ALREADY_EXISTS` on `reference` for one in use, and on `kind` when one of
/// that kind exists for the audience and country. Needs `platform.legal.manage` and a
/// confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/legal",
    request_body = NewLegal,
    responses(
        (status = 201, body = MadeLegal),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn create_legal_document(
    State(state): State<AppState>,
    Person(person): Person,
    body: Result<Input<NewLegal>, ApiError>,
) -> Result<(StatusCode, Json<MadeLegal>), ApiError> {
    let Input(body) = readable(&state, person, body).await?;
    let new = NewLegalDocument {
        reference: body.reference,
        kind: body.kind,
        audience: body.audience,
        country: body.country,
        words: body.words.into(),
    };
    let (id, version_id) = state
        .staff
        .create_legal_document(actor(person), new, body.reason.as_deref())
        .await?;
    Ok((StatusCode::CREATED, Json(MadeLegal { id, version_id })))
}

/// One document, its versions newest first, and the request to publish its draft while
/// it is open. Needs `platform.legal.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/legal/{id}",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = LegalProfileBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn legal_document(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<LegalProfileBody>, ApiError> {
    let id = id_in(&state, person, path).await?;
    Ok(Json(
        state.staff.legal_document(person.user, id).await?.into(),
    ))
}

/// Starts a draft copied from the newest version, unreviewed. 422 `EXISTS` on `draft`
/// when there is one. Needs `platform.legal.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/legal/{id}/versions",
    params(("id" = Uuid, Path)),
    request_body = NewLegalDraft,
    responses(
        (status = 201, body = MadeEntry),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn start_legal_draft(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    body: Result<Input<NewLegalDraft>, ApiError>,
) -> Result<(StatusCode, Json<MadeEntry>), ApiError> {
    let id = id_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let version = state
        .staff
        .start_legal_draft(actor(person), id, body.reason.as_deref())
        .await?;
    Ok((StatusCode::CREATED, Json(MadeEntry::new(version))))
}

/// One version with its words. Needs `platform.legal.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/legal/{id}/versions/{version}",
    params(("id" = Uuid, Path), ("version" = Uuid, Path)),
    responses(
        (status = 200, body = LegalVersionBody),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn legal_version(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<Json<LegalVersionBody>, ApiError> {
    let (document, version) = ids_in(&state, person, path).await?;
    Ok(Json(
        state
            .staff
            .legal_version(person.user, document, version)
            .await?
            .into(),
    ))
}

/// Saves a draft's words as a whole; a review covers only the words it was recorded
/// for. 422 `NOT_DRAFT` on `state` for any other version; 409 `REQUEST_OPEN` while a
/// request to publish it is open. Needs `platform.legal.manage` and a confirmed
/// identity.
#[utoipa::path(
    put,
    path = "/api/v1/staff/legal/{id}/versions/{version}",
    params(("id" = Uuid, Path), ("version" = Uuid, Path)),
    request_body = LegalDraftChange,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn change_legal_draft(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<LegalDraftChange>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let (document, version) = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .change_legal_draft(
            actor(person),
            document,
            version,
            body.revision,
            body.words.into(),
            body.reason.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Records who reviewed a draft as it is now, naming the reviewer and their capacity.
/// 422 `NOT_DRAFT` on `state` for any other version; 409 `REQUEST_OPEN` while a request
/// to publish it is open. Needs `platform.legal.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/legal/{id}/versions/{version}/review",
    params(("id" = Uuid, Path), ("version" = Uuid, Path)),
    request_body = LegalReview,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn review_legal_draft(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<LegalReview>, ApiError>,
) -> Result<StatusCode, ApiError> {
    let (document, version) = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    state
        .staff
        .review_legal_draft(
            actor(person),
            document,
            version,
            body.revision,
            body.statement.as_deref(),
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Asks a second person to publish a reviewed draft as it is now: answers `requested`
/// with a `requestId`. 422 `REQUIRED` on `review` for words nobody reviewed;
/// `IN_PAST`, `TOO_FAR` or `BEFORE_LATEST` on `effectiveFrom` for a start that is not
/// later than now and the latest published version, or more than a year ahead. Needs
/// `platform.legal.manage` and a confirmed identity.
#[utoipa::path(
    post,
    path = "/api/v1/staff/legal/{id}/versions/{version}/publish",
    params(("id" = Uuid, Path), ("version" = Uuid, Path)),
    request_body = LegalPublication,
    responses(
        (status = 200, body = StaffChangeOutcome),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn publish_legal_version(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<(Uuid, Uuid)>, PathRejection>,
    body: Result<Input<LegalPublication>, ApiError>,
) -> Result<Json<StaffChangeOutcome>, ApiError> {
    let (document, version) = ids_in(&state, person, path).await?;
    let Input(body) = readable(&state, person, body).await?;
    let request = state
        .staff
        .propose_legal_publication(
            actor(person),
            document,
            version,
            body.revision,
            body.effective_from,
            body.reason.as_deref(),
        )
        .await?;
    Ok(Json(Outcome::Requested(request).into()))
}

/// What was done to a document and its versions, newest first. Needs
/// `platform.legal.manage`.
#[utoipa::path(
    get,
    path = "/api/v1/staff/legal/{id}/history",
    params(("id" = Uuid, Path), PlatformAuditQuery),
    responses(
        (status = 200, body = PlatformRecords),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 401, body = Problem, content_type = "application/problem+json"),
        (status = 403, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
    )
)]
pub(super) async fn legal_history(
    State(state): State<AppState>,
    Person(person): Person,
    path: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<PlatformAuditQuery>, QueryRejection>,
) -> Result<Json<PlatformRecords>, ApiError> {
    let id = id_in(&state, person, path).await?;
    let Query(query) = readable(&state, person, query.map_err(|_| ApiError::Malformed)).await?;
    let records = state
        .staff
        .legal_history(person.user, id, query.before)
        .await?;
    Ok(Json(page_of(records)))
}
