---
style: ste80
lang: en
---
<!-- vi: translated from docs/en/adr/2026/10/2026-10-17-0003-google-cloud-run-cloud-sql.md sha256:37048c0f04ff. Edit the English file, then run pnpm docs:vi. -->

# ADR 0003: Chạy bản xem trước trên Google Cloud Run và Cloud SQL

Ngày: 2026-10-17. Trạng thái: đã chấp nhận.

## Bối cảnh

Người dùng muốn đưa ứng dụng lên Google Cloud để chạy bản xem trước. Trước đó, `PROGRESS.md` liệt kê Supabase làm nơi lưu trữ Postgres cho môi trường production, và lựa chọn đó chưa phải là quyết định cuối cùng.

## Quyết định

- Một dịch vụ Cloud Run chạy một image. Image này phục vụ cả API (`/api`) và ứng dụng web đã được build. Do đó, session cookie giữ nguyên cùng một origin và không cần CORS.
- Cloud SQL cho PostgreSQL 18, phiên bản Enterprise, cấu hình máy nhỏ nhất, vùng `asia-southeast1`.
- Secret Manager lưu trữ `DATABASE_URL` và `SESSION_SECRET`.
- Container chạy `prisma migrate deploy` trước khi khởi động máy chủ.
- ADR 0011 (2026-12-07) giữ nguyên điều này cho đến bước 15 của kế hoạch Rust. Sau đó, lệnh migrate của Rust sẽ chạy thay thế.
- CI build image và kiểm thử image đó với Postgres 18 trên mỗi pull request.

## Hệ quả

- Không cần dùng Supabase. Mục đang mở về phiên bản Postgres trên Supabase không còn áp dụng.
- Cloud SQL tính phí theo giờ, ngay cả khi không có yêu cầu nào. Cloud Run có thể co giãn xuống 0 instance.
- Việc chuyển sang nhà cung cấp khác cần một `Dockerfile` chạy được ở nơi khác và một chuỗi kết nối mới. Mã nguồn ứng dụng không thay đổi.
- Trên mỗi lần merge vào `main`, GitHub Actions triển khai lên Cloud Run qua Workload Identity Federation (được thêm ngày 2026-10-17).
