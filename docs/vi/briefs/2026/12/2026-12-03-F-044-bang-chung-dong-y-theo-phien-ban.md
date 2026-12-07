---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/briefs/2026/12/2026-12-03-F-044-bang-chung-dong-y-theo-phien-ban.md sha256:b350f2fdca81. Edit the English file, then run pnpm docs:vi. -->

# F-044: Lưu bằng chứng đồng ý theo phiên bản

Status: accepted
Source: `docs/vi/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, các tiêu chí C3 và V2, và mục "Việc agent làm được trong code", dòng 2.

## Goal

MONSPORT chứng minh được ai đồng ý, lúc nào, và đồng ý với văn bản nào. Mỗi lần đồng ý lưu `consentAt` cùng mã phiên bản văn bản (`LEGAL_DOCS_VERSION`). Người dùng chưa đồng ý với phiên bản hiện hành phải đồng ý trên web trước khi dùng tiếp. Người này có thể là nhân viên, chủ sân do admin tạo, tài khoản cũ, hoặc người đã đồng ý bản cũ. Chủ sân không còn đồng ý thay nhân viên.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Màn hình đồng ý trên app (`apps/mobile`) | Làm web trước. App làm sau khi web chạy ổn (`docs/vi/design/2026/11/2026-11-10-ke-hoach-v2.md`) | Bước 3 của brief này |
| API từ chối thao tác của người chưa đồng ý | Đổi mọi guard. Web chặn ở màn hình trước | Khi có app đồng ý xong (bước 3) |
| Rút lại đồng ý, xóa tài khoản | Brief F-045 | F-045 |
| Lưu toàn văn văn bản trong DB | Văn bản theo phiên bản đã có trong git (`packages/shared/src/legal/`, `packages/shared/src/account.ts`). Mã phiên bản trỏ tới đúng văn bản | Khi luật sư yêu cầu |
| Đồng ý của khách mà chủ sân nhập tay khi khách gọi điện | Khách không có tài khoản. Cần quyết định của chủ dự án | Brief sau |
| Admin đồng ý | Admin là người vận hành, không phải chủ thể dữ liệu của dịch vụ | Không |

## Research

Agent mở các văn bản này ngày 03/12/2026. Kiểm lại sau 03/03/2027. URL ở `docs/vi/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, mục nguồn [4] và [5].

| Yêu cầu | Căn cứ |
|---|---|
| Đồng ý chỉ có hiệu lực khi chủ thể biết bên kiểm soát dữ liệu và mục đích | Luật 91/2025 Đ9 K2 điểm b |
| Bên kiểm soát lưu bằng chứng đồng ý: ai, khi nào, nội dung gì | NĐ 356/2025 Đ6 K1, K2 |
| Không ai đồng ý thay chủ thể dữ liệu là người thành niên | Luật 91/2025 Đ9 |

## Acceptance criteria

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | Người dùng đăng ký bằng số điện thoại trên web hoặc app | API tạo tài khoản | `consentAt` là lúc tạo, `consentVersion` bằng `LEGAL_DOCS_VERSION` |
| AC-2 | Người dùng hoàn tất đăng ký bằng Google | API tạo tài khoản | `consentAt` và `consentVersion` như AC-1 |
| AC-3 | Chủ sân tạo nhân viên | API tạo tài khoản nhân viên | `consentAt` và `consentVersion` là null |
| AC-4 | Người dùng đã đăng nhập, không phải admin, có `consentVersion` khác `LEGAL_DOCS_VERSION` hoặc null | Gọi `GET /api/auth/me` | Kết quả có `consentRequired: true`. Người dùng có đúng phiên bản và admin nhận `consentRequired: false` |
| AC-5 | Người dùng đã đăng nhập | Gọi `POST /api/auth/consent` với `{ consent: true }` | API ghi `consentAt` là lúc gọi và `consentVersion` bằng `LEGAL_DOCS_VERSION`, trả `SessionUser` có `consentRequired: false` |
| AC-6 | Body không có `consent: true` | Gọi `POST /api/auth/consent` | 400 với lời `Messages.consent`. DB không đổi |
| AC-7 | Chưa đăng nhập | Gọi `POST /api/auth/consent` | 401 |
| AC-8 | Admin | Gọi `POST /api/auth/consent` | 403. DB không đổi |
| AC-9 | Người dùng web có `consentRequired: true` | Mở bất kỳ trang nào cần đăng nhập | Web hiện màn hình "Thông báo bảo vệ dữ liệu cá nhân" thay nội dung trang. Màn hình có đủ 5 đoạn `PRIVACY_NOTICE` và liên kết "Quy chế hoạt động", "Chính sách bảo mật". Màn hình có ô đồng ý không chọn sẵn, nút "Đồng ý và tiếp tục" và nút "Đăng xuất" |
| AC-10 | Màn hình AC-9 | Bấm "Đồng ý và tiếp tục" khi chưa chọn ô | Nút bị tắt hoặc hiện `Messages.consent`. Không gọi API |
| AC-11 | Màn hình AC-9 | Chọn ô rồi bấm "Đồng ý và tiếp tục" | Web gọi AC-5, rồi hiện trang người dùng đã mở. Lỗi API hiện bằng `errorMessage` |
| AC-12 | Màn hình AC-9 | Ở màn rộng 390px | Không cuộn ngang. Nút cao ít nhất 44px |
| AC-13 | Trang công khai (`/`, `/quy-che`, `/chinh-sach-bao-mat`, `/lien-he`, đăng nhập, đăng ký) | Người dùng có `consentRequired: true` mở trang | Trang hiện bình thường, không bị chặn |

