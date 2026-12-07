<!-- vi: translated from docs/en/adr/2026/10/2026-10-16-0002-nguon-su-that-intake.md sha256:97809814fdd0. Edit the English file, then run pnpm docs:vi. -->
# 0002: Intake là nguồn sự thật cho yêu cầu

Trạng thái: Đã chấp nhận
Ngày: 2026-10-16
Thay thế: 0001

## Bối cảnh

ADR 0001 đã chọn một đặc tả kỹ thuật làm nguồn sự thật. Đặc tả đó được sao chép từ vault. Nó hướng tới ghép trận và thanh toán VietQR, và bao gồm nhiều mục cho v0.3 và v0.4. ADR đó và đặc tả đã bị xóa vào ngày 2026-12-05.

Vào ngày 16/10/2026, bạn đã quyết định làm lại yêu cầu từ đầu. Phiên bản đầu tiên cần phân quyền cho admin, chủ sân và người dùng. Người dùng đặt sân, và chủ sân xác nhận thủ công. Ứng dụng chưa thu tiền. Phiên bản đầu tiên chạy thí điểm tại 3 đơn vị, và sau đó trở thành phiên bản chính thức.

## Các phương án

1. **Chỉnh sửa đặc tả cũ.** Giữ cấu trúc §3–§9. Rủi ro: phần thanh toán, chế độ quorum và điểm uy tín vẫn còn trong tệp và kéo các agent hướng về chúng.
2. **Phỏng vấn lại bằng `ba-kit`, và chỉ dùng tài liệu cũ để tham khảo.** Intake mới chỉ chứa những gì bạn đã trả lời. Chi phí: chúng ta phải viết lại mô hình dữ liệu và API.

## Quyết định

Chọn phương án 2. Lý do cho quyết định: mỗi câu trong intake truy vết được về một câu trả lời của bạn, nên các agent không viết mã dựa trên các quyết định cũ mà bạn đã bỏ.

## Hệ quả

- `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md` là nguồn sự thật cho yêu cầu.
- Các tài liệu yêu cầu tiếp theo (use case, mô hình dữ liệu, API) được viết bằng kỹ năng `ba-docs` từ intake, và nằm trong `docs/en/requirements/`.
- Mỗi brief mới trong `docs/en/briefs/` truy vết về intake.
- Tech stack giữ nguyên: NestJS, React + Vite, PostgreSQL trên Supabase, Prisma 7, Zod.
- ADR 0011 (2026-12-07) chuyển backend từ NestJS và Prisma sang Rust (Axum + SQLx), từng module một.
