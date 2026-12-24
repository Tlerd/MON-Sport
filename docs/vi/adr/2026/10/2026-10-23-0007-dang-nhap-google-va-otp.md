<!-- vi: translated from docs/en/adr/2026/10/2026-10-23-0007-dang-nhap-google-va-otp.md sha256:d6b36900e643. Edit the English file, then run pnpm docs:vi. -->
# 0007: Đăng nhập và đăng ký bằng Google, xác minh số điện thoại bằng OTP

Trạng thái: Đã chấp nhận. Đã sửa đổi vào ngày 2026-12-25. Xem mục "Sửa đổi (2026-12-25)".
Ngày: 2026-10-23. Được người dùng phê duyệt trong cùng ngày: "accept F-004 (Add proposal to send an OTP code to verify the phone number; whether signing in or registering with Gmail, verify the phone number, or if signing in with Zalo, verify with Zalo)".

## Bối cảnh

Tài liệu tiếp nhận UC-1 ghi nhận rằng người dùng đăng nhập bằng mật khẩu, Google hoặc Zalo.
Việc thêm một nhà cung cấp danh tính và cho phép mật khẩu null là một quyết định khó đảo ngược.
Google không trả về số điện thoại của người dùng tại Việt Nam.
Chủ sân cần số điện thoại của người đặt sân để liên hệ khi có sự cố xảy ra.
Người dùng yêu cầu xác minh số điện thoại bằng OTP cho tài khoản Google hoặc Zalo.
Đăng nhập Zalo yêu cầu một Zalo App và Zalo Official Account riêng biệt, vì vậy phần này được chuyển sang bản tóm tắt F-018.

## Các phương án

1. **Chỉ định danh bằng số điện thoại và mật khẩu.**
   - Không hỗ trợ đăng nhập bên thứ ba.
   - Xung đột với ca sử dụng UC-1 trong tài liệu tiếp nhận.

2. **Tự động liên kết tài khoản theo email hoặc số điện thoại do Google trả về.**
   - Người dùng không cần thực hiện thêm bước nào.
   - Email trên Google có thể thay đổi và không phải là duy nhất.
   - Rủi ro chiếm đoạt tài khoản khi số điện thoại đổi chủ sở hữu.

3. **Google làm nhà cung cấp danh tính theo `sub`, mật khẩu cho phép null, xác minh số điện thoại qua OTP.**
   - Định danh tài khoản duy nhất qua `googleSub`.
   - `passwordHash` cho phép giá trị null đối với tài khoản được tạo bằng Google.
   - Yêu cầu xác minh số điện thoại qua SMS OTP với giao diện `OtpSender`.
   - Bản tóm tắt F-018 tái sử dụng dịch vụ OTP này cho Zalo.

## Quyết định

Chọn phương án 3.

- Hệ thống xác thực Google qua luồng Authorization Code và PKCE trên máy chủ.
- Hệ thống chỉ sử dụng `sub` của Google để định danh một tài khoản.
- Máy chủ không sử dụng email để định danh hoặc tự động liên kết tài khoản.
- `User.passwordHash` cho phép null khi người dùng tạo tài khoản qua Google.
- Đăng nhập bằng mật khẩu khi `passwordHash` là null sẽ trả về lỗi 401.
- Mọi tài khoản Google phải xác minh số điện thoại bằng OTP trước khi nhận phiên đăng nhập.
- Dịch vụ OTP được tách thành mô-đun riêng thông qua giao diện `OtpSender`.
- Bản tóm tắt F-018 tái sử dụng dịch vụ OTP này để gửi mã qua Zalo ZNS.

## Hệ quả

- Bảng `User` có thêm các cột cho phép null mới: `googleSub`, `email` và `phoneVerifiedAt`.
- Cột `User.passwordHash` trở thành cho phép null.
- Hai bảng mới được tạo: `PhoneOtp` và `DevOtpOutbox`.
- Hệ thống thêm các biến môi trường và bí mật cho Google OAuth và dịch vụ OTP.
- Khi người dùng xóa tài khoản của họ (BR-26, R8), máy chủ sẽ xóa `googleSub`, `email`, `phoneVerifiedAt` và `PhoneOtp`.

## Sửa đổi (2026-12-25)

Chủ sở hữu đã quyết định vào ngày 2026-12-25 cho phép đăng nhập và đăng ký Google không cần SMS OTP cho đến khi chọn được nhà cung cấp SMS.
Điều này sửa đổi yêu cầu OTP ở trên (`docs/en/briefs/2026/12/2026-12-25-google-signup-without-sms.md`, BR-33, BR-34, BR-41).

- Xác minh SMS OTP chỉ tắt khi `OTP_PROVIDER` chưa được đặt hoặc để trống sau khi cắt khoảng trắng.
- `GET /api/auth/google/pending` trả về `otpRequired: false`. `GoogleComplete` ẩn các điều khiển OTP và nút gửi cho đến khi `/api/auth/google/pending` phản hồi.
- `POST /api/auth/google/complete` tạo tài khoản `USER` mà không cần mã OTP và giữ `User.phoneVerifiedAt` là null.
- `GET /api/auth/google/callback` đăng nhập tài khoản đã liên kết ngay cả khi `phoneVerifiedAt` là null.
- `POST /api/auth/google/otp` và `POST /api/auth/google/verify` trả về 404.
- Bất kỳ giá trị `OTP_PROVIDER` nào không trống, bao gồm cả giá trị không xác định, đều giữ yêu cầu OTP và thất bại an toàn khi gửi.

## Vấn đề mở

- Không có. Người dùng đã phê duyệt quyết định vào ngày 2026-10-23.