## Contract

`packages/shared`:

- `SessionUser` thêm `consentRequired: z.boolean()`.
- `ConsentInput = z.object({ consent: z.literal(true, { error: Messages.consent }) })`.

API:

- `GET /api/auth/me` trả `SessionUser` có `consentRequired`.
- `POST /api/auth/consent`, body `ConsentInput`, cần phiên đăng nhập, trả `SessionUser`.
- Đăng nhập và đăng ký trả `SessionUser` có `consentRequired`.

## Data

- `User.consentVersion String? @db.VarChar(20)`: mã phiên bản văn bản mà người dùng đã đồng ý. Null khi chưa đồng ý bản nào có mã.
- Migration chỉ thêm cột null. Không backfill: tài khoản cũ đã đồng ý bản trước F-043, nên phải đồng ý lại.
- Cập nhật `docs/vi/requirements/2026/10/2026-10-16-data-dictionary.md`, dòng `User` và `User.consentAt`, thêm `User.consentVersion`.

## Steps

| Step | Branch | Paths | Criteria |
|---|---|---|---|
| 1 | `feat/f044-1-consent-api` | `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/<new>_f044_consent_version/`, `apps/api/src/generated/prisma/**`, `apps/api/src/modules/auth/`, `apps/api/src/modules/staff/`, `packages/shared/src/booking.ts`, `packages/shared/src/account.ts`, các test cạnh chúng, các test và fixture đang dựng `SessionUser` trong `apps/web/src/` và `apps/mobile/src/` (chỉ thêm trường), `docs/vi/requirements/2026/10/2026-10-16-data-dictionary.md`, `PROGRESS.md`, `@map.md` | AC-1 đến AC-8 |
| 2 | `feat/f044-2-web-consent-gate` | `apps/web/src/features/auth/`, `apps/web/src/app/router.tsx`, `apps/web/src/app/styles.css`, các test cạnh chúng, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-9 đến AC-13 |
| 3 | `feat/f044-3-mobile-consent-gate`. Chờ web ổn: bắt đầu khi bước 2 chạy ổn trên live | `apps/mobile/src/features/auth/`, `apps/mobile/src/app/`, các test cạnh chúng, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | Như AC-9 đến AC-12, trên app |

Each step is one pull request that passes the check command on its own. Bước 1 đổi schema và dữ liệu cá nhân: dùng model mạnh nhất, Reviewer, lượt Carbon và skill `rule-review`.

## Assumptions

- Phiên bản đồng ý là `LEGAL_DOCS_VERSION`, vì ô đồng ý trỏ tới cả `PRIVACY_NOTICE` và các trang pháp lý. Đổi một văn bản thì tăng mã này, và mọi người đồng ý lại.
- Tài khoản cũ phải đồng ý lại. Đây là lựa chọn an toàn hơn: bản họ đã đồng ý không nêu bên kiểm soát dữ liệu.
- Admin không cần đồng ý (`consentRequired: false`).
