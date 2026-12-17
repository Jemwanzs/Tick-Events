//! Sending email. The rest of the application knows [`Mailer`] and [`Message`];
//! the provider's names, fields and codes stay in `resend.rs`.

mod folder;
mod resend;

use std::{fmt, path::PathBuf, str::FromStr};

use secrecy::SecretString;
use thiserror::Error;
use uuid::Uuid;

/// An email address. Never appears in logs: printing it shows `[address]`.
#[derive(Clone, PartialEq, Eq)]
pub struct Address(String);

impl Address {
    /// For handing to the provider, and nothing else.
    fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[address]")
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("Not an email address")]
pub struct InvalidAddress;

impl FromStr for Address {
    type Err = InvalidAddress;

    /// Accepts one plain address. Only delivery shows whether it works, so this
    /// refuses just what could be read as several addresses or as a header.
    fn from_str(text: &str) -> Result<Self, InvalidAddress> {
        let (local, domain) = text.rsplit_once('@').ok_or(InvalidAddress)?;
        let unsafe_character =
            |c: char| c.is_whitespace() || c.is_control() || "<>,;:\"()[]\\@".contains(c);
        let valid = text.len() <= 254
            && !local.is_empty()
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
            && !local.contains(unsafe_character)
            && !domain.contains(unsafe_character);
        valid.then(|| Self(text.to_owned())).ok_or(InvalidAddress)
    }
}

/// The sender people see, such as `Tick'Events <tickets@example.com>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sender(String);

impl FromStr for Sender {
    type Err = InvalidAddress;

    fn from_str(text: &str) -> Result<Self, InvalidAddress> {
        let address = match text.split_once('<') {
            Some((name, rest)) => {
                let plain = !name.contains(|c: char| c.is_control() || ",;:\"<>@".contains(c));
                let address = rest.strip_suffix('>').filter(|_| plain);
                address.ok_or(InvalidAddress)?
            }
            None => text,
        };
        address.parse::<Address>()?;
        Ok(Self(text.to_owned()))
    }
}

/// The same words twice: plain, and as HTML. It can hold a sign-in link, so printing it shows nothing.
#[derive(Clone)]
pub struct Message {
    pub to: Address,
    pub subject: String,
    pub text: String,
    pub html: String,
}

impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Message").finish_non_exhaustive()
    }
}

/// The codes are ours and safe to store and log.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum SendError {
    #[error("Not sent, may work later: {0}")]
    Temporary(&'static str),
    #[error("Not sent: {0}")]
    Permanent(&'static str),
}

#[derive(Debug, Clone)]
pub enum Delivery {
    /// Saves each message as a file. For development.
    Folder(PathBuf),
    Resend {
        api_key: SecretString,
        from: Sender,
        /// When set, every other recipient is refused. For everything but production.
        only_to: Option<Vec<Address>>,
    },
}

pub struct Mailer(Transport);

enum Transport {
    Folder(PathBuf),
    Resend {
        client: Box<resend::Resend>,
        only_to: Option<Vec<Address>>,
    },
}

impl Mailer {
    /// Fails if the system has no certificates to check the provider against.
    pub fn new(delivery: Delivery) -> std::io::Result<Self> {
        Ok(Self(match delivery {
            Delivery::Folder(path) => Transport::Folder(path),
            Delivery::Resend {
                api_key,
                from,
                only_to,
            } => Transport::Resend {
                client: Box::new(resend::Resend::new(api_key, from)?),
                only_to,
            },
        }))
    }

    /// Hands a message over. Sending again with the same key and the same message
    /// within a day delivers it once.
    pub async fn send(&self, key: Uuid, message: &Message) -> Result<(), SendError> {
        match &self.0 {
            Transport::Folder(path) => folder::save(path, key, message).await,
            Transport::Resend { client, only_to } => {
                if only_to
                    .as_ref()
                    .is_some_and(|list| !lists(list, &message.to))
                {
                    return Err(SendError::Permanent("recipient_not_allowed"));
                }
                client.send(key, message).await
            }
        }
    }
}

fn lists(list: &[Address], address: &Address) -> bool {
    list.iter()
        .any(|allowed| allowed.0.eq_ignore_ascii_case(&address.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_plain_addresses_only() {
        for good in [
            "ana@example.test",
            "ana+tickets@mail.example.test",
            "josé@example.test",
        ] {
            assert!(good.parse::<Address>().is_ok(), "{good}");
        }
        for bad in [
            "",
            "ana",
            "@example.test",
            "ana@",
            "ana@example",
            "ana@example.",
            "ana@.test",
            "ana@b@example.test",
            "ana@example.test, ben@example.test",
            "ana@example.test\r\nBcc: ben@example.test",
            "Ana <ana@example.test>",
        ] {
            assert!(bad.parse::<Address>().is_err(), "{bad}");
        }
    }

    #[test]
    fn a_sender_may_have_a_name() {
        for good in ["tickets@example.test", "Tick'Events <tickets@example.test>"] {
            assert!(good.parse::<Sender>().is_ok(), "{good}");
        }
        for bad in [
            "Tick'Events",
            "A, B <a@example.test>",
            "A <a@example.test",
            "A <a>",
        ] {
            assert!(bad.parse::<Sender>().is_err(), "{bad}");
        }
    }

    #[test]
    fn printing_reveals_neither_address_nor_text() {
        let message = Message {
            to: "ana@example.test".parse().unwrap(),
            subject: "Hello".to_owned(),
            text: "secret link".to_owned(),
            html: "secret link".to_owned(),
        };
        let printed = format!("{message:?} {:?}", message.to);
        assert!(
            !printed.contains("ana") && !printed.contains("secret"),
            "{printed}"
        );
    }

    #[tokio::test]
    async fn outside_production_only_listed_recipients_are_sent_to() {
        let mailer = Mailer::new(Delivery::Resend {
            api_key: "unused".to_owned().into(),
            from: "tickets@example.test".parse().unwrap(),
            only_to: Some(vec!["Ana@example.test".parse().unwrap()]),
        })
        .unwrap();
        let message = Message {
            to: "ben@example.test".parse().unwrap(),
            subject: String::new(),
            text: String::new(),
            html: String::new(),
        };
        assert_eq!(
            mailer.send(Uuid::nil(), &message).await,
            Err(SendError::Permanent("recipient_not_allowed"))
        );
        assert!(lists(
            &["Ana@example.test".parse().unwrap()],
            &"ana@example.test".parse().unwrap()
        ));
    }
}
