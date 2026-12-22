<!-- vi: translated from docs/en/quyet-dinh/2026/12/2026-12-03-quyet-dinh-luu-tru.md sha256:41aec650b56f. Edit the English file, then run pnpm docs:vi. -->
# Lưu trữ quyết định

Tệp này giữ nguyên văn các dòng của `HUMAN_DECISIONS.md`, kèm theo lời của người dùng. Các brief, ADR và quy tắc dẫn chiếu đến một quyết định bằng số thứ tự. Tra cứu số đó tại đây khi `HUMAN_DECISIONS.md` không còn dòng đó, hoặc khi bạn cần nguyên văn câu chữ.

- `HUMAN_DECISIONS.md` chỉ giữ các mục vẫn đang chờ người dùng và các quy tắc hiện đang có hiệu lực, được viết ngắn gọn.
- Khi một dòng được thay thế bằng dòng mới, hoặc mặc định của nó đã hoàn thành và không còn chờ ai nữa, hãy chuyển dòng đó sang đây trong cùng một PR. Giữ nguyên số thứ tự. Không xóa bỏ.

## Bản chụp đầy đủ tính đến ngày 03/12/2026

Đây là toàn bộ nội dung trước khi rút gọn. Các dòng 67 và 68 đã được thay thế bằng dòng 81. Dòng 50 chỉ thay thế phần "agent không merge" của dòng 49; phần hoãn release, pre-release và staging vẫn có hiệu lực. Dòng 53 đã hoàn thành với brief F-035. Phần Argon của các dòng 73, 75 và 80 đã được thay thế bằng dòng 81.
### Đang mở

Cột "Chặn" liệt kê công việc bị dừng bởi câu hỏi. "Không" nghĩa là công việc tiếp tục dùng mặc định.

