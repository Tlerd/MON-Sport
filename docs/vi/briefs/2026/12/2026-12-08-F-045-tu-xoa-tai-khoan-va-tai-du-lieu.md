---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/briefs/2026/12/2026-12-08-F-045-tu-xoa-tai-khoan-va-tai-du-lieu.md sha256:02cbd1bf3332. Edit the English file, then run pnpm docs:vi. -->

# F-045: Người dùng tự xóa tài khoản và tải dữ liệu của mình

Trạng thái: sẵn sàng xây dựng
Nguồn: `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, tiêu chí C8, C17, và V2, và mục "What Agents Can Do in Code", dòng 3. Quy tắc xóa: intake V1, mục "Data", BR-26, và BR-38.

## Mục tiêu

Người chơi (vai trò `USER`) có thể tải bản sao dữ liệu cá nhân và tự xóa tài khoản trên web, không cần gửi yêu cầu cho đơn vị vận hành. Việc xóa có hiệu lực ngay lập tức. Hệ thống thay tên và số điện thoại bằng "Người dùng đã xóa", xóa liên kết Google, email, thiết bị, thông báo, token, và các phiên đăng nhập. Lịch đặt sân, trận, và đánh giá được giữ lại phục vụ thống kê và nghĩa vụ lưu trữ theo luật. Chính sách bảo mật, quy chế hoạt động, và `PRIVACY_NOTICE` mô tả các chức năng mới và ngừng nói rằng ứng dụng không có chức năng xóa.

## Ngoài phạm vi

| Ngoài phạm vi | Lý do loại trừ | Khi nào đưa lại |
|---|---|---|
| Xóa và tải dữ liệu trên ứng dụng (`apps/mobile`) | Xây dựng trên web trước (`docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`) | Bước 3 của brief này |
| Tự xóa tài khoản cho chủ sân và nhân viên | Chủ sân nắm giữ sân, mặt sân, nhân viên, và lịch đặt sân của người khác. Chủ sân ký hợp đồng với nền tảng (Nghị định 248/2026 Điều 18). Nhân viên thuộc về chủ sân, người đã có quyền khóa họ (brief F-031) | "Quyết định", dòng 1 |
| Tải dữ liệu cho chủ sân và nhân viên | Dữ liệu của họ chủ yếu là dữ liệu kinh doanh của sân. Làm một luồng cho người chơi trước | "Quyết định", dòng 1 |
| Tự chỉnh sửa tên và số điện thoại (Luật 91/2025 Điều 13) | Số điện thoại là thông tin đăng nhập và nơi nhận OTP. Việc thay đổi cần OTP (brief F-048) | Brief sau F-048 |
| Các nút riêng biệt "rút lại sự đồng ý" và "hạn chế xử lý" (Luật 91/2025 Điều 10) | Nếu không có sự đồng ý, ứng dụng không thể vận hành tài khoản, nên rút lại sự đồng ý đồng nghĩa với xóa tài khoản ở đây. Hạn chế xử lý cần một trạng thái tài khoản mới | Brief sau. Cho đến lúc đó, đầu mối liên hệ xử lý |
| Xóa dữ liệu khách hàng do chủ sân nhập cho lịch đặt qua điện thoại (`Booking.customerName`, `customerPhone`) | Khách hàng không có tài khoản, nên ứng dụng không thể chứng minh ai là người yêu cầu | Brief F-046 (kênh khiếu nại) |
| Thời gian chờ hoặc "hoàn tác" trước khi xóa | Nghị định 356/2025 Điều 5 Khoản 4 cho phép 20 ngày, nhưng thời gian hoàn tác cần thêm tác vụ định kỳ và một trạng thái tài khoản mới. Bước xác nhận bên dưới giúp tránh nhầm lẫn | Khi người dùng yêu cầu |
| Xóa bản sao lưu Cloud SQL | Bản sao lưu tự động hết hạn sau 7 ngày (`docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`). Chính sách bảo mật nêu rõ điều này | Không bao giờ làm trong mã nguồn |
| Nhật ký đăng nhập và nội dung | Chưa có các nhật ký này (brief F-047) | F-047 quy định cách xử lý nhật ký khi xóa |
| Công cụ MCP để xóa hoặc tải dữ liệu | Việc xóa phải có bước con người xác nhận trên màn hình | Không bao giờ |

## Nghiên cứu

Agent đã đọc các văn bản này vào ngày 08/12/2026. Kiểm tra lại sau ngày 08/03/2027. Các URL nằm trong `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, nguồn [3], [4], [5], và [9].

