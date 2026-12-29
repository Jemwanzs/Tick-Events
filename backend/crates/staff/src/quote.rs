//! What a plan version's terms come to (P005 §19 and §20, P04-M5 part 4, D-323).
//!
//! A preview only: the rounding rule for fees is open (D-219), so staff choose one for
//! each quote, and nothing is charged or kept. Discounts are what-ifs typed for the
//! preview and, when asked for, the approved discounts in force now for the plan and for
//! the workspace or country named (D-324). The numbers come from
//! `tickevents_core::pricing`, the one calculator.

use tickevents_core::{
    id::UserId,
    money::Currency,
    pricing::{self, Applies, Discount, PricingError, Reduced, Reduction, Rounding, Terms},
};
use uuid::Uuid;

use crate::{
    Permission, Staff, StaffError,
    discount::{QuoteFor, discounts_in_force},
    plan::version_detail,
};

/// At most this many what-if discounts in one quote.
pub const MOST_WHAT_IFS: usize = 5;
const LONGEST_REFERENCE: usize = 40;

/// A discount typed for a preview.
#[derive(Debug, Clone)]
pub struct WhatIf<'a> {
    pub reference: Option<&'a str>,
    /// `subscription` or `ticket_fee`.
    pub applies: Option<&'a str>,
    /// `percent` (basis points) or `amount` (minor units).
    pub kind: Option<&'a str>,
    pub value: Option<i64>,
    pub priority: i32,
    pub stacks: bool,
}

