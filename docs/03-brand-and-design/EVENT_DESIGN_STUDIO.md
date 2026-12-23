# Event Design Studio: design patterns

**Status:** Proposed, except D-128, which is approved. Prepared in P02-M12 for P003 §23. Nothing here is built: branding, templates and event pages come in P07, passes in P08, and free-form editing after the MVP. Sizes marked "to test" are starting points, not measured results. Development Prompt 008 (2026-12-24) asks for a full design editor in P07; the proposed [Phase 07 plan](../07-development/PHASE_07_PLAN.md) describes it, and D-256 would replace the choices-only model below with a structured design document that keeps event facts linked. Until the owner decides, D-128 stands.

This document covers how organizer designs look and behave. The module's scope is in [ORGANIZER_WORKSPACE](../05-functional-modules/ORGANIZER_WORKSPACE.md#m04-design-studio), and what organizers may change is in [BRAND_GUIDELINES](BRAND_GUIDELINES.md#organizer-branding).

## Two brands, kept apart

| | Tick'Events | Organizer |
|---|---|---|
| Who controls it | SyncScore | The tenant, for its own events |
| Where it shows | Navigation, workspace, console, scanner, checkout security area, sign-in | Event page, pass, event messages, posters and shared images |
| Colours | [Design tokens](DESIGN_TOKENS.md) | One accent colour, checked for contrast |
| Logo | `Logo` component, on dark surfaces only | The organizer's upload |
| Status colours (success, error, admit, deny) | Fixed | Never changed |

An event page belongs to the organizer, with a quiet "Powered by Tick'Events" line. The visitor must still be able to tell when they are paying through the platform, so checkout keeps the platform's own appearance.

## How a design is stored

A design is a set of choices, not a drawing (D-128, approved):

1. **Brand kit:** the tenant's logo, accent colour and font. An event starts with it and may override it.
2. **Template:** a layout with named places, such as cover, title, date and QR code. Tick'Events supplies and versions templates.
3. **Event facts:** title, date, venue and category, always read from the event record.

The same choices produce every surface below. Because facts are never typed into a design, changing the venue changes the page and the next export. Files already downloaded or printed cannot change, so the editor says so when a fact on them is edited.

Organizers never supply HTML, CSS or scripts. A new template version does not alter an event that is already published; the organizer chooses when to update.

## Surfaces