| Yêu cầu | Cơ sở pháp lý |
|---|---|
| Chủ thể dữ liệu có quyền yêu cầu cung cấp, xóa, và hạn chế dữ liệu của mình, và rút lại sự đồng ý | Luật 91/2025 Điều 4 Khoản 1 b, d |
| Đơn vị vận hành phải tạo điều kiện thuận lợi cho việc thực hiện quyền, và không được cản trở | Luật 91/2025 Điều 4 Khoản 4 |
| Chủ thể dữ liệu không được cản trở nghĩa vụ pháp lý của bên kiểm soát dữ liệu, hoặc làm tổn hại đến quyền của người khác, khi thực hiện quyền của mình | Luật 91/2025 Điều 4 Khoản 3 b, c |
| Việc xóa diễn ra theo yêu cầu của chủ thể dữ liệu, khi họ chấp nhận các rủi ro và thiệt hại có thể xảy ra | Luật 91/2025 Điều 14 Khoản 1 a |
| Bên kiểm soát dữ liệu từ chối xóa trong các trường hợp tại Điều 19 (ví dụ, nghĩa vụ theo luật khác). Khi không thể xóa vì lý do chính đáng, bên kiểm soát thông báo cho chủ thể dữ liệu | Luật 91/2025 Điều 14 Khoản 2, Khoản 5 |
| Việc xóa sử dụng các biện pháp an toàn và ngăn chặn khôi phục trái phép | Luật 91/2025 Điều 14 Khoản 3, Khoản 4 |
| Bên kiểm soát dữ liệu cung cấp dữ liệu cho chủ thể dữ liệu theo yêu cầu, trừ khi việc đó gây tổn hại đến tính mạng, sức khỏe, hoặc tài sản của người khác | Luật 91/2025 Điều 15 Khoản 2 a |
| Việc rút lại sự đồng ý không hủy bỏ các hoạt động xử lý đã thực hiện trước khi rút lại | Luật 91/2025 Điều 10 Khoản 4 |
| Bên kiểm soát dữ liệu công bố quy trình và biểu mẫu rõ ràng cho từng quyền | Nghị định 356/2025 Điều 5 Khoản 1 |
| Cung cấp dữ liệu: phản hồi trong 2 ngày làm việc, hoàn thành trong 10 ngày | Nghị định 356/2025 Điều 5 Khoản 3 |
| Xóa dữ liệu: phản hồi trong 2 ngày làm việc, hoàn thành trong 20 ngày, hoặc 30 ngày nếu thông qua bên xử lý dữ liệu hoặc bên thứ ba | Nghị định 356/2025 Điều 5 Khoản 4 |
| Bên kiểm soát dữ liệu lưu giữ bằng chứng đồng ý, và chịu nghĩa vụ chứng minh khi có tranh chấp | Nghị định 356/2025 Điều 6 Khoản 2 |
| Nền tảng cho phép người bán tải dữ liệu hợp đồng trong 3 năm | Nghị định 248/2026 Điều 18 (kiểm toán, tiêu chí V1) |
| Nhật ký hệ thống về tài khoản, đăng nhập, đăng xuất, và IP được lưu ít nhất 12 tháng | Nghị định 333/2026 Điều 16 (kiểm toán, tiêu chí V10; chỉ tóm tắt) |

Kết quả cho brief này:

- Việc tự xóa và tự tải dữ liệu hoàn thành ngay lập tức, nên đáp ứng các giới hạn 10 ngày và 20 ngày.
- Các bản ghi được giữ lại (lịch đặt sân, trận, đánh giá) không còn chứa tên, số điện thoại, hoặc email. Chúng chỉ giữ `id` tài khoản, vốn không còn liên kết tới một cá nhân. Lịch đặt sân được giữ lại vì chủ sân cần lưu dữ liệu hợp đồng của họ (Nghị định 248/2026 Điều 18).
- Việc xóa phải chờ khi người dùng có lịch đặt sân trong tương lai hoặc trận trong tương lai. Lịch đặt sân là giao dịch với chủ sân, nên việc tự ý hủy thay người dùng sẽ gây thiệt hại cho chủ sân và những người chơi khác (Luật 91/2025 Điều 4 Khoản 3 c). Người dùng hủy hoặc rời bằng các chức năng hiện có, rồi mới xóa.

