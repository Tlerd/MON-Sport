---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/briefs/2026/11/2026-11-21-F-041-app-mobile-nhan-vien.md sha256:511c5c424871. Edit the English file, then run pnpm docs:vi. -->

# F-041: Thông báo dùng web cho nhân viên trên app mobile

Status: accepted
Source: `docs/vi/briefs/2026/11/2026-11-12-F-031-tai-khoan-nhan-vien.md` (web và API đã xong, W3, UC-17, BR-55). `docs/vi/design/2026/11/2026-11-10-ke-hoach-v2.md` ("port sang app"). `PROGRESS.md`, bước 1. Issue #319.

## Goal

Trên app `/app/`, tài khoản `STAFF` thấy màn hình "Dùng web cho nhân viên" với liên kết sang trang nhân viên web và nút "Đăng xuất", không có thanh tab và không gọi API nền của chủ sân hay người chơi.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Giao diện lịch sân / yêu cầu cho nhân viên trên `/app/` | Theo F-031 và `PROGRESS.md`, nhân viên dùng web | Khi người dùng cần |
| API, schema, `packages/shared` | F-031 đã xong | Không đổi |
| F-032 (điểm uy tín) trên app | Mỗi tính năng có brief riêng | Brief sau |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Nhân viên (`role: 'STAFF'`) đã đăng nhập | Mở `/app/` (bất kỳ đường dẫn nào) | Hiện tiêu đề "Dùng web cho nhân viên", mô tả "Giao diện nhân viên chỉ hỗ trợ trên trình duyệt web.", liên kết "Đến trang nhân viên web" trỏ tới `/chu-san/yeu-cau`, và không có thanh tab |
| AC-2 | Nhân viên đang ở màn "Dùng web cho nhân viên" | Bấm "Đăng xuất" | Nút cao tối thiểu 44px và gọi `logout()` |
| AC-3 | Nhân viên đang đăng nhập | Mở `/app/` và chờ chu kỳ 15 giây | Không gọi `GET /api/notifications` hay `GET /api/owner/bookings?status=PENDING` |

## Allowed paths

- `apps/mobile/src/app/App.test.tsx`
- `docs/vi/briefs/2026/11/2026-11-21-F-041-app-mobile-nhan-vien.md`, `PROGRESS.md`, `COMPLETED.md`, `@map.md`

## Steps

1. `feat/319-1-mobile-staff`: AC-1 đến AC-3. Màn hình trong `App.tsx` đã có sẵn; PR này bổ sung brief, test tự động và cập nhật trạng thái hoàn thành.

## Review

Một Reviewer mới cho PR (`node scripts/agy-run.mjs --strong-only --mode plan`). Không đổi code giao diện hay API.

## Assumptions

| Assumption | Why |
|---|---|
| Nhân viên tiếp tục dùng web và chỉ hiện thông báo chuyển hướng trên `/app/` | Theo `PROGRESS.md` bước 1 và non-goal của F-031 |
