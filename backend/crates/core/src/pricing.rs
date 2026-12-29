//! The one calculator for what a plan's terms come to (P005 §19 and §20, P04-M5 part 4,
//! D-323). Every later module that prices a subscription or a ticket fee asks it, so
//! there is no second financial engine.
//!
//! Amounts are whole minor units and rates whole basis points (D-149). The caller
//! always names the rounding rule: there is no default, because the rule for fees is
//! still open (D-219). Until it is decided, results serve previews and tests only and
//! charge nothing.
//!
//! The order is fixed: the base amount, then discounts, then the result. Of the
//! discounts that apply, the one with the highest priority comes first; another is
//! added only if it and every one before it say they stack. Each applies to what is
//! left after the one before. A discount larger than what is left is refused rather
//! than set to zero, so no price or fee can go below zero by accident. The lines of a
//! quote always add up exactly to its total.

use std::cmp::Reverse;

use thiserror::Error;

use crate::money::{Currency, MAX_MINOR_UNITS};

/// One whole: 100% in basis points.
pub const WHOLE: u32 = 10_000;

/// How a part of a minor unit is settled. Always chosen by the caller (D-219).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    /// Halves away from zero.
    HalfUp,
    /// Halves to the even neighbour.
    HalfEven,
    /// Toward zero.
    Down,
    /// Away from zero.
    Up,
}

impl Rounding {
    pub const ALL: [Self; 4] = [Self::HalfUp, Self::HalfEven, Self::Down, Self::Up];

    pub fn key(self) -> &'static str {
        match self {
            Self::HalfUp => "half_up",
            Self::HalfEven => "half_even",
            Self::Down => "down",
            Self::Up => "up",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|rule| rule.key() == key)
    }
}

/// `amount × basis_points ÷ 10 000`, settled by `rule`. Exact for every amount in range.
pub fn share(amount: i64, basis_points: u32, rule: Rounding) -> i64 {
    let product = i128::from(amount) * i128::from(basis_points);
    let whole = i128::from(WHOLE);
    let quotient = product / whole;
    let remainder = product % whole;
    if remainder == 0 {
        return narrow(quotient);
    }
    let away = if product < 0 { -1 } else { 1 };
    let twice = 2 * remainder.abs();
    let up = match rule {
        Rounding::Down => false,
        Rounding::Up => true,
        Rounding::HalfUp => twice >= whole,
        Rounding::HalfEven => twice > whole || (twice == whole && quotient % 2 != 0),
    };
    narrow(if up { quotient + away } else { quotient })
}

/// The quotient of an amount in range by at most 10 000 is in range too.
fn narrow(value: i128) -> i64 {
    i64::try_from(value).unwrap_or(if value < 0 { i64::MIN } else { i64::MAX })
}

/// What a discount takes off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reduction {
    /// A share of what is left, in basis points (1 to 10 000).
    Percent { basis_points: u32 },
    /// A fixed amount in minor units of the quote's currency.
    Amount { amount: i64, currency: Currency },
}

/// What a discount applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applies {
    /// The subscription's base amount.
    Subscription,
    /// The Tick'Events fee on one ticket, percentage and fixed part together.
    TicketFee,
}

/// One discount as the calculator sees it. Where it came from, who approved it and
/// whether it is in force are for the caller to settle first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discount {
    pub reference: String,
    pub applies: Applies,
    pub reduction: Reduction,
    /// Higher comes first.
    pub priority: i32,
    pub stacks: bool,
}

/// A plan version's terms in one currency, as `plan_prices` holds them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Terms {
    pub currency: Currency,
    pub base_amount: i64,
    pub fee_basis_points: u32,
    pub ticket_fee_amount: i64,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PricingError {
    #[error("an amount is below zero or out of range")]
    AmountNotValid,
    #[error("a percentage is outside 0 to 100%")]
    PercentNotValid,
    #[error("a discount is in another currency")]
    CurrencyMismatch,
    /// Refused, never set to zero.
    #[error("discount {0} would take the amount below zero")]
    BelowZero(String),
}

/// One discount taken off, in minor units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub reference: String,
    pub amount: i64,
}

/// The discounts that apply and what is left. `start − Σ lines = total`, exactly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reduced {
    pub start: i64,
    pub lines: Vec<Line>,
    /// Discounts that apply but do not stack with the ones taken.
    pub left_out: Vec<String>,
    pub total: i64,
}

/// A subscription's charge for one period.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubscriptionQuote {
    pub currency: Currency,
    pub charge: Reduced,
}

