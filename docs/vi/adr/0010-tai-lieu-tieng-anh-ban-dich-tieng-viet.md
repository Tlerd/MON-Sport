<!-- vi: translated from docs/en/adr/0010-tai-lieu-tieng-anh-ban-dich-tieng-viet.md sha256:92c3bc7bf010. Edit the English file, then run pnpm docs:vi. -->
# 0010: Tài liệu tiếng Anh cho agent, bản dịch tiếng Việt cho chủ sở hữu

Trạng thái: Đã chấp nhận
Ngày: 2026-12-05
Sửa đổi: 0002

## Bối cảnh

Trước đây, mọi tài liệu trong `docs/` đều viết bằng tiếng Việt. Các agent đọc những tài liệu này ở đầu mỗi bước: intake, các brief, các quy tắc nghiệp vụ và các kế hoạch. Văn bản tiếng Việt tốn nhiều token hơn văn bản cùng nội dung bằng tiếng Anh, nên mỗi bước tốn nhiều token và thời gian đọc hơn.

Chủ sở hữu đọc và kiểm tra tài liệu bằng tiếng Việt. Vào ngày 2026-12-05, chủ sở hữu yêu cầu tách thành hai phần: bản tiếng Anh cho các agent và bản sao tiếng Việt do Hydrogen hoặc Haiku dịch.

## Các phương án

1. **Chỉ giữ tiếng Việt.** Không tốn công chuyển đổi. Các agent tiếp tục tốn chi phí token ở mỗi lần đọc.
2. **Nguồn tiếng Anh trong `docs/en/`, bản dịch tiếng Việt trong `docs/vi/`.** Các agent chỉ đọc và chỉnh sửa `docs/en/`. Một script dịch từng tệp đã thay đổi sang `docs/vi/`. Chi phí: một lượt dịch cho mỗi tài liệu thay đổi, và chủ sở hữu đọc bản dịch máy.
3. **Nguồn tiếng Việt, bản dịch tiếng Anh cho agent.** Chủ sở hữu tiếp tục chỉnh sửa trực tiếp bản nguồn. Rủi ro: agent chỉnh sửa nhầm bản dịch, hoặc làm việc dựa trên một bản dịch đã lỗi thời.

## Quyết định

Chọn phương án 2. Lý do quyết định: các agent chỉnh sửa tài liệu trong hầu hết mọi pull request, nên tệp họ chỉnh sửa phải là bản nguồn. Chủ sở hữu ít khi chỉnh sửa tài liệu, và một agent sẽ chuyển các chỉnh sửa đó sang bản nguồn.

## Hệ quả

- `docs/en/` là bản nguồn. `docs/en/requirements/intake-monsport-v1.md` là nguồn sự thật cho các yêu cầu, thay thế cho tệp tiếng Việt được nêu trong ADR 0002. ADR 0002 vẫn giữ nguyên hiệu lực cho mọi nội dung khác.
- Phiên bản tiếng Anh đầu tiên của mỗi tài liệu là bản dịch từ bản gốc tiếng Việt do Hydrogen (`gemini-4-hydrogen-medium`) thực hiện. Các bản gốc tiếng Việt trở thành những tệp `docs/vi/` đầu tiên.
- `docs/vi/` phản chiếu các tệp Markdown của `docs/en/` theo cùng đường dẫn. Tên tệp giữ nguyên ở cả hai cây thư mục, nên một liên kết hoặc đường dẫn chỉ thay đổi ở phần `en` hoặc `vi`.
- Mỗi tệp `docs/vi/` bắt đầu bằng một dấu chứa mã băm của tệp `docs/en/` tương ứng. `node scripts/docs-vi.mjs --check` chạy trong `pnpm check` và báo lỗi khi một tệp `docs/vi/` bị thiếu, lỗi thời hoặc không có tệp `docs/en/` tương ứng.
- Workflow `pr-gates` chạy cùng kiểm tra đó, vì `ci.yml` bỏ qua job kiểm tra của nó đối với thay đổi chỉ nằm trong `docs/`.
- `pnpm docs:vi` dịch các tệp đã lỗi thời. Lệnh này chạy agy trên Hydrogen thông qua `scripts/agy-run.mjs`. Khi agy thất bại, lệnh chạy Claude Code trên Haiku (`claude-haiku-5-5`). Trình dịch ghi ra bản nháp, nên một lượt chạy thất bại sẽ giữ nguyên tệp `docs/vi/` như cũ.
- `pnpm docs:vi` không bao giờ ghi đè hoặc xóa một tệp `docs/vi/` không có dấu, vì có thể tệp đó do người viết.
- Các tệp không phải Markdown (hình ảnh, bản mẫu HTML) chỉ nằm trong `docs/en/`. Các tệp `docs/vi/` trỏ tới chúng tại đó.
- Khi chủ sở hữu chỉnh sửa một tệp `docs/vi/`, một agent chuyển thay đổi đó sang `docs/en/`, rồi chạy `node scripts/docs-vi.mjs --stamp <path>` để giữ lại văn bản của chủ sở hữu.
- `docs/200lab/` là thư mục cục bộ và không nằm trong git, nên giữ nguyên vị trí hiện tại.
