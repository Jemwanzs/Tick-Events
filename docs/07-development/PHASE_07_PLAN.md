# Phase 07 plan: Event Design Studio, automated branding, promotional assets and templates

**Status:** Proposed 2026-12-24; not approved, not started. Requested by Development Prompt 008 (P008, [full text](../10-project-governance/prompts/P008.md)). It starts when the Phase 06 report is approved, as P008 §2 and §83 require, and P06-M8 checks this plan against what Phases 04 to 06 really delivered. Every section of P008 is mapped in the [prompt register](../10-project-governance/PROMPT_REGISTER.md#p008-section-map). Decisions D-256 to D-269 are open with it, together with D-120, D-236, D-237 and D-244.

## Where the earlier phases stand (P008 §2)

Checked against the repository on 2026-12-24, not against the documents alone.

| Prompt | Phase | State |
|---|---|---|
| P001 to P003 | P00 to P02 | Approved. Manual checks of P02 still open: screen reader, real phones, real Safari (GAP-032) |
| P004 | P03 | All milestones built and merged (#20 to #42). Isolation review approved (D-034). Report awaiting approval (#43) |
| P005 | P04 | Plan approved (D-032); not started. No console, approvals engine, entitlements or market settings yet |
| P006 | P05 | Plan proposed; not started. No organizer branding, storage or attendee identities yet |
| P006A | Checkpoint | Done. The API and database run in a private `staging` copy (D-177); `production` holds the web app only (GAP-050) |
| P007 | P06 | Plan proposed; not started. No event record, Event Book, public page or registration QR yet |

Of the foundations P008 §2 lists, only tenant isolation and the frontend, backend and database chain exist today. Organizer branding, event branding, publication, public addresses, the registration QR, event permissions and commercial entitlements all come from P04 to P06. This plan therefore names what each milestone needs and from where, and cannot start before them.

## Objective

Organizers make professional promotional artwork for their events on their own: they pick a template, the event's facts fill it, they adjust it, and they save, approve, export, share and publish it, on a phone as well as a computer (P008 §3). Every design reads the event and organizer from the records that own them, and nothing a design does changes an event.

## Scope

**In:** the Design Studio in the workspace and in Event 360; dashboard; template gallery with categories, styles and formats; an original starter library; the design editor with text, images, shapes, gradients, backgrounds, layers, undo, autosave and versions; event data binding with linked and custom fields and change detection; Quick Design and automatic drafts; brand kits and the media library; the registration QR in designs; speaker and sponsor foundations; posters, banners, social images, invitations, speaker, sponsor, countdown and status designs; multi-format generation and resizing; multi-page documents within limits; approval, publication to the event page and rollback; exports to PNG, JPEG, PDF and safe SVG in the background; download history; share links; organizer templates; template management in the console; entitlements, usage and attribution; settings; discovery listings and search (D-257); tests and documents.

**Out** (P008 §80): AI generation of any kind (an interface only, §61), video and animation, posting to social accounts, a template marketplace, personalized tickets and admission QR codes (P08), payments, sponsor contracts and billing, certificates.

| Item | Belongs to | Why |
|---|---|---|
| Ticket and attendee pass designs | P08 | They carry admission credentials, which only the ticket service may place (P008 §32, P009 §54) |
| Sending designs to attendees | P11 | Promotional messages need their own consent (P008 §53) |
| Professional press output: CMYK, PDF/X | Not planned | Exports are sRGB, and the report says so (P008 §50, D-267) |
| Uploaded SVG files | Until a sanitizer is proven | Refused today by the [file rules](../06-security-and-compliance/SECURITY_ARCHITECTURE.md#file-uploads) (D-269) |

## What it needs first

| Needed | From | Without it |
|---|---|---|
| Event record, lifecycle, publication, public page, registration QR, event roles | P06 (D-244) | Nothing to bind to, publish on or point a QR at |
| Organizer branding and workspace preferences | P05 | No default brand kit |
| Object storage | D-237, DEP-014 | No uploads, exports or published artwork. Development may use a local folder, labelled as such |
| Approvals engine, entitlements, console, market settings | P04-M2, M4, M5 | No approval, limits or template administration |
| Background worker | P03 (exists) | – |
| Fonts and rendering libraries | D-259, D-266, dependency policy | No exports |
| Original template artwork | GAP-053, D-258 | A small library only |

## Design rules

1. **One record for each fact.** A design holds references to event and organizer fields, never copies, except in an immutable version or an export snapshot (P008 §9).
2. **One renderer.** Editing, preview and export draw the same document with the same code, so the file matches the screen (P008 §20, D-266).
3. **Drafts are free, everything public is approved.** Saving, generating and downloading never publish. Publishing follows approval when it is switched on (P008 §46, §47).
4. **Versions do not change.** Approved and published versions are snapshots. Restoring makes a new draft (P008 §45).
5. **The backend checks every document.** A design arrives as data, is validated against its schema and limits, and holds no HTML, script or outside address (P008 §19, §69).
6. **Only the registration QR appears in promotional work.** An admission credential never enters a design, template, export or share link (D-008, P008 §32, §33).
7. **No new infrastructure without approval.** The PostgreSQL queue runs exports (D-112); storage waits for D-237.

## The design document (D-256, P008 §19)

A design is a versioned JSON document, stored in PostgreSQL and validated by the backend against a schema with its own version number.

| Part | Holds |
|---|---|
| Header | Design id, workspace, event (optional), design type, template version it came from, schema version, document version |
| Canvas | Width and height in pixels or millimetres with a resolution, orientation, bleed and safe area |
| Pages | One or more, within the page limit; each with a background and an ordered list of elements |
| Elements | Text, image, rectangle, ellipse, line, shape, icon, QR code and group. Each has an id, position, size, rotation, opacity, lock and its own typed properties |
| Bindings | For a text, image or QR element: linked to a named field such as `event.name` or `organizer.logo`, or custom with its own value. A custom value on a factual field is marked as such |
| References | Media assets, fonts and brand kit, by id |

This keeps the rule of D-128 that facts come from the event record, and adds what P008 asks for: elements an organizer can place and change. The schema allows no HTML, CSS, script, outside address or embedded file. A migration function upgrades each older schema version, and a test runs every stored version through it.

### Event fields (P008 §9)

Stable typed names: name, short description, category, format, start and end date and time, time zone, venue name, address, city, country, organizer name and logo, event logo, event colours, public address, registration QR, registration deadline, public contacts, website, public speakers, approved sponsors. Public ticket prices join in P08. Each is read from its owner at the moment of drawing, through one function that also decides what is public: a private event's registration QR carries its access link and needs a warning before it can be used (D-228, D-247).

### Linked and custom (P008 §10)

Each bound element shows whether it is linked or custom, with "Customize for this design", "Restore event value" and "Refresh event information". Custom text never changes the event; changing the date or venue leads to Event Studio. A design that publishes a factual field different from the event (a date, a venue) is stopped by the backend until the person confirms it with a reason, which is recorded.

### Change detection (P008 §11)

When an event field changes, a job finds the designs that use it. Linked elements in drafts follow at once. For an approved or published design, the job creates a new draft version from it, marks the published version as needing review, and tells the people with `designs.publish`. The old version and its exports stay as they were. Postponing, cancelling and completing mark designs that promote registration or a countdown as outdated, and a share link or event page never shows them as current.

## Rendering (D-266, P008 §20)

Recommended, to be confirmed by an ADR and a measured spike in P07-M1:

| Part | How |
|---|---|
| Drawing | One Rust module turns a document into SVG. It is the only code that draws a design |
| In the browser | The same module compiled to WebAssembly, loaded only by the editor. React draws the selection handles, guides and panels around its output |
| Exports | The worker runs the same module, then `resvg` for PNG and JPEG and `svg2pdf` for PDF. SVG export is that module's own output, which contains nothing unsafe |
| Fonts | The same font files in both places, served from our own site (D-259) |

Options considered: a TypeScript renderer plus a Rust renderer kept equal by shared test pictures (two engines, which P008 §20 warns against); drawing exports in the browser (P008 §49 rules out screenshots, and phones are slow). WebAssembly is new build tooling, though not a new language, so it needs the owner's approval with the libraries. The spike measures the editor's download size, drawing speed on a low-cost phone, and text that matches between browser and export.

Text fitting (P008 §23) is part of the same module: wrap, shrink to a minimum, grow the box, limit lines, and report overflow. Critical fields are never hidden: a design whose required field does not fit cannot be approved or exported until it is fixed.

## Templates (P008 §12 to §16, §55 to §57)

- **Catalogue:** template families in the console, each with versions. A version names its design type, formats, styles, event categories (from D-245), language, free or premium, colours and an image of itself. Nothing of the catalogue is written into frontend code.
- **Starter library (D-258):** original templates made from type, shapes, gradients, the event's own facts and the organizer's images, with no stock photos and no copies of other platforms' work. The target is the 50 of P008 §15; the report counts only those built, reviewed and tested, and names the gap (GAP-053).
- **Formats:** the presets of P008 §16 as console data, with custom sizes in pixels, millimetres, centimetres or inches inside the limits of D-268.
- **Versions:** a new version is offered to new designs; existing designs keep the version they came from until the organizer adopts the new one. Disabling a template stops new use and keeps existing designs. Nothing cascades from a template into a design.
- **Organizer templates:** "Save as template" keeps bindings and approved brand assets, and removes custom factual values, private references and anything personal. They stay inside the workspace.
- **Gallery:** filters of P008 §12, search, favourites, similar templates, and popularity counted from real use. Pages of 24, loaded as needed.

## Editor (P008 §18, §21, §22, §24 to §26, §42 to §44)

- **Desktop:** a top bar (name, undo, redo, save state, resize, preview, download, publish), a left panel (templates, text, images, elements, backgrounds, brand kit, event fields, QR codes, uploads), the canvas with zoom, handles, guides, safe areas and pages, and a right panel (properties, type, colour, position, size, rotation, opacity, layers).
- **Phones:** the canvas fills the screen; a compact bar opens bottom sheets for each panel. Every action that needs a drag also has buttons and fields (P008 §71, WCAG 2.2 target size and dragging criteria).
- **Actions:** those of P008 §21, with keyboard shortcuts on computers. Positions are stored in canvas units, so they do not move between screens.
- **Type:** the properties of P008 §22, with the fonts of D-259 and fallbacks for other scripts, including right-to-left.
- **Colour:** solid, HEX, RGB, opacity, linear and radial gradients, brand, saved and recent colours, with a contrast warning for text. Design colours are independent of the app's theme: switching the app to dark changes nothing in the artwork.
- **Images:** crop, fit, fill, flip, rotate, opacity, rounded corners and masks, stored as instructions on the original, which is kept.
- **History:** undo and redo in the page, bounded at 100 steps, one step per drag. Autosave sends changes after a pause; versions are made on purpose (save as version, submit, approve, publish), not on every save.
- **Saving:** save states of P008 §43; every save names the document version it started from, and a conflict shows both rather than overwriting (as P06 autosave does). Leaving with unsaved changes asks first.

## Automation (P008 §7, §8, §40, §41)

- **Quick Design:** event, design type, style and format, then up to six suggestions ranked by rules in the console (category, format, branding, visibility, whether registration is open). No paid AI.
- **Automatic drafts (D-260):** a workspace setting, on by default for drafts only. When an event first has a name, dates and a venue or online format, one job per event and design type makes the default package: poster, cover banner, square post and story; the registration QR poster when the event is published. A design type is generated once per event, so saving the event again makes nothing new. Nothing is published or sent.
- **Multi-format:** one design becomes a set of formats by its elements' anchors and the template's rules for each format, never by stretching. Each result is its own editable design, and formats that lose required content are marked for review.
- **Resize:** makes a copy by default, keeping the original.

## Branding and media (P008 §27 to §31, §34 to §36)

- **Brand kits:** the fields of P008 §27, several where the plan allows, one default. Precedence: design, event, chosen kit, organizer default, template (P008 §28). Changing a kit never changes the workspace's own identity, and changing a centrally managed kit needs `brandkits.manage`.
- **Media library:** the categories and actions of P008 §29. Files go to object storage; PostgreSQL keeps the name, type, size, dimensions, uploader, licence fields of P008 §31 and where it is used. An asset in use cannot be deleted, only archived. Unused files are cleaned up by a job.
- **Upload checks:** type from the content, size and dimension limits, decoding in the worker with memory limits, re-encoding of images, no SVG (D-269). The uploader confirms the right to use the file; staff can restrict an asset that breaks policy.
- **Speakers (D-263):** one speaker record per workspace, used by P06's agenda and by designs, with title, organization, short biography, photo, role and session. Only those marked public and approved appear in public work.
- **Sponsors (D-263):** event sponsor records with name, logo, tier, order, visibility, usage notes and approval, which P11's partner module takes over. The layout control of P008 §36 keeps proportions, equal visual weight and tiers, and warns when a section is crowded.

## The registration QR in designs (P008 §32, §33)

The QR element always comes from the event's registration QR service (P06). Colours, size and border may change only within limits that keep it readable: dark on light, a four-module margin, a minimum size for the format. Every export is decoded in the worker before it is offered, and a QR that does not decode to the event's address fails the export. Unpublished events show the QR in previews only, marked as not yet working. Private events warn before the access link goes onto public work. No credential, meeting link or attendee data can be placed in a design.

## Approval and publication (D-261, P008 §46 to §48)

- **States:** draft, pending approval, returned, approved, published, superseded, archived. Exports have their own states: queued, processing, completed, failed, expired.
- **Approval:** a workspace setting, off by default. It uses the approvals engine of P04-M2; whoever holds `designs.approve` for the event decides, never the submitter. It covers one version, and changing it after approval needs a new decision.
- **Publication:** the targets of P008 §48. Publishing sets the event's own artwork reference (the banner of P06) to the export of that version, so there is one banner field, kept by the event. Each change is kept, so the previous artwork can be restored. Publishing checks event state and visibility, approval, permission, entitlements and the asset's usage rights.

## Export and sharing (P008 §49 to §54)

- **Formats:** PNG, JPEG, PDF and SVG; selected or all pages; transparent background where the format allows; standard, high and print resolution (300 pixels per inch at the physical size), within D-268.
- **Jobs:** each export is a job in the PostgreSQL queue with the fields of P008 §51, made once per version and setting, retried on failure, cancellable while waiting, with limits on running exports per workspace. Files are private and reached through short-lived links after a permission check. They expire after the retention setting; the design itself never does.
- **Names:** `TickEvents_<Event>_<DesignType>_v<NN>.<ext>`, with the event name reduced to safe letters.
- **History:** the register of P008 §52, with re-export.
- **Sharing:** download, copy the public event address, copy a share link, the device's own share sheet, a WhatsApp link to the event address. No posting to social accounts is claimed. Share links (D-265) carry a random token, can expire and be revoked, show only the approved rendered file, and never the document, storage paths, notes or anything personal.

## Settings (P008 §64)

In the workspace's settings, under Design Studio: the general, automation, governance, export and branding choices of P008 §64, typed and checked by the backend. Platform rules (attribution, security, limits) always win.

## Entitlements, usage and attribution (P008 §58 to §60, D-262, D-264)

- Each limit of P008 §58 is a key in the entitlement service of P04-M5, checked by the backend on every action. Screens show the limit and the reason; no plan names are in the frontend.
- Usage events (P008 §60) are recorded once per real result, keyed so that a retried request counts once. A failed export uses no export quota.
- "Powered by Tick'Events" appears on exports and published artwork, placed by the template, unless the workspace holds the white-label entitlement. The backend adds it when drawing the export, so removing it in the browser changes nothing. When white-label may be bought is P12.

## Platform console (P008 §56)

A Design Studio area in the console: catalogue with versions and approval before publishing a template, categories, design types, formats, styles, fonts, graphics, entitlements, market limits, usage and the state of storage and exports. It uses the console's permissions and approvals from P04.

## Permissions (P008 §63)

Adapted to our naming, as for events:

| P008 | Here |
|---|---|
| `designs.dashboard.read`, `designs.read`, `designs.versions.read`, `designs.usage.read` | `designs.read` |
| `designs.create`, `designs.edit`, `designs.duplicate`, `designs.archive`, `designs.delete_draft`, `designs.versions.restore` | `designs.edit` |
| `designs.export`, `designs.share`, `designs.submit` | Same names |
| `designs.approve`, `designs.publish` | Same names |
| `designs.templates.read`, `designs.templates.create`, `designs.templates.manage` | `designs.templates.manage`; reading follows `designs.read` |
| `designs.brand_kits.manage` | `brandkits.manage` |
| `designs.media.upload`, `designs.media.manage` | `media.upload`, `media.manage` |

Event-level grants of P06 apply: a person granted one event works on that event's designs only. Attendees never hold any of these.

## Data

P008 §65 lists possible tables and asks to adapt them.

| P008 | Here | Isolation |
|---|---|---|
| `design_documents`, `design_versions` | `designs` (current draft document, document version for conflicts), `design_versions` (immutable snapshots with approval and publication state) | `tenant_id`, forced policies |
| `design_templates`, `design_template_versions` | `template_families`, `template_versions` for the platform; organizer templates are `designs` marked as templates | Platform; `tenant_id` |
| `design_template_categories`, `design_visual_styles`, `design_format_presets` | Event categories (D-245) plus `design_styles` and `design_formats` | Platform |
| `design_brand_kits`, `design_brand_kit_assets` | `brand_kits`; its assets are references to `media_assets` | `tenant_id` |
| `media_assets`, `media_asset_versions` | `media_assets`, `media_files` (the original and each replacement) | `tenant_id` |
| `design_asset_references` | `design_asset_uses`, written on save | `tenant_id` |
| `design_publications` | `event_artwork`: each published version per target, for rollback; the event keeps its single reference | `tenant_id` |
| `design_share_links` | `design_share_links`, holding a hash of the token | `tenant_id` |
| `design_export_jobs`, `design_export_artifacts`, `design_generation_jobs` | The `jobs` queue, plus `design_exports` for the file and its state | `tenant_id` |
| `design_usage_events` | `design_usage`, unique on its idempotency key | `tenant_id` |
| `design_favorites` | `template_favorites` | `tenant_id` and person |
| `event_speaker_profiles`, `event_sponsor_branding` | `speakers` (workspace, shared with the agenda), `event_sponsors` | `tenant_id` |

Every tenant table joins TEN-1 and gets the cross-tenant tests of TEN-2. Event links include `tenant_id` in the foreign key (TEN-5). Completing an event deletes no design (P008 §68), and no design holds attendee data.

## API (P008 §66)

Under `/api/v1/workspaces/{workspaceId}/`: dashboard, designs, versions, templates and favourites, quick design, brand kits, media, event fields for one design, validation, approval, publication, exports, share links, usage and settings; under the console's own prefix: template management. The public answer for a share link is separate and returns only the file. Every endpoint has a permission, limits, pagination where it lists, a version number where it changes something, an audit record, and a test from another workspace.

## Milestones

P008 §72 in dependency order, with discovery added (D-257). Larger milestones may take more than one pull request.

| ID | Content | P008 | Done when |
|---|---|---|---|
| P07-M1 | Check of Phases 04 to 06; threat model for uploads, rendering and sharing; ADRs for the document, rendering and storage; rendering spike; licences of fonts and libraries | 07.1; §2, §20, §30, §31, §78 | The spike's figures are recorded and the owner has chosen the renderer |
| P07-M2 | Formats, styles and catalogue in the console; gallery; media library and uploads; brand kits; first templates | 07.2; §12 to §17, §27 to §31 | A malicious or oversized upload is refused; another workspace's assets are never listed, used or opened |
| P07-M3 | The document and its validation; the editor on computers and phones; text, images, shapes, colours, backgrounds, layers; undo; autosave and conflicts; versions | 07.3; §18, §19, §21 to §26, §43 to §45 | Every case of P008 §73 passes; an invalid or oversized document is refused by the backend |
| P07-M4 | Event fields and bindings; linked and custom; change detection; Quick Design; automatic drafts; registration QR; multi-format and resize | 07.4; §6 to §11, §32, §33, §40, §41 | Every case of P008 §74 passes against PostgreSQL |
| P07-M5 | Posters, banners, social, invitations, speakers, sponsors, countdowns, status designs; multi-page | 07.5; §34 to §39, §42 | Each type has templates that pass the text-fitting cases, including long names and other scripts |
| P07-M6 | Permissions; approval; publication and rollback; entitlements; usage; attribution; console template management | 07.6; §46 to §48, §56 to §60, §63 | Nobody publishes without the right and, when required, an approval by someone else |
| P07-M7 | Exports in the worker; download history; share links; print presets | 07.7; §49 to §54 | Every case of P008 §75 passes, including QR decoding from each format |
| P07-M8 | Discovery listings and search of public events | D-257; FR-MKT-001, FR-MKT-002 | Private, unlisted and unpublished events never appear in listings, search or sitemaps |
| P07-M9 | Security, rendering, performance and regression tests; screenshots; report; Phase 08 plan check | 07.8; §69, §70, §73 to §77, §82 | Findings closed or recorded; work stops for approval |

Each milestone brings its own screens, tested at 320, 768 and 1280px, in both themes and by keyboard.

## Acceptance criteria

- **P07-A1** An organizer makes, edits, saves, resumes and exports a design from a template on a phone and on a computer, by touch, mouse and keyboard.
- **P07-A2** A design is a document checked by the backend; an invalid, oversized or unsafe one is refused whatever the client sends.
- **P07-A3** Event and organizer facts fill designs from their records; custom values are marked; changing a design never changes the event.
- **P07-A4** A change to the event updates linked drafts, and marks approved and published designs for review without changing them or their files.
- **P07-A5** Automatic drafts are made once per event and design type, never published or sent, and never block saving the event.
- **P07-A6** Every exported registration QR decodes to the event's address; no admission credential can appear in any design, export or share link.
- **P07-A7** Exports have the stated dimensions and match the editor's drawing, compared by tests; the colour model and print limits are written down.
- **P07-A8** Approved and published versions never change; restoring makes a new draft; publishing changes the event's single artwork reference and can be rolled back.
- **P07-A9** Another workspace's designs, templates, kits, assets, exports and share links are never listed, used or opened, through any endpoint.
- **P07-A10** Entitlements and attribution are enforced by the backend; a retried request counts once; a failed export uses no quota.
- **P07-A11** Only original or licensed templates, fonts and graphics are shipped, each with its licence recorded; the report gives the true number of templates.
- **P07-A12** Discovery lists only published public events.
- **P07-A13** Every scenario of P008 §73 to §76 has an automated test, or a recorded reason why not.
- **P07-A14** Every check of Phases 01 to 06 still passes; first-load JavaScript for visitors stays within 150 KB, and the editor loads only where it is used.
- **P07-A15** The report covers P008 §82, parts A to O, and says plainly what waits for storage, libraries, templates and earlier phases.

## Risks

| Risk | Response |
|---|---|
| The editor is a large piece of work, hardest on phones (R-028) | Structured document first; milestones that each work alone; the phone layout designed with the editor, not after |
| Exports differ from the screen (R-029) | One renderer (D-266); picture comparisons in CI; fonts served from one place |
| A template or graphic copies someone else's work, or has no licence (R-030) | Original work only (D-258); licence recorded for every font and graphic; the mockups are inspiration, never copied |
| Storage, earlier phases or library approval come late | The milestones that need them are last in their group, and the report names what is blocked |
| A private event's details reach public artwork | One function decides public fields; warnings for access links; tests comparing private and missing events |
