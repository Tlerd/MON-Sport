---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/briefs/2026/12/2026-12-08-F-045-tu-xoa-tai-khoan-va-tai-du-lieu.md sha256:1b21f66644a8. Edit the English file, then run pnpm docs:vi. -->

# F-045: Người dùng tự xóa tài khoản và tải dữ liệu của mình

Status: draft, chờ chủ dự án
Source: `docs/vi/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, các tiêu chí C8, C17 và V2, và mục "Việc agent làm được trong code", dòng 3. Quy tắc xóa: intake V1, mục "Data", BR-26 và BR-38.

## Goal

Người chơi (vai trò `USER`) tải được bản sao dữ liệu cá nhân và tự xóa tài khoản trên web, không cần gửi yêu cầu cho bên vận hành. Việc xóa có hiệu lực ngay. Tên và số điện thoại được thay bằng "Người dùng đã xóa"; liên kết Google, email, thiết bị, thông báo, token và phiên đăng nhập bị xóa. Booking, trận và điểm đánh giá được giữ lại để làm thống kê và để đáp ứng nghĩa vụ lưu trữ theo luật. Chính sách bảo mật, quy chế hoạt động và `PRIVACY_NOTICE` mô tả các chức năng mới và không còn nói app chưa có chức năng xóa.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Xóa và tải dữ liệu trên app (`apps/mobile`) | Làm web trước (`docs/vi/design/2026/11/2026-11-10-ke-hoach-v2.md`) | Bước 3 của brief này |
| Chủ sân và nhân viên tự xóa tài khoản | Chủ sân giữ đơn vị, sân, nhân viên và booking của người khác. Chủ sân ký hợp đồng với nền tảng (Nghị định 248/2026 Điều 18). Nhân viên thuộc chủ sân, người đã khóa được họ (brief F-031) | Câu hỏi mở 1 |
| Chủ sân và nhân viên tải dữ liệu | Dữ liệu của họ chủ yếu là dữ liệu kinh doanh của đơn vị. Làm luồng cho người chơi trước | Câu hỏi mở 1 |
| Tự sửa tên và số điện thoại (Luật 91/2025 Điều 13) | Số điện thoại là tên đăng nhập và nơi nhận OTP. Đổi số cần OTP (brief F-048) | Brief sau F-048 |
| Nút riêng "rút lại đồng ý" và "hạn chế xử lý" (Luật 91/2025 Điều 10) | Không có đồng ý thì app không chạy được tài khoản, nên rút đồng ý ở đây bằng xóa. Hạn chế xử lý cần thêm một trạng thái tài khoản | Brief sau. Trong lúc đó đầu mối liên hệ xử lý |
| Xóa dữ liệu khách mà chủ sân nhập tay khi đặt qua điện thoại (`Booking.customerName`, `customerPhone`) | Khách không có tài khoản, nên app không chứng minh được ai yêu cầu | Brief F-046 (kênh khiếu nại) |
| Thời gian chờ hoặc "hoàn tác" trước khi xóa | Nghị định 356/2025 Điều 5 khoản 4 cho 20 ngày, nhưng thời gian hoàn tác cần thêm job định kỳ và một trạng thái tài khoản. Bước xác nhận bên dưới ngăn xóa nhầm | Khi người dùng đòi |
| Xóa bản sao lưu Cloud SQL | Bản sao lưu tự hết sau 7 ngày (`docs/vi/van-hanh/2026/10/2026-10-17-deploy-gcp.md`). Chính sách bảo mật nêu rõ điều này | Không làm trong code |
| Log đăng nhập và log nội dung | Chưa có log này (brief F-047) | F-047 nêu cách xóa xử lý log |
| Công cụ MCP để xóa hoặc tải dữ liệu | Việc xóa phải có bước xác nhận của người trên màn hình | Không bao giờ |

## Research

Agent đọc các văn bản này ngày 08/12/2026. Kiểm tra lại sau 08/03/2027. URL nằm ở `docs/vi/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, các nguồn [3], [4], [5] và [9].

