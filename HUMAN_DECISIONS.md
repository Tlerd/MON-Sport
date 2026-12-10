# Quyết định cần người chốt

File này đi cùng `PROGRESS.md`. `PROGRESS.md` giữ bước tiếp theo. File này giữ việc còn chờ người dùng chốt hoặc làm, và quy tắc người dùng đã chốt còn hiệu lực. Lời gốc và các dòng cũ nằm ở `docs/en/quyet-dinh/2026/12/2026-12-03-quyet-dinh-luu-tru.md`.

## Quy tắc cho agent

- Đọc file này ngay sau `PROGRESS.md` khi bắt đầu phiên.
- Không dừng việc để hỏi. Làm theo cột "Mặc định" và ghi quyết định ở brief hoặc PR, theo mục "Autonomy" của `AGENTS.md`.
- Khi một việc mới cần người chốt, thêm một dòng vào "Đang mở" trong cùng PR với việc đó.
- Khi người dùng trả lời, chuyển dòng sang "Đã chốt" với ngày trả lời. Ghi lời gốc của người dùng vào `docs/en/quyet-dinh/2026/12/2026-12-03-quyet-dinh-luu-tru.md`, và chỉ ghi quyết định ngắn ở đây.
- Giữ số thứ tự cũ. Brief và ADR gọi quyết định theo số.
- Không xóa dòng. Khi một dòng bị dòng mới thay, hoặc mặc định đã làm xong và không còn chờ ai, chuyển nguyên văn dòng đó sang `docs/en/quyet-dinh/2026/12/2026-12-03-quyet-dinh-luu-tru.md` trong cùng PR.

## Đang mở

Cột "Chặn" ghi việc dừng lại vì câu hỏi. "Không" nghĩa là việc vẫn chạy theo mặc định.

