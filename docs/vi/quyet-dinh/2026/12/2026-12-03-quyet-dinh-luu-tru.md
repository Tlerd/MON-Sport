<!-- vi: translated from docs/en/quyet-dinh/2026/12/2026-12-03-quyet-dinh-luu-tru.md sha256:1702c037c379. Edit the English file, then run pnpm docs:vi. -->
# Lưu trữ quyết định

Tệp này lưu nguyên văn các dòng của `HUMAN_DECISIONS.md` cùng lời gốc của người dùng. Các brief, ADR và quy tắc dẫn chiếu quyết định theo số thứ tự. Tra số đó tại đây khi `HUMAN_DECISIONS.md` không còn dòng đó hoặc khi cần đọc nguyên văn.

- `HUMAN_DECISIONS.md` chỉ giữ các mục còn chờ người dùng và các quy tắc đang có hiệu lực, viết ngắn gọn.
- Khi một dòng bị dòng mới thay thế, hoặc mặc định của dòng đó đã làm xong và không còn chờ ai, chuyển dòng đó sang đây trong cùng PR. Giữ nguyên số thứ tự. Không xóa.

## Bản chụp đầy đủ tại ngày 03/12/2026

Đây là toàn bộ nội dung trước khi rút gọn. Dòng 67 và 68 đã được thay bằng dòng 81. Dòng 50 chỉ thay phần "agent không tự merge" của dòng 49; phần hoãn release, pre-release và staging vẫn còn hiệu lực. Dòng 53 đã hoàn thành với brief F-035. Phần Argon của dòng 73, 75 và 80 đã được thay bằng dòng 81.
### Đang mở

Cột "Chặn" ghi công việc bị dừng do câu hỏi. "Không" nghĩa là công việc tiếp tục theo mặc định.

