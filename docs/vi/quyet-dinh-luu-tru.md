<!-- vi: translated from docs/en/quyet-dinh-luu-tru.md sha256:85074c847b61. Edit the English file, then run pnpm docs:vi. -->
# Lưu trữ quyết định

File này giữ nguyên văn các dòng của `HUMAN_DECISIONS.md`, kèm lời của người dùng. Brief, ADR và quy tắc gọi một quyết định theo số. Tìm số đó ở đây khi `HUMAN_DECISIONS.md` không còn dòng ấy, hoặc khi cần lời gốc.

- `HUMAN_DECISIONS.md` chỉ giữ việc còn chờ người dùng và quy tắc đang có hiệu lực, viết ngắn.
- Khi một dòng bị dòng mới thay, hoặc mặc định đã làm xong và không còn chờ ai, chuyển dòng đó vào đây trong cùng PR. Giữ số. Không xóa.

## Bản đầy đủ ngày 03/12/2026

Đây là toàn bộ nội dung trước khi gọn. Dòng 67 và 68 đã bị dòng 81 thay. Dòng 50 chỉ thay phần "agent không merge" của dòng 49; phần hoãn release, pre-release và staging vẫn còn hiệu lực. Dòng 53 đã xong với brief F-035. Phần Argon của dòng 73, 75 và 80 đã bị dòng 81 thay.
### Đang mở

Cột "Chặn" ghi việc dừng lại vì câu hỏi. "Không" nghĩa là việc vẫn chạy theo mặc định.

