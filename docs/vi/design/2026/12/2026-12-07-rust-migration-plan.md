---
style: ste80
lang: en
---
<!-- vi: translated from docs/en/design/2026/12/2026-12-07-rust-migration-plan.md sha256:d4e554ae44e4. Edit the English file, then run pnpm docs:vi. -->

# Kế hoạch di chuyển: Chuyển Backend MONSPORT từ NestJS sang Rust

## Mục tiêu

Kế hoạch này di chuyển backend MONSPORT trong `apps/api` từ NestJS 12, Prisma 7 và Zod 4 sang Rust. Ứng dụng web (`apps/web`), PWA di động (`apps/mobile`) và các gói dùng chung (`packages/shared`, `packages/client`) vẫn giữ nguyên trên TypeScript. Backend được di chuyển từng module một bên cạnh NestJS trên cùng một cơ sở dữ liệu PostgreSQL 18.

Kết quả rà soát `apps/api` cho thấy quy mô di chuyển thực tế. Mã nguồn viết tay trong `apps/api/src` (không tính `apps/api/src/generated/`) có 6.336 dòng trên 15 module và 5 tệp mã nguồn cấp cao nhất. Bộ test có 12.089 dòng trên 44 tệp test (36 tệp `.e2e.test.ts` và 8 tệp unit test) với 513 test case. Client do Prisma sinh ra trong `apps/api/src/generated/prisma/` thêm 30.703 dòng được sinh tự động, và `apps/api/prisma/` thêm 1.867 dòng.

> [!IMPORTANT]
> Planner làm việc ở chế độ chỉ đọc. Tài liệu này không chỉnh sửa bất kỳ tệp nào trong kho lưu trữ. Hãy phê duyệt kế hoạch này và trả lời các quyết định mở ở Mục 9 trước khi một agent mở pull request đầu tiên.

## 1. Kiểm kê các Module API

Backend cung cấp 79 HTTP endpoint trên 13 module có route, cộng với 2 module nội bộ (`database`, `otp`) và phần phục vụ tệp tĩnh (`apps/api/src/serve-web.ts`). `apps/api/src/setup-app.ts` đặt tiền tố toàn cục `/api`, loại trừ 2 route khám phá `/.well-known/*` và đặt `trust proxy` thành `1`. `apps/api/src/security-headers.ts` thiết lập `helmet` CSP, `Permissions-Policy` và `denyFraming` cho `/ket-noi-ai`.

### Bảng module

| Module (`apps/api/src/modules/`) | Tệp nguồn / LOC | Tệp test / LOC | Các route HTTP | Bảng DB (R/W) | Tính năng đặc biệt & dịch vụ ngoài | Rủi ro |
|---|---|---|---|---|---|---|
| `health` | 3 / 54 | 1 / 27 | 1 (`GET /api/health`) | Không có (`SELECT 1`) | `pg.Pool` riêng (`max: 2`, timeout 3 giây) | Thấp |
| `database` | 3 / 82 | 2 / 121 | 0 (hạ tầng toàn cục) | Tất cả các bảng | `pg.Pool` (`max: 6`), `-c TimeZone=UTC`, `retryOnDeadlock`, `conflictOnDeadlock`, `Clock` | Cao |
| `venues` | 6 / 184 | 2 / 367 | 5 (2 công khai, 3 owner/staff) | `Venue`, `Court`, `Booking` | `freeRanges` (`packages/shared/src/availability.ts`), `Venue FOR UPDATE`/`FOR SHARE`, `overlapWhere` | Thấp |
| `access-tokens` | 3 / 182 | 1 / 194 | 3 (`/api/me/access-tokens`) | `User`, `AccessToken` | Tiền tố `mst_`, băm SHA-256, `User FOR NO KEY UPDATE`, giới hạn 5 token hoạt động, điều tiết `lastUsedAt` 60 giây | Thấp |
| `notifications` | 3 / 179 | 1 / 357 | 3 (`/api/notifications`) | `Notification`, `Booking`, `Court`, `Venue` | `formatNotificationContent` (`packages/shared/src/notification.ts`), trigger bắn `NOTIFY push` | Thấp |
| `finance` | 3 / 268 | 1 / 337 | 1 (`GET /api/owner/venues/:id/financials`) | `Venue`, `Court`, `Booking`, `User` | Tính toán ngày/tuần/tháng theo giờ VN (`+07:00`), chỉ số lấp đầy và khách quay lại | Thấp |
| `staff` | 3 / 163 | 1 / 421 | 3 (`/api/owner/.../staff`) | `Venue`, `User` | `@node-rs/argon2`, `Venue FOR SHARE`, `User FOR SHARE` của chủ sở hữu, `sessionsValidFrom` | Trung bình |
| `admin` | 6 / 356 | 3 / 766 | 11 (`/api/admin/*`) | `User`, `Venue`, `Court`, `Booking`, `Match`, `MatchPlayer` | Khóa chủ sở hữu lan truyền sang staff, `Venue FOR UPDATE`, raw SQL người dùng hoạt động hằng tuần và thời gian xác nhận trung bình | Trung bình |
| `auth` | 12 / 1,124 | 7 / 2,567 | 14 (5 cốt lõi, 9 Google) | `User`, `AuthThrottle`, `PhoneOtp` | `@node-rs/argon2`, cookie HMAC (`session`, `google_*`), `openid-client` PKCE+nonce, raw SQL `AuthThrottle` | Cao |
| `otp` | 6 / 279 | 1 / 381 | 0 (dịch vụ toàn cục) | `PhoneOtp`, `DevOtpOutbox`, `AuthThrottle` | Băm OTP bằng HMAC, thời gian chờ gửi lại nguyên tử 60 giây, eSMS HTTP API (timeout 10 giây), rollback bù trừ | Cao |
| `bookings` | 7 / 747 | 7 / 1,400 | 10 (3 user, 7 owner/staff) | `Venue`, `Court`, `Booking`, `Match`, `MatchPlayer`, `Notification`, `User` | Thứ tự khóa nghiêm ngặt (`Venue FOR SHARE` -> `Court FOR UPDATE`), `Booking_no_overlap` (`23P01`), hết hạn lười, chuỗi lặp lại | Cao |
| `matches` | 8 / 1,090 | 9 / 2,269 | 13 (2 công khai, 11 user/host) | `Venue`, `Court`, `Booking`, `Match`, `MatchPlayer`, `PlayerRating`, `Notification`, `User` | Client `LISTEN lobby` chuyên dụng, SSE (giới hạn `40` tổng / `4` mỗi IP), tổng hợp uy tín bằng raw SQL, PII số điện thoại chỉ dành cho host | Cao |
| `push` | 5 / 433 | 2 / 844 | 3 (`/api/push/*`) | `PushSubscription`, `Notification`, `User`, `Booking`, `Court`, `Venue` | Client `LISTEN push` chuyên dụng, nhận quyền `pushedAt` nguyên tử, `web-push` VAPID, danh sách cho phép host chống SSRF, upsert `xmax = 0` | Cao |
| `oauth` | 9 / 738 | 2 / 937 | 9 (2 `/.well-known/*`, 7 `/api/*`) | `OAuthRequest`, `OAuthConnection`, `User`, `AuthThrottle` | RFC 9728/8414, nạp CIMD qua HTTPS (`redirect: error`, giới hạn 10 KiB), PKCE S256, token `mot_`/`mor_`, ân hạn refresh 60 giây | Cao |
| `mcp` | 4 / 315 | 2 / 642 | 3 (`POST`/`GET`/`DELETE /api/mcp`) | Gián tiếp qua các dịch vụ miền | `@modelcontextprotocol/server` 2.4.0 Streamable HTTP không trạng thái, 9 công cụ, chặn `Origin` 403, RFC 9728 401 | Cao |

### Các tệp cấp cao nhất và bộ test xuyên suốt