/// The Tick'Events fee on one ticket. The ticket price is the organizer's sale, not
/// SyncScore's revenue (§20); who pays the fee is still open (D-209).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketFeeQuote {
    pub currency: Currency,
    pub ticket_price: i64,
    pub percentage_part: i64,
    pub fixed_part: i64,
    pub fee: Reduced,
}

fn amount_in_range(amount: i64) -> Result<i64, PricingError> {
    if (0..=MAX_MINOR_UNITS).contains(&amount) {
        Ok(amount)
    } else {
        Err(PricingError::AmountNotValid)
    }
}

fn check_terms(terms: &Terms) -> Result<(), PricingError> {
    amount_in_range(terms.base_amount)?;
    amount_in_range(terms.ticket_fee_amount)?;
    if terms.fee_basis_points > WHOLE {
        return Err(PricingError::PercentNotValid);
    }
    Ok(())
}

/// Which discounts are taken, in order: the highest priority first, then each one
/// that stacks while every one taken so far stacks too. Ties go by reference, so the
/// order in which discounts arrive never changes the answer.
fn chosen(discounts: &[Discount], applies: Applies) -> (Vec<&Discount>, Vec<String>) {
    let mut candidates: Vec<&Discount> = discounts
        .iter()
        .filter(|one| one.applies == applies)
        .collect();
    candidates.sort_by_key(|one| (Reverse(one.priority), one.reference.as_str()));
    let mut taken: Vec<&Discount> = Vec::new();
    let mut left_out = Vec::new();
    for one in candidates {
        let fits = taken.is_empty() || (one.stacks && taken.iter().all(|t| t.stacks));
        if fits {
            taken.push(one);
        } else {
            left_out.push(one.reference.clone());
        }
    }
    (taken, left_out)
}

fn reduce(
    start: i64,
    currency: Currency,
    discounts: &[Discount],
    applies: Applies,
    rule: Rounding,
) -> Result<Reduced, PricingError> {
    let (taken, left_out) = chosen(discounts, applies);
    let mut left = start;
    let mut lines = Vec::with_capacity(taken.len());
    for one in taken {
        let off = match one.reduction {
            Reduction::Percent { basis_points } => {
                if basis_points == 0 || basis_points > WHOLE {
                    return Err(PricingError::PercentNotValid);
                }
                share(left, basis_points, rule)
            }
            Reduction::Amount {
                amount,
                currency: own,
            } => {
                if own != currency {
                    return Err(PricingError::CurrencyMismatch);
                }
                if amount_in_range(amount)? == 0 {
                    return Err(PricingError::AmountNotValid);
                }
                amount
            }
        };
        if off > left {
            return Err(PricingError::BelowZero(one.reference.clone()));
        }
        left -= off;
        lines.push(Line {
            reference: one.reference.clone(),
            amount: off,
        });
    }
    Ok(Reduced {
        start,
        lines,
        left_out,
        total: left,
    })
}

/// What one period of a subscription comes to, after the discounts on it.
pub fn subscription(
    terms: &Terms,
    discounts: &[Discount],
    rule: Rounding,
) -> Result<SubscriptionQuote, PricingError> {
    check_terms(terms)?;
    Ok(SubscriptionQuote {
        currency: terms.currency,
        charge: reduce(
            terms.base_amount,
            terms.currency,
            discounts,
            Applies::Subscription,
            rule,
        )?,
    })
}