| # | Câu hỏi | Mặc định đang chạy | Chặn | Nguồn |
|---|---|---|---|---|
| 1 | Số sân của mỗi đơn vị, cỡ sân bóng đá, và thành phố | Dữ liệu demo | Thử nghiệm thật | intake |
| 2 | Ngày thử nghiệm | Chưa có | Thử nghiệm thật | intake |
| 3 | Số booking mỗi ngày sau 6 tháng | Chưa có | Cỡ hạ tầng | intake |
| 4 | Luật 91/2025 có đòi nhiều hơn ô đồng ý và thông báo của F-003 không? Và văn bản cuối của thông báo (`PRIVACY_NOTICE` trong `packages/shared/src/account.ts`). Cần người tư vấn pháp lý | Ô đồng ý và thông báo hiện có | Thử nghiệm thật | F-003 |
| 5 | Bản dùng thử Google Cloud có thành bản chạy thật không (ADR 0003, `docs/vi/deploy-gcp.md`)? Có giữ `--no-cpu-throttling` cho Web Push, chi phí cao hơn không (ADR 0005)? | Giữ cờ này | Không | F-014 |
| 6 | Dữ liệu chủ sân có cần đồng ý riêng, hay hợp đồng với đơn vị đã đủ? Tới khi có chức năng xóa tài khoản, admin xóa tay khi được yêu cầu | Admin xóa tay | Không | F-003 |
| 8 | Giới hạn của BR-30 có hợp với đơn vị mà người chơi dùng chung một Wi-Fi không? Kiểm sau tuần thử nghiệm đầu | Giới hạn hiện có | Không | F-006 |
| 9 | (a) Kết quả tìm kiếm có chọn sẵn sân khi chỉ một sân khớp không? (b) Hủy có báo bên kia không (UC-14 chưa có sự kiện hủy)? Chủ sân có được hủy sau giờ bắt đầu không? (c) Người chơi khác có cần số của host không? | (a) không (b) không báo, không được hủy sau giờ bắt đầu (c) không | Không | F-009, F-010, F-012 |
| 10 | Tỷ lệ hết hạn có tính booking đã bị hủy sau khi xác nhận không? | Không tính | Không | F-016 |
| 11 | Chọn nhà cung cấp SMS và đăng ký brandname. Làm các bước trong Google console của brief F-004, rồi gửi client ID | Chưa có | F-004 bước 4 (live), rồi F-018 (Zalo, OTP qua ZNS) | F-004 |
| 12 | Người chơi (không phải host) bấm thẻ "Trận bị hủy": app nên mở màn nào? "Lịch của tôi" hiện không hiện trận đã hủy | Mở "Lịch của tôi" (QA F-023 D-1, mức medium) | Không | QA F-023 câu 2 |
| 13 | Bấm thông báo có mở đúng màn của booking hoặc trận (`/lich-cua-toi/:id`, `/chu-san/yeu-cau/:id`), hay chỉ màn danh sách? | Màn danh sách. Đổi sang màn chi tiết cần brief màn chủ sân | Không | QA F-023 câu 1 |
| 14 | Thẻ thông báo trên app có ghi lúc nhận (`createdAt`) như web không? | Không ghi | Không | QA F-023 câu 3 |
| 15 | Web Push có chạy trên app `/app/` không? Đăng ký hiện gắn với `sw.js` của web ở phạm vi `/` | Không | Không | brief F-023 |
| 16 | Có cần nút "Xem thêm" khi `unreadCount` lớn hơn 50 mục mà API trả không? | Không | Không | brief F-023 |
| 17 | Các mục 4 đến 6 của QA F-020 (đọc `docs/vi/qa/F-020-qa-2026-10-30.md`) | Các mặc định trong file QA | Không | QA F-020 |
| 18 | Người chưa vào trận có cần thấy trận "Đầy" trong Phòng chờ không? | Không. Trận đầy biến khỏi feed | Không | QA F-022 câu 1 |
| 19 | Khi booking "Đã xác nhận" còn dưới 6 giờ tới giờ bắt đầu, host có được hủy trận không? | Không. App ẩn "Hủy trận" và chỉ tới "Lịch của tôi". Server trả 409 (BR-11) | Không | QA F-022 câu 2 |
| 20 | Luồng `mobile-lobby` có được tạo yêu cầu đặt sân thật trên đơn vị chạy thử sau mỗi lần deploy không? | Có, trên `VERIFY_VENUE` | Không | QA F-022 câu 3 |
| 21 | Thẻ trận có được dài hơn 3 dòng không? | Có, 4 dòng | Không | QA F-022 câu 4 |
| 22 | Chủ sân có tab Phòng chờ trên app không? | Không có tab. Chủ sân vào bằng URL và chỉ xem | Không | QA F-022 câu 5 |
| 23 | Host có thấy trận của mình trong feed Phòng chờ không? | Có | Không | brief F-022 |
| 24 | Giá mặc định mỗi suất khi mở trận: 0, hay giá sân chia đều theo số suất? | 0 | Không | brief F-022 |
| 25 | Có gửi thông báo đẩy khi có người vào hoặc rời trận không? | Không | Không | brief F-022 |
| 27 | Chủ sân và admin có công cụ MCP không (xác nhận booking, đóng sân)? | Không. Bản đầu chỉ có công cụ cho người dùng | Không | `docs/vi/design/ke-hoach-mcp.md` |
| 28 | Khi booking có trận, sheet từ chối của chủ sân trên app có cần báo trước "Trận có N người sẽ bị hủy" không? Cần đổi API | Không báo trước | Không | QA F-024 câu 1 |
| 29 | Chủ sân có nhiều đơn vị có cần chip lọc theo đơn vị trên tab Yêu cầu của app không? | Không. Một danh sách chung, mỗi thẻ ghi tên đơn vị | Không | QA F-024 câu 2 |
| 30 | Tab Yêu cầu xếp theo hạn xác nhận (gấp nhất trước) hay theo giờ chơi? | Theo giờ chơi (`startAt` tăng dần) | Không | QA F-024 câu 3 |
| 31 | Thẻ yêu cầu trên app có được dài 7 dòng không (`DESIGN.md` cho tối đa 3)? | Có, 7 dòng theo brief F-024 | Không | QA F-024 câu 4 |
| 32 | Khi thẻ yêu cầu ghi "Hết hạn", hai nút có cần khóa không? | Không. Server trả 409 và app bỏ thẻ | Không | QA F-024 câu 5 |
| 33 | Chủ sân có cần nhập lý do khi từ chối không? Cần đổi schema và thông báo | Không | Không | brief F-024 |
| 34 | Mục "Booking trong ngày" của Lịch sân trên app có cần API lọc theo ngày và đơn vị không? Hiện app tải mọi booking của chủ sân rồi lọc | Không. App lọc. Cần xem lại khi biết số booking mỗi ngày (mục 3) | Không | QA F-025 câu 1 |
| 35 | Lưới Lịch sân trên app có cần tách ô đã đặt (có tên khách), ô đã qua và ô trống ngắn hơn 1 giờ không? Cần đổi `SlotRow` | Không tách. Chi tiết ở "Booking trong ngày" | Không | QA F-025 câu 2, brief F-025 |
| 36 | `VERIFY_VENUE` trên live có phải là đơn vị thử riêng không? Luồng `verify-flow` để lại booking `CANCELLED`, mà tỉ lệ hủy đếm booking này | Có, một đơn vị thử riêng | Không | QA F-025 câu 3 |
| 37 | Chip ngày của Lịch sân trên app có cần "Hôm qua" và ô chọn ngày xa hơn 7 ngày không? | Không. 7 ngày từ hôm nay | Không | QA F-025 câu 4 |
| 38 | Lịch sân trên app có cần tự tải lại mỗi 15 giây không? | Không | Không | QA F-025 câu 5 |
| 39 | Tab Doanh thu của app có cần số giờ đã đặt và tỉ lệ lấp đầy của từng sân không? Cần đổi API, `packages/shared`, web và app | Không. Chỉ tổng của đơn vị | Không | QA F-026 câu 1 |
| 40 | Chủ sân có 2 đơn vị trở lên có cần mục "Tất cả đơn vị" với tổng doanh thu không? Cần một API mới | Không. Xem từng đơn vị | Không | QA F-026 câu 2 |
| 41 | Ảnh live của `verify-flow` có cần che số doanh thu và biểu đồ không? Luồng mở đơn vị đầu tiên, có thể là đơn vị thật | Che `[data-testid="metric-grid"]` và biểu đồ trên live | Không | QA F-026 câu 3 |
| 42 | App có cần thẻ "Giờ cao điểm / thường" như web không? | Không | Không | QA F-026 câu 4 |
| 43 | Tỉ lệ làm tròn tới số nguyên, hay một chữ số thập phân như web? | Số nguyên, và "<1%" khi lớn hơn 0 và nhỏ hơn 0,5% | Không | QA F-026 câu 5 |
| 44 | Giá trong "Chưa thu tiền" ghi "120.000đ" hay "120k"? | "120.000đ" | Không | QA F-026 câu 6 |
| 45 | Đăng ký bằng số điện thoại và mật khẩu có cần OTP xác minh số không? Cần đổi API, web, app và có phí SMS | Không cần OTP | Không | QA F-027 câu 1 |
| 46 | Đăng xuất có cần hủy phiên ở server không? Cookie bị chép dùng được 30 ngày. Cần lưu phiên hoặc đặt `sessionsValidFrom`, mọi thiết bị bị đăng xuất | Chỉ xóa cookie | Không | QA F-027 câu 2 |
| 47 | Tài khoản bị khóa có cần câu chỉ bước tiếp theo không? | Đổi câu thành "Tài khoản đã bị khóa. Liên hệ admin của MONSPORT" | Không | QA F-027 câu 3 |
| 48 | Admin đăng nhập trên app có cần nút "Đăng xuất" không? | Thêm nút "Đăng xuất" dưới link. Đã làm trong PR "fix: QA defects of F-027" | Không | QA F-027 câu 4 |
| 51 | Host có đổi được chế độ vào trận ("Vào ngay" hoặc "Host duyệt") sau khi mở trận không? | Không (BR-49) | Không | F-028 |
| 52 | Trận "Host duyệt" có tự duyệt người đã đá cùng host trước đó không? | Không | Không | F-028 |
| 53 | Phòng chờ của app có ẩn trận "Host duyệt" tới khi có brief app không? Hiện bấm "Vào trận" trên app gửi yêu cầu, nhưng app chưa hiện "Chờ duyệt" | Không ẩn | Không | F-028 |
| 54 | Duyệt intake V2 (`proposed`) và thứ tự W1 đến W7 của `docs/vi/design/ke-hoach-v2.md`. W6 (thanh toán) và W7 (MCP) chưa làm khi bạn chưa duyệt | Agent làm W1 (F-028) trước, theo yêu cầu "bắt đầu làm" ngày 10/11/2026 | Không | V2 |
| 55 | Tên ba mức trình độ (F-029) | Mới chơi, Trung bình, Khá | Không | F-029 |
| 56 | Luồng Google có bắt chọn trình độ khi đăng ký không? | Không | Không | F-029 |
| 57 | Đặt cố định: buổi trùng giờ bỏ và báo, hay hủy cả chuỗi? (F-030) | Bỏ và báo | Không | F-030 |
| 58 | Số tuần tối đa của đặt cố định (F-030) | 12 | Không | F-030 |
| 59 | Nhân viên có hủy booking và đánh dấu đã thu tiền không? (F-031) | Không | Không | F-031 |
| 60 | Luật tính điểm uy tín và vắng mặt (F-032) | 1 đến 5 sao, hoặc Vắng mặt không sao. Điểm là trung bình sao và số lần vắng | Không | F-032 |
| 61 | Ai thấy điểm uy tín? (F-032) | Chỉ host, trong hàng chờ | Không | F-032 |
| 69 | Mã truy cập cá nhân cho MCP: tối đa bao nhiêu mã, hạn bao lâu? (F-037) | 5 mã còn hiệu lực, hạn 30 hoặc 90 ngày | Không | F-037 |
| 70 | Có cần lệnh stdio (cầu nối cục bộ) như kế hoạch MCP bước 3 không? Claude Code nối thẳng `/api/mcp` bằng HTTP và header `Authorization` | Không làm lệnh stdio | Không | F-037 |
| 71 | Kết nối OAuth cho MCP: tối đa bao nhiêu kết nối, token sống bao lâu? (F-038) | 10 kết nối còn hiệu lực. Access token 1 giờ. Refresh token xoay vòng, hết hạn sau 30 ngày không dùng. Một kết nối sống tối đa 90 ngày | Không | F-038 |
| 72 | Máy chủ cấp phép nhận `client_id` (CIMD) từ host nào? (F-038) | Chỉ `claude.ai`. Thêm host bằng biến `OAUTH_CIMD_HOSTS`. Không mở đăng ký client động (DCR) | Không | F-038 |
| 76 | Có thêm `ANTHROPIC_API_KEY` vào GitHub để chạy vòng Maintain trên workflow `schedule` của GitHub không? | Chạy trên máy dev qua Task Scheduler | Không | `docs/vi/design/ke-hoach-maintain.md` |
| 77 | Ngoài email của GitHub khi có issue `maintain` mới, có cần gửi thông báo qua Telegram không? | Chỉ email GitHub | Không | `docs/vi/design/ke-hoach-maintain.md` |
| 78 | Khi nào chuyển `.github/approval-policy.json` từ `observe` sang `enforce`? Ở `enforce`, PR đổi harness (mọi đường dẫn của rule `harness` trong file policy: `.github/`, `.githooks/`, `.claude/`, `.agents/`, `.gemini/`, `scripts/`, `harness/`, `AGENTS.md`, `REVIEW.md`, `package.json`, các `vitest.config`, cấu hình gitleaks, OSV và ZAP) chỉ merge khi chủ repo chạy `node scripts/merge.mjs <n> --human`. PR đổi schema, đặt sân, trận, tài chính, đăng nhập, quản trị, MCP hoặc dữ liệu cá nhân cần marker `rule-review` sạch | `observe`: `merge.mjs` chỉ in dòng `POLICY (observe)`, agent vẫn tự merge | Không | issue #323 |

