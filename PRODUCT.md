# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

- **Người chơi thể thao (Badminton & Football players):** Nhóm người dùng chính. Truy cập chủ yếu bằng điện thoại di động (375px–430px), tìm kiếm sân trống, đặt lịch chơi, tìm đối thủ ghép trận qua phòng chờ, theo dõi trạng thái yêu cầu và nhận thông báo.
- **Chủ sân (Venue owners):** Quản lý sân và lịch đặt. Duyệt hoặc từ chối booking, nhập khách đặt qua điện thoại, đánh dấu thu tiền tại sân, cập nhật giá/giờ mở cửa và xem số liệu doanh thu.
- **Quản trị viên (Admin):** Quản trị hệ thống, cấp tài khoản chủ sân, tạo đơn vị/sân, khóa tài khoản và theo dõi chỉ số toàn hệ thống.

## Product Purpose

MONSPORT là ứng dụng web đặt sân thể thao (cầu lông, bóng đá) và ghép trận trực tiếp tại Việt Nam. Ứng dụng giải quyết bài toán đặt sân nhanh gọn: người chơi xem giờ trống và gửi yêu cầu, chủ sân xác nhận thủ công, app chưa thu tiền (thu tiền trực tiếp tại sân). Hỗ trợ phòng chờ ghép trận mở theo thời gian thực (tương tự Lichess).

## Positioning

Đặt sân và ghép trận thể thao cực nhanh, không rào cản thanh toán trả trước trong phiên bản đầu. Tối ưu hoá tuyệt đối cho thói quen gọi điện/xác nhận trực tiếp tại Việt Nam, kết nối cộng đồng chơi thể thao qua phòng chờ tức thì.

## Operating Context

- Môi trường sử dụng thực tế: người chơi thường dùng điện thoại ngoài sân bóng/sân cầu lông hoặc khi đang di chuyển; ánh sáng mạnh, cần độ tương phản cao và nút bấm vùng chạm ngón tay cái tối thiểu 44-48px.
- Chủ sân vừa trông sân vừa kiểm tra điện thoại: cần thao tác 1 chạm để xác nhận/từ chối hoặc gọi lại cho khách.
- Màn hình sử dụng trải rộng từ Mobile Web (375px iPhone SE đến 390px/430px iPhone tiêu chuẩn) tới Tablet (768px/1024px) và Desktop (1280px/1440px).

## Capabilities and Constraints

- **Xác thực:** Đăng ký/đăng nhập bằng SĐT và mật khẩu (Argon2 hash).
- **Xem giờ trống:** Tìm kiếm đơn vị/sân, tra cứu các dải giờ trống trong ngày, nút gọi chủ sân trực tiếp.
- **Đặt sân:** Chọn đơn vị, sân, ngày, giờ bắt đầu và thời lượng (bội số 30 phút); tính toán giá thường và giá cao điểm. Trạng thái: PENDING (Chờ xác nhận), CONFIRMED (Đã xác nhận), REJECTED (Bị từ chối), EXPIRED (Hết hạn), CANCELLED (Đã hủy).
- **Phòng chờ ghép trận (Lobby):** Xem danh sách trận mở, cập nhật tức thì qua SSE (/api/matches/stream), host mở trận trên booking, người ghép trận bấm tham gia ngay không cần duyệt.
- **Quản lý chủ sân:** Duyệt/từ chối booking, nhập đặt sân qua điện thoại, đánh dấu "đã thu tiền tại sân", báo cáo tài chính/tỉ lệ lấp đầy (biểu đồ doanh thu Recharts).
- **Thông báo & Web Push:** Hộp thư thông báo trong app và Web Push Notification (PWA).
- **Quản trị:** Tạo tài khoản chủ sân, tạo/sửa sân, khóa tài khoản, dashboard thống kê tuần.
- **Ràng buộc kỹ thuật:** Bản đầu chưa thanh toán online; không thêm dependency mới; giữ nguyên toàn bộ API, text, vai trò ARIA mà test kiểm tra.

## Brand Commitments

- **Tên thương hiệu:** MONSPORT.
- **Phong cách:** Vibrant & Block-based. Năng động, thể thao, dứt khoát, hiện đại.
- **Màu sắc chủ đạo:**
  - Sắc đỏ thể thao năng động (`--color-primary: #DC2626`, `--color-secondary: #EF4444`).
  - Màu phân biệt rõ cho lỗi và trạng thái từ chối (`--color-alert: #991B1B`, `--color-alert-soft: #FEE2E2`), không để trùng với màu nút bấm chính (`#DC2626`).
  - Màu nền sáng thoáng (`--color-background: #F8FAFC` hoặc sắc ấm nhẹ `#FAFAF9`), mặt thẻ trắng (`#FFFFFF`) viền nổi bật.
  - Phù hiệu trạng thái (status badges) có nền pastel nhạt và chữ đậm, tuyệt đối không tạo cảm giác nhầm lẫn với nút bấm hành động.
- **Kiểu chữ:**
  - Tiêu đề: Barlow Condensed (hoặc Oswald) hỗ trợ đầy đủ tiếng Việt có dấu, đậm chất thể thao, cô đọng, mạnh mẽ.
  - Thân bài: Source Sans 3 (đầy đủ dấu tiếng Việt, dễ đọc ở kích thước nhỏ).

## Evidence on Hand

- `docs/requirements/intake-monsport-v1.md`: Đặc tả nghiệp vụ chuẩn (nguồn sự thật duy nhất).
- `design-system/monsport/MASTER.md`: Bảng màu, typography và token thiết kế gốc (đã được hiệu chỉnh theo yêu cầu).
- Bộ test Vitest hoàn chỉnh với các kịch bản AC-1 đến AC-25.

## Product Principles

1. **Mobile-First & Task-Focused:** Đặt trọng tâm vào tác vụ cốt lõi. Chỉ hiển thị Hero Banner lớn ở màn hình khách (Guest Home) để thuyết phục người dùng mới; khi đã đăng nhập, giao diện ngay lập tức vào thẳng các tác vụ đặt sân, danh sách trận và lịch của tôi mà không bị phân tán.
2. **Clear Affordance & Semantic Contrast:** Nút bấm CTA (Primary Action) mang sắc đỏ nổi bật. Phù hiệu trạng thái (Status Badge) mang diện mạo nhãn tĩnh (pill với màu dịu), không dùng viền hay bóng đổ kiểu nút bấm. Lỗi và trạng thái "Bị từ chối" mang tông màu đỏ sẫm/rượu vang (`#991B1B` / `#7F1D1D`) tách biệt với đỏ tươi của nút bấm.
3. **Ergonomic Athletic Density:** Các khối giao diện dạng thẻ vé (ticket stub), dải giờ chia 30 phút (slotbar) rõ ràng, trực quan. Chiều cao vùng chạm ngón tay luôn >= 44px (min-height 48px cho input/button).
4. **Adaptive Responsive Layout:** Giao diện co giãn tự nhiên: 1 cột trên Mobile (375px), 2 cột trên Tablet (768px), và bố cục đa cột cân đối trên Desktop (1024px-1440px) thay vì chỉ bó hẹp trong container 36rem (576px) như bản cũ.
