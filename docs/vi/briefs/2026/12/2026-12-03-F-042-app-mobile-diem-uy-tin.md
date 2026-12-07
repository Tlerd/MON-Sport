---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/briefs/2026/12/2026-12-03-F-042-app-mobile-diem-uy-tin.md sha256:a54949bfc917. Edit the English file, then run pnpm docs:vi. -->

# F-042: Điểm uy tín trên app mobile

Status: accepted
Source: `docs/vi/briefs/2026/11/2026-11-12-F-032-diem-uy-tin.md` (web và API đã xong, W5, UC-19, BR-56, BR-57). `docs/vi/design/2026/11/2026-11-10-ke-hoach-v2.md` ("port sang app"). `PROGRESS.md`, bước 1.

## Goal

Trên app `/app/`, host chấm điểm người chơi của trận mình sau giờ bắt đầu, và thấy điểm uy tín của người xin trong hàng chờ. Màn app dùng API và contract của F-032, không đổi server.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| API, schema, `packages/shared` | F-032 đã xong | Không đổi |
| Người chơi thấy điểm của mình | F-032: chỉ host thấy điểm (dòng 61 của `HUMAN_DECISIONS.md`) | Khi bạn chốt dòng 61 |
| Giao diện mới cho web | Bước 1 chỉ chuyển hai hàm sang `packages/client`. Màn web giữ nguyên | Không đổi |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | `formatReputation` trong `packages/client` | Gọi với `undefined`, với điểm `{ ratingAvg: 4.5, ratingCount: 12, noShowCount: 1 }`, với `{ ratingAvg: null, ratingCount: 0, noShowCount: 2 }`, và với ba số 0 | Trả "Chưa có đánh giá", "4,5 ★ (12) · 1 lần vắng", "Chưa có sao · 2 lần vắng", và "Chưa có đánh giá" |
| AC-2 | `canRateBooking(booking, now)` trong `packages/client` | Booking `CONFIRMED` có trận không `CANCELLED`, và `now` từ giờ bắt đầu tới 7 ngày sau | Trả `true`. Trả `false` khi không có trận, trận `CANCELLED`, booking không `CONFIRMED`, trước giờ bắt đầu, hoặc quá 7 ngày (`RATE_WINDOW_DAYS`) |
| AC-3 | Web dùng hai hàm của `packages/client` | Chạy các test web hiện có của F-032 (hàng chờ và "Chấm điểm người chơi") | Các test pass, không đổi kết quả |
| AC-4 | Host mở chi tiết trận "Host duyệt" trên app, hàng chờ có người xin | Xem hàng chờ | Mỗi người xin có dòng điểm uy tín theo `formatReputation`, ví dụ "4,5 ★ (12) · 1 lần vắng" hoặc "Chưa có đánh giá" |
| AC-5 | Tab "Của tôi" có booking mà `canRateBooking` trả `true` | Xem thẻ booking | Thẻ có nút "Chấm điểm" cao tối thiểu 44px. Booking mà `canRateBooking` trả `false` không có nút này |
| AC-6 | Host bấm "Chấm điểm" | Sheet mở | Sheet gọi `GET /api/matches/:id/ratings` và hiện mỗi người chơi với 5 nút sao (mỗi nút tối thiểu 44px), ô "Vắng mặt" và nút "Lưu". Điểm đã chấm hiện sẵn. Danh sách rỗng hiện "Không có người chơi nào để chấm điểm" |
| AC-7 | Host chọn sao hoặc "Vắng mặt" rồi bấm "Lưu" | API trả 200 | App gửi `PUT /api/matches/:id/ratings/:userId` với `{ stars, noShow }` đúng `RatePlayerRequest` ("Vắng mặt" gửi `stars: null`). Dòng hiện "Đã lưu". Khi API trả lỗi, dòng hiện thông báo của API qua `errorMessage` |

## Contract

Không đổi contract. `packages/client/src/rating.ts` (file mới, export qua `index.ts`):

```ts
export function formatReputation(rep?: PlayerReputation | null): string;
export function canRateBooking(booking: MyBookingView, now: Date): boolean;
```

`formatReputation` chuyển nguyên văn từ `apps/web/src/features/matches/MatchDetailPanel.tsx`. `canRateBooking` chuyển từ biến `canRate` trong `apps/web/src/features/bookings/MyBookings.tsx`.

## Steps

One pull request for each row. Each pull request passes the check command on its own.

| # | Branch | Paths | Tests |
|---|---|---|---|
| 1 | `feat/f042-1-client-rating` | `packages/client/src/rating.ts`, `packages/client/src/rating.test.ts`, `packages/client/src/index.ts`, `apps/web/src/features/matches/MatchDetailPanel.tsx`, `apps/web/src/features/bookings/MyBookings.tsx`, `docs/vi/briefs/2026/12/2026-12-03-F-042-app-mobile-diem-uy-tin.md`, `PROGRESS.md`, `@map.md` | AC-1 đến AC-3 |
| 2 | `feat/f042-2-mobile-rating` | `apps/mobile/src/features/lobby/RequestQueue.tsx`, `apps/mobile/src/features/lobby/LobbyScreen.queue.test.tsx`, `apps/mobile/src/features/my/BookingCard.tsx`, `apps/mobile/src/features/my/MyScreen.tsx`, `apps/mobile/src/features/my/RatingSheet.tsx`, `apps/mobile/src/features/my/RatingSheet.test.tsx`, `apps/mobile/src/features/my/BookingCard.test.tsx`, `PROGRESS.md`, `COMPLETED.md`, `docs/vi/design/2026/11/2026-11-10-ke-hoach-v2.md`, `@map.md` | AC-4 đến AC-7 |

## Edit boundaries

- May edit: các đường dẫn trong "Steps", đúng bước của chúng.
- Leave unchanged without approval: `apps/api/`, `packages/shared/`, `DESIGN.md`, `REVIEW.md`.

## Review

Mỗi bước có một Reviewer mới (`node scripts/agy-run.mjs --strong-only --mode plan`). Bước 2 đổi màn hình, nên chạy `verify-flow` trên máy trước PR.

| Risk | Where | Control |
|---|---|---|
| Dữ liệu cá nhân: điểm của người xin | Bước 2 | Chỉ hiện trong hàng chờ của host. API đã chặn người không phải host (F-032, AC-4 và AC-5) |
| Hồi quy web | Bước 1 | Màn web không đổi. AC-3 |

## Assumptions

| Assumption | Why |
|---|---|
| Nút "Chấm điểm" nằm trên thẻ booking của tab "Của tôi", như web đặt trong "Booking của tôi" | Giữ một luồng cho cả hai nền tảng |
| Chọn sao bằng 5 nút thay cho ô chọn của web | Nút 44px dễ bấm hơn trên điện thoại (`DESIGN.md`) |
| Chuyển hai hàm sang `packages/client` thay vì chép | `AGENTS.md`: code dùng chung cho web và app nằm ở `packages/client` |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- `COMPLETED.md` lists F-042, and `PROGRESS.md` and `docs/vi/design/2026/11/2026-11-10-ke-hoach-v2.md` show W5 on the app.