| # | Câu hỏi | Mặc định đang chạy | Chặn | Nguồn |
|---|---|---|---|---|
| 1 | Số sân mỗi cơ sở, kích thước sân bóng đá và các thành phố | Dữ liệu demo | Thử nghiệm thật | intake |
| 2 | Ngày thử nghiệm | Chưa chốt | Thử nghiệm thật | intake |
| 3 | Số lượt đặt sân mỗi ngày sau 6 tháng | Chưa chốt | Quy mô hạ tầng | intake |
| 4 | Luật 91/2025 có yêu cầu thêm gì ngoài ô đồng ý và thông báo của F-003 không? Và nội dung cuối cùng của thông báo (`PRIVACY_NOTICE` trong `packages/shared/src/account.ts`). Cần tư vấn pháp lý | Ô đồng ý và thông báo hiện tại | Thử nghiệm thật | F-003 |
| 5 | Bản dùng thử Google Cloud có trở thành môi trường production không (ADR 0003, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`)? Có nên giữ `--no-cpu-throttling` cho Web Push với chi phí cao hơn không (ADR 0005)? | Giữ cờ này | Không | F-014 |
| 6 | Dữ liệu chủ sân có cần sự đồng ý riêng không, hay hợp đồng với cơ sở là đủ? Khi chưa có chức năng xóa tài khoản, admin xóa thủ công theo yêu cầu | Admin xóa thủ công | Không | F-003 |
| 8 | Giới hạn BR-30 có phù hợp cho các cơ sở nơi người chơi dùng chung một Wi-Fi không? Kiểm tra sau tuần thử nghiệm đầu tiên | Giới hạn hiện tại | Không | F-006 |
| 9 | (a) Kết quả tìm kiếm có tự chọn trước sân khi chỉ có một sân khớp không? (b) Việc hủy có thông báo cho bên kia không (UC-14 chưa có sự kiện hủy)? Chủ sân có thể hủy sau giờ bắt đầu không? (c) Người chơi khác có cần số điện thoại của chủ trận không? | (a) không (b) không thông báo, không thể hủy sau giờ bắt đầu (c) không | Không | F-009, F-010, F-012 |
| 10 | Tỷ lệ hết hạn có tính các lượt đặt sân bị hủy sau khi xác nhận không? | Không tính | Không | F-016 |
| 11 | Chọn nhà cung cấp SMS và đăng ký brandname. Hoàn tất các bước trên Google console trong brief F-004, rồi gửi client ID | Chưa chốt | F-004 bước 4 (live), sau đó F-018 (Zalo, OTP qua ZNS) | F-004 |
| 12 | Người chơi (không phải chủ trận) chạm vào thẻ "Trận đã hủy": app nên mở màn hình nào? "Lịch của tôi" hiện không hiển thị các trận đã hủy | Mở "Lịch của tôi" (QA F-023 D-1, mức độ trung bình) | Không | QA F-023 câu hỏi 2 |
| 13 | Chạm vào thông báo có mở màn hình đặt sân hoặc trận cụ thể (`/lich-cua-toi/:id`, `/chu-san/yeu-cau/:id`), hay chỉ mở màn hình danh sách? | Màn hình danh sách. Chuyển sang màn hình chi tiết cần một brief màn hình chủ sân | Không | QA F-023 câu hỏi 1 |
| 14 | Thẻ thông báo trong app có nên hiển thị thời gian nhận (`createdAt`) như trên web không? | Không hiển thị | Không | QA F-023 câu hỏi 3 |
| 15 | Web Push có nên chạy trên app `/app/` không? Việc đăng ký hiện gắn với `sw.js` của web ở phạm vi `/` | Không | Không | brief F-023 |
| 16 | Có cần nút "Xem thêm" khi `unreadCount` vượt quá 50 mục do API trả về không? | Không | Không | brief F-023 |
| 17 | Các mục 4 đến 6 của QA F-020 (đọc `docs/en/qa/2026/10/2026-10-30-F-020-qa.md`) | Mặc định trong tệp QA | Không | QA F-020 |
| 18 | Người dùng chưa tham gia trận có cần thấy các trận "Hết chỗ" trong Sảnh không? | Không. Các trận hết chỗ biến mất khỏi danh sách | Không | QA F-022 câu hỏi 1 |
| 19 | Khi lượt đặt sân "Đã xác nhận" còn ít hơn 6 giờ trước giờ bắt đầu, chủ trận có thể hủy trận không? | Không. App ẩn "Hủy trận" và trỏ về "Lịch của tôi". Máy chủ trả về 409 (BR-11) | Không | QA F-022 câu hỏi 2 |
| 20 | Luồng `mobile-lobby` có được tạo yêu cầu đặt sân thật trên cơ sở thử nghiệm sau mỗi lần deploy không? | Có, trên `VERIFY_VENUE` | Không | QA F-022 câu hỏi 3 |
| 21 | Thẻ trận có được dài hơn 3 dòng không? | Có, 4 dòng | Không | QA F-022 câu hỏi 4 |
| 22 | Chủ sân có tab Sảnh trong app không? | Không có tab. Chủ sân vào qua URL và chỉ xem | Không | QA F-022 câu hỏi 5 |
| 23 | Chủ trận có thấy trận của chính mình trong danh sách Sảnh không? | Có | Không | brief F-022 |
| 24 | Giá mặc định mỗi suất khi tạo trận: 0, hay giá sân chia đều cho các suất? | 0 | Không | brief F-022 |
| 25 | Có nên gửi thông báo đẩy khi có người tham gia hoặc rời trận không? | Không | Không | brief F-022 |
| 27 | Chủ sân và admin có các công cụ MCP (xác nhận đặt sân, đóng sân) không? | Không. Phiên bản đầu chỉ có công cụ cho người dùng | Không | `docs/en/design/2026/11/2026-11-03-ke-hoach-mcp.md` |
| 28 | Khi lượt đặt sân có một trận, bảng từ chối của chủ sân trong app có nên cảnh báo "Trận với N người chơi sẽ bị hủy" không? Cần sửa API | Không cảnh báo | Không | QA F-024 câu hỏi 1 |
| 29 | Chủ sân có nhiều cơ sở có cần thẻ lọc cơ sở trên tab Yêu cầu trong app không? | Không. Một danh sách gộp chung, mỗi thẻ hiển thị tên cơ sở | Không | QA F-024 câu hỏi 2 |
| 30 | Tab Yêu cầu được sắp xếp theo hạn xác nhận (gấp nhất trước) hay theo giờ chơi? | Theo giờ chơi (`startAt` tăng dần) | Không | QA F-024 câu hỏi 3 |
| 31 | Thẻ yêu cầu trong app có được dài 7 dòng không (`DESIGN.md` cho phép tối đa 3)? | Có, 7 dòng theo brief F-024 | Không | QA F-024 câu hỏi 4 |
| 32 | Khi thẻ yêu cầu hiển thị "Hết hạn", hai nút có nên bị vô hiệu hóa không? | Không. Máy chủ trả về 409 và app xóa thẻ đó | Không | QA F-024 câu hỏi 5 |
| 33 | Chủ sân có cần nhập lý do khi từ chối không? Cần thay đổi schema và thông báo | Không | Không | brief F-024 |
| 34 | Mục "Đặt hôm nay" của Lịch sân trong app có cần API lọc theo ngày và cơ sở không? Hiện tại app tải toàn bộ lượt đặt sân của chủ sân và lọc cục bộ | Không. App tự lọc. Xem lại khi biết lượng đặt sân mỗi ngày (mục 3) | Không | QA F-025 câu hỏi 1 |
| 35 | Lưới Lịch sân trong app có cần tách riêng các khung giờ đã đặt (kèm tên khách), khung giờ đã qua và khung giờ trống ngắn hơn 1 giờ không? Cần sửa `SlotRow` | Không tách riêng. Chi tiết nằm trong "Đặt hôm nay" | Không | QA F-025 câu hỏi 2, brief F-025 |
| 36 | `VERIFY_VENUE` trên live có phải là cơ sở thử nghiệm riêng không? Luồng `verify-flow` để lại các lượt đặt sân `CANCELLED`, và tỷ lệ hủy có tính chúng | Đúng, một cơ sở thử nghiệm riêng | Không | QA F-025 câu hỏi 3 |
| 37 | Các thẻ chọn ngày của Lịch sân trong app có cần "Hôm qua" và bộ chọn ngày vượt quá 7 ngày không? | Không. 7 ngày tính từ hôm nay | Không | QA F-025 câu hỏi 4 |
| 38 | Lịch sân trong app có cần tự làm mới mỗi 15 giây không? | Không | Không | QA F-025 câu hỏi 5 |
| 39 | Tab Doanh thu trong app có cần số giờ đã đặt và tỷ lệ lấp đầy theo từng sân không? Cần sửa API, `packages/shared`, web và app | Không. Chỉ tổng theo cơ sở | Không | QA F-026 câu hỏi 1 |
| 40 | Chủ sân có từ 2 cơ sở trở lên có cần tùy chọn "Tất cả cơ sở" với tổng doanh thu không? Cần một API mới | Không. Xem theo từng cơ sở | Không | QA F-026 câu hỏi 2 |
| 41 | Ảnh chụp màn hình trên live từ `verify-flow` có nên che số liệu doanh thu và biểu đồ không? Luồng này mở cơ sở đầu tiên, có thể là cơ sở thật | Che `[data-testid="metric-grid"]` và biểu đồ trên live | Không | QA F-026 câu hỏi 3 |
| 42 | App có cần thẻ "Giờ cao điểm / thấp điểm" như web không? | Không | Không | QA F-026 câu hỏi 4 |
| 43 | Tỷ lệ phần trăm nên làm tròn thành số nguyên, hay một chữ số thập phân như web? | Số nguyên, và "<1%" khi lớn hơn 0 và nhỏ hơn 0.5% | Không | QA F-026 câu hỏi 5 |
| 44 | Giá trong mục "Chưa thanh toán" nên định dạng là "120.000đ" hay "120k"? | "120.000đ" | Không | QA F-026 câu hỏi 6 |
| 45 | Đăng ký bằng số điện thoại và mật khẩu có yêu cầu xác minh OTP không? Cần sửa API, web, app và phát sinh chi phí SMS | Không yêu cầu OTP | Không | QA F-027 câu hỏi 1 |
| 46 | Đăng xuất có cần thu hồi phiên trên máy chủ không? Cookie sao chép vẫn có hiệu lực 30 ngày. Cần lưu phiên hoặc đặt `sessionsValidFrom`, đăng xuất mọi thiết bị | Chỉ xóa cookie | Không | QA F-027 câu hỏi 2 |
| 47 | Thông báo tài khoản bị khóa có cần hướng dẫn bước tiếp theo không? | Đổi thông báo thành "Tài khoản đã bị khóa. Liên hệ quản trị viên MONSPORT" | Không | QA F-027 câu hỏi 3 |
| 48 | Admin đăng nhập trên app có cần nút "Đăng xuất" không? | Thêm nút "Đăng xuất" bên dưới liên kết. Đã làm trong PR "fix: QA defects of F-027" | Không | QA F-027 câu hỏi 4 |
| 51 | Chủ trận có thể đổi chế độ tham gia ("Vào ngay" hoặc "Chủ trận duyệt") sau khi tạo trận không? | Không (BR-49) | Không | F-028 |
| 52 | Trận "Chủ trận duyệt" có tự động duyệt người chơi từng chơi với chủ trận trước đó không? | Không | Không | F-028 |
| 53 | Sảnh trên app có nên ẩn các trận "Chủ trận duyệt" cho đến khi brief cho app sẵn sàng không? Hiện tại chạm "Tham gia trận" trên app gửi yêu cầu, nhưng app chưa hiển thị "Chờ duyệt" | Không ẩn | Không | F-028 |
| 54 | Phê duyệt intake V2 (`proposed`) và thứ tự W1 đến W7 trong `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`. W6 (thanh toán) và W7 (MCP) chưa làm cho đến khi bạn phê duyệt | Agent làm W1 (F-028) trước, theo lệnh "bắt đầu làm việc" ngày 10/11/2026 | Không | V2 |
| 55 | Tên ba trình độ (F-029) | Beginner, Intermediate, Advanced | Không | F-029 |
| 56 | Luồng Google có yêu cầu chọn trình độ khi đăng ký không? | Không | Không | F-029 |
| 57 | Đặt sân định kỳ: bỏ qua và báo các buổi bị trùng, hay hủy cả chuỗi? (F-030) | Bỏ qua và báo | Không | F-030 |
| 58 | Số tuần tối đa cho đặt sân định kỳ (F-030) | 12 | Không | F-030 |
| 59 | Nhân viên có thể hủy lượt đặt sân và đánh dấu đã thanh toán không? (F-031) | Không | Không | F-031 |
| 60 | Quy tắc điểm uy tín và vắng mặt (F-032) | 1 đến 5 sao, hoặc Vắng mặt không có sao. Điểm là trung bình số sao và số lần vắng mặt | Không | F-032 |
| 61 | Ai thấy điểm uy tín? (F-032) | Chỉ chủ trận, trong hàng đợi duyệt | Không | F-032 |
| 69 | Personal access token cho MCP: số lượng tối đa và thời hạn? (F-037) | 5 token đang hoạt động, thời hạn 30 hoặc 90 ngày | Không | F-037 |
| 70 | Có cần lệnh stdio (cầu nối cục bộ) như bước 3 kế hoạch MCP không? Claude Code kết nối trực tiếp tới `/api/mcp` qua HTTP với header `Authorization` | Không làm lệnh stdio | Không | F-037 |
| 71 | Kết nối OAuth cho MCP: số kết nối tối đa và thời hạn token? (F-038) | 10 kết nối đang hoạt động. Access token 1 giờ. Refresh token xoay vòng, hết hạn sau 30 ngày không dùng. Một kết nối sống tối đa 90 ngày | Không | F-038 |
| 72 | Máy chủ ủy quyền chấp nhận `client_id` (CIMD) từ những host nào? (F-038) | Chỉ `claude.ai`. Thêm host qua `OAUTH_CIMD_HOSTS`. Dynamic client registration (DCR) bị tắt | Không | F-038 |
| 76 | Có nên thêm `ANTHROPIC_API_KEY` vào GitHub để chạy vòng lặp Maintain trên workflow `schedule` của GitHub không? | Chạy trên máy dev qua Task Scheduler | Không | `docs/en/design/2026/11/2026-11-10-ke-hoach-maintain.md` |
| 77 | Ngoài email GitHub khi mở một issue `maintain` mới, có nên gửi thông báo qua Telegram không? | Chỉ email GitHub | Không | `docs/en/design/2026/11/2026-11-10-ke-hoach-maintain.md` |
| 78 | Khi nào chuyển `.github/approval-policy.json` từ `observe` sang `enforce`? Ở chế độ `enforce`, các PR sửa harness (mọi đường dẫn trong quy tắc `harness` của tệp chính sách: `.github/`, `.githooks/`, `.claude/`, `.agents/`, `.gemini/`, `scripts/`, `harness/`, `AGENTS.md`, `REVIEW.md`, `package.json`, các tệp `vitest.config`, cấu hình gitleaks, OSV và ZAP) chỉ merge khi chủ repo chạy `node scripts/merge.mjs <n> --human`. Các PR sửa schema, đặt sân, trận đấu, tài chính, đăng nhập, admin, MCP hoặc dữ liệu cá nhân cần marker `rule-review` sạch | `observe`: `merge.mjs` chỉ in `POLICY (observe)`, các agent vẫn tự động merge | Không | issue #323 |

### Việc chỉ người dùng làm được

| Việc | Lý do agent không làm được |
|---|---|
| Chạy `verify-flow` trên live và gửi kết quả | Cần máy và tài khoản của người dùng. Agent không tự đăng nhập vào live bằng mật khẩu. Tài khoản nằm trong `D:/runenv/verify.env` (PR #246). Lệnh: `node .agents/skills/verify-flow/scripts/run.mjs --target live` |
| Đặt `VERIFY_PLAYER2_PHONE` và `VERIFY_PLAYER2_PASSWORD` (một tài khoản `test-` thứ hai) để chạy luồng `lobby-approval` trên live | Luồng không tự động đăng ký tài khoản trên live, vì số điện thoại có thể thuộc về người thật. Đã xong ngày 14/11/2026: cả hai biến đã có trong `D:/runenv/verify.env`, và luồng `lobby-approval` chạy trên live với 0 SKIP. |
| Kiểm thử UC-14 (Web Push) trên thiết bị Android thật. Lần thử ngày 21/10/2026 bị lỗi, đã sửa bởi PR #94 và #101, chưa thử lại | Cần thiết bị thật |
| Đăng nhập lại trên live sau khi deploy bước 2 của F-004 (một khóa mỗi cookie) | Phiên của người dùng |
| Thiết lập tác vụ Task Scheduler `MONSPORT-Maintain` chạy mỗi 30 phút: `node D:\MON-Sport\scripts\maintain.mjs --once` (chọn "Run only when user is logged on") | Cấu hình cố định trên máy người dùng và cần token `gh`/`gcloud` trong keyring của người dùng |

### Đã quyết định

| # | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| 81 | Bỏ hoàn toàn Gemini 4 Argon khỏi quy trình: Google AI Pro không bao gồm Argon, và `agy --model gemini-4-argon-high` lỗi ngay lập tức (không phải lỗi hết hạn mức), nên `agy-run.mjs` dừng chạy thay vì đổi model. Coder: Hydrogen, rồi Claude. Reviewer: Neon, rồi Opus. Các model Gemini dùng chung một hạn mức, nên không có model Gemini dự phòng. `ci-autofix` mặc định dùng `gemini-4-hydrogen-medium`. Steward bỏ lệnh `argon:`. Các phiên Antigravity tự lập kế hoạch dùng Orchestrator (Neon High lập kế hoạch, Hydrogen High thực thi). Headless coder nhận kế hoạch của Claude Code nên vẫn chạy Hydrogen. Thay thế phần Argon của dòng 73, 75, 80. Lời người dùng: "also look into Orchestrator as in the screenshot and adjust the workflow", "remove argon from the workflow completely and continue". | 03/12/2026 | user |
| 80 | Lệnh Steward trên PR bỏ `@agy`: chủ repo viết thẳng tên model ở đầu bình luận, theo sau là `:` hoặc xuống dòng, ví dụ `carbon: review lại` hoặc `hydrogen: sửa lỗi X`. Tên ngắn `hydrogen`, `argon`, `neon`, `carbon` chạy biến thể `-high`; tên đầy đủ `gemini-4-<name>-<level>` chạy đúng biến thể đó. `<model>: stop` dừng steward. Các câu bình thường như "Neon review found …" không phải lệnh. Lời người dùng: "for agy drop @ and write the model name directly at the top, only that change". | 29/11/2026 | user |
| 79 | Các bước nặng (tiền, đồng thời, schema, dữ liệu cá nhân hoặc lỗi khó trong thang sửa lỗi) có thêm một lượt Reviewer trên agy `gemini-4-carbon-high`, chạy song song với lượt Neon trong cùng vòng. Claude Code đối chiếu chéo cả hai kết quả trong lần rà soát cuối. Lời người dùng: "there is also the carbon model on agy to review heavy tasks, if you hit a hard task assign carbon to review and cross-check". | 29/11/2026 | user |
| 75 | Khi Claude hết token tuần (trên 94%), agy không dừng nữa: `agy-run.mjs` bỏ qua mọi model `claude-*` và tiếp tục trên các model Gemini. Phiên agy xử lý cả lập kế hoạch và rà soát cuối. Reviewer vẫn là một phiên agy `--strong-only` mới (Neon, rồi Argon). Lời người dùng: "fix it because when you run out of tokens I have to switch to agy to keep up with the project schedule". | 20/11/2026 | user |
| 74 | Các pull request chỉ sửa tài liệu Markdown cho người đọc (`docs/en/`, `PROGRESS.md`, `COMPLETED.md`, `HUMAN_DECISIONS.md`, `README.md`) bỏ qua agy Reviewer. Claude Code đọc diff và đăng marker rà soát cuối. Code, CI/CD, deploy, bảo mật, `AGENTS.md` và các skill vẫn có Reviewer. Lời người dùng: "only things related to code like ci/cd, deploy, or security need review". | 20/11/2026 | user |
| 73 | agy `gemini-4-neon-high` đóng vai Reviewer (`--strong-only`: Neon, rồi Opus, rồi Argon). Claude Code chỉ viết kế hoạch và rà soát cuối trước khi merge. agy Coder chạy Hydrogen trước Argon. Thử nghiệm: Neon rà soát lại head `adb247f` của PR #290, tìm ra đúng lỗi trung bình mà Opus tìm thấy cộng thêm 2 lỗi trung bình thật (8 phút so với 2 phút). Thay thế thứ tự danh sách ở dòng 68. Lời người dùng: "use agy's neon to review ... prefer hydrogen over argon". | 19/11/2026 | user |
| 7 | Chấp nhận F-004 và mở rộng: "accept F-004 (Add proposal to send OTP code to verify phone number; even if logging in or registering with Gmail, phone number must be verified, or if logging in with Zalo, verify with Zalo)". Tài khoản Google xác minh số điện thoại bằng OTP qua SMS. Tài khoản Zalo xác minh qua Zalo | 23/10/2026 | user |
| 49 | Agent không tự merge. Agent làm việc đến mức pull request đã rà soát với các kiểm tra xanh, kèm các lệnh kiểm thử cục bộ. Người dùng chạy cục bộ, merge nếu thấy ổn, rồi CI/CD deploy. Agent sửa lỗi sau deploy trong một pull request mới. Lời người dùng: "once code and tests pass just create the pull without merging, when I run locally and it looks good I'll merge and wait for ci/cd to see if there are any bugs to fix". Release, pre-release và staging được hoãn cho đến khi người dùng yêu cầu: "save that part for later ... Only add it when I say to use it" | 12/11/2026 | user |
| 50 | Thay thế dòng 49. Agent tự động merge các pull request sẵn sàng bằng `node scripts/merge.mjs <n>`, theo thứ tự merge: kiểm tra xanh và marker rà soát sạch trên head hiện tại. `gh pr merge` vẫn bị chặn. Sau khi merge, agent kiểm tra deploy và dịch vụ live. Lời người dùng: "auto-merge to work through the remaining PRs too, I allow everything"; đã chọn "Allow editing settings". | 13/11/2026 | user |
| 62 | Web bỏ giao diện cũ và theo mẫu trong `docs/en/design/2026/11/2026-11-14-web-ui-v3/` (ADR 0009). App di động giữ `DESIGN.md`. Các nút chưa có tính năng hiển thị "Coming soon". Lời người dùng: "wipe the old UI, use this new UI (web only), for unbuilt features when clicking the button just say coming soon". | 14/11/2026 | user |
| 65 | Web co giãn responsive theo các quy tắc do agent viết trong `docs/en/design/2026/11/2026-11-14-web-responsive.md`. Bỏ quy tắc 390px cũ của `DESIGN.md` cho web và các quy tắc `@media` của mẫu. Câu hỏi cũ: "Web có cần vẫn chạy ở chiều rộng 390px không? Mẫu chỉ thu hẹp đến 720px". Lời người dùng: "Drop all the old rules, use your own rules without depending on the template and write that idea down". | 14/11/2026 | user |
| 67 | agy dùng `gemini-4-hydrogen-high` thay cho `gemini-3.8-flash-high`. Lời người dùng: "currently agy has hydrogen so use it with high effort instead of 3.8". | 14/11/2026 | user |
| 63 | Web mới giữ tên "MONSPORT", không dùng "Ra Sân" từ mẫu. Lời người dùng: "63, 64, 68, keep defaults". | 14/11/2026 | user, F-033 |
| 64 | Web mới dùng "match", "venue" theo intake, không dùng "kèo", "cụm sân" từ mẫu. Lời người dùng: "63, 64, 68, keep defaults". | 14/11/2026 | user, F-033 |
| 66 | Trang đích của chủ sân sau khi đăng nhập là "Tổng quan" (`/chu-san/tong-quan`). Mặc định cũ là "Yêu cầu". Nhân viên vẫn vào "Lịch sân". Lời người dùng: "66 go to Overview page". | 14/11/2026 | user, F-033 |
| 68 | `gemini-4-hydrogen-high` thế đúng vị trí của 3.8 (cuối danh sách) trong `scripts/agy-run.mjs`. Swarm chạy trên Hydrogen. Lời người dùng: "63, 64, 68, keep defaults". | 14/11/2026 | user |
| 10a | "do it the current way": bảng admin vẫn đếm người dùng đã tạo lượt đặt sân `APP`, tham gia trận hoặc làm chủ trận trong tuần. Số lần đăng nhập (`User.lastLoginAt`) chỉ là đề xuất, chỉ làm nếu người dùng đồng ý | 23/10/2026 | user, F-016 |
| 26 | Phê duyệt ADR 0008 (máy chủ MCP cho AI đặt sân và bộ kết nối), cập nhật intake để thêm MCP vào phạm vi. Agent hiểu đây là chỉ dẫn bắt đầu làm MCP khi có thể. Chỉ bước 2 của kế hoạch (tầng công cụ, không xác thực ngoài, không đổi schema) chạy ngay, brief F-036. PAT (bước 3) và OAuth (bước 4) cần brief riêng và `rule-review`. Vẫn mở: GPS (bước 1b) và công cụ cho chủ sân và admin (dòng 27). Lời người dùng: "Start porting the mobile app for W1, do the cleanup, if possible build MCP, run verify-flow." | 16/11/2026 | user, ADR 0008 |

## Lời gốc từ 05/12/2026

| # | Lời chủ sở hữu (nguyên văn, rồi bằng tiếng Anh) | Ngày |
|---|---|---|
| 92 | "chia ra 2 phần là en và vi, và lúc bạn làm việc chỉ đọc en và bản vi dùng hyhorgen hoặc haiku để dịch qua". Bằng tiếng Anh: split the documents into an en part and a vi part. Agents read only en, and Hydrogen or Haiku translates the vi part (ADR 0010) | 05/12/2026 |

## Lời gốc từ 07/12/2026

| # | Lời chủ sở hữu (nguyên văn, rồi bằng tiếng Anh) | Ngày |
|---|---|---|
| 98 | "tôi muốn chuyển BE sang rust", rồi "đọc rồi lên plan trước khi code, dùng agy để lên plan rồi check lại, chú ý limit tuần", rồi "làm bước 1 để theo kế hoạch mới". Bằng tiếng Anh: move the backend to Rust. Read first and plan before code, let agy write the plan and then check it, and watch the weekly limit. Do step 1 of the new plan (ADR 0011) | 07/12/2026 |
| 99 | "các tài liệu trong doc nhớ gom theo folder và đặt theo ngày rồi gom vô folder tháng rồi năm, rồi cụ thể tài liệu đó lại loại gì rồi chia đúng folder". Chủ sở hữu sau đó chọn "type > year > month". Bằng tiếng Anh: group the documents in folders, name each by date, put it in a month folder inside a year folder, and sort it into the folder of its type | 07/12/2026 |

## Lời gốc từ 09/12/2026

| # | Lời chủ sở hữu (nguyên văn, rồi bằng tiếng Anh) | Ngày |
|---|---|---|
| 100 | "thế này đi, gom phần code cũ riêng, rust thì code riêng xong ráp vào là được, không phải thay thế chỗ cũ", rồi "để nestjs vào nhánh cũ không xóa là ok, lỡ có backup". Bằng tiếng Anh: keep the old code apart, write Rust apart and plug it in. Keep NestJS on an old branch as a backup and do not delete it | 09/12/2026 |

## Dòng đã đóng chuyển sang ngày 09/12/2026

Dòng 97 đã xong: service `monsport-rs-pilot` đã được đo và xóa vào ngày 08/12/2026.

| # | Câu hỏi | Mặc định đang chạy | Chặn | Nguồn |
|---|---|---|---|---|
| 97 | Cho tạo tạm service riêng tư `monsport-rs-pilot` (`--no-allow-unauthenticated`) ở bước 5 để đo cold start và RAM của Rust, rồi xóa trong tuần đó? | Có | Bước 5 | ADR 0011 |

## Lưu trữ ngày 22/12/2026 (dòng 101 thay)

Lời gốc: "Giờ chỉ cần thay đổi rust chỗ lâu thôi, kế hoạch thay đổi nha".

| 93 | Làm bản thử Rust (bước 1 đến 5 của kế hoạch Rust) trước brief F-045, hay làm F-045 trước? | Bản thử Rust trước, trừ khi đã có ngày thử nghiệm thật (dòng 2) | Không | ADR 0011 |
| 94 | Sau khi bỏ NestJS (bước 16), giữ tên `apps/api-rs` hay đổi lại thành `apps/api`? | Dùng `apps/api-rs` khi chạy song song, đổi lại `apps/api` ở bước 16 | Không | ADR 0011 |
| 95 | Sau bước 16, `packages/shared` vẫn viết tay (có test đối chiếu với Rust), hay sinh kiểu TypeScript từ OpenAPI của Rust? | Viết tay, có test đối chiếu trong `harness/contract-parity/` | Không | ADR 0011 |
| 96 | Hạ Cloud Run từ `--memory=512Mi` xuống `--memory=256Mi` sau khi chỉ còn Rust (bước 15)? | Hạ, nếu số đo ở bước 5 cho RSS `<= 128 MiB` khi có tải | Bước 15 | ADR 0011 |
| 100 | Không xóa hẳn NestJS. Ở bước 16, giữ code cũ trên nhánh `archive/nestjs-api` kèm tag để làm backup, rồi mới gỡ khỏi `main`. Code Rust nằm riêng, ráp với NestJS qua proxy | 09/12/2026 |
| 98 | Chuyển backend sang Rust (Axum + SQLx) theo cách strangler: Rust chạy cạnh NestJS trên cùng database, chuyển từng module. Làm bản thử (bước 1 đến 5) trước, rồi xét cổng đi tiếp hay dừng (ADR 0011) | 07/12/2026 |
