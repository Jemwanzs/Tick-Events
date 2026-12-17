//! Resend (D-029). See <https://resend.com/docs/api-reference/errors>.

use std::{io, time::Duration};

use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::{
    Request, StatusCode,
    header::{AUTHORIZATION, CONTENT_TYPE, HeaderValue, USER_AGENT},
};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder, builderstates::WantsSchemes};
use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::TokioExecutor,
};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use uuid::Uuid;

use crate::{Message, SendError, Sender};

const ADDRESS: &str = "https://api.resend.com/emails";
const TIME_LIMIT: Duration = Duration::from_secs(20);
const MAX_ANSWER_BYTES: usize = 64 * 1024;

pub struct Resend {
    client: Client<HttpsConnector<HttpConnector>, Full<Bytes>>,
    address: String,
    api_key: SecretString,
    from: Sender,
}

#[derive(Deserialize)]
struct Problem {
    name: String,
}

/// Checks the provider against the system's certificates, with the same
/// cryptography as the database connection.
// Deprecated for lacking post-quantum key exchange, which SQLx's lacks too. The
// replacement is a large C library; see GAP-034.
#[allow(deprecated)]
fn secure() -> io::Result<HttpsConnectorBuilder<WantsSchemes>> {
    HttpsConnectorBuilder::new()
        .with_provider_and_native_roots(rustls::crypto::ring::default_provider())
}

impl Resend {
    pub fn new(api_key: SecretString, from: Sender) -> io::Result<Self> {
        let connector = secure()?.https_only().enable_http1().build();
        Ok(Self {
            client: Client::builder(TokioExecutor::new()).build(connector),
            address: ADDRESS.to_owned(),
            api_key,
            from,
        })
    }

    pub async fn send(&self, key: Uuid, message: &Message) -> Result<(), SendError> {
        tokio::time::timeout(TIME_LIMIT, self.request(key, message))
            .await
            .map_err(|_| SendError::Temporary("provider_too_slow"))?
    }

    async fn request(&self, key: Uuid, message: &Message) -> Result<(), SendError> {
        let body = serde_json::json!({
            "from": self.from.0,
            "to": [message.to.expose()],
            "subject": message.subject,
            "text": message.text,
            "html": message.html,
        });
        let mut authorization =
            HeaderValue::try_from(format!("Bearer {}", self.api_key.expose_secret()))
                .map_err(|_| SendError::Permanent("provider_key_unusable"))?;
        authorization.set_sensitive(true);
        let request = Request::post(&self.address)
            .header(AUTHORIZATION, authorization)
            .header(CONTENT_TYPE, "application/json")
            // Resend refuses requests without one.
            .header(USER_AGENT, "tickevents")
            .header("Idempotency-Key", key.to_string())
            .body(Full::from(body.to_string()))
            .map_err(|_| SendError::Permanent("request_not_valid"))?;

        // Errors are reduced to our own codes. The provider's text can repeat an
        // address.
        let response = self
            .client
            .request(request)
            .await
            .map_err(|_| SendError::Temporary("provider_unreachable"))?;
        let status = response.status();
        if status.is_success() {
            return Ok(());
        }
        let name = Limited::new(response.into_body(), MAX_ANSWER_BYTES)
            .collect()
            .await
            .ok()
            .and_then(|body| serde_json::from_slice::<Problem>(&body.to_bytes()).ok())
            .map(|problem| problem.name);
        outcome(status, name.as_deref())
    }
}

