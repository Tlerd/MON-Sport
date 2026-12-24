<!-- vi: translated from docs/en/phap-ly/2026/12/2026-12-24-kiem-soat-phap-ly-rust.md sha256:50828e227622. Edit the English file, then run pnpm docs:vi. -->
# Các kiểm soát pháp lý đã triển khai trong backend Rust

Cập nhật ngày 2026-12-24 cho nhánh di chuyển `apps/api-rs` (`feat/rust-migration-full`). Ghi chú này ghi nhận ba kiểm soát ở backend theo yêu cầu của người phụ trách bảo mật và các hạng mục còn mở.

## Các kiểm soát đã triển khai

- **Nhật ký sự kiện xác thực chỉ ghi thêm (Nghị định 333/2026, Điều 16(6))**: Migration `20261224100000_auth_event_data_request` thêm bảng `AuthEvent` (`id`, `userId`, `kind`, `at`, `ip`, `sourcePort`, `sessionIssuedAt`). Các trình xử lý xác thực Rust chèn một dòng sau mỗi lần đăng nhập thành công bằng mật khẩu, Google, và OTP và khi đăng xuất đã xác thực (chống trùng lặp theo `(userId, sessionIssuedAt)`). IP của client dùng trình trích xuất throttle hiện có, và `sourcePort` để trống vì Cloud Run không truyền cổng của client và header từ client không phải là bằng chứng. Một trigger PostgreSQL chặn toàn bộ câu lệnh `UPDATE` và chặn `DELETE` đối với các dòng dưới 12 tháng tuổi. Token và mật khẩu không bao giờ được ghi nhật ký.
- **Tự động dọn dẹp theo thời hạn lưu trữ**: Hàm `purge_expired` chạy nền khi máy chủ khởi động và mỗi 24 giờ. Hàm xóa các dòng `PhoneOtp` đã hết hạn, các dòng `DevOtpOutbox` quá 24 giờ, các dòng `AuthThrottle` đã hết hạn, các dòng `OAuthRequest` đã hết hạn, các dòng `AuthEvent` quá 24 tháng, các dòng `DataRequest` quá 36 tháng, và các dòng `OAuthConnection` đã hết hạn hoặc bị thu hồi (xóa theo tầng `OAuthRefreshToken`). Tất cả các bảng khác giữ nguyên.
- **Xuất dữ liệu người dùng cho người vận hành**: Lệnh con CLI `monsport-api export-user --id <uuid> --requester <text> --basis <text>` in ra một tài liệu JSON chứa hồ sơ, lượt đặt sân, trận đấu, đánh giá, thông báo, và các sự kiện xác thực của người dùng. Lệnh loại trừ chuỗi băm mật khẩu và chuỗi băm token. Lệnh từ chối trường requester hoặc basis rỗng và ghi nhận mọi lần xuất vào bảng `DataRequest` (có trigger chặn `UPDATE` và chặn `DELETE` đối với các dòng dưới 36 tháng tuổi). Người vận hành chạy lệnh này tại máy cục bộ qua Cloud SQL Auth Proxy theo `docs/en/van-hanh/2026/12/2026-12-25-export-user-runbook.md`.

## Các hạng mục còn lại

- **Cổng nguồn trong nhật ký đăng nhập**: Nền tảng không truyền cổng của client. Luật sư cần xác nhận xem địa chỉ và thời gian có đủ hay không.
- **Kiểm soát xác minh tài khoản**: Việc đăng ký bằng số điện thoại và mật khẩu cũng như các tài khoản do chủ sân hoặc nhân viên tạo chưa bắt buộc xác minh số điện thoại qua OTP trước khi đăng bài hoặc tương tác.
- **Người dùng tự xóa dữ liệu**: Người dùng vẫn chưa có endpoint tự xóa tài khoản hoặc tải xuống dữ liệu trong ứng dụng web hoặc di động (brief F-045).
- **Vị trí lưu trữ dữ liệu**: Dữ liệu sản xuất vẫn đặt tại Google Cloud Singapore thay vì Việt Nam, và ADR về việc lưu trữ tại Việt Nam vẫn đang mở.
- **Hồ sơ pháp lý và pháp nhân**: Việc thành lập công ty, đăng ký sàn với Bộ Công Thương, hồ sơ đánh giá tác động với Bộ Công an, và đăng ký nhãn hiệu vẫn đang chờ chủ dự án thực hiện.
