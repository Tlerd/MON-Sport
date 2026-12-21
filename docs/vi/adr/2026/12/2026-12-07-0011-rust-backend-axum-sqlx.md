<!-- vi: translated from docs/en/adr/2026/12/2026-12-07-0011-rust-backend-axum-sqlx.md sha256:65ff92a7076a. Edit the English file, then run pnpm docs:vi. -->
# 0011: Chuyển backend sang Rust (Axum + SQLx) từng mô-đun một

Trạng thái: Đã sửa đổi vào ngày 2026-12-22. Quá trình chuyển đổi toàn bộ đã dừng. Xem "Sửa đổi".
Ngày: 2026-12-07
Sửa đổi: 0002, 0003

## Bối cảnh

Chủ sở hữu đã quyết định vào ngày 2026-12-07 chuyển backend từ NestJS sang Rust (`HUMAN_DECISIONS.md`, dòng 98). Backend trong `apps/api` có 6.336 dòng mã nguồn viết tay trong 15 mô-đun và 12.089 dòng kiểm thử trong 44 tệp kiểm thử. Client Prisma bổ sung thêm khoảng 30.700 dòng được sinh tự động.

Ứng dụng web và PWA di động gọi API thông qua `packages/client`. Chúng lấy hợp đồng API từ các schema Zod trong `packages/shared`. Việc thay đổi backend không được làm hỏng chúng.

Kế hoạch đầy đủ nằm trong `docs/en/design/2026/12/2026-12-07-rust-migration-plan.md`. Mục 10 của kế hoạch đó chứa phần đánh giá của Planner.

## Các phương án

1. **Viết lại backend trong một nhánh.** Chuyển đổi một lần. Rủi ro: nhiều tuần không có bản phát hành, và một thay đổi lớn mà không quy trình đánh giá nào có thể kiểm tra hết.
2. **Strangler: Rust chạy cạnh NestJS trên cùng một cơ sở dữ liệu.** NestJS chuyển tiếp từng tiền tố route đã chuyển đổi sang Rust. Mỗi mô-đun chuyển trong một pull request riêng. Chi phí: hai runtime trong một container trong khi quá trình chuyển đổi diễn ra.
3. **Giữ nguyên NestJS.** Không cần làm gì. Chủ sở hữu muốn Rust, nên phương án này bị loại.

## Quyết định

Chọn phương án 2.

- Stack: Axum 0.8, Tokio, SQLx 0.8 với `rustls`, `argon2`, `utoipa`, và `serde`.
- Một dịch vụ Cloud Run. NestJS vẫn là tiến trình phía trước và chuyển tiếp các tiền tố trong `RUST_ROUTES` tới Rust trên `127.0.0.1:3001`. Một `RUST_ROUTES` rỗng sẽ gửi toàn bộ lưu lượng về lại NestJS.
- Hai tiến trình dùng chung giới hạn 10 kết nối cơ sở dữ liệu cho mỗi thực thể (ADR 0005, `db-f1-micro`).
- Prisma giữ các migration cho đến bước 15. Từ bước 15, `sqlx::migrate!` tiếp quản chúng.
- `packages/shared` vẫn là nguồn duy nhất của hợp đồng API. Các bài kiểm thử trong `harness/contract-parity/` so sánh nó với các kiểu của Rust.
- Giai đoạn thí điểm chuyển `GET /api/health`, `GET /api/venues`, và `GET /api/courts/:id/availability`. Bước 5 đo lường NestJS và Rust trên Cloud Run bằng cùng một kịch bản tải. Chủ sở hữu sau đó quyết định tiếp tục hoặc dừng.

## Hệ quả

- ADR 0002 giữ tài liệu intake làm nguồn chân lý. Dòng stack của nó thay đổi: backend chuyển từ NestJS và Prisma sang Rust, từng mô-đun một.
- ADR 0003 giữ Cloud Run và Cloud SQL. Container chạy `prisma migrate deploy` cho đến bước 15, và sau đó chạy lệnh migrate của Rust.
- `pnpm check` vẫn là lệnh kiểm tra duy nhất. Bước 2 bổ sung `cargo fmt`, `cargo clippy`, và `cargo test` vào lệnh đó, đồng thời mở rộng quy tắc chú thích và quy tắc 300 dòng sang các tệp `.rs`.
- Sandbox agy có thể chặn `cargo`. Khi đó agy coder chỉ chỉnh sửa tệp, còn Planner chạy `pnpm check` và gửi lại các lỗi.
- Khi cổng kiểm tra bước 5 không đạt, chủ sở hữu có thể dừng. Khi đó một pull request sẽ xóa `apps/api-rs` và proxy, và NestJS được giữ lại.
- Các quyết định mở của chủ sở hữu: `HUMAN_DECISIONS.md`, dòng 93 đến 97.

## Sửa đổi (2026-12-22)

Chủ sở hữu đã dừng quá trình chuyển đổi toàn bộ (`HUMAN_DECISIONS.md`, dòng 101). NestJS vẫn là backend. Một endpoint chỉ chuyển sang Rust khi một phép đo cho thấy nó chậm do CPU hoặc bộ nhớ của máy chủ, và chủ sở hữu phê duyệt việc đó. Hiện tại không có endpoint nào đáp ứng quy tắc này. Dữ liệu bước 5 cho thấy cơ sở dữ liệu quyết định thời gian của endpoint được đo. Mã Rust đã gộp vẫn được giữ lại, với proxy tắt. Prisma giữ các migration. Chi tiết: "Thay đổi phạm vi" (Scope change) trong kế hoạch chuyển đổi.
