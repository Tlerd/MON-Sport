---
style: ste80
lang: en
---
<!-- vi: translated from docs/en/design/2026/12/2026-12-09-rust-pilot-report.md sha256:a0d57b7df1b2. Edit the English file, then run pnpm docs:vi. -->

# Báo cáo thí điểm Rust (Cổng Bước 5)

Kết luận: **Go**. Chủ dự án đã yêu cầu tiếp tục quá trình chuyển đổi vào ngày 08/12/2026.

## Thiết lập

- Ngày: 08/12/2026 (UTC).
- Dịch vụ: dịch vụ Cloud Run riêng tư tạm thời `monsport-rs-pilot`, vùng `asia-southeast1`, 512 MiB. Dịch vụ này đã bị xóa cùng với image của nó.
- Cơ sở dữ liệu: instance Cloud SQL đang chạy thực tế, `db-f1-micro` (CPU dùng chung).
- Mã nguồn: `main` tại `baec36c`. Pool của Rust là 6, giống với pool chính của NestJS.
- Endpoint: `GET /api/courts/:id/availability`.
- Thứ tự: Rust, NestJS, rồi Rust lần nữa, nghỉ 10 phút trước mỗi lần chạy.
- Tải: 300 yêu cầu tuần tự, sau đó 3 phút ở mức 60 yêu cầu đồng thời.

Lần chạy đầu tiên đo Rust ngay sau bài kiểm tra tải của NestJS. Lần đó cho trung vị phía máy chủ là 147 ms đối với Rust. Lần chạy đó không được sử dụng. Một nguyên nhân có thể là cơ sở dữ liệu dùng chung CPU bị giới hạn tài nguyên, nhưng chúng tôi chưa chứng minh điều đó.

## Kết quả

| Chỉ số | NestJS | Rust, lần 1 | Rust, lần 2 |
|---|---|---|---|
| Thời gian máy chủ mỗi yêu cầu, trung vị | 13.3 ms | 13.5 ms | 12.7 ms |
| Thời gian phía client, ấm, p50 | 99 ms | 106 ms | 98 ms |
| Thời gian phía client, ấm, p95 | 111 ms | 119 ms | 111 ms |
| Thông lượng ở mức 60 đồng thời | 158 req/s | 157 req/s | 153 req/s |
| Client p95 ở mức 60 đồng thời | 1.06 s | 1.48 s | 1.26 s |
| Thời gian khởi động container | 8.7 s | 0.12 s | 0.13 s |
| Bộ nhớ (giới hạn 512 MiB) | khoảng 175 đến 205 MiB | khoảng 10 đến 26 MiB | khoảng 20 đến 26 MiB |
| Đỉnh CPU | 0.40 | 0.36 | 0.28 |

Tất cả yêu cầu đều trả về `200`.

## Cổng đánh giá

| Tiêu chí | Mục tiêu | Kết quả |
|---|---|---|
| Bộ nhớ khi rảnh và khi có tải | Tối đa 64 MiB và 128 MiB | Đạt |
| Khởi động nguội | Tối đa 1.0 s | Đạt |
| Lịch trống, khi ấm | Tối đa 25 ms, không chậm hơn NestJS | Đạt về thời gian máy chủ. Client p95 bằng nhau ở lần 2 và cao hơn 7 ms ở lần 1 |
| Kích thước image | Tối đa 80 MB | Chưa đo |
| `pnpm check` trên Windows | Tối đa 150 s | Chưa đo |
| Tốc độ viết mã của agent | Tối đa 2 vòng rà soát | Chưa ghi nhận |

Rust không nhanh hơn trên endpoint này, vì cơ sở dữ liệu quyết định thời gian. Rust kém hơn ở p95 khi chịu tải. Lợi ích đạt được là bộ nhớ và thời gian khởi động.

## Thời gian tiêu tốn ở đâu

Một phép đo thăm dò đã đo 200 yêu cầu bên trong máy chủ. Mỗi yêu cầu chạy hai truy vấn, và SQLx ping kết nối trước mỗi truy vấn.

| Cấu hình | Thời gian cơ sở dữ liệu mỗi yêu cầu, trung vị |
|---|---|
| Mặc định của SQLx (bật `test_before_acquire`) | khoảng 12 ms |
| Tắt `test_before_acquire` | khoảng 5 ms |

## Bước tiếp theo

1. Chỉ ping kết nối sau một khoảng thời gian rảnh dài.
2. Đọc dữ liệu lịch trống bằng một truy vấn.
3. Đo lại.

Thông lượng dừng ở mức gần 155 req/s đối với cả hai máy chủ. Chúng tôi cho rằng CPU dùng chung của cơ sở dữ liệu đặt ra giới hạn này. Một cơ sở dữ liệu lớn hơn sẽ tốn chi phí, nên việc nâng cấp sẽ chờ đến khi có người dùng thực tế.
