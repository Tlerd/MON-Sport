---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/briefs/2026/12/2026-12-25-google-signup-without-sms.md sha256:291b72af4ea0. Edit the English file, then run pnpm docs:vi. -->

# Đăng nhập và đăng ký bằng Google không cần SMS OTP

Trạng thái: đã chấp nhận
Ngày: 2026-12-25
Nguồn: Quyết định của chủ sở hữu vào ngày 2026-12-25 (đăng nhập bằng Google trước, xác minh bằng SMS sau). Cập nhật tóm tắt F-004 (`docs/en/briefs/2026/10/2026-10-17-F-004-dang-nhap-google.md`) và BR-33, BR-34, BR-41 trong `docs/en/requirements/2026/10/2026-10-16-business-rules.md`.

## Mục tiêu

Người dùng có thể đăng nhập và đăng ký bằng Google khi `OTP_PROVIDER` trống. Khi `OTP_PROVIDER` được thiết lập, toàn bộ quy tắc xác minh SMS OTP hiện có vẫn giữ nguyên.

## Ngoài phạm vi

| Ngoài phạm vi | Lý do loại trừ | Khi nào quay lại |
|---|---|---|
| Thay đổi mã tham chiếu NestJS (`apps/api`) | Môi trường production chạy backend Rust (`apps/api-rs`, ADR 0011) | Không bao giờ |
| Xóa vĩnh viễn xác minh mã OTP | Xác minh SMS tự động bật lại khi `OTP_PROVIDER` được thiết lập | Khi chủ sở hữu thiết lập `OTP_PROVIDER` |
| Tự động liên kết tài khoản số điện thoại hiện có | Số điện thoại có thể đổi chủ; giữ nguyên BR-35 và BR-37 | Không bao giờ |

## Hành vi khi `OTP_PROVIDER` trống

1. Đăng nhập bằng Google được bật khi `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, và `GOOGLE_REDIRECT_URI` đều được thiết lập, ngay cả khi không có `OTP_PROVIDER`.
2. `GET /api/auth/google/pending` trả về `otpRequired: false` cùng với `name` và `email`. Khi `OTP_PROVIDER` được thiết lập, nó trả về `otpRequired: true`.
3. Màn hình hoàn tất trên web (`GoogleComplete`) ẩn nút gửi mã, liên kết đổi số điện thoại, và ô nhập OTP khi `otpRequired` là `false`. Nó gửi `{ name, phone, consent }` trực tiếp tới `POST /api/auth/google/complete`.
4. `POST /api/auth/google/complete` tạo một tài khoản `USER` với `phoneVerifiedAt` đặt là `NULL` và không có mật khẩu. Nó vẫn xác thực cookie `google_pending`, name, phone, consent, giới hạn tần suất `complete-ip` và `complete-sub`, và mã 409 khi số điện thoại đã tồn tại.
5. `GET /api/auth/google/callback` đăng nhập trực tiếp các tài khoản đã liên kết có `phoneVerifiedAt` là `NULL` thay vì chuyển hướng đến `/?google=verify`. Các tài khoản bị khóa và đã xóa vẫn bị từ chối với `/?google_error=locked`.
6. `POST /api/auth/google/otp` và `POST /api/auth/google/verify` trả về `404 Not Found` không kèm cookie, giống như khi tắt Google.

## Tiêu chí chấp nhận

| Nhãn | Cho trước | Khi | Thì |
|---|---|---|---|
| AC-1 | `GOOGLE_*` đều được thiết lập và `OTP_PROVIDER` trống | Máy chủ đọc cấu hình | `google.enabled` là `true` và `otp.provider` là `Unset` |
| AC-2 | Google được bật mà không có `OTP_PROVIDER` | Gọi `GET /api/auth/providers` và `GET /api/auth/google/pending` | `providers` trả về `{ google: true }` và `pending` trả về `{ name, email, otpRequired: false }` |
| AC-3 | `OTP_PROVIDER` trống và người dùng có `google_pending` | Gửi `{ name, phone, consent: true }` không có `code` tới `/api/auth/google/complete` | 201, tạo `User` với `phoneVerifiedAt = NULL`, xóa `google_pending`, thiết lập `session`, ghi log `AuthEvent` |
| AC-4 | `OTP_PROVIDER` trống | Gửi cookie không hợp lệ, các trường không hợp lệ, số điện thoại đã có người dùng, hoặc vượt quá 25 lần thử tới `/api/auth/google/complete` | 400 nếu thiếu cookie hoặc sai trường, 409 không tự động liên kết nếu số điện thoại đã có người dùng, 429 khi bị giới hạn tần suất |
| AC-5 | `OTP_PROVIDER` trống; tài khoản đã liên kết có `phoneVerifiedAt = NULL` | Callback Google thành công cho `googleSub` đó | 302 đến `/` kèm cookie `session`; tài khoản bị khóa hoặc đã xóa chuyển hướng đến `/?google_error=locked` |
| AC-6 | `OTP_PROVIDER` trống | Gọi `POST /api/auth/google/otp` hoặc `POST /api/auth/google/verify` | 404 `{ message: "Not Found" }` không kèm cookie |
| AC-7 | Hợp đồng Zod trong `packages/shared` | Phân tích cú pháp `GooglePendingView` với `otpRequired` kiểu boolean hoặc bị lược bỏ | Giá trị boolean hợp lệ đi qua; giá trị không phải boolean thất bại |
| AC-8 | Web `GoogleComplete` nhận `otpRequired: false` | Người dùng nhập số điện thoại, đánh dấu đồng ý, và nhấn "Hoàn tất" | Các thành phần điều khiển OTP vẫn ẩn; POST `/api/auth/google/complete` gửi `{ name, phone, consent }` và đăng nhập |

## Hợp đồng

`packages/shared`:

- `GooglePendingView` thêm `otpRequired: z.boolean().optional()`.
