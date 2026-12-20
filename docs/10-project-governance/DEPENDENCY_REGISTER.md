# Dependency register

**Status:** Current on 2026-12-21. Covers people, services and equipment outside the code. Software libraries are in [TECHNOLOGY_STACK](../04-architecture/TECHNOLOGY_STACK.md).

| ID | Dependency | Needed for | Lead time | Cost | State |
|---|---|---|---|---|---|
| DEP-001 | GitHub repository `Jemwanzs/Tick-Events` | Everything | None | None | Public since 2026-12-13 (D-019), in use |
| DEP-002 | Railway account and plan | Staging, production | Short | Yes; needs approval | Pro plan. Web service in `production`; web, API and database in a private `staging` environment (D-177). No address |
| DEP-003 | Email provider: Resend (D-029) | P03 | Days; domain setup needed | Free plan to start; a paid one needs approval | Chosen. Connection built and answered by Resend; no account key or verified domain yet |
| DEP-004 | M-Pesa business account and developer access | P09 | Unknown; start early | Transaction fees | Not started |
| DEP-005 | Card or split-settlement provider agreement | P09 | Unknown; start early | Transaction fees | Not started |
| DEP-006 | Legal adviser: payments, data, consumer law, trademark | P05, P09, launch | Start now | Yes | Not engaged |
| DEP-007 | Accountant or tax adviser | P09 | Start before P08 | Yes | Not engaged |
| DEP-008 | Physical test phones and one 2D scanner | P10 | Days | Yes | Not listed |
| DEP-009 | Domain name | P03 email, public event pages and registration QR codes (P06) | Short | Yes | Not registered by this project |
| DEP-010 | Logo in vector form, and light and single-colour versions | P02 | Owner | Unknown | Pictures received and approved; the rest awaited |
| DEP-011 | SMS and WhatsApp providers and sender approval | P11 | Unknown | Per message | Not evaluated |
| DEP-012 | Pilot organizers | After P10 | Start by P06 | None | Not identified |
| DEP-013 | Penetration tester and accessibility auditor | P13 | Book by P11 | Yes | Not engaged |
| DEP-014 | Object storage | P05 (documents, logos), P06 (event images and documents), P07 (designs) | Short | Yes | Not evaluated; D-237 |
| DEP-015 | SMS provider | One-time codes for attendees (P06), later notices (P11) | Short to medium: sender registration differs by country | Yes, per message | Not evaluated; D-238 |

## Most urgent

DEP-006, then DEP-004 and DEP-005. The funds-flow answer shapes the payment design, and outside approval can take longer than the code.
