---
style: ste80
lang: en
---

# F-024: Venue owner Requests tab on the mobile app

Status: accepted
Source: `docs/en/design/2026/10/2026-10-23-ke-hoach-app-mobile.md` (step 6, table "Màn chính", row "Yêu cầu (chủ sân)"), UC-4, BR-22, BR-23, BR-27. `docs/en/briefs/F-002` (confirm and reject API). Decisions follow "Autonomy" in `AGENTS.md`: see "Assumptions".

## Goal

The venue owner opens the "Yêu cầu" tab at `/app/chu-san/yeu-cau`, sees pending requests with the time left before the deadline, and confirms or rejects each request directly on the card. Verify with `verify-flow --app mobile` at 360px and 390px.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Change API or schema | `GET /api/owner/bookings`, `POST /api/owner/bookings/:id/confirm`, `POST /api/owner/bookings/:id/reject`, and `GET /api/owner/venues` are sufficient (F-002, F-003) | Not needed |
| "Lịch sân" tab and phone-booking entry sheet | Separate slice, so each brief stays within 3 PRs | Brief F-025 |
| "Doanh thu" tab and "Đã thu tiền" button | Belongs to the finance screen (F-015). Request cards show only `PENDING` bookings | Later brief |
| Rejection reason | The API does not accept a reason. Adding a reason requires a schema change | When the project owner asks |
| Real-time updates via SSE | There is no SSE stream for bookings. The screen reloads every 15 seconds | Not planned |
| Change `apps/web` | Web works correctly | Not needed |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

