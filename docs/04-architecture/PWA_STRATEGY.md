# Progressive web app strategy

**Status:** Proposed. Phase 01 added only the manifest and icons. There is no service worker.

## Two apps

| App | Installable | Service worker | From |
|---|---|---|---|
| Web app | Manifest and icons now; opens in a normal browser tab | None planned before a clear need | P01 |
| Scanner | Yes, full screen | Yes, limited to the scanner's own address | P10 |

The scanner is the app people will install. Keeping its service worker separate means a fault in it cannot affect ticket buyers.

## What exists now

- [manifest.webmanifest](../../apps/web/public/manifest.webmanifest) with name, colours and icons made from the approved symbol. `display` is `browser`, so phones do not promote installation of an unfinished product.
- Icons at 180, 192 and 512 px, with the mark inside the area that every phone keeps.

## Rules for the service worker

1. It may store only the app's own files: code, styles, fonts and icons.
2. It never stores API answers, attendee records, tickets, sign-in details or payment information. The API already marks every answer `no-store`.
3. It is never active in local development, where an old copy hides new code.
4. An update waits until the scanner is idle. It never reloads during a scan.
5. A remote off switch exists before release: the server can make every installed copy remove its service worker.
6. Offline admission is not approved (D-012). Without a connection, the scanner says so and admits nobody by itself.

## Camera

- Needs HTTPS, and permission requested only after the agent presses a button that explains why.
- The web app's response headers block the camera. Only the scanner's address will allow it.
- If permission is refused, manual code entry remains available.
- Frames are read on the device. They are never stored or sent.

## To prove in Phase 10

iPhone browsers need a bundled QR reader; see [TECHNOLOGY_STACK](TECHNOLOGY_STACK.md#evaluate-in-later-phases). Also test: installed iOS apps losing camera permission, storage being cleared after weeks without use, and updates during a live event.
