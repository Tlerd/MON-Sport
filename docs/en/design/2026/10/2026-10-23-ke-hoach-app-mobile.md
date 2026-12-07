# Mobile app plan (`apps/mobile`)

Status (03/12/2026): ADR 0006 was Accepted on 23/10/2026. Steps 1 through 7 are done (briefs F-019 through F-027). After that, the app received V2 features: W1 (F-035), W4 (F-039), W2 (F-040), and W3 (F-041). The app does not have W5 (reputation score, F-032) yet, and has no brief yet. The web UI is in [web-responsive.md](../11/2026-11-14-web-responsive.md) and `docs/en/design/2026/11/2026-11-14-web-ui-v3/`.

The mobile app is a standalone PWA for phones, from 360px to 430px wide. The decision is in [ADR 0006](../../../adr/2026/10/2026-10-23-0006-app-mobile-pwa.md) (Accepted). Every screen follows [DESIGN.md](../../../../../DESIGN.md). Sport icons are in `apps/mobile/src/components/SportIcon.tsx`.

## Facebook-like interaction pattern

- **Top bar hides on scroll down.** The top bar has only a logo on the left and 3 buttons on the right: create, search, and notifications. When you scroll up, the bar appears again.
- **Floating tab bar.** The tab bar is pill-shaped, rounded, floats 12px from the bottom, and has a translucent white background. This bar also hides on scroll down.
- **Context bar stays visible.** For example: date chips. When the top bar hides, the context bar sticks to the top edge of the screen.
- **Action bar does not hide.** For example: "Court 1 · 20:00–21:00 · 240k · Send request". This bar stays visible once the user selects a time.
- **Forms open as a bottom sheet.** Forms do not sit in the middle of a long page.
- **Lobby is a feed.** Each match is a card like a post. The card shows the host, sport icon, time, court, slot count, price per slot, a "Confirmed" or "Unconfirmed" label (UC-7), and a "Join match" button. Full matches also show "Full" next to the label.

## Tabs by role

| Role | Tabs |
|---|---|
| User (including not logged in) | Book court · Lobby · My schedule · Notifications · Me |
| Venue owner | Requests (count) · Court schedule · Revenue · Notifications · Me |
| Admin | Not on the app. The app shows "Use the web app to administer" |

## Main screens

| Screen | Content |
|---|---|
| Book court | Sport chips with icons (All, Badminton, Football). Venue list, with 1 three-line card per venue: name, sport icons and court count, price range and opening hours. Shows the full UC-2 notice: "App newly launched. Please call the venue owner and review the details carefully before booking." |
| Venue | Date chips pinned at the top. Each court has a horizontally scrollable row of time slots. Tapping a slot shows the action bar. When an available time slot is selected, the action bar has a "Call venue owner" button next to "Send request" (UC-2). This button is also in the ⋯ menu. This screen shows the full UC-2 notice: "App newly launched. Please call the venue owner and review the details carefully before booking." |
| Send request | Confirmation sheet with court, time, price, and the deadline for the venue owner to confirm. Tapping "Send request" makes the app show "Request sent" |
| Lobby | Match feed, filter sports with icon chips, pick date with chips. Updates live via SSE |
| My schedule | Sub-tabs: Upcoming · Joined matches · History. Cards have a status badge |
| Requests (venue owner) | Request card shows remaining deadline, Confirm button, and Reject button directly on the card |
| Court schedule (venue owner) | Date chips, horizontally scrollable court × time grid. Tapping an empty slot opens a sheet to enter a phone booking |

## Build order

Steps 1 through 7 are done.

1. **Approve ADR 0006 and update the intake.**
2. **Create `packages/client`.** Move the API client, Web Push, and formatting helpers from `apps/web` into this package. Add import rules to `.dependency-cruiser.cjs`.
3. **App shell.** Includes:
   - Vite, React, router.
   - PWA manifest scoped to `/app/`. The app has no separate service worker (`apps/mobile/public` only has the manifest and icons). Web Push uses the web app's `/sw.js` (`packages/client/src/push.ts`).
   - `TopBar`, `TabBar`, `useHideOnScroll` with tests for every row of the scroll table in `DESIGN.md`.
   - `Sheet`.
4. **Login and Book court:** venue list, Venue screen, Send request sheet.
5. **My schedule and Lobby.**
6. **Venue owner screens:** Requests, Court schedule, entering phone bookings.
7. **Deploy.** Build `apps/mobile` and serve it at `/app/`. Add `--app mobile` to `verify-flow`.

Each step is a brief, per `AGENTS.md`.