| # | Câu hỏi | Mặc định đang chạy | Chặn | Nguồn |
|---|---|---|---|---|
| 1 | Số sân của mỗi đơn vị, cỡ sân bóng đá, và thành phố | Dữ liệu demo | Thử nghiệm thật | intake |
| 2 | Ngày thử nghiệm | Chưa có | Thử nghiệm thật | intake |
| 3 | Số booking mỗi ngày sau 6 tháng | Chưa có | Cỡ hạ tầng | intake |
| 4 | Luật 91/2025 có đòi nhiều hơn ô đồng ý và thông báo của F-003 không? Văn bản cuối của `PRIVACY_NOTICE` (`packages/shared/src/account.ts`). Cần người tư vấn pháp lý | Ô đồng ý và thông báo hiện có | Thử nghiệm thật | F-003 |
| 5 | Bản dùng thử Google Cloud có thành bản chạy thật không (ADR 0003)? Giữ `--no-cpu-throttling` cho Web Push (ADR 0005)? | Giữ cờ này | Không | F-014 |
| 6 | Dữ liệu chủ sân có cần đồng ý riêng không? Tới khi có chức năng xóa tài khoản, admin xóa tay khi được yêu cầu | Admin xóa tay | Không | F-003 |
| 8 | Giới hạn của BR-30 có hợp với đơn vị mà người chơi dùng chung một Wi-Fi không? Kiểm sau tuần thử nghiệm đầu | Giới hạn hiện có | Không | F-006 |
| 9 | (a) Tìm kiếm có chọn sẵn sân khi chỉ một sân khớp không? (b) Hủy có báo bên kia không? Chủ sân có được hủy sau giờ bắt đầu không? (c) Người chơi khác có cần số của host không? | (a) không (b) không báo, không hủy sau giờ bắt đầu (c) không | Không | F-009, F-010, F-012 |
| 11 | Chọn nhà cung cấp SMS và đăng ký brandname. Làm các bước Google console của brief F-004, rồi gửi client ID | Chưa có | F-004 bước 4 (live), rồi F-018 | F-004 |
| 27 | Chủ sân và admin có công cụ MCP không? | Không. Chỉ công cụ cho người dùng | Không | `docs/en/design/2026/11/2026-11-03-ke-hoach-mcp.md` |
| 45 | Đăng ký bằng số điện thoại và mật khẩu có cần OTP xác minh số không? Có phí SMS | Không cần OTP | Không | QA F-027 |
| 46 | Đăng xuất có cần hủy phiên ở server không? Cookie bị chép dùng được 30 ngày | Chỉ xóa cookie | Không | QA F-027 |
| 54 | Duyệt intake V2 (`proposed`) và thứ tự W1 đến W7 của `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`. W6 (thanh toán) chưa làm khi bạn chưa duyệt | Agent làm theo thứ tự của kế hoạch | W6 | V2 |
| 55 | Tên ba mức trình độ | Mới chơi, Trung bình, Khá | Không | F-029 |
| 56 | Luồng Google có bắt chọn trình độ khi đăng ký không? | Không | Không | F-029 |
| 57 | Đặt cố định: buổi trùng giờ bỏ và báo, hay hủy cả chuỗi? | Bỏ và báo | Không | F-030 |
| 58 | Số tuần tối đa của đặt cố định | 12 | Không | F-030 |
| 59 | Nhân viên có hủy booking và đánh dấu đã thu tiền không? | Không | Không | F-031 |
| 60 | Luật tính điểm uy tín và vắng mặt | 1 đến 5 sao, hoặc Vắng mặt. Điểm là trung bình sao và số lần vắng | Không | F-032 |
| 61 | Ai thấy điểm uy tín? | Chỉ host, trong hàng chờ | Không | F-032 |
| 69 | Mã truy cập cá nhân cho MCP: tối đa bao nhiêu mã, hạn bao lâu? | 5 mã còn hiệu lực, hạn 30 hoặc 90 ngày (BR-59) | Không | F-037 |
| 70 | Có cần lệnh stdio (cầu nối cục bộ) cho MCP không? | Không làm | Không | F-037 |
| 71 | Kết nối OAuth cho MCP: tối đa bao nhiêu, token sống bao lâu? | 10 kết nối. Access token 1 giờ. Refresh token xoay vòng, hết hạn sau 30 ngày không dùng. Kết nối sống tối đa 90 ngày (BR-60) | Không | F-038 |
| 72 | Máy chủ cấp phép nhận `client_id` (CIMD) từ host nào? | Chỉ `claude.ai`, thêm bằng `OAUTH_CIMD_HOSTS`. Không mở DCR | Không | F-038 |
| 76 | Thêm `ANTHROPIC_API_KEY` vào GitHub để chạy vòng Maintain trên GitHub không? | Chạy trên máy dev qua Task Scheduler | Không | `docs/en/design/2026/11/2026-11-10-ke-hoach-maintain.md` |
| 77 | Ngoài email GitHub khi có issue `maintain` mới, có cần báo qua Telegram không? | Chỉ email GitHub | Không | `docs/en/design/2026/11/2026-11-10-ke-hoach-maintain.md` |
| 78 | Khi nào chuyển `.github/approval-policy.json` từ `observe` sang `enforce`? Ở `enforce`, PR đổi harness chỉ merge bằng `node scripts/merge.mjs <n> --human`, và PR đổi schema, đặt sân, trận, tài chính, đăng nhập, quản trị, MCP hoặc dữ liệu cá nhân cần marker `rule-review` sạch | `observe`: `merge.mjs` chỉ in `POLICY (observe)` | Không | issue #323 |
| 82 | Lập pháp nhân cho MONSPORT. Luật 122/2025/QH15, Điều 14 khoản 2 bắt chủ quản nền tảng trung gian là pháp nhân | Chưa có. Agent không làm thay | Thử nghiệm thật | `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` |
| 83 | Đăng ký nền tảng thương mại điện tử trung gian với Bộ Công Thương (Nghị định 248/2026, Điều 25 đến 27). Cần dòng 82 trước | Chưa đăng ký. Bản live chỉ chạy dữ liệu demo | Thử nghiệm thật | `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` |
| 84 | Nơi lưu dữ liệu: giữ Google Cloud Singapore và nộp hồ sơ chuyển dữ liệu ra nước ngoài trong 60 ngày (Luật 91/2025, Điều 20), hay chuyển máy chủ về Việt Nam (Luật An ninh mạng 2025, Điều 25 khoản 3, bắt buộc khi đã là doanh nghiệp)? Dù chọn gì, nộp hồ sơ đánh giá tác động xử lý dữ liệu (Điều 21) và ký hợp đồng xử lý dữ liệu với Google Cloud và nhà cung cấp SMS (Điều 37). Cần ADR | Giữ Singapore, chưa nộp hồ sơ | Thử nghiệm thật | `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` |
| 85 | Tra và nộp đơn nhãn hiệu MONSPORT tại Cục Sở hữu trí tuệ | Giữ tên MONSPORT (dòng 63), chưa nộp đơn | Không | `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` |
| 86 | Luật sư trả lời: dòng 4, phòng chờ có là mạng xã hội theo Nghị định 147/2024 không, nghĩa vụ lưu dữ liệu tại Việt Nam, và duyệt văn bản điều khoản, quy chế, chính sách bảo mật | Không thêm trò chuyện hay bình luận. Agent viết bản nháp văn bản (brief F-043) | Thử nghiệm thật | `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` |
| 87 | Nghị định 333/2026, Điều 16 bắt xác thực tài khoản bằng số di động Việt Nam. Thay mặc định "không OTP" của dòng 45? Cần nhà cung cấp SMS (dòng 11) | Agent làm OTP bắt buộc (brief F-048) khi có nhà cung cấp SMS. Tới lúc đó dòng 45 giữ nguyên | Thử nghiệm thật | `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` |
| 88 | Mẫu web "Ra Sân" (ADR 0009) lấy từ đâu? Bạn có quyền dùng bố cục và hình của nó không? | Giữ giao diện hiện tại | Không | `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` |
| 89 | Đóng đăng ký công khai tới khi có pháp nhân và đăng ký Bộ Công Thương? Nguồn: Luật 122/2025 Đ14 K2, NĐ 248/2026 Đ25 K1 | Giữ mở, vì bản live chỉ có dữ liệu demo | Không | F-043 |
| 90 | Đầu mối liên hệ và thời hạn giải quyết khiếu nại | Kênh chưa mở. Khi mở: 2 ngày làm việc phản hồi đầu, 7 ngày làm việc thương lượng | Không | F-043 |
| 91 | Người dùng dưới 16 tuổi: hỏi tuổi và xin đồng ý của người đại diện khi đăng ký? Mặc định an toàn: có. Nguồn: Luật 91/2025 Điều 24. Tuổi 16 cần đối chiếu Luật Trẻ em | Chưa làm, văn bản nói app chưa xác minh tuổi | Thử nghiệm thật | F-043 |
| 93 | Làm bản thử Rust (bước 1 đến 5 của kế hoạch Rust) trước brief F-045, hay làm F-045 trước? | Bản thử Rust trước, trừ khi đã có ngày thử nghiệm thật (dòng 2) | Không | ADR 0011 |
| 94 | Sau khi bỏ NestJS (bước 16), giữ tên `apps/api-rs` hay đổi lại thành `apps/api`? | Dùng `apps/api-rs` khi chạy song song, đổi lại `apps/api` ở bước 16 | Không | ADR 0011 |
| 95 | Sau bước 16, `packages/shared` vẫn viết tay (có test đối chiếu với Rust), hay sinh kiểu TypeScript từ OpenAPI của Rust? | Viết tay, có test đối chiếu trong `harness/contract-parity/` | Không | ADR 0011 |
| 96 | Hạ Cloud Run từ `--memory=512Mi` xuống `--memory=256Mi` sau khi chỉ còn Rust (bước 15)? | Hạ, nếu số đo ở bước 5 cho RSS `<= 128 MiB` khi có tải | Bước 15 | ADR 0011 |

