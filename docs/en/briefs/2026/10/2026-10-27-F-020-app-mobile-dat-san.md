---
style: ste80
lang: en
---

# F-020: Mobile app, Đặt sân tab

Status: draft, pending review

Source:

- Intake: UC-2, UC-3, BR-2 to BR-5, BR-7, BR-9, BR-27, and the "Kiểm tra" section (the UC-2 row and two UC-3 rows).
- ADR 0006.
- `docs/en/design/2026/10/2026-10-23-ke-hoach-app-mobile.md`: step 4 and the "Màn chính" table (Đặt sân, Đơn vị, Gửi yêu cầu).
- `DESIGN.md`: "Mobile app shell", "Time windows", "Words" sections, and the `SlotGrid`, `ActionBar`, `Sheet` rows.
- Brief F-019 (app shell).

## Goal

A user opens `/app/` on a phone, selects a venue, selects a free time slot on a court, and submits a booking request in a sheet. Verify with `verify-flow --app mobile` at 390px.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Search by court name in the app (UC-2, F-010) | The search button in `TopBar` needs a separate screen. Web already has search by name | Brief for the search button in the app |
| Open a match after submitting a request (UC-7) | Belongs to the Phòng chờ tab | Lịch của tôi and Phòng chờ brief (step 5 of the plan) |
| View and cancel a submitted booking (UC-4, F-009) | Belongs to the Lịch của tôi tab | Step 5 brief |
| Change `apps/web` to use the new functions in `packages/client` | Web is working correctly. Changing web makes this brief larger and adds risk | A later `chore` brief, when needed |
| Select the end time by tapping a second slot on the row | The sheet already has duration chips. One selection method is enough for the first version | When real users request it |
| Web automatically redirects phones to `/app/` | Open question from F-019. This brief does not change web | Open question below |
| Dates further than 6 days ahead | Web also only has 7 day chips. Intake does not require it | When venue owners request it |

## Acceptance criteria

Each AC has one test. The test name starts with the label, for example `AC-1`. Screen tests use a mocked `fetch` and a mocked current time: `now` = `2026-10-29T10:00:00+07:00` (Thursday). Mock data follows the seed: venue "Cầu lông A" has phone `0912345678`, opens `360` (06:00), closes `1380` (23:00), and "Sân 1" has `priceNormal` = 80000, `pricePeak` = 120000. Peak hours are 17:00–22:00 (BR-4).

The AC-1 test sets `process.env.TZ = 'America/New_York'` before calling the functions, then restores the old value. The AC-9 test replaces `HTMLElement.prototype.scrollTo` with a mocked function, because jsdom does not compute layout. That test also replaces the `offsetLeft` getter of a slot: `(data-minute − 360) / 30 × 40`.

New functions in `packages/client/src/booking.ts`:

```ts
DURATIONS: number[]                                          // [60, 90, 120, 150, 180]
slotAt(date: string, minute: number): string                 // like apps/web/src/features/bookings/slot.ts
dayChipLabel(ymd: string): string                           // "T6 30/10"
dayHeading(ymd: string): string                             // "Thứ Sáu, 30/10/2026"
priceRangeK(courts: CourtView[]): string                    // "80k–120k"
startableMinutes(date: string, free: FreeRange[], now: Date): number[] // slots with at least 60 consecutive free minutes after them, and starting after now + 60 minutes (BR-9)
durationsAt(date: string, start: number, free: FreeRange[], now: Date): number[] // DURATIONS that fit in the free range containing start. [] when start is not in startableMinutes
```

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | None | Test calls the formatting functions | `dayChipLabel('2026-10-30')` = `T6 30/10`. `dayHeading('2026-10-30')` = `Thứ Sáu, 30/10/2026`. `priceRangeK` of two courts 80000/120000 and 70000/100000 = `70k–120k`. For one court 100000/100000 it = `100k`. Results do not change when the machine `TZ` is `America/New_York` |
| AC-2 | `date` = `2026-10-30`, `free` = 18:00–20:00 and 21:00–23:00 (Vietnam time), `now` as above | Test calls `startableMinutes` | Result = `[1080, 1110, 1140, 1260, 1290, 1320]`. 19:30 and 22:30 are absent, because fewer than 60 free minutes remain after them (BR-3) |
| AC-3 | `free` and `now` as in AC-2 | Test calls `durationsAt` with `start` = 1080, then 1140, then 1200 | `[60, 90, 120]`, then `[60]`, then `[]` |
| AC-4 | Unauthenticated guest. `GET /api/venues` returns the 3 seed venues | Open `/app/` | The screen shows the full UC-2 notice: "App mới ra mắt. Hãy gọi chủ sân và xem kỹ thông tin trước khi đặt." There are 3 cards. The "Cầu lông A" card has 3 lines. Line 1 is the name. Line 2 is the sport icon, "Cầu lông" and "<n> sân", with `n` = number of courts in the mock data. Line 3 is `80k–120k · 06:00–23:00` |
| AC-5 | Screen as in AC-4 | Tap the "Bóng đá" chip, then the "Tất cả" chip | Only the "Bóng đá A" card remains, then there are 3 cards again. The selected chip has `aria-pressed="true"` |
| AC-6 | `GET /api/venues` returns 500 | Open `/app/` | The screen shows "Không tải được danh sách đơn vị" and a "Thử lại" button. Tapping the button makes the app call `GET /api/venues` again |
| AC-7 | Screen as in AC-4 | Tap the "Cầu lông A" card | URL is `/app/don-vi/<venueId>`. `TopBar` has title "Cầu lông A" and a back arrow. There is no `TabBar`. The screen has the full UC-2 notice. `ContextBar` has 7 day chips: "Hôm nay", "T6 30/10", … "T4 04/11". "Hôm nay" is selected. Tapping the back arrow sets URL to `/app/`, `TabBar` appears again, and `TopBar` shows the "monsport" logo again instead of the title |
| AC-8 | Đơn vị screen, "T6 30/10" chip selected. `availability` of "Sân 1" returns `free` as in AC-2 | The screen renders slot rows | The app calls `GET /api/courts/<id>/availability?date=2026-10-30` once per court. Each court has a row of 34 slots, from 06:00 to 22:30. Slots 18:00, 18:30, 19:00, 21:00, 21:30, 22:00 are buttons. Other slots have `aria-disabled="true"` and do not receive focus. Slots from 17:00 to 21:30 have class `peak-marker` |
| AC-9 | Screen as in AC-8, date is not today | The screen finishes opening, then tap the "Sáng 6–12" window chip | On open, each row calls `scrollTo` with `left` = 880, the `offsetLeft` of slot `data-minute="1020"` (17:00, Evening window). After tapping "Sáng 6–12", each row calls `scrollTo` with `left` = 0, the `offsetLeft` of slot `data-minute="360"`. Window chips do not filter slots: the row still has 34 slots |
| AC-10 | Screen as in AC-8 | Tap slot 18:00 of "Sân 1" | The slot has class `slot-selected`. `ActionBar` shows "Sân 1 · 18:00–19:00", price `120k`, button "Gửi yêu cầu", and link "Gọi chủ sân" with `href="tel:0912345678"`. `TopBar` has a "Gọi chủ sân" button with the same `href`. Changing the day chip deselects the slot and hides `ActionBar` |
| AC-11 | Every `availability` returns `free` = `[]` | Đơn vị screen renders | The screen shows "Hết giờ trống trong ngày này. Hãy chọn ngày khác." and there are no slot buttons |
| AC-12 | Select "T6 30/10", then select "T7 31/10" before the response for 30/10 arrives | The response for 31/10 arrives first, then the response for 30/10 arrives | The slot rows follow 31/10. The late response does not replace the slot rows |
| AC-13 | `GET /api/venues` does not contain `<venueId>` from the URL | Open `/app/don-vi/<venueId>` | The screen shows "Không tìm thấy đơn vị" and a "Về danh sách" button that opens `/app/` |
| AC-14 | Unauthenticated guest, slot 18:00 is selected | Tap "Gửi yêu cầu", then log in validly with `0901234567` in the login sheet | The login sheet from F-019 opens. After logging in, the login sheet closes, and the "Gửi yêu cầu" sheet opens with slot 18:00 still selected |
| AC-15 | User An is logged in, slot 18:00 on 30/10 is selected | Tap "Gửi yêu cầu" | The "Gửi yêu cầu" sheet shows "Sân 1", "Thứ Sáu, 30/10/2026", `18:00–19:00`, duration chips "1 giờ", "1,5 giờ", "2 giờ" ("1 giờ" selected), price `120.000đ`, and the sentence "Chủ sân xác nhận trước 12:00 hôm nay. Bạn trả tiền tại sân." (BR-7: 10:00 + 2 hours) |
| AC-16 | Sheet as in AC-15 | Tap the "1,5 giờ" chip | The sheet shows `18:00–19:30` and price `180.000đ` (BR-4, BR-5). `ActionBar` shows the same time range and price `180k` |
| AC-17 | Sheet as in AC-15 | Tap primary button "Gửi yêu cầu" and the API returns 201 with `status` = `PENDING` | The app sends `POST /api/bookings` with `{"courtId":"<Sân 1>","startAt":"2026-10-30T18:00:00+07:00","endAt":"2026-10-30T19:00:00+07:00"}`. The sheet shows "Đã gửi yêu cầu" and `StatusBadge` "Chờ xác nhận" with an icon. The primary button is disabled while submitting. Closing the sheet deselects the slot and the app re-fetches `availability` for that day |
| AC-18 | Sheet as in AC-15 | API returns 409 | The sheet stays open and shows "Khung giờ này vừa có người đặt". The app re-fetches `availability`. For 400 or 403, the sheet shows the API's `message` |
| AC-19 | Screen as in AC-8, with 2 courts. `free` of "Sân 2" = 17:00–19:00, so the button slots of "Sân 2" are 17:00, 17:30, 18:00 | Focus is on slot 18:00 of "Sân 1". Press right arrow, then down arrow | Right arrow: focus moves to the next button slot on the row (18:30). Down arrow: focus moves to the button slot of the next court at the same minute. When that minute is not a button, focus moves to the nearest button slot by minute, and the earlier slot when two slots are equidistant. Here focus moves to slot 18:00 of "Sân 2". `aria-disabled` slots are skipped |
| AC-20 | `date` = `2026-10-29`, `now` = 10:00 that day, `free` = 10:30–13:00 | Test calls `startableMinutes`, then `durationsAt` with `start` = 690 and 660 | `startableMinutes` = `[690, 720]`. 10:30 and 11:00 are absent, because their confirmation deadline is not after `now` (BR-9). `durationsAt(…, 690, …)` = `[60, 90]`. `durationsAt(…, 660, …)` = `[]` |
| AC-21 | Sheet as in AC-15, but the selected slot is 21:30 on 30/10 (`free` as in AC-2). The sheet only has "1 giờ" and "1,5 giờ" chips | Tap the "1,5 giờ" chip | The sheet shows `21:30–23:00` and price `140.000đ`: 60.000 + 40.000 + 40.000, because peak hours end at 22:00 (BR-4, BR-5). `ActionBar` shows price `140k` |
| AC-22 | `availability` of "Sân 1" returns 500. `availability` of "Sân 2" returns `free` = `[]` | Đơn vị screen renders | The row for "Sân 1" shows "Không tải được giờ trống" and a "Thử lại" button. The sentence "Hết giờ trống trong ngày này" does not appear, because that sentence only appears when every request succeeds and every `free` is empty. Tapping "Thử lại" makes the app re-fetch `availability` for that court |

