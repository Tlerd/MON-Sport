---
style: ste80
lang: en
---

# F-042: Reputation score on mobile app

Status: accepted
Source: `docs/en/briefs/2026/11/2026-11-12-F-032-diem-uy-tin.md` (web and API are done, W5, UC-19, BR-56, BR-57). `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md` ("port sang app"). `PROGRESS.md`, step 1.

## Goal

On the `/app/` app, the host rates players of their match after the start time, and sees the reputation score of applicants in the queue. The app screen uses the API and contract of F-032, without changing the server.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| API, schema, `packages/shared` | F-032 is done | Unchanged |
| Players seeing their own score | F-032: only the host sees the score (row 61 of `HUMAN_DECISIONS.md`) | When you finalize row 61 |
| New UI for web | Step 1 only moves two functions to `packages/client`. The web screen stays the same | Unchanged |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | `formatReputation` in `packages/client` | Called with `undefined`, with score `{ ratingAvg: 4.5, ratingCount: 12, noShowCount: 1 }`, with `{ ratingAvg: null, ratingCount: 0, noShowCount: 2 }`, and with three zeros | Returns "Chưa có đánh giá", "4,5 ★ (12) · 1 lần vắng", "Chưa có sao · 2 lần vắng", and "Chưa có đánh giá" |
| AC-2 | `canRateBooking(booking, now)` in `packages/client` | Booking is `CONFIRMED` with a match not `CANCELLED`, and `now` is from the start time to 7 days after | Returns `true`. Returns `false` when there is no match, the match is `CANCELLED`, the booking is not `CONFIRMED`, before the start time, or past 7 days (`RATE_WINDOW_DAYS`) |
| AC-3 | Web uses the two functions from `packages/client` | Run the existing web tests of F-032 (queue and "Chấm điểm người chơi") | Tests pass, with no change in results |
| AC-4 | Host opens detail of a "Host duyệt" match on the app, and the queue has applicants | View the queue | Each applicant has a reputation score line formatted by `formatReputation`, for example "4,5 ★ (12) · 1 lần vắng" or "Chưa có đánh giá" |
| AC-5 | The "Của tôi" tab has a booking where `canRateBooking` returns `true` | View the booking card | The card has a "Chấm điểm" button at least 44px tall. A booking where `canRateBooking` returns `false` does not have this button |
| AC-6 | Host taps "Chấm điểm" | The sheet opens | The sheet calls `GET /api/matches/:id/ratings` and shows each player with 5 star buttons (each button at least 44px), a "Vắng mặt" checkbox, and a "Lưu" button. Existing scores are pre-filled. An empty list shows "Không có người chơi nào để chấm điểm" |
| AC-7 | Host selects stars or "Vắng mặt" and taps "Lưu" | The API returns 200 | The app sends `PUT /api/matches/:id/ratings/:userId` with `{ stars, noShow }` matching `RatePlayerRequest` ("Vắng mặt" sends `stars: null`). The row shows "Đã lưu". When the API returns an error, the row shows the API message via `errorMessage` |

## Contract

No contract change. `packages/client/src/rating.ts` (new file, exported via `index.ts`):

```ts
export function formatReputation(rep?: PlayerReputation | null): string;
export function canRateBooking(booking: MyBookingView, now: Date): boolean;
```

`formatReputation` is moved verbatim from `apps/web/src/features/matches/MatchDetailPanel.tsx`. `canRateBooking` is moved from the `canRate` variable in `apps/web/src/features/bookings/MyBookings.tsx`.

## Steps

One pull request for each row. Each pull request passes the check command on its own.

| # | Branch | Paths | Tests |
|---|---|---|---|
| 1 | `feat/f042-1-client-rating` | `packages/client/src/rating.ts`, `packages/client/src/rating.test.ts`, `packages/client/src/index.ts`, `apps/web/src/features/matches/MatchDetailPanel.tsx`, `apps/web/src/features/bookings/MyBookings.tsx`, `docs/en/briefs/2026/12/2026-12-03-F-042-app-mobile-diem-uy-tin.md`, `PROGRESS.md`, `@map.md` | AC-1 to AC-3 |
| 2 | `feat/f042-2-mobile-rating` | `apps/mobile/src/features/lobby/RequestQueue.tsx`, `apps/mobile/src/features/lobby/LobbyScreen.queue.test.tsx`, `apps/mobile/src/features/my/BookingCard.tsx`, `apps/mobile/src/features/my/MyScreen.tsx`, `apps/mobile/src/features/my/RatingSheet.tsx`, `apps/mobile/src/features/my/RatingSheet.test.tsx`, `apps/mobile/src/features/my/BookingCard.test.tsx`, `PROGRESS.md`, `COMPLETED.md`, `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`, `@map.md` | AC-4 to AC-7 |

## Edit boundaries

- May edit: the paths in "Steps", in their respective steps.
- Leave unchanged without approval: `apps/api/`, `packages/shared/`, `DESIGN.md`, `REVIEW.md`.

## Review

Each step has a new Reviewer (`node scripts/agy-run.mjs --strong-only --mode plan`). Step 2 changes screens, so run `verify-flow` locally before the PR.

| Risk | Where | Control |
|---|---|---|
| Personal data: applicant score | Step 2 | Shown only in the host's queue. The API already blocks non-hosts (F-032, AC-4 and AC-5) |
| Web regression | Step 1 | The web screen is unchanged. AC-3 |

## Assumptions

| Assumption | Why |
|---|---|
| The "Chấm điểm" button is on the booking card of the "Của tôi" tab, just as web puts it in "Booking của tôi" | Keep one flow for both platforms |
| Select stars with 5 buttons instead of the web select box | 44px buttons are easier to tap on a phone (`DESIGN.md`) |
| Move the two functions to `packages/client` instead of copying | `AGENTS.md`: shared code for web and app lives in `packages/client` |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- `COMPLETED.md` lists F-042, and `PROGRESS.md` and `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md` show W5 on the app.
