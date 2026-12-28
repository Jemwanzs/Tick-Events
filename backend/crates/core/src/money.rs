//! Exact money. Amounts are whole minor units (cents for KES) with a currency.
//!
//! Division, percentages and rounding are missing on purpose: the rounding rule
//! for fees is an open business decision (D-219).

use std::fmt;

use serde::{Deserialize, Serialize, de};
use thiserror::Error;

/// Largest amount accepted in either direction. JavaScript cannot represent
/// larger integers exactly, so they would be corrupted in the browser.
pub const MAX_MINOR_UNITS: i64 = 9_007_199_254_740_991;

/// ISO 4217 codes with their number of decimal places. This says how to count a
/// currency, not whether it may be used: markets are configuration.
const CURRENCIES: &[(&str, u8)] = &[
    ("AED", 2),
    ("AUD", 2),
    ("BHD", 3),
    ("BIF", 0),
    ("BWP", 2),
    ("CAD", 2),
    ("CHF", 2),
    ("CNY", 2),
    ("EGP", 2),
    ("ETB", 2),
    ("EUR", 2),
    ("GBP", 2),
    ("GHS", 2),
    ("INR", 2),
    ("JOD", 3),
    ("JPY", 0),
    ("KES", 2),
    ("KWD", 3),
    ("MAD", 2),
    ("MUR", 2),
    ("MWK", 2),
    ("NGN", 2),
    ("OMR", 3),
    ("QAR", 2),
    ("RWF", 0),
    ("SAR", 2),
    ("TND", 3),
    ("TZS", 2),
    ("UGX", 0),
    ("USD", 2),
    ("XAF", 0),
    ("XOF", 0),
    ("ZAR", 2),
    ("ZMW", 2),
];

#[derive(Debug, Error, PartialEq, Eq)]
pub enum MoneyError {
    #[error("unknown currency code")]
    UnknownCurrency,
    #[error("amounts in different currencies cannot be combined")]
    CurrencyMismatch,
    #[error("amount is outside the supported range")]
    OutOfRange,
    #[error("amount is not a valid decimal for this currency")]
    InvalidAmount,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Currency {
    code: &'static str,
    decimals: u8,
}

impl Currency {
    /// Looks up an upper-case ISO 4217 code.
    pub fn from_code(code: &str) -> Result<Self, MoneyError> {
        CURRENCIES
            .iter()
            .find(|(known, _)| *known == code)
            .map(|&(code, decimals)| Self { code, decimals })
            .ok_or(MoneyError::UnknownCurrency)
    }

    /// Every currency this table knows, in the order of their codes.
    pub fn all() -> impl Iterator<Item = Self> {
        CURRENCIES
            .iter()
            .map(|&(code, decimals)| Self { code, decimals })
    }

    pub fn code(self) -> &'static str {
        self.code
    }

    pub fn decimals(self) -> u8 {
        self.decimals
    }

    fn minor_per_major(self) -> i64 {
        10_i64.pow(u32::from(self.decimals))
    }
}

impl fmt::Debug for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code)
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code)
    }
}

impl Serialize for Currency {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code)
    }
}

impl<'de> Deserialize<'de> for Currency {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = String::deserialize(deserializer)?;
        Self::from_code(&code).map_err(de::Error::custom)
    }
}

/// An exact amount in one currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawMoney", deny_unknown_fields)]
pub struct Money {
    amount: i64,
    currency: Currency,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMoney {
    amount: i64,
    currency: Currency,
}

impl TryFrom<RawMoney> for Money {
    type Error = MoneyError;

    fn try_from(raw: RawMoney) -> Result<Self, Self::Error> {
        Self::from_minor(raw.amount, raw.currency)
    }
}

impl Money {
    pub fn from_minor(amount: i64, currency: Currency) -> Result<Self, MoneyError> {
        if (-MAX_MINOR_UNITS..=MAX_MINOR_UNITS).contains(&amount) {
            Ok(Self { amount, currency })
        } else {
            Err(MoneyError::OutOfRange)
        }
    }

    /// Reads a plain decimal such as `1500` or `-0.50`. Rejects more decimal
    /// places than the currency has instead of rounding them away.
    pub fn parse(text: &str, currency: Currency) -> Result<Self, MoneyError> {
        let (negative, digits) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
        let decimals = usize::from(currency.decimals);
        let all_digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty()
            || !all_digits(whole)
            || !all_digits(fraction)
            || fraction.len() > decimals
            || digits.ends_with('.')
        {
            return Err(MoneyError::InvalidAmount);
        }
        let minor: i64 = format!("{whole}{fraction:0<decimals$}")
            .parse()
            .map_err(|_| MoneyError::OutOfRange)?;
        Self::from_minor(if negative { -minor } else { minor }, currency)
    }

    pub fn minor_units(self) -> i64 {
        self.amount
    }

    pub fn currency(self) -> Currency {
        self.currency
    }

