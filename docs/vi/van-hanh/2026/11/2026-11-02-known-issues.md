<!-- vi: translated from docs/en/van-hanh/2026/11/2026-11-02-known-issues.md sha256:af05fe2cb1b7. Edit the English file, then run pnpm docs:vi. -->
# Các lỗi đã biết

Các lỗi đã từng xảy ra trước đây. Khi một lỗi mới trông giống như vậy, hãy áp dụng cách sửa trước. Hãy thêm một mục mới khi một lỗi mới tốn hơn 10 phút.

## `pnpm check` chạy cả giờ không có đầu ra

- Ghi nhận: 2026-11-02, Windows, lệnh chạy nền Claude Code `pnpm check 2>&1 | tail -30`. Lần chạy không kết thúc trong 59 phút. Sau đó, chính lệnh đó đã qua trong 100 giây trên `main`.
- Chưa chứng minh được: nguyên nhân. Các bài kiểm thử (93 tệp), kiểm tra kiểu và ranh giới đều chạy riêng lẻ qua trong dưới 100 giây.
- Nguyên nhân có khả năng: tranh chấp khóa. Một bản checkout có một khóa. Git hook, Stop hook và một lệnh `pnpm check` chạy thủ công xếp hàng sau nhau. Một Stop hook sau đó in ra `Timeout waiting for check lock held by pid <n>`. Chỉ chạy một lần kiểm tra tại một thời điểm. Không bắt đầu lần kiểm tra thứ hai trong khi lệnh commit hoặc push đang chạy nền.
- Các nghi vấn khác: một khóa cũ trong `%TEMP%/monsport-check-*.lock`, Postgres cục bộ khởi động nguội, hoặc một tiến trình con giữ đường ống đầu ra mở.
- Cách sửa: `scripts/check.mjs` hiện dừng một bước sau 8 phút và in ra `TIMEOUT`. Khi quá thời gian, hãy làm theo thứ tự sau:
  1. Xóa `%TEMP%/monsport-check-*.lock` khi không có `pnpm check` nào đang chạy.
  2. Chạy `pnpm db:start`, sau đó chạy lại `pnpm check`.
  3. Chạy riêng từng bước để tìm bước bị kẹt: `pnpm exec vitest run`, `pnpm -r --if-present run typecheck`, `pnpm exec depcruise apps packages --output-type err-long`.
- Không chờ một lần chạy im lặng. Dừng nó sau 5 phút, rồi làm các bước trên.

## Lệnh gọi Bash bị từ chối trong phiên Claude Code

- Ghi nhận: 2026-11-02. Một chuỗi `&&` dài gồm `mkdir`, `node -e` và lệnh ghi vào `~/.claude/usage-guard/state.json` đã bị từ chối, và một số chuỗi sau đó cũng vậy.
- Cách sửa: tách chuỗi thành các lệnh đơn lẻ. Ghi tệp bằng công cụ Write, không dùng `node -e`.

## `git commit` hoặc `git push` mất hơn 60 giây

- Ghi nhận: 2026-11-02. Git hook chạy các bước kiểm tra, nên lệnh gọi chuyển sang chạy nền và vẫn hoàn tất với mã thoát 0.
- Cách sửa: chạy `git commit` và `git push` với `run_in_background`. Đọc kết quả khi có thông báo.

## Postgres cục bộ khởi động chậm sau sự cố

- Ghi nhận: 2026-11-10. Sau khi cụm cục bộ dừng không đúng cách (phiên bị tắt ngang, WSL hoặc máy bị dừng), `pnpm db:start` in ra `Postgres did not start`, và `pnpm check` thất bại với lỗi `prisma migrate deploy failed`. Quá trình khôi phục mất khoảng 7 phút.
- Nguyên nhân: Postgres thực hiện fsync mọi tệp dữ liệu (khoảng 8.900 tệp) trước khi chấp nhận kết nối. Windows có Defender xử lý việc này chậm. Kịch bản cũ chờ 15 giây, và mỗi lần thử lại lại khởi động một máy chủ khác, nên công việc bắt đầu lại từ đầu.
- Cách sửa: `scripts/db-local.mjs` khởi động cụm với `fsync=off`, `synchronous_commit=off` và `full_page_writes=off`. Điều này bỏ qua bước đồng bộ đó. Một lần tắt cứng postmaster nay khôi phục trong khoảng 5 giây (đo vào ngày 2026-11-10). Kịch bản chờ tối đa 120 giây và khởi động máy chủ bằng `Start-Process`, nên `pnpm db:start | tail` trả về kết quả.
- Các cờ này chỉ áp dụng cho cụm dev và test. Sau sự cố hệ điều hành, các tệp của nó có thể bị hỏng. Xóa `%LOCALAPPDATA%/monsport/pgdata`, chạy `pnpm db:start`, rồi chạy migrate và seed lại. Cloud SQL giữ nguyên các thiết lập an toàn của riêng nó.
- Ghi nhận: 2026-12-03. `pg.log` in ra `PANIC: could not locate a valid checkpoint record`, và máy chủ tắt sau mỗi lần khởi động 2 giây. `pnpm db:start` sau đó chờ một máy chủ không bao giờ lên. Đây là trường hợp tệp bị hỏng nêu trên: cụm đã dừng không sạch vào ngày 2026-11-21 với `fsync=off`. Cách sửa: chuyển `pgdata` sang chỗ khác, chạy `pnpm db:start` (lệnh này chạy `initdb`, mất khoảng 11 giây), rồi để `pnpm check` chạy migrate.
- Nếu máy chủ vẫn không lên, hãy đọc `%LOCALAPPDATA%/monsport/pg.log`. Không chạy lại `pnpm db:start` trong khi nhật ký cho thấy quá trình khôi phục đang diễn ra.

