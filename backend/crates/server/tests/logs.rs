//! What reaches the logs (S-9). A program of its own, because capturing logs
//! affects every test in the same process.

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "integration/common.rs"]
#[allow(dead_code)]
mod common;

use std::{
    io,
    sync::{Arc, Mutex},
};

use sqlx::PgPool;
use tickevents_core::{clock::ManualClock, id::UserId};
use tickevents_email::{Delivery, Mailer};
use tickevents_jobs::{NewJob, enqueue};
use tickevents_server::{notices, worker};
use tickevents_tenancy::UserTx;
use time::{OffsetDateTime, macros::datetime};
use uuid::Uuid;

use common::TestDatabase;

const START: OffsetDateTime = datetime!(2027-02-20 06:00 UTC);

/// Collects what would be logged.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

async fn add_notice(pool: &PgPool) -> Uuid {
    let id = Uuid::now_v7();
    let mut tx = UserTx::begin(pool, UserId(Uuid::from_u128(0xa)))
        .await
        .unwrap();
    let job = NewJob {
        id,
        kind: notices::KIND,
        payload: serde_json::to_value(notices::Notice::AccountExists).unwrap(),
        run_at: START,
        request_id: None,
    };
    enqueue(tx.connection(), job).await.unwrap();
    tx.commit().await.unwrap();
    id
}

/// S-9 for email: the message arrives, and no address reaches the logs.
#[tokio::test]
async fn a_notice_reaches_its_person_and_leaves_no_address_in_the_logs() {
    let database = TestDatabase::migrated().await;
    database
        .as_admin(
            "INSERT INTO users (id, name, email)
             VALUES ('00000000-0000-0000-0000-00000000000a', 'Ana', 'ana@example.test')",
        )
        .await;
    let log = Log::default();
    let writer = log.clone();
    // Everything, including what libraries log. Spawned tasks share this thread.
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let folder = std::env::temp_dir().join(format!("tickevents-mail-{}", Uuid::now_v7()));
    let mailer = Mailer::new(Delivery::Folder(folder.clone())).unwrap();
    let clock = Arc::new(ManualClock::new(START));
    let work = worker::jobs(database.pool.clone(), clock.clone(), mailer);
    let id = add_notice(&database.pool).await;
    assert!(work.run_next().await.unwrap());

    let file = folder.join(format!("{id}.txt"));
    let message = std::fs::read_to_string(&file).unwrap();
    assert!(
        message.starts_with("To: ana@example.test\nSubject: You already have"),
        "{message}"
    );
    std::fs::remove_dir_all(&folder).unwrap();

    // A failing one as well: the folder's name is taken by a file.
    std::fs::write(&folder, "").unwrap();
    add_notice(&database.pool).await;
    assert!(work.run_next().await.unwrap());
    std::fs::remove_file(&folder).unwrap();

    let text = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    assert!(
        text.contains("job done") && text.contains("folder_not_writable"),
        "{text}"
    );
    assert!(!text.contains("example.test"), "{text}");
    database.drop().await;
}