All times in the table are in `Asia/Ho_Chi_Minh`. Tests write times with an offset, for example `2026-11-06T18:00:00+07:00`, because CI runs in UTC (BR-27).

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Venue owner (`OWNER`) is logged in. `GET /api/owner/bookings?status=PENDING` returns 2 requests in ascending `startAt` order: R1 at "Sân 1" of "Sân Cầu Lông An Phú", 18:00-19:00 on 06/11/2026, 240.000đ, customer "Nguyễn Văn A" phone `0901234567`, deadline 17:00 on 06/11/2026. R2 at "Sân 2", customer has no phone. `GET /api/owner/venues` returns the venue with those two courts | Open `/app/chu-san/yeu-cau` at 15:30 on 06/11/2026 | Show 2 cards in the exact order. Card R1 has "Sân 1", "Sân Cầu Lông An Phú", "18:00–19:00 ngày 06/11/2026" (BR-27), "240.000đ", customer name, customer phone as a `tel:0901234567` link, "Còn 1 giờ 30 phút", "Xác nhận" button, and "Từ chối" button. Card R2 has no call link. Each card has `data-booking-id`. The heading reads "2 yêu cầu đang chờ". In another run, `GET /api/owner/venues` fails: the 2 cards still appear, the court name is "Sân", and there is no venue name |
| AC-2 | Same venue owner. One run returns an empty list. One run fails with a network error | Open the tab | Empty run: show "Chưa có yêu cầu nào đang chờ". Error run: show "Không tải được" and a "Thử lại" button. Tap the button to reload. When a list is already shown and a later reload fails: the old list stays, and the app shows no error |
| AC-3 | Unauthenticated guest, or a `USER` account | Open `/app/chu-san/yeu-cau` | Guest: show "Đăng nhập để xem yêu cầu" and a "Đăng nhập" button that opens the login sheet. `USER`: the app redirects to `/app/`. Neither calls `GET /api/owner/bookings` |
| AC-4 | Card R1 as in AC-1 | Tap "Xác nhận" | The app sends `POST /api/owner/bookings/R1/confirm` once. Both buttons on the card stay disabled while waiting. On success: card R1 disappears from the list, "Đã xác nhận yêu cầu" appears, the heading reads "1 yêu cầu đang chờ", and the app calls `refreshCounts` so the badge on the "Yêu cầu" tab decreases |
| AC-5 | Card R1 as in AC-1 | Tap "Từ chối" | A sheet opens with "Từ chối yêu cầu này?", the customer name, and the time. Tap "Từ chối" in the sheet: the app sends `POST /api/owner/bookings/R1/reject` once, the card disappears from the list, "Đã từ chối yêu cầu" appears, and the app calls `refreshCounts`. Tap "Thôi": the sheet closes, and the app sends no request |
| AC-6 | Card R1. The API returns in turn: 409 "Yêu cầu đã hết hạn", 409 "Yêu cầu không còn chờ xác nhận", 409 "Yêu cầu đang được xử lý, hãy thử lại", 403, 404, network error | Tap "Xác nhận", or "Từ chối" in the sheet. Include at least one test for the reject path with 409 `BUSY` | First two 409s (final outcome): the app shows the exact API text, removes card R1, and calls `refreshCounts`. 409 "đang được xử lý" (`BUSY`, booking is still `PENDING`): the card stays, both buttons re-enable, and the app shows the API text. 403 and 404: show "Yêu cầu này không còn trong danh sách của bạn", remove the card, and reload the list once. Network error: the card stays, both buttons re-enable, and show "Không lưu được quyết định. Thử lại." |
| AC-7 | The venue owner opens the tab. After 15 seconds the API returns an additional request R3 | 15 seconds pass | The list reloads and shows R3. When the tab is hidden (`visibilitychange`), the app stops reloading. When the tab becomes visible again, the app reloads once immediately and resumes the interval. When leaving the screen, the app stops the interval. On each successful reload, the app reports the request count to the app shell via `setPendingRequests` |
| AC-8 | A slow load returns after the venue owner confirms R1 | The slow list arrives | The app discards the slow list. R1 does not return to the cards (number requests as in F-023) |
| AC-9 | Session expired: the API returns 401 | Open the tab or tap "Xác nhận" | The login sheet opens and shows "Phiên đăng nhập đã hết. Hãy đăng nhập lại." The list stays unchanged. After logging in, the app reloads the list |
| AC-10 | List at 360px and 390px. Very long venue name and customer name | Tab is open | No horizontal scroll. Each button is at least 44px tall. Long text wraps without overflowing |
| AC-11 | `mobile-owner-requests` flow of `verify-flow`: the seeded player sends a booking request, the seeded venue owner opens "Yêu cầu" at 360px and 390px | Run the flow | The flow sends one request for each screen width. The venue owner finds the card by the `data-booking-id` of the booking created by the flow, taps "Từ chối" then confirms in the sheet, and the card disappears. The page has no horizontal scroll. The report records 0 failed steps. The flow rejects only the bookings it created |
| AC-12 | `deadlineLeft(confirmDeadline, now)`. Minutes round down | Call with deadline after `now` by 2 hours 5 minutes, 1 hour 59 minutes 59 seconds, 45 minutes, 30 seconds, equal to `now`, before `now`, and `null` | Returns "Còn 2 giờ 5 phút", "Còn 1 giờ 59 phút", "Còn 45 phút", "Còn dưới 1 phút", "Hết hạn", "Hết hạn", "" |
| AC-13 | `courtLabels(venues)` | Call with 2 venues, each with 2 courts, and with an empty list | Returns a map from `courtId` to `{ courtName, venueName }` for all 4 courts. An empty list returns an empty map |

## Contract

Do not change `packages/shared` and do not change the API.

| Endpoint or schema | Change | Request | Response and errors |
|---|---|---|---|
| `GET /api/owner/bookings?status=PENDING` | unchanged | none | 200 `OwnerBookingView[]` in ascending `startAt` order. The server expires overdue requests before returning. 401. 403 when not `OWNER` |
| `POST /api/owner/bookings/:id/confirm` | unchanged | none | 200 `BookingView`. 400 when `id` is not a UUID (English text from `ParseUUIDPipe`, the app does not send invalid ids). 403 when the court belongs to another owner (BR-23). 404. 409 "Yêu cầu đã hết hạn" or "Yêu cầu không còn chờ xác nhận" (final outcome). 409 "Yêu cầu đang được xử lý, hãy thử lại" (`BUSY`, after deadlock, booking is still `PENDING`) |
| `POST /api/owner/bookings/:id/reject` | unchanged | none | Same as `confirm` |
| `GET /api/owner/venues` | unchanged | none | 200 `VenueView[]` with `courts`. Only the venue owner's venues |