## Thuật ngữ

| Thuật ngữ | Ý nghĩa |
|---|---|
| Tài khoản đã xóa | Một dòng `User` có `deletedAt` không null. Tên là "Người dùng đã xóa". Cột số điện thoại chứa chính `id` của nó (xem "Dữ liệu") |
| Cam kết đang mở | Một lịch đặt sân có nguồn `APP` do người dùng tạo, `endAt` sau thời điểm hiện tại, và trạng thái `CONFIRMED`, hoặc trạng thái `PENDING` với `confirmDeadline` null hoặc chưa quá hạn (BR-8). Hoặc một dòng `MatchPlayer` của người dùng trong trận có trạng thái `OPEN` hoặc `FULL` mà lịch đặt sân của trận là cam kết đang mở theo cùng điều kiện: trạng thái `ACTIVE` khi `endAt` của lịch đặt sân sau thời điểm hiện tại, hoặc trạng thái `PENDING` khi `startAt` của lịch đặt sân sau thời điểm hiện tại (BR-52). Trận tự tổ chức đã được bao gồm trong lịch đặt sân của nó. Trận đã hủy hoặc yêu cầu đã hết hạn không bao giờ chặn việc xóa |
| Bản sao dữ liệu | Tệp JSON `AccountExport` mà chức năng tải dữ liệu trả về |

## Tiêu chí chấp nhận

### API: tải dữ liệu (bước 1)

| Nhãn | Cho trước | Khi | Thì |
|---|---|---|---|
| AC-1 | `USER` đã đăng nhập | `GET /api/account/export` | 200, `Content-Type: application/json`, `Content-Disposition: attachment; filename="monsport-du-lieu-<YYYY-MM-DD>.json"`. Phần thân phân tích được theo `AccountExport` |
| AC-2 | `USER` có lịch đặt sân, trận tự tổ chức, trận đã tham gia, đánh giá nhận được, đánh giá đã gửi, thông báo, thiết bị đẩy, token truy cập, và kết nối OAuth | `GET /api/account/export` | Mỗi mục của `AccountExport` chứa đúng các dòng của người dùng này. Không có dòng của người dùng khác |
| AC-3 | Như AC-2 | `GET /api/account/export` | Phần thân không có `passwordHash`, không có hash của token, không có `p256dh`, không có khóa `auth`, không có endpoint đẩy đầy đủ (chỉ có origin), và không có id người đánh giá trong `ratingsReceived`. Không có lịch đặt sân với nguồn `PHONE` |
| AC-4 | Chưa đăng nhập | `GET /api/account/export` | 401 |
| AC-5 | `OWNER`, `STAFF`, hoặc `ADMIN` | `GET /api/account/export` | 403 |
| AC-6 | `USER` đã thực hiện 5 lần tải trong giờ vừa qua | Lần `GET /api/account/export` thứ sáu | 429 với `Messages.tooManyAttempts` và `Retry-After` (bộ đếm `account-export`, BR-61) |

### API: xóa (bước 1)