| Requirement | Legal basis |
|---|---|
| Chủ thể dữ liệu có quyền yêu cầu cung cấp, xóa, hạn chế xử lý dữ liệu và rút lại đồng ý | Luật 91/2025 Điều 4 khoản 1 b, d |
| Bên vận hành phải làm cho việc thực hiện quyền dễ dàng và không được cản trở | Luật 91/2025 Điều 4 khoản 4 |
| Khi dùng quyền, chủ thể dữ liệu không được cản trở nghĩa vụ pháp lý của bên kiểm soát hay xâm phạm quyền của người khác | Luật 91/2025 Điều 4 khoản 3 b, c |
| Xóa dữ liệu khi chủ thể yêu cầu và chấp nhận rủi ro, thiệt hại có thể xảy ra | Luật 91/2025 Điều 14 khoản 1 a |
| Bên kiểm soát từ chối xóa trong các trường hợp của Điều 19 (ví dụ nghĩa vụ theo luật khác). Khi không xóa được vì lý do chính đáng, phải thông báo cho chủ thể | Luật 91/2025 Điều 14 khoản 2, khoản 5 |
| Xóa bằng biện pháp an toàn và ngăn khôi phục trái phép | Luật 91/2025 Điều 14 khoản 3, khoản 4 |
| Bên kiểm soát cung cấp dữ liệu cho chủ thể khi được yêu cầu, trừ khi gây hại tới tính mạng, sức khỏe, tài sản của người khác | Luật 91/2025 Điều 15 khoản 2 a |
| Rút lại đồng ý không làm mất hiệu lực của việc xử lý đã thực hiện trước đó | Luật 91/2025 Điều 10 khoản 4 |
| Bên kiểm soát công bố quy trình và biểu mẫu rõ ràng cho từng quyền | Nghị định 356/2025 Điều 5 khoản 1 |
| Cung cấp dữ liệu: phản hồi trong 2 ngày làm việc, hoàn thành trong 10 ngày | Nghị định 356/2025 Điều 5 khoản 3 |
| Xóa dữ liệu: phản hồi trong 2 ngày làm việc, hoàn thành trong 20 ngày, hoặc 30 ngày nếu qua bên xử lý hay bên thứ ba | Nghị định 356/2025 Điều 5 khoản 4 |
| Bên kiểm soát lưu bằng chứng đồng ý và chịu trách nhiệm chứng minh khi có tranh chấp | Nghị định 356/2025 Điều 6 khoản 2 |
| Nền tảng cho người bán tải dữ liệu hợp đồng trong 3 năm | Nghị định 248/2026 Điều 18 (báo cáo kiểm tra, tiêu chí V1) |
| Log hệ thống gồm tài khoản, đăng nhập, đăng xuất và IP được lưu ít nhất 12 tháng | Nghị định 333/2026 Điều 16 (báo cáo kiểm tra, tiêu chí V10; chỉ có bản tóm tắt) |

Kết quả cho brief này:

- Tự xóa và tải dữ liệu hoàn thành ngay, nên đáp ứng hạn 10 ngày và 20 ngày.
- Các dòng được giữ (booking, trận, điểm đánh giá) không còn tên, số điện thoại hay email. Chúng chỉ giữ `id` tài khoản, không còn liên kết tới một người. Booking được giữ vì chủ sân lưu dữ liệu hợp đồng của họ (Nghị định 248/2026 Điều 18).
- Việc xóa chờ khi người dùng còn booking hoặc trận chưa diễn ra. Booking là thỏa thuận với chủ sân, nên hủy thay người dùng sẽ gây hại cho chủ sân và người chơi khác (Luật 91/2025 Điều 4 khoản 3 c). Người dùng hủy hoặc rời bằng chức năng sẵn có, rồi mới xóa.

## Terms

