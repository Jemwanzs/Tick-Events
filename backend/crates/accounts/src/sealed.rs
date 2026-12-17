//! Encrypts what the application must be able to read back, such as the secret
//! of an authenticator app. The keys live outside the database, so a copy of the
//! database alone gives nothing away.

use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use secrecy::{ExposeSecret, SecretBox};
use sha2::{Digest, Sha256};
use tickevents_core::id::UserId;

use crate::AccountError;

/// The first key encrypts. The others only read what was encrypted before they
/// were replaced.
pub struct Keys(Vec<Key>);

struct Key {
    id: String,
    key: LessSafeKey,
}

/// An encrypted value and the name of its key.
pub(crate) struct Sealed {
    pub key_id: String,
    pub bytes: Vec<u8>,
}

impl Keys {
    /// Fails without any key.
    pub fn new(keys: &[SecretBox<[u8; 32]>]) -> Result<Self, AccountError> {
        if keys.is_empty() {
            return Err(AccountError::Internal("no_encryption_key"));
        }
        let keys: Result<Vec<_>, AccountError> = keys
            .iter()
            .map(|key| {
                let key = key.expose_secret();
                let digest = Sha256::digest(key);
                let unbound = UnboundKey::new(&AES_256_GCM, key)
                    .map_err(|_| AccountError::Internal("encryption_key"))?;
                Ok(Key {
                    id: digest[..8].iter().map(|b| format!("{b:02x}")).collect(),
                    key: LessSafeKey::new(unbound),
                })
            })
            .collect();
        Ok(Self(keys?))
    }

    /// The result opens only for the same person, so that a value copied to
    /// someone else's row is worthless.
    pub(crate) fn seal(&self, owner: UserId, value: &[u8]) -> Result<Sealed, AccountError> {
        let failed = || AccountError::Internal("encryption");
        let key = self.0.first().ok_or_else(failed)?;
        let mut nonce = [0; NONCE_LEN];
        getrandom::fill(&mut nonce).map_err(|_| AccountError::Internal("random"))?;
        let mut text = value.to_vec();
        key.key
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(owner.0.as_bytes()),
                &mut text,
            )
            .map_err(|_| failed())?;
        let mut bytes = nonce.to_vec();
        bytes.append(&mut text);
        Ok(Sealed {
            key_id: key.id.clone(),
            bytes,
        })
    }

    pub(crate) fn open(&self, owner: UserId, sealed: &Sealed) -> Result<Vec<u8>, AccountError> {
        let failed = || AccountError::Internal("decryption");
        let key = self.0.iter().find(|key| key.id == sealed.key_id);
        let key = key.ok_or(AccountError::Internal("encryption_key_missing"))?;
        let (nonce, text) = sealed
            .bytes
            .split_at_checked(NONCE_LEN)
            .ok_or_else(failed)?;
        let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| failed())?;
        let mut text = text.to_vec();
        let value = key
            .key
            .open_in_place(nonce, Aad::from(owner.0.as_bytes()), &mut text)
            .map_err(|_| failed())?;
        Ok(value.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    fn keys(bytes: &[u8]) -> Keys {
        let keys: Vec<_> = bytes
            .iter()
            .map(|byte| SecretBox::new(Box::new([*byte; 32])))
            .collect();
        Keys::new(&keys).unwrap()
    }

    #[test]
    fn opens_only_whole_for_its_owner_and_with_its_key() {
        let (ana, ben) = (UserId(Uuid::from_u128(1)), UserId(Uuid::from_u128(2)));
        let mut sealed = keys(&[1]).seal(ana, b"twenty bytes exactly").unwrap();
        assert_eq!(sealed.bytes.len(), 48);
        assert!(!sealed.bytes.windows(6).any(|part| part == b"twenty"));

        let value = keys(&[1]).open(ana, &sealed).unwrap();
        assert_eq!(value, b"twenty bytes exactly");
        // A new key goes first; what the old one encrypted still opens.
        assert!(keys(&[2, 1]).open(ana, &sealed).is_ok());

        assert!(keys(&[2]).open(ana, &sealed).is_err());
        assert!(keys(&[1]).open(ben, &sealed).is_err());
        sealed.bytes[20] ^= 1;
        assert!(keys(&[1]).open(ana, &sealed).is_err());
        sealed.bytes.truncate(5);
        assert!(keys(&[1]).open(ana, &sealed).is_err());
        assert!(Keys::new(&[]).is_err());
    }

    #[test]
    fn the_same_value_never_looks_the_same() {
        let (keys, ana) = (keys(&[1]), UserId(Uuid::from_u128(1)));
        let [a, b] = [(); 2].map(|()| keys.seal(ana, b"value").unwrap().bytes);
        assert_ne!(a, b);
    }
}
