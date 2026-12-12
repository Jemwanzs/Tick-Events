# Business model

**Status:** Revenue streams are candidates from P001 §13. The funds-flow recommendation is Proposed and needs legal advice (D-201).

## Customers

Organizers are the paying customers. Ticket buyers may carry a fee if an organizer passes it on (D-209).

## Candidate revenue streams

| Stream | Earliest phase | Depends on |
|---|---|---|
| Ticket transaction fees | P09 | Funds flow (D-201) |
| Monthly and annual subscriptions | P12 | Pricing approval (D-202) |
| Enterprise licensing | P14 | Contract templates |
| Premium features | P12 | Plan entitlements |
| Communication credits | P12 | SMS and WhatsApp costs; messaging from P11 |
| White-label services, custom domains | P15 | Certificate and domain automation |
| Marketplace promotions | P15 | Marketplace traffic |
| API integrations | P15 | Public API |
| Professional support services | P14 | Staffing |

## Who holds the money

This is the most consequential open decision. It affects licensing, contracts, tax, refunds, cash flow and the ledger. SyncScore is not assumed to be authorized to hold customer funds.

| Option | How it works | Benefits | Drawbacks |
|---|---|---|---|
| **A. Organizer's own merchant account** | Buyers pay the organizer directly; SyncScore invoices its fees | SyncScore never touches ticket money | Harder onboarding; fees collected afterwards, so there is credit risk |
| **B. Licensed provider with split settlement** | An authorized provider collects, then settles the organizer's share and SyncScore's fee separately | Simpler onboarding; fees collected at source | Depends on a provider offering and approving it |
| **C. SyncScore collects and pays out** | Buyers pay SyncScore, which settles organizers | Most control | Likely to be regulated activity; highest legal, fraud and insolvency exposure |

**Recommendation:** pursue B with an authorized provider, keep A as the fallback, and exclude C unless counsel confirms it is permitted. Build the integration layer so A and B can coexist.

The supplied dashboard concept shows "Pending settlements" (IMG-02). Under A or B, that figure must describe money held by the provider, not by SyncScore.

Regulation here is changing. See C-03 and C-04 in the [compliance register](../06-security-and-compliance/COMPLIANCE_REGISTER.md).

## Cost drivers

Hosting, payment provider fees, email and SMS, support staff, development, legal and compliance, insurance, and marketing. Nothing has been quoted. The operating costs in the [financial model](FINANCIAL_MODEL.md) have no breakdown.
