//! The codes of the second step: six digits from an authenticator app (RFC 6238),
//! or a recovery code.

use ring::hmac;
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use time::OffsetDateTime;

/// Seconds for which an app shows one code.
const STEP: i64 = 30;
const ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";
const RECOVERY_LENGTH: usize = 16;

/// What the app and the server share. 160 bits, as RFC 4226 recommends.
pub(crate) type AppSecret = [u8; 20];

/// A code as someone typed it.
pub(crate) enum Code {
    App(u32),
    Recovery([u8; 32]),
}

impl Code {
    /// Spaces, hyphens and capitals make no difference. Nothing if it cannot be
    /// either kind.
    pub fn read(text: &SecretString) -> Option<Self> {
        let text = text.expose_secret();
        if text.len() > 64 {
            return None;
        }
        let typed = text.chars().filter(|c| !c.is_whitespace() && *c != '-');
        let plain: String = typed.map(|c| c.to_ascii_lowercase()).collect();
        if plain.len() == 6 && plain.bytes().all(|byte| byte.is_ascii_digit()) {
            return plain.parse().ok().map(Self::App);
        }
        // Neither digit is in the alphabet, so only the letter can be meant.
        let plain = plain.replace('0', "o").replace('1', "l");
        let known = plain.bytes().all(|byte| ALPHABET.contains(&byte));
        (plain.len() == RECOVERY_LENGTH && known).then(|| Self::Recovery(fingerprint(&plain)))
    }
}

fn fingerprint(code: &str) -> [u8; 32] {
    Sha256::digest(code).into()
}

/// The step whose code this is, if it was not used before. Clocks differ a
/// little, so the code before and the one after count as well.
pub(crate) fn matching_step(
    secret: &[u8],
    code: u32,
    last_step: i64,
    now: OffsetDateTime,
) -> Option<i64> {
    let step = now.unix_timestamp().div_euclid(STEP);
    (step - 1..=step + 1).find(|step| *step > last_step && app_code(secret, *step) == code)
}

/// RFC 4226 §5.3, with the number of the step as the counter. SHA-1 is what every
/// app supports, and is sound in this use.
fn app_code(secret: &[u8], step: i64) -> u32 {
    let key = hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, secret);
    let tag = hmac::sign(&key, &step.to_be_bytes());
    let bytes = tag.as_ref();
    let start = bytes.last().map_or(0, |byte| usize::from(byte & 0xf));
    let number = bytes
        .iter()
        .skip(start)
        .take(4)
        .fold(0_u32, |number, byte| (number << 8) | u32::from(*byte));
    (number & 0x7fff_ffff) % 1_000_000
}

pub(crate) fn new_app_secret() -> Result<AppSecret, getrandom::Error> {
    let mut secret = [0; 20];
    getrandom::fill(&mut secret)?;
    Ok(secret)
}

/// A recovery code to show once, and the hash to keep.
pub(crate) fn new_recovery_code() -> Result<(String, [u8; 32]), getrandom::Error> {
    let mut bytes = [0; 10];
    getrandom::fill(&mut bytes)?;
    let code = base32(&bytes);
    let hash = fingerprint(&code);
    let shown = code
        .char_indices()
        .flat_map(|(index, c)| {
            (index > 0 && index % 4 == 0)
                .then_some('-')
                .into_iter()
                .chain([c])
        })
        .collect();
    Ok((shown, hash))
}

/// RFC 4648 base32 in small letters. For whole groups of five bytes, so there is
/// never any padding.
pub(crate) fn base32(bytes: &[u8]) -> String {
    let (groups, _) = bytes.as_chunks::<5>();
    groups
        .iter()
        .flat_map(|group| {
            let number = group
                .iter()
                .fold(0_u64, |number, byte| (number << 8) | u64::from(*byte));
            (0..8).rev().map(move |place| (number >> (place * 5)) & 31)
        })
        .filter_map(|digit| ALPHABET.get(usize::try_from(digit).ok()?))
        .map(|byte| char::from(*byte))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &[u8] = b"12345678901234567890";

    fn at(seconds: i64) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(seconds).unwrap()
    }

    /// The published examples of RFC 6238, appendix B, cut to six digits.
    #[test]
    fn gives_the_codes_of_the_standard() {
        for (seconds, code) in [
            (59, 287_082),
            (1_111_111_109, 81_804),
            (1_111_111_111, 50_471),
            (1_234_567_890, 5_924),
            (2_000_000_000, 279_037),
            (20_000_000_000, 353_130),
        ] {
            assert_eq!(app_code(SECRET, seconds / STEP), code, "{seconds}");
        }
    }

    #[test]
    fn a_code_counts_for_a_short_time_and_once() {
        let code = app_code(SECRET, 100);
        for (seconds, found) in [
            (98 * 30 + 29, None),
            (99 * 30, Some(100)),
            (100 * 30, Some(100)),
            (101 * 30 + 29, Some(100)),
            (102 * 30, None),
        ] {
            assert_eq!(
                matching_step(SECRET, code, 0, at(seconds)),
                found,
                "{seconds}"
            );
        }
        assert_eq!(matching_step(SECRET, code, 100, at(3000)), None, "used");
        // Nor does an older one, after a newer one was used.
        let older = app_code(SECRET, 99);
        assert_eq!(matching_step(SECRET, older, 100, at(3000)), None);
    }

    /// RFC 4648 §10.
    #[test]
    fn base32_follows_the_standard() {
        assert_eq!(base32(b"fooba"), "mzxw6ytb");
        assert_eq!(base32(SECRET), "gezdgnbvgy3tqojqgezdgnbvgy3tqojq");
    }

    #[test]
    fn reads_what_people_type() {
        let app = |text: &str| match Code::read(&text.into()) {
            Some(Code::App(code)) => Some(code),
            _ => None,
        };
        assert_eq!(app("012345"), Some(12_345));
        assert_eq!(app(" 012 345 "), Some(12_345));
        for bad in ["", "12345", "1234567", "12345a", "-12345", "١٢٣٤٥٦"] {
            assert_eq!(app(bad), None, "{bad}");
        }

        let recovery = |text: &str| match Code::read(&text.into()) {
            Some(Code::Recovery(hash)) => Some(hash),
            _ => None,
        };
        let (shown, hash) = new_recovery_code().unwrap();
        assert_eq!(shown.len(), 19);
        assert_eq!(recovery(&shown), Some(hash));
        assert_eq!(
            recovery(&shown.to_uppercase().replace('-', " ")),
            Some(hash)
        );
        let misread = shown.replace('o', "0").replace('l', "1");
        assert_eq!(recovery(&misread), Some(hash));
        assert_eq!(recovery(&shown[1..]), None);
        assert_eq!(recovery(&"x".repeat(5000)), None);
    }
}
