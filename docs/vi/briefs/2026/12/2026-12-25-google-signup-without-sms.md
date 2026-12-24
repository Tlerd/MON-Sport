---
style: ste80
lang: en
---
<!-- vi: translated from docs/en/briefs/2026/12/2026-12-25-google-signup-without-sms.md sha256:a6a0b8c5e164. Edit the English file, then run pnpm docs:vi. -->

# Đăng nhập và đăng ký Google không cần SMS OTP

Trạng thái: đã chấp nhận
Ngày: 2026-12-25
Nguồn: Quyết định của chủ sở hữu vào ngày 2026-12-25 (đăng nhập bằng Google trước, xác minh bằng SMS sau). Cập nhật brief F-004 (`docs/en/briefs/2026/10/2026-10-17-F-004-dang-nhap-google.md`) và BR-33, BR-34, BR-41 trong `docs/en/requirements/2026/10/2026-10-16-business-rules.md`.

## Mục tiêu

Người dùng có thể đăng nhập và đăng ký bằng Google khi `OTP_PROVIDER` chưa được thiết lập hoặc trống sau khi cắt khoảng trắng. Khi `OTP_PROVIDER` có bất kỳ giá trị nào không trống, xác minh SMS OTP vẫn là bắt buộc và từ chối an toàn với các giá trị không xác định.

## Ngoài phạm vi

| Ngoài phạm vi | Lý do loại trừ | Khi nào quay lại |
|---|---|---|
| Thay đổi mã tham chiếu NestJS (`apps/api`) | Môi trường production chạy backend Rust (`apps/api-rs`, ADR 0011) | Không bao giờ |
| Gỡ bỏ vĩnh viễn xác minh mã OTP | Xác minh SMS tự động bật lại khi `OTP_PROVIDER` được thiết lập | Khi chủ sở hữu thiết lập `OTP_PROVIDER` |
| Tự động liên kết tài khoản số điện thoại hiện có | Số điện thoại có thể đổi chủ; giữ nguyên BR-35 và BR-37 | Không bao giờ |

## Hành vi khi `OTP_PROVIDER` chưa được thiết lập hoặc trống

1. Đăng nhập Google được bật khi `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` và `GOOGLE_REDIRECT_URI` đều được thiết lập, ngay cả khi không có `OTP_PROVIDER`.
2. `GET /api/auth/google/pending` trả về `otpRequired: false` cùng với `name` và `email`. Khi `OTP_PROVIDER` là bất kỳ giá trị nào không trống, endpoint trả về `otpRequired: true`.
3. Màn hình hoàn tất trên web (`GoogleComplete`) không hiển thị các điều khiển OTP và không hiển thị nút gửi cho đến khi `GET /api/auth/google/pending` phản hồi. Khi `otpRequired` là `false`, màn hình ẩn các điều khiển OTP và gửi trực tiếp `{ name, phone, consent }` tới `POST /api/auth/google/complete`.
4. `POST /api/auth/google/complete` tạo tài khoản `USER` với `phoneVerifiedAt` đặt là `NULL` và không có mật khẩu. Endpoint vẫn kiểm tra cookie `google_pending`, tên, số điện thoại, đồng ý điều khoản, giới hạn tốc độ `complete-ip` và `complete-sub`, và trả về 409 nếu số điện thoại đã tồn tại.
5. `GET /api/auth/google/callback` đăng nhập trực tiếp các tài khoản đã liên kết có `phoneVerifiedAt` là `NULL` thay vì chuyển hướng tới `/?google=verify`. Các tài khoản bị khóa và đã xóa vẫn bị từ chối với `/?google_error=locked`.
6. `POST /api/auth/google/otp` và `POST /api/auth/google/verify` trả về `404 Not Found` và không có cookie, giống như khi Google đang tắt.

## Tiêu chí nghiệm thu

| Nhãn | Điều kiện ban đầu | Khi | Kết quả |
|---|---|---|---|
| AC-1 | `GOOGLE_*` đều được thiết lập và `OTP_PROVIDER` trống | Máy chủ đọc cấu hình | `google.enabled` là `true` và `otp.provider` là `Unset` |
| AC-2 | Google được bật mà không có `OTP_PROVIDER` | Gọi `GET /api/auth/providers` và `GET /api/auth/google/pending` | `providers` trả về `{ google: true }` và `pending` trả về `{ name, email, otpRequired: false }` |
| AC-3 | `OTP_PROVIDER` trống và người dùng có `google_pending` | Gửi POST `{ name, phone, consent: true }` không có `code` tới `/api/auth/google/complete` | 201, `User` được tạo với `phoneVerifiedAt = NULL`, `google_pending` bị xóa, `session` được thiết lập, `AuthEvent` được ghi lại |
| AC-4 | `OTP_PROVIDER` trống | Gửi POST cookie không hợp lệ, trường không hợp lệ, số điện thoại đã dùng, hoặc vượt quá 25 lần thử tới `/api/auth/google/complete` | 400 nếu thiếu cookie hoặc trường sai, 409 không tự động liên kết nếu số điện thoại đã dùng, 429 khi bị giới hạn tốc độ |
| AC-5 | `OTP_PROVIDER` trống; tài khoản đã liên kết có `phoneVerifiedAt = NULL` | Google callback thành công cho `googleSub` đó | 302 tới `/` với cookie `session`; tài khoản bị khóa hoặc đã xóa chuyển hướng tới `/?google_error=locked` |
| AC-6 | `OTP_PROVIDER` trống | Gọi `POST /api/auth/google/otp` hoặc `POST /api/auth/google/verify` | 404 `{ message: "Not Found" }` và không có cookie |
| AC-7 | Hợp đồng Zod trong `packages/shared` | Phân tích `GooglePendingView` với `otpRequired` kiểu boolean hoặc bỏ qua | Giá trị boolean hợp lệ đạt; giá trị không phải boolean thất bại |
| AC-8 | Web `GoogleComplete` nhận `otpRequired: false` | Người dùng nhập số điện thoại, đánh dấu đồng ý và nhấn "Hoàn tất" | Các điều khiển OTP vẫn ẩn; POST `/api/auth/google/complete` gửi `{ name, phone, consent }` và đăng nhập |
| AC-8a | Web `GoogleComplete` đang chờ `GET /api/auth/google/pending` | Trang hiển thị trước khi `/pending` phản hồi | Không có điều khiển OTP và không có nút gửi nào xuất hiện cho đến khi `/pending` phản hồi |

## Hợp đồng

`packages/shared`:

- `GooglePendingView` thêm `otpRequired: z.boolean().optional()`.