| Term | Meaning |
|---|---|
| Tài khoản đã xóa | Một dòng `User` có `deletedAt` khác null. Tên là "Người dùng đã xóa". Cột phone giữ chính `id` của nó (xem "Data") |
| Cam kết còn mở | Booking do người dùng tạo, trạng thái `PENDING` hoặc `CONFIRMED` và `endAt` sau hiện tại. Hoặc dòng `MatchPlayer` của người dùng với trạng thái `ACTIVE` hoặc `PENDING` trong trận mà `endAt` của booking sau hiện tại. Trận do người dùng làm host được tính qua booking của nó |
| Bản sao dữ liệu | File JSON `AccountExport` mà việc tải trả về |

## Acceptance criteria

### API: tải dữ liệu (bước 1)

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | `USER` đã đăng nhập | `GET /api/account/export` | 200, `Content-Type: application/json`, `Content-Disposition: attachment; filename="monsport-du-lieu-<YYYY-MM-DD>.json"`. Body parse được bằng `AccountExport` |
| AC-2 | `USER` có booking, trận làm host, trận đã vào, điểm nhận, điểm đã chấm, thông báo, thiết bị push, access token và kết nối OAuth | `GET /api/account/export` | Mỗi phần của `AccountExport` chứa đúng các dòng của người dùng này. Không có dòng của người khác |
| AC-3 | Như AC-2 | `GET /api/account/export` | Body không có `passwordHash`, không có hash token, không có `p256dh`, không có khóa `auth`, không có endpoint push đầy đủ (chỉ origin), và `ratingsReceived` không có id người chấm. Không có booking nguồn `PHONE` |
| AC-4 | Chưa đăng nhập | `GET /api/account/export` | 401 |
| AC-5 | `OWNER`, `STAFF` hoặc `ADMIN` | `GET /api/account/export` | 403 |
| AC-6 | `USER` đã tải 5 lần trong 1 giờ qua | `GET /api/account/export` lần thứ sáu | 429 với `Messages.tooManyAttempts` và `Retry-After` (bộ đếm `account-export`, BR-61) |

### API: xóa (bước 1)

| Label | Given | When | Then |
|---|---|---|---|
| AC-7 | `USER` có mật khẩu, không có cam kết còn mở | `POST /api/account/delete` với `{ confirm: "XÓA TÀI KHOẢN", password: <đúng> }` | 204. Cookie phiên bị xóa. Trong DB: `deletedAt` = hiện tại, `name` = "Người dùng đã xóa", `phone` = `id` người dùng, `passwordHash`, `googleSub`, `email`, `phoneVerifiedAt`, `skillLevel` = null, `sessionsValidFrom` = hiện tại |
| AC-8 | Như AC-7 | Cùng lời gọi | Trong cùng transaction: các dòng `PhoneOtp` của khóa số điện thoại cũ, các dòng `Notification` và `PushSubscription` của người dùng bị xóa. `AccessToken` và `OAuthConnection` của người dùng được đặt `revokedAt` = hiện tại khi đang null (BR-62) |
| AC-9 | Như AC-7 | Cùng lời gọi | Các dòng `Booking`, `Match`, `MatchPlayer` và `PlayerRating` của người dùng không đổi. `consentAt` và `consentVersion` không đổi |
| AC-10 | `USER` đăng ký bằng Google, không có mật khẩu | `POST /api/account/delete` với `{ confirm: "XÓA TÀI KHOẢN" }` | Giống AC-7 và AC-8. Không hỏi mật khẩu |
| AC-11 | `USER` có mật khẩu | Body có `password` sai hoặc thiếu | 403 "Mật khẩu không đúng". DB không đổi. Lời gọi được tính vào bộ đếm `account-delete` (BR-61) |
| AC-12 | `USER` bất kỳ | `confirm` không đúng "XÓA TÀI KHOẢN" | 400 `Messages.invalid`. DB không đổi |
| AC-13 | `USER` có cam kết còn mở | Lời gọi xóa hợp lệ | 409 với thông báo "Bạn còn lịch đặt sân hoặc trận chưa diễn ra. Hãy hủy hoặc rời trước khi xóa tài khoản" và `blockers`: danh sách `{ kind: "BOOKING" \| "MATCH", id, startAt }`. DB không đổi |
| AC-14 | `USER` mà mọi cam kết đã kết thúc (`endAt` trước hiện tại) | Lời gọi xóa hợp lệ | 204 như AC-7 |
| AC-15 | `OWNER`, `STAFF` hoặc `ADMIN` | `POST /api/account/delete` | 403. DB không đổi |
| AC-16 | Chưa đăng nhập | `POST /api/account/delete` | 401 |
| AC-17 | 5 lần xóa thất bại của người dùng trong 15 phút | Lần thứ sáu | 429 với `Messages.tooManyAttempts` và `Retry-After` (BR-61) |
| AC-18 | Tài khoản đã xóa | Đăng nhập bằng số điện thoại và mật khẩu cũ, đăng nhập Google bằng tài khoản Google cũ, cookie phiên cũ, access token cũ, token OAuth cũ | Mỗi trường hợp thất bại giống như với tài khoản không tồn tại. Số điện thoại và tài khoản Google cũ đăng ký được tài khoản mới |
| AC-19 | Tài khoản đã xóa từng là người chơi trong trận đã qua hoặc người tạo booking đã qua | Host mở trận. Chủ sân hoặc nhân viên mở danh sách booking, lịch hoặc trang doanh thu | Tên hiện "Người dùng đã xóa". Số điện thoại là `null`. Không màn hình nào trả giá trị phone đã lưu của tài khoản đã xóa |
| AC-20 | Người dùng gửi yêu cầu đặt sân, mở trận hoặc vào trận song song với việc xóa | Hai lời gọi chạy cùng lúc | Hoặc việc xóa trả 409 (dòng mới là cam kết còn mở), hoặc lời gọi kia trả 401. Không có cam kết còn mở nào cho tài khoản đã xóa (BR-63) |