    pub fn checked_add(self, other: Self) -> Result<Self, MoneyError> {
        self.combine(other, i64::checked_add)
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, MoneyError> {
        self.combine(other, i64::checked_sub)
    }

    pub fn checked_mul(self, quantity: u32) -> Result<Self, MoneyError> {
        let amount = self
            .amount
            .checked_mul(i64::from(quantity))
            .ok_or(MoneyError::OutOfRange)?;
        Self::from_minor(amount, self.currency)
    }

    fn combine(
        self,
        other: Self,
        operation: fn(i64, i64) -> Option<i64>,
    ) -> Result<Self, MoneyError> {
        if self.currency != other.currency {
            return Err(MoneyError::CurrencyMismatch);
        }
        let amount = operation(self.amount, other.amount).ok_or(MoneyError::OutOfRange)?;
        Self::from_minor(amount, self.currency)
    }
}

/// Writes a plain decimal without grouping, for example `KES 1500.00`.
/// Display to customers is formatted in the frontend for their locale.
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let per_major = self.currency.minor_per_major();
        let sign = if self.amount < 0 { "-" } else { "" };
        let minor = self.amount.abs();
        write!(f, "{} {sign}{}", self.currency, minor / per_major)?;
        let decimals = usize::from(self.currency.decimals);
        if decimals > 0 {
            write!(f, ".{:0decimals$}", minor % per_major)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn currency(code: &str) -> Currency {
        Currency::from_code(code).unwrap()
    }

    fn money(amount: i64, code: &str) -> Money {
        Money::from_minor(amount, currency(code)).unwrap()
    }

    #[test]
    fn formats_zero_two_and_three_decimal_currencies() {
        assert_eq!(money(150_000, "KES").to_string(), "KES 1500.00");
        assert_eq!(money(1_500, "UGX").to_string(), "UGX 1500");
        assert_eq!(money(1_500, "KWD").to_string(), "KWD 1.500");
        assert_eq!(money(-5, "KES").to_string(), "KES -0.05");
    }

    #[test]
    fn rejects_amounts_that_would_need_rounding() {
        assert_eq!(
            Money::parse("1.005", currency("KES")),
            Err(MoneyError::InvalidAmount)
        );
        assert_eq!(
            Money::parse("1.5", currency("UGX")),
            Err(MoneyError::InvalidAmount)
        );
        assert_eq!(Money::parse("1.5", currency("KES")), Ok(money(150, "KES")));
    }

    #[test]
    fn rejects_malformed_amounts() {
        for text in [
            "", "-", ".", ".5", "5.", "1e3", "+1", "--1", "1,000", " 1", "1.2.3", "１",
        ] {
            assert_eq!(
                Money::parse(text, currency("KES")),
                Err(MoneyError::InvalidAmount),
                "{text:?}"
            );
        }
    }

    #[test]
    fn refuses_to_mix_currencies() {
        assert_eq!(
            money(1, "KES").checked_add(money(1, "USD")),
            Err(MoneyError::CurrencyMismatch)
        );
    }

    #[test]
    fn refuses_to_leave_the_safe_range() {
        let largest = money(MAX_MINOR_UNITS, "KES");
        assert_eq!(
            largest.checked_add(money(1, "KES")),
            Err(MoneyError::OutOfRange)
        );
        assert_eq!(largest.checked_mul(u32::MAX), Err(MoneyError::OutOfRange));
        assert_eq!(
            Money::from_minor(i64::MIN, currency("KES")),
            Err(MoneyError::OutOfRange)
        );
        assert_eq!(
            Money::parse(&"9".repeat(40), currency("KES")),
            Err(MoneyError::OutOfRange)
        );
    }

    #[test]
    fn json_uses_minor_units_and_rejects_bad_input() {
        let json = serde_json::to_string(&money(150_000, "KES")).unwrap();
        assert_eq!(json, r#"{"amount":150000,"currency":"KES"}"#);
        for bad in [
            r#"{"amount":1500.5,"currency":"KES"}"#,
            r#"{"amount":1,"currency":"kes"}"#,
            r#"{"amount":1,"currency":"ZZZ"}"#,
            r#"{"amount":9007199254740992,"currency":"KES"}"#,
            r#"{"amount":1,"currency":"KES","extra":true}"#,
        ] {
            assert!(serde_json::from_str::<Money>(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn currency_table_is_sorted_and_unique() {
        assert!(CURRENCIES.windows(2).all(|pair| pair[0].0 < pair[1].0));
    }

    fn any_currency() -> impl Strategy<Value = Currency> {
        (0..CURRENCIES.len()).prop_map(|i| currency(CURRENCIES[i].0))
    }

    proptest! {
        #[test]
        fn text_round_trip_is_exact(amount in -MAX_MINOR_UNITS..=MAX_MINOR_UNITS, c in any_currency()) {
            let original = Money::from_minor(amount, c).unwrap();
            let text = original.to_string();
            let number = text.split_once(' ').unwrap().1;
            prop_assert_eq!(Money::parse(number, c), Ok(original));
        }

        #[test]
        fn json_round_trip_is_exact(amount in -MAX_MINOR_UNITS..=MAX_MINOR_UNITS, c in any_currency()) {
            let original = Money::from_minor(amount, c).unwrap();
            let json = serde_json::to_string(&original).unwrap();
            prop_assert_eq!(serde_json::from_str::<Money>(&json).unwrap(), original);
        }

        #[test]
        fn adding_then_subtracting_returns_the_start(a in -1_000_000_000_i64..1_000_000_000, b in -1_000_000_000_i64..1_000_000_000, c in any_currency()) {
            let (a, b) = (Money::from_minor(a, c).unwrap(), Money::from_minor(b, c).unwrap());
            prop_assert_eq!(a.checked_add(b).unwrap().checked_sub(b).unwrap(), a);
            prop_assert_eq!(a.checked_add(b), b.checked_add(a));
        }

        #[test]
        fn multiplying_equals_repeated_adding(price in 0_i64..10_000_000, quantity in 0_u32..200, c in any_currency()) {
            let price = Money::from_minor(price, c).unwrap();
            let mut total = Money::from_minor(0, c).unwrap();
            for _ in 0..quantity {
                total = total.checked_add(price).unwrap();
            }
            prop_assert_eq!(price.checked_mul(quantity).unwrap(), total);
        }
    }
}