- `apps/api/src/main.ts` (17 dòng): chạy các bước kiểm tra bí mật lúc khởi động (`assertSessionSecret`, `assertOtpConfig`, `assertGoogleConfig`), gắn tệp tĩnh web và mobile, và lắng nghe trên `PORT`.
- `apps/api/src/app.module.ts` (21 dòng): kết nối toàn bộ 15 module.
- `apps/api/src/setup-app.ts` (15 dòng): đặt tiền tố `/api` toàn cục, loại trừ `/.well-known/*`, đặt `trust proxy` thành `1` và bật các shutdown hook.
- `apps/api/src/security-headers.ts` (49 dòng): cấu hình CSP, HSTS, `X-Frame-Options`, `Permissions-Policy` và `denyFraming`.
- `apps/api/src/serve-web.ts` (40 dòng) phục vụ `MOBILE_DIST` tại `/app/` và `WEB_DIST` tại `/` kèm SPA fallback. `apps/api/src/serve-web.e2e.test.ts` (252 dòng) kiểm tra các header (`SH-1` đến `SH-5`).
- `apps/api/src/modules/idor.e2e.test.ts` (207 dòng): kiểm tra 14 ranh giới phân quyền giữa các người dùng và giữa các vai trò (`IDOR-1` đến `IDOR-14`).
- `apps/api/prisma/` chứa `schema.prisma` (360 dòng), 18 migration, `seed.ts`, `migration.test.ts` và `seed.test.ts`. Các tệp này định nghĩa 15 bảng, 10 enum, `Booking_no_overlap`, 6 ràng buộc `CHECK` và 2 trigger `NOTIFY` (`Match_notify_lobby`, `Notification_notify_push`).

## 2. Ngăn xếp Rust mục tiêu

Mã nguồn sử dụng SQL đặc thù của PostgreSQL ở hầu hết các module nặng (`FOR UPDATE`, `FOR SHARE`, `FOR NO KEY UPDATE`, `EXCLUDE USING gist`, `xmax = 0`, `FILTER`, `LISTEN`/`NOTIFY`). Axum và SQLx phù hợp với các nhu cầu này hơn các framework ORM nặng như Diesel hoặc SeaORM.

| Thành phần | Crate / lựa chọn mục tiêu | Lý do |
|---|---|---|
| Framework web | `axum` 0.8 + `tokio` + `tower-http` | Khớp gọn gàng với cơ chế định tuyến của Express/NestJS. Hỗ trợ SSE gốc, middleware Tower cho các header bảo mật, phục vụ SPA tĩnh (`ServeDir`), và các extractor định kiểu cho `SessionUser` và `Role`. |
| Truy cập cơ sở dữ liệu | `sqlx` 0.8 (`postgres`, `runtime-tokio`, `tls-rustls`, `uuid`, `time`, `macros`) | Kiểm tra SQL lúc biên dịch với bộ nhớ đệm ngoại tuyến `.sqlx/` (`SQLX_OFFLINE=true`). Xử lý các truy vấn khóa thô, `PgListener` cho `LISTEN`/`NOTIFY`, và `after_connect` (`SET TimeZone = 'UTC'`). |
| Nhóm kết nối | 2 `PgPool` + 2 `PgListener` | Khớp với ngân sách 10 kết nối mỗi instance của ADR 0005 (`db-f1-micro` cho phép 25 kết nối trên 2 instance). Nhóm chính `max=6`, nhóm health `max=2`, listener `lobby` `1`, listener `push` `1`. |
| Tạo UUID | `uuid` (`v7`, `serde`) | Prisma tạo UUIDv7 trong mã (`@default(uuid(7))`), nên các SQL migration không có `DEFAULT` trên khóa chính. Rust tạo `Uuid::now_v7()` trên mỗi lần chèn. |
| Quyền sở hữu migration | Prisma trong giai đoạn strangler, sau đó là `sqlx::migrate!` | Prisma tiếp tục sở hữu `apps/api/prisma/migrations/` và `_prisma_migrations` trong lúc chạy song song. Tại thời điểm chuyển đổi (Bước 15), Rust tiếp quản với `sqlx::migrate!`, một bước baseline lũy đẳng và một Postgres advisory lock khi khởi động. |
| Xác thực dữ liệu & lỗi | `serde` (`#[serde(deny_unknown_fields)]`) + các bộ xác thực miền | Khớp với hành vi từ chối trường lạ của Zod `.strict()`. Một kiểu `AppError` duy nhất trả về `{ "message": "...", "retryAfter"?: <seconds> }` (`packages/client/src/api.ts`) với đúng thông báo tiếng Việt. |
| OpenAPI | `utoipa` (derive macro trên DTO) | Xuất `openapi.json` trong lúc chạy test mà không tốn chi phí lúc chạy thật. Hỗ trợ kiểm tra lược đồ tự động đối chiếu với `packages/shared`. |
| Xác thực, cookie & mật mã | `argon2`, `hmac`, `sha2`, `subtle`, `base64`, `rand` | `argon2` xác minh các chuỗi băm PHC `@node-rs/argon2` hiện có mà không cần đặt lại mật khẩu. `hmac` + `sha2` + `subtle` khớp từng byte với `apps/api/src/modules/auth/session.ts`, nên các cookie đang hoạt động vẫn hợp lệ. |
| Google OIDC & HTTP | `reqwest` (`rustls-tls`) + `jsonwebtoken` (hoặc `openidconnect`) | Dùng TLS thuần Rust (`rustls`), nên container không cần OpenSSL. Áp dụng `redirect::Policy::none()`, timeout 5 giây và giới hạn thân phản hồi 10 KiB cho OAuth CIMD (`apps/api/src/modules/oauth/client-metadata.fetcher.ts`). |
| SSE | `axum::response::Sse` + `tokio::sync::broadcast` + `sqlx::postgres::PgListener` | Phản chiếu `apps/api/src/modules/matches/lobby-events.service.ts`. Giữ kết nối lại 1 giây, ping 25 giây (`retry: 3000`) và giới hạn `40`/`4` theo instance/IP trả về HTTP 200 với `retry: 30000`. |
| Web Push | `web-push` (hoặc `web-push-native`) + `sqlx::postgres::PgListener` | Phản chiếu `apps/api/src/modules/push/push.service.ts`. Dùng `application_name=monsport-push`, nhận quyền `pushedAt` nguyên tử, kiểm tra lại danh sách cho phép chống SSRF và rút tác vụ đang chạy êm ái khi tắt. |
| Máy chủ MCP | `rmcp` (Streamable HTTP không trạng thái) hoặc bộ xử lý JSON-RPC 2.0 mỏng | `apps/api/src/modules/mcp/` dùng phản hồi JSON không trạng thái (`sessionIdGenerator: undefined`, `enableJsonResponse: true`) cho 9 công cụ. Dùng `rmcp` nếu hỗ trợ `structuredContent` của MCP 2026-07-28 ở chế độ JSON không trạng thái. Nếu không, viết một bộ điều phối JSON-RPC 2.0 định kiểu (~180 dòng) trên Axum. |
| Framework kiểm thử | `cargo test` (`tokio::test` + `tower::ServiceExt::oneshot`) + Vitest HTTP oracle | Các bài test Rust gốc xác minh từng AC tại máy cục bộ và trên CI. Các bộ test Vitest `.e2e.test.ts` hiện có chạy qua HTTP như một oracle hộp đen trong quá trình di chuyển. |

> [!NOTE]
> Máy Windows đã có sẵn `rustc 1.100.0`, `cargo 1.100.0` và `rustup` trong `C:\Users\nguye\.cargo\bin`. `sqlx-cli` chưa được cài đặt (`cargo install sqlx-cli --no-default-features --features postgres`).

## 3. Kế hoạch hợp đồng API

`packages/shared` có 38 tệp TypeScript (3.712 dòng) trên 17 module miền. Gói này không chỉ chứa các lược đồ. Nó còn chứa các quy tắc nghiệp vụ thuần túy (`booking-time.ts`, `availability.ts`, `common-passwords.ts`, `notification.ts`, `push.ts`, `oauth.ts`, `legal/`) được nhập bởi 59 tệp trong `apps/web`, 40 tệp trong `apps/mobile` và 12 tệp trong `packages/client`.

### Chiến lược hợp đồng (không gây thay đổi phá vỡ cho web và mobile)