### Web (bước 2)

| Label | Given | When | Then |
|---|---|---|---|
| AC-21 | `USER` ở `/ho-so` | Trang tải xong | Mục "Dữ liệu của bạn" có nút "Tải dữ liệu" và nút "Xóa tài khoản" |
| AC-22 | AC-21 | Bấm "Tải dữ liệu" | Trình duyệt lưu file từ AC-1. Lỗi API hiện bằng `errorMessage` |
| AC-23 | AC-21 | Bấm "Xóa tài khoản" | Hộp thoại nêu điều gì bị xóa, điều gì được giữ, việc xóa không hoàn tác được, và có liên kết tới "Chính sách bảo mật". Hộp thoại gợi ý "Tải dữ liệu" trước. Có ô nhập "XÓA TÀI KHOẢN", ô mật khẩu chỉ khi tài khoản có mật khẩu, nút "Xóa vĩnh viễn" bị vô hiệu và nút "Hủy" |
| AC-24 | Hộp thoại ở AC-23 | Chữ gõ không đúng "XÓA TÀI KHOẢN" | "Xóa vĩnh viễn" vẫn bị vô hiệu. Không gọi API |
| AC-25 | Hộp thoại ở AC-23 | Nhập hợp lệ, API trả 204 | Web xóa trạng thái phiên và mở `/` với thông báo "Tài khoản của bạn đã được xóa" |
| AC-26 | Hộp thoại ở AC-23 | API trả 409 | Hộp thoại liệt kê từng cam kết với ngày và liên kết tới `/lich-cua-toi`. Hộp thoại không đóng |
| AC-27 | Hộp thoại ở AC-23 | Màn hình rộng 390px | Không cuộn ngang. Nút cao ít nhất 44px. Focus ở trong hộp thoại và Esc đóng được |
| AC-28 | `SessionUser` từ `/api/auth/me` | Trang `/ho-so` | Ô mật khẩu chỉ hiện khi `SessionUser.hasPassword` là true |

### Văn bản pháp lý (bước 2)

