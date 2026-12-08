---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/design/2026/12/2026-12-08-rust-e2e-oracle-classification.md sha256:8274521799b7. Edit the English file, then run pnpm docs:vi. -->

# Bước 3 chuyển Rust: Phân loại bộ e2e làm chuẩn so sánh

Nguồn: `main` a2e2346 (2026-12-08). Tài liệu này đóng lỗ hổng đầu tiên ở mục 10 của [kế hoạch chuyển đổi](2026-12-07-rust-migration-plan.md). Số liệu đếm số dòng `it(` của từng tệp.

Mọi bộ test, trừ `health` (khi đặt `ORACLE_BASE_URL`) và hai khối của `serve-web`, dựng `AppModule` ngay trong tiến trình. Hai cách dùng trong tiến trình xuất hiện ở gần như mọi bộ và KHÔNG gây cản trở:

- `overrideProvider(Clock)` và `clock.at = ...`: thay bằng `oracleClock` trong `apps/api/test/oracle-target.ts`. Hàm `now()` đọc giá trị trong tiến trình, còn hàm `set(at: Date | null)` dùng `await` để cập nhật giá trị đó và gọi `POST /api/__test/clock` trên Rust (chỉ có khi bật feature `test-hooks`) nếu đặt `ORACLE_BASE_URL`.
- `app.get(PrismaService)` dùng làm `db`: chỉ để tạo dữ liệu và kiểm tra DB. Thay bằng `oracleDb()` trả về một `PrismaClient` độc lập trên `DATABASE_URL` được tạo giống `PrismaService`.
- `oracleHttp(app)` trỏ tới `ORACLE_BASE_URL` (chuỗi rỗng được xem là chưa đặt) hoặc `app.getHttpServer()`.
- Cookie `issueSession(id, oracleClock.now())` chạy được qua HTTP nếu Rust dùng chung `SESSION_SECRET` và HMAC giống từng byte (bước 6).

## A. Chạy qua HTTP nguyên trạng (19 bộ, 192 test)

Chỉ dùng Clock và dữ liệu Prisma. Chuyển qua `oracle-target.ts`, không sửa assertion.

Các bộ đánh dấu `*` gọi route thuộc các bước sau (`auth/sessions-revoke` gọi `/api/admin/*` của bước 7; `notifications` gọi `/api/bookings/*` của bước 9 và `/api/matches/*` của bước 10; `venues/owner-venues` gọi `/api/bookings` của bước 9; `finance` gọi `PATCH /api/owner/bookings/:id/paid` của bước 9; `admin/stats` gọi `/api/matches/*` của bước 10). Những bộ này chạy qua proxy NestJS (`RUST_ROUTES`) cho đến khi các route đó chuyển sang Rust.

| Bộ test | Số test | Bước Rust |
|---|---|---|
| health/health | 1 | 3 |
| auth/register, consent, sessions-revoke* | 9, 8, 6 | 6 |
| venues/owner-venues*, staff/staff, admin/accounts, admin/stats*, admin/venues | 12, 8, 11, 16, 16 | 7 |
| notifications*, finance* | 10, 10 | 8 |
| bookings/bookings, phone-bookings, recurring-bookings, staff-access | 20, 15, 7, 4 | 9 |
| matches/approve-reject, join-requests, ratings | 9, 9, 7 | 10 |
| idor | 14 | 13 |

## B. Chạy qua HTTP sau khi sửa nhẹ test (14 bộ, 230 test)

