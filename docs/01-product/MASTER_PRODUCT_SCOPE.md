# Master product scope

**Status:** Approved scope (P001 §5 to §11) unless marked Proposed. Numbered requirements are in [PRODUCT_REQUIREMENTS](PRODUCT_REQUIREMENTS.md); release boundaries are in [MVP_SCOPE](MVP_SCOPE.md).

## Business hierarchy

```text
SyncScore Limited (platform owner)
└── Tenant (organizer workspace: individual, business, institution or agency)
    ├── Team members, roles and permissions
    └── Events
        ├── Event teams, gates, zones and sessions
        ├── Ticket categories and registration forms
        └── Orders → Payments
                  → Tickets → Attendees → Admissions
```

An agency will eventually manage several client workspaces, each with its own branding, permissions and financial arrangements. Each client workspace stays a separate tenant; agency access is granted across them (Proposed).

## User-facing experiences

| ID | Experience | Main users |
|---|---|---|
| X01 | Public website and event marketplace | Public |
| X02 | Attendee portal | Ticket buyers and attendees |
| X03 | Event scanner | Gate agents, supervisors |
| X04 | Partner, sponsor and exhibitor portal | Partners |
| X05 | Platform owner console | Authorized SyncScore staff |
| M01 to M20 | Organizer workspace | Organizers and their teams |

These are distinct experiences in one product, not separate repositories or disconnected applications.

## Product extensions

Extension names are a branding layer over modules in the [module register](MODULE_REGISTER.md). No extension needs its own application.

| Extension | Purpose | Maps to | Release (Proposed, D-204) |
|---|---|---|---|
| Discover | Public marketplace | X01 | MVP, basic |
| Studio | Planning and creation | M02, M03 | MVP |
| Design | Banners, posters, branding | M04 | MVP, basic templates |
| Pass | Digital tickets, accreditation | M05, M06, X02 | MVP |
| Scan | QR validation, admission | M08, X03 | MVP |
| Pay | Payment integrations | M10 | MVP |
| Finance | Reconciliation, profitability | M11 | MVP for reconciliation; profitability later |
| Console | Platform administration | X05 | MVP, core |
| Insights | Analytics and reporting | M01, M15 | Basic in MVP; advanced later |
| Connect | Sponsors, exhibitors, partners | M14, X04 | After MVP |
| AI | Intelligent assistance | None yet | Future |

## Customer segments

Concerts and festivals; corporate conferences; schools and universities; religious organizations; sports and tournaments; weddings and private events; training and workshops; exhibitions and trade fairs; government events; virtual and hybrid events; professional associations; hotels and event venues (IMG-01).

Each segment may have templates with suggested registration fields, ticket types and workflows. Templates are data, not code, so adding one needs no release (Proposed).

## Event types

| Dimension | Values |
|---|---|
| Price | Free, paid, mixed |
| Visibility | Public, private |
| Entry to registration | Open, invitation-only, approval-based |
| Schedule | Single, multi-day, recurring |
| Format | Physical, virtual, hybrid |

These are independent, so they should be stored as separate attributes rather than one "event type" list. An event can be paid, private, approval-based, multi-day and hybrid at once.

## Event creation

Quick Event and Advanced Event are two interfaces to one engine. A Quick Event can be opened in Advanced mode at any time without conversion. Steps are in [ORGANIZER_WORKSPACE](../05-functional-modules/ORGANIZER_WORKSPACE.md#m03-event-studio).

## Outside current scope

- AI assistance.
- Holding or paying out customer funds as an intermediary, unless legal advice and D-201 allow it.
- Offline admission, until separately designed, risk-assessed and approved.
- Native iOS or Android applications. The scanner is a Progressive Web App.
- Video streaming. Virtual events link to an external service (Proposed).