fn outcome(status: StatusCode, name: Option<&str>) -> Result<(), SendError> {
    use SendError::{Permanent, Temporary};
    match (status.as_u16(), name) {
        // An earlier attempt was accepted and its answer was lost. The message has
        // changed since, for example because it has a new link, but one was sent.
        (409, Some("invalid_idempotent_request")) => Ok(()),
        // A wrong key or an unverified domain. Someone can put it right in time.
        (401 | 403, _) => Err(Temporary("provider_refused_access")),
        (429, Some("daily_quota_exceeded" | "monthly_quota_exceeded")) => {
            Err(Temporary("provider_quota_used"))
        }
        (408 | 409 | 425 | 429 | 500..=599, _) => Err(Temporary("provider_busy")),
        _ => Err(Permanent("provider_refused_message")),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use axum::{Router, extract::State, http::HeaderMap, routing::post};
    use serde_json::{Value, json};

    use super::*;

    type Seen = Arc<Mutex<Vec<(HeaderMap, Value)>>>;

    /// A stand-in for Resend on this computer.
    async fn stand_in(status: u16, answer: &'static str) -> (Resend, Seen) {
        let seen = Seen::default();
        let app = Router::new()
            .route(
                "/emails",
                post(
                    move |State(seen): State<Seen>, headers: HeaderMap, body: String| async move {
                        let body = serde_json::from_str(&body).unwrap();
                        seen.lock().unwrap().push((headers, body));
                        (StatusCode::from_u16(status).unwrap(), answer)
                    },
                ),
            )
            .with_state(seen.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}/emails", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        let connector = secure().unwrap().https_or_http().enable_http1().build();
        let resend = Resend {
            client: Client::builder(TokioExecutor::new()).build(connector),
            address,
            api_key: "re_test".to_owned().into(),
            from: "Tick'Events <tickets@example.test>".parse().unwrap(),
        };
        (resend, seen)
    }

    fn message() -> Message {
        Message {
            to: "ana@example.test".parse().unwrap(),
            subject: "Hello".to_owned(),
            text: "Line one\nLine two".to_owned(),
            html: "<p>Line one</p>".to_owned(),
        }
    }

    #[tokio::test]
    async fn sends_what_resend_expects() {
        let (resend, seen) = stand_in(200, r#"{"id":"1"}"#).await;
        resend.send(Uuid::from_u128(7), &message()).await.unwrap();
        let seen = seen.lock().unwrap();
        let (headers, body) = &seen[0];
        assert_eq!(headers["authorization"], "Bearer re_test");
        assert_eq!(headers["content-type"], "application/json");
        assert_eq!(headers["user-agent"], "tickevents");
        assert_eq!(
            headers["idempotency-key"],
            Uuid::from_u128(7).to_string().as_str()
        );
        assert_eq!(
            *body,
            json!({
                "from": "Tick'Events <tickets@example.test>",
                "to": ["ana@example.test"],
                "subject": "Hello",
                "text": "Line one\nLine two",
                "html": "<p>Line one</p>",
            })
        );
    }

    #[tokio::test]
    async fn sorts_answers_into_later_never_and_done() {
        use SendError::{Permanent, Temporary};
        let refused = Err(Temporary("provider_refused_access"));
        let busy = Err(Temporary("provider_busy"));
        for (status, answer, expected) in [
            (401, r#"{"name":"validation_error"}"#, refused),
            (403, "error code: 1010", refused),
            (429, r#"{"name":"rate_limit_exceeded"}"#, busy),
            (
                429,
                r#"{"name":"daily_quota_exceeded"}"#,
                Err(Temporary("provider_quota_used")),
            ),
            (503, "", busy),
            (409, r#"{"name":"concurrent_idempotent_requests"}"#, busy),
            (409, r#"{"name":"invalid_idempotent_request"}"#, Ok(())),
            (
                422,
                r#"{"name":"missing_required_field"}"#,
                Err(Permanent("provider_refused_message")),
            ),
        ] {
            let (resend, _) = stand_in(status, answer).await;
            let result = resend.send(Uuid::nil(), &message()).await;
            assert_eq!(result, expected, "{status} {answer}");
        }
    }

    #[tokio::test]
    async fn a_provider_that_cannot_be_reached_is_tried_later() {
        let (mut resend, _) = stand_in(200, "").await;
        resend.address = "http://127.0.0.1:1/emails".to_owned();
        assert_eq!(
            resend.send(Uuid::nil(), &message()).await,
            Err(SendError::Temporary("provider_unreachable"))
        );
    }

    #[tokio::test]
    async fn the_real_connection_refuses_plain_http() {
        let (stand_in, seen) = stand_in(200, "").await;
        let mut real = Resend::new("re_test".to_owned().into(), stand_in.from).unwrap();
        real.address = stand_in.address;
        assert!(real.send(Uuid::nil(), &message()).await.is_err());
        assert!(seen.lock().unwrap().is_empty());
    }
}