| Nhãn | Cho trước | Khi | Thì |
|---|---|---|---|
| AC-7 | `USER` có mật khẩu, không có cam kết đang mở | `POST /api/account/delete` với `{ confirm: "XÓA TÀI KHOẢN", password: <correct> }` | 204. Cookie phiên đăng nhập bị xóa. Trong CSDL: `deletedAt` = hiện tại, `name` = "Người dùng đã xóa", `phone` = `id` của người dùng, `passwordHash`, `googleSub`, `email`, `phoneVerifiedAt`, `skillLevel` = null, `sessionsValidFrom` = hiện tại |
| AC-8 | Như AC-7 | Cùng lời gọi | Trong cùng giao dịch: các dòng `PhoneOtp` của khóa số điện thoại cũ, các dòng `Notification` và `PushSubscription` của người dùng bị xóa. Các dòng `AccessToken` và `OAuthConnection` của người dùng được gán `revokedAt` = hiện tại nếu đang null (BR-62). Các dòng `OAuthRequest` không bị đụng đến trong giao dịch này: chúng hết hạn sau 10 phút (mã hết hạn sau 1 phút) và bị dọn sạch 1 ngày sau khi hết hạn, và việc đổi mã vốn đã từ chối người dùng đã xóa |
| AC-9 | Như AC-7 | Cùng lời gọi | Các dòng `Booking`, `Match`, `MatchPlayer`, và `PlayerRating` của người dùng giữ nguyên. `id`, `role`, `lockedAt`, `staffVenueId`, `consentAt`, `consentVersion`, và `createdAt` giữ nguyên |
| AC-10 | `USER` đăng ký bằng Google, không có mật khẩu | `POST /api/account/delete` với `{ confirm: "XÓA TÀI KHOẢN" }` | Như AC-7 và AC-8. Không yêu cầu mật khẩu |
| AC-11 | `USER` có mật khẩu | Phần thân có `password` sai hoặc thiếu | 403 "Mật khẩu không đúng". CSDL không đổi. Lời gọi được tính vào bộ đếm `account-delete` (BR-61) |
| AC-12 | Bất kỳ `USER` nào | `confirm` không khớp chính xác "XÓA TÀI KHOẢN" | 400 `Messages.invalid`. CSDL không đổi |
| AC-13 | `USER` có cam kết đang mở | Lời gọi xóa hợp lệ | 409 với thông báo "Bạn còn lịch đặt sân hoặc trận chưa diễn ra. Hãy hủy hoặc rời trước khi xóa tài khoản" và `blockers`: danh sách `{ kind: "BOOKING" \| "MATCH", id, startAt }`. CSDL không đổi |
| AC-14 | `USER` có các cam kết đang mở đều đã kết thúc (`endAt` trước hiện tại) | Lời gọi xóa hợp lệ | 204 như trong AC-7 |
| AC-15 | `OWNER`, `STAFF`, hoặc `ADMIN` | `POST /api/account/delete` | 403. CSDL không đổi |
| AC-16 | Chưa đăng nhập | `POST /api/account/delete` | 401 |
| AC-17 | 5 lần gọi xóa thất bại cho người dùng trong 15 phút | Lần gọi thứ sáu | 429 với `Messages.tooManyAttempts` và `Retry-After` (bộ đếm `account-delete`, BR-61) |
| AC-18 | Tài khoản đã xóa | Đăng nhập bằng số điện thoại và mật khẩu cũ, đăng nhập Google bằng tài khoản Google cũ, cookie phiên cũ, access token cũ, OAuth token cũ | Mỗi trường hợp đều thất bại giống như đối với tài khoản không tồn tại. Số điện thoại cũ và tài khoản Google cũ có thể đăng ký tài khoản mới |
| AC-19 | Tài khoản đã xóa từng là người chơi trong một trận đã qua hoặc là người tạo của một lịch đặt sân đã qua | Chủ trận mở trận. Chủ sân hoặc nhân viên mở danh sách đặt sân, lịch biểu, hoặc trang tài chính | Tên hiển thị "Người dùng đã xóa". Số điện thoại là `null`, kể cả trong `MatchDetailView` cho chủ trận. Không có khung nhìn nào trả về giá trị số điện thoại đang lưu của tài khoản đã xóa. Trang tài chính vẫn đếm các lịch đặt sân của tài khoản đã xóa trong `totalCustomers` và `returningCustomers` |
| AC-20 | Người dùng gửi yêu cầu đặt sân, mở trận, hoặc tham gia trận song song với việc xóa | Cả hai lời gọi cùng chạy | Hoặc việc xóa trả về 409 (dòng mới là một cam kết đang mở), hoặc lời gọi kia trả về 401. Không tồn tại cam kết đang mở nào cho một tài khoản đã xóa (BR-63) |

### Web (bước 2)