| Surface | Size | Must show | Phase |
|---|---|---|---|
| Cover image | 16:9, as in `EventCard`; at least 1600 × 900 | The picture only. Title and date are real text beside it | P07 |
| Page banner | The cover, cropped around a chosen focus point | As above | P07 |
| Link preview image | 1200 × 630 | Title, date, organizer | P07, needs a public address and D-120 |
| Social images | Square 1080 × 1080; story 1080 × 1920 | Title, date with time zone, venue or "Online", event address | After the MVP |
| Poster | A4 and A3 portrait, 3 mm bleed (to test with a printer) | Title, date, venue, registration QR, the address in text | After the MVP |
| Attendee pass on screen | One column from 320 px | [The pass on screen](../05-functional-modules/ATTENDEE_PORTAL.md#the-pass-on-screen) | P08 |
| Printed pass | CR80, 85.60 × 53.98 mm | The same, as far as it fits; QR code and name first | P08 |
| Ticket in an email | One column, 600 px at most | Event facts and a link to the pass | P08 |
| Badge | To be decided with the badge editor | Name, category | After the MVP |

Text that matters is never only inside a picture: pictures cannot be read aloud, translated, enlarged or corrected.

## Two kinds of QR code

They look alike and must never be confused.

| | Registration QR | Admission QR |
|---|---|---|
| Contains | The public event address | A secret credential for one ticket |
| Belongs on | Posters, banners, social images | That ticket's pass, and nowhere else |
| If shared | Good: that is its purpose | Someone else can be admitted first |

- The editor offers only the registration QR on posters and shared images. "Share that I'm going" images never contain an admission QR or a ticket number.
- A private event's registration QR carries its unguessable link, so the editor warns before it goes on public material (D-228).

**Both kinds:**

- Dark on white in every theme, with a clear margin of four modules. No logo in the middle, gradient, tint or rounded modules.
- The address is also printed as text beside a registration QR.
- The template fixes the position. A design cannot move, cover, recolour or shrink an admission QR.
- Starting sizes, to test in P07 and P08 on low-cost phones and in poor light: at least 25 mm wide on a printed pass, 240 px on a phone, and about one tenth of the scanning distance on a poster (30 cm for 3 m).

## Logos

- **Organizer logo:** PNG, JPEG or WebP. SVG is refused until cleaning it is proven safe ([file rules](../06-security-and-compliance/SECURITY_ARCHITECTURE.md#file-uploads)). It is fitted inside its place with its proportions kept, never cropped or stretched.
- The preview shows the logo on light and dark. If it disappears on one of them, the editor offers a plain backing.
- With no logo, the organizer's name is shown as text. Tick'Events' logo never stands in for it.
- **Sponsor logos:** an even row, sized to look equal, each with the sponsor's name as its text alternative. Tiers are labelled in words. They wait for partner management (P11), and never appear on the admission part of a pass.

## Colour

- The organizer picks one accent colour. The system derives its hover shade, the text on it, and a version for the other theme.
- Each result is checked against the same minimums as our own tokens: 4.5:1 for text, 3:1 for controls and large text, in both themes.
- When a colour fails, the editor shows the failing example, states the problem in words, and offers the nearest shade that passes. A failing colour cannot be published.
- The accent is for the page band, buttons and links on the event page. Errors, success, "Sold out" and admission results keep the platform's colours.
- Ticket categories use a colour with a label or icon, never colour alone.

## Type

- Organizers choose from a short approved list; uploading fonts is not offered, because licences cannot be checked. The list is undecided (D-236).
- Every font on it needs a licence that allows web and print use, the accented letters our languages need, readable small sizes, and files served from our own site.
- One font per design, for headings. Body text stays in Outfit, so a page loads at most one extra font.
- Long titles wrap and then step down in size to a fixed minimum. They are never cut off.

## Using the studio

| Step | What happens | Existing parts to reuse |
|---|---|---|
| Choose a template | Pictures of templates filled with this event's own facts | `FeatureGrid` layout, `FilterBar` |
| Edit | A form of choices beside a live preview; on phones, form and preview are tabs | `EditForm`, `Tabs`, `SelectField`, `Drawer` |
| Preview | Phone and desktop, light and dark, page and pass, and a long-title example | `Tabs` |
| Publish | The backend checks contrast, required facts and images again | `ConfirmDialog`, `InlineAlert` |
| Export | A background job makes the file; the page shows progress and then a link | `ProgressBar`, `showToast` |

- Work is saved as in [event editing](../05-functional-modules/ORGANIZER_WORKSPACE.md): the state shown is the real one.
- Everything can be done with form fields and a keyboard. Dragging, when it comes, is an extra ([ACCESSIBILITY](ACCESSIBILITY.md)).
- Each uploaded picture asks for a text alternative, or a clear "decorative" choice.
- Undo returns to the last saved or published version.

## Technical direction

- **Rendering, if D-256 and D-266 are approved:** one Rust renderer for editor, preview and export, compiled to WebAssembly for the browser, measured in a spike in P07-M1. The two points below describe the current approved direction.
- **No canvas or editing library now.** Templates are ordinary components, so the preview is the real page. Evaluate a library only for the free-form editor, under the [dependency policy](../07-development/DEPENDENCY_POLICY.md), and load it only there.
- **Exports are made by the server's background worker**, so everyone gets the same file and a phone does no heavy work. The tool for PDF and PNG is not chosen; evaluate it in P08 with passes.
- **Isolation:** brand kits, uploads, designs and exports are tenant data with `tenant_id`, isolated in the database and covered by cross-tenant tests ([MULTI_TENANCY](../04-architecture/MULTI_TENANCY.md)). Templates from Tick'Events are shared and read-only.
- **Privacy:** an exported pass holds personal data and a credential. It is never at a public or guessable address, and is not cached by the service worker ([PWA_STRATEGY](../04-architecture/PWA_STRATEGY.md)).
- **Storage:** the provider for uploads is not chosen (DEP-014), and the studio cannot start without it.

## Still needed

| Item | Where | Needed by |
|---|---|---|
| Approved organizer fonts | D-236 | P07 |
| When "Powered by Tick'Events" may be removed | [BRAND_GUIDELINES](BRAND_GUIDELINES.md#organizer-branding), Proposed | P12 |
| Licensed default pictures | GAP-003 | P07 |
| Default pass artwork | GAP-001 | P08 |
| File storage | DEP-014 in the [dependency register](../10-project-governance/DEPENDENCY_REGISTER.md) | P05, with the first upload |

## Checks for the phases that build it

- A design cannot publish with contrast below the minimum, in either theme, even when the request skips the editor.
- No choice, template or upload can hide, move or shrink an admission QR below the tested size.
- A poster or shared image never contains an admission credential.
- One tenant cannot read, use or guess another tenant's design, logo or export.
- Every editing step works by keyboard and at 320 px.
- A printed pass and poster scan on a low-cost phone in poor light.