| # | Câu hỏi | Mặc định hiện tại | Chặn | Nguồn |
|---|---|---|---|---|
| 1 | Số lượng sân mỗi địa điểm, kích thước sân bóng và các thành phố | Dữ liệu mẫu | Thử nghiệm thực tế | intake |
| 2 | Ngày thử nghiệm thực tế | Chưa đặt | Thử nghiệm thực tế | intake |
| 3 | Số lượt đặt sân mỗi ngày sau 6 tháng | Chưa đặt | Tính toán hạ tầng | intake |
| 4 | Luật 91/2025 có yêu cầu gì thêm ngoài ô chọn đồng ý và thông báo của F-003 không? Và nội dung cuối cùng của thông báo (`PRIVACY_NOTICE` trong `packages/shared/src/account.ts`). Cần tư vấn pháp lý | Ô chọn đồng ý và thông báo hiện tại | Thử nghiệm thực tế | F-003 |
| 5 | Bản dùng thử Google Cloud có trở thành môi trường production không (ADR 0003, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`)? Có nên giữ `--no-cpu-throttling` cho Web Push với chi phí cao hơn không (ADR 0005)? | Giữ cờ này | Không | F-014 |
| 6 | Dữ liệu chủ sân có cần sự đồng ý riêng không, hay hợp đồng với địa điểm là đủ? Khi chưa có chức năng xóa tài khoản, admin xóa thủ công theo yêu cầu | Admin xóa thủ công | Không | F-003 |
| 8 | Giới hạn BR-30 có phù hợp với các địa điểm nơi người chơi dùng chung một Wi-Fi không? Kiểm tra sau tuần thử nghiệm thực tế đầu tiên | Giới hạn hiện tại | Không | F-006 |
| 9 | (a) Kết quả tìm kiếm có tự động chọn sẵn sân khi chỉ có một sân khớp không? (b) Việc hủy có thông báo cho bên kia không (UC-14 chưa có sự kiện hủy)? Chủ sân có thể hủy sau giờ bắt đầu không? (c) Người chơi khác có cần số điện thoại của chủ trận không? | (a) không (b) không thông báo, không thể hủy sau giờ bắt đầu (c) không | Không | F-009, F-010, F-012 |
| 10 | Tỷ lệ hết hạn có tính các lượt đặt sân bị hủy sau khi xác nhận không? | Không tính | Không | F-016 |
| 11 | Chọn nhà cung cấp SMS và đăng ký brandname. Hoàn tất các bước trên Google console trong brief F-004, rồi gửi client ID | Chưa đặt | F-004 bước 4 (live), sau đó là F-018 (Zalo, OTP qua ZNS) | F-004 |
| 12 | Một người chơi (không phải chủ trận) chạm vào thẻ "Trận đã hủy": app nên mở màn hình nào? "Lịch của tôi" hiện chưa hiển thị các trận đã hủy | Mở "Lịch của tôi" (QA F-023 D-1, mức độ trung bình) | Không | QA F-023 câu hỏi 2 |
| 13 | Chạm vào thông báo sẽ mở màn hình chi tiết đặt sân hoặc trận (`/lich-cua-toi/:id`, `/chu-san/yeu-cau/:id`), hay chỉ mở màn hình danh sách? | Màn hình danh sách. Chuyển sang màn hình chi tiết cần một brief màn hình chủ sân | Không | QA F-023 câu hỏi 1 |
| 14 | Thẻ thông báo trong app có nên hiển thị thời gian nhận (`createdAt`) như trên web không? | Không hiển thị | Không | QA F-023 câu hỏi 3 |
| 15 | Web Push có nên chạy trên app `/app/` không? Việc đăng ký hiện đang gắn với `sw.js` của web ở phạm vi `/` | Không | Không | brief F-023 |
| 16 | Có cần nút "Xem thêm" khi `unreadCount` vượt quá 50 mục do API trả về không? | Không | Không | brief F-023 |
| 17 | Các mục 4 đến 6 của QA F-020 (đọc `docs/en/qa/2026/10/2026-10-30-F-020-qa.md`) | Các mặc định trong tệp QA | Không | QA F-020 |
| 18 | Người dùng chưa tham gia trận có cần thấy các trận "Đầy" trong Sảnh không? | Không. Trận đầy sẽ biến mất khỏi bảng tin | Không | QA F-022 câu hỏi 1 |
| 19 | Khi lượt đặt sân "Đã xác nhận" còn dưới 6 giờ trước giờ bắt đầu, chủ trận có thể hủy trận không? | Không. App ẩn "Hủy trận" và trỏ sang "Lịch của tôi". Server trả về 409 (BR-11) | Không | QA F-022 câu hỏi 2 |
| 20 | Luồng `mobile-lobby` có được tạo yêu cầu đặt sân thật trên địa điểm thử nghiệm sau mỗi lần deploy không? | Có, trên `VERIFY_VENUE` | Không | QA F-022 câu hỏi 3 |
| 21 | Thẻ trận có được dài hơn 3 dòng không? | Có, 4 dòng | Không | QA F-022 câu hỏi 4 |
| 22 | Chủ sân có tab Sảnh trong app không? | Không có tab. Chủ sân vào qua URL và chỉ xem | Không | QA F-022 câu hỏi 5 |
| 23 | Chủ trận có thấy trận của chính mình trong bảng tin Sảnh không? | Có | Không | brief F-022 |
| 24 | Giá mặc định mỗi suất khi tạo trận: 0, hay giá sân chia đều cho các suất? | 0 | Không | brief F-022 |
| 25 | Có nên gửi thông báo đẩy khi có người tham gia hoặc rời trận không? | Không | Không | brief F-022 |
| 27 | Chủ sân và admin có các công cụ MCP (xác nhận đặt sân, đóng sân) không? | Không. Phiên bản đầu chỉ có công cụ cho người dùng | Không | `docs/en/design/2026/11/2026-11-03-ke-hoach-mcp.md` |
| 28 | Khi lượt đặt sân có một trận, bảng từ chối của chủ sân trong app có nên cảnh báo "Trận có N người chơi sẽ bị hủy" không? Yêu cầu thay đổi API | Không cảnh báo | Không | QA F-024 câu hỏi 1 |
| 29 | Chủ sân có nhiều địa điểm có cần các thẻ lọc địa điểm trên tab Yêu cầu trong app không? | Không. Một danh sách gộp chung, mỗi thẻ hiển thị tên địa điểm | Không | QA F-024 câu hỏi 2 |
| 30 | Tab Yêu cầu sắp xếp theo hạn chót xác nhận (gấp nhất trước) hay theo giờ chơi? | Theo giờ chơi (`startAt` tăng dần) | Không | QA F-024 câu hỏi 3 |
| 31 | Thẻ yêu cầu trong app có được dài 7 dòng không (`DESIGN.md` chỉ cho phép tối đa 3)? | Có, 7 dòng theo brief F-024 | Không | QA F-024 câu hỏi 4 |
| 32 | Khi thẻ yêu cầu hiển thị "Hết hạn", hai nút có nên bị vô hiệu hóa không? | Không. Server trả về 409 và app xóa thẻ đó | Không | QA F-024 câu hỏi 5 |
| 33 | Chủ sân có cần nhập lý do khi từ chối không? Yêu cầu thay đổi schema và thông báo | Không | Không | brief F-024 |
| 34 | Mục "Lịch đặt hôm nay" của Lịch sân trong app có cần API lọc theo ngày và địa điểm không? Hiện tại app lấy toàn bộ lượt đặt sân của chủ sân và lọc ở phía máy khách | Không. App tự lọc. Xem xét lại khi biết lượng đặt sân mỗi ngày (mục 3) | Không | QA F-025 câu hỏi 1 |
| 35 | Lưới Lịch sân trong app có cần tách các khung giờ đã đặt (kèm tên khách), khung giờ đã qua và khung giờ trống ngắn hơn 1 giờ không? Yêu cầu thay đổi `SlotRow` | Không tách. Chi tiết nằm trong "Lịch đặt hôm nay" | Không | QA F-025 câu hỏi 2, brief F-025 |
| 36 | `VERIFY_VENUE` trên live có phải là địa điểm thử nghiệm chuyên biệt không? Luồng `verify-flow` để lại các lượt đặt sân `CANCELLED`, và tỷ lệ hủy có tính chúng | Có, là địa điểm thử nghiệm chuyên biệt | Không | QA F-025 câu hỏi 3 |
| 37 | Các thẻ ngày của Lịch sân trong app có cần "Hôm qua" và bộ chọn ngày vượt quá 7 ngày không? | Không. 7 ngày tính từ hôm nay | Không | QA F-025 câu hỏi 4 |
| 38 | Lịch sân trong app có cần tự động làm mới mỗi 15 giây không? | Không | Không | QA F-025 câu hỏi 5 |
| 39 | Tab Doanh thu trong app có cần số giờ đã đặt và tỷ lệ lấp đầy theo từng sân không? Yêu cầu thay đổi API, `packages/shared`, web và app | Không. Chỉ tổng theo địa điểm | Không | QA F-026 câu hỏi 1 |
| 40 | Chủ sân có từ 2 địa điểm trở lên có cần tùy chọn "Tất cả địa điểm" kèm tổng doanh thu không? Yêu cầu một API mới | Không. Xem theo từng địa điểm | Không | QA F-026 câu hỏi 2 |
| 41 | Ảnh chụp màn hình trên live từ `verify-flow` có nên che số liệu doanh thu và biểu đồ không? Luồng mở địa điểm đầu tiên, có thể là địa điểm thật | Che `[data-testid="metric-grid"]` và biểu đồ trên live | Không | QA F-026 câu hỏi 3 |
| 42 | App có cần thẻ "Giờ cao điểm / thấp điểm" như web không? | Không | Không | QA F-026 câu hỏi 4 |
| 43 | Phần trăm nên làm tròn thành số nguyên, hay một chữ số thập phân như web? | Số nguyên, và "<1%" khi lớn hơn 0 và nhỏ hơn 0.5% | Không | QA F-026 câu hỏi 5 |
| 44 | Giá trong mục "Chưa thanh toán" nên định dạng là "120.000đ" hay "120k"? | "120.000đ" | Không | QA F-026 câu hỏi 6 |
| 45 | Đăng ký bằng số điện thoại và mật khẩu có yêu cầu xác minh OTP không? Yêu cầu thay đổi API, web, app và phát sinh chi phí SMS | Không yêu cầu OTP | Không | QA F-027 câu hỏi 1 |
| 46 | Đăng xuất có cần thu hồi phiên trên server không? Cookie đã sao chép vẫn có hiệu lực trong 30 ngày. Yêu cầu lưu phiên hoặc đặt `sessionsValidFrom`, đăng xuất mọi thiết bị | Chỉ xóa cookie | Không | QA F-027 câu hỏi 2 |
| 47 | Thông báo tài khoản bị khóa có cần hướng dẫn bước tiếp theo không? | Đổi thông báo thành "Tài khoản đã bị khóa. Liên hệ admin MONSPORT" | Không | QA F-027 câu hỏi 3 |
| 48 | Admin đăng nhập trên app có cần nút "Đăng xuất" không? | Thêm nút "Đăng xuất" bên dưới liên kết. Đã xong trong PR "fix: QA defects of F-027" | Không | QA F-027 câu hỏi 4 |
| 51 | Chủ trận có thể đổi chế độ tham gia ("Vào ngay" hoặc "Chủ trận duyệt") sau khi tạo trận không? | Không (BR-49) | Không | F-028 |
| 52 | Trận "Chủ trận duyệt" có tự động duyệt những người chơi đã từng chơi với chủ trận trước đó không? | Không | Không | F-028 |
| 53 | Sảnh trên app có nên ẩn các trận "Chủ trận duyệt" cho đến khi brief cho app sẵn sàng không? Hiện tại chạm "Tham gia trận" trên app gửi yêu cầu, nhưng app chưa hiển thị "Chờ duyệt" | Không ẩn | Không | F-028 |
| 54 | Phê duyệt intake V2 (`proposed`) và thứ tự W1 đến W7 trong `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`. W6 (thanh toán) và W7 (MCP) chưa được xây dựng cho đến khi bạn phê duyệt | Agent xây dựng W1 (F-028) trước, theo chỉ thị "bắt đầu làm việc" ngày 10/11/2026 | Không | V2 |
| 55 | Tên của ba mức trình độ (F-029) | Mới chơi, Trung bình, Nâng cao | Không | F-029 |
| 56 | Luồng Google có yêu cầu chọn mức trình độ khi đăng ký không? | Không | Không | F-029 |
| 57 | Đặt sân định kỳ: bỏ qua và báo cáo các buổi bị trùng, hay hủy cả chuỗi? (F-030) | Bỏ qua và báo cáo | Không | F-030 |
| 58 | Số tuần tối đa cho đặt sân định kỳ (F-030) | 12 | Không | F-030 |
| 59 | Nhân viên có thể hủy lượt đặt sân và đánh dấu đã thanh toán không? (F-031) | Không | Không | F-031 |
| 60 | Quy tắc cho điểm uy tín và vắng mặt (F-032) | 1 đến 5 sao, hoặc Vắng mặt không có sao. Điểm là trung bình số sao và số lần vắng mặt | Không | F-032 |
| 61 | Ai thấy điểm uy tín? (F-032) | Chỉ chủ trận, trong hàng đợi duyệt | Không | F-032 |
| 69 | Token truy cập cá nhân cho MCP: số lượng tối đa và thời hạn? (F-037) | 5 token đang hoạt động, hết hạn sau 30 hoặc 90 ngày | Không | F-037 |
| 70 | Có cần lệnh stdio (cầu nối cục bộ) như trong bước 3 kế hoạch MCP không? Claude Code kết nối trực tiếp tới `/api/mcp` qua HTTP với header `Authorization` | Không xây dựng lệnh stdio | Không | F-037 |
| 71 | Kết nối OAuth cho MCP: số kết nối tối đa và thời gian sống của token? (F-038) | 10 kết nối đang hoạt động. Access token 1 giờ. Refresh token xoay vòng, hết hạn sau 30 ngày không dùng. Một kết nối tồn tại tối đa 90 ngày | Không | F-038 |
| 72 | Máy chủ ủy quyền chấp nhận `client_id` (CIMD) từ những host nào? (F-038) | Chỉ `claude.ai`. Thêm host qua `OAUTH_CIMD_HOSTS`. Đăng ký client động (DCR) bị tắt | Không | F-038 |
| 76 | Có nên thêm `ANTHROPIC_API_KEY` vào GitHub để chạy vòng lặp Maintain trên workflow `schedule` của GitHub không? | Chạy trên máy dev qua Task Scheduler | Không | `docs/en/design/2026/11/2026-11-10-ke-hoach-maintain.md` |
| 77 | Ngoài email GitHub khi mở một issue `maintain` mới, có nên gửi thông báo qua Telegram không? | Chỉ email GitHub | Không | `docs/en/design/2026/11/2026-11-10-ke-hoach-maintain.md` |
| 78 | Khi nào chuyển `.github/approval-policy.json` từ `observe` sang `enforce`? Ở chế độ `enforce`, các PR thay đổi harness (tất cả đường dẫn trong quy tắc `harness` của tệp chính sách: `.github/`, `.githooks/`, `.claude/`, `.agents/`, `.gemini/`, `scripts/`, `harness/`, `AGENTS.md`, `REVIEW.md`, `package.json`, các tệp `vitest.config`, cấu hình gitleaks, OSV và ZAP) chỉ được merge khi chủ repo chạy `node scripts/merge.mjs <n> --human`. Các PR thay đổi schema, đặt sân, trận, tài chính, đăng nhập, admin, MCP hoặc dữ liệu cá nhân cần dấu `rule-review` sạch | `observe`: `merge.mjs` chỉ in `POLICY (observe)`, các agent vẫn tự động merge | Không | issue #323 |

### Việc chỉ người dùng làm được

| Việc | Lý do agent không làm được |
|---|---|
| Chạy `verify-flow` trên live và gửi kết quả | Cần máy và tài khoản của người dùng. Agent không tự đăng nhập vào live bằng mật khẩu. Tài khoản nằm trong `D:/runenv/verify.env` (PR #246). Lệnh: `node .agents/skills/verify-flow/scripts/run.mjs --target live` |
| Đặt `VERIFY_PLAYER2_PHONE` và `VERIFY_PLAYER2_PASSWORD` (tài khoản `test-` thứ hai) để chạy luồng `lobby-approval` trên live | Luồng không tự động đăng ký tài khoản trên live, vì số điện thoại có thể thuộc về người thật. Đã xong ngày 14/11/2026: cả hai biến đã có trong `D:/runenv/verify.env`, và luồng `lobby-approval` chạy trên live với 0 SKIP. |
| Kiểm tra UC-14 (Web Push) trên thiết bị Android thật. Lần thử ngày 21/10/2026 thất bại, đã sửa bởi PR #94 và #101, chưa thử lại | Cần thiết bị thật |
| Đăng nhập lại trên live sau lần deploy bước 2 của F-004 (một khóa cho mỗi cookie) | Phiên của người dùng |
| Thiết lập tác vụ Task Scheduler `MONSPORT-Maintain` để chạy mỗi 30 phút: `node D:\MON-Sport\scripts\maintain.mjs --once` (chọn "Run only when user is logged on") | Cấu hình bền vững trên máy người dùng và yêu cầu token `gh`/`gcloud` trong keyring của người dùng |

### Đã quyết định

| # | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| 81 | Loại bỏ hoàn toàn Gemini 4 Argon khỏi quy trình làm việc: Google AI Pro không bao gồm Argon, và `agy --model gemini-4-argon-high` thất bại ngay lập tức (không phải lỗi quota), nên `agy-run.mjs` dừng lượt chạy thay vì chuyển model. Coder: Hydrogen, sau đó là Claude. Reviewer: Neon, sau đó là Opus. Các model Gemini dùng chung một quota, nên không có model Gemini dự phòng. `ci-autofix` mặc định là `gemini-4-hydrogen-medium`. Steward bỏ lệnh `argon:`. Các phiên Antigravity tự lập kế hoạch dùng Orchestrator (Neon High lập kế hoạch, Hydrogen High thực thi). Headless coder nhận kế hoạch của Claude Code nên vẫn chạy Hydrogen. Thay thế phần Argon của các dòng 73, 75, 80. Lời của người dùng: "also look into Orchestrator as in the screenshot and adjust the workflow", "remove argon from the workflow completely and continue". | 03/12/2026 | người dùng |
| 80 | Lệnh cho steward trên PR bỏ `@agy`: chủ repo viết thẳng tên model ở đầu bình luận, theo sau là `:` hoặc xuống dòng, ví dụ `carbon: review lại` hoặc `hydrogen: sửa lỗi X`. Tên ngắn `hydrogen`, `argon`, `neon`, `carbon` chạy biến thể `-high`; tên đầy đủ `gemini-4-<name>-<level>` chạy đúng biến thể đó. `<model>: stop` dừng steward. Các câu bình thường như "Neon review found …" không phải là lệnh. Lời của người dùng: "for agy drop @ and write the model name directly at the top, only that change". | 29/11/2026 | người dùng |
| 79 | Các bước nặng (tiền bạc, đồng thời, schema, dữ liệu cá nhân, hoặc lỗi khó trong thang sửa lỗi) có thêm một lượt Reviewer trên agy `gemini-4-carbon-high`, chạy song song với lượt Neon trong cùng một vòng. Claude Code đối chiếu chéo cả hai kết quả trong lần review cuối. Lời của người dùng: "there is also the carbon model on agy to review heavy tasks, if you hit a hard task assign carbon to review and cross-check". | 29/11/2026 | người dùng |
| 75 | Khi Claude hết token hàng tuần (trên 94%), agy không còn dừng lại nữa: `agy-run.mjs` bỏ qua tất cả các model `claude-*` và tiếp tục trên các model Gemini. Phiên agy xử lý cả việc lập kế hoạch và review cuối. Reviewer vẫn là một phiên agy `--strong-only` mới (Neon, sau đó là Argon). Lời của người dùng: "fix it because when you run out of tokens I have to switch to agy to keep up with the project schedule". | 20/11/2026 | người dùng |
| 74 | Các pull request chỉ thay đổi tài liệu Markdown cho người đọc (`docs/en/`, `PROGRESS.md`, `COMPLETED.md`, `HUMAN_DECISIONS.md`, `README.md`) bỏ qua agy Reviewer. Claude Code đọc diff và đăng dấu review cuối. Code, CI/CD, deploy, bảo mật, `AGENTS.md` và các skill vẫn có Reviewer. Lời của người dùng: "only things related to code like ci/cd, deploy, or security need review". | 20/11/2026 | người dùng |
| 73 | agy `gemini-4-neon-high` đóng vai trò Reviewer (`--strong-only`: Neon, sau đó là Opus, sau đó là Argon). Claude Code chỉ viết kế hoạch và đưa ra review cuối trước khi merge. agy Coder chạy Hydrogen trước Argon. Thử nghiệm: Neon review lại head `adb247f` của PR #290, tìm ra đúng lỗi mức trung bình mà Opus tìm thấy cộng thêm 2 lỗi mức trung bình thật (8 phút so với 2 phút). Thay thế thứ tự danh sách ở dòng 68. Lời của người dùng: "use agy's neon to review ... prefer hydrogen over argon". | 19/11/2026 | người dùng |
| 7 | Chấp nhận F-004 và mở rộng: "accept F-004 (Add proposal to send OTP code to verify phone number; even if logging in or registering with Gmail, phone number must be verified, or if logging in with Zalo, verify with Zalo)". Tài khoản Google xác minh số điện thoại bằng OTP qua SMS. Tài khoản Zalo xác minh qua Zalo | 23/10/2026 | người dùng |
| 49 | Agent không merge. Agent làm việc đến khi có pull request đã review với các kiểm tra xanh, kèm theo các lệnh kiểm tra cục bộ. Người dùng chạy cục bộ, merge nếu thấy ổn, rồi CI/CD sẽ deploy. Agent sửa các lỗi sau deploy trong một pull request mới. Lời của người dùng: "once code and tests pass just create the pull without merging, when I run locally and it looks good I'll merge and wait for ci/cd to see if there are any bugs to fix". Release, pre-release và staging được hoãn lại cho đến khi người dùng yêu cầu: "save that part for later ... Only add it when I say to use it" | 12/11/2026 | người dùng |
| 50 | Thay thế dòng 49. Agent tự động merge các pull request đã sẵn sàng bằng `node scripts/merge.mjs <n>`, theo thứ tự merge: kiểm tra xanh và dấu review sạch trên head hiện tại. `gh pr merge` vẫn bị chặn. Sau khi merge, agent kiểm tra deploy và dịch vụ live. Lời của người dùng: "auto-merge to work through the remaining PRs too, I allow everything"; đã chọn "Allow editing settings". | 13/11/2026 | người dùng |
| 62 | Web bỏ giao diện cũ và theo mẫu trong `docs/en/design/2026/11/2026-11-14-web-ui-v3/` (ADR 0009). App di động giữ nguyên `DESIGN.md`. Các nút chưa có tính năng hiển thị "Sắp ra mắt". Lời của người dùng: "wipe the old UI, use this new UI (web only), for unbuilt features when clicking the button just say coming soon". | 14/11/2026 | người dùng |
| 65 | Web co giãn đáp ứng theo các quy tắc do agent viết trong `docs/en/design/2026/11/2026-11-14-web-responsive.md`. Bỏ quy tắc 390px cũ của `DESIGN.md` cho web và các quy tắc `@media` của mẫu. Câu hỏi cũ: "Must web still work at 390px width? The template only narrows to 720px". Lời của người dùng: "Drop all the old rules, use your own rules without depending on the template and write that idea down". | 14/11/2026 | người dùng |
| 67 | agy dùng `gemini-4-hydrogen-high` thay cho `gemini-3.8-flash-high`. Lời của người dùng: "currently agy has hydrogen so use it with high effort instead of 3.8". | 14/11/2026 | người dùng |
| 63 | Web mới giữ tên "MONSPORT", không dùng "Ra Sân" từ mẫu. Lời của người dùng: "63, 64, 68, keep defaults". | 14/11/2026 | người dùng, F-033 |
| 64 | Web mới dùng "match", "venue" theo intake, không dùng "kèo", "cụm sân" từ mẫu. Lời của người dùng: "63, 64, 68, keep defaults". | 14/11/2026 | người dùng, F-033 |
| 66 | Trang đích của chủ sân sau khi đăng nhập là "Tổng quan" (`/chu-san/tong-quan`). Mặc định cũ là "Yêu cầu". Nhân viên vẫn vào "Lịch sân". Lời của người dùng: "66 go to Overview page". | 14/11/2026 | người dùng, F-033 |
| 68 | `gemini-4-hydrogen-high` lấy đúng vị trí của 3.8 (cuối danh sách) trong `scripts/agy-run.mjs`. Swarm chạy trên Hydrogen. Lời của người dùng: "63, 64, 68, keep defaults". | 14/11/2026 | người dùng |
| 10a | "do it the current way": bảng admin vẫn đếm người dùng đã tạo một lượt đặt sân `APP`, tham gia trận hoặc làm chủ trận trong tuần. Số lượt đăng nhập (`User.lastLoginAt`) chỉ là đề xuất, chỉ xây dựng nếu người dùng đồng ý | 23/10/2026 | người dùng, F-016 |
| 26 | Phê duyệt ADR 0008 (máy chủ MCP cho đặt sân bằng AI và trình kết nối), cập nhật intake để thêm MCP vào phạm vi. Agent hiểu đây là chỉ thị bắt đầu MCP khi có thể. Chỉ bước 2 của kế hoạch (lớp công cụ, không xác thực ngoài, không thay đổi schema) chạy ngay, brief F-036. PAT (bước 3) và OAuth (bước 4) cần các brief riêng và `rule-review`. Vẫn đang mở: GPS (bước 1b) và công cụ cho chủ sân và admin (dòng 27). Lời của người dùng: "Start porting the mobile app for W1, do the cleanup, if possible build MCP, run verify-flow." | 16/11/2026 | người dùng, ADR 0008 |

## Lời gốc từ ngày 05/12/2026

| # | Lời của chủ sở hữu (nguyên văn, rồi bằng tiếng Anh) | Ngày |
|---|---|---|
| 92 | "chia ra 2 phần là en và vi, và lúc bạn làm việc chỉ đọc en và bản vi dùng hyhorgen hoặc haiku để dịch qua". Tiếng Anh: split the documents into an en part and a vi part. Agents read only en, and Hydrogen or Haiku translates the vi part (ADR 0010) | 05/12/2026 |

## Lời gốc từ ngày 07/12/2026

| # | Lời của chủ sở hữu (nguyên văn, rồi bằng tiếng Anh) | Ngày |
|---|---|---|
| 98 | "tôi muốn chuyển BE sang rust", sau đó "đọc rồi lên plan trước khi code, dùng agy để lên plan rồi check lại, chú ý limit tuần", sau đó "làm bước 1 để theo kế hoạch mới". Tiếng Anh: move the backend to Rust. Read first and plan before code, let agy write the plan and then check it, and watch the weekly limit. Do step 1 of the new plan (ADR 0011) | 07/12/2026 |
| 99 | "các tài liệu trong doc nhớ gom theo folder và đặt theo ngày rồi gom vô folder tháng rồi năm, rồi cụ thể tài liệu đó lại loại gì rồi chia đúng folder". Chủ sở hữu sau đó đã chọn "type > year > month". Tiếng Anh: group the documents in folders, name each by date, put it in a month folder inside a year folder, and sort it into the folder of its type | 07/12/2026 |

## Lời gốc từ ngày 09/12/2026

| # | Lời của chủ sở hữu (nguyên văn, rồi bằng tiếng Anh) | Ngày |
|---|---|---|
| 100 | "thế này đi, gom phần code cũ riêng, rust thì code riêng xong ráp vào là được, không phải thay thế chỗ cũ", sau đó "để nestjs vào nhánh cũ không xóa là ok, lỡ có backup". Tiếng Anh: keep the old code apart, write Rust apart and plug it in. Keep NestJS on an old branch as a backup and do not delete it | 09/12/2026 |

## Dòng đã đóng được chuyển vào ngày 09/12/2026

Dòng 97 đã xong: dịch vụ `monsport-rs-pilot` đã được đo đạc và xóa vào ngày 08/12/2026.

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

## Lưu trữ ngày 22/12/2026 (dòng 103 thay)

Lời gốc: "Đồng ý hết" (bỏ `ci-autofix`, `maintain.mjs` và `agent-parity`); "Bỏ" (bỏ `ci-autofix` và tác vụ Task Scheduler).

| # | Quyết định | Mặc định | Chặn | Nguồn |
|---|---|---|---|---|
| 80 | Lệnh cho steward trên PR: ghi tên model ở đầu comment, rồi `:` hoặc xuống dòng, ví dụ `carbon: review lại`. Tên ngắn `hydrogen`, `neon`, `carbon` chạy bản `-high`. Tên đầy đủ `gemini-4-<tên>-<mức>` chạy đúng biến thể đó. `<model>: stop` dừng steward | 29/11/2026 |