## `pnpm check` in ra `WARN secrets` hoặc `FAIL secrets`

- `WARN secrets: gitleaks is not installed`: `pnpm install` không cài đặt gitleaks, vì nó là tệp nhị phân Go. Cài đặt một lần bằng `winget install Gitleaks.Gitleaks`. Bước kiểm tra sẽ tìm thấy thư mục winget mà không cần mở shell mới. CI vẫn quét mọi pull request.
- `FAIL secrets`: gitleaks tìm thấy một bí mật trong các thay đổi đã stage hoặc chưa stage. Xóa nó và đọc giá trị từ biến môi trường. Đầu ra ẩn giá trị đó.
- Một bí mật đã lọt vào commit được push phải được xoay vòng. Không viết lại lịch sử: không được phép force push.
- Dữ liệu kiểm thử công khai bị gitleaks gắn cờ: thêm một mục kèm lý do vào `.gitleaks.toml`. Sao chép mục đang có sẵn ở đó: `description`, `targetRules` và `regexes = ['''^the-exact-value$''']`. `harness/gitleaks-config.test.mjs` sẽ báo lỗi với bất kỳ dạng nào khác. Chú thích `gitleaks:allow` không có tác dụng.

## agy không thể chạy `node`: "Access is denied", sau đó một hook dừng lần chạy

- Ghi nhận: 2026-11-14, agy 1.5.8 trên `gemini-4-hydrogen-high`, `--mode accept-edits`. Một lệnh trong terminal sandbox thất bại với lỗi `'node' is not recognized` và `C:/Program Files/nodejs/node.exe: Access is denied`. agy đã thử lại với `BypassSandbox: true`, và một pre-tool hook đã dừng toàn bộ lần chạy. Lần chạy kết thúc với mã thoát 0 và không có tệp nào thay đổi.
- Nguyên nhân: `enableTerminalSandbox` là `true` trong `~/.gemini/antigravity-cli/settings.json`, và sandbox không thể đọc thư mục Node.
- Cách sửa: không thay đổi thiết lập đó và không vượt qua sandbox. Đó là thiết lập bảo mật của chủ sở hữu. Bắt đầu tác vụ với: "Your terminal sandbox has no Node.js. Do not run any terminal command. Only read and write files. The Planner runs `pnpm map` and `pnpm check` and sends you each failure." Sau đó tự chạy các bước kiểm tra và gửi các lỗi lại trong một lần chạy mới.
- agy không có công cụ để xóa tệp. Đọc báo cáo cuối cùng của nó: báo cáo liệt kê từng tệp mà Planner phải xóa.
- Một lần chạy cũng có thể kết thúc với `The stream was interrupted` và một phần diff. Bắt đầu một lần chạy mới ghi "CONTINUATION", liệt kê các bài kiểm thử bị lỗi và yêu cầu agy đọc working tree trước.

## `session.test.tsx` lỗi một lần trên CI, sau đó qua khi chạy lại

- Ghi nhận: 2026-11-24, lần chạy CI 45394533720 trên pull request #322. Bài kiểm thử bị lỗi là `calls resyncPush when session loads and when switching users` trong `apps/mobile/src/app/session.test.tsx`. Lỗi là `expected "vi.fn()" to be called with arguments: [ 'u1' ]`. Lần chạy lại của job bị lỗi đã qua. Bài kiểm thử qua trên máy cục bộ.
- Nguyên nhân có khả năng: `SessionProvider` gọi `resyncPush` trong một `useEffect` chạy sau lần render hiển thị người dùng. Bài kiểm thử kiểm tra lệnh gọi ngay sau khi `waitFor` thấy id người dùng. Một runner CI chậm có thể thực hiện kiểm tra đó trước khi effect chạy. Khẳng định `u2` cũng gặp cùng tình trạng tranh chấp thời gian này.
- Đã sửa: pull request #327 đưa cả hai khẳng định `resyncPush` vào chờ bên trong `waitFor`. Nếu bài kiểm thử lại lỗi, hãy tìm nguyên nhân khác. Không bỏ qua hoặc làm yếu bài kiểm thử.