Giữ `packages/shared` (Zod 4) làm nguồn hợp đồng duy nhất cho `apps/web`, `apps/mobile` và `packages/client` trong suốt quá trình di chuyển. Không thay đổi các câu lệnh import phía frontend hoặc `packages/client/src/api.ts`.

Ngăn ngừa sự lệch pha giữa Rust và Zod bằng ba bước kiểm tra tự động trong `harness/contract-parity/`:

1. **Tương đương JSON Schema**: Xuất JSON Schema từ mọi lược đồ yêu cầu và phản hồi trong `packages/shared/src/` qua `z.toJSONSchema()` có sẵn của Zod 4. Xuất các lược đồ OpenAPI từ các DTO `utoipa` của Rust trong một bài test Rust. Một bài test harness Vitest so sánh tên thuộc tính, các trường bắt buộc, cờ nullable và giá trị enum giữa hai bên.
2. **Véc-tơ kiểm thử miền chuẩn**: Xuất các tệp dữ liệu mẫu JSON từ `packages/shared` cho `booking-time.ts`, `availability.ts`, `common-passwords.ts`, `notification.ts` và `push.ts`. Các bài unit test Rust nạp các tệp này và xác minh đầu ra chính xác cùng các chuỗi tiếng Việt.
3. **Xác thực trên đường truyền trong các bài test e2e**: Mỗi bài test oracle hộp đen phân tích cú pháp phản hồi HTTP từ Rust bằng lược đồ Zod thật của `@monsport/shared`.

> [!TIP]
> Sau khi gỡ bỏ NestJS (Giai đoạn 4), giữ `packages/shared` viết tay kèm bước kiểm tra tương đương. Một lựa chọn khác là sinh `packages/shared/src/generated/` từ đầu ra OpenAPI `utoipa` của Rust trong khi vẫn giữ các hàm hỗ trợ UI và pháp lý bằng TypeScript.

## 4. Kiến trúc Strangler, Module thử nghiệm và Tiêu chí Go/No-Go

### Cấu trúc liên kết Strangler trên một cơ sở dữ liệu và một dịch vụ Cloud Run

Chạy tệp thực thi Rust (`apps/api-rs`, cổng `3001`) bên cạnh NestJS (`apps/api`, cổng `3000` ở máy cục bộ hoặc `PORT=8080` trên Cloud Run) vào cùng một cơ sở dữ liệu PostgreSQL 18. NestJS giữ vai trò bộ lắng nghe phía trước trong các Bước 3 đến 13 và chuyển tiếp các tiền tố đường dẫn đã di chuyển tới `http://127.0.0.1:3001` thông qua một middleware proxy Express nhỏ (`apps/api/src/rust-proxy.ts`).

```mermaid
flowchart LR
  Client["Browser / Mobile PWA / MCP"] --> Nest["NestJS Edge (PORT 8080)"]
  Nest -->|"Unmigrated routes + static SPA"| NestMod["NestJS Modules"]
  Nest -->|"Migrated routes (RUST_ROUTES)"| Rust["Rust Axum (127.0.0.1:3001)"]
  NestMod --> DB[("Cloud SQL Postgres 18 (max 25 conns)")]
  Rust --> DB
```
Hình 1. Định tuyến strangler trên một dịch vụ Cloud Run và một cơ sở dữ liệu PostgreSQL.

Bố cục này mang lại ba lợi ích:

- **Không rủi ro cho việc phục vụ tệp tĩnh và header ZAP**: `apps/api/src/serve-web.ts` và `apps/api/src/security-headers.ts` giữ nguyên cho đến Bước 14.
- **Công tắc rollback tức thì**: Đặt `RUST_ROUTES=` (rỗng) sẽ định tuyến toàn bộ lưu lượng về lại NestJS mà không cần rollback mã nguồn.
- **Ngân sách kết nối Cloud SQL nghiêm ngặt**: `db-f1-micro` cho phép 25 kết nối trên `--max-instances=2` (10 kết nối mỗi instance, dự phòng 5, theo ADR 0005). Trong lúc chạy song song, chia nhỏ `POOL_MAX` giữa hai tiến trình sao cho tổng của chúng không bao giờ vượt quá 10 mỗi instance:

| Giai đoạn | NestJS main | NestJS health | NestJS LISTEN | Rust main | Rust health | Rust LISTEN | Tổng / instance |
|---|---|---|---|---|---|---|---|
| Mức cơ sở (hiện tại) | 6 | 2 | 2 (`lobby`, `push`) | 0 | 0 | 0 | 10 |
| Thử nghiệm (Bước 3–5) | 4 | 1 | 2 (`lobby`, `push`) | 2 | 1 | 0 | 10 |
| Giữa quá trình di chuyển (Bước 6–9) | 3 | 1 | 2 (`lobby`, `push`) | 3 | 1 | 0 | 10 |
| Sau `matches` + `push` (Bước 10–13) | 2 | 1 | 0 | 4 | 1 | 2 (`lobby`, `push`) | 10 |
| Chuyển đổi sang chỉ Rust (Bước 14–16) | 0 | 0 | 0 | 6 | 2 | 2 (`lobby`, `push`) | 10 |

### Module thử nghiệm đầu tiên: `health` + `venues` công khai

Bắt đầu thử nghiệm với `health` (`GET /api/health`) và các endpoint đọc công khai của `venues` (`GET /api/venues` và `GET /api/courts/:id/availability`).

Lý do bản thử nghiệm này phù hợp nhất:

- **Phạm vi ảnh hưởng thấp**: Cả 3 endpoint đều công khai và chỉ đọc. Chúng không đụng đến cookie phiên, tiền bạc, dữ liệu cá nhân hay khóa ghi.
- **Chứng minh kỹ thuật thực tế**: `health` chứng minh nhóm 2 kết nối riêng và timeout 3 giây (`apps/api/src/modules/health/database.ts`). `venues` chứng minh các truy vấn SQLx trên `Venue`, `Court` và `Booking` với `-c TimeZone=UTC` bắt buộc. Nó cũng chứng minh giới hạn 24 giờ của `overlapWhere` và `freeRanges` (`packages/shared/src/availability.ts`).
- **Chứng minh toàn bộ chuỗi công cụ**: Bản thử nghiệm kiểm tra Cargo trong `pnpm check` trên Windows, `scripts/ac-check.mjs`, `scripts/gen-map.mjs` và `osv-scanner`. Nó cũng xác minh bộ nhớ đệm GitHub Actions và Vitest oracle (`health.e2e.test.ts`, `availability.e2e.test.ts`).

### Tiêu chí Go/No-Go đo lường được (cổng Bước 5)

Container chạy song song chạy cả Node và Rust. Đo các chỉ số Rust độc lập trên một dịch vụ Cloud Run riêng tư tạm thời (`monsport-rs-pilot`) và trong các bản dựng Docker trên CI. Xóa `monsport-rs-pilot` sau khi kiểm thử. Chỉ tiếp tục sang Giai đoạn 2 khi mọi tiêu chí đều đạt:

| Chỉ số | Mức cơ sở NestJS hiện tại | Mục tiêu Go (Rust độc lập) | Ngưỡng kích hoạt No-Go |
|---|---|---|---|
| Bộ nhớ nhàn rỗi (RSS) | ~180–240 MiB (`--memory=512Mi`) | `<= 64 MiB` | `> 128 MiB` |
| Bộ nhớ khi tải (60 yêu cầu đồng thời) | ~260–350 MiB | `<= 128 MiB` (vừa với `--memory=256Mi`) | `> 220 MiB` |
| Khởi động nguội tới `200 /api/health` | ~3–6 giây (Node + Prisma) | `<= 1.0 giây` (không tính DDL lược đồ) | `> 2.5 giây` |
| `GET /api/courts/:id/availability` p95 | Đo mức cơ sở trên Cloud Run | `<= 50%` thời gian CPU của NestJS (hoặc `<= 25 ms` khi ấm) | Chậm hơn NestJS |
| Kích thước image Docker độc lập | ~650–900 MB (`node:26-slim` + `node_modules`) | `<= 80 MB` (binary + dist web/mobile) | `> 150 MB` |
| `pnpm check` tăng dần trên Windows | ~100 giây (`scripts/check.mjs:45`) | `<= 150 giây` (thấp hơn nhiều so với timeout 480 giây) | `> 300 giây` hoặc hay timeout |
| Tốc độ viết mã của agent (Hydrogen + Neon) | ~13–17 phút mỗi bước (`PROGRESS.md:32`) | `<= 2` vòng review và `<= 30 phút` cho module thử nghiệm | `> 3` vòng thang sửa lỗi hoặc hay kẹt borrow/SQLx |

