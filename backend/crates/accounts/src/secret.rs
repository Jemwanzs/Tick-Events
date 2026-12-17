//! Random values that prove something: a session, or a link sent by email.

use std::{fmt, str::FromStr};

use sha2::{Digest, Sha256};

/// 32 random bytes. The database holds only the hash. A plain hash is enough,
/// because nobody can try every value. Never appears in logs.
#[derive(Clone)]
pub struct Secret([u8; 32]);

impl Secret {
    pub fn generate() -> Result<Self, getrandom::Error> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes)?;
        Ok(Self(bytes))
    }

    pub fn hash(&self) -> [u8; 32] {
        Sha256::digest(self.0).into()
    }

    /// For the cookie or the link, and nothing else.
    pub fn expose(&self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[secret]")
    }
}

impl FromStr for Secret {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let mut bytes = [0; 32];
        if text.len() != 64 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(());
        }
        for (index, byte) in bytes.iter_mut().enumerate() {
            let digits = text.get(index * 2..index * 2 + 2).ok_or(())?;
            *byte = u8::from_str_radix(digits, 16).map_err(|_| ())?;
        }
        Ok(Self(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_the_trip_to_the_browser() {
        let secret = Secret::generate().unwrap();
        let back: Secret = secret.expose().parse().unwrap();
        assert_eq!(back.hash(), secret.hash());
        assert_ne!(Secret::generate().unwrap().hash(), secret.hash());
    }

    #[test]
    fn refuses_anything_else_and_prints_nothing() {
        for bad in ["", "abc", &"g".repeat(64), &"é".repeat(32), &"a".repeat(65)] {
            assert!(bad.parse::<Secret>().is_err(), "{bad}");
        }
        let secret = Secret::generate().unwrap();
        assert_eq!(format!("{secret:?}"), "[secret]");
    }
}
