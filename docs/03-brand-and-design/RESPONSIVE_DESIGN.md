# Responsive design standards

**Status:** Mobile-first requirement Approved (P001 §7). Detailed rules Proposed. Test widths and procedures are in [RESPONSIVE_TEST_MATRIX](../08-quality-assurance/RESPONSIVE_TEST_MATRIX.md).

## Principles

1. Design the 320px version first. Add space and detail as width allows.
2. Breakpoints follow content, not device names. Prefer fluid grids and container queries.
3. A mobile screen may reorder or disclose information in stages. It may not remove a capability without saying so.
4. Primary actions stay within thumb reach on phones.

## Layout

| Element | Narrow | Medium | Wide |
|---|---|---|---|
| Organizer navigation | Bottom bar with up to five destinations, plus a full menu | Icon rail | Sidebar that collapses to the rail |
| Attendee navigation | Bottom bar of five, no More | Tab row | Tab row |
| Scanner | One column, no menu; event, gate, session and connection always visible | Same | Same, centred |
| Module tabs | Scrollable strip with an overflow cue, or a select | Tabs | Tabs |
| Forms | One column, sticky step action | One or two columns | Two columns with a summary |
| Filters | Full-height drawer with the active count | Inline and drawer | Inline |
| Dialogs | Full-screen sheet or bottom drawer | Centred dialog | Centred dialog |
| Stat tiles | One or two per row | Two or three | Three to six |
| Charts | Fewer ticks, summary first | Full | Full |
| Event Studio preview | Separate view with a toggle | Toggle | Side by side |

The organizer workspace has 20 modules, too many for a phone bar. Proposed mobile bar: Dashboard, Events, Scan, Tickets, More.

## Behaviour

- Use dynamic viewport units for full-height screens, and respect safe-area insets.
- On-screen keyboards must not cover the focused field or the submit button.
- Rotating the device keeps form input and scroll context. The scanner works in both orientations.
- No action depends on hover.
- Images use responsive sources, fixed aspect ratios and lazy loading below the fold.
- Use the correct input type and autocomplete attributes for phone, email, numbers and one-time codes.

## Performance on mobile networks

Split code by route and experience, so that a ticket buyer does not download the organizer workspace. Proposed budget for the public event page and checkout: 150 KB of compressed JavaScript at most on first load. Confirm it in Phase 02.

## Acceptance criteria

A screen passes when all of these hold, in light and dark modes:

- **RSP-1** No page-level horizontal scrolling at any width from 320px to 1920px.
- **RSP-2** No clipped, overlapping or unreachable content.
- **RSP-3** The main task can be finished with touch alone at 320px.
- **RSP-4** The main task can be finished with a keyboard alone at 1280px.
- **RSP-5** Content reflows at 400% zoom on a 1280px viewport.
- **RSP-6** Text can be enlarged to 200% without loss.
- **RSP-7** Touch targets meet the token minimum, or a recorded exception applies.
- **RSP-8** Registers use an intended narrow layout, not a shrunken table.
- **RSP-9** Landscape phones can reach every action.
- **RSP-10** Long names, large currency values and translated text 40% longer do not break the layout.