## 5. Thay đổi đối với Harness, CI và Git Hook

`pnpm check` (`scripts/check.mjs`) phải tiếp tục là lệnh xác minh duy nhất trên Windows và trong GitHub Actions.

### `pnpm check` cục bộ (`scripts/check.mjs`) và `.githooks/pre-commit`

1. **Thêm các bước Cargo** trong `scripts/check.mjs` khi `apps/api-rs/Cargo.toml` tồn tại:
   - `rust-fmt`: `cargo fmt --manifest-path apps/api-rs/Cargo.toml --check`
   - `rust-clippy`: `cargo clippy --manifest-path apps/api-rs/Cargo.toml --all-targets -- -D warnings`
   - `rust-tests`: `cargo test --manifest-path apps/api-rs/Cargo.toml -- --test-threads=1`
2. **Dùng chung cấu hình Postgres cục bộ**: Truyền `DATABASE_URL` theo cùng quy ước cơ sở dữ liệu băm theo worktree như `apps/api/test/database-url.ts` (`localhost:55432/monsport_test[_<hash>]`). `scripts/check.mjs:118-126` đã tự động khởi động Postgres cục bộ.
3. **Giữ bản dựng Windows nhanh**: Thêm `target/` và `apps/api-rs/target/` vào `.gitignore` để tệp dựng không bao giờ làm bẩn `computeStateKey` trong `scripts/check-log.mjs`. Ghi tài liệu hướng dẫn loại trừ Windows Defender cho `apps/api-rs/target/` và tùy chọn `sccache` trong `docs/en/van-hanh/2026/11/2026-11-02-known-issues.md` để bản dựng tăng dần nằm dưới mức `STEP_TIMEOUT_MS` 8 phút (`scripts/check.mjs:46`).
4. **Giữ bộ kiểm tra `typecheck` của `package.json`**: `scripts/check.mjs:172-181` kiểm tra từng `apps/*/package.json` để tìm script `typecheck`. Vì `apps/api-rs` không có `package.json`, nó vượt qua bước kiểm tra đó mà không cần tệp gói giả trong khi `cargo clippy` kiểm tra kiểu dữ liệu Rust.
5. **Git hook**: `.githooks/pre-commit` gọi `node scripts/check.mjs --pre-commit` và không cần thay đổi. Bộ nhớ đệm đạt 30 phút (`scripts/check-log.mjs`) tiếp tục hoạt động vì `git ls-files` theo dõi `.rs`, `Cargo.toml` và `Cargo.lock`.
6. **Gitleaks**: `scripts/secret-scan.mjs` và `.gitleaks.toml` không phụ thuộc ngôn ngữ và quét `.rs` cùng `Cargo.toml` mà không cần sửa đổi.

### Quy tắc mã, quy tắc kích thước, `@map.md`, ranh giới và `pr-gates`

- **`harness/source-size.test.mjs`**: Mở rộng `SOURCE` (`L7-10`) để bao gồm `apps/api-rs/src/**/*.rs` (loại trừ `tests/` và `*_test.rs`), giữ nguyên giới hạn 300 dòng cho mỗi tệp nguồn.
- **`harness/rust-rules.test.mjs` (mới)**: Thực thi các quy tắc tương đương bằng Rust của `harness/code-rules.test.mjs`:
  - Không có chú thích `//` hoặc `/*` trong các tệp `apps/api-rs/src/**/*.rs` không phải test (chỉ cho phép `// clippy:` nếu cần, ưu tiên thuộc tính cấp crate).
  - `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, unsafe_code)]` ở cấp crate trong `apps/api-rs/src/lib.rs` (được kiểm tra bởi `cargo clippy -D warnings`).
  - Không so khớp chuỗi thô `"40P01"` hoặc `"23P01"` bên ngoài `apps/api-rs/src/modules/database/`.
- **`scripts/gen-map.mjs`**: Mở rộng bộ lọc `git ls-files` (`L15`) để bao gồm `apps/api-rs/src/**/*.rs` và trích xuất tên `pub (async )?(fn|struct|enum|trait|mod|const)` để `@map.md` liệt kê các tệp Rust cho agent.
- **`scripts/ac-check.mjs` (quan trọng đối với `.github/workflows/pr-gates.yml`)**: Hiện chỉ quét `/\.test\.[cm]?[jt]sx?$/` (`L37`) để tìm `it('AC-n...')` (`L18`). Mở rộng để quét `apps/api-rs/**/*.rs` tìm `fn ac_<n>[a-z]?_` (ánh xạ không phân biệt hoa thường từ `ac_1` -> `AC-1`, `ac_1a` -> `AC-1a`) và thêm unit test trong `harness/ac-check.test.mjs`.
- **`harness/boundaries.test.mjs`**: Giữ `depcruise` cho các ứng dụng và gói JS/TS. Thêm bước kiểm tra import cho Rust nhằm xác minh rằng `apps/api-rs/src/modules/tournaments/` (nếu được thêm) không bao giờ import `bookings` hoặc `payments`, khớp với `.dependency-cruiser.cjs:38-45`.
- **`harness/check-migration.test.mjs`**: Giữ nguyên trong các Bước 1 đến 14 khi Prisma sở hữu các migration. Ở Bước 15, trỏ nó vào `apps/api-rs/migrations/*.sql` và giữ nguyên cả 6 quy tắc an toàn SQL (`lock-timeout`, `transaction`, `expand-contract`, `not-valid`, `index-existing-table`, `backfill`).

### Quy trình CI và chính sách phê duyệt

- **`.github/workflows/ci.yml`**:
  - Tác vụ `check`: Thêm bước cài đặt toolchain Rust cố định phiên bản và `Swatinem/rust-cache` (ghim theo commit SHA đầy đủ theo `harness/actions-pinned.test.mjs`) trước `pnpm check`.
  - Tác vụ `deps` (`L85-93`): Thêm `--lockfile /src/apps/api-rs/Cargo.lock` vào lệnh `osv-scanner` để các cảnh báo bảo mật của crate Rust làm hỏng CI giống như `pnpm-lock.yaml`.
  - Tác vụ `image` (`L127-193`): Giữ bước dựng Docker, `/api/health`, `/`, `/app/`, OWASP ZAP 2.17.0 baseline (`.zap/rules.tsv`) và Chrome `verify-flow` (web + mobile). Ở Bước 15, thay thế `pnpm --filter @monsport/api db:seed` (`L176`) bằng lệnh seed Rust bên trong image hoặc binary đã dựng.
- **`.github/approval-policy.json`**: Thêm `apps/api-rs/migrations/` và `apps/api-rs/src/modules/{bookings,matches,finance,auth,otp,oauth,access-tokens,staff,database,admin,mcp}/` vào quy tắc `"rule-review"`, và thêm `apps/api-rs/Cargo.toml` vào `"harness"` nếu muốn. Lưu ý `scripts/merge.mjs` đọc tệp này từ branch gốc.
- **Lưu ý sandbox Antigravity (`agy`) (`docs/en/van-hanh/2026/11/2026-11-02-known-issues.md:43-49`)**: Sandbox terminal trên Windows chặn `node.exe` và nhiều khả năng sẽ chặn `cargo.exe` trong `%USERPROFILE%\.cargo\bin`. Giữ các coder `agy` Hydrogen ở chế độ chỉ sửa tệp (kỹ năng `agent-workflow` dòng 16) trong khi Planner chạy `pnpm check` và trả lỗi biên dịch lại.

## 6. Thay đổi triển khai Cloud Run

### Một dịch vụ Cloud Run so với hai dịch vụ