/// The Tick'Events fee on one ticket at `ticket_price`, after the discounts on fees.
pub fn ticket_fee(
    terms: &Terms,
    ticket_price: i64,
    discounts: &[Discount],
    rule: Rounding,
) -> Result<TicketFeeQuote, PricingError> {
    check_terms(terms)?;
    let ticket_price = amount_in_range(ticket_price)?;
    let percentage_part = share(ticket_price, terms.fee_basis_points, rule);
    let fixed_part = terms.ticket_fee_amount;
    let start = percentage_part
        .checked_add(fixed_part)
        .filter(|sum| *sum <= MAX_MINOR_UNITS)
        .ok_or(PricingError::AmountNotValid)?;
    Ok(TicketFeeQuote {
        currency: terms.currency,
        ticket_price,
        percentage_part,
        fixed_part,
        fee: reduce(start, terms.currency, discounts, Applies::TicketFee, rule)?,
    })
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn currency(code: &str) -> Currency {
        Currency::from_code(code).unwrap()
    }

    fn terms(code: &str, base: i64, bp: u32, fixed: i64) -> Terms {
        Terms {
            currency: currency(code),
            base_amount: base,
            fee_basis_points: bp,
            ticket_fee_amount: fixed,
        }
    }

    fn percent(
        reference: &str,
        applies: Applies,
        bp: u32,
        priority: i32,
        stacks: bool,
    ) -> Discount {
        Discount {
            reference: reference.into(),
            applies,
            reduction: Reduction::Percent { basis_points: bp },
            priority,
            stacks,
        }
    }

    fn amount(reference: &str, code: &str, minor: i64, priority: i32, stacks: bool) -> Discount {
        Discount {
            reference: reference.into(),
            applies: Applies::Subscription,
            reduction: Reduction::Amount {
                amount: minor,
                currency: currency(code),
            },
            priority,
            stacks,
        }
    }

    #[test]
    fn each_rule_settles_halves_and_parts_as_named() {
        // 25 × 50% = 12.5; 15 × 50% = 7.5; 7 × 10% = 0.7; -25 × 50% = -12.5.
        let cases = [
            (Rounding::HalfUp, [13, 8, 1, -13]),
            (Rounding::HalfEven, [12, 8, 1, -12]),
            (Rounding::Down, [12, 7, 0, -12]),
            (Rounding::Up, [13, 8, 1, -13]),
        ];
        for (rule, [a, b, c, d]) in cases {
            assert_eq!(share(25, 5_000, rule), a, "{rule:?}");
            assert_eq!(share(15, 5_000, rule), b, "{rule:?}");
            assert_eq!(share(7, 1_000, rule), c, "{rule:?}");
            assert_eq!(share(-25, 5_000, rule), d, "{rule:?}");
        }
        assert_eq!(Rounding::from_key("half_even"), Some(Rounding::HalfEven));
        assert_eq!(Rounding::from_key("bankers"), None);
    }

    #[test]
    fn a_fee_is_counted_in_the_currencys_own_minor_units() {
        // 2.5% of UGX 150,000 (0 decimals), GHS 250.50 (2) and BHD 1.250 (3).
        let ugx = ticket_fee(&terms("UGX", 0, 250, 0), 150_000, &[], Rounding::HalfUp).unwrap();
        assert_eq!(ugx.fee.total, 3_750);
        let ghs = ticket_fee(&terms("GHS", 0, 250, 150), 25_050, &[], Rounding::HalfUp).unwrap();
        // 626.25 → 626, plus the fixed GHS 1.50.
        assert_eq!((ghs.percentage_part, ghs.fee.total), (626, 776));
        let bhd = ticket_fee(&terms("BHD", 0, 250, 0), 1_250, &[], Rounding::Down).unwrap();
        assert_eq!(bhd.fee.total, 31);
    }

    #[test]
    fn only_the_highest_priority_applies_unless_both_stack() {
        let base = terms("KES", 100_000, 0, 0);
        let alone = [
            percent("small", Applies::Subscription, 1_000, 1, true),
            percent("big", Applies::Subscription, 2_000, 5, false),
        ];
        let quote = subscription(&base, &alone, Rounding::HalfUp).unwrap();
        assert_eq!(quote.charge.lines.len(), 1);
        assert_eq!(quote.charge.lines[0].reference, "big");
        assert_eq!(quote.charge.left_out, ["small"]);
        assert_eq!(quote.charge.total, 80_000);

        let both = [
            percent("small", Applies::Subscription, 1_000, 1, true),
            percent("big", Applies::Subscription, 2_000, 5, true),
            amount("flat", "KES", 5_000, 3, true),
        ];
        let quote = subscription(&base, &both, Rounding::HalfUp).unwrap();
        // 100,000 − 20% = 80,000; − 5,000 = 75,000; − 10% = 67,500.
        let taken: Vec<_> = quote
            .charge
            .lines
            .iter()
            .map(|l| (l.reference.as_str(), l.amount))
            .collect();
        assert_eq!(taken, [("big", 20_000), ("flat", 5_000), ("small", 7_500)]);
        assert_eq!(quote.charge.total, 67_500);
    }

    #[test]
    fn a_discount_on_one_thing_leaves_the_other_alone() {
        let base = terms("KES", 100_000, 500, 0);
        let fee_only = [percent("fees", Applies::TicketFee, 5_000, 1, false)];
        assert_eq!(
            subscription(&base, &fee_only, Rounding::Down)
                .unwrap()
                .charge
                .total,
            100_000
        );
        let fee = ticket_fee(&base, 200_000, &fee_only, Rounding::Down).unwrap();
        assert_eq!((fee.fee.start, fee.fee.total), (10_000, 5_000));
    }

    #[test]
    fn below_zero_mismatched_or_impossible_discounts_are_refused() {
        let base = terms("KES", 1_000, 0, 0);
        assert_eq!(
            subscription(
                &base,
                &[amount("too_much", "KES", 1_001, 1, false)],
                Rounding::Up
            ),
            Err(PricingError::BelowZero("too_much".into()))
        );
        assert_eq!(
            subscription(
                &base,
                &[amount("dollars", "USD", 10, 1, false)],
                Rounding::Up
            ),
            Err(PricingError::CurrencyMismatch)
        );
        assert_eq!(
            subscription(
                &base,
                &[percent("more", Applies::Subscription, 10_001, 1, false)],
                Rounding::Up
            ),
            Err(PricingError::PercentNotValid)
        );
        assert_eq!(
            subscription(&terms("KES", -1, 0, 0), &[], Rounding::Up),
            Err(PricingError::AmountNotValid)
        );
        // A waiver takes all of it and leaves exactly zero.
        let waived = subscription(
            &base,
            &[percent("waiver", Applies::Subscription, WHOLE, 1, false)],
            Rounding::Up,
        );
        assert_eq!(waived.unwrap().charge.total, 0);
    }

    fn any_currency() -> impl Strategy<Value = Currency> {
        prop::sample::select(Currency::all().collect::<Vec<_>>())
    }

    fn any_rule() -> impl Strategy<Value = Rounding> {
        prop::sample::select(Rounding::ALL.to_vec())
    }

    fn any_discount(c: Currency) -> impl Strategy<Value = Discount> {
        (
            "[a-z]{1,6}",
            prop_oneof![Just(Applies::Subscription), Just(Applies::TicketFee)],
            prop_oneof![
                (1..=WHOLE).prop_map(|bp| Reduction::Percent { basis_points: bp }),
                (1_i64..1_000_000).prop_map(move |a| Reduction::Amount {
                    amount: a,
                    currency: c
                }),
            ],
            -5_i32..5,
            any::<bool>(),
        )
            .prop_map(
                |(reference, applies, reduction, priority, stacks)| Discount {
                    reference,
                    applies,
                    reduction,
                    priority,
                    stacks,
                },
            )
    }

    proptest! {
        #[test]
        fn a_share_is_within_one_minor_unit_of_the_exact_value(amount in -MAX_MINOR_UNITS..=MAX_MINOR_UNITS, bp in 0..=WHOLE, rule in any_rule()) {
            let exact = i128::from(amount) * i128::from(bp);
            let settled = i128::from(share(amount, bp, rule)) * i128::from(WHOLE);
            prop_assert!((exact - settled).abs() < i128::from(WHOLE));
            prop_assert_eq!(share(-amount, bp, rule), -share(amount, bp, rule));
        }

        #[test]
        fn quotes_add_up_exactly_and_never_go_below_zero(
            (c, mut discounts) in any_currency().prop_flat_map(|c| (Just(c), prop::collection::vec(any_discount(c), 0..5))),
            base in 0_i64..10_000_000_000,
            price in 0_i64..10_000_000_000,
            bp in 0..=WHOLE,
            fixed in 0_i64..1_000_000,
            rule in any_rule(),
        ) {
            // References are unique, as the register keeps them.
            let mut seen = std::collections::HashSet::new();
            discounts.retain(|one| seen.insert(one.reference.clone()));
            let terms = Terms { currency: c, base_amount: base, fee_basis_points: bp, ticket_fee_amount: fixed };
            for reduced in [
                subscription(&terms, &discounts, rule).map(|q| q.charge),
                ticket_fee(&terms, price, &discounts, rule).map(|q| q.fee),
            ] {
                match reduced {
                    Ok(r) => {
                        let taken: i64 = r.lines.iter().map(|l| l.amount).sum();
                        prop_assert_eq!(r.start - taken, r.total);
                        prop_assert!(r.total >= 0 && r.total <= r.start);
                        prop_assert!(r.lines.iter().all(|l| l.amount >= 0));
                    }
                    Err(error) => prop_assert!(matches!(error, PricingError::BelowZero(_))),
                }
            }
            // The order in which discounts arrive never changes the answer.
            let mut reversed = discounts.clone();
            reversed.reverse();
            prop_assert_eq!(subscription(&terms, &discounts, rule), subscription(&terms, &reversed, rule));
        }
    }
}
