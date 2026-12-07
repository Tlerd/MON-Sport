<!-- vi: translated from docs/en/adr/2026/12/2026-12-07-0011-rust-backend-axum-sqlx.md sha256:18ed06ad8a39. Edit the English file, then run pnpm docs:vi. -->
# 0011: Chuyển backend sang Rust (Axum + SQLx) từng module một

Trạng thái: Đã chấp thuận cho giai đoạn thử nghiệm (bước 1 đến 5). Giai đoạn 2 chờ cổng kiểm soát ở bước 5.
Ngày: 2026-12-07
Sửa đổi: 0002, 0003

## Bối cảnh

Chủ sở hữu đã quyết định vào ngày 2026-12-07 chuyển backend từ NestJS sang Rust (`HUMAN_DECISIONS.md`, dòng 98). Backend trong `apps/api` có 6.336 dòng mã nguồn viết tay trong 15 module và 12.089 dòng kiểm thử trong 44 tệp kiểm thử. Prisma client bổ sung khoảng 30.700 dòng mã được sinh ra.

Ứng dụng web và mobile PWA gọi API thông qua `packages/client`. Chúng lấy hợp đồng API từ các Zod schema trong `packages/shared`. Việc thay đổi backend không được làm hỏng chúng.

Kế hoạch đầy đủ nằm tại `docs/en/design/2026/12/2026-12-07-rust-migration-plan.md`. Mục 10 của kế hoạch đó chứa phần đánh giá của Planner.

## Các phương án

1. **Viết lại backend trong một nhánh.** Chuyển đổi một lần. Rủi ro: nhiều tuần không có bản phát hành, và một thay đổi lớn đến mức không đợt đánh giá nào kiểm tra hết được.
2. **Strangler: Rust chạy song song bên cạnh NestJS trên cùng một cơ sở dữ liệu.** NestJS chuyển tiếp từng tiền tố route đã chuyển đổi sang Rust. Mỗi module được chuyển trong một pull request riêng. Chi phí: hai runtime trong cùng một container trong suốt quá trình chuyển đổi.
3. **Giữ nguyên NestJS.** Không tốn công sức. Chủ sở hữu muốn dùng Rust, vì vậy phương án này bị loại.

## Quyết định

Chọn phương án 2.

- Ngăn xếp công nghệ: Axum 0.8, Tokio, SQLx 0.8 với `rustls`, `argon2`, `utoipa`, và `serde`.
- Một dịch vụ Cloud Run. NestJS giữ vai trò tiến trình phía trước và chuyển tiếp các tiền tố trong `RUST_ROUTES` sang Rust tại `127.0.0.1:3001`. Giá trị `RUST_ROUTES` rỗng sẽ đưa toàn bộ lưu lượng trở lại NestJS.
- Hai tiến trình dùng chung giới hạn 10 kết nối cơ sở dữ liệu cho mỗi phiên bản (ADR 0005, `db-f1-micro`).
- Prisma tiếp tục quản lý các migration cho đến bước 15. Từ bước 15, `sqlx::migrate!` sẽ tiếp quản.
- `packages/shared` vẫn là nguồn duy nhất của hợp đồng API. Các bài kiểm thử trong `harness/contract-parity/` đối chiếu nó với các kiểu dữ liệu Rust.
- Giai đoạn thử nghiệm chuyển `GET /api/health`, `GET /api/venues`, và `GET /api/courts/:id/availability`. Bước 5 đo lường NestJS và Rust trên Cloud Run bằng cùng một kịch bản tải. Sau đó chủ sở hữu quyết định tiếp tục hay dừng lại.

## Hệ quả

- ADR 0002 vẫn giữ tài liệu intake làm nguồn sự thật duy nhất. Dòng ngăn xếp công nghệ trong đó thay đổi: backend chuyển từ NestJS và Prisma sang Rust, từng module một.
- ADR 0003 vẫn giữ Cloud Run và Cloud SQL. Container chạy `prisma migrate deploy` cho đến bước 15, và sau đó chạy lệnh migrate của Rust.
- `pnpm check` vẫn là lệnh kiểm tra duy nhất. Bước 2 bổ sung `cargo fmt`, `cargo clippy`, và `cargo test` vào lệnh này, đồng thời mở rộng quy tắc chú thích và quy tắc 300 dòng cho các tệp `.rs`.
- Sandbox của agy có thể chặn `cargo`. Khi đó agy coder chỉ chỉnh sửa tệp, còn Planner chạy `pnpm check` và gửi lại các lỗi.
- Khi cổng kiểm soát ở bước 5 không đạt, chủ sở hữu có thể dừng lại. Khi đó một pull request sẽ xóa `apps/api-rs` và proxy, và NestJS được giữ nguyên.
- Các quyết định đang chờ chủ sở hữu: `HUMAN_DECISIONS.md`, dòng 93 đến 97.
