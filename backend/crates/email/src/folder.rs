//! Keeps messages on this computer, so that development sends nothing.

use std::path::Path;

use uuid::Uuid;

use crate::{Message, SendError};

pub async fn save(folder: &Path, key: Uuid, message: &Message) -> Result<(), SendError> {
    let content = format!(
        "To: {}\nSubject: {}\n\n{}\n",
        message.to.expose(),
        message.subject,
        message.text
    );
    let write = async {
        tokio::fs::create_dir_all(folder).await?;
        // The same key gives the same files, as the provider's key gives one email.
        tokio::fs::write(folder.join(format!("{key}.txt")), content).await?;
        tokio::fs::write(folder.join(format!("{key}.html")), &message.html).await
    };
    write
        .await
        .map_err(|_| SendError::Temporary("folder_not_writable"))
}