| Label | Given | When | Then |
|---|---|---|---|
| AC-29 | `PRIVACY_NOTICE`, các mục `thoi-gian-luu`, `xem-sua`, `xoa-han-che` của "Chính sách bảo mật", và mục xóa tài khoản của "Quy chế hoạt động" | Test đọc văn bản | Không câu nào nói app chưa có chức năng tự xóa hoặc tải dữ liệu. Văn bản nêu trang `/ho-so`, mục "Dữ liệu của bạn", điều gì được giữ khi xóa và thời gian sao lưu 7 ngày. Chủ sân và nhân viên vẫn dùng đầu mối liên hệ |
| AC-30 | Văn bản pháp lý đã đổi | Test đọc `LEGAL_DOCS_VERSION` | Bằng ngày của bước 2. Người dùng thấy lại màn hình đồng ý của F-044 |

## Contract

`packages/shared/src/account-data.ts` (mới):

- `DELETE_CONFIRM_TEXT = 'XÓA TÀI KHOẢN'`.
- `DeleteAccountRequest = z.object({ confirm: z.literal(DELETE_CONFIRM_TEXT), password: z.string().min(1).max(128).optional() }).strict()`.
- `DeleteAccountBlocker = z.object({ kind: z.enum(['BOOKING', 'MATCH']), id: z.uuid(), startAt: Instant })`.
- `AccountExport = z.object({ exportedAt, legalDocsVersion, account, bookings, matchesHosted, matchesJoined, ratingsReceived, ratingsGiven, notifications, pushDevices, accessTokens, oauthConnections })`.
  - `account`: `id`, `name`, `phone`, `role`, `email` (nullable), `googleLinked` (boolean), `phoneVerifiedAt`, `skillLevel`, `consentAt`, `consentVersion`, `createdAt`.
  - `bookings` (nguồn `APP`, `createdById` = người dùng): `id`, `venueName`, `courtName`, `sport`, `startAt`, `endAt`, `status`, `priceTotal`, `paidAtVenue`, `seriesId`, `createdAt`, `confirmedAt`, `cancelledAt`.
  - `matchesHosted`: `id`, `bookingId`, `sport`, `capacity`, `pricePerSlot`, `status`, `joinMode`, `createdAt`.
  - `matchesJoined`: `matchId`, `status`, `joinedAt`, `leftAt`.
  - `ratingsReceived`: `matchId`, `stars`, `noShow`, `createdAt`. Không có người chấm.
  - `ratingsGiven`: `matchId`, `playerName`, `stars`, `noShow`, `createdAt`.
  - `notifications`: `type`, `bookingId`, `matchId`, `readAt`, `createdAt`.
  - `pushDevices`: `endpointOrigin`, `createdAt`.
  - `accessTokens`: `name`, `prefix`, `scope`, `expiresAt`, `lastUsedAt`, `revokedAt`, `createdAt`.
  - `oauthConnections`: `clientName`, `scope`, `lastUsedAt`, `revokedAt`, `createdAt`.
- `SessionUser` thêm `hasPassword: z.boolean()`.
- `DELETED_USER_NAME = 'Người dùng đã xóa'`.

API (module mới `apps/api/src/modules/account/`):

- `GET /api/account/export`, có phiên, vai trò `USER`. Trả `AccountExport` dạng file đính kèm.
- `POST /api/account/delete`, có phiên, vai trò `USER`, body `DeleteAccountRequest`. Trả 204, 400, 403, 409 `{ message, blockers: DeleteAccountBlocker[] }`, hoặc 429.

NestJS API (`apps/api`) giữ chức năng này. Bản thử Rust (ADR 0011) không chuyển module auth trước bước 5, nên F-045 không đụng `apps/api-rs`.

## Data

