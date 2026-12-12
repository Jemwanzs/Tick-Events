# User acceptance criteria

**Status:** Proposed draft for Phase 13. Real users from SyncScore and pilot organizers carry out UAT in staging. Developers do not sign it off.

## Scenarios

| ID | User | Must be able to | Pass when |
|---|---|---|---|
| UAT-01 | Organizer | Sign up and publish a free event on a phone | Done without help |
| UAT-02 | Organizer | Publish a paid event with three own-named categories | Page and prices are right |
| UAT-03 | Organizer | Invite a colleague with limited access | Colleague sees only what is allowed |
| UAT-04 | Buyer | Register for a free event from a QR code | Pass arrives |
| UAT-05 | Buyer | Buy five tickets and assign them | Five separate passes |
| UAT-06 | Buyer | Cancel a payment and try again | No double charge; clear messages |
| UAT-07 | Attendee | Open the pass on a weak connection | Opens and scans |
| UAT-08 | Gate agent | Admit 50 people after a 10-minute briefing | No confusion over results |
| UAT-09 | Gate agent | Handle used, refunded, wrong-event and wrong-gate passes | Correct action each time |
| UAT-10 | Supervisor | Override with a reason | Recorded under both names |
| UAT-11 | Finance officer | Refund one ticket of five | Other four still valid; totals right |
| UAT-12 | Finance officer | Reconcile an event with seeded differences | Every difference found and explained |
| UAT-13 | Organizer | Postpone an event | Holders informed; tickets follow the rule |
| UAT-14 | SyncScore admin | Suspend and restore a tenant | Behaves as decided in D-227 |
| UAT-15 | Keyboard or screen-reader user | Buy a ticket and open a pass | Done without help |
| UAT-16 | Organizer in another market | Run an event in another currency and timezone | No Kenyan defaults appear |

## Launch gate

All of these are required:

- Every scenario passes, or management accepts a recorded exception.
- No open critical or high defect.
- Penetration test findings at critical and high level fixed and retested.
- Performance targets met from a Kenyan mobile network.
- Backup restored successfully within target.
- Compliance items needed for launch closed or formally accepted by management with advice.
- Runbooks rehearsed, including a gate outage.
- Support contact and hours published.

## Sign-off

| Area | Name | Date | Decision |
|---|---|---|---|
| Product owner | | | Not started |
| Finance | | | Not started |
| Security | | | Not started |
| Pilot organizer | | | Not started |
