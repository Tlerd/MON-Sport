<!-- vi: translated from docs/en/adr/2026/12/2026-12-07-0011-rust-backend-axum-sqlx.md sha256:2cba48cfa0c9. Edit the English file, then run pnpm docs:vi. -->
# 0011: Chuyển backend sang Rust (Axum + SQLx) từng module một

Trạng thái: Đã sửa đổi vào ngày 2026-12-22 và 2026-12-24. Quá trình chuyển đổi toàn bộ chạy lại. Xem mục "Sửa đổi (2026-12-24)".
Ngày: 2026-12-07
Sửa đổi cho: 0002, 0003

## Bối cảnh

Chủ sở hữu đã quyết định vào ngày 2026-12-07 chuyển backend từ NestJS sang Rust (`HUMAN_DECISIONS.md`, hàng 98). Backend trong `apps/api` có 6,336 dòng mã nguồn viết tay trong 15 module và 12,089 dòng kiểm thử trong 44 tệp kiểm thử. Prisma client bổ sung khoảng 30,700 dòng mã được tạo tự động.

Ứng dụng web và PWA di động gọi API thông qua `packages/client`. Chúng lấy hợp đồng API từ các schema Zod trong `packages/shared`. Việc thay đổi backend không được làm hỏng chúng.

Kế hoạch đầy đủ nằm trong `docs/en/design/2026/12/2026-12-07-rust-migration-plan.md`. Mục 10 của kế hoạch đó chứa phần đánh giá của Planner.

## Các phương án

1. **Viết lại backend trong một nhánh.** Chuyển đổi một lần. Rủi ro: nhiều tuần không có bản phát hành, và một thay đổi lớn mà không bản đánh giá nào có thể kiểm tra hết.
2. **Strangler: Rust chạy song song với NestJS trên cùng một cơ sở dữ liệu.** NestJS chuyển tiếp từng tiền tố route đã chuyển đổi sang Rust. Mỗi module được chuyển trong pull request riêng. Chi phí: hai runtime trong một container trong khi quá trình chuyển đổi diễn ra.
3. **Giữ nguyên NestJS.** Không cần làm gì. Chủ sở hữu muốn dùng Rust, vì vậy phương án này bị loại.

## Quyết định

Chọn phương án 2.

- Công nghệ sử dụng: Axum 0.8, Tokio, SQLx 0.8 với `rustls`, `argon2`, `utoipa`, và `serde`.
- Một dịch vụ Cloud Run. NestJS giữ vai trò tiến trình phía trước và chuyển tiếp các tiền tố trong `RUST_ROUTES` đến Rust tại `127.0.0.1:3001`. Khi `RUST_ROUTES` rỗng, toàn bộ lưu lượng sẽ quay lại NestJS.
- Hai tiến trình dùng chung giới hạn 10 kết nối cơ sở dữ liệu cho mỗi instance (ADR 0005, `db-f1-micro`).
- Prisma giữ các migration cho đến bước 15. Từ bước 15, `sqlx::migrate!` sẽ tiếp quản chúng.
- `packages/shared` vẫn là nguồn duy nhất của hợp đồng API. Các kiểm thử trong `harness/contract-parity/` đối chiếu nó với các kiểu dữ liệu Rust.
- Giai đoạn thử nghiệm chuyển `GET /api/health`, `GET /api/venues`, và `GET /api/courts/:id/availability`. Bước 5 đo lường NestJS và Rust trên Cloud Run bằng cùng một kịch bản tải. Sau đó chủ sở hữu sẽ quyết định tiếp tục hay dừng lại.

## Hệ quả

- ADR 0002 vẫn giữ tài liệu intake làm nguồn chuẩn. Dòng công nghệ của nó thay đổi: backend chuyển từ NestJS và Prisma sang Rust, từng module một.
- ADR 0003 vẫn giữ Cloud Run và Cloud SQL. Container chạy `prisma migrate deploy` cho đến bước 15, và sau đó chạy lệnh migrate của Rust.
- `pnpm check` vẫn là lệnh kiểm tra duy nhất. Bước 2 bổ sung `cargo fmt`, `cargo clippy`, và `cargo test` vào lệnh này, đồng thời mở rộng quy tắc chú thích và quy tắc 300 dòng cho các tệp `.rs`.
- Sandbox của agy có thể chặn `cargo`. Khi đó agy coder chỉ chỉnh sửa tệp, còn Planner chạy `pnpm check` và gửi lại các lỗi.
- Khi cổng kiểm tra ở bước 5 không đạt, chủ sở hữu có thể dừng lại. Khi đó một pull request sẽ xóa `apps/api-rs` và proxy, và NestJS được giữ nguyên.
- Các quyết định đang mở của chủ sở hữu: `HUMAN_DECISIONS.md`, từ hàng 93 đến 97.

## Sửa đổi (2026-12-22)

Chủ sở hữu đã dừng quá trình chuyển đổi toàn bộ (`HUMAN_DECISIONS.md`, hàng 101). NestJS tiếp tục là backend. Một endpoint chỉ được chuyển sang Rust khi phép đo cho thấy nó chậm do CPU hoặc bộ nhớ máy chủ, và chủ sở hữu phê duyệt. Hiện tại không có endpoint nào đáp ứng quy tắc này. Dữ liệu bước 5 cho thấy cơ sở dữ liệu quyết định thời gian phản hồi của endpoint được đo. Mã Rust đã gộp được giữ lại, với proxy tắt. Prisma giữ các migration. Chi tiết: mục "Scope change" trong kế hoạch chuyển đổi.

Chủ sở hữu đã phê duyệt việc gỡ bỏ mã Rust khỏi `main` vào ngày 2026-12-22 (`HUMAN_DECISIONS.md`, hàng 102). Mã nguồn và proxy được giữ trên nhánh `backup/rust-api-rs`. Docker image, CI, và `pnpm check` không còn build hoặc kiểm thử Rust nữa. Khôi phục từ nhánh đó khi phép đo cho thấy có một endpoint chậm.

## Sửa đổi (2026-12-24)

Chủ sở hữu đã khôi phục quá trình chuyển đổi toàn bộ (`HUMAN_DECISIONS.md`, hàng 104). Sửa đổi này thay thế sửa đổi ngày 2026-12-22. Quyết định gốc áp dụng lại, từ bước 9 của kế hoạch chuyển đổi.

- Mã Rust và proxy được đưa trở lại kho mã. Lúc deploy không đặt `RUST_ROUTES`, nên NestJS phục vụ mọi route.
- CI build Rust với toolchain đã ghim 1.100.0.
- Nhóm Prisma có 6 kết nối, hoặc 3 khi đặt `RUST_ROUTES`. `DB_POOL_MAX` ghi đè cả hai giá trị. Khi route chạy trong Rust, một instance dùng 3 (Prisma) + 2 (health) + 2 (listener) + 2 (Rust) + 1 (Rust health) = 10 kết nối. Đếm lại trước khi tăng `DB_POOL_MAX` hoặc `RUST_POOL_MAX`.
- Trước bước 16, khi gỡ NestJS, giữ NestJS trên nhánh sao lưu hoặc tag.