- `User.phone` đổi từ `VarChar(10)` sang `VarChar(36)`, để tài khoản đã xóa giữ được `id` của chính nó. Giá trị vẫn là duy nhất và không khớp regex `Phone`, nên không đăng nhập hay tìm kiếm nào khớp. Migration chỉ nới rộng cột. Không backfill.
- Không có bảng mới. Không có cột mới.
- Cập nhật `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`: `User.phone` (độ dài, giá trị cho tài khoản đã xóa), `User.deletedAt` (BR-26, BR-62).
- Thêm vào `docs/en/requirements/2026/10/2026-10-16-business-rules.md`:
  - BR-61: Người dùng tải dữ liệu tối đa 5 lần một giờ (bộ đếm `account-export`). Lời gọi xóa cho phép tối đa 5 lần thất bại trong 15 phút cho mỗi người dùng (bộ đếm `account-delete`).
  - BR-62: Việc xóa (BR-26, BR-38) còn đặt `passwordHash` và `skillLevel` thành null, đặt `phone` bằng `id` tài khoản, xóa các dòng `Notification` và `PushSubscription` của người dùng, thu hồi access token và kết nối OAuth của người dùng, và kết thúc mọi phiên. `consentAt` và `consentVersion` được giữ làm bằng chứng đồng ý (Nghị định 356/2025 Điều 6 khoản 2).
  - BR-63: Người dùng có cam kết còn mở không xóa được tài khoản. Transaction xóa khóa dòng `User` bằng `FOR UPDATE` trước khi kiểm tra. Các transaction yêu cầu đặt sân, mở trận và vào trận khóa cùng dòng `User` bằng `FOR SHARE` và kiểm tra `deletedAt` trước (thứ tự khóa: `User`, rồi `Court` hoặc `Match`).
- Sửa BR-26: tên được thay bằng "Người dùng đã xóa"; số điện thoại được thay bằng `id` tài khoản và không bao giờ hiển thị.

## Steps