| Bộ test | Số test | Lệnh gọi trong tiến trình | Cách sửa | Bước |
|---|---|---|---|---|
| venues/availability | 13 | khởi tạo trực tiếp `AvailabilityController` (`AC-10`, 1 test) | giữ nguyên 12 test HTTP; giữ hoặc chuyển 1 test truy vấn của controller sang `cargo test` (1) | 4 |
| auth/throttle | 11 | `app.get(Passwords)` để băm mật khẩu mẫu; `vi.spyOn(passwords, 'verify')` (`AC-1`) và `vi.spyOn(passwords, 'hash')` (`AC-6`) | băm bằng `@node-rs/argon2` ngay trong test; chuyển 2 test spy sang `cargo test` (2) | 6 |
| access-tokens | 8 | `AccessTokensService.authenticate()` x9 | kiểm tra bằng một lệnh gọi bearer (ví dụ `POST /api/mcp`) hoặc hash trong DB | 8 |
| matches/lobby-stream | 1 | hai instance `AppModule` | chạy hai tiến trình Rust trên hai cổng | 10 |
| matches/lobby-stream-cap | 2 | `app.listen(0)` + `http.get`, đổi `LOBBY_STREAM_MAX` và `LOBBY_STREAM_MAX_PER_IP` giữa chừng trong test | trỏ `http.get` tới `ORACLE_BASE_URL`; chạy mỗi cấu hình env một tiến trình Rust hoặc chuyển test đổi giới hạn sang `cargo test` (~1) | 10 |
| auth/google-auth | 55 | ghi đè `GOOGLE_OIDC_CONFIGURATION`, `GOOGLE_CONFIG`, `OTP_SENDER`; `otpService.issue` x15, `consume` trong giao dịch x1, spy `verifyCode` x1 | dùng OIDC issuer giả (`GOOGLE_OIDC_ISSUER`) và eSMS giả (`ESMS_BASE_URL`), phát OTP qua route HTTP; chuyển test tranh chấp giao dịch và test spy sang `cargo test` (~3) | 11 |
| push/push | 19 | đổi biến môi trường `VAPID_*` giữa chừng trong test (3 test ở `AC-1`), spy `Logger.prototype` (`AC-4`) | truyền `VAPID_*` vào môi trường Rust; khởi động lại Rust cho từng trường hợp env hoặc chuyển test bật/tắt env và test spy log sang `cargo test` (~4) | 12 |
| oauth/oauth | 20 | đặt `PUBLIC_ORIGIN` và `OAUTH_CIMD_HOSTS`, `vi.spyOn(globalThis, 'fetch')` cho CIMD | truyền biến môi trường cho Rust; thay `fetchSpy` bằng máy chủ CIMD HTTP cục bộ (`OAUTH_CIMD_ALLOW_HTTP`), chuyển kiểm tra `redirect: 'error'` / signal (~1) | 13 |
| oauth/oauth-token | 27 | `AccessTokensService.create` x1, `vi.spyOn(BookingsService.request)` x1 | tạo token qua `POST /api/me/access-tokens`; chuyển test spy (1) | 13 |
| mcp/mcp-http | 9 | `AccessTokensService.create`; spy trên `BookingsService`, `VenuesService`, `MatchPlayersService` x5 | tạo token qua HTTP; thay spy "không được gọi" bằng kiểm tra DB không đổi, hoặc chuyển sang Rust (~4) | 13 |
| serve-web | 16 | `TestModule` giả (`PingController` tại `/api/ping`), thư mục tạm `WEB_DIST` / `MOBILE_DIST`, `AppModule` thứ hai không có `MOBILE_DIST` | chạy Rust với `WEB_DIST` và `MOBILE_DIST`; dùng `/api/health` thay cho `/api/ping` và chạy tiến trình Rust thứ hai cho `AC-19`, hoặc chuyển sang Rust (~1) | 14 |
| bookings/cancel-bookings | 22 | khởi tạo `BookingsService` và `OwnerBookingsService` với Prisma giả (5 test `AC-14`, "a transaction that Postgres ends") | giữ nguyên 17 test HTTP; chuyển 5 test Prisma giả sang `cargo test` (5) | 9 |
| matches/matches | 17 | khởi tạo `MatchesService` với Prisma giả (1 test, "a transaction that Postgres ends") | giữ nguyên 16 test HTTP; chuyển 1 test Prisma giả (1) | 10 |
| matches/join-leave | 10 | khởi tạo `MatchesService` và `MatchPlayersService` với Prisma giả (1 test) | giữ nguyên 9 test HTTP; chuyển 1 test Prisma giả (1) | 10 |

## C. Chuyển sang `cargo test` (3 bộ, 45 test)

| Bộ test | Số test | Lý do | Bước |
|---|---|---|---|
| otp/otp | 14 | gọi thẳng `OtpService.issue/consume` và `ThrottleService` trong giao dịch Prisma | 11 |
| push/sender | 15 | `PushService.handle()` / `idle()`, `PushSender` giả, truy vấn `pg_stat_activity` | 12 |
| mcp/mcp | 16 | `McpService.createServer()` trong tiến trình, 5 spy trên service | 13 |

## Ảnh hưởng đến công sức

Khoảng 70 test cần chuyển sang Rust: 45 ở nhóm C và khoảng 25 ở nhóm B (25 test này nằm trong 230 test của nhóm B nên không đếm hai lần). 467 test e2e trên 36 bộ gồm 192 ở nhóm A, 230 ở nhóm B và 45 ở nhóm C (cùng các test đơn vị là 513 test). Số test chuyển theo bước: 4 (1), 6 (2), 9 (5), 10 (3), 11 (17), 12 (19), 13 (22), 14 (1). Các bước 11 đến 13 gánh phần lớn. Các bước 3, 7 và 8 không cần chuyển test nào.

## Việc của bước 3 theo kết quả này

1. `apps/api/test/oracle-target.ts`: `ORACLE_BASE_URL`, `oracleHttp(app)`, `oracleClock` (`now()`, `set(at)` dùng `await`), và `oracleDb()`.
2. `apps/api-rs`: `POST /api/__test/clock` sau `#[cfg(feature = "test-hooks")]`; trait `Clock` trong `modules/database`.
3. Chuyển `health.e2e.test.ts` sang `oracle-target.ts` (bỏ dựng `AppModule` khi đặt `ORACLE_BASE_URL`). Các bộ khác chuyển ở bước riêng của chúng.
