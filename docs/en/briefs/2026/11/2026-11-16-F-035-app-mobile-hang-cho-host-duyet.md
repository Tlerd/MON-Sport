---
style: ste80
lang: en
---

# F-035: Queue and host approval on the mobile app

Status: accepted
Source: `docs/en/briefs/2026/11/2026-11-10-F-028-hang-cho-host-duyet-vao-tran.md` (web and API are done, BR-49 to BR-52, UC-15). `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md` (W1, "port to app"). User, 16/11/2026: "Start porting the mobile app for W1".

## Goal

On the `/app/` app, the host selects "Vào ngay" or "Host duyệt" when opening a match. The player requests to join and cancels the request. The host approves or rejects in the queue.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| API, schema, `packages/shared` | F-028 is done. The contract is sufficient | Unchanged |
| W2 to W5 on the app | Each feature has its own brief | Later briefs |
| Web | Done in F-028 and F-033 | Unchanged |
| Redesign the app to match the mobile mockup | User chose "Web: match mockup" for F-034 | When the user requests |

## Rules

1. Use `packages/client` and `packages/shared`. Text matches web: "Host duyệt", "Vào ngay", "Xin vào", "Hủy yêu cầu", "Hàng chờ (n)", "Duyệt", "Từ chối", "Đã gửi yêu cầu. Chờ host duyệt".
2. Call `api()` with `json:` when there is a body, so the `content-type` header is correct.
3. Touch targets are at least 44px high. The page does not scroll horizontally at 360px and 390px. Use `tokens.css` and existing components (`Sheet`, `Chip`, `StatusBadge`).
4. Lobby SSE is already available (`useLobbyStream`). The details sheet reloads when there is an event for the currently open match.

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Host opens the "Mở trận" sheet of a booking | Views the sheet, selects "Host duyệt", submits | The sheet has "Vào ngay" (pre-selected) and "Host duyệt". The app sends `POST /api/matches` with `joinMode: "APPROVAL"`. If not selected, it sends `joinMode: "INSTANT"` |
| AC-2 | The lobby has a `joinMode: "INSTANT"` match and an `"APPROVAL"` match | User opens the tab | The "Host duyệt" card has the "Host duyệt" label and the "Xin vào" button. The "Vào ngay" card keeps "Vào trận" |
| AC-3 | User taps "Xin vào" on a "Host duyệt" card | Taps | Sends `POST /api/matches/:id/join`. The card shows "Đã gửi yêu cầu. Chờ host duyệt" and "Hủy yêu cầu". `joinedCount` does not change |
| AC-4 | User has requested to join | Taps "Hủy yêu cầu" | Sends `POST /api/matches/:id/leave`. The card returns to "Xin vào" |
| AC-5 | `myRequest: "REJECTED"`. Another time `join` returns 409 "Host đã từ chối yêu cầu của bạn" | Opens the card. Taps "Xin vào" | The card shows "Host đã từ chối yêu cầu của bạn" and has no "Xin vào" button. The 409 error displays the exact text from the API |
| AC-6 | Host opens the details sheet of a "Host duyệt" match with 2 pending requests | Opens the sheet | Calls `GET /api/matches/:id/requests`. The sheet shows "Hàng chờ (2)" with name, phone number (`tel:` link), "Duyệt" and "Từ chối" buttons for each person |
| AC-7 | The queue has Lan | Host taps "Duyệt". Another time taps "Từ chối" | Sends `POST .../requests/:userId/approve` then `.../reject`. Lan leaves the queue. On successful approval, the player list and `joinedCount` update |
| AC-8 | Approve returns 409 "Trận đã đủ người". Another time 409 "Yêu cầu này đã hết hạn" | Host taps "Duyệt" | The sheet shows the exact text from the API and reloads the details and queue |
| AC-9 | The host's details sheet is open. The SSE stream sends a `match` event for that match | Event arrives | Details and queue reload once |
| AC-10 | Notifications `MATCH_JOIN_REQUESTED`, `MATCH_JOIN_APPROVED`, `MATCH_JOIN_REJECTED` | Opens the Notifications tab | Each card shows the title and body from `packages/shared`. Tapping the card opens the match or list like `MATCH_CANCELLED` |
| AC-11 | 360px and 390px screens | Opens the lobby, details sheet, and queue | The page does not scroll horizontally. Buttons are at least 44px high. `verify-flow` `mobile-lobby` checks this criterion at 390x812 and 360x800, at the steps "open Phòng chờ", "host sees Hàng chờ (1) in Chi tiết", and "host taps Duyệt". Unit tests only check `minHeight` 44px |
| AC-12 | `verify-flow` `mobile-lobby` flow (extended) | Run locally | Host opens a "Host duyệt" match, player requests to join, host approves, player sees the slot. Passes at 360px and 390px |

## Allowed paths

- `apps/mobile/src/features/lobby/**`
- `apps/mobile/src/features/my/**`
- `apps/mobile/src/features/notifications/**`
- `apps/mobile/src/components/**`
- `apps/mobile/src/app/mobile.css`
- `packages/client/src/lobby.ts` and its tests
- `.agents/skills/verify-flow/scripts/mobile-lobby.mjs` and `references/flows/mobile-lobby.md`
- `docs/en/briefs/2026/11/2026-11-16-F-035-app-mobile-hang-cho-host-duyet.md`, `PROGRESS.md`, `@map.md`

## Steps

1. `feat/257-1-mobile-open-and-request`: AC-1 to AC-5, AC-2 of notifications (AC-10).
2. `feat/257-2-mobile-host-queue`: AC-6 to AC-9, AC-11, AC-12.

## Review

A fresh Reviewer for each PR. Screens change, so run `verify-flow` locally before the PR. Does not touch money, schema, or new personal data: `rule-review` is not required, but the queue shows phone numbers, so Reviewer checks BR-20.