| Nhãn | Cho trước | Khi | Thì |
|---|---|---|---|
| AC-21 | `USER` ở trang `/ho-so` | Trang tải xong | Mục "Dữ liệu của bạn" có nút "Tải dữ liệu" và nút "Xóa tài khoản" |
| AC-22 | AC-21 | Nhấn "Tải dữ liệu" | Trình duyệt lưu tệp từ AC-1. Lỗi API hiển thị qua `errorMessage` |
| AC-23 | AC-21 | Nhấn "Xóa tài khoản" | Một hộp thoại nêu rõ những gì bị xóa, những gì được giữ lại, việc xóa không thể hoàn tác, và liên kết tới "Chính sách bảo mật". Hộp thoại gợi ý "Tải dữ liệu" trước. Hộp thoại có ô nhập chữ cho "XÓA TÀI KHOẢN", ô mật khẩu chỉ hiện khi tài khoản có mật khẩu, nút "Xóa vĩnh viễn" đang bị vô hiệu hóa, và nút "Hủy" |
| AC-24 | Hộp thoại từ AC-23 | Chữ đã nhập không khớp chính xác "XÓA TÀI KHOẢN" | "Xóa vĩnh viễn" vẫn bị vô hiệu hóa. Không gọi API |
| AC-25 | Hộp thoại từ AC-23 | Đầu vào hợp lệ, API trả về 204 | Web xóa trạng thái phiên đăng nhập và mở `/` với thông báo "Tài khoản của bạn đã được xóa" |
| AC-26 | Hộp thoại từ AC-23 | API trả về 409 | Hộp thoại liệt kê từng mục chặn kèm ngày và liên kết tới `/lich-cua-toi`. Hộp thoại không đóng |
| AC-27 | Hộp thoại từ AC-23 | Ở chiều rộng 390px | Không có thanh cuộn ngang. Các nút cao ít nhất 44px. Tiêu điểm giữ trong hộp thoại, và nhấn Esc để đóng |
| AC-28 | `SessionUser` từ `/api/auth/me` | Trang `/ho-so` | Ô mật khẩu chỉ hiện khi `SessionUser.hasPassword` là true |

### Văn bản pháp lý (bước 2)

| Nhãn | Cho trước | Khi | Thì |
|---|---|---|---|
| AC-29 | `PRIVACY_NOTICE`, các mục `thoi-gian-luu`, `xem-sua`, `xoa-han-che` của "Chính sách bảo mật", và mục về xóa tài khoản của "Quy chế hoạt động" | Kiểm thử đọc văn bản | Không có câu nào nói ứng dụng không có tự xóa tài khoản hoặc không có tải dữ liệu. Văn bản nêu tên trang `/ho-so`, mục "Dữ liệu của bạn", những gì việc xóa giữ lại, và thời hạn sao lưu 7 ngày. Chủ sân và nhân viên vẫn dùng đầu mối liên hệ |
| AC-30 | Văn bản pháp lý đã thay đổi | Kiểm thử đọc `LEGAL_DOCS_VERSION` và `LEGAL_DOCS_EFFECTIVE` | Cả hai đều bằng ngày của bước 2. Người dùng thấy lại màn hình đồng ý của F-044 |

## Hợp đồng

`packages/shared/src/account-data.ts` (mới):

- `DELETE_CONFIRM_TEXT = 'XÓA TÀI KHOẢN'`.
- `DeleteAccountRequest = z.object({ confirm: z.literal(DELETE_CONFIRM_TEXT), password: z.string().min(1).max(128).optional() }).strict()`.
- `DeleteAccountBlocker = z.object({ kind: z.enum(['BOOKING', 'MATCH']), id: z.uuid(), startAt: Instant })`.
- `AccountExport = z.object({ exportedAt, legalDocsVersion, account, bookings, matchesHosted, matchesJoined, ratingsReceived, ratingsGiven, notifications, pushDevices, accessTokens, oauthConnections })`.
  - `account`: `id`, `name`, `phone`, `role`, `email` (nullable), `googleLinked` (boolean), `phoneVerifiedAt`, `skillLevel`, `consentAt`, `consentVersion`, `createdAt`.
  - `bookings` (nguồn `APP`, `createdById` = người dùng): `id`, `venueName`, `courtName`, `sport`, `startAt`, `endAt`, `status`, `priceTotal`, `paidAtVenue`, `seriesId`, `createdAt`, `confirmedAt`, `cancelledAt`.
  - `matchesHosted`: `id`, `bookingId`, `sport`, `capacity`, `pricePerSlot`, `status`, `joinMode`, `createdAt`.
  - `matchesJoined`: `matchId`, `status`, `joinedAt`, `leftAt`.
  - `ratingsReceived`: `matchId`, `stars`, `noShow`, `createdAt`. Không có người đánh giá.
  - `ratingsGiven`: `matchId`, `playerName`, `stars`, `noShow`, `createdAt`.
  - `notifications`: `type`, `bookingId`, `matchId`, `readAt`, `createdAt`.
  - `pushDevices`: `endpointOrigin`, `createdAt`.
  - `accessTokens`: `name`, `prefix`, `scope`, `expiresAt`, `lastUsedAt`, `revokedAt`, `createdAt`.
  - `oauthConnections`: `clientName`, `scope`, `lastUsedAt`, `revokedAt`, `createdAt`.
