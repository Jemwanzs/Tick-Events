# Access control and scanner (M08, X03)

**Status:** Detailed draft. Secure online admission and scan results are Approved (P001 §10, IMG-11). Mechanisms are Proposed. Phase 10.

## Shape asked in P011

Development Prompt 011 keeps this design and widens it. Every method (camera, handheld scanner, manual code, attendee lookup, and later kiosks and outside systems) calls one admission engine, which checks the credential, ticket, order, payment, event, window, staff, device, gate, zone, session and entitlement, then uses the entitlement in one transaction. A ticket may carry several entitlements (the main admission, one per day, one per session, a zone), and each scan names the one it uses, so a zone check never uses up the main admission. Organizers manage scanner staff, devices, gates, zones and admission windows themselves; supervisors work exceptions and corrections; dashboards, the live feed and the event command centre read the same admission records.

| P011 item | Here | Decision |
|---|---|---|
| Manual code of 12 digits | Replaces ten characters | D-297 |
| Zones, sessions, multi-day, check-out | In Phase 10, no longer P11 | D-298 |
| Corrections instead of overriding "already used" | Revises "Overrides" below | D-299 |
| Restricted offline admission | An assessment only | D-300 |
| How scanner staff sign in | Account with two-step sign-in, mobile code later | D-301 |
| Geofencing | Off by default, never the only control | D-302 |
| Live updates | Server-Sent Events, polling fallback | D-303 |

Section map, open points and the concept images are in the [prompt register](../10-project-governance/PROMPT_REGISTER.md#p011-section-map).

## Scanning equipment

| Option | Support |
|---|---|
| Phone camera in the browser or installed PWA | Default, MVP |
| USB or Bluetooth 2D scanner acting as a keyboard | Works through the entry field in the MVP; named models tested later |
| Rugged Android handheld | Uses the PWA; tested later |

iOS Safari does not enable the browser's built-in barcode reader, so the scanner includes its own decoder. It must be tested on real iPhones, not only in emulators.

## One validation

A scan sends the credential, device, gate and a unique scan ID. The backend then, in one transaction:

1. Authenticates the agent and device, and confirms their assignment to this event and gate.
2. Finds the ticket within this event only.
3. Checks the rules below.
4. Uses the entitlement with a conditional update, so two simultaneous scans cannot both succeed.
5. Records the admission or denial.

See the SQL in [DATABASE_ARCHITECTURE](../04-architecture/DATABASE_ARCHITECTURE.md#concurrency). Repeating the same scan ID returns the original answer.

## Scan results

| Result | Action | Admit? |
|---|---|---|
| Valid ticket | Green confirmation, sound, vibration where supported | Yes |
| Already used | Red warning with time and gate of the earlier admission | No |
| Wrong event | Reject | No |
| Wrong gate | Show the authorized gate | No |
| Cancelled ticket | Reject | No |
| Refunded ticket | Reject | No |
| Unpaid ticket | Reject | No |
| Expired ticket | Reject | No |
| Wrong access category | Reject | No |
| Outside admission hours | Reject or request an authorized override | Override only |
| Network unavailable | Apply the approved offline policy | See below |
| Unknown or unreadable code (added) | Reject; offer manual code | No |
| Registration QR code (added) | Explain that this is not a ticket | No |
| Agent, device or gate not authorized (added) | Stop and contact a supervisor | No |

The first eleven come from IMG-11. The last three are Proposed additions.

When several problems apply, the backend returns one result in a fixed order: authorization, unknown, wrong event, ticket state, dates and hours, gate or category, already used.

"Wrong event" must not reveal details of the other event, which may belong to another organizer.

## Scanner screen

- Result fills the screen with an icon, a short word, colour and sound.
- The agent sees the attendee's name and category, and nothing more by default.
- Successful results clear after a short time. Denials stay until dismissed.
- The camera stays active, and the same code is ignored for a moment to avoid double reads.
- Connection state, gate, agent and admitted and expected counts are visible.
- The screen stays awake where the device supports it.
- App updates are not applied in the middle of a shift.

**Layout foundation (P02-M10):** `ScannerShell` keeps event, gate, session and connection state in view with no menu. `AdmissionResult` shows admit in green; already used and every other refusal in red with the reason in words; and "No connection" in a neutral style that never admits. Each result has an icon and words, so it does not rely on colour. There is no camera, validation or manual entry yet; the developer preview labels each result "Demonstration: not a real result".

## Re-entry

The organizer chooses: no re-entry, a fixed number of entries, or exit and re-entry scans. Each entry is recorded. The default is single entry.

## Overrides

A supervisor can override specific results: outside hours, wrong gate, and already used. Under P011, D-299 recommends keeping hours and gate, and handling "already used" only by an approved correction. A reason is required. The record shows both agent and supervisor. Overrides cannot admit a cancelled, refunded, unpaid or unknown ticket. The issuing process has to fix those. (D-230)

## Devices and agents

Agents join with a short-lived invitation limited to an event, gates and dates. Devices are registered, named and can be blocked immediately. Access ends automatically after the event.

## Network failure

**Offline admission is not approved.** Without a connection, the scanner must say so clearly and must not show a green result.

Venue procedure for the MVP: test the connection before opening; bring a second mobile network; use a supervisor device as a hotspot; keep a printed guest list, under data protection rules, as the organizer's own fallback.

If offline admission is considered later, the risk assessment must accept this: two disconnected devices cannot know about each other's scans, so duplicates across devices can only be found after they reconnect. Splitting tickets by gate reduces the problem and does not remove it.

## Acceptance criteria

- **ACC-1** 100 simultaneous scans of one single-entry ticket give exactly one admission.
- **ACC-2** Repeating a request after a lost response shows the original success.
- **ACC-3** An agent cannot scan for an unassigned event or gate by changing the request.
- **ACC-4** A refunded ticket is refused immediately after approval.
- **ACC-5** Repeated wrong manual codes are limited and reported.
- **ACC-6** Every result is recorded, including denials.
- **ACC-7** Every result can be understood without colour and without sound.
- **ACC-8** Scan-to-result time meets the [target](../08-quality-assurance/QA_STRATEGY.md#performance-targets) from a Kenyan mobile network.
- **ACC-9** With the network off, no admission is shown as successful.
