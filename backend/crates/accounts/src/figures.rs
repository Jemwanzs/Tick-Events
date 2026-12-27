//! How often each thing may be tried. Counted per address, per account, and per
//! pair of the two, because each alone can be abused:
//!
//! - Many people can share one mobile network address, so its limits are wide.
//! - A stranger can spend an account's attempts, so the waits that everyone
//!   shares are short, and only the waits of one address grow long.

use tickevents_limits::{Backoff, Quota};
use time::Duration;

const TEN_MINUTES: Duration = Duration::minutes(10);
const HOUR: Duration = Duration::hours(1);

pub const SIGN_IN_BY_ADDRESS: Quota = quota("sign_in.address", 300, TEN_MINUTES);
/// Registering, and asking for a link.
pub const OPEN_BY_ADDRESS: Quota = quota("account_request.address", 100, HOUR);
/// Opening a link. The value cannot be guessed; this limits the work caused.
pub const LINK_BY_ADDRESS: Quota = quota("link.address", 300, HOUR);

// Emails to one address. Each kind has its own count, so that a stranger who
// uses one up cannot keep the owner from the others.
pub const REGISTER: Quota = quota("register.email", 5, HOUR);
pub const VERIFY: Quota = quota("verify.email", 5, HOUR);
pub const RESET: Quota = quota("reset.email", 5, HOUR);
/// Asking to move an account to this address.
pub const CHANGE: Quota = quota("change.email", 5, HOUR);
/// One person asking that for any address.
pub const CHANGE_BY_PERSON: Quota = quota("change.person", 10, Duration::DAY);
/// Telling an owner that codes are being guessed.
pub const CODES_GUESSED: Quota = quota("codes_guessed.notice", 1, Duration::DAY);

/// One address guessing at one account.
pub const SIGN_IN_PAIR: Backoff = Backoff {
    scope: "sign_in.pair",
    free: 5,
    first: Duration::seconds(30),
    longest: Duration::minutes(15),
    forget: HOUR,
};

/// Many addresses guessing at one account. At most some 1,400 guesses a day.
pub const SIGN_IN_ACCOUNT: Backoff = Backoff {
    scope: "sign_in.account",
    free: 20,
    first: Duration::SECOND,
    longest: Duration::MINUTE,
    forget: HOUR,
};

/// The password asked for when a link confirms an address.
pub const LINK_PASSWORD: Backoff = Backoff {
    scope: "link.password",
    free: 5,
    first: Duration::seconds(30),
    longest: Duration::minutes(15),
    forget: HOUR,
};

/// Codes of the second step. Whoever gets this far knows the password, so a
/// stranger cannot use it to keep the owner waiting. At most some 100 guesses a
/// day, of a million.
pub const CODE: Backoff = Backoff {
    scope: "second_step.code",
    free: 5,
    first: Duration::seconds(30),
    longest: Duration::minutes(15),
    forget: Duration::DAY,
};

/// Answers from passkeys sent from one address. A passkey cannot be guessed, so
/// this limits the work caused; the device itself limits tries at its PIN,
/// fingerprint or face. Not counted per account, so that a stranger cannot keep
/// its owner out.
pub const PASSKEY_BY_ADDRESS: Backoff = Backoff {
    scope: "passkey.address",
    free: 10,
    first: Duration::seconds(30),
    longest: Duration::minutes(15),
    forget: HOUR,
};

/// The password asked for again inside a session.
pub const CONFIRM: Backoff = Backoff {
    scope: "confirm.password",
    free: 5,
    first: Duration::seconds(30),
    longest: Duration::minutes(15),
    forget: HOUR,
};

const fn quota(scope: &'static str, limit: i32, per: Duration) -> Quota {
    Quota { scope, limit, per }
}
