<!-- vi: translated from docs/en/van-hanh/2026/11/2026-11-02-known-issues.md sha256:da1efc9f5169. Edit the English file, then run pnpm docs:vi. -->
# Các vấn đề đã biết

Các lỗi từng xảy ra trước đây. Khi một lỗi mới trông giống lỗi cũ, hãy áp dụng cách khắc phục trước. Thêm một mục mới khi một lỗi mới tốn hơn 10 phút để xử lý.

## `pnpm check` chạy hàng giờ mà không có đầu ra

- Đã gặp: 2026-11-02, Windows, lệnh chạy nền trong Claude Code `pnpm check 2>&1 | tail -30`. Lần chạy không kết thúc trong 59 phút. Cùng lệnh đó sau này chạy thành công trong 100 giây trên `main`.
- Chưa chứng minh được: nguyên nhân. Các bài kiểm tra (93 tệp), kiểm tra kiểu, và quy tắc biên đều tự chạy xong dưới 100 giây khi chạy riêng lẻ.
- Nguyên nhân có thể: tranh chấp khóa. Một bản checkout chỉ có một khóa. Git hook, Stop hook, và một lệnh `pnpm check` chạy thủ công xếp hàng chờ nhau. Sau đó một Stop hook in ra `Timeout waiting for check lock held by pid <n>`. Chỉ chạy một lần kiểm tra tại một thời điểm. Không bắt đầu lần kiểm tra thứ hai trong khi một lệnh commit hoặc push đang chạy nền.
- Các nghi vấn khác: một khóa cũ còn sót lại trong `%TEMP%/monsport-check-*.lock`, Postgres cục bộ khởi động nguội, hoặc một tiến trình con vẫn giữ ống dẫn đầu ra mở.
- Cách khắc phục: `scripts/check.mjs` hiện dừng một bước sau 8 phút và in ra `TIMEOUT`. Khi bị quá thời gian, hãy làm lần lượt các bước sau:
  1. Xóa `%TEMP%/monsport-check-*.lock` khi không có `pnpm check` nào đang chạy.
  2. Chạy `pnpm db:start`, rồi chạy lại `pnpm check`.
  3. Chạy riêng từng bước để tìm bước bị kẹt: `pnpm exec vitest run`, `pnpm -r --if-present run typecheck`, `pnpm exec depcruise apps packages --output-type err-long`.
- Không chờ một lần chạy im lặng không có đầu ra. Dừng nó sau 5 phút, rồi thực hiện các bước trên.

## Lệnh gọi Bash bị từ chối trong một phiên Claude Code

- Đã gặp: 2026-11-02. Một chuỗi `&&` dài có `mkdir`, `node -e`, và ghi vào `~/.claude/usage-guard/state.json` bị từ chối, và một số chuỗi sau đó cũng vậy.
- Cách khắc phục: tách chuỗi thành các lệnh đơn lẻ. Ghi tệp bằng công cụ Write, không dùng `node -e`.

## `git commit` hoặc `git push` mất hơn 60 giây

- Đã gặp: 2026-11-02. Git hook chạy các bước kiểm tra, nên lệnh gọi chuyển sang chạy nền và vẫn kết thúc với mã thoát 0.
- Cách khắc phục: chạy `git commit` và `git push` với `run_in_background`. Đọc kết quả khi thông báo đến.

## Postgres cục bộ khởi động chậm sau khi sập

- Đã gặp: 2026-11-10. Sau khi cụm cơ sở dữ liệu cục bộ dừng mà không tắt đúng cách (phiên bị buộc dừng, WSL hoặc máy bị tắt), `pnpm db:start` in ra `Postgres did not start`, và `pnpm check` thất bại với `prisma migrate deploy failed`. Quá trình khôi phục mất khoảng 7 phút.
- Nguyên nhân: Postgres thực hiện fsync mọi tệp dữ liệu (khoảng 8.900 tệp) trước khi chấp nhận kết nối. Windows có Defender làm việc này chậm. Script cũ chỉ chờ 15 giây, và mỗi lần thử lại lại khởi động một máy chủ khác, khiến công việc bắt đầu lại từ đầu.
- Cách khắc phục: `scripts/db-local.mjs` khởi động cụm với `fsync=off`, `synchronous_commit=off`, và `full_page_writes=off`. Việc này bỏ qua bước đồng bộ đó. Một lần tắt cứng postmaster hiện khôi phục trong khoảng 5 giây (đo vào ngày 2026-11-10). Script chờ tối đa 120 giây và khởi động máy chủ bằng `Start-Process`, nên `pnpm db:start | tail` trả về kết quả ngay.
- Các cờ này chỉ áp dụng cho cụm phát triển và kiểm thử. Sau khi hệ điều hành sập, các tệp của nó có thể bị hỏng. Xóa `%LOCALAPPDATA%/monsport/pgdata`, chạy `pnpm db:start`, rồi migrate và seed lại. Cloud SQL vẫn giữ các thiết lập an toàn riêng của nó.
- Đã gặp: 2026-12-03. `pg.log` in ra `PANIC: could not locate a valid checkpoint record`, và máy chủ tắt 2 giây sau mỗi lần khởi động. Sau đó `pnpm db:start` chờ một máy chủ không bao giờ lên. Đây là trường hợp tệp bị hỏng ở trên: cụm đã dừng không sạch sẽ vào ngày 2026-11-21 với `fsync=off`. Cách khắc phục: dời `pgdata` sang chỗ khác, chạy `pnpm db:start` (nó chạy `initdb`, mất khoảng 11 giây), rồi để `pnpm check` thực hiện migrate.
- Nếu máy chủ vẫn không lên, hãy đọc `%LOCALAPPDATA%/monsport/pg.log`. Không chạy lại `pnpm db:start` trong khi nhật ký cho thấy quá trình khôi phục đang diễn ra.