| Step | Branch | Paths | Criteria |
|---|---|---|---|
| 1 | `feat/f045-1-account-api` | `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/<new>_f045_phone_length/`, `apps/api/src/generated/prisma/**`, `apps/api/src/modules/account/` (mới), `apps/api/src/app.module.ts`, `apps/api/src/modules/auth/` (bộ đếm throttle, `hasPassword`, `SessionUser`), `apps/api/src/modules/bookings/` và `apps/api/src/modules/matches/` (chỉ phần kiểm tra `FOR SHARE` của BR-63 và phone `null` của AC-19), `apps/api/src/modules/finance/` và `apps/api/src/modules/staff/` (chỉ AC-19), `packages/shared/src/account-data.ts`, `packages/shared/src/booking.ts` (`SessionUser`), `packages/shared/src/index.ts`, test cạnh chúng, test và fixture dựng `SessionUser` trong `apps/web/src/` và `apps/mobile/src/` (chỉ thêm trường), `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, `PROGRESS.md`, `@map.md` | AC-1 tới AC-20 |
| 2 | `feat/f045-2-web-account-data` | `apps/web/src/features/account/` (mới), `apps/web/src/app/pages.tsx` (một import và một dòng trong `ProfilePage`), `apps/web/src/app/styles.css`, `packages/shared/src/legal/`, `packages/shared/src/account.ts` (`PRIVACY_NOTICE`), `packages/shared/src/legal.test.ts`, `packages/shared/src/account.test.ts`, test cạnh chúng, `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` (C8, C17), `PROGRESS.md`, `@map.md` | AC-21 tới AC-30 |
| 3 | `feat/f045-3-mobile-account-data`. Bắt đầu khi bước 2 chạy ổn trên live | `apps/mobile/src/features/auth/ToiScreen.tsx`, `apps/mobile/src/features/account/` (mới), test cạnh chúng, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-21 tới AC-27 trên app (tab "Tôi") |

Mỗi bước là một pull request tự qua được `pnpm check`. Văn bản pháp lý đổi ở bước 2, cùng màn hình web, nên không văn bản nào hứa chức năng chưa chạy.

## Edit boundaries

- Được sửa: các path trong "Steps", trong bước của chúng.
- Không đổi khi chưa được duyệt: `apps/api-rs/`, `apps/web/src/features/auth/` (trừ test dựng `SessionUser`), form đặt sân, `DESIGN.md`, `REVIEW.md`.

## Review

Bước 1 đổi schema, dữ liệu cá nhân và đồng thời: model mạnh nhất, Reviewer Neon, một lượt Carbon, `security-auditor` và skill `rule-review` (`AGENTS.md`, "Autonomy"). Bước 2 đổi văn bản pháp lý và một màn hình: Reviewer Neon, `rule-review`, và `verify-flow` chạy local.

| Risk | Where | Control |
|---|---|---|
| Xóa mà còn dữ liệu cá nhân trong một dòng | Bước 1 | AC-7, AC-8. Một test liệt kê mọi trường của `User` và mọi bảng có `userId`, và fail khi một trường mới không có quy tắc trong BR-62 |
| Tải dữ liệu làm lộ dữ liệu người khác | Bước 1 | AC-2, AC-3. Test IDOR trong `apps/api/src/modules/idor.e2e.test.ts` |
| Booking được tạo cho tài khoản đang bị xóa | Bước 1 | AC-20, BR-63, thứ tự khóa |
| Tài khoản đã xóa đăng nhập lại được | Bước 1 | AC-18 |
| Một màn hình lỗi vì giá trị `phone` đã nới rộng | Bước 1 | AC-19. Các view trả `null` cho tài khoản đã xóa |
| Văn bản pháp lý hứa nhiều hơn app làm | Bước 2 | AC-29 |

## Assumptions

| Assumption | Why |
|---|---|
| Xóa ngay, có chữ xác nhận phải gõ và mật khẩu | Đáp ứng hạn 20 ngày ngay lập tức. Bước xác nhận thay cho thời gian hoàn tác. Mật khẩu chứng minh người trước màn hình sở hữu tài khoản |
| Tài khoản chỉ dùng Google xác nhận bằng chữ gõ | Họ không có mật khẩu. Phiên đã là đăng nhập Google. Hỏi lại Google thêm một luồng chuyển hướng |
| Cột phone đã xóa giữ `id` tài khoản, không giữ "Người dùng đã xóa" | Cột là duy nhất, nên một chuỗi không giữ được nhiều tài khoản đã xóa. Cho cột nullable thì đổi mọi kiểu đọc `User.phone`. Màn hình vẫn hiện "Người dùng đã xóa" |
| Điểm nhận và điểm đã chấm được giữ | Intake V1 giữ trận để thống kê. Sau khi xóa, các dòng không liên kết tới người nào |
| `consentAt` và `consentVersion` được giữ | Nghị định 356/2025 Điều 6 khoản 2 đặt trách nhiệm chứng minh lên bên kiểm soát. Các giá trị không chứa dữ liệu cá nhân |
| Người dùng tự hủy hoặc rời các cam kết còn mở trước | Hủy thay họ có thể gây hại cho chủ sân và người chơi khác (Luật 91/2025 Điều 4 khoản 3 c). Booking trong giới hạn 6 giờ (UC-6) chặn việc xóa tới khi kết thúc; tối đa khoảng một ngày |
| Tải dữ liệu là file JSON | Định dạng máy đọc được mà người dùng cũng mở được. Nghị định 356/2025 không quy định định dạng |
| Đổi văn bản pháp lý làm tăng `LEGAL_DOCS_VERSION` | Giả định của F-044: mọi thay đổi văn bản khiến mọi người dùng đồng ý lại |

## Open questions

Bước 1 thêm các dòng này vào `HUMAN_DECISIONS.md` với số tiếp theo (100, 101).

| Question | Default | Blocks |
|---|---|---|
| Chủ sân và nhân viên: tự xóa và tải dữ liệu, hay chỉ qua đầu mối liên hệ? | Đầu mối liên hệ. Chủ nền tảng xử lý thủ công trong 20 ngày | Không |
| Việc xóa có nên tự hủy booking tương lai và rời các trận của người dùng, thay vì chặn? | Chặn (AC-13) | Không |

## Done when

- Mỗi AC có một test đạt với nhãn của nó trong tên.
- `pnpm check` đạt ở pull request cuối của mỗi bước.
- Các review trong "Review" đã xong.
- Báo cáo `docs/vi/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` ghi C8 là "Partial" (chủ sân và nhân viên còn lại) và C17 là "Pass".
