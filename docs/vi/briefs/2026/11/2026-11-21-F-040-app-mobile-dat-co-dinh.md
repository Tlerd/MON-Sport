---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/briefs/2026/11/2026-11-21-F-040-app-mobile-dat-co-dinh.md sha256:a425fabf6a16. Edit the English file, then run pnpm docs:vi. -->

# F-040: Đặt cố định hằng tuần trên app mobile

Status: accepted
Source: `docs/vi/briefs/2026/11/2026-11-12-F-030-dat-co-dinh-hang-tuan.md` (web và API đã xong, W2, UC-16, BR-54). `docs/vi/design/2026/11/2026-11-10-ke-hoach-v2.md` ("port sang app"). `PROGRESS.md`, bước 1. Issue #317.

## Goal

Trên app `/app/`, chủ sân mở sheet "Nhập booking khách gọi" trong "Lịch sân", bật "Lặp lại hằng tuần" và chọn số tuần (2 đến 12, mặc định 4) để tạo chuỗi booking hằng tuần.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| API, schema, `packages/shared` | F-030 đã xong. Hợp đồng đủ | Không đổi |
| Hủy cả chuỗi hoặc sửa chuỗi | Web cũng chưa có (F-030) | Khi người dùng cần |
| F-031, F-032 trên app | Mỗi tính năng có brief riêng | Brief sau |
| Tạo chuỗi booking thật trong `verify-flow` | Tránh để lại nhiều booking tuần sau trên `VERIFY_VENUE` | Không đổi |

## Quy tắc

1. Dùng `RECURRING_MIN_WEEKS`, `RECURRING_MAX_WEEKS`, `ALL_WEEKS_TAKEN`, `vnDateString` từ `@monsport/shared`. Chữ giống web: "Lặp lại hằng tuần", "Số tuần", "Đã tạo <n> buổi", "Bỏ qua <m> buổi trùng giờ: <dd/mm>".
2. Gọi `api()` với `json:` khi có body.
3. Ô bấm và ô chọn cao ít nhất 44px. Trang và sheet không cuộn ngang ở 360px và 390px.
4. Giữ mọi file code (không phải test) ở 300 dòng trở xuống: tách UI lặp lại ra `RecurringFields.tsx` và helper tạo thông báo ra `packages/client/src/owner-schedule.ts`.

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Sheet "Nhập booking khách gọi" mở | Xem sheet và bấm "Lưu booking" khi chưa bật lặp lại | Có ô "Lặp lại hằng tuần" (chưa chọn), không hiện ô "Số tuần", nhãn giá là "Giá", gửi `POST /api/owner/bookings` |
| AC-2 | Sheet đang mở | Bật "Lặp lại hằng tuần" | Hiện ô "Số tuần" với các lựa chọn 2 đến 12 (mặc định 4) và nhãn giá đổi thành "Giá mỗi buổi" |
| AC-3 | Bật "Lặp lại hằng tuần", chọn 3 tuần | Bấm "Lưu booking" (API trả `created` 3 buổi, `skipped` rỗng) | Gửi `POST /api/owner/bookings/recurring` với `weeks: 3`; `onSaved` nhận thông báo `"Đã tạo 3 buổi"` |
| AC-4 | API trả `created` 2 buổi và `skipped` 1 buổi ngày 2026-11-20 | Lưu trên "Lịch sân" | `ScheduleScreen` hiện `"Đã tạo 2 buổi. Bỏ qua 1 buổi trùng giờ: 20/11"` và tải lại sân + booking |
| AC-5 | API trả 409 `ALL_WEEKS_TAKEN` ("Mọi buổi đều đã có người đặt") | Bấm "Lưu booking" | Sheet giữ mở và hiện đúng thông báo lỗi đó (`role="alert"`), không đóng sheet như `TAKEN_409` |
| AC-6 | Màn 390x812 và 360x800 | Mở sheet, bật "Lặp lại hằng tuần", chọn số tuần | Ô chọn và ô "Số tuần" cao từ 44px; không cuộn ngang. `verify-flow` `mobile-owner-schedule` kiểm tra UI này ở hai cỡ màn rồi tắt lặp lại trước khi lưu booking đơn |

## Allowed paths

- `packages/client/src/owner-schedule.ts` và `packages/client/src/owner-schedule.test.ts`
- `apps/mobile/src/features/owner/PhoneBookingSheet.tsx`, `PhoneBookingSheet.test.tsx`
- `apps/mobile/src/features/owner/RecurringFields.tsx` (mới)
- `apps/mobile/src/features/owner/ScheduleScreen.tsx`, `ScheduleScreen.test.tsx`
- `.agents/skills/verify-flow/scripts/mobile-owner-schedule.mjs` và `references/flows/mobile-owner-schedule.md`
- `docs/vi/briefs/2026/11/2026-11-21-F-040-app-mobile-dat-co-dinh.md`, `PROGRESS.md`, `COMPLETED.md`, `@map.md`

## Steps

1. `feat/317-1-mobile-recurring-booking`: AC-1 đến AC-6. Một PR: tính năng nhỏ, chỉ đổi client helper và màn hình.

## Review

Một Reviewer mới cho PR (`node scripts/agy-run.mjs --strong-only --mode plan`). Có đổi màn hình, nên chạy `verify-flow` local trước PR. Không đụng tiền, schema hay dữ liệu cá nhân mới (`rule-review` không bắt buộc).

## Assumptions

| Assumption | Why |
|---|---|
| Bỏ qua buổi trùng giờ và báo lại ngày `dd/mm` như web (F-030) | Đã chốt mặc định ở `HUMAN_DECISIONS.md` dòng 57 |
| Số tuần từ 2 đến 12, mặc định 4 | Khớp web F-030 và `HUMAN_DECISIONS.md` dòng 58 |
| `verify-flow` chỉ kiểm tra giao diện lặp lại rồi tắt trước khi bấm lưu | Không tạo 4 tuần booking trên `VERIFY_VENUE` sau mỗi lần deploy |