## `pnpm check` in ra `WARN secrets` hoặc `FAIL secrets`

- `WARN secrets: gitleaks is not installed`: `pnpm install` không cài gitleaks, vì nó là tệp nhị phân Go. Cài đặt một lần bằng `winget install Gitleaks.Gitleaks`. Bước kiểm tra tự tìm thấy thư mục winget mà không cần mở shell mới. CI vẫn quét mọi pull request.
- `FAIL secrets`: gitleaks phát hiện một bí mật trong các thay đổi đã stage hoặc chưa stage. Xóa nó đi và đọc giá trị từ biến môi trường. Đầu ra sẽ ẩn giá trị đó.
- Một bí mật đã lọt vào một commit được push lên phải được xoay vòng thay mới. Không viết lại lịch sử: force push không được phép.
- Dữ liệu kiểm thử công khai bị gitleaks đánh dấu: thêm một mục kèm lý do vào `.gitleaks.toml`. Sao chép mục đang có sẵn ở đó: `description`, `targetRules`, và `regexes = ['''^the-exact-value$''']`. `harness/gitleaks-config.test.mjs` sẽ đánh trượt mọi định dạng khác. Một chú thích `gitleaks:allow` không có tác dụng.

## agy không thể chạy `node`: "Access is denied", sau đó một hook dừng phiên chạy

- Đã gặp: 2026-11-14, agy 1.5.8 trên `gemini-4-hydrogen-high`, `--mode accept-edits`. Một lệnh trong terminal sandbox thất bại với `'node' is not recognized` và `C:/Program Files/nodejs/node.exe: Access is denied`. agy thử lại với `BypassSandbox: true`, và một pre-tool hook đã dừng toàn bộ phiên chạy. Phiên chạy kết thúc với mã thoát 0 và không có tệp nào thay đổi.
- Nguyên nhân: `enableTerminalSandbox` đang là `true` trong `~/.gemini/antigravity-cli/settings.json`, và sandbox không thể đọc thư mục Node.
- Cách khắc phục: không thay đổi thiết lập đó và không vượt qua sandbox. Đó là thiết lập bảo mật của chủ sở hữu. Bắt đầu tác vụ bằng lời nhắc: "Your terminal sandbox has no Node.js. Do not run any terminal command. Only read and write files. The Planner runs `pnpm map` and `pnpm check` and sends you each failure." Sau đó tự chạy các bước kiểm tra và gửi các lỗi lại trong một phiên chạy mới.
- agy không có công cụ để xóa tệp. Đọc báo cáo cuối cùng của nó: báo cáo liệt kê từng tệp mà Planner phải xóa.
- Một phiên chạy cũng có thể kết thúc với `The stream was interrupted` và một diff chưa hoàn chỉnh. Bắt đầu một phiên chạy mới ghi "CONTINUATION", liệt kê các bài kiểm tra đang lỗi, và yêu cầu agy đọc working tree trước.

## `session.test.tsx` lỗi một lần trong CI, rồi đạt khi chạy lại

- Đã gặp: 2026-11-24, lần chạy CI 45394533720 trên pull request #322. Bài kiểm tra bị lỗi là `calls resyncPush when session loads and when switching users` trong `apps/mobile/src/app/session.test.tsx`. Lỗi là `expected "vi.fn()" to be called with arguments: [ 'u1' ]`. Lần chạy lại job bị lỗi đã đạt. Bài kiểm tra đạt ở máy cục bộ.
- Nguyên nhân có thể: `SessionProvider` gọi `resyncPush` trong một `useEffect` chạy sau lần render hiển thị người dùng. Bài kiểm tra kiểm tra lệnh gọi ngay sau khi `waitFor` thấy mã người dùng. Một runner CI chậm có thể thực hiện kiểm tra đó trước khi effect chạy. Khẳng định `u2` cũng có cùng điều kiện tranh chấp này.
- Đã khắc phục: pull request #327 khiến cả hai khẳng định `resyncPush` đều chờ bên trong `waitFor`. Nếu bài kiểm tra lỗi lại, hãy tìm nguyên nhân khác. Không bỏ qua hoặc làm yếu bài kiểm tra.

## Bản dựng Rust chậm trên Windows, và agy không thể chạy `cargo`

- Nguyên nhân: Windows Defender quét mọi tệp đối tượng trong `apps/api-rs/target/`, nên các bản dựng Cargo có thể chạm ngưỡng `STEP_TIMEOUT_MS` 8 phút trong `scripts/check.mjs`. Terminal sandbox của agy cũng chặn `cargo.exe` trong `%USERPROFILE%\.cargo\bin`, giống như `node.exe`.
- Cách khắc phục (bản dựng Windows): thêm ngoại lệ thư mục trong Windows Defender cho `apps/api-rs/target/` (và tùy chọn thêm `sccache`) để `pnpm check` giữ thời gian dưới 8 phút.
- Cách khắc phục (agy): giữ các coder agy ở chế độ chỉ xử lý tệp (`run no command, edit files only`). Planner chạy `pnpm check` và `pnpm map`, rồi gửi mọi lỗi biên dịch Cargo trở lại trong một phiên chạy mới.
