---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/design/2026/12/2026-12-08-rust-e2e-oracle-classification.md sha256:b8d9b2d07ee3. Edit the English file, then run pnpm docs:vi. -->

# Bước 3 chuyển Rust: Phân loại bộ e2e làm chuẩn so sánh

Nguồn: `main` a2e2346 (2026-12-08). Tài liệu này đóng lỗ hổng đầu tiên ở mục 10 của [kế hoạch chuyển đổi](2026-12-07-rust-migration-plan.md). Số liệu đếm số dòng `it(` của từng tệp.

Mọi bộ test, trừ `health` và `lobby-stream-cap`, dựng `AppModule` ngay trong tiến trình. Hai cách dùng trong tiến trình xuất hiện ở gần như mọi bộ và KHÔNG gây cản trở:

- `overrideProvider(Clock)` và `clock.at = ...`: thay bằng đối tượng `clock` trong `apps/api/test/oracle-target.ts`. Hàm đặt giờ của nó gọi thêm `POST /api/__test/clock` trên Rust (chỉ có khi bật feature `test-hooks`).
- `app.get(PrismaService)` dùng làm `db`: chỉ để tạo dữ liệu và kiểm tra DB. Thay bằng một Prisma client riêng trên cùng `DATABASE_URL` khi đặt `ORACLE_BASE_URL`.
- Cookie `issueSession(id, clock.now())` chạy được qua HTTP nếu Rust dùng chung `SESSION_SECRET` và HMAC giống từng byte (bước 6).

## A. Chạy qua HTTP nguyên trạng (27 bộ, 311 test)

Chỉ dùng Clock và dữ liệu Prisma. Chuyển qua `oracle-target.ts`, không sửa assertion.

| Bộ test | Số test | Bước Rust |
|---|---|---|
| health/health | 1 | 3 |
| venues/availability | 13 | 4 |
| auth/register, consent, sessions-revoke | 9, 8, 6 | 6 |
| venues/owner-venues, staff/staff, admin/accounts, admin/stats, admin/venues | 12, 8, 11, 16, 16 | 7 |
| notifications, finance | 10, 10 | 8 |
| bookings/bookings, cancel-bookings, phone-bookings, recurring-bookings, staff-access | 20, 22, 15, 7, 4 | 9 |
| matches/matches, approve-reject, join-leave, join-requests, ratings, lobby-stream-cap | 17, 9, 10, 9, 7, 2 | 10 |
| push/push | 19 | 12 |
| oauth/oauth, idor | 20, 14 | 13 |
| serve-web | 16 | 14 |

## B. Chạy qua HTTP sau khi sửa nhẹ test (6 bộ, 111 test)

| Bộ test | Số test | Lệnh gọi trong tiến trình | Cách sửa | Bước |
|---|---|---|---|---|
| auth/throttle | 11 | `app.get(Passwords)` để băm mật khẩu mẫu | băm bằng `@node-rs/argon2` ngay trong test | 6 |
| access-tokens | 8 | `AccessTokensService.authenticate()` x9 | kiểm tra bằng một lệnh gọi bearer (ví dụ `POST /api/mcp`) hoặc hash trong DB | 8 |
| matches/lobby-stream | 1 | hai instance `AppModule` | chạy hai tiến trình Rust trên hai cổng | 10 |
| auth/google-auth | 55 | ghi đè `GOOGLE_OIDC_CONFIGURATION`, `GOOGLE_CONFIG`, `OTP_SENDER`; `otpService.issue` x15, `consume` trong giao dịch x1, spy `verifyCode` x1 | dùng OIDC issuer giả (`GOOGLE_OIDC_ISSUER`) và eSMS giả (`ESMS_BASE_URL`), phát OTP qua route HTTP; chuyển test tranh chấp giao dịch và test spy sang `cargo test` (~3) | 11 |
| oauth/oauth-token | 27 | `AccessTokensService.create` x1, `vi.spyOn(BookingsService.request)` x1 | tạo token qua `POST /api/me/access-tokens`; chuyển test spy (1) | 13 |
| mcp/mcp-http | 9 | `AccessTokensService.create`; spy trên `BookingsService`, `VenuesService`, `MatchPlayersService` x5 | tạo token qua HTTP; thay spy "không được gọi" bằng kiểm tra DB không đổi, hoặc chuyển sang Rust (~4) | 13 |

## C. Chuyển sang `cargo test` (3 bộ, 45 test)

| Bộ test | Số test | Lý do | Bước |
|---|---|---|---|
| otp/otp | 14 | gọi thẳng `OtpService.issue/consume` và `ThrottleService` trong giao dịch Prisma | 11 |
| push/sender | 15 | `PushService.handle()` / `idle()`, `PushSender` giả, truy vấn `pg_stat_activity` | 12 |
| mcp/mcp | 16 | `McpService.createServer()` trong tiến trình, 5 spy trên service | 13 |

## Ảnh hưởng đến công sức

Khoảng 53 test cần chuyển sang Rust (45 ở nhóm C và khoảng 8 ở nhóm B), cộng thêm 513 lần chạy chuẩn so sánh. Các bước 11, 12, 13 gánh phần lớn; các bước 3 đến 10 không cần chuyển test nào.

## Việc của bước 3 theo kết quả này

1. `apps/api/test/oracle-target.ts`: `http()`, `clock`, `db` chuyển theo `ORACLE_BASE_URL`.
2. `apps/api-rs`: `POST /api/__test/clock` sau `#[cfg(feature = "test-hooks")]`; trait `Clock` trong `modules/database`.
3. Chuyển `health.e2e.test.ts` sang `oracle-target.ts` làm bộ đầu tiên dùng nó. Các bộ khác chuyển ở bước riêng của chúng.
