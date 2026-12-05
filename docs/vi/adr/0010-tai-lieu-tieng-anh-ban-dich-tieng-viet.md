<!-- vi: translated from docs/en/adr/0010-tai-lieu-tieng-anh-ban-dich-tieng-viet.md sha256:23671d96de9e. Edit the English file, then run pnpm docs:vi. -->
# 0010: Tài liệu tiếng Anh cho agent, bản dịch tiếng Việt cho chủ sở hữu

Trạng thái: Đã chấp nhận
Ngày: 2026-12-05
Sửa đổi: 0002

## Bối cảnh

Cho đến nay, mọi tài liệu trong `docs/` đều viết bằng tiếng Việt. Các agent đọc những tài liệu này khi bắt đầu mỗi bước: intake, brief, quy tắc nghiệp vụ, và kế hoạch. Văn bản tiếng Việt tốn nhiều token hơn cùng nội dung đó bằng tiếng Anh, nên mỗi bước tốn nhiều token và thời gian đọc hơn.

Chủ sở hữu đọc và kiểm tra các tài liệu bằng tiếng Việt. Ngày 2026-12-05, chủ sở hữu đã yêu cầu tách thành hai phần: tiếng Anh cho các agent, và một bản sao tiếng Việt do Hydrogen hoặc Haiku dịch.

## Các phương án

1. **Chỉ giữ tiếng Việt.** Không tốn công chuyển đổi. Các agent tiếp tục trả chi phí token ở mỗi lần đọc.
2. **Nguồn tiếng Anh trong `docs/en/`, bản dịch tiếng Việt trong `docs/vi/`.** Các agent chỉ đọc và sửa `docs/en/`. Một script dịch từng tệp đã thay đổi sang `docs/vi/`. Chi phí: một lượt chạy dịch cho mỗi tài liệu thay đổi, và chủ sở hữu đọc bản dịch máy.
3. **Nguồn tiếng Việt, bản dịch tiếng Anh cho agent.** Chủ sở hữu tiếp tục sửa tệp nguồn. Rủi ro: một agent sửa nhầm bản dịch, hoặc làm việc trên một bản dịch cũ.

## Quyết định

Chọn phương án 2. Lý do cho quyết định: các agent sửa tài liệu trong hầu hết mọi pull request, nên tệp họ sửa phải là tệp nguồn. Chủ sở hữu ít khi sửa tài liệu, và một agent sẽ chuyển các chỉnh sửa đó sang.

## Hệ quả

- `docs/en/` là nguồn. `docs/en/requirements/intake-monsport-v1.md` là nguồn chân lý cho các yêu cầu, thay thế cho tệp tiếng Việt mà ADR 0002 nêu tên. ADR 0002 vẫn có hiệu lực cho mọi phần khác.
- Phiên bản tiếng Anh đầu tiên của mỗi tài liệu là bản dịch từ bản gốc tiếng Việt do Hydrogen (`gemini-4-hydrogen-medium`) thực hiện. Các bản gốc tiếng Việt trở thành các tệp `docs/vi/` đầu tiên.
- `docs/vi/` phản chiếu các tệp Markdown của `docs/en/` theo cùng đường dẫn. Tên tệp giữ nguyên ở cả hai cây thư mục, nên một liên kết hoặc đường dẫn chỉ thay đổi ở phần `en` hoặc `vi`.
- Mỗi tệp `docs/vi/` bắt đầu bằng một dấu kiểm chứa mã băm của tệp `docs/en/` tương ứng. `node scripts/docs-vi.mjs --check` chạy trong `pnpm check` và báo lỗi khi một tệp `docs/vi/` bị thiếu, bị cũ, hoặc không có tệp `docs/en/` tương ứng.
- `pnpm docs:vi` dịch các tệp đã cũ. Lệnh này chạy agy trên Hydrogen thông qua `scripts/agy-run.mjs`. Khi mọi mô hình agy đều hết hạn mức, lệnh chạy Claude Code trên Haiku (`claude-haiku-5-5`).
- Các tệp không phải Markdown (hình ảnh, bản mẫu HTML) chỉ nằm trong `docs/en/`. Các tệp `docs/vi/` trỏ tới chúng tại đó.
- Khi chủ sở hữu sửa một tệp `docs/vi/`, một agent sẽ chuyển thay đổi đó sang `docs/en/`, rồi chạy `node scripts/docs-vi.mjs --stamp <path>` để giữ lại văn bản của chủ sở hữu.
- `docs/200lab/` là thư mục cục bộ và không nằm trong git, nên nó giữ nguyên vị trí.
