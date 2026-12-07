---
style: ste80
lang: en
---

# Responsive rules for the MONSPORT web app

This document is the single source for how `apps/web` changes its layout by window width. The user delegated this decision to the agent on 14/11/2026 (`HUMAN_DECISIONS.md`, row 65).

This document replaces two old sources:

- The "Responsive Behavior" table in `DESIGN.md`, the part about web.
- The `@media` rules in the template `docs/en/design/2026/11/2026-11-14-web-ui-v3/styles.css`, including `min-width: 720px`.

The template remains the source for colors, typography, and card shapes (ADR 0009). The template is no longer the source for layout by width.

## Core idea

Each screen has one primary task. When the window narrows, the primary task stays in place, and secondary items move behind one tap.

The layout changes by content capacity, not by device name. The web app has no separate "mobile version". The same page, the same route, and the same features appear at every width.

## Five principles

1. **The page never scrolls horizontally.** At 360px and above, the `scrollWidth` of the page is not larger than the window. A wide block scrolls inside its own container.
2. **No feature disappears.** A hidden section must open with one tap: a drawer, a sheet, or an expandable row.
3. **The primary action is always within reach.** On a wide screen, it sits in the right column and does not scroll away. On a narrow screen, it sits on a sticky bottom bar.
4. **The fallback order is fixed.** First to step back: the right column. Next: the left column. Next: button labels. Main content steps back last.
5. **Fingers need space.** Below 720px, each touch target is at least 44px tall, and two touch targets have at least 8px between them.

## Four width tiers

| Tier | Width | Columns | Navigation |
|---|---|---|---|
| Wide | from 1320px | Three columns: left, center, right | Tabs with icon and label on the top bar |
| Medium | 980px to 1319px | Two columns. The right column moves below the main content, or hides when it only repeats content | Same as Wide |
| Narrow | 720px to 979px | One column. The left column and sidebar become a drawer | Tabs show icon only, with `title` and `aria` label |
| Compact | 360px to 719px | One column, 12px margin | Two-row top bar. See "Compact tier" |

Widths below 360px are not designed for. The page still must not scroll horizontally.

Test at four widths: 390px, 768px, 1024px, and 1440px.

## Compact tier

The top bar has two rows, both sticky at the top:

- Row one: drawer button, logo, bell, account. The user name truncates with an ellipsis, not hidden.
- Row two: five tabs, each with one icon and one short label, sharing the width equally. Venue owner and admin roles have no row two. They use the drawer.

Other parts:

- The search box moves to the top of the drawer.
- The "Create match" button shows icon only, and keeps its `aria` label.
- Page titles shrink: 38px becomes 28px. Large numbers on stat tiles: 40px becomes 30px.
- Stat tiles (`tiles`): two columns. Below 420px: one column.
- Dialogs become bottom sheets, full window width, up to 90% of window height.
- Popovers (notifications, account) span the full window width, directly below the top bar.
- Toasts sit centered, above the sticky bottom bar.

## Four layout patterns

### List and detail

Used for: Matchmaking.

- Wide and Medium: list on the left, detail on the right and sticky on scroll.
- Narrow: list is 300px, detail takes the rest.
- Compact: list only. Tapping a card opens the detail as a full-page sheet, with a "Back" button at the top and the primary action sticky at the bottom. The URL has `?tran=<id>`, so the browser back button closes the sheet.

### Time grid and summary

Used for: venue page, Court schedule.

- Wide and Medium: grid on the left, summary on the right and sticky on scroll.
- Narrow: summary sits below the grid.
- Compact: summary collapses into a sticky bottom bar with the total amount, "Call venue owner", and the submit button. Tapping the bar opens the full summary. The UC-2 message sits above the grid, not inside the bar.
- All tiers: the grid scrolls horizontally inside its container. The time column sticks on the left. The court name row sticks at the top of the container.

### Table

Used for: booking requests, courts and pricing, staff, admin metrics.

- Wide and Medium: table shows all columns.
- Narrow: the least important column moves into a sub-line of the first column.
- Compact: each row becomes a card. The first column is the card title. Each remaining column is a "label: value" line. Action buttons sit at the bottom of the card, sharing the width equally.
- A numbers-only table (weekly metrics) keeps its table form and scrolls horizontally inside its container, with the first column sticky on the left.

### Cards in a grid

Used for: venue list, match cards on the home page.

- The grid splits columns automatically by the minimum card width (`auto-fill`). Do not set a fixed column count.
- Compact: match cards keep the ticket stub on the left, narrowed to 84px. Secondary badges step back first, while time and name stay.

## Drawer

- Open with the button on the top bar. Close by: tapping the backdrop, pressing Escape, or selecting an item.
- When opened, focus moves to the first item. When closed, focus returns to the open button.
- Width is 284px, and no more than 86% of the window.

## Writing CSS

- Write styles for the Wide tier first. Each narrower tier goes in a `@media (max-width: ...)` block at the end of `styles.css`, in the order 1319px, 979px, 719px, 419px.
- Use `minmax(0, 1fr)` for columns with long text, so text does not push the column wider.
- Do not set `min-width` on `body`. Do not hide a feature with `display: none` when no other path reaches it.
- Respect `prefers-reduced-motion`: the drawer and sheets appear immediately, without animation.

## Done criteria

- `verify-flow` measures `scrollWidth <= innerWidth` at 390px, 768px, 1024px, and 1440px on every screen of brief F-033.
- At 390px, every `verify-flow` flow completes without horizontal scrolling.
- Every button in the Wide tier has a path to it in the Compact tier.