#[derive(Debug, Clone)]
pub struct QuoteRequest<'a> {
    pub currency: Option<&'a str>,
    pub rounding: Option<&'a str>,
    /// The price of one ticket, in minor units; none for no ticket fee.
    pub ticket_price: Option<i64>,
    pub what_ifs: Vec<WhatIf<'a>>,
    /// Whether to take the approved discounts in force, which needs the right to read
    /// the discount register.
    pub recorded: bool,
    /// Whom recorded discounts are looked up for, besides the plan.
    pub whom: QuoteFor<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quote {
    pub currency: String,
    pub rounding: Rounding,
    pub subscription: Reduced,
    pub ticket: Option<TicketQuote>,
    /// The references of the recorded discounts that were considered, taken or not.
    pub recorded: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketQuote {
    pub price: i64,
    pub percentage_part: i64,
    pub fixed_part: i64,
    pub fee: Reduced,
}

type Problems = Vec<(&'static str, &'static str)>;

fn discount_of(one: &WhatIf<'_>, currency: Currency, problems: &mut Problems) -> Option<Discount> {
    let reference = one.reference.map(str::trim).unwrap_or_default();
    if reference.is_empty() {
        problems.push(("discounts", "REFERENCE_REQUIRED"));
    } else if reference.chars().count() > LONGEST_REFERENCE {
        problems.push(("discounts", "REFERENCE_TOO_LONG"));
    }
    let applies = match one.applies {
        Some("subscription") => Some(Applies::Subscription),
        Some("ticket_fee") => Some(Applies::TicketFee),
        _ => {
            problems.push(("discounts", "APPLIES_NOT_VALID"));
            None
        }
    };
    let reduction = match (one.kind, one.value) {
        (Some("percent"), Some(bp)) if (1..=i64::from(pricing::WHOLE)).contains(&bp) => {
            u32::try_from(bp)
                .ok()
                .map(|basis_points| Reduction::Percent { basis_points })
        }
        (Some("amount"), Some(amount)) if amount > 0 => {
            Some(Reduction::Amount { amount, currency })
        }
        _ => {
            problems.push(("discounts", "VALUE_NOT_VALID"));
            None
        }
    };
    Some(Discount {
        reference: reference.to_owned(),
        applies: applies?,
        reduction: reduction?,
        priority: one.priority,
        stacks: one.stacks,
    })
}

fn refused(error: PricingError) -> StaffError {
    StaffError::Invalid(vec![match error {
        PricingError::BelowZero(_) => ("discounts", "BELOW_ZERO"),
        PricingError::AmountNotValid => ("ticketPrice", "NOT_VALID"),
        PricingError::PercentNotValid | PricingError::CurrencyMismatch => {
            ("discounts", "NOT_VALID")
        }
    }])
}

impl Staff {
    /// What one version's terms come to in one currency, with a rounding rule the
    /// caller names. Needs `platform.plans.read`; changes and records nothing.
    pub async fn plan_quote(
        &self,
        user: UserId,
        plan: Uuid,
        version: Uuid,
        request: QuoteRequest<'_>,
    ) -> Result<Quote, StaffError> {
        let (mut tx, access) = self.open(user, Some(Permission::PlansRead)).await?;
        let reads_discounts = [Permission::DiscountsRequest, Permission::DiscountsApprove]
            .iter()
            .any(|need| access.permissions.contains(need));
        if request.recorded && !reads_discounts {
            return Err(StaffError::NotAllowed);
        }
        let found = version_detail(tx.connection(), plan, version).await?;

        let mut problems: Problems = Vec::new();
        let rounding = match request.rounding {
            None => {
                problems.push(("rounding", "REQUIRED"));
                None
            }
            Some(key) => Rounding::from_key(key).or_else(|| {
                problems.push(("rounding", "NOT_VALID"));
                None
            }),
        };
        let price = match request.currency {
            None => {
                problems.push(("currency", "REQUIRED"));
                None
            }
            Some(code) => found
                .terms
                .prices
                .iter()
                .find(|price| price.currency == code)
                .or_else(|| {
                    problems.push(("currency", "NOT_PRICED"));
                    None
                }),
        };
        if request.ticket_price.is_some_and(|amount| amount < 0) {
            problems.push(("ticketPrice", "NOT_VALID"));
        }
        if request.what_ifs.len() > MOST_WHAT_IFS {
            problems.push(("discounts", "TOO_MANY"));
        }
        let whom = if request.recorded {
            request.whom
        } else {
            QuoteFor::default()
        };
        if whom.tenant.is_some() && whom.country.is_some() {
            problems.push(("for", "NOT_VALID"));
        }
        let currency = price.and_then(|price| Currency::from_code(&price.currency).ok());
        let mut discounts = Vec::new();
        let mut recorded = Vec::new();
        if let Some(currency) = currency {
            if request.recorded {
                let now = self.clock.now();
                let found_now =
                    discounts_in_force(tx.connection(), &found.reference, currency, whom, now)
                        .await?;
                recorded = found_now.iter().map(|one| one.reference.clone()).collect();
                discounts.extend(found_now);
            }
            for one in &request.what_ifs {
                discounts.extend(discount_of(one, currency, &mut problems));
            }
            let mut seen = std::collections::HashSet::new();
            if !discounts
                .iter()
                .all(|one| seen.insert(one.reference.as_str()))
            {
                problems.push(("discounts", "REFERENCE_REPEATED"));
            }
        }
        problems.sort_unstable();
        problems.dedup();
        let (Some(rounding), Some(price), Some(currency), true) =
            (rounding, price, currency, problems.is_empty())
        else {
            return Err(StaffError::Invalid(problems));
        };
        let terms = Terms {
            currency,
            base_amount: price.base_amount,
            fee_basis_points: u32::try_from(price.fee_basis_points)
                .map_err(|_| refused(PricingError::PercentNotValid))?,
            ticket_fee_amount: price.ticket_fee_amount,
        };
        let subscription = pricing::subscription(&terms, &discounts, rounding).map_err(refused)?;
        let ticket = request
            .ticket_price
            .map(|amount| pricing::ticket_fee(&terms, amount, &discounts, rounding))
            .transpose()
            .map_err(refused)?
            .map(|quote| TicketQuote {
                price: quote.ticket_price,
                percentage_part: quote.percentage_part,
                fixed_part: quote.fixed_part,
                fee: quote.fee,
            });
        tx.commit().await?;
        Ok(Quote {
            currency: price.currency.clone(),
            rounding,
            subscription: subscription.charge,
            ticket,
            recorded,
        })
    }
}
