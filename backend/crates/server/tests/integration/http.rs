//! HTTP behaviour, against real PostgreSQL.

use crate::common::TestDatabase;
use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::Value;
use std::time::Duration;
use tickevents_server::{
    config::{Environment, RequestLimits},
    db,
};
use tower::ServiceExt;

async fn send(app: Router, request: Request<Body>) -> (StatusCode, HeaderMap, Value) {
    let (parts, body) = app.oneshot(request).await.unwrap().into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    (
        parts.status,
        parts.headers,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn get(app: Router, path: &str) -> (StatusCode, HeaderMap, Value) {
    send(app, Request::get(path).body(Body::empty()).unwrap()).await
}

#[tokio::test]
async fn status_returns_values_read_from_the_database() {
    let database = TestDatabase::migrated().await;
    let (status, _, body) = get(
        database.app(Environment::Development),
        "/api/v1/system/status",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["product"], "tickevents");
    assert_eq!(body["environment"], "development");
    assert_eq!(body["schemaVersion"], db::expected_schema_version());
    assert!(body["databaseTime"].as_str().unwrap().ends_with('Z'));
    database.drop().await;
}

#[tokio::test]
async fn status_does_not_exist_in_production() {
    let database = TestDatabase::migrated().await;
    let app = database.app(Environment::Production);
    let (status, _, body) = get(app, "/api/v1/system/status").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "NOT_FOUND");
    database.drop().await;
}

#[tokio::test]
async fn public_status_says_only_whether_the_service_works() {
    let database = TestDatabase::migrated().await;
    let app = database.app(Environment::Production);
    let (status, _, body) = get(app.clone(), "/api/v1/status").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, serde_json::json!({ "status": "available" }));

    database.drop().await;
    let (status, _, body) = get(app, "/api/v1/status").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "UNAVAILABLE");
    assert!(!body.to_string().to_lowercase().contains("database"));
}

#[tokio::test]
async fn configured_limits_are_enforced() {
    use sqlx::{Connection, Executor};

    let database = TestDatabase::migrated().await;
    let limits = RequestLimits {
        time: Duration::from_millis(200),
        body_bytes: 8,
    };
    let app = database.app_with_limits(Environment::Staging, limits);

    // The readiness check reads the migration table. Holding a lock on it makes
    // the request wait past the limit however fast the database is: the timer
    // fires in millisecond steps, so a shorter limit could lose to a quick answer.
    let mut blocker = sqlx::PgConnection::connect(secrecy::ExposeSecret::expose_secret(
        &database.migrator_url(),
    ))
    .await
    .unwrap();
    blocker.execute("BEGIN").await.unwrap();
    blocker
        .execute("LOCK TABLE _sqlx_migrations IN ACCESS EXCLUSIVE MODE")
        .await
        .unwrap();
    let (status, headers, body) = get(app.clone(), "/health/ready").await;
    blocker.execute("ROLLBACK").await.unwrap();
    blocker.close().await.unwrap();
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "TIMEOUT");
    assert!(headers.contains_key("x-request-id"));

    let mut oversized = Request::get("/health/live")
        .body(Body::from("more than eight bytes"))
        .unwrap();
    oversized.headers_mut().insert("content-length", 21.into());
    let (status, _, _) = send(app, oversized).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    database.drop().await;
}

#[tokio::test]
async fn readiness_needs_current_migrations() {
    let database = TestDatabase::empty().await;
    let (status, _, _) = get(database.app(Environment::Staging), "/health/ready").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);

    database.migrate().await;
    let (status, _, body) = get(database.app(Environment::Staging), "/health/ready").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, serde_json::json!({ "status": "ok" }));
    database.drop().await;
}

#[tokio::test]
async fn without_a_database_the_api_is_live_but_not_ready() {
    let database = TestDatabase::migrated().await;
    let app = database.app(Environment::Development);
    database.drop().await;

    assert_eq!(get(app.clone(), "/health/live").await.0, StatusCode::OK);
    let (status, _, body) = get(app.clone(), "/health/ready").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "UNAVAILABLE");
    let (status, _, body) = get(app, "/api/v1/system/status").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["title"], "The service is temporarily unavailable");
}

#[tokio::test]
async fn errors_share_one_format_and_carry_the_request_id() {
    let database = TestDatabase::migrated().await;
    let app = database.app(Environment::Staging);
    let request = |method: Method, path: &str, body: Body| {
        Request::builder()
            .method(method)
            .uri(path)
            .header("x-request-id", "from-the-caller")
            .body(body)
            .unwrap()
    };
    let large = Body::from(vec![b'x'; 70 * 1024]);
    let mut oversized = request(Method::GET, "/health/live", large);
    oversized
        .headers_mut()
        .insert("content-length", (70 * 1024).into());

    for (request, expected) in [
        (
            request(Method::GET, "/missing", Body::empty()),
            StatusCode::NOT_FOUND,
        ),
        (
            request(Method::POST, "/health/live", Body::empty()),
            StatusCode::METHOD_NOT_ALLOWED,
        ),
        (oversized, StatusCode::PAYLOAD_TOO_LARGE),
    ] {
        let (status, headers, body) = send(app.clone(), request).await;
        assert_eq!(status, expected);
        assert_eq!(headers["content-type"], "application/problem+json");
        assert_eq!(body["status"], expected.as_u16());
        assert_eq!(body["requestId"], headers["x-request-id"].to_str().unwrap());
        assert_ne!(headers["x-request-id"], "from-the-caller");
    }
    database.drop().await;
}

#[tokio::test]
async fn every_response_has_security_headers() {
    let database = TestDatabase::migrated().await;
    for path in ["/health/live", "/api/v1/system/status", "/missing"] {
        let (_, headers, _) = get(database.app(Environment::Staging), path).await;
        assert_eq!(headers["x-content-type-options"], "nosniff", "{path}");
        assert_eq!(headers["x-frame-options"], "DENY", "{path}");
        assert_eq!(headers["referrer-policy"], "no-referrer", "{path}");
        assert_eq!(headers["cache-control"], "no-store", "{path}");
        assert!(
            headers["content-security-policy"]
                .to_str()
                .unwrap()
                .contains("default-src 'none'")
        );
        assert!(headers.contains_key("strict-transport-security"), "{path}");
        assert!(!headers.contains_key("server"), "{path}");
    }
    let (_, headers, _) = get(database.app(Environment::Development), "/health/live").await;
    assert!(!headers.contains_key("strict-transport-security"));
    database.drop().await;
}

#[tokio::test]
async fn only_listed_origins_may_read_responses() {
    let database = TestDatabase::migrated().await;
    for (origin, allowed) in [
        ("https://allowed.example", true),
        ("https://other.example", false),
    ] {
        let request = Request::get("/health/live")
            .header("origin", origin)
            .body(Body::empty())
            .unwrap();
        let (_, headers, _) = send(database.app(Environment::Staging), request).await;
        let answer = headers
            .get("access-control-allow-origin")
            .and_then(|v| v.to_str().ok());
        assert_eq!(answer == Some(origin), allowed, "{origin}");
    }
    database.drop().await;
}