Giữ **một dịch vụ Cloud Run (`monsport`)**, bảo toàn ADR 0003 và ADR 0006.

Lý do không dùng hai dịch vụ Cloud Run:

- `packages/client/src/api.ts:13` gửi cookie phiên `credentials: 'same-origin'`, và `apps/api/src/security-headers.ts` đặt `connect-src 'self'`.
- Tách `/api` sang URL thứ hai cần Cloud Load Balancer (vượt quá ngân sách 10 USD trong `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md:29`). Lựa chọn duy nhất khác là cookie cross-origin `SameSite=None` và CORS.
- Hai dịch vụ cũng sẽ làm tăng gấp đôi lượng kết nối cơ sở dữ liệu tối thiểu trên `db-f1-micro` (tối đa 25 kết nối).

### Các giai đoạn Dockerfile và kích thước image

1. **Giai đoạn chạy song song (Bước 3 đến 13)**: Dùng `Dockerfile` 3 giai đoạn. Giai đoạn 1 (`node:26-slim`) dựng web, mobile và NestJS. Giai đoạn 2 (`rust:1.100-slim-bookworm` + `cargo-chef`) dựng `monsport-api`. Giai đoạn 3 (`node:26-slim`) chạy `prisma migrate deploy`, khởi động `monsport-api` trên `127.0.0.1:3001` và exec `node dist/main.js` trên `PORT=8080`. Giữ `--memory=512Mi`, `--max-instances=2`, `--concurrency=60` và `--no-cpu-throttling`.
2. **Giai đoạn cuối chỉ còn Rust (từ Bước 15 trở đi)**:
   - Giai đoạn 1 (`node:26-slim`): chỉ dựng `apps/web/dist` và `apps/mobile/dist`.
   - Giai đoạn 2 (`rust:1.100-slim-bookworm` + `cargo-chef`): dựng `monsport-api` (`--release --locked`, `rustls-tls`, `lto = "thin"`, `strip = true`).
   - Giai đoạn 3 (`debian:bookworm-slim` với `ca-certificates` và người dùng non-root, hoặc `gcr.io/distroless/cc-debian12:nonroot`): sao chép `monsport-api`, `migrations/`, `apps/web/dist` và `apps/mobile/dist`.
   - Entrypoint chạy `monsport-api migrate && exec monsport-api serve` (dùng Postgres advisory lock trong lúc `migrate`, khớp với `Dockerfile:23-24`).
   - Kích thước image kỳ vọng giảm từ ~650–900 MB xuống **~45–75 MB**.
   - Sau khi xác minh trên môi trường chạy thật, hạ `--memory=512Mi` xuống `--memory=256Mi` (tùy chọn giảm chi phí) trong khi vẫn giữ `--concurrency=60`, `--max-instances=2`, `--no-cpu-throttling` và `PUBLIC_ORIGIN` trong `.github/workflows/deploy.yml`.

> [!WARNING]
> Cloud Build dựng từ `Dockerfile` trên mỗi lần triển khai (`gcloud run deploy --source .` trong `.github/workflows/deploy.yml:85-93`). Một bản dựng phát hành Rust nguội có thể mất 5 đến 9 phút và chạm ngưỡng timeout mặc định 10 phút của Cloud Build. Hãy dựng và đẩy image trong GitHub Actions (với bộ nhớ đệm tầng Docker trong Artifact Registry) nếu Cloud Build vượt quá 7 phút trong giai đoạn thử nghiệm.

## 7. Các bước di chuyển theo thứ tự (Branch, PR, Đường dẫn và Bài test Oracle)

### Cách các bài test e2e hiện có đóng vai trò oracle hành vi

Phần lớn trong 36 tệp `.e2e.test.ts` khởi động NestJS trong cùng tiến trình qua `Test.createTestingModule`, ghi đè `Clock` và gọi `supertest(app.getHttpServer())`. Để tái sử dụng toàn bộ 513 test case mà không viết lại các câu lệnh kiểm tra:

- Thêm một hàm hỗ trợ kiểm thử (`apps/api/test/oracle-target.ts`) được điều khiển bởi `ORACLE_BASE_URL` (ví dụ `http://127.0.0.1:3001`). Khi được đặt, `supertest` gửi các yêu cầu HTTP thật tới Rust thay vì NestJS.
- Biên dịch một endpoint chỉ dành cho kiểm thử `POST /api/__test/clock` trong `apps/api-rs` sau `#[cfg(feature = "test-hooks")]`. Bản dựng phát hành và bản dựng Docker bỏ qua `test-hooks`, nên route này không thể tồn tại trên production.
- Cấu hình các endpoint kiểm thử bên ngoài trong `apps/api-rs` qua các biến môi trường (`ESMS_BASE_URL`, `GOOGLE_OIDC_ISSUER`, `OAUTH_CIMD_ALLOW_HTTP`, `PUSH_TEST_SINK_URL`). Các bộ test Vitest hiện có sau đó trỏ Rust tới các máy chủ HTTP giả lập cục bộ.
- Mỗi bước phải vượt qua Vitest e2e oracle hiện có chạy với Rust. Nó cũng phải vượt qua các bài test `AC-n` của `cargo test` gốc bằng Rust để độ bao phủ giữ nguyên sau khi gỡ bỏ NestJS.

```mermaid
flowchart TD
  P0["Phase 0: Steps 1-3 (ADR, Harness, Scaffold)"] --> P1["Phase 1: Steps 4-5 (Pilot + Go/No-Go Gate)"]
  P1 -->|Go| P2["Phase 2: Steps 6-8 (Auth, Venues/Staff/Admin, Tokens/Notif/Finance)"]
  P1 -->|No-Go| Stop["Stop migration and remove apps/api-rs"]
  P2 --> P3["Phase 3: Steps 9-13 (Bookings, Matches+SSE, OTP+Google, Push, OAuth+MCP)"]
  P3 --> P4["Phase 4: Steps 14-16 (Static+Headers, Migrations+Docker, Retire NestJS)"]
```
Hình 2. Bốn giai đoạn di chuyển với cổng Go/No-Go ở Bước 5.

### Kế hoạch PR từng bước

Mỗi bước có một branch (`feat/<issue>-<step>-<slug>` hoặc `chore/<slug>`), một pull request, các đường dẫn được phép trong `## Allowed paths`, một vòng Reviewer (kỹ năng `agent-workflow`), và được hợp nhất qua `node scripts/merge.mjs <n>`. Các bước đánh dấu **Nặng** cũng chạy Carbon bên cạnh Neon và kỹ năng `rule-review` (`HUMAN_DECISIONS.md` dòng 79).

