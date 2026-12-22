---
style: ste80
lang: en
---
<!-- vi: translated from docs/en/design/2026/11/2026-11-10-ke-hoach-maintain.md sha256:ee633bed9d8c. Edit the English file, then run pnpm docs:vi. -->

# Kế hoạch: Giai đoạn Maintain (vòng lặp giám sát tự động)

Đã bị thay thế ngày 2026-12-22: chủ dự án đã xóa `scripts/maintain.mjs`, vì không có tác vụ nào chạy nó. Chỉ còn mục "Khoảng trống cho việc tính SLO" vẫn được dùng, bởi skill `sre-ops`.

Trạng thái: đã duyệt, 2026-11-10. Chủ dự án đã duyệt kế hoạch và thứ tự của 4 giai đoạn ("Duyệt, merge"). Giai đoạn 1 bắt đầu sau khi chuỗi PR F-028 được merge.

Trạng thái (2026-12-03): giai đoạn 1 đã hoàn thành (PR #316): `scripts/maintain.mjs`, `scripts/maintain-bands.json`, `scripts/check-log.mjs`, và các bài test. Giai đoạn 2 (`chore/maintain-diagnose`), giai đoạn 3, và giai đoạn 4 vẫn đang mở. Các câu hỏi trong mục "Các mục đang mở" đã được chuyển vào `HUMAN_DECISIONS.md`: dòng 76 (`ANTHROPIC_API_KEY`), dòng 77 (Telegram), và dòng cho tác vụ Task Scheduler `MONSPORT-Maintain`.

Nguồn: người dùng, 2026-11-10 ("Lập kế hoạch"), sau khi so sánh repo với 6 giai đoạn của playbook. Tham khảo: [The AI-native SDLC playbook](https://claude.com/blog/the-ai-native-sdlc-playbook), các mục "Stage 6 – Maintain" và "Recurring codebase scans".

## Mục tiêu

Repo đã có Plan, Design, Build, Test, và Deploy. Maintain đang bị thiếu. Chưa có gì giám sát CI và live sau khi deploy.

Kết quả bắt buộc:

- Một lỗi trong CI hoặc trên live tự động tạo một phát hiện kèm bằng chứng. Không ai phải kích hoạt việc này.
- Các phát hiện đi vào một hàng đợi phân loại. Chủ dự án chọn sửa ngay, lên lịch, hoặc bỏ qua.
- Một phát hiện được chọn đi qua cùng quy trình làm việc như mọi công việc khác: một nhánh `fix/<slug>`, một PR, và một Reviewer. Agent merge bằng `node scripts/merge.mjs <n>` (`HUMAN_DECISIONS.md` dòng 50).

## Trạng thái hiện tại (2026-11-10)

| Nguồn | Dữ liệu |
|---|---|
| CI (`gh run list --workflow ci --limit 200`) | 182 pass, 6 fail, 12 cancel. 5 trong 6 lần fail nằm trên các nhánh PR. 7 lần chạy cần chạy lại |
| Commit hook | `AC-31` (`google-auth.e2e.test.ts`) và `AC-9` (`VenueScreen.test.tsx`) đã fail nhiều lần vào ngày 2026-11-10. `scripts/check.mjs` không lưu kết quả, nên không có chỉ số |
| Live | `deploy.yml` kiểm tra `/api/health` ngay sau khi deploy và rollback khi gặp lỗi. Sau đó, không có gì giám sát nó. `gcloud logging read` trên máy dev đọc log Cloud Run. Không có phản hồi 5xx nào trong 7 ngày qua |
| Mẫu có sẵn | `scripts/ci-autofix.mjs` là trình quản lý cho các PR gắn nhãn `agent-autofix` (issue #321). Mỗi lượt nó làm một việc theo thứ tự: các lệnh `<model>: stop`, `<model>: <request>` (ví dụ `carbon: review lại`), xung đột merge, CI đỏ, và các phát hiện mức high hoặc medium của Reviewer. Quy tắc quyết định nằm trong `scripts/steward-rules.mjs`. Nó chạy agent trong một worktree riêng, loại bỏ token khỏi môi trường, cấm `.skip`, và cấm sửa `.github/`, `scripts/`, và `harness/` |
| Quyền | GitHub chỉ có các biến GCP và không có secret Anthropic. Máy dev đã đăng nhập `claude`, `gh`, và `gcloud` |

## Các quyết định (Giả định)

| Mục | Quyết định | Lý do |
|---|---|---|
| Nơi chạy | Task Scheduler trên máy dev, giống `ci-autofix` và usage guard | Không cần secret GitHub mới. `claude`, `gh`, và `gcloud` đã được đăng nhập sẵn. Khi `ANTHROPIC_API_KEY` có trên GitHub, chuyển sang workflow `schedule` |
| Phát hiện | Script tất định `scripts/maintain.mjs`. Script không gọi model | Playbook: việc phát hiện luôn mang tính tất định. Model chỉ chạy sau khi vượt ngưỡng |
| Ngưỡng | Ngưỡng tuyệt đối trong `scripts/maintain-bands.json`. Sau 30 ngày có dữ liệu, cân nhắc trung bình và độ lệch chuẩn (σ) | Kích thước mẫu nhỏ: 6 lần lỗi trên 200, và live mới chỉ có dữ liệu demo. σ trên số lượng nhỏ tạo ra nhiều báo động giả |
| Định dạng ngưỡng | JSON, không dùng YAML | Repo không có thư viện phân tích cú pháp YAML. Không thêm dependency |
| Hàng đợi phân loại | Issue GitHub có nhãn `maintain`, dùng mẫu `.github/ISSUE_TEMPLATE/maintain-finding.md` | Intake là nguồn chân lý (ADR 0002). Một phát hiện nhỏ hơn một intake. Issue vốn là nơi một brief bắt đầu |
| Mẫu issue | Các mục từ `intent.md` trong playbook: Problem, Evidence, Proposed outcome, Affected parts, Constraints, Open questions | Agent và con người có thể đọc cùng một mẫu |
| Chống trùng lặp | Mỗi khóa (chỉ số + tên test hoặc đường dẫn) chỉ có một issue đang mở. Các lần vi phạm sau thêm một bình luận vào issue đó | Một flaky test không được mở 10 issue |
| Các model | Phát hiện: không dùng model. Chẩn đoán: Sonnet ở chế độ `--permission-mode plan` (chỉ đọc). Sửa: thứ tự coder từ `agent-workflow`. Phát hiện liên quan đến tiền, concurrency, schema, hoặc dữ liệu cá nhân: Opus lập kế hoạch và review | Theo phân chia model của người dùng ngày 2026-11-10 và `AGENTS.md` |
| Thông báo | GitHub gửi email khi có issue mới mở. Không thêm kênh nào khác trong giai đoạn 1 | Không cần cấu hình mới |

Agent không bao giờ làm những điều sau trong vòng lặp Maintain:

- Thêm `.skip`, `.only`, hoặc `.todo` vào một bài test để "cách ly" một flaky test. Việc này làm yếu `pnpm check`.
- Sửa CI, hook, `scripts/`, hoặc `harness/` trong một PR tự động.
- Rollback live, thay đổi lưu lượng Cloud Run, hoặc push lên `main`.
- Đưa số điện thoại, tên, chuỗi truy vấn, hoặc nội dung request vào issue hoặc log (`REVIEW.md`, Luật 91/2025).

## Chỉ số và các mức hành động

| Chỉ số | Đo lường gì | Nguồn |
|---|---|---|
| `main_fail` | Số lần chạy `ci` bị lỗi trên `main` (sự kiện `push`) trong 7 ngày. Loại trừ PR: một PR đỏ là bình thường. Loại trừ các lần chạy bị hủy | `gh run list --workflow ci --branch main --event push --json conclusion,createdAt` |
| `flaky_test` | Số lần một bài test fail rồi pass trên cùng một nội dung code, trong 7 ngày | CI: các lần chạy có `attempt > 1` và kết quả cuối cùng pass. Đọc tên bài test từ lần thử đầu tiên bằng `gh run view <id> --attempt 1 --log-failed`. Hook: file log của `scripts/check-log.mjs`. Khóa cho mỗi lần chạy là hash của cây code (index tạm thời, `git add -A`, `git write-tree`), không phải HEAD. Chỉ đếm khi một lần fail và một lần pass có cùng hash |
| `live_5xx` | Số phản hồi 5xx từ dịch vụ `monsport` trong 1 giờ | Cloud Logging REST API (`entries:list`) qua `fetch`, với token từ `gcloud auth print-access-token`. Không truyền bộ lọc chứa `>` trên dòng lệnh: trên Windows `gcloud` là `gcloud.cmd`, và cmd.exe coi `>` là chuyển hướng |
| `live_health` | `/api/health` không trả về 200 trong 2 lần kiểm tra liên tiếp, cách nhau 30 giây, trong cùng một lần chạy | `fetch` tới URL dịch vụ. Đọc URL từ `gcloud run services describe monsport --region asia-southeast1 --format="value(status.url)"` |

Mỗi chỉ số có ba mức:

1. **log**: script ghi một dòng JSON vào `%LOCALAPPDATA%/monsport/maintain.jsonl`.
2. **diagnose**: script mở một issue, hoặc thêm bình luận vào một issue đang mở có cùng khóa. Từ giai đoạn 2, Sonnet chẩn đoán trước khi script mở issue.
3. **propose**: chỉ ở giai đoạn 3 và chỉ dành cho `flaky_test`. Agent mở một PR `fix/<slug>` để sửa nguyên nhân gốc. PR đi qua một Reviewer như mọi PR khác.

`scripts/maintain-bands.json` ban đầu (`null` nghĩa là chỉ số không có mức đó):

```json
{
  "main_fail": { "window": "7d", "log": 1, "diagnose": 2, "propose": null },
  "flaky_test": { "window": "7d", "log": 1, "diagnose": 2, "propose": 3 },
  "live_5xx": { "window": "1h", "log": 1, "diagnose": 5, "propose": null },
  "live_health": { "window": "2 checks", "log": null, "diagnose": 1, "propose": null }
}
```

## Các giai đoạn

Mỗi giai đoạn là một PR `chore/<slug>` riêng có một Reviewer. Viết test trước khi viết code.

### Giai đoạn 1: phát hiện và tạo issue (`chore/maintain-detect`)

| File | Thay đổi |
|---|---|
| `harness/maintain.test.mjs` | Các bài test mới. Đúng mức cho các giá trị và ngưỡng. Khóa chống trùng lặp. Nội dung issue có đủ 6 mục và không có số điện thoại hay chuỗi truy vấn. `--dry-run` không gọi `gh issue create`. Trên Windows, không có đối số nào đi qua cmd.exe |
| `scripts/maintain.mjs` | Script mới. Các cờ `--dry-run` và `--once`. Lần chạy đầu tiên tạo các nhãn `maintain`, `maintain-dismissed`, và `maintain-fix` qua `gh label create <label> --force`. Đọc 4 chỉ số, so sánh với ngưỡng, ghi log, và mở hoặc bình luận trên các issue |
| `scripts/maintain-bands.json` | File mới, nội dung như trên |
| `harness/check-log.test.mjs` | Các bài test mới cho `scripts/check-log.mjs`: đúng dòng log, khóa là hash cây code, không ghi khi `CI` được đặt, lỗi ghi file không làm thay đổi kết quả |
| `scripts/check-log.mjs` | Module mới. Tạo và ghi một dòng JSON: dấu thời gian, hash cây code, bước bị lỗi, tên bài test bị lỗi. Không ghi khi `CI` được đặt. Đường dẫn: biến `MONSPORT_CHECK_LOG`, nếu không có thì `LOCALAPPDATA`, rồi `HOME`, giống `ci-autofix.mjs`. Mọi lỗi ghi file nằm trong try/catch. Trong `pre-commit`, git đặt `GIT_INDEX_FILE`, nên module dùng một index tạm thời riêng để tính hash. Trích xuất tên bài test bị lỗi từ đầu ra vitest: kiểm tra định dạng này trước khi viết trình phân tích |
| `scripts/check.mjs` | Gọi `check-log.mjs` một lần ở cuối. Kết quả kiểm tra và mã thoát không thay đổi |
| `.github/ISSUE_TEMPLATE/maintain-finding.md` | Mẫu mới, 6 mục |
| `package.json` | Thêm `"maintain": "node scripts/maintain.mjs"` |
| `AGENTS.md` | Thêm một dòng `pnpm maintain` vào mục Commands |
| `.agents/skills/agent-workflow/SKILL.md` | Thêm một mục "Maintain": cách phân loại một issue `maintain`. Khi đã sửa, thêm một bài test hồi quy có số issue trong tên |
| `PROGRESS.md`, `HUMAN_DECISIONS.md` | Thêm bước tiếp theo, và dòng "cài đặt tác vụ Task Scheduler" vào mục "Việc chỉ người dùng làm" |

Bước của người dùng sau khi PR được merge: tạo tác vụ Task Scheduler `MONSPORT-Maintain`, chạy mỗi 30 phút: `node D:\MON-Sport\scripts\maintain.mjs --once`. Agent không tạo tác vụ này vì đây là cấu hình lưu trữ lâu dài trên máy của người dùng.

### Giai đoạn 2: chẩn đoán với Sonnet (`chore/maintain-diagnose`)

- Ở mức diagnose, script chạy `claude -p --model sonnet --permission-mode plan` kèm bằng chứng chỉ số.
- Prompt nằm trong `scripts/maintain-prompt.md`. Phản hồi tuân theo 6 mục của mẫu issue.
- Mỗi khóa được chẩn đoán tối đa một lần mỗi ngày để giữ chi phí thấp.
- Môi trường `claude` không có `GH_TOKEN` và không có `GOOGLE_APPLICATION_CREDENTIALS`. Script dùng lại `agentEnv` từ `ci-autofix.mjs`. Script mở issue; model không mở.
- Model chỉ nhận bằng chứng đã được script lọc: mã trạng thái, đường dẫn không có chuỗi truy vấn, số lượng, và tên bài test. Model không nhận `jsonPayload` thô của Cloud Logging.
- Script chạy lại bộ lọc số điện thoại và chuỗi truy vấn của giai đoạn 1 trên phản hồi của model trước khi đăng.
- Kiểm tra trước khi merge: `claude -p --permission-mode plan` thoát sạch mà không cần bước `ExitPlanMode`.

### Giai đoạn 3: đề xuất sửa lỗi cho flaky test (`chore/maintain-propose`)

- Mức propose của `flaky_test` thêm nhãn `maintain-fix` vào issue.
- Một chế độ mới trong `ci-autofix.mjs` đọc nhãn đó. Nó dùng lại worktree riêng, `PROTECTED`, `CHEATS`, và giới hạn 2 lần thử.
- Agent mở một PR `fix/<slug>`. PR đi qua một Reviewer. Agent merge bằng `node scripts/merge.mjs <n>` (`HUMAN_DECISIONS.md` dòng 50).

### Giai đoạn 4: quét định kỳ hàng tuần (`chore/maintain-weekly-scan`)

Mỗi tuần một lần, script mở một issue `maintain` tổng hợp:

- `pnpm audit --prod`: các lỗ hổng mức độ nghiêm trọng high trở lên.
- `@map.md` trên `main` bị cũ (`pnpm map` tạo ra đầu ra khác).
- Số lượng các phát hiện mức low đang hoãn lại trong `PROGRESS.md` và `docs/en/qa/`.

## Đo lường kết quả

| Chỉ báo | Cách đo |
|---|---|
| Chỉ báo sớm | Thời gian từ khi vượt ngưỡng (`maintain.jsonl`) đến khi issue được mở |
| Chỉ báo trễ | Tỷ lệ issue `maintain` được đóng bởi một PR đã merge. Số lượng issue mới có cùng khóa với một issue đã đóng: con số này phải giảm |

Khi chủ dự án đóng một issue với nhãn `maintain-dismissed`, agent xem xét lại ngưỡng của chỉ số đó trong lần chỉnh sửa tiếp theo.

## Khoảng trống cho việc tính SLO (2026-11-29)

Giai đoạn 1 chỉ cảnh báo khi vượt ngưỡng. Nó chưa đủ để tính một SLI hoặc SLO, vì 5 lý do:

- `live_5xx` chỉ đếm lỗi 5xx. Script không đếm tổng số request, nên không có tỷ lệ lỗi. Nó đọc tối đa 100 mục và không phân trang.
- Không có độ trễ. Không có code nào đọc `httpRequest.latency` hoặc chỉ số `run.googleapis.com/request_latencies`. `apps/api` không có interceptor hoặc logger cho request.
- Không có mục tiêu SLO, ngân sách lỗi, hoặc tốc độ tiêu hao. `maintain-bands.json` chỉ giữ các ngưỡng tức thời.
- Không liên tục. Script chạy trên máy dev, và `.github/workflows` không có `schedule`.
- `maintain.jsonl` chỉ ghi nhận các lần vượt ngưỡng. Nó không lưu lịch sử các lần kiểm tra đạt.

## Rủi ro

| Rủi ro | Biện pháp giảm thiểu |
|---|---|
| Máy dev tắt hoặc ngủ: không có giám sát | Chấp nhận ở giai đoạn 1. Chuyển sang workflow `schedule` trên GitHub khi có `ANTHROPIC_API_KEY` |
| Quá nhiều báo động giả | Ngưỡng tuyệt đối, khóa chống trùng lặp, nhãn `maintain-dismissed` |
| Log Cloud Run chứa dữ liệu cá nhân | Issue chỉ ghi mã trạng thái, đường dẫn không có chuỗi truy vấn, và số lượng. Không có nội dung request nào được ghi log. Các bài test giai đoạn 1 xác minh việc này |
| Agent làm yếu các kiểm tra để "sửa" một flaky test | `CHEATS` và `PROTECTED` trong `ci-autofix.mjs`, cộng với Reviewer |
| Token `gcloud auth print-access-token` bị lộ vào log | Script giữ token trong bộ nhớ. Nó không bao giờ ghi token vào `maintain.jsonl`, issue, hoặc đầu ra |
| Chi phí model | Không dùng model ở mức log. Chẩn đoán chạy tối đa một lần mỗi khóa mỗi ngày |
| Xung đột với các PR F-028 chưa merge | Thứ tự: merge chuỗi PR F-028 trước, rồi mới bắt đầu giai đoạn 1 |

## Các mục đang mở

Các câu hỏi dưới đây đã được chuyển vào `HUMAN_DECISIONS.md` (dòng 76, dòng 77, và dòng Task Scheduler). Bảng này được giữ lại để lưu lịch sử.

| Câu hỏi | Người phụ trách | Mức độ chặn |
|---|---|---|
| Duyệt kế hoạch này và thứ tự của 4 giai đoạn. Đã quyết định ngày 2026-11-10: "Duyệt, merge" | Chủ dự án | Không |
| Cài đặt tác vụ Task Scheduler `MONSPORT-Maintain` sau khi giai đoạn 1 merge. Chọn "Run only when user is logged on" vì token `gh` nằm trong keyring của người dùng | Chủ dự án | Chạy thực tế giai đoạn 1 |
| Thêm `ANTHROPIC_API_KEY` vào GitHub để chạy trên cloud | Chủ dự án | Không. Mặc định chạy trên máy dev |
| Ngoài email GitHub, có cần thông báo Telegram không | Chủ dự án | Không |

Giai đoạn 1 đã bắt đầu, và các câu hỏi này đã được chuyển vào `HUMAN_DECISIONS.md`.