`verify-flow --app mobile` is not an AC, because `ac-check` only reads tests. It is in "Done when" and in the Tests column of PR 3.

## Contract

This brief adds no endpoints and does not change `packages/shared`. The app calls existing endpoints:

- `GET /api/venues`: returns `VenueView[]`.
- `GET /api/courts/:id/availability?date=YYYY-MM-DD`: returns `Availability` (brief F-008).
- `POST /api/bookings`: accepts `CreateBookingRequest`, returns `BookingView`. 409 when the time slot was just booked (BR-1).
- `POST /api/auth/login`, `GET /api/auth/me`: via the login sheet from F-019.

| Item | Change | Details |
|---|---|---|
| `packages/client/src/booking.ts` | new | The functions in the Acceptance criteria section. Only imports from `@monsport/shared`. `index.ts` exports this file |
| `ActionBar` (`apps/mobile/src/components/`) | add prop | `secondary?: { label: string; href: string }`: a secondary link next to the primary button, for example "Gọi chủ sân" |
| App routes | add | `/app/` is the venue list. `/app/don-vi/:id` is the Đơn vị screen, a detail screen of the Đặt sân tab |

## Data

No table changes. Prices on the screen are for display only. The server computes `priceTotal` when receiving a request (BR-5), and the sheet shows `priceTotal` from the response after submitting.

## Build order

Each row is one PR. Each PR passes `pnpm check`. The coder reads `apps/web/src/app/BookPage.tsx` to see how web computes slots and confirmation deadlines, but does not import from `apps/web`.

