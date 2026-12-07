# 0009: Web UI following the "Ra Sân" template

Status: Accepted
Date: 2026-11-14. User request on the same day: "wipe the old UI, use this new UI (web only), for unbuilt features when clicking a button just say coming soon".

## Context

The current web follows `DESIGN.md` (brief F-017): blue-gray background, one court-green color, one font family.

On 2026-11-14, the user provided a static UI template for the web. The template is at `docs/en/design/2026/11/2026-11-14-web-ui-v3/` (`index.html`, `styles.css`, `app.js`, `data.js`). The template uses mock data and has no server.

The template differs from `DESIGN.md` in the following points:

- New color palette: court-chalk background, dark ink, ball green (`--lime`), clay (`--clay`).
- Second font family for numbers and headings: Big Shoulders Display, uppercase.
- New layout shell: ink-colored top bar with tabs, left column, right column, ticket-stub match cards.
- Many features not yet in MONSPORT: teams, team-vs-team matches, chat, violation reports, toggling sports, locking time slots.

## Options

1. **Keep `DESIGN.md` for web.** Goes against the user's request.
2. **Change `DESIGN.md` tokens to match the template.** `apps/mobile` also follows `DESIGN.md`, so the app would change too. The user said "web only".
3. **Web follows the template, app keeps `DESIGN.md`.** Web has its own theme file. `DESIGN.md` only controls `apps/mobile`, along with shared typography and wording rules.

## Decision

Choose option 3.

- `docs/en/design/2026/11/2026-11-14-web-ui-v3/` is the source of layout, colors, typography, and classes for `apps/web`. Agents do not edit the template files.
- `apps/web/src/app/theme.css` holds the web tokens, copied from `:root` of the template. `apps/web/src/app/tokens.css` is deleted.
- `DESIGN.md` keeps its tokens and controls `apps/mobile`. Its "Words" section still applies to the web.
- `scripts/design-tokens.mjs` writes to `apps/mobile/src/app/tokens.css`.
- The product name remains MONSPORT. The web uses the intake terms: "trận", "đơn vị", "sân", "host". The web does not use "kèo" and "cụm sân" from the template.
- Width-based layout does not follow the template and does not follow `DESIGN.md`. It follows `docs/en/design/2026/11/2026-11-14-web-responsive.md`, written by the agent. User, 2026-11-14: "Drop all old rules, use your own rules without depending on the template". Pages do not scroll horizontally from 360px and up.

"Coming soon" rules:

- A template button or link without a real feature yet: clicking it shows a "Coming soon" toast. The button does not navigate and does not call the API.
- A template block without real data yet: render the block with an empty state saying "Coming soon".
- The web never displays mock data from the template (person names, scores, metrics, distances, ratings).
- When a feature has a brief and is completed, that brief replaces "Coming soon" with the real feature.

## Consequences

- Web and app no longer share a color palette. A color change must be made in two places.
- Web has a second font family and uppercase labels. Those two "Don't" rules of `DESIGN.md` do not apply to the web.
- Web `verify-flow` flows must update selectors to match the new layout shell.
- Each "Coming soon" item is a feature awaiting intake and brief. The list is in brief F-033.