- `SessionUser` thêm `hasPassword: z.boolean()`.
- `DELETED_USER_NAME = 'Người dùng đã xóa'`.

API (mô-đun mới `apps/api/src/modules/account/`):

- `GET /api/account/export`, phiên đăng nhập, vai trò `USER`. Trả về `AccountExport` dưới dạng tệp đính kèm.
- `POST /api/account/delete`, phiên đăng nhập, vai trò `USER`, phần thân `DeleteAccountRequest`. Trả về 204, 400, 403, 409 `{ message, blockers: DeleteAccountBlocker[] }`, hoặc 429.

API NestJS (`apps/api`) chứa tính năng này.

## Dữ liệu

- `User.phone` đổi từ `VarChar(10)` sang `VarChar(36)`, để tài khoản đã xóa có thể lưu chính `id` của nó. Giá trị vẫn là duy nhất và không khớp biểu thức chính quy `Phone`, nên không có lượt đăng nhập hoặc tìm kiếm nào khớp với nó. Migration chỉ mở rộng cột. Không backfill.
- Không có bảng mới. Không có cột mới.
- Cập nhật `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`: `User.phone` (độ dài, giá trị cho tài khoản đã xóa), `User.deletedAt` (BR-26, BR-62).
- Thêm vào `docs/en/requirements/2026/10/2026-10-16-business-rules.md`:
  - BR-61: Người dùng có thể tải dữ liệu của mình tối đa 5 lần mỗi giờ (bộ đếm `account-export`). Lời gọi xóa cho phép tối đa 5 lần thất bại trong 15 phút cho mỗi người dùng (bộ đếm `account-delete`).
  - BR-62: Việc xóa (BR-26, BR-38) cũng đặt null cho `passwordHash` và `skillLevel`, đặt `phone` bằng `id` của tài khoản, xóa các dòng `Notification` và `PushSubscription` của người dùng, thu hồi các token truy cập và kết nối OAuth của người dùng, và kết thúc mọi phiên đăng nhập. `consentAt` và `consentVersion` được giữ lại làm bằng chứng đồng ý (Nghị định 356/2025 Điều 6 Khoản 2). Các dòng `OAuthRequest` hết hạn sau 10 phút và bị dọn sạch sau đó 1 ngày. Việc xóa không thay đổi chúng. Mọi trường khác của `User` được giữ nguyên (AC-9).
  - BR-63: Người dùng có cam kết đang mở không thể xóa tài khoản. Giao dịch xóa khóa dòng `User` bằng `FOR UPDATE` trước khi kiểm tra. Các giao dịch yêu cầu đặt sân, mở trận, và tham gia trận khóa cùng dòng `User` đó bằng `FOR SHARE` và kiểm tra `deletedAt`. Thứ tự khóa: `Venue` (`FOR SHARE`, ở nơi luồng có khóa nó), rồi `User`, rồi `Court`, rồi `Booking` hoặc `Match`. Giao dịch xóa chỉ khóa dòng `User`, sau đó xóa các dòng `PhoneOtp`, `Notification`, và `PushSubscription`. Nó không bao giờ khóa `Venue`, `Court`, `Booking`, hoặc `Match`, và không bao giờ gọi `expireBookings`. Nó chạy qua `retryOnDeadlock`. `GoogleAuthService.verify` và `GoogleAuthService.callbackLink` khóa hoặc cập nhật dòng `User` trước khi chạm vào `PhoneOtp`, và chỉ ghi khi `deletedAt` là null. `SubscriptionsService.save` kiểm tra `deletedAt` sau khi khóa `User`.
- Sửa đổi BR-26: tên được thay bằng "Người dùng đã xóa"; số điện thoại được thay bằng `id` của tài khoản và không bao giờ được hiển thị.

## Các bước

