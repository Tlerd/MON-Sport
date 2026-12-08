<!-- vi: translated from docs/en/quyet-dinh/2026/12/2026-12-03-quyet-dinh-luu-tru.md sha256:bbef7562616e. Edit the English file, then run pnpm docs:vi. -->
# Lưu trữ quyết định

Tài liệu này lưu nguyên văn các hàng của `HUMAN_DECISIONS.md`, kèm theo lời của người dùng. Các brief, ADR và quy tắc tham chiếu đến một quyết định theo số. Tra cứu số đó tại đây khi `HUMAN_DECISIONS.md` không còn hàng đó, hoặc khi cần nguyên văn ban đầu.

- `HUMAN_DECISIONS.md` chỉ giữ các mục vẫn đang chờ người dùng và các quy tắc hiện đang có hiệu lực, được viết ngắn gọn.
- Khi một hàng được thay thế bằng một hàng mới, hoặc mặc định của nó đã hoàn thành và không còn chờ ai nữa, hãy chuyển hàng đó sang đây trong cùng PR. Giữ nguyên số. Không xóa nó.

## Bản chụp đầy đủ tính đến 03/12/2026

Đây là toàn bộ nội dung trước khi rút gọn. Hàng 67 và 68 đã được thay thế bằng hàng 81. Hàng 50 chỉ thay thế phần "agent không merge" của hàng 49; phần hoãn phát hành, tiền phát hành và staging vẫn có hiệu lực. Hàng 53 đã hoàn thành với brief F-035. Phần Argon của hàng 73, 75 và 80 đã được thay thế bằng hàng 81.
### Đang mở

Cột "Chặn" liệt kê công việc bị dừng bởi câu hỏi. "Không" nghĩa là công việc tiếp tục dùng mặc định.

