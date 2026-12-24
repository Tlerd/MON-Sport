---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/van-hanh/2026/12/2026-12-23-cold-start-and-caching.md sha256:1144c55270c4. Edit the English file, then run pnpm docs:vi. -->

# Mở lần đầu chậm: nguyên nhân, cách xử lý và phần còn thiếu

## Nguyên nhân

Cloud Run dừng mọi instance khi không có ai dùng MONSPORT. Người truy cập tiếp theo phải chờ trong lúc một instance mới khởi động. Thời gian chờ này là cold start.

Ngày 2026-12-23, nhật ký Cloud Run ghi nhận 5 đến 11 giây từ "Starting new instance" đến khi máy chủ sẵn sàng. Phần tốn thời gian nhất là `prisma migrate deploy`. Lệnh này chạy mỗi lần khởi động, kể cả khi không có migration mới.

Trình duyệt cũng tải các tệp web ở lần truy cập đầu tiên.

## Cách xử lý 1: khởi động nhanh hơn (đã xong)

Máy chủ so sánh các thư mục migration với bảng `_prisma_migrations`. Máy chủ chỉ chạy `prisma migrate deploy` khi thiếu một migration, hoặc khi việc so sánh thất bại. Thứ tự vẫn giữ nguyên: các migration chạy xong trước khi máy chủ nhận lưu lượng. Mã nguồn nằm ở `apps/api/src/migrate-if-needed.ts`. Tệp `Dockerfile` bật tính năng này bằng `MIGRATE_ON_START`.

## Cách xử lý 2: bộ nhớ đệm trình duyệt (đã xong)

| Tệp | `Cache-Control` |
|---|---|
| Tệp build có mã hash trong tên (`/assets/`) | `public, max-age=31536000, immutable` |
| `index.html`, `sw.js`, manifest, biểu tượng | `no-cache` (trình duyệt hỏi lại mỗi lần) |
| Phản hồi API | Không đổi. Tình trạng sân trống và dữ liệu cá nhân luôn cập nhật trực tiếp |

Bộ nhớ đệm giúp các lần truy cập sau nhanh hơn. Nó không rút ngắn cold start.

## Cách xử lý 3: luôn bật một instance (làm sau)

Thực hiện bước này khi các sân của chủ sân mở đón khách thật. Cách này loại bỏ cold start khi lưu lượng thấp. Cách này tốn chi phí nên hiện chưa làm.

```powershell
gcloud run services update monsport --region asia-southeast1 --min-instances=1
```

Chi phí ước tính từ 45 USD mỗi tháng với cấu hình hiện tại (1 vCPU, 512 MiB, tính phí theo instance). Với cách tính phí theo yêu cầu (`--cpu-throttling`), chi phí từ 10 USD, nhưng thông báo đẩy có thể đến chậm. Khu vực Singapore có giá cao hơn mức mặc định trên trang bảng giá. Kiểm tra giá trước khi bật: https://cloud.google.com/run/pricing

## Phần còn thiếu: giới hạn tần suất yêu cầu

Chỉ đăng nhập, đăng ký, OTP và kết nối AI có giới hạn số yêu cầu. Tìm kiếm địa điểm và đặt sân chưa có giới hạn chung. Chủ sở hữu chưa quyết định về phần này.

## Vì sao không dùng Nginx

Cloud Run đã làm sẵn reverse proxy, cân bằng tải và xử lý TLS. Đặt Nginx phía trước sẽ lặp lại đúng phần việc đó. Xem xét lại việc này nếu MONSPORT chuyển sang máy chủ riêng (VPS).