Các câu hỏi chi tiết giao diện có mặc định đã làm xong (dòng 10, 12 đến 25, 28 đến 44, 47, 48, 51 đến 53) nằm ở `docs/en/quyet-dinh/2026/12/2026-12-03-quyet-dinh-luu-tru.md`. Bạn vẫn trả lời được bất kỳ lúc nào.

## Việc chỉ người dùng làm được

| Việc | Vì sao agent không làm được |
|---|---|
| Chạy `verify-flow` trên bản live: `node .agents/skills/verify-flow/scripts/run.mjs --target live` | Cần máy và tài khoản của người dùng (`D:/runenv/verify.env`). Agent không đăng nhập bản live bằng mật khẩu |
| Kiểm UC-14 (Web Push) trên máy Android thật. Lần thử 21/10/2026 thất bại, sửa bởi PR #94 và #101, chưa thử lại | Cần máy thật |
| Cài tác vụ Task Scheduler `MONSPORT-Maintain` chạy mỗi 30 phút: `node D:\MON-Sport\scripts\maintain.mjs --once` ("Run only when user is logged on") | Cấu hình trên máy người dùng, cần token `gh` và `gcloud` của người dùng |

## Đã chốt

Quy tắc còn hiệu lực. Lời gốc ở `docs/en/quyet-dinh/2026/12/2026-12-03-quyet-dinh-luu-tru.md`.

