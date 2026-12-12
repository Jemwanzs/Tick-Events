# Public marketplace and event pages (X01)

**Status:** Outline. Details Proposed. Phase 07; ticket selection and checkout are added in P08 and P09.

## Parts

| Part | Purpose |
|---|---|
| Marketing site | Explains Tick'Events and lets organizers sign up |
| Discovery | Search, categories, location, date and price filters |
| Event page | Banner, details, tickets, organizer, policies, share |
| Registration and checkout | Forms, order, payment, confirmation |
| Organizer page | Public profile and upcoming events |

## Links and QR codes

- Each published event has a stable address. Changing the title does not break it; old addresses redirect.
- The registration QR code contains only that public address. It can be printed and shared freely.
- It must look different from an admission QR code and carry a caption such as "Scan to register".
- If someone scans it at a gate, the scanner says it is a registration code, not a ticket.
- Download as SVG and PNG, in sizes suitable for print.
- A cancelled or ended event keeps its page and shows its state, because printed codes stay in circulation.

## Visibility

| Event | In listings | Direct link | Search engines |
|---|---|---|---|
| Public, published | Yes | Yes | Yes |
| Private | No | With an unguessable link or access code | No |
| Draft, pending or suspended | No | No, except preview for the team | No |
| Cancelled or postponed | No | Yes, with clear notice | Yes |

A private event's existence is never revealed in search, suggestions, counts, sitemaps or share previews. Whether private events need a code in addition to the link is open (D-228).

## Search engine and sharing support

See [SYSTEM_ARCHITECTURE](../04-architecture/SYSTEM_ARCHITECTURE.md#public-pages-and-search-engines) and D-120.

## Trust and abuse

- Organizer-written text is cleaned before display. Links are marked as external.
- Visitors can report an event. The report goes to the console.
- Fake events are a serious risk for a marketplace. Verification needed before selling paid tickets is part of D-201.
- Search and checkout endpoints are rate limited.

## Acceptance criteria

- A private event is absent from the listing, search, sitemap and public API.
- Shared links show the right title, image and date in common messaging apps.
- A visitor can find an event and reach registration at 320px without an account.
- Event times show the event's timezone.
- Organizer colours never reduce text contrast below the minimum.