The new code lives in `packages/client/src/owner-requests.ts`: pure functions `deadlineLeft(confirmDeadline, now)` and `courtLabels(venues)`. `OwnerBookingView` has no court name, so the screen joins court names from `GET /api/owner/venues`.

`ShellContextType` in `apps/mobile/src/app/App.tsx` adds `setPendingRequests?: (count: number) => void`, like `setUnreadNotifications`.

## Data

No changes. No new tables, no migrations.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Pure functions: `deadlineLeft`, `courtLabels` | `packages/client/src/owner-requests.ts`, `packages/client/src/owner-requests.test.ts`, `packages/client/src/index.ts` | AC-12, AC-13 |
| 2 | Requests screen: list, empty state, error, guest, `USER`, confirm, reject sheet, 409, 15-second reload, discard slow list, 401. Router replaces `EmptyTab` of `chu-san/yeu-cau`. `App.tsx` adds `setPendingRequests` to context | `apps/mobile/src/features/owner/`, `apps/mobile/src/app/router.tsx`, `apps/mobile/src/app/App.tsx`, `apps/mobile/src/app/App.test.tsx` | AC-1 to AC-10 |
| 3 | `verify-flow` flow and `PROGRESS.md` | `.agents/skills/verify-flow/references/flows/mobile-owner-requests.md`, `.agents/skills/verify-flow/scripts/mobile-owner-requests.mjs`, `.agents/skills/verify-flow/scripts/run.mjs`, `.agents/skills/verify-flow/SKILL.md`, `PROGRESS.md` | AC-11 |

## Edit boundaries

- May edit: the paths in the "Build order" table, and `PROGRESS.md` in the last step. `@map.md` is updated with `pnpm map`.
- Leave unchanged without approval: `apps/web/`, `apps/api/`, `packages/shared/`, `prisma/`, `apps/mobile/src/features/venues/`, `apps/mobile/src/features/bookings/`, `apps/mobile/src/features/lobby/`, `apps/mobile/src/features/my/`, `apps/mobile/src/features/notifications/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Concurrency: two devices of the venue owner, or the deadline just passed, decide the same request together | Step 2 | The server locks `Venue` then `Court` and returns 409 (F-002). Final-outcome 409: the app shows the text and removes the card. 409 `BUSY`: the app keeps the card and re-enables the buttons (AC-6). The app does not change state before receiving a response |
| Double tap sends two requests | Step 2 | Both buttons stay disabled while waiting (AC-4) |
| Personal data: customer name and phone | Card in step 2 | The API returns only bookings at the venue owner's courts (BR-23). The phone appears only as a `tel:` link. The app does not store the phone in `localStorage` |
| Accidental rejection | Step 2 | Confirmation sheet before sending (AC-5) |
| Count on the "Yêu cầu" tab mismatches the list | Step 2 | The screen reports the count to the app shell after each load (AC-7), and calls `refreshCounts` after each decision (AC-4, AC-5, AC-6) |

No changes to money, schema, or server code. `rule-review` is not needed.

## Assumptions

1. Rejection needs a confirmation sheet. Confirmation does not. Reason: rejection cancels the match linked to the booking and notifies players (F-002, F-011), so it is harder to undo. One line to change: remove the sheet in AC-5.
2. A decided card disappears from the list instead of staying with a badge. Reason: the tab shows only pending requests. Web keeps the card with a badge because web has no separate tab for confirmed bookings.
3. Court names come from `GET /api/owner/venues` without changing the API. Reason: this brief changes only the app. A failure when loading venues does not block the list: cards show "Sân".
4. Reload every 15 seconds while the tab is visible, like the Notifications tab (F-023).
5. A `USER` account opening the venue owner URL goes to `/app/`. Reason: the `USER` tab bar does not have this tab.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Does the venue owner need to enter a reason when rejecting? Requires schema and notification changes | Project owner | No |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The flow `mobile-owner-requests` runs in the check `image`.