| # | Quyết định | Ngày |
|---|---|---|
| 100 | Không xóa hẳn NestJS. Ở bước 16, giữ code cũ trên nhánh `archive/nestjs-api` kèm tag để làm backup, rồi mới gỡ khỏi `main`. Code Rust nằm riêng, ráp với NestJS qua proxy | 09/12/2026 |
| 99 | Tài liệu trong `docs/en/` và `docs/vi/` xếp theo loại, rồi năm, rồi tháng: `docs/<en\|vi>/<loại>/<YYYY>/<MM>/<YYYY-MM-DD>-<tên>.md`. Ngày là ngày tạo tài liệu. Hai bản en và vi giữ cùng đường dẫn. `README.md` của một loại nằm ngay trong thư mục loại | 07/12/2026 |
| 98 | Chuyển backend sang Rust (Axum + SQLx) theo cách strangler: Rust chạy cạnh NestJS trên cùng database, chuyển từng module. Làm bản thử (bước 1 đến 5) trước, rồi xét cổng đi tiếp hay dừng (ADR 0011) | 07/12/2026 |
| 92 | Tài liệu chia hai phần: `docs/en/` là bản gốc tiếng Anh, agent chỉ đọc và sửa bản này. `docs/vi/` là bản dịch tiếng Việt cho người dùng, do Hydrogen hoặc Haiku dịch (`pnpm docs:vi`). Sửa phần nguồn sự thật của ADR 0002 (ADR 0010) | 05/12/2026 |
| 81 | Model agy: coder Hydrogen, rồi Claude. Reviewer Neon, rồi Opus. Không có model Gemini dự phòng, vì các model Gemini dùng chung một hạn mức. Không dùng Argon (gói Google AI Pro không có). `ci-autofix` mặc định `gemini-4-hydrogen-medium`. Phiên Antigravity tự lên plan thì dùng Orchestrator (Neon High lên plan, Hydrogen High thực thi). Coder headless nhận plan của Claude Code nên chạy Hydrogen. Swarm bỏ ngày 10/12/2026. Thay dòng 67, 68 và phần Argon của dòng 73, 75, 80 | 03/12/2026 |
| 80 | Lệnh cho steward trên PR: ghi tên model ở đầu comment, rồi `:` hoặc xuống dòng, ví dụ `carbon: review lại`. Tên ngắn `hydrogen`, `neon`, `carbon` chạy bản `-high`. Tên đầy đủ `gemini-4-<tên>-<mức>` chạy đúng bản đó. `<model>: stop` dừng steward | 29/11/2026 |
| 79 | Bước nặng (tiền, đồng thời, schema, dữ liệu cá nhân, lỗi khó của fix ladder) có thêm lượt Reviewer `gemini-4-carbon-high` song song với Neon. Claude Code đối chiếu hai kết quả. Bỏ ngày 10/12/2026 (chủ dự án đồng ý): chỉ còn Neon | 29/11/2026 |
| 75 | Khi Claude hết token tuần (quá 94%), `agy-run.mjs` bỏ mọi model `claude-*` và chạy tiếp trên Gemini. Phiên agy kiêm lên plan và review lần cuối. Reviewer vẫn là một phiên agy mới `--strong-only` | 20/11/2026 |
| 74 | PR chỉ đổi tài liệu Markdown (`docs/`, `PROGRESS.md`, `COMPLETED.md`, `HUMAN_DECISIONS.md`, `README.md`) không chạy Reviewer agy. Claude Code đọc diff và đăng marker. Code, CI/CD, deploy, bảo mật, `AGENTS.md` và skill vẫn có Reviewer. Mở rộng 10/12/2026 (chủ dự án đồng ý): PR không khớp quy tắc nào của `.github/approval-policy.json` cũng không chạy Reviewer agy | 20/11/2026 |
| 73 | agy `gemini-4-neon-high` làm Reviewer. Claude Code lên plan và review lần cuối trước khi merge | 19/11/2026 |
| 66 | Trang đầu của chủ sân sau đăng nhập là "Tổng quan" (`/chu-san/tong-quan`). Nhân viên vào "Lịch sân" | 14/11/2026 |
| 65 | Web co giãn theo `docs/en/design/2026/11/2026-11-14-web-responsive.md`. Bỏ quy tắc 390px cũ của `DESIGN.md` cho web | 14/11/2026 |
| 64 | Web dùng "trận", "đơn vị" theo intake, không dùng "kèo", "cụm sân" | 14/11/2026 |
| 63 | Web giữ tên "MONSPORT" | 14/11/2026 |
| 62 | Web theo mẫu `docs/en/design/2026/11/2026-11-14-web-ui-v3/` (ADR 0009). App mobile giữ `DESIGN.md`. Nút chưa có chức năng hiện "Sắp ra mắt" | 14/11/2026 |
| 50 | Agent tự merge PR sẵn sàng bằng `node scripts/merge.mjs <n>`: check xanh và review marker sạch trên head hiện tại. `gh pr merge` bị chặn. Sau merge, agent kiểm deploy và service live. Thay phần "agent không merge" của dòng 49 | 13/11/2026 |
| 49 | Release, pre-release và staging hoãn tới khi người dùng yêu cầu | 12/11/2026 |
| 26 | Duyệt ADR 0008 (MCP cho AI đặt sân). Vẫn mở: GPS (bước 1b) và công cụ cho chủ sân và admin (dòng 27) | 16/11/2026 |
| 10a | Bảng admin đếm người dùng tạo booking `APP`, vào trận, hoặc làm host trong tuần. `User.lastLoginAt` chỉ làm khi người dùng đồng ý | 23/10/2026 |
| 7 | Tài khoản Google xác minh số bằng OTP qua SMS. Tài khoản Zalo xác minh qua Zalo | 23/10/2026 |
