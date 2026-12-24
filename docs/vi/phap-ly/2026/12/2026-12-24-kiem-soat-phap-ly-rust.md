<!-- vi: translated from docs/en/phap-ly/2026/12/2026-12-24-kiem-soat-phap-ly-rust.md sha256:aaf5051d4d92. Edit the English file, then run pnpm docs:vi. -->
# Các biện pháp kiểm soát pháp lý đã triển khai trong backend Rust

Cập nhật ngày 2026-12-24 cho nhánh chuyển đổi `apps/api-rs` (`feat/rust-migration-full`). Tài liệu này ghi lại ba biện pháp kiểm soát backend theo yêu cầu của chủ sở hữu bảo mật và các hạng mục còn mở.

## Các biện pháp kiểm soát đã triển khai

- **Nhật ký sự kiện xác thực chỉ ghi thêm (Nghị định 333/2026, Điều 16(6))**: Migration `20261224100000_auth_event_data_request` thêm bảng `AuthEvent` (`id`, `userId`, `kind`, `at`, `ip`, `sourcePort`). Các trình xử lý xác thực Rust chèn một dòng cho mỗi lần đăng nhập thành công bằng mật khẩu, Google, và OTP cũng như khi đăng xuất có xác thực. IP máy khách sử dụng bộ trích xuất giới hạn tốc độ hiện có, và `sourcePort` được để trống vì Cloud Run không truyền cổng máy khách và header từ máy khách không phải là bằng chứng. Một trigger PostgreSQL chặn mọi câu lệnh `UPDATE` và chặn `DELETE` đối với các dòng dưới 12 tháng tuổi. Token và mật khẩu không bao giờ được ghi nhật ký.
- **Tự động dọn dẹp theo thời hạn lưu trữ**: Hàm `purge_expired` chạy ngầm khi khởi động máy chủ và mỗi 24 giờ. Hàm xóa các dòng `PhoneOtp` đã hết hạn, các dòng `DevOtpOutbox` cũ hơn 24 giờ, các dòng `AuthThrottle` đã hết hạn, các dòng `OAuthRequest` đã hết hạn, và các dòng `AuthEvent` cũ hơn 24 tháng. Hàm giữ nguyên tất cả các bảng khác.
- **Xuất dữ liệu người dùng cho người vận hành**: Lệnh con CLI `monsport-api export-user --id <uuid> --requester <text> --basis <text>` in ra một tài liệu JSON chứa hồ sơ người dùng, các lượt đặt sân, trận đấu, đánh giá, thông báo, và các sự kiện xác thực. Lệnh này loại trừ mã băm mật khẩu và mã băm token. Lệnh từ chối giá trị người yêu cầu hoặc căn cứ rỗng và ghi lại mọi lần xuất vào bảng chỉ ghi thêm `DataRequest`.

## Các hạng mục còn lại

- **Cổng nguồn trong nhật ký đăng nhập**: Nền tảng không truyền cổng máy khách. Luật sư cần xác nhận liệu địa chỉ và thời gian có đủ hay không.
- **Kiểm soát xác minh tài khoản**: Việc đăng ký bằng số điện thoại và mật khẩu cũng như các tài khoản do chủ sân hoặc nhân viên tạo chưa bắt buộc xác minh số điện thoại bằng OTP trước khi đăng bài hoặc tương tác.
- **Người dùng tự xóa tài khoản**: Người dùng vẫn chưa có endpoint tự xóa tài khoản hoặc tự tải dữ liệu trên ứng dụng web hoặc di động (brief F-045).
- **Vị trí lưu trữ dữ liệu**: Dữ liệu sản phẩm vẫn đặt tại Google Cloud Singapore thay vì Việt Nam, và ADR về việc lưu trữ tại Việt Nam vẫn đang mở.
- **Hồ sơ pháp lý và pháp nhân**: Việc thành lập công ty, đăng ký nền tảng với Bộ Công Thương, hồ sơ đánh giá tác động với Bộ Công an, và đăng ký nhãn hiệu vẫn đang chờ chủ dự án thực hiện.