| Bước | Nhánh | Đường dẫn | Tiêu chí |
|---|---|---|---|
| 1 | `feat/f045-1-account-api` | `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/<new>_f045_phone_length/`, `apps/api/src/generated/prisma/**`, `apps/api/src/modules/account/` (mới), `apps/api/src/app.module.ts`, `apps/api/src/modules/auth/` (các bộ đếm giới hạn tần suất, `hasPassword`, `SessionUser`, và `GoogleAuthService` cho BR-63), `apps/api/src/modules/bookings/` và `apps/api/src/modules/matches/` (chỉ kiểm tra `FOR SHARE` của BR-63 và `phone` `null` của AC-19), `apps/api/src/modules/finance/` (chỉ AC-19: nhóm khách hàng theo `createdById` cho các lịch đặt sân `APP`), `apps/api/src/modules/push/` (chỉ kiểm tra `deletedAt` của BR-63), `apps/api/src/modules/idor.e2e.test.ts`, `packages/shared/src/account-data.ts`, `packages/shared/src/booking.ts` (`SessionUser`), `packages/shared/src/match.ts` và `packages/shared/src/match.test.ts` (refine của `MatchDetailView` cho phép `phone` `null` cho người chơi đã xóa khi người xem là chủ trận), `packages/shared/src/index.ts`, các tệp kiểm thử bên cạnh, các tệp kiểm thử và fixture tạo `SessionUser` trong `apps/web/src/` và `apps/mobile/src/` (chỉ thêm trường), `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, `PROGRESS.md`, `@map.md` | AC-1 đến AC-20 |
| 2 | `feat/f045-2-web-account-data` | `apps/web/src/features/account/` (mới), `apps/web/src/app/pages.tsx` (chỉ `ProfilePage`: hiển thị mục dữ liệu tài khoản, truyền `hasPassword`, xóa phiên đăng nhập, và mở `/`), `packages/client/src/` (409 `blockers` trên `ApiError`, và tải tệp đọc `Content-Disposition`; các tệp kiểm thử bên cạnh), `apps/web/src/app/styles.css`, `packages/shared/src/legal/`, `packages/shared/src/account.ts` (`PRIVACY_NOTICE`), `packages/shared/src/legal.test.ts`, `packages/shared/src/account.test.ts`, các tệp kiểm thử bên cạnh, `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` (C8, C17), `PROGRESS.md`, `@map.md` | AC-21 đến AC-30 |
| 3 | `feat/f045-3-mobile-account-data`. Bắt đầu khi bước 2 chạy ổn định trên live | `apps/mobile/src/features/auth/ToiScreen.tsx`, `apps/mobile/src/features/account/` (mới), `packages/shared/src/legal/`, `packages/shared/src/legal.test.ts`, `packages/shared/src/account.ts`, và `packages/shared/src/account.test.ts` (chỉ phần văn bản nêu nơi chức năng chạy; thay đổi văn bản sẽ tăng `LEGAL_DOCS_VERSION` và `LEGAL_DOCS_EFFECTIVE` như trong AC-30), các tệp kiểm thử bên cạnh, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-21 đến AC-27 trên ứng dụng (tab "Tôi") |

Mỗi bước là một pull request tự vượt qua `pnpm check`. Văn bản pháp lý thay đổi ở bước 2, cùng với màn hình web, để không có văn bản nào hứa hẹn một chức năng chưa chạy trên thực tế.

## Giới hạn chỉnh sửa

- Được phép sửa: các đường dẫn trong "Các bước", ở đúng bước của chúng.
- Giữ nguyên nếu chưa được phê duyệt: `apps/web/src/features/auth/` (trừ các tệp kiểm thử tạo `SessionUser`), biểu mẫu đặt sân, `DESIGN.md`, `REVIEW.md`.

## Đánh giá

Bước 1 thay đổi lược đồ, dữ liệu cá nhân, và xử lý đồng thời: mô hình mạnh nhất, Neon Reviewer, `security-auditor`, và kỹ năng `rule-review` (`AGENTS.md`, "Autonomy"). Bước 2 thay đổi văn bản pháp lý và một màn hình: Neon Reviewer, `rule-review`, và `verify-flow` cục bộ.

| Rủi ro | Ở đâu | Kiểm soát |
|---|---|---|
| Việc xóa để sót dữ liệu cá nhân trong một dòng | Bước 1 | AC-7, AC-8. Một kiểm thử liệt kê mọi trường của `User` và mọi bảng có `userId`, và thất bại khi có mục mới chưa có quy tắc trong BR-62 |
| Việc tải dữ liệu làm lộ dữ liệu của người khác | Bước 1 | AC-2, AC-3. Kiểm thử IDOR trong `apps/api/src/modules/idor.e2e.test.ts` |
| Một lịch đặt sân được tạo cho tài khoản đang bị xóa | Bước 1 | AC-20, BR-63, thứ tự khóa |
| Tài khoản đã xóa có thể đăng nhập lại | Bước 1 | AC-18 |
| Một khung nhìn bị lỗi do giá trị `phone` đã mở rộng | Bước 1 | AC-19. Các khung nhìn trả về `null` cho tài khoản đã xóa |
| Văn bản pháp lý hứa hẹn nhiều hơn những gì ứng dụng làm được | Bước 2 | AC-29 |

## Giả định

| Giả định | Lý do |
|---|---|
| Việc xóa diễn ra ngay lập tức, với chuỗi xác nhận tự nhập và mật khẩu | Đáp ứng ngay giới hạn 20 ngày. Bước xác nhận thay cho thời gian hoàn tác. Mật khẩu chứng minh người trước màn hình là chủ tài khoản |
| Tài khoản chỉ dùng Google xác nhận bằng chuỗi chữ | Họ không có mật khẩu. Phiên đăng nhập vốn đã là đăng nhập Google. Hỏi lại Google sẽ thêm luồng chuyển hướng |
| Cột số điện thoại đã xóa lưu `id` tài khoản, không lưu "Người dùng đã xóa" | Cột này là duy nhất, nên một giá trị chữ không thể dùng cho nhiều tài khoản đã xóa. Đổi sang cho phép null sẽ làm thay đổi mọi kiểu dữ liệu đọc `User.phone`. Màn hình vẫn hiển thị "Người dùng đã xóa" |
| Đánh giá nhận được và đã gửi được giữ lại | Tài liệu tiếp nhận V1 giữ lại các trận để thống kê. Sau khi xóa, các dòng không còn liên kết tới cá nhân nào |
| `consentAt` và `consentVersion` được giữ lại | Nghị định 356/2025 Điều 6 Khoản 2 đặt nghĩa vụ chứng minh lên bên kiểm soát dữ liệu. Các giá trị này không chứa dữ liệu cá nhân |
| Người dùng hủy hoặc rời các cam kết đang mở trước | Hủy thay người dùng có thể gây thiệt hại cho chủ sân và các người chơi khác (Luật 91/2025 Điều 4 Khoản 3 c). Lịch đặt sân trong giới hạn 6 giờ (UC-6) sẽ chặn việc xóa cho đến khi kết thúc; thời gian này tối đa một ngày |
| Tệp tải về là tệp JSON | Một định dạng máy đọc được mà người dùng cũng có thể mở. Nghị định 356/2025 không quy định định dạng |
| Thay đổi văn bản pháp lý làm tăng `LEGAL_DOCS_VERSION` | Giả định của F-044: mọi thay đổi văn bản đều khiến tất cả người dùng phải đồng ý lại |

## Quyết định

Agent đã quyết định cả hai câu hỏi theo mục "Autonomy" của `AGENTS.md`: chọn phương án an toàn hơn. Không quyết định nào chặn một bước. Chủ sở hữu có thể đổi lại một trong hai sau này trong một brief mới.

| Câu hỏi | Quyết định | Lý do |
|---|---|---|
| Chủ sân và nhân viên: tự xóa và tải dữ liệu, hay chỉ qua đầu mối liên hệ? | Đầu mối liên hệ. Chủ nền tảng xử lý yêu cầu thủ công trong vòng 20 ngày (Nghị định 356/2025 Điều 5 Khoản 4). `HUMAN_DECISIONS.md` dòng 6 đã có mặc định này, nên không thêm dòng mới | Chủ sân nắm giữ sân, mặt sân, nhân viên, và lịch đặt sân của người khác, và có hợp đồng với nền tảng (Nghị định 248/2026 Điều 18). Tự xóa có thể làm hỏng lịch đặt sân của người chơi |
| Việc xóa có nên hủy các lịch đặt sân tương lai của người dùng và rời các trận của họ, thay vì chặn không? | Chặn với mã 409 (AC-13) | Chặn không làm thay đổi dữ liệu của người khác. Hủy thay người dùng có thể gây thiệt hại cho chủ sân và những người chơi khác (Luật 91/2025 Điều 4 Khoản 3 c). Người dùng có thể hủy hoặc rời bằng các chức năng hiện có |

## Hoàn thành khi

- Mọi AC đều có một kiểm thử đạt yêu cầu với nhãn của nó trong tên kiểm thử.
- `pnpm check` đạt trên pull request cuối cùng của mỗi bước.
- Các lượt đánh giá trong "Đánh giá" đã hoàn tất.
- Báo cáo kiểm toán `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` hiển thị C8 là "Partial" (chủ sân và nhân viên vẫn còn) và C17 là "Pass".