`setOnBack` and `setTopBarActions` of `App.tsx` are `useState` setters. The Đơn vị screen calls `setOnBack(() => () => navigate('/'))`, because a function passed directly runs as an updater. The screen resets `setTitle`, `setOnBack`, and `setTopBarActions` to `undefined` on unmount.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Functions in `packages/client`, venue list, sport chips | `packages/client/src/`, `apps/mobile/src/features/venues/`, `apps/mobile/src/components/` (only add `Chip.tsx`, `SportIcon.tsx` and their tests), `apps/mobile/src/app/router.tsx`, `apps/mobile/src/app/mobile.css` | AC-1 to AC-6, AC-20 |
| 2 | Đơn vị screen: day chips, slot rows, window chips, `ActionBar` with "Gọi chủ sân" | `apps/mobile/src/features/venues/`, `apps/mobile/src/components/` (only add `SlotRow.tsx` and its test, and add `secondary` prop to `ActionBar.tsx` and its test), `apps/mobile/src/app/router.tsx`, `apps/mobile/src/app/mobile.css` | AC-7 to AC-13, AC-19, AC-22 |
| 3 | "Gửi yêu cầu" sheet, login when needed, `mobile-book` flow of verify-flow | `apps/mobile/src/features/bookings/`, `apps/mobile/src/features/venues/`, `apps/mobile/src/features/auth/LoginSheet.tsx` (only add `onLoggedIn` prop), `apps/mobile/src/components/` (only add `StatusBadge.tsx` and its test), `apps/mobile/src/app/mobile.css`, `.agents/skills/verify-flow/`, `PROGRESS.md` | AC-14 to AC-18, AC-21. `verify-flow --app mobile` passes in the `image` check |

## Edit boundaries

- May edit: the paths in Build order.
- Must not edit: `apps/web/`, `apps/api/`, `packages/shared/`, `apps/mobile/src/hooks/`, `apps/mobile/src/app/App.tsx`, `apps/mobile/src/app/session.tsx`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Dates and times wrong when machine is not in Vietnam time zone | PR 1 | Every function computes in `Asia/Ho_Chi_Minh` (BR-27), like `startOfDayVN`. AC-1 runs with `TZ` = `America/New_York` |
| Price on app differs from server-computed price | PR 2, PR 3 | App uses `bookingPrice` from `@monsport/shared`, the same function as the server. After submitting, the sheet shows `priceTotal` from the server |
| Two people submit the same time slot | PR 3 | Server locks and returns 409 (BR-1, already exists). App only shows the intake sentence and reloads free time (AC-18) |
| Slot rows cause horizontal page scroll | PR 2 | Only the row scrolls horizontally. Parent of the row has `min-width: 0`. verify-flow checks at 360px and 390px |
| Late response overwrites new date | PR 2 | AC-12 |

This brief does not change money, schema, or personal data, and adds no server concurrency code. One Reviewer per PR is enough.

## Assumptions

- A slot is a button when at least 60 consecutive free minutes remain after it (BR-3), and when the start time is after `now` + 60 minutes (BR-9). The server also accepts a start time equal to `now` + 60 minutes. The app hides that slot intentionally. The confirmation deadline of that request is `now`, so the request expires immediately and the venue owner cannot confirm in time. Web shows every slot in the free range as a button. The app is stricter, so the user does not pick an unbookable slot.
- Tapping a slot selects the start time with 1 hour. The user changes the duration using chips in the sheet. Reason: one selection method, easy to tap on a phone.
- "Gọi chủ sân" is in `ActionBar` when a slot is selected, and is an icon button in `TopBar` on the Đơn vị screen. The plan says "menu ⋯". `TopBar` has room for 3 buttons, so an icon button replaces a single-item menu.
- Day chips include today and the next 6 days, like web.
- Line 2 of a venue card shows the sport of the first court. A venue with two sports shows both icons. The seed currently only has single-sport venues.
- Venue owners do not have the Đặt sân tab. When a venue owner opens `/app/don-vi/:id` and submits a request, the sheet shows the API's 403 message (AC-18).

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Should web automatically redirect phones to `/app/`, and when (from F-019) | You | No |

## Done when

- All ACs have passing tests, test names have the label.
- `pnpm check` passes on the final PR.
- `verify-flow --app mobile --target local` passes the `mobile-book` flow at 390px and 360px: An selects "Cầu lông A", selects a free slot tomorrow, submits a request, and sees "Đã gửi yêu cầu". No horizontal scroll. Report has screenshots.
- Deploy runs, and `/api/health` responds on the service URL.