### Việc chỉ người dùng làm được

| Việc | Vì sao agent không làm được |
|---|---|
| Chạy `verify-flow` trên bản live và gửi kết quả | Cần máy và tài khoản của người dùng. Agent không tự đăng nhập bản live bằng mật khẩu. Tài khoản nằm ở `D:/runenv/verify.env` (PR #246). Lệnh: `node .agents/skills/verify-flow/scripts/run.mjs --target live` |
| Đặt `VERIFY_PLAYER2_PHONE` và `VERIFY_PLAYER2_PASSWORD` (một tài khoản `test-` thứ hai) để chạy luồng `lobby-approval` trên live | Luồng không tự đăng ký tài khoản trên live, vì số điện thoại có thể của người thật. Đã xong ngày 14/11/2026: hai biến nằm trong `D:/runenv/verify.env`, luồng `lobby-approval` chạy trên live với 0 SKIP. |
| Kiểm UC-14 (Web Push) trên máy Android thật. Lần thử ngày 21/10/2026 thất bại, sửa bởi PR #94 và #101, chưa có lần thử lại | Cần máy thật |
| Đăng nhập lại trên bản live sau lần deploy F-004 bước 2 (mỗi cookie một khóa) | Phiên của người dùng |
| Cài tác vụ Task Scheduler `MONSPORT-Maintain` chạy mỗi 30 phút: `node D:\MON-Sport\scripts\maintain.mjs --once` (chọn "Run only when user is logged on") | Cấu hình lâu dài trên máy người dùng và cần token `gh`/`gcloud` trong keyring của người dùng |

### Đã chốt

| # | Quyết định | Ngày | Nguồn |
|---|---|---|---|
| 81 | Bỏ hẳn Gemini 4 Argon khỏi quy trình: gói Google AI Pro không có Argon, và lệnh `agy --model gemini-4-argon-high` lỗi ngay (không phải lỗi quota), nên `agy-run.mjs` dừng run thay vì chuyển model. Coder: Hydrogen, rồi Claude. Reviewer: Neon, rồi Opus. Model Gemini dùng chung một hạn mức, nên không có model Gemini dự phòng. `ci-autofix` mặc định `gemini-4-hydrogen-medium`. Steward bỏ lệnh `argon:`. Phiên Antigravity tự lên plan thì dùng Orchestrator (Neon High lên plan, Hydrogen High thực thi). Coder headless nhận plan của Claude Code nên vẫn chạy Hydrogen. Thay phần Argon của dòng 73, 75, 80. Lời người dùng: "tìm hiểu thêm Orchestrator như trong ảnh luôn rồi chỉnh lại trong quy trình", "bỏ hẳn argon khỏi quy trình rồi tiếp tục làm". | 03/12/2026 | người dùng |
| 80 | Lệnh cho steward trên PR bỏ `@agy`: chủ repo ghi thẳng tên model ở đầu comment, rồi dấu `:` hoặc xuống dòng, ví dụ `carbon: review lại` hoặc `hydrogen: sửa lỗi X`. Tên ngắn `hydrogen`, `argon`, `neon`, `carbon` chạy bản `-high`; tên đầy đủ `gemini-4-<tên>-<mức>` chạy đúng bản đó. `<model>: stop` dừng steward. Câu thường như "Neon review found …" không phải lệnh. Lời người dùng: "phần agy bỏ @ đi rồi ghi thẳng tên model ở trên luôn, chỉ thay đổi thế thôi". | 29/11/2026 | người dùng |
| 79 | Bước nặng (tiền, đồng thời, schema, dữ liệu cá nhân, hoặc lỗi khó của fix ladder) có thêm một lượt Reviewer trên agy `gemini-4-carbon-high`, chạy song song với lượt Neon trong cùng một vòng. Claude Code đối chiếu hai kết quả ở lần review cuối. Lời người dùng: "có thêm model carbon của agy để review task nặng, nếu gặp task khó cứ giao carbon review rồi đối chiếu". | 29/11/2026 | người dùng |
| 75 | Khi Claude hết token tuần (quá 94%), agy không dừng nữa: `agy-run.mjs` bỏ mọi model `claude-*` và chạy tiếp trên model Gemini. Phiên agy kiêm luôn việc lên plan và review lần cuối. Reviewer vẫn là một phiên agy mới `--strong-only` (Neon, rồi Argon). Lời người dùng: "sửa đi vì bạn hết token tôi phải qua agy để làm cho kịp tiến độ dự án". | 20/11/2026 | người dùng |
| 74 | Pull request chỉ đổi tài liệu Markdown cho người đọc (`docs/vi/`, `PROGRESS.md`, `COMPLETED.md`, `HUMAN_DECISIONS.md`, `README.md`) không chạy Reviewer agy. Claude Code đọc diff rồi đăng marker review lần cuối. Code, CI/CD, deploy, bảo mật, `AGENTS.md` và skill vẫn có Reviewer. Lời người dùng: "chỉ liên quan tới code như ci/cd rồi deploy hoặc bảo mật gì đây mới review thôi nha". | 20/11/2026 | người dùng |
| 73 | agy `gemini-4-neon-high` làm Reviewer (`--strong-only`: Neon, rồi Opus, rồi Argon). Claude Code chỉ lên plan và review lần cuối trước khi merge. Coder agy chạy Hydrogen trước Argon. Phép thử: Neon review lại head `adb247f` của PR #290, tìm đúng lỗi medium mà Opus tìm và thêm 2 lỗi medium thật (8 phút so với 2 phút). Thay thứ tự danh sách của dòng 68. Lời người dùng: "dùng neon của agy để review ... ưu tiên dùng hydrogen hơn argon". | 19/11/2026 | người dùng |
| 7 | Chấp nhận F-004 và mở rộng: "accept F-004 (Thêm đề xuất gửi mã OTP để xác minh sdt, dù đăng nhập hoặc đăng kí bằng gmail thì phải xác minh sdt hoặc nếu đăng nhập bằng Zalo thì xác minh bằng zalo)". Tài khoản Google xác minh số bằng OTP qua SMS. Tài khoản Zalo xác minh qua Zalo | 23/10/2026 | người dùng |
| 49 | Agent không merge. Agent làm tới pull request đã review và có check xanh, kèm lệnh chạy thử local. Người dùng chạy local, thấy ổn thì merge, rồi CI/CD deploy. Lỗi sau deploy thì agent sửa trong pull request mới. Lời người dùng: "code test chạy rồi cứ tạo pull chưa merge, khi chạy local tôi thấy ổn thì mới merge vào chờ ci/cd để xem có lỗi gì mới sửa". Release, pre-release và staging hoãn tới khi người dùng yêu cầu: "phần đó lưu lại để lần sau dùng ... Khi tôi nói dùng mới add vào" | 12/11/2026 | người dùng |
| 50 | Thay dòng 49. Agent tự merge pull request đã sẵn sàng bằng `node scripts/merge.mjs <n>`, theo thứ tự merge: check xanh và review marker sạch trên head hiện tại. `gh pr merge` vẫn bị chặn. Sau merge, agent kiểm tra deploy và service live. Lời người dùng: "tự động merge để làm cũng như các PR còn lại, tôi cho phép hết"; chọn "Cho sửa settings". | 13/11/2026 | người dùng |
| 62 | Web bỏ giao diện cũ và theo mẫu ở `docs/vi/design/web-ui-v3/` (ADR 0009). App mobile giữ `DESIGN.md`. Nút chưa có chức năng hiện "Sắp ra mắt". Lời người dùng: "xóa sạch giao diện cũ, dùng giao diện mới này (chỉ web), những tính năng chưa làm khi ấn nút cứ ghi là sắp ra mắt". | 14/11/2026 | người dùng |
| 65 | Web co giãn theo quy tắc do agent tự viết trong `docs/vi/design/web-responsive.md`. Bỏ quy tắc 390px cũ của `DESIGN.md` cho web và các `@media` của mẫu. Câu hỏi cũ: "Web có còn phải dùng được ở màn rộng 390px không? Mẫu chỉ thu hẹp tới 720px". Lời người dùng: "Bỏ hết các quy tắc cũ, dùng quy tắc của bạn mà không phụ thuộc vào khuôn mẫu rồi viết lại ý tưởng đó ra là được". | 14/11/2026 | người dùng |
| 67 | agy dùng `gemini-4-hydrogen-high` thay `gemini-3.8-flash-high`. Lời người dùng: "hiện tại có agy hydrogen nên dùng nó effort high thay thì 3.8". | 14/11/2026 | người dùng |
| 63 | Web mới giữ tên "MONSPORT", không dùng "Ra Sân" của mẫu. Lời người dùng: "63, 64, 68, giữ theo mặc định". | 14/11/2026 | người dùng, F-033 |
| 64 | Web mới dùng "trận", "đơn vị" theo intake, không dùng "kèo", "cụm sân" của mẫu. Lời người dùng: "63, 64, 68, giữ theo mặc định". | 14/11/2026 | người dùng, F-033 |
| 66 | Trang đầu của chủ sân sau đăng nhập là "Tổng quan" (`/chu-san/tong-quan`). Mặc định cũ là "Yêu cầu". Nhân viên vẫn vào "Lịch sân". Lời người dùng: "66 vào trang Tổng quan". | 14/11/2026 | người dùng, F-033 |
| 68 | `gemini-4-hydrogen-high` đứng đúng chỗ của 3.8 (cuối danh sách) trong `scripts/agy-run.mjs`. Swarm chạy trên Hydrogen. Lời người dùng: "63, 64, 68, giữ theo mặc định". | 14/11/2026 | người dùng |
| 10a | "làm theo cách hiện tại": bảng admin vẫn đếm người dùng tạo booking `APP`, vào trận, hoặc làm host trong tuần. Số lần đăng nhập (`User.lastLoginAt`) chỉ là đề xuất, chỉ làm khi người dùng đồng ý | 23/10/2026 | người dùng, F-016 |
| 26 | Duyệt ADR 0008 (máy chủ MCP cho AI đặt sân và connector), đổi intake để thêm MCP vào phạm vi. Agent hiểu đây là lệnh bắt đầu MCP khi làm được. Chỉ bước 2 của kế hoạch (lớp công cụ, không xác thực ngoài, không đổi schema) chạy ngay, brief F-036. PAT (bước 3) và OAuth (bước 4) cần brief riêng và `rule-review`. Vẫn mở: GPS (bước 1b) và công cụ cho chủ sân và admin (dòng 27). Lời người dùng: "Bắt đầu port app mobile cho W1, làm phần dọn dẹp, nếu được làm MCP, chạy verify-flow." | 16/11/2026 | người dùng, ADR 0008 |

## Lời gốc từ 05/12/2026

| # | Lời người dùng | Ngày |
|---|---|---|
| 92 | "chia ra 2 phần là en và vi, và lúc bạn làm việc chỉ đọc en và bản vi dùng hyhorgen hoặc haiku để dịch qua" (ADR 0010) | 05/12/2026 |
