//! One ID per request, created here and never accepted from the caller, so that
//! outsiders cannot write into the logs.

use uuid::Uuid;

tokio::task_local! {
    static REQUEST_ID: Uuid;
}

pub(super) async fn scope<F: Future>(id: Uuid, work: F) -> F::Output {
    REQUEST_ID.scope(id, work).await
}

/// The ID of the request being handled, if any.
pub fn current() -> Option<String> {
    REQUEST_ID.try_with(ToString::to_string).ok()
}