| # | Câu hỏi | Mặc định đang chạy | Chặn | Nguồn |
|---|---|---|---|---|
| 1 | Số lượng sân mỗi địa điểm, kích thước sân bóng đá và các thành phố | Dữ liệu demo | Thí điểm thực tế | intake |
| 2 | Ngày thí điểm | Chưa đặt | Thí điểm thực tế | intake |
| 3 | Số lượt đặt sân mỗi ngày sau 6 tháng | Chưa đặt | Tính toán quy mô hạ tầng | intake |
| 4 | Luật 91/2025 có yêu cầu gì thêm ngoài ô đánh dấu đồng ý và thông báo của F-003 không? Và nội dung cuối cùng của thông báo (`PRIVACY_NOTICE` trong `packages/shared/src/account.ts`). Cần tư vấn pháp lý | Ô đánh dấu đồng ý và thông báo hiện có | Thí điểm thực tế | F-003 |
| 5 | Bản dùng thử Google Cloud có trở thành môi trường production không (ADR 0003, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`)? Có nên giữ `--no-cpu-throttling` cho Web Push với chi phí cao hơn không (ADR 0005)? | Giữ cờ này | Không | F-014 |
| 6 | Dữ liệu chủ sân có cần đồng ý riêng không, hay hợp đồng với địa điểm là đủ? Cho đến khi có tính năng xóa tài khoản, admin xóa thủ công theo yêu cầu | Admin xóa thủ công | Không | F-003 |
| 8 | Giới hạn BR-30 có phù hợp với các địa điểm nơi người chơi dùng chung một Wi-Fi không? Kiểm tra sau tuần thí điểm đầu tiên | Giới hạn hiện có | Không | F-006 |
| 9 | (a) Kết quả tìm kiếm có chọn sẵn sân khi chỉ có một sân khớp không? (b) Việc hủy có thông báo cho bên kia không (UC-14 chưa có sự kiện hủy)? Chủ sân có thể hủy sau giờ bắt đầu không? (c) Người chơi khác có cần số điện thoại của chủ trận không? | (a) không (b) không thông báo, không thể hủy sau giờ bắt đầu (c) không | Không | F-009, F-010, F-012 |
| 10 | Tỷ lệ hết hạn có bao gồm các lượt đặt sân bị hủy sau khi xác nhận không? | Không bao gồm | Không | F-016 |
| 11 | Chọn nhà cung cấp SMS và đăng ký brandname. Hoàn thành các bước Google console trong brief F-004, rồi gửi client ID | Chưa đặt | F-004 bước 4 (live), sau đó F-018 (Zalo, OTP qua ZNS) | F-004 |
| 12 | Một người chơi (không phải chủ trận) chạm vào thẻ "Trận đấu đã hủy": ứng dụng nên mở màn hình nào? "Lịch của tôi" hiện không hiển thị các trận đã hủy | Mở "Lịch của tôi" (QA F-023 D-1, mức độ trung bình) | Không | QA F-023 câu hỏi 2 |
| 13 | Chạm vào một thông báo có mở màn hình đặt sân hoặc trận đấu cụ thể (`/lich-cua-toi/:id`, `/chu-san/yeu-cau/:id`), hay chỉ màn hình danh sách? | Màn hình danh sách. Chuyển sang màn hình chi tiết cần một brief màn hình chủ sân | Không | QA F-023 câu hỏi 1 |
| 14 | Thẻ thông báo trong ứng dụng có nên hiển thị thời gian nhận (`createdAt`) như trên web không? | Không hiển thị | Không | QA F-023 câu hỏi 3 |
| 15 | Web Push có nên chạy trên ứng dụng `/app/` không? Đăng ký hiện gắn với `sw.js` của web ở phạm vi `/` | Không | Không | brief F-023 |
| 16 | Có cần nút "Xem thêm" khi `unreadCount` vượt quá 50 mục do API trả về không? | Không | Không | brief F-023 |
| 17 | Các mục 4 đến 6 của QA F-020 (đọc `docs/en/qa/2026/10/2026-10-30-F-020-qa.md`) | Mặc định trong tệp QA | Không | QA F-020 |
| 18 | Người dùng chưa tham gia trận đấu có cần thấy các trận "Đủ người" trong Lobby không? | Không. Các trận đủ người biến mất khỏi bảng tin | Không | QA F-022 câu hỏi 1 |
| 19 | Khi một lượt đặt sân "Đã xác nhận" còn ít hơn 6 giờ trước giờ bắt đầu, chủ trận có thể hủy trận đấu không? | Không. Ứng dụng ẩn "Hủy trận" và trỏ đến "Lịch của tôi". Server trả về 409 (BR-11) | Không | QA F-022 câu hỏi 2 |
| 20 | Luồng `mobile-lobby` có được tạo yêu cầu đặt sân thật trên địa điểm kiểm thử sau mỗi lần triển khai không? | Có, trên `VERIFY_VENUE` | Không | QA F-022 câu hỏi 3 |
| 21 | Thẻ trận đấu có được dài hơn 3 dòng không? | Có, 4 dòng | Không | QA F-022 câu hỏi 4 |
| 22 | Chủ sân có tab Lobby trong ứng dụng không? | Không có tab. Chủ sân vào qua URL và chỉ xem | Không | QA F-022 câu hỏi 5 |
| 23 | Chủ trận có thấy trận đấu của chính mình trong bảng tin Lobby không? | Có | Không | brief F-022 |
| 24 | Giá mặc định mỗi suất khi tạo trận đấu: 0, hay giá sân chia đều cho các suất? | 0 | Không | brief F-022 |
| 25 | Có nên gửi thông báo đẩy khi có người tham gia hoặc rời trận đấu không? | Không | Không | brief F-022 |
| 27 | Chủ sân và admin có công cụ MCP (xác nhận đặt sân, đóng sân) không? | Không. Phiên bản đầu chỉ có công cụ cho người dùng | Không | `docs/en/design/2026/11/2026-11-03-ke-hoach-mcp.md` |
| 28 | Khi một lượt đặt sân có trận đấu, trang từ chối của chủ sân trong ứng dụng có nên cảnh báo "Trận đấu với N người chơi sẽ bị hủy" không? Cần thay đổi API | Không cảnh báo | Không | QA F-024 câu hỏi 1 |
| 29 | Chủ sân có nhiều địa điểm có cần chip lọc địa điểm trên tab Yêu cầu trong ứng dụng không? | Không. Một danh sách gộp chung, mỗi thẻ hiển thị tên địa điểm | Không | QA F-024 câu hỏi 2 |
| 30 | Tab Yêu cầu được sắp xếp theo hạn xác nhận (gấp nhất trước) hay theo giờ chơi? | Theo giờ chơi (`startAt` tăng dần) | Không | QA F-024 câu hỏi 3 |
| 31 | Thẻ yêu cầu trong ứng dụng có được dài 7 dòng không (`DESIGN.md` cho phép tối đa 3)? | Có, 7 dòng theo brief F-024 | Không | QA F-024 câu hỏi 4 |
| 32 | Khi một thẻ yêu cầu hiển thị "Hết hạn", hai nút có nên bị vô hiệu hóa không? | Không. Server trả về 409 và ứng dụng xóa thẻ | Không | QA F-024 câu hỏi 5 |
| 33 | Chủ sân có cần nhập lý do khi từ chối không? Cần thay đổi schema và thông báo | Không | Không | brief F-024 |
| 34 | Mục "Đặt sân hôm nay" của Lịch sân trong ứng dụng có cần API lọc theo ngày và địa điểm không? Hiện ứng dụng tải toàn bộ lượt đặt sân của chủ sân và lọc cục bộ | Không. Ứng dụng tự lọc. Xem xét lại khi biết sản lượng đặt sân mỗi ngày (mục 3) | Không | QA F-025 câu hỏi 1 |
| 35 | Lưới Lịch sân trong ứng dụng có cần tách riêng khung giờ đã đặt (kèm tên khách), khung giờ đã qua và khung giờ trống ngắn hơn 1 giờ không? Cần thay đổi `SlotRow` | Không tách riêng. Chi tiết nằm trong "Đặt sân hôm nay" | Không | QA F-025 câu hỏi 2, brief F-025 |
| 36 | `VERIFY_VENUE` trên live có phải địa điểm kiểm thử chuyên dụng không? Luồng `verify-flow` để lại các lượt đặt sân `CANCELLED`, và tỷ lệ hủy có tính chúng | Có, địa điểm kiểm thử chuyên dụng | Không | QA F-025 câu hỏi 3 |
| 37 | Các chip ngày của Lịch sân trong ứng dụng có cần "Hôm qua" và bộ chọn ngày quá 7 ngày không? | Không. 7 ngày tính từ hôm nay | Không | QA F-025 câu hỏi 4 |
| 38 | Lịch sân trong ứng dụng có cần tự làm mới mỗi 15 giây không? | Không | Không | QA F-025 câu hỏi 5 |
| 39 | Tab Doanh thu trong ứng dụng có cần số giờ đã đặt và tỷ lệ lấp đầy theo từng sân không? Cần thay đổi API, `packages/shared`, web và ứng dụng | Không. Chỉ tổng theo địa điểm | Không | QA F-026 câu hỏi 1 |
| 40 | Chủ sân có từ 2 địa điểm trở lên có cần tùy chọn "Tất cả địa điểm" với tổng doanh thu không? Cần API mới | Không. Xem theo từng địa điểm | Không | QA F-026 câu hỏi 2 |
| 41 | Ảnh chụp màn hình trên live từ `verify-flow` có nên che số liệu doanh thu và biểu đồ không? Luồng mở địa điểm đầu tiên, có thể là địa điểm thật | Che `[data-testid="metric-grid"]` và biểu đồ trên live | Không | QA F-026 câu hỏi 3 |
| 42 | Ứng dụng có cần thẻ "Giờ cao điểm / thấp điểm" như web không? | Không | Không | QA F-026 câu hỏi 4 |
| 43 | Phần trăm nên làm tròn đến số nguyên, hay một chữ số thập phân như web? | Số nguyên, và "<1%" khi lớn hơn 0 và nhỏ hơn 0.5% | Không | QA F-026 câu hỏi 5 |
| 44 | Giá trong mục "Chưa thanh toán" nên định dạng là "120.000đ" hay "120k"? | "120.000đ" | Không | QA F-026 câu hỏi 6 |
| 45 | Đăng ký bằng số điện thoại và mật khẩu có cần xác thực OTP không? Cần thay đổi API, web, ứng dụng và tốn chi phí SMS | Không cần OTP | Không | QA F-027 câu hỏi 1 |
| 46 | Đăng xuất có cần thu hồi phiên trên server không? Cookie đã sao chép vẫn hợp lệ trong 30 ngày. Cần lưu phiên hoặc đặt `sessionsValidFrom`, đăng xuất mọi thiết bị | Chỉ xóa cookie | Không | QA F-027 câu hỏi 2 |
| 47 | Thông báo tài khoản bị khóa có cần hướng dẫn bước tiếp theo không? | Đổi thông báo thành "Tài khoản đã bị khóa. Liên hệ admin MONSPORT" | Không | QA F-027 câu hỏi 3 |
| 48 | Admin đăng nhập trên ứng dụng có cần nút "Đăng xuất" không? | Thêm nút "Đăng xuất" bên dưới liên kết. Đã xong trong PR "fix: QA defects of F-027" | Không | QA F-027 câu hỏi 4 |
| 51 | Chủ trận có thể đổi chế độ tham gia ("Vào ngay" hoặc "Chủ trận duyệt") sau khi tạo trận đấu không? | Không (BR-49) | Không | F-028 |
| 52 | Trận đấu "Chủ trận duyệt" có tự động duyệt người chơi từng chơi cùng chủ trận trước đó không? | Không | Không | F-028 |
| 53 | Lobby ứng dụng có nên ẩn các trận "Chủ trận duyệt" cho đến khi brief ứng dụng sẵn sàng không? Hiện chạm "Tham gia trận" trên ứng dụng sẽ gửi yêu cầu, nhưng ứng dụng chưa hiển thị "Chờ duyệt" | Không ẩn | Không | F-028 |
| 54 | Phê duyệt intake V2 (`proposed`) và thứ tự W1 đến W7 trong `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`. W6 (thanh toán) và W7 (MCP) chưa được xây dựng cho đến khi bạn phê duyệt | Agent xây dựng W1 (F-028) trước, theo chỉ dẫn "bắt đầu làm việc" ngày 10/11/2026 | Không | V2 |
| 55 | Tên của ba cấp độ kỹ năng (F-029) | Cơ bản, Trung bình, Nâng cao | Không | F-029 |
| 56 | Luồng Google có yêu cầu chọn cấp độ kỹ năng khi đăng ký không? | Không | Không | F-029 |
| 57 | Đặt sân định kỳ: bỏ qua và báo các buổi trùng, hay hủy cả chuỗi? (F-030) | Bỏ qua và báo | Không | F-030 |
| 58 | Số tuần tối đa cho đặt sân định kỳ (F-030) | 12 | Không | F-030 |
| 59 | Nhân viên có thể hủy lượt đặt sân và đánh dấu đã thanh toán không? (F-031) | Không | Không | F-031 |
| 60 | Quy tắc điểm uy tín và vắng mặt (F-032) | 1 đến 5 sao, hoặc Vắng mặt không có sao. Điểm là trung bình số sao và số lần vắng mặt | Không | F-032 |
| 61 | Ai thấy điểm uy tín? (F-032) | Chỉ chủ trận, trong hàng đợi duyệt | Không | F-032 |
| 69 | Personal access token cho MCP: số lượng tối đa và thời hạn? (F-037) | 5 token đang hoạt động, hết hạn sau 30 hoặc 90 ngày | Không | F-037 |
| 70 | Có cần lệnh stdio (cầu nối cục bộ) như bước 3 của kế hoạch MCP không? Claude Code kết nối trực tiếp tới `/api/mcp` qua HTTP với header `Authorization` | Không xây dựng lệnh stdio | Không | F-037 |
| 71 | Kết nối OAuth cho MCP: số kết nối tối đa và thời hạn token? (F-038) | 10 kết nối đang hoạt động. Access token 1 giờ. Refresh token xoay vòng, hết hạn sau 30 ngày không dùng. Một kết nối tồn tại tối đa 90 ngày | Không | F-038 |
| 72 | Authorization server chấp nhận `client_id` (CIMD) từ các host nào? (F-038) | Chỉ `claude.ai`. Thêm host qua `OAUTH_CIMD_HOSTS`. Dynamic client registration (DCR) bị tắt | Không | F-038 |
| 76 | Có nên thêm `ANTHROPIC_API_KEY` vào GitHub để chạy vòng lặp Maintain trên workflow `schedule` của GitHub không? | Chạy trên máy phát triển qua Task Scheduler | Không | `docs/en/design/2026/11/2026-11-10-ke-hoach-maintain.md` |
| 77 | Ngoài email GitHub khi mở một issue `maintain` mới, có nên gửi thông báo qua Telegram không? | Chỉ email GitHub | Không | `docs/en/design/2026/11/2026-11-10-ke-hoach-maintain.md` |
| 78 | Khi nào chuyển `.github/approval-policy.json` từ `observe` sang `enforce`? Ở chế độ `enforce`, các PR sửa harness (mọi đường dẫn trong quy tắc `harness` của tệp chính sách: `.github/`, `.githooks/`, `.claude/`, `.agents/`, `.gemini/`, `scripts/`, `harness/`, `AGENTS.md`, `REVIEW.md`, `package.json`, các tệp `vitest.config`, cấu hình gitleaks, OSV và ZAP) chỉ được merge khi chủ sở hữu repo chạy `node scripts/merge.mjs <n> --human`. Các PR sửa schema, booking, match, finance, login, admin, MCP hoặc dữ liệu cá nhân cần có dấu `rule-review` sạch | `observe`: `merge.mjs` chỉ in `POLICY (observe)`, các agent vẫn tự động merge | Không | issue #323 |

### Việc chỉ người dùng làm được

| Việc | Vì sao agent không làm được |
|---|---|
| Chạy `verify-flow` trên live và gửi kết quả | Cần máy và tài khoản của người dùng. Agent không tự đăng nhập vào live bằng mật khẩu. Tài khoản nằm trong `D:/runenv/verify.env` (PR #246). Lệnh: `node .agents/skills/verify-flow/scripts/run.mjs --target live` |
| Đặt `VERIFY_PLAYER2_PHONE` và `VERIFY_PLAYER2_PASSWORD` (một tài khoản `test-` thứ hai) để chạy luồng `lobby-approval` trên live | Luồng không tự động đăng ký tài khoản trên live, vì số điện thoại có thể thuộc về người thật. Đã xong ngày 14/11/2026: cả hai biến đã nằm trong `D:/runenv/verify.env`, và luồng `lobby-approval` chạy trên live với 0 SKIP. |
| Kiểm thử UC-14 (Web Push) trên thiết bị Android thật. Lần thử ngày 21/10/2026 thất bại, đã sửa bởi PR #94 và #101, chưa thử lại | Cần thiết bị thật |
| Đăng nhập lại trên live sau khi triển khai F-004 bước 2 (mỗi cookie một khóa) | Phiên của người dùng |
| Cài đặt tác vụ Task Scheduler `MONSPORT-Maintain` chạy mỗi 30 phút: `node D:\MON-Sport\scripts\maintain.mjs --once` (chọn "Run only when user is logged on") | Cấu hình bền vững trên máy người dùng và cần các token `gh`/`gcloud` trong keyring của người dùng |

### Đã quyết định

| # | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| 81 | Xóa hoàn toàn Gemini 4 Argon khỏi quy trình làm việc: Google AI Pro không bao gồm Argon, và `agy --model gemini-4-argon-high` thất bại ngay lập tức (không phải lỗi hạn mức), nên `agy-run.mjs` dừng lượt chạy thay vì đổi mô hình. Coder: Hydrogen, rồi Claude. Reviewer: Neon, rồi Opus. Các mô hình Gemini dùng chung một hạn mức, nên không có mô hình Gemini dự phòng. `ci-autofix` mặc định dùng `gemini-4-hydrogen-medium`. Steward bỏ lệnh `argon:`. Các phiên Antigravity tự lập kế hoạch dùng Orchestrator (Neon High lập kế hoạch, Hydrogen High thực thi). Headless coder nhận kế hoạch của Claude Code nên vẫn chạy Hydrogen. Thay thế phần Argon của các hàng 73, 75, 80. Lời người dùng: "also look into Orchestrator as in the screenshot and adjust the workflow", "remove argon from the workflow completely and continue". | 03/12/2026 | người dùng |
| 80 | Lệnh Steward trên PR bỏ `@agy`: chủ sở hữu repo viết thẳng tên mô hình ở đầu bình luận, theo sau bởi `:` hoặc xuống dòng, ví dụ `carbon: review lại` hoặc `hydrogen: sửa lỗi X`. Tên ngắn `hydrogen`, `argon`, `neon`, `carbon` chạy biến thể `-high`; tên đầy đủ `gemini-4-<name>-<level>` chạy đúng biến thể đó. `<model>: stop` dừng steward. Các câu bình thường như "Neon review found …" không phải lệnh. Lời người dùng: "for agy drop @ and write the model name directly at the top, only that change". | 29/11/2026 | người dùng |
| 79 | Các bước nặng (tiền, đồng thời, schema, dữ liệu cá nhân hoặc lỗi khó trong thang sửa lỗi) có thêm một lượt Reviewer trên agy `gemini-4-carbon-high`, chạy song song với lượt Neon trong cùng vòng. Claude Code kiểm tra chéo cả hai kết quả trong lượt rà soát cuối. Lời người dùng: "there is also the carbon model on agy to review heavy tasks, if you hit a hard task assign carbon to review and cross-check". | 29/11/2026 | người dùng |
| 75 | Khi Claude hết token tuần (trên 94%), agy không còn dừng lại nữa: `agy-run.mjs` bỏ qua mọi mô hình `claude-*` và tiếp tục trên các mô hình Gemini. Phiên agy xử lý cả lập kế hoạch và rà soát cuối. Reviewer vẫn là một phiên agy `--strong-only` mới (Neon, rồi Argon). Lời người dùng: "fix it because when you run out of tokens I have to switch to agy to keep up with the project schedule". | 20/11/2026 | người dùng |
| 74 | Các pull request chỉ sửa tài liệu Markdown cho người đọc (`docs/en/`, `PROGRESS.md`, `COMPLETED.md`, `HUMAN_DECISIONS.md`, `README.md`) bỏ qua agy Reviewer. Claude Code đọc diff và đăng dấu rà soát cuối. Code, CI/CD, deploy, bảo mật, `AGENTS.md` và các skill vẫn có Reviewer. Lời người dùng: "only things related to code like ci/cd, deploy, or security need review". | 20/11/2026 | người dùng |
| 73 | agy `gemini-4-neon-high` đóng vai trò Reviewer (`--strong-only`: Neon, rồi Opus, rồi Argon). Claude Code chỉ viết kế hoạch và đưa ra rà soát cuối trước khi merge. agy Coder chạy Hydrogen trước Argon. Kiểm thử: Neon rà soát lại head `adb247f` của PR #290, tìm ra đúng lỗi trung bình mà Opus đã tìm thấy cộng thêm 2 lỗi trung bình thật (8 phút so với 2 phút). Thay thế thứ tự danh sách ở hàng 68. Lời người dùng: "use agy's neon to review ... prefer hydrogen over argon". | 19/11/2026 | người dùng |
| 7 | Chấp nhận F-004 và mở rộng: "accept F-004 (Add proposal to send OTP code to verify phone number; even if logging in or registering with Gmail, phone number must be verified, or if logging in with Zalo, verify with Zalo)". Tài khoản Google xác thực số điện thoại bằng OTP qua SMS. Tài khoản Zalo xác thực qua Zalo | 23/10/2026 | người dùng |
| 49 | Agent không merge. Agent làm việc đến mức pull request đã được rà soát với các kiểm tra xanh, kèm lệnh kiểm thử cục bộ. Người dùng chạy thử cục bộ, merge nếu ổn, rồi CI/CD triển khai. Agent sửa lỗi sau triển khai trong một pull request mới. Lời người dùng: "once code and tests pass just create the pull without merging, when I run locally and it looks good I'll merge and wait for ci/cd to see if there are any bugs to fix". Phát hành, tiền phát hành và staging được hoãn lại cho đến khi người dùng yêu cầu: "save that part for later ... Only add it when I say to use it" | 12/11/2026 | người dùng |
| 50 | Thay thế hàng 49. Agent tự động merge các pull request đã sẵn sàng bằng `node scripts/merge.mjs <n>`, theo thứ tự merge: các kiểm tra xanh và dấu rà soát sạch trên head hiện tại. `gh pr merge` vẫn bị chặn. Sau khi merge, agent kiểm tra quá trình triển khai và dịch vụ live. Lời người dùng: "auto-merge to work through the remaining PRs too, I allow everything"; đã chọn "Allow editing settings". | 13/11/2026 | người dùng |
| 62 | Web bỏ giao diện cũ và theo mẫu trong `docs/en/design/2026/11/2026-11-14-web-ui-v3/` (ADR 0009). Ứng dụng di động giữ `DESIGN.md`. Các nút chưa có tính năng hiển thị "Sắp ra mắt". Lời người dùng: "wipe the old UI, use this new UI (web only), for unbuilt features when clicking the button just say coming soon". | 14/11/2026 | người dùng |
| 65 | Web co giãn responsive theo quy tắc do agent viết trong `docs/en/design/2026/11/2026-11-14-web-responsive.md`. Bỏ quy tắc 390px cũ của `DESIGN.md` cho web và các quy tắc `@media` của mẫu. Câu hỏi cũ: "Web có còn phải hoạt động ở chiều rộng 390px không? Mẫu chỉ thu hẹp xuống 720px". Lời người dùng: "Drop all the old rules, use your own rules without depending on the template and write that idea down". | 14/11/2026 | người dùng |
| 67 | agy dùng `gemini-4-hydrogen-high` thay cho `gemini-3.8-flash-high`. Lời người dùng: "currently agy has hydrogen so use it with high effort instead of 3.8". | 14/11/2026 | người dùng |
| 63 | Web mới giữ tên "MONSPORT", không dùng "Ra Sân" từ mẫu. Lời người dùng: "63, 64, 68, keep defaults". | 14/11/2026 | người dùng, F-033 |
| 64 | Web mới dùng "trận đấu", "địa điểm" theo intake, không dùng "kèo", "cụm sân" từ mẫu. Lời người dùng: "63, 64, 68, keep defaults". | 14/11/2026 | người dùng, F-033 |
| 66 | Trang đích của chủ sân sau khi đăng nhập là "Tổng quan" (`/chu-san/tong-quan`). Mặc định cũ là "Yêu cầu". Nhân viên vẫn vào "Lịch sân". Lời người dùng: "66 go to Overview page". | 14/11/2026 | người dùng, F-033 |
| 68 | `gemini-4-hydrogen-high` lấy đúng vị trí của 3.8 (cuối danh sách) trong `scripts/agy-run.mjs`. Swarm chạy trên Hydrogen. Lời người dùng: "63, 64, 68, keep defaults". | 14/11/2026 | người dùng |
| 10a | "do it the current way": bảng admin vẫn đếm người dùng đã tạo một lượt đặt sân `APP`, tham gia trận đấu hoặc làm chủ trận trong tuần. Số lượt đăng nhập (`User.lastLoginAt`) chỉ là đề xuất, chỉ xây dựng nếu người dùng đồng ý | 23/10/2026 | người dùng, F-016 |
| 26 | Phê duyệt ADR 0008 (MCP server cho đặt sân AI và trình kết nối), cập nhật intake để thêm MCP vào phạm vi. Agent hiểu đây là chỉ dẫn bắt đầu làm MCP khi có thể. Chỉ bước 2 của kế hoạch (lớp công cụ, không xác thực ngoài, không thay đổi schema) chạy ngay, brief F-036. PAT (bước 3) và OAuth (bước 4) cần brief riêng và `rule-review`. Vẫn đang mở: GPS (bước 1b) và công cụ cho chủ sân và admin (hàng 27). Lời người dùng: "Start porting the mobile app for W1, do the cleanup, if possible build MCP, run verify-flow." | 16/11/2026 | người dùng, ADR 0008 |

## Nguyên văn từ 05/12/2026

| # | Lời chủ sở hữu (nguyên văn, rồi tiếng Anh) | Ngày |
|---|---|---|
| 92 | "chia ra 2 phần là en và vi, và lúc bạn làm việc chỉ đọc en và bản vi dùng hyhorgen hoặc haiku để dịch qua". Bằng tiếng Anh: chia tài liệu thành phần en và phần vi. Agent chỉ đọc en, và Hydrogen hoặc Haiku dịch phần vi (ADR 0010) | 05/12/2026 |

## Nguyên văn từ 07/12/2026

| # | Lời chủ sở hữu (nguyên văn, rồi tiếng Anh) | Ngày |
|---|---|---|
| 98 | "tôi muốn chuyển BE sang rust", rồi "đọc rồi lên plan trước khi code, dùng agy để lên plan rồi check lại, chú ý limit tuần", rồi "làm bước 1 để theo kế hoạch mới". Bằng tiếng Anh: chuyển backend sang Rust. Đọc trước và lập kế hoạch trước khi code, để agy viết kế hoạch rồi kiểm tra lại, và chú ý giới hạn tuần. Làm bước 1 của kế hoạch mới (ADR 0011) | 07/12/2026 |
| 99 | "các tài liệu trong doc nhớ gom theo folder và đặt theo ngày rồi gom vô folder tháng rồi năm, rồi cụ thể tài liệu đó lại loại gì rồi chia đúng folder". Chủ sở hữu sau đó chọn "loại > năm > tháng". Bằng tiếng Anh: gom tài liệu vào các thư mục, đặt tên mỗi tài liệu theo ngày, bỏ vào thư mục tháng bên trong thư mục năm, và phân vào thư mục theo loại của nó | 07/12/2026 |

## Nguyên văn từ 09/12/2026

| # | Lời chủ sở hữu (nguyên văn, rồi tiếng Anh) | Ngày |
|---|---|---|
| 100 | "thế này đi, gom phần code cũ riêng, rust thì code riêng xong ráp vào là được, không phải thay thế chỗ cũ", rồi "để nestjs vào nhánh cũ không xóa là ok, lỡ có backup". Bằng tiếng Anh: giữ phần code cũ riêng, viết Rust riêng rồi lắp vào. Giữ NestJS trên một nhánh cũ làm bản sao lưu và không xóa nó | 09/12/2026 |

## Hàng đã đóng được chuyển vào 09/12/2026

Hàng 97 đã xong: dịch vụ `monsport-rs-pilot` đã được đo và xóa vào 08/12/2026.

| # | Câu hỏi | Mặc định đang chạy | Chặn | Nguồn |
|---|---|---|---|---|
| 97 | Cho tạo tạm service riêng tư `monsport-rs-pilot` (`--no-allow-unauthenticated`) ở bước 5 để đo cold start và RAM của Rust, rồi xóa trong tuần đó? | Có | Bước 5 | ADR 0011 |