| Bước | Branch | Cấp độ review | Đường dẫn được phép | Phạm vi & bài test nghiệm thu (AC-n oracle) |
|---|---|---|---|---|
| 1 | `docs/adr-0011-rust-backend` | Reviewer (chạm `AGENTS.md`) | `docs/en/adr/2026/12/2026-12-07-0011-*.md`, `docs/en/adr/2026/10/2026-10-1[67]-000[23]-*.md`, `docs/vi/adr/2026/**`, `AGENTS.md`, `PROGRESS.md`, `HUMAN_DECISIONS.md` | Ghi ADR 0011 (ngăn xếp mục tiêu, quy tắc strangler, ngân sách kết nối, cổng Go/No-Go). Thêm các quyết định mở vào `HUMAN_DECISIONS.md`. |
| 2 | `chore/rust-harness-ci` | Reviewer (chính sách `harness`) | `scripts/{check,ac-check,gen-map}.mjs`, `harness/{source-size,rust-rules,ac-check,boundaries}.test.mjs`, `AGENTS.md`, `.github/workflows/ci.yml`, `.github/approval-policy.json`, `REVIEW.md`, `.gitignore`, `docs/en/van-hanh/2026/11/2026-11-02-known-issues.md` | Nối Cargo fmt/clippy/test vào `pnpm check`, mở rộng `ac-check` cho `fn ac_*` của Rust, thêm quy tắc 300 dòng và không chú thích cho Rust, thêm `Cargo.lock` vào `osv-scanner`. |
| 3 | `feat/<id>-3-rust-scaffold-health` | Nặng (`database`) | `apps/api-rs/**`, `apps/api/src/{rust-proxy.ts,main.ts}`, `apps/api/test/oracle-target.ts`, `@map.md`, `PROGRESS.md` | Dựng khung workspace Axum + SQLx (nhóm `database` `max=6` + `TimeZone=UTC` + các hàm hỗ trợ deadlock, nhóm `health` `max=2`, `GET /api/health`, đồng hồ `test-hooks`, proxy NestJS). Oracle: `health.e2e.test.ts`, `prisma.service.test.ts`, `deadlock.test.ts`. |
| 4 | `feat/<id>-4-pilot-venues-public` | Reviewer | `apps/api-rs/src/modules/venues/**`, `apps/api-rs/src/shared/**`, `harness/contract-parity/**`, `apps/api/src/modules/venues/availability.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Xây dựng harness tương đương hợp đồng (Zod 4 `z.toJSONSchema()` + các véc-tơ chuẩn). Triển khai `GET /api/venues` và `GET /api/courts/:id/availability` (`freeRanges` + giờ VN). Oracle: `availability.e2e.test.ts`. |
| 5 | `chore/rust-pilot-benchmark` | Reviewer | `Dockerfile`, `.github/workflows/deploy.yml`, `docs/en/design/<YYYY>/<MM>/<YYYY-MM-DD>-rust-pilot-report.md`, `docs/vi/design/<YYYY>/<MM>/<YYYY-MM-DD>-rust-pilot-report.md`, `PROGRESS.md` | Thêm `Dockerfile` chạy song song, đo chuẩn Rust độc lập (`monsport-rs-pilot`) trên Cloud Run và `pnpm check` trên Windows, ghi bảng Go/No-Go, chờ quyết định Go từ chủ sở hữu. |
| 6 | `feat/<id>-6-rust-auth-core` | Nặng + `security-auditor` | `apps/api-rs/src/modules/auth/**`, `apps/api/src/modules/auth/{register,consent,sessions-revoke,throttle}.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Chuyển Argon2id, cookie HMAC `session` khớp từng byte, `SessionGuard`, `Roles`, `ThrottleService` (`AuthThrottle`), `register`, `login`, `logout`, `me`, `consent`. Oracle: 4 bộ e2e auth cốt lõi + `session.test.ts` + `throttle.test.ts`. |
| 7 | `feat/<id>-7-rust-venues-staff-admin` | Nặng + `db-engineer` | `apps/api-rs/src/modules/{venues,staff,admin}/**`, `apps/api/src/modules/{venues/owner-venues,staff/staff,admin/*}.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Chuyển phần chỉnh sửa địa điểm/sân của chủ sở hữu, module `staff` (`Venue`/`User FOR SHARE`), và module `admin` (khóa chủ sở hữu lan truyền sang staff, CRUD địa điểm/sân, thống kê tuần bằng raw SQL). Oracle: 5 bộ e2e. |
| 8 | `feat/<id>-8-rust-tokens-notif-finance` | Nặng | `apps/api-rs/src/modules/{access-tokens,notifications,finance}/**`, `apps/api/src/modules/{access-tokens,notifications,finance}/*.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Chuyển `access-tokens` (`mst_`, giới hạn 5), `notifications` (định dạng VN) và `finance` (tổng hợp ngày/tuần/tháng theo giờ VN). Oracle: 3 bộ e2e. |
| 9 | `feat/<id>-9-rust-bookings` | Nặng + `db-engineer` | `apps/api-rs/src/modules/bookings/**`, `apps/api/src/modules/bookings/*.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Chuyển toàn bộ 10 route đặt sân, thứ tự khóa nghiêm ngặt (`Venue FOR SHARE` -> `Court FOR UPDATE`), `Booking_no_overlap` `23P01` -> 409, hết hạn lười, chuỗi lặp lại và thông báo trong giao dịch. Oracle: 5 bộ e2e đặt sân + 2 bộ unit test. |
| 10 | `feat/<id>-10-rust-matches-sse` | Nặng + `db-engineer` | `apps/api-rs/src/modules/matches/**`, `apps/api/src/modules/matches/*.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Chuyển toàn bộ 13 route trận đấu, bảo vệ PII số điện thoại chỉ dành cho host, đánh giá, `PgListener` (`LISTEN lobby`) và giới hạn SSE `40`/`4` (`retry: 3000`/`30000`). Oracle: cả 7 bộ e2e trận đấu bao gồm `lobby-stream` 2 instance và `lobby-stream-cap`. |
| 11 | `feat/<id>-11-rust-otp-google-auth` | Nặng + `security-auditor` | `apps/api-rs/src/modules/{otp,auth}/**`, `apps/api/src/modules/{otp/otp,auth/google-auth}.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Chuyển `otp` (`PhoneOtp`, `DevOtpOutbox`, HTTP client eSMS, rollback bù trừ) và 9 route Google OIDC/OTP (cookie `google_*`, PKCE + nonce). Oracle: `otp.e2e.test.ts`, `google-auth.e2e.test.ts`. |
| 12 | `feat/<id>-12-rust-push` | Nặng + `security-auditor` | `apps/api-rs/src/modules/push/**`, `apps/api/src/modules/push/*.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Chuyển các route `push`, `User FOR NO KEY UPDATE` sắp xếp theo UUID, upsert `xmax = 0` trả 201/200, `PgListener` (`LISTEN push`), nhận quyền `pushedAt` nguyên tử, `web-push` VAPID, danh sách cho phép chống SSRF, rút tác vụ êm ái. Oracle: `push.e2e.test.ts`, `sender.e2e.test.ts`. |
| 13 | `feat/<id>-13-rust-oauth-mcp` | Nặng + `security-auditor` | `apps/api-rs/src/modules/{oauth,mcp}/**`, `apps/api/src/modules/{oauth/*,mcp/*,idor}.e2e.test.ts`, `@map.md`, `PROGRESS.md` | Chuyển `oauth` (`/.well-known/*`, bộ nạp CIMD, PKCE S256, `mot_`/`mor_`, ân hạn refresh 60 giây) và `mcp` (Streamable HTTP không trạng thái, 9 công cụ, `Origin` 403). Oracle: 4 bộ e2e OAuth/MCP + toàn bộ `idor.e2e.test.ts` (`IDOR-1` đến `IDOR-14`). |
| 14 | `feat/<id>-14-rust-edge-static-headers` | Nặng + `security-auditor` | `apps/api-rs/src/{serve_web.rs,security_headers.rs,main.rs}`, `apps/api/src/serve-web.e2e.test.ts`, `Dockerfile`, `@map.md`, `PROGRESS.md` | Chuyển phần phục vụ SPA tĩnh (`WEB_DIST`, `MOBILE_DIST`) và các header bảo mật (`CSP`, `Permissions-Policy`, `denyFraming`) sang Rust. Rust nhận `PORT=8080`. Oracle: `serve-web.e2e.test.ts` (`SH-1`..`SH-5`), ZAP baseline, `verify-flow` cục bộ và CI (web + mobile). |
| 15 | `feat/<id>-15-rust-migrations-seed` | Nặng + `db-engineer` | `apps/api-rs/{migrations/**,src/bin/seed.rs}`, `harness/check-migration.test.mjs`, `Dockerfile`, `.github/workflows/{ci,deploy}.yml`, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`, `PROGRESS.md` | Chuyển các migration sang `sqlx::migrate!` với baseline lũy đẳng cho 18 migration Prisma hiện có, chuyển `seed.ts` sang tệp thực thi Rust và chuyển `Dockerfile` sang image gọn chỉ còn Rust (~45–75 MB). |
| 16 | `chore/retire-nestjs-api` | Reviewer | `apps/api/**` (gỡ khỏi `main`), `package.json`, `pnpm-workspace.yaml`, `osv-scanner.toml`, `scripts/check.mjs`, `harness/{code-rules,boundaries}.test.mjs`, `AGENTS.md`, `PROGRESS.md`, `COMPLETED.md`, `docs/en/**`, `docs/vi/**`, `@map.md` | Đầu tiên đưa NestJS lên branch `archive/nestjs-api` kèm một tag (`HUMAN_DECISIONS.md` dòng 100). Sau đó gỡ bỏ NestJS `apps/api` khỏi `main`, gỡ các gói phụ thuộc Prisma/SWC/NestJS và các mục bỏ qua của OSV, cập nhật `AGENTS.md`, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md` và chạy `pnpm docs:vi`. |

## 8. Các thay đổi bắt buộc đối với `AGENTS.md`, ADR và `PROGRESS.md`

### ADR mới (`docs/en/adr/2026/12/2026-12-07-0011-rust-backend-axum-sqlx.md`)

Viết ADR 0011 trước Bước 2 và liên kết nó từ `docs/en/adr/2026/10/2026-10-16-0002-nguon-su-that-intake.md` (sửa dòng "NestJS ... Prisma 7" tại `L27`) và `docs/en/adr/2026/10/2026-10-17-0003-google-cloud-run-cloud-sql.md` (sửa `prisma migrate deploy` tại `L19`). ADR 0011 ghi nhận:

- Lựa chọn ngăn xếp: Axum 0.8 + SQLx 0.8 + Tokio + `rustls` + `argon2` + `utoipa`.
- Quyền sở hữu hợp đồng: `packages/shared` Zod 4 tiếp tục là nguồn chuẩn cho web và mobile, được xác minh bởi `harness/contract-parity/`.
- Cấu trúc liên kết Strangler: một dịch vụ Cloud Run duy nhất, dùng chung Postgres 18, chia nhỏ `POOL_MAX` giữ ở mức `<= 10` kết nối mỗi instance.
- Chuyển giao quyền sở hữu migration: Prisma trong Bước 1 đến 14, `sqlx::migrate!` từ Bước 15 trở đi.
- Các tiêu chí Go/No-Go đo lường được cho Bước 5.

### Cập nhật `AGENTS.md` (Bước 2 cho giai đoạn chạy song song, Bước 16 cho dọn dẹp cuối cùng)

- **Kích thước**: `AGENTS.md` đang ở khoảng 9.996 trên 10.000 ký tự sau bước 1. Siết gọn các dòng hiện có ở bước 2 trước khi thêm các dòng `apps/api-rs`.
- **Lệnh**: Cập nhật mô tả `pnpm dev:api` và `pnpm check` để ghi nhận Cargo (`fmt`, `clippy`, `test`) bên cạnh Vitest, TypeScript, `depcruise` và `gitleaks`.
- **Bố cục**: Thêm `apps/api-rs/src/modules/<name>/` trong giai đoạn chạy song song (và thay thế `apps/api/src/modules/<name>/` ở Bước 16).
- **Quy tắc mã**: Mở rộng quy tắc chú thích, đường dẫn hàm hỗ trợ deadlock (`apps/api-rs/src/modules/database/`) và giới hạn 300 dòng sang các tệp `.rs`. Thêm các quy tắc lint Rust (`unwrap_used`, `expect_used`, `unsafe_code`).
- **Vai trò agent**: Ghi chú rằng sandbox Windows của `agy` có thể chặn `cargo.exe`. Giữ các coder `agy` ở chế độ chỉ sửa tệp trong khi Planner chạy `pnpm check`.

### Cập nhật `PROGRESS.md` và `HUMAN_DECISIONS.md`

- **`PROGRESS.md`**:
  - Dưới mục "Decisions settled", thêm ghi chú liên kết ADR 0011 sau khi được phê duyệt.
  - Dưới mục "Next step for agents", đặt bước di chuyển Rust đang thực hiện (hoặc ghi chú độ ưu tiên của nó so với brief pháp lý F-045 và các mục mức thấp đang hoãn trên mobile).
  - Sau Bước 5, ghi lại các số liệu Go/No-Go thử nghiệm đã đo.
  - Sau Bước 16, chuyển bản ghi di chuyển sang `COMPLETED.md`.
- **`HUMAN_DECISIONS.md`**: Thêm các dòng cho các quyết định mở của chủ sở hữu ở Mục 9 (bắt đầu từ dòng 93) kèm lựa chọn mặc định, và không bao giờ xóa các dòng hiện có.

## 9. Rủi ro, Quyết định mở của Chủ sở hữu và Ước lượng công sức

### Các rủi ro chính và biện pháp giảm thiểu

| Rủi ro | Tác động | Khả năng | Biện pháp giảm thiểu |
|---|---|---|---|
| Cạn kiệt kết nối `db-f1-micro` (tối đa 25 trên 2 instance) khi chạy song song | Lỗi 503 trên production tại Cloud Run | Cao | Áp dụng bảng chia nhỏ `POOL_MAX` tường minh (Mục 4) để tổng NestJS + Rust không bao giờ vượt quá 10 kết nối mỗi instance. |
| Windows Defender + biên dịch Rust nguội vượt quá `STEP_TIMEOUT_MS` (8 phút) trong `scripts/check.mjs:46` | Timeout `pnpm check` làm tắc agent | Cao | Ghi tài liệu loại trừ Defender cho `apps/api-rs/target/`, dùng `sccache` tùy chọn và chạy `cargo` tăng dần. |
| Sandbox terminal Windows của `agy` chặn `cargo.exe` (`docs/en/van-hanh/2026/11/2026-11-02-known-issues.md:43-49`) | Coder không thể tự kiểm tra lỗi biên dịch | Cao | Chạy các coder `agy` ở chế độ chỉ sửa tệp (kỹ năng `agent-workflow`). Planner chạy `pnpm check` và trả về lỗi biên dịch ngắn gọn. |
| Lệch pha định dạng truyền hoặc thông báo tiếng Việt giữa DTO Rust và `packages/shared` | Web, mobile hoặc `verify-flow` bị hỏng | Trung bình | Áp dụng các bài test tương đương `z.toJSONSchema()` của Zod 4, véc-tơ miền chuẩn và các bài test oracle e2e Vitest hiện có trên mọi PR. |
| Hồi quy deadlock hoặc đặt trùng chỗ trong `bookings` / `matches` | Dữ liệu đặt sân hỏng hoặc lỗi `40P01` | Trung bình | Giữ nguyên chính xác thứ tự khóa `Venue FOR SHARE` -> `Court FOR UPDATE` -> `ORDER BY id FOR UPDATE`, giữ Neon + Carbon + `db-engineer` + `rule-review`, và giữ các bài test e2e đồng thời hiện có. |
| Crate `rmcp` chậm cập nhật so với MCP 2026-07-28 (`structuredContent`) hoặc ép buộc phiên có trạng thái | Bộ kết nối Claude.ai bị hỏng | Trung bình | Thử nghiệm nhanh `rmcp` ở Bước 13 trước. Quay về bộ xử lý Axum JSON-RPC 2.0 định kiểu ~180 dòng nếu `rmcp` thiếu `structuredContent` không trạng thái. |
| Chuyển đổi bảng Prisma -> `sqlx::migrate!` trên `monsport-db` đang chạy thật | Sập khi khởi động lúc triển khai | Trung bình | Giữ Prisma migration hết Bước 14. Ở Bước 15, kiểm thử kịch bản baseline lũy đẳng trên bản sao Postgres 18 cục bộ chứa `_prisma_migrations` trước khi hợp nhất. |
| Timeout 10 phút của Cloud Build khi dựng bản phát hành Rust | Triển khai trên `main` thất bại | Trung bình | Dùng bộ nhớ đệm tầng `cargo-chef` trong `Dockerfile`. Nếu Cloud Build vượt quá 7 phút ở Bước 5, chuyển `deploy.yml` sang dựng trong GitHub Actions với bộ nhớ đệm Artifact Registry. |
| Quá trình di chuyển làm tạm dừng các tác vụ pháp lý ra mắt (`F-045` đến `F-050`, `PROGRESS.md:23,28`) | Làm chậm đợt dùng thử với người dùng thật | Trung bình | Chạy Bước 1 đến 5 (thử nghiệm) trước, sau đó để chủ sở hữu quyết định ưu tiên so với F-045 trước Giai đoạn 2. |

### Các quyết định mở của chủ sở hữu (đề xuất cho `HUMAN_DECISIONS.md`)

| # | Câu hỏi | Mặc định | Chặn |
|---|---|---|---|
| 93 | Thứ tự ưu tiên: chạy thử nghiệm Rust (Bước 1–5) trước brief pháp lý F-045 (tự xóa tài khoản), hay hoàn thành F-045 trước? | Chỉ hoàn thành F-045 trước nếu đã ấn định ngày dùng thử thật. Nếu không, chạy thử nghiệm Rust Bước 1–5 ngay. | Bắt đầu Bước 1 |
| 94 | Tên thư mục đích sau khi cho NestJS nghỉ hưu (Bước 16): giữ `apps/api-rs` hay đổi tên lại thành `apps/api`? | Dùng `apps/api-rs` trong giai đoạn chạy song song, sau đó đổi tên thành `apps/api` ở Bước 16 để mọi tài liệu và script giữ đơn giản. | Bước 16 |
| 95 | Quyền sở hữu hợp đồng sau chuyển đổi: giữ `packages/shared` viết tay kèm kiểm tra tương đương JSON Schema, hay sinh kiểu TS từ OpenAPI `utoipa` của Rust? | Giữ `packages/shared` viết tay kèm kiểm tra tương đương JSON Schema tự động (`harness/contract-parity/`). | Tùy chọn sau Bước 16 |
| 96 | Bộ nhớ Cloud Run sau khi chuyển sang chỉ Rust ở Bước 15: hạ `--memory=512Mi` xuống `--memory=256Mi`? | Hạ xuống `--memory=256Mi` nếu bài test tải ở Bước 5 giữ ở mức `<= 128 MiB` RSS. | Bước 15 |
| 97 | Cho phép tạo một dịch vụ Cloud Run riêng tư tạm thời (`monsport-rs-pilot`) trong Bước 5 để đo thời gian khởi động nguội và RAM độc lập thực tế? | Có, triển khai riêng tư (`--no-allow-unauthenticated`), đo đạc và xóa trong cùng tuần. | Bước 5 |

### Ước lượng công sức sơ bộ mỗi bước

Ước lượng giả định quy trình agent MONSPORT (Planner + coder Hydrogen + Reviewer Neon/Carbon + `pnpm check`), có tính thời gian biên dịch Rust trên Windows và 1 đến 2 vòng review mỗi PR.

| Giai đoạn | Các bước | Công sức sơ bộ (thời gian agent) | Số phiên theo đồng hồ thực |
|---|---|---|---|
| Giai đoạn 0: ADR, harness, khung sườn | Bước 1–3 | 4–6 giờ | 3 PR (1–2 ngày) |
| Giai đoạn 1: Thử nghiệm (`venues` công khai) + cổng đo chuẩn | Bước 4–5 | 4–6 giờ | 2 PR (1–2 ngày) |
| Giai đoạn 2: `auth` cốt lõi, `venues`/`staff`/`admin`, `tokens`/`notif`/`finance` | Bước 6–8 | 10–15 giờ | 3 PR (2–3 ngày) |
| Giai đoạn 3: `bookings`, `matches`+SSE, `otp`+Google, `push`, `oauth`+`mcp` | Bước 9–13 | 22–32 giờ | 5 PR (5–7 ngày) |
| Giai đoạn 4: Tệp tĩnh/header, migration/seed/Docker, cho NestJS nghỉ hưu | Bước 14–16 | 8–12 giờ | 3 PR (2–3 ngày) |
| **Tổng cộng** | **16 PR** | **48–71 giờ** | **~2 đến 3 tuần** |

## Kế hoạch xác minh

### Xác minh tự động

- `pnpm check` đạt trên Windows và trong CI trên mọi PR (Vitest, TypeScript, `depcruise`, `gitleaks`, `@map.md`, `docs-vi`, `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test -- --test-threads=1`).
- `pr-gates.yml` (`scripts/scope.mjs`, `scripts/ac-check.mjs`, `scripts/docs-vi.mjs`) đạt trên mọi PR.
- `ORACLE_BASE_URL=http://127.0.0.1:3001 pnpm --filter @monsport/api exec vitest run <suite>` đạt cho mọi module đã di chuyển, bao phủ toàn bộ 513 test case hiện có và `IDOR-1` đến `IDOR-14`.
- Tác vụ `image` của CI dựng container Docker và xác minh `/api/health`, `/` và `/app/`. Nó cũng vượt qua OWASP ZAP 2.17.0 (`.zap/rules.tsv`) và Chrome `verify-flow` cho web và mobile.

### Xác minh thủ công (chủ sở hữu)

- Rà soát và phê duyệt kế hoạch này cùng các quyết định 93 đến 97.
- Rà soát báo cáo đo chuẩn Go/No-Go ở Bước 5 (`docs/en/design/<YYYY>/<MM>/<YYYY-MM-DD>-rust-pilot-report.md`) trước khi cấp phép Giai đoạn 2.
- Chạy `verify-flow` trên dịch vụ Cloud Run chạy thật (`node .agents/skills/verify-flow/scripts/run.mjs --target live`) sau các lần triển khai Bước 14 và Bước 15 (`HUMAN_DECISIONS.md`).
- Kiểm thử Web Push (`UC-14`) trên một điện thoại Android thật sau Bước 12.

## 10. Đánh giá của Planner (2026-12-07)

Mô hình phiên đã đối chiếu kế hoạch này với mã nguồn. Các số đếm khớp: 6.336 dòng mã nguồn viết tay, 36 bộ e2e và dòng trống tiếp theo trong `HUMAN_DECISIONS.md` là 93. Đánh giá đã phát hiện các khoảng trống sau. Hãy sửa chúng ở Bước 1 trước khi viết ADR.

| Mức độ | Mục | Vấn đề | Cách sửa |
|---|---|---|---|
| Cao | 7 (oracle) | Cả 36 bộ e2e đều khởi động NestJS trong cùng tiến trình. Chúng gọi trực tiếp các dịch vụ khoảng 20 lần (`app.get(BookingsService)`, `PushService`, `OtpService`, `MatchPlayersService`) và thay thế các provider (`Clock`, bộ gửi SMS). Một công tắc `ORACLE_BASE_URL` không thể gửi các lời gọi này qua HTTP. | Ở Bước 3, liệt kê từng lời gọi trong tiến trình theo từng bộ test. Đánh dấu mỗi bộ test là "HTTP oracle" hoặc "port to `cargo test`". Tính các bài test được chuyển sang đó vào công sức của từng bước. |
| Cao | 4 (go/no-go) | Các con số cơ sở của NestJS (RAM, khởi động nguội, kích thước image) là ước lượng, không phải phép đo. Một cổng dựa trên ước lượng không chứng minh được gì. | Đo mức cơ sở của NestJS trên Cloud Run ở Bước 5 trước lần chạy Rust. Dùng cùng một kịch bản tải cho cả hai. |
| Trung bình | 6 (image chạy song song) | Một container chạy hai tiến trình. Nếu tiến trình Rust dừng, proxy NestJS trả về 502 và Cloud Run không khởi động lại container. | Khởi động Rust như một tiến trình con của `main.ts`. Dừng container khi tiến trình con thoát. Thêm một kiểm tra sức khỏe gọi cả hai. |
| Trung bình | 9 (công sức) | 48 đến 71 giờ là lạc quan đối với các agent không thể chạy `cargo` trong sandbox agy. Mỗi lỗi biên dịch tốn một vòng Planner. | Dùng thời gian thử nghiệm ở Bước 4 làm tốc độ thực tế. Tính lại tổng số trong báo cáo Bước 5. |
| Thấp | 1 | Kế hoạch ghi 18 migration ở một chỗ và thực tế có 19 thư mục. | Đếm lại ở Bước 15. |

Ghi chú sử dụng: hạn mức Claude hằng tuần của chủ sở hữu đã ở mức 90% vào ngày 2026-12-07. Hãy chạy agy (coder Hydrogen, Reviewer Neon) cho phần việc nặng. Chỉ giữ mô hình phiên cho lần review cuối cùng.
