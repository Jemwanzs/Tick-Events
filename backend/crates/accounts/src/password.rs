//! Which passwords are accepted, and how they are kept.

use std::{sync::Arc, thread::available_parallelism};

use argon2::{
    Argon2,
    password_hash::{Error, PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use tokio::sync::Semaphore;
use unicode_normalization::UnicodeNormalization;

use crate::AccountError;

/// Short, because every account also has two-step sign-in before it does anything
/// beyond itself (D-288): NIST SP 800-63B allows 8 then, and 15 without it.
pub const MINIMUM: usize = 8;
/// Long enough for any password manager. Keeps the work per request small.
pub const MAXIMUM: usize = 128;

/// Fingerprints of common breached passwords, sorted. Made by
/// `scripts/breached-passwords.mjs`, which must follow the same rules.
static BREACHED: &[u8] = include_bytes!("breached-passwords.bin");
const FINGERPRINT: usize = 8;

/// The reason a new password is refused, as a code for the client.
pub fn problem(password: &SecretString, email: Option<&str>) -> Option<&'static str> {
    let password = normal(password);
    let length = password.expose_secret().chars().count();
    if length < MINIMUM {
        Some("TOO_SHORT")
    } else if length > MAXIMUM {
        Some("TOO_LONG")
    } else if is_breached(password.expose_secret())
        || email.is_some_and(|email| same(email, password.expose_secret()))
    {
        Some("TOO_COMMON")
    } else {
        None
    }
}

fn same(email: &str, password: &str) -> bool {
    email.to_lowercase() == password.to_lowercase()
}

fn is_breached(password: &str) -> bool {
    let hash = Sha256::digest(password.to_lowercase());
    let (entries, _) = BREACHED.as_chunks::<FINGERPRINT>();
    entries
        .binary_search_by(|entry| entry[..].cmp(&hash[..FINGERPRINT]))
        .is_ok()
}

/// One form for text that looks the same, because keyboards and systems build
/// accented letters differently.
fn normal(password: &SecretString) -> SecretString {
    password.expose_secret().nfkc().collect::<String>().into()
}

/// Hashes passwords with Argon2id: 19 MiB of memory and two passes, which OWASP
/// gives as its minimum. Measure on the host and raise it before launch.
#[derive(Clone)]
pub(crate) struct Passwords {
    argon: Argon2<'static>,
    /// Each hash fills one processor, so more at once would only slow the rest.
    turns: Arc<Semaphore>,
    /// Checked when there is no account, so that the answer takes as long.
    decoy: Arc<str>,
}

impl Passwords {
    pub(crate) fn new() -> Result<Self, AccountError> {
        let argon = Argon2::default();
        let decoy = hash_now(&argon, b"no account has this password")?;
        let turns = available_parallelism().map_or(1, usize::from);
        Ok(Self {
            argon,
            turns: Arc::new(Semaphore::new(turns)),
            decoy: decoy.into(),
        })
    }

    pub(crate) async fn hash(&self, password: &SecretString) -> Result<String, AccountError> {
        let password = normal(password);
        self.in_turn(move |argon| hash_now(argon, password.expose_secret().as_bytes()))
            .await
    }

    /// Whether a hash was made with other settings than new ones get.
    pub(crate) fn is_outdated(&self, hash: &str) -> bool {
        settings(hash) != settings(&self.decoy)
    }

    /// Without a hash it does the same work and answers `false`.
    pub(crate) async fn matches(
        &self,
        password: &SecretString,
        hash: Option<&str>,
    ) -> Result<bool, AccountError> {
        if password.expose_secret().chars().count() > MAXIMUM {
            return Ok(false);
        }
        let password = normal(password);
        let known = hash.is_some();
        let hash: Arc<str> = hash.map_or_else(|| self.decoy.clone(), Arc::from);
        let right = self
            .in_turn(move |argon| {
                match argon.verify_password(password.expose_secret().as_bytes(), &*hash) {
                    Ok(()) => Ok(true),
                    Err(Error::PasswordInvalid) => Ok(false),
                    Err(_) => Err(AccountError::Internal("password_check")),
                }
            })
            .await?;
        Ok(right && known)
    }

    async fn in_turn<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Argon2<'static>) -> Result<T, AccountError> + Send + 'static,
    ) -> Result<T, AccountError> {
        let failed = |_| AccountError::Internal("password_task");
        let turn = self.turns.clone().acquire_owned().await;
        let turn = turn.map_err(|_| AccountError::Internal("password_turn"))?;
        let argon = self.argon.clone();
        tokio::task::spawn_blocking(move || {
            let result = work(&argon);
            // Kept until the work is done, even if the caller has gone.
            drop(turn);
            result
        })
        .await
        .map_err(failed)?
    }
}

/// The algorithm, version and cost that a hash starts with. The salt follows.
fn settings(hash: &str) -> Option<&str> {
    let (rest, _) = hash.rsplit_once('$')?;
    rest.rsplit_once('$').map(|(settings, _)| settings)
}

fn hash_now(argon: &Argon2<'static>, password: &[u8]) -> Result<String, AccountError> {
    let hash: PasswordHash = argon
        .hash_password(password)
        .map_err(|_| AccountError::Internal("password_hash"))?;
    Ok(hash.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(password: &str) -> Option<&'static str> {
        problem(&password.into(), Some("ana.long.address@example.test"))
    }

    #[test]
    fn refuses_short_long_and_known_passwords() {
        assert_eq!(check("seven c"), Some("TOO_SHORT"));
        assert_eq!(check(&"x".repeat(129)), Some("TOO_LONG"));
        // Common short ones as well as long ones, since the minimum is 8 (D-288).
        for known in [
            "1qaz2wsx3edc4rfv",
            "1QAZ2WSX3EDC4RFV",
            "qwertyuiopasdfgh",
            "password",
            "Iloveyou1",
        ] {
            assert_eq!(check(known), Some("TOO_COMMON"), "{known}");
        }
        assert_eq!(
            check("Ana.Long.Address@example.test"),
            Some("TOO_COMMON"),
            "their own address"
        );
        assert_eq!(check("plum kettle orbit"), None);
        assert_eq!(check("Kx7#mPq2"), None, "8 characters are enough");
        // Characters count, not bytes.
        assert_eq!(check("ééééééé"), Some("TOO_SHORT"));
    }

    #[test]
    fn the_list_is_sorted_and_whole() {
        let (entries, rest) = BREACHED.as_chunks::<FINGERPRINT>();
        assert!(rest.is_empty() && entries.len() > 900_000);
        assert!(entries.is_sorted());
    }

    #[tokio::test]
    async fn a_hash_matches_its_password_only() {
        let passwords = Passwords::new().unwrap();
        let hash = passwords.hash(&"caf\u{e9} kettle orbit".into()).await;
        let hash = hash.unwrap();
        assert!(
            hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
            "{hash}"
        );
        for (password, right) in [
            ("caf\u{e9} kettle orbit", true),
            // The same letter, built from two characters.
            ("cafe\u{301} kettle orbit", true),
            ("cafe kettle orbit", false),
        ] {
            let matches = passwords.matches(&password.into(), Some(&hash)).await;
            assert_eq!(matches.unwrap(), right, "{password}");
        }
        assert!(!passwords.is_outdated(&hash));
        assert!(passwords.is_outdated(&hash.replace("t=2", "t=1")));

        let decoy = "no account has this password";
        assert!(!passwords.matches(&decoy.into(), None).await.unwrap());
    }
}
