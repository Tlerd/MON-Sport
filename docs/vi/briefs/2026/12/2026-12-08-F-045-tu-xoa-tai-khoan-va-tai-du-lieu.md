---
style: ste80
lang: en
---
<!-- vi: translated from docs/en/briefs/2026/12/2026-12-08-F-045-tu-xoa-tai-khoan-va-tai-du-lieu.md sha256:492a1d30129c. Edit the English file, then run pnpm docs:vi. -->

# F-045: Người dùng tự xóa tài khoản và tải dữ liệu của mình

Trạng thái: sẵn sàng triển khai
Nguồn: `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, tiêu chí C8, C17 và V2, cùng mục "What Agents Can Do in Code", dòng 3. Quy tắc xóa: tài liệu tiếp nhận V1, mục "Data", BR-26 và BR-38.

## Mục tiêu

Người chơi (vai trò `USER`) có thể tải xuống một bản sao dữ liệu cá nhân của mình và tự xóa tài khoản trên web mà không cần gửi yêu cầu cho đơn vị vận hành. Việc xóa có hiệu lực ngay lập tức. Hệ thống thay thế tên và số điện thoại bằng "Người dùng đã xóa", xóa liên kết Google, email, thiết bị, thông báo, token và phiên đăng nhập. Lịch đặt sân, trận đấu và đánh giá vẫn được giữ lại cho mục đích thống kê và thực hiện nghĩa vụ lưu trữ theo quy định pháp luật. Chính sách bảo mật, quy chế hoạt động và `PRIVACY_NOTICE` mô tả các chức năng mới này và ngừng nêu rằng ứng dụng không có tính năng xóa tài khoản.

## Ngoài phạm vi

| Nội dung ngoài phạm vi | Lý do loại trừ | Khi nào đưa vào lại |
|---|---|---|
| Xóa và tải dữ liệu trên ứng dụng (`apps/mobile`) | Xây dựng bản web trước (`docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`) | Bước 3 của brief này |
| Chủ sân và nhân viên tự xóa tài khoản | Chủ sân quản lý địa điểm, sân, nhân viên và lịch đặt sân của người khác. Chủ sân ký hợp đồng với nền tảng (Nghị định 248/2026 Điều 18). Nhân viên thuộc về chủ sân, và chủ sân đã có thể khóa họ (brief F-031) | Mục "Quyết định", dòng 1 |
| Chủ sân và nhân viên tải dữ liệu | Dữ liệu của họ chủ yếu là dữ liệu kinh doanh của địa điểm. Làm luồng cho một người chơi trước | Mục "Quyết định", dòng 1 |
| Tự chỉnh sửa tên và số điện thoại (Luật 91/2025 Điều 13) | Số điện thoại là thông tin đăng nhập và nơi nhận OTP. Việc thay đổi cần OTP (brief F-048) | Brief sau F-048 |
| Nút "rút lại sự đồng ý" và "hạn chế xử lý" tách biệt (Luật 91/2025 Điều 10) | Nếu không có sự đồng ý, ứng dụng không thể vận hành tài khoản, nên rút lại sự đồng ý tương đương với xóa tài khoản tại đây. Hạn chế xử lý cần một trạng thái tài khoản mới | Brief sau. Từ nay đến lúc đó, đầu mối liên hệ sẽ xử lý |
| Xóa dữ liệu khách hàng do chủ sân nhập cho lịch đặt sân qua điện thoại (`Booking.customerName`, `customerPhone`) | Khách hàng không có tài khoản nên ứng dụng không thể xác minh người yêu cầu | Brief F-046 (kênh khiếu nại) |
| Thời gian chờ hoặc "hoàn tác" trước khi xóa | Nghị định 356/2025 Điều 5 Khoản 4 cho phép 20 ngày, nhưng thời gian hoàn tác làm phát sinh tác vụ định kỳ và một trạng thái tài khoản mới. Bước xác nhận bên dưới giúp ngăn thao tác nhầm | Khi người dùng yêu cầu |
| Xóa sạch bản sao lưu Cloud SQL | Bản sao lưu tự động hết hạn sau 7 ngày (`docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`). Chính sách bảo mật nêu rõ điều này | Không làm trong mã nguồn |
| Nhật ký đăng nhập và nội dung | Các nhật ký này chưa tồn tại (brief F-047) | F-047 quy định cách xóa xử lý các nhật ký đó |
| Công cụ MCP để xóa hoặc tải dữ liệu | Việc xóa phải có bước con người xác nhận trên màn hình | Không bao giờ |

## Nghiên cứu

Agent đã đọc các văn bản này vào ngày 08/12/2026. Kiểm tra lại sau ngày 08/03/2027. Các URL nằm trong `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, nguồn [3], [4], [5] và [9].

| Yêu cầu | Căn cứ pháp lý |
|---|---|
| Chủ thể dữ liệu có quyền yêu cầu cung cấp, xóa, hạn chế xử lý dữ liệu của mình và rút lại sự đồng ý | Luật 91/2025 Điều 4 Khoản 1 b, d |
| Đơn vị vận hành phải tạo điều kiện thuận lợi cho việc thực hiện các quyền và không được gây cản trở | Luật 91/2025 Điều 4 Khoản 4 |
| Chủ thể dữ liệu không được cản trở nghĩa vụ pháp lý của bên kiểm soát dữ liệu hoặc xâm phạm quyền của người khác khi thực hiện quyền của mình | Luật 91/2025 Điều 4 Khoản 3 b, c |
| Việc xóa diễn ra theo yêu cầu của chủ thể dữ liệu, khi họ chấp nhận các rủi ro và thiệt hại có thể phát sinh | Luật 91/2025 Điều 14 Khoản 1 a |
| Bên kiểm soát dữ liệu từ chối xóa trong các trường hợp tại Điều 19 (ví dụ: nghĩa vụ theo luật khác). Khi không thể xóa vì lý do chính đáng, bên kiểm soát thông báo cho chủ thể dữ liệu | Luật 91/2025 Điều 14 Khoản 2, Khoản 5 |
| Việc xóa sử dụng các biện pháp an toàn và ngăn chặn khôi phục trái phép | Luật 91/2025 Điều 14 Khoản 3, Khoản 4 |
| Bên kiểm soát dữ liệu cung cấp dữ liệu cho chủ thể dữ liệu khi có yêu cầu, trừ trường hợp gây ảnh hưởng đến tính mạng, sức khỏe hoặc tài sản của người khác | Luật 91/2025 Điều 15 Khoản 2 a |
| Việc rút lại sự đồng ý không hủy bỏ tính hợp pháp của việc xử lý đã thực hiện trước thời điểm rút lại | Luật 91/2025 Điều 10 Khoản 4 |
| Bên kiểm soát dữ liệu công bố rõ quy trình và biểu mẫu cho từng quyền | Nghị định 356/2025 Điều 5 Khoản 1 |
| Cung cấp dữ liệu: phản hồi trong 2 ngày làm việc, hoàn tất trong 10 ngày | Nghị định 356/2025 Điều 5 Khoản 3 |
| Xóa dữ liệu: phản hồi trong 2 ngày làm việc, hoàn tất trong 20 ngày, hoặc 30 ngày nếu thông qua bên xử lý hoặc bên thứ ba | Nghị định 356/2025 Điều 5 Khoản 4 |
| Bên kiểm soát dữ liệu lưu giữ bằng chứng đồng ý và chịu trách nhiệm chứng minh khi có tranh chấp | Nghị định 356/2025 Điều 6 Khoản 2 |
| Nền tảng cho phép người bán tải xuống dữ liệu hợp đồng trong 3 năm | Nghị định 248/2026 Điều 18 (kiểm tra, tiêu chí V1) |
| Nhật ký hệ thống về tài khoản, đăng nhập, đăng xuất và IP được lưu tối thiểu 12 tháng | Nghị định 333/2026 Điều 16 (kiểm tra, tiêu chí V10; chỉ tóm tắt) |

Kết quả cho brief này:

- Tính năng tự xóa và tải dữ liệu hoàn tất ngay lập tức, do đó đáp ứng thời hạn 10 ngày và 20 ngày.
- Các dòng dữ liệu được giữ lại (lịch đặt sân, trận đấu, đánh giá) không còn chứa tên, số điện thoại hay email. Chúng chỉ giữ `id` tài khoản, và giá trị này không còn liên kết với một cá nhân nào. Lịch đặt sân được giữ lại vì chủ sân cần lưu dữ liệu hợp đồng của họ (Nghị định 248/2026 Điều 18).
- Việc xóa phải chờ nếu người dùng còn lịch đặt sân hoặc trận đấu trong tương lai. Lịch đặt sân là giao dịch với chủ sân, nên việc hủy thay cho người dùng sẽ gây thiệt hại cho chủ sân và các người chơi khác (Luật 91/2025 Điều 4 Khoản 3 c). Người dùng hủy hoặc rời bằng các chức năng hiện có rồi mới xóa.

## Thuật ngữ

| Thuật ngữ | Ý nghĩa |
|---|---|
| Tài khoản đã xóa | Một dòng `User` có `deletedAt` khác null. Tên của tài khoản là "Người dùng đã xóa". Cột số điện thoại chứa chính `id` của tài khoản (xem mục "Dữ liệu") |
| Cam kết đang mở | Một lịch đặt sân có nguồn `APP` do người dùng tạo, có `endAt` sau thời điểm hiện tại, và trạng thái `CONFIRMED`, hoặc trạng thái `PENDING` với `confirmDeadline` là null hoặc chưa quá hạn (BR-8). Hoặc một dòng `MatchPlayer` của người dùng trong trận đấu có trạng thái `OPEN` hoặc `FULL` mà lịch đặt sân của trận đó là cam kết đang mở theo cùng điều kiện: trạng thái `ACTIVE` khi `endAt` của lịch đặt sân sau thời điểm hiện tại, hoặc trạng thái `PENDING` khi `startAt` của lịch đặt sân sau thời điểm hiện tại (BR-52). Trận đấu do người dùng tạo đã được bao gồm bởi lịch đặt sân của trận đó. Trận đấu đã hủy hoặc yêu cầu đã hết hạn không bao giờ chặn việc xóa |
| Bản sao dữ liệu | Tệp JSON `AccountExport` mà tính năng tải dữ liệu trả về |

## Tiêu chí chấp nhận

### API: tải dữ liệu (bước 1)

| Nhãn | Điều kiện ban đầu | Khi | Kết quả mong đợi |
|---|---|---|---|
| AC-1 | `USER` đã đăng nhập | `GET /api/account/export` | 200, `Content-Type: application/json`, `Content-Disposition: attachment; filename="monsport-du-lieu-<YYYY-MM-DD>.json"`. Nội dung phản hồi phân tích được bằng `AccountExport` |
| AC-2 | `USER` có lịch đặt sân, trận đấu đã tạo, trận đấu đã tham gia, đánh giá nhận được, đánh giá đã gửi, thông báo, thiết bị nhận thông báo đẩy, token truy cập và kết nối OAuth | `GET /api/account/export` | Mỗi phần của `AccountExport` chứa chính xác các dòng của người dùng này. Không có dòng của người dùng khác |
| AC-3 | Giống AC-2 | `GET /api/account/export` | Nội dung phản hồi không có `passwordHash`, không có token hash, không có `p256dh`, không có khóa `auth`, không có toàn bộ push endpoint (chỉ có origin), và không có id người đánh giá trong `ratingsReceived`. Không có lịch đặt sân nào có nguồn `PHONE` |
| AC-4 | Chưa đăng nhập | `GET /api/account/export` | 401 |
| AC-5 | `OWNER`, `STAFF` hoặc `ADMIN` | `GET /api/account/export` | 403 |
| AC-6 | `USER` đã tải xuống 5 lần trong một giờ qua | Lần gọi `GET /api/account/export` thứ sáu | 429 kèm `Messages.tooManyAttempts` và `Retry-After` (bộ đếm `account-export`, BR-61) |

### API: xóa tài khoản (bước 1)

| Nhãn | Điều kiện ban đầu | Khi | Kết quả mong đợi |
|---|---|---|---|
| AC-7 | `USER` có mật khẩu, không có cam kết đang mở | `POST /api/account/delete` với `{ confirm: "XÓA TÀI KHOẢN", password: <correct> }` | 204. Cookie phiên đăng nhập bị xóa. Trong DB: `deletedAt` = hiện tại, `name` = "Người dùng đã xóa", `phone` = `id` của người dùng, `passwordHash`, `googleSub`, `email`, `phoneVerifiedAt`, `skillLevel` = null, `sessionsValidFrom` = hiện tại |
| AC-8 | Giống AC-7 | Cùng lần gọi đó | Trong cùng một giao dịch: các dòng `PhoneOtp` ứng với khóa số điện thoại cũ, các dòng `Notification` và `PushSubscription` của người dùng bị xóa. Các dòng `AccessToken` và `OAuthConnection` của người dùng được gán `revokedAt` = hiện tại nếu đang null (BR-62). Các dòng `OAuthRequest` không bị đụng tới trong giao dịch này: chúng hết hạn sau 1 ngày và bước đổi mã đã từ chối người dùng đã xóa |
| AC-9 | Giống AC-7 | Cùng lần gọi đó | Các dòng `Booking`, `Match`, `MatchPlayer` và `PlayerRating` của người dùng giữ nguyên. `id`, `role`, `lockedAt`, `staffVenueId`, `consentAt`, `consentVersion` và `createdAt` giữ nguyên |
| AC-10 | `USER` đăng ký bằng Google, không có mật khẩu | `POST /api/account/delete` với `{ confirm: "XÓA TÀI KHOẢN" }` | Giống AC-7 và AC-8. Không yêu cầu mật khẩu |
| AC-11 | `USER` có mật khẩu | Body có `password` sai hoặc thiếu | 403 "Mật khẩu không đúng". DB giữ nguyên. Lần gọi được tính vào bộ đếm `account-delete` (BR-61) |
| AC-12 | Bất kỳ `USER` nào | `confirm` không khớp chính xác với "XÓA TÀI KHOẢN" | 400 `Messages.invalid`. DB giữ nguyên |
| AC-13 | `USER` có cam kết đang mở | Lệnh gọi xóa hợp lệ | 409 kèm thông báo "Bạn còn lịch đặt sân hoặc trận chưa diễn ra. Hãy hủy hoặc rời trước khi xóa tài khoản" và `blockers`: danh sách gồm `{ kind: "BOOKING" \| "MATCH", id, startAt }`. DB giữ nguyên |
| AC-14 | `USER` có các cam kết đang mở đều đã kết thúc (`endAt` trước thời điểm hiện tại) | Lệnh gọi xóa hợp lệ | 204 như trong AC-7 |
| AC-15 | `OWNER`, `STAFF` hoặc `ADMIN` | `POST /api/account/delete` | 403. DB giữ nguyên |
| AC-16 | Chưa đăng nhập | `POST /api/account/delete` | 401 |
| AC-17 | 5 lần gọi xóa thất bại cho người dùng đó trong 15 phút | Lần gọi thứ sáu | 429 kèm `Messages.tooManyAttempts` và `Retry-After` (BR-61) |
| AC-18 | Tài khoản đã xóa | Đăng nhập bằng số điện thoại và mật khẩu cũ, đăng nhập Google bằng tài khoản Google cũ, cookie phiên cũ, access token cũ, OAuth token cũ | Tất cả đều thất bại giống như đối với tài khoản không tồn tại. Số điện thoại cũ và tài khoản Google cũ có thể đăng ký tài khoản mới |
| AC-19 | Tài khoản đã xóa từng là người chơi trong trận đấu cũ hoặc người tạo lịch đặt sân cũ | Chủ trận mở trận đấu. Chủ sân hoặc nhân viên mở danh sách lịch đặt sân, lịch biểu hoặc trang tài chính | Tên hiển thị là "Người dùng đã xóa". Số điện thoại là `null`, kể cả trong `MatchDetailView` cho chủ trận. Không có khung nhìn nào trả về giá trị số điện thoại đang lưu của tài khoản đã xóa. Trang tài chính vẫn tính các lịch đặt sân của tài khoản đã xóa vào `totalCustomers` và `returningCustomers` |
| AC-20 | Người dùng gửi yêu cầu đặt sân, mở trận đấu hoặc tham gia trận đấu song song với việc xóa | Cả hai lệnh gọi cùng chạy | Hoặc việc xóa trả về 409 (dòng mới tạo là một cam kết đang mở), hoặc lệnh gọi kia trả về 401. Không có cam kết đang mở nào tồn tại cho một tài khoản đã xóa (BR-63) |

### Web (bước 2)

| Nhãn | Điều kiện ban đầu | Khi | Kết quả mong đợi |
|---|---|---|---|
| AC-21 | `USER` trên `/ho-so` | Trang tải xong | Một mục "Dữ liệu của bạn" có nút "Tải dữ liệu" và nút "Xóa tài khoản" |
| AC-22 | AC-21 | Nhấn "Tải dữ liệu" | Trình duyệt lưu tệp từ AC-1. Lỗi API hiển thị bằng `errorMessage` |
| AC-23 | AC-21 | Nhấn "Xóa tài khoản" | Một hộp thoại nêu rõ những gì bị xóa, những gì được giữ lại, việc xóa không thể hoàn tác và dẫn liên kết tới "Chính sách bảo mật". Hộp thoại gợi ý nhấn "Tải dữ liệu" trước. Có một ô nhập văn bản cho "XÓA TÀI KHOẢN", một ô mật khẩu chỉ hiện khi tài khoản có mật khẩu, nút "Xóa vĩnh viễn" ở trạng thái vô hiệu hóa và nút "Hủy" |
| AC-24 | Hộp thoại từ AC-23 | Văn bản nhập không khớp chính xác với "XÓA TÀI KHOẢN" | Nút "Xóa vĩnh viễn" vẫn bị vô hiệu hóa. Không gọi API |
| AC-25 | Hộp thoại từ AC-23 | Dữ liệu nhập hợp lệ, API trả về 204 | Web xóa trạng thái phiên đăng nhập và mở `/` kèm thông báo "Tài khoản của bạn đã được xóa" |
| AC-26 | Hộp thoại từ AC-23 | API trả về 409 | Hộp thoại liệt kê từng mục chặn kèm ngày và liên kết tới `/lich-cua-toi`. Hộp thoại không đóng lại |
| AC-27 | Hộp thoại từ AC-23 | Ở chiều rộng 390px | Không có thanh cuộn ngang. Các nút cao ít nhất 44px. Tiêu điểm bàn phím nằm trong hộp thoại và phím Esc đóng được hộp thoại |
| AC-28 | `SessionUser` từ `/api/auth/me` | Trang `/ho-so` | Ô mật khẩu chỉ hiển thị khi `SessionUser.hasPassword` là true |

### Văn bản pháp lý (bước 2)

| Nhãn | Điều kiện ban đầu | Khi | Kết quả mong đợi |
|---|---|---|---|
| AC-29 | `PRIVACY_NOTICE`, các mục `thoi-gian-luu`, `xem-sua`, `xoa-han-che` của "Chính sách bảo mật", và mục xóa tài khoản của "Quy chế hoạt động" | Kiểm thử đọc văn bản | Không có câu nào nói rằng ứng dụng không có tính năng tự xóa hoặc không cho tải dữ liệu. Văn bản nêu rõ trang `/ho-so`, mục "Dữ liệu của bạn", những gì được giữ lại khi xóa và thời hạn sao lưu 7 ngày. Chủ sân và nhân viên vẫn sử dụng đầu mối liên hệ |
| AC-30 | Văn bản pháp lý đã thay đổi | Kiểm thử đọc `LEGAL_DOCS_VERSION` và `LEGAL_DOCS_EFFECTIVE` | Cả hai đều bằng ngày thực hiện bước 2. Người dùng nhìn thấy lại màn hình đồng ý của F-044 |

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
- `SessionUser` bổ sung `hasPassword: z.boolean()`.
- `DELETED_USER_NAME = 'Người dùng đã xóa'`.

API (module mới `apps/api/src/modules/account/`):

- `GET /api/account/export`, phiên đăng nhập, vai trò `USER`. Trả về `AccountExport` dưới dạng tệp đính kèm.
- `POST /api/account/delete`, phiên đăng nhập, vai trò `USER`, phần thân `DeleteAccountRequest`. Trả về 204, 400, 403, 409 `{ message, blockers: DeleteAccountBlocker[] }` hoặc 429.

NestJS API (`apps/api`) chứa tính năng này. Bản thử nghiệm Rust (ADR 0011) chưa chuyển module xác thực trước bước 5, nên F-045 không chạm vào `apps/api-rs`.

## Dữ liệu

- `User.phone` đổi từ `VarChar(10)` thành `VarChar(36)` để tài khoản đã xóa có thể lưu chính `id` của mình. Giá trị này vẫn duy nhất và không khớp biểu thức chính quy `Phone`, nên không có thao tác đăng nhập hay tìm kiếm nào khớp với nó. Migration chỉ mở rộng độ dài cột. Không backfill dữ liệu.
- Không có bảng mới. Không có cột mới.
- Cập nhật `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`: `User.phone` (độ dài, giá trị đối với tài khoản đã xóa), `User.deletedAt` (BR-26, BR-62).
- Bổ sung vào `docs/en/requirements/2026/10/2026-10-16-business-rules.md`:
  - BR-61: Người dùng chỉ được tải dữ liệu của mình tối đa 5 lần mỗi giờ (bộ đếm `account-export`). Lệnh gọi xóa cho phép tối đa 5 lần thử thất bại trong 15 phút đối với mỗi người dùng (bộ đếm `account-delete`).
  - BR-62: Việc xóa (BR-26, BR-38) đồng thời gán null cho `passwordHash` và `skillLevel`, đặt `phone` bằng `id` tài khoản, xóa các dòng `Notification` và `PushSubscription` của người dùng, thu hồi các token truy cập và kết nối OAuth của người dùng, và kết thúc mọi phiên đăng nhập. `consentAt` và `consentVersion` được giữ lại làm bằng chứng đồng ý (Nghị định 356/2025 Điều 6 Khoản 2). Các dòng `OAuthRequest` hết hạn sau 1 ngày và không bị thay đổi. Mọi trường khác của `User` được giữ nguyên (AC-9).
  - BR-63: Người dùng còn cam kết đang mở không thể xóa tài khoản. Giao dịch xóa khóa dòng `User` theo chế độ `FOR UPDATE` trước khi kiểm tra. Các giao dịch yêu cầu đặt sân, mở trận đấu và tham gia trận đấu khóa cùng dòng `User` theo chế độ `FOR SHARE` và kiểm tra `deletedAt`. Thứ tự khóa: `Venue` (`FOR SHARE`, tại những luồng có khóa bảng này), sau đó `User`, rồi `Court`, rồi `Booking` hoặc `Match`. Giao dịch xóa chỉ khóa dòng `User`, sau đó xóa các dòng `PhoneOtp`, `Notification` và `PushSubscription`. Nó không bao giờ khóa `Venue`, `Court`, `Booking` hay `Match`, và không bao giờ gọi `expireBookings`. Giao dịch này chạy qua `retryOnDeadlock`. `GoogleAuthService.verify` và `GoogleAuthService.callbackLink` khóa hoặc cập nhật dòng `User` trước khi chạm vào `PhoneOtp`, và chỉ ghi khi `deletedAt` là null. `SubscriptionsService.save` kiểm tra `deletedAt` sau khi khóa `User`.
- Sửa đổi BR-26: tên được thay thế bằng "Người dùng đã xóa"; số điện thoại được thay thế bằng `id` tài khoản và không bao giờ hiển thị.

## Các bước thực hiện

| Bước | Nhánh | Đường dẫn | Tiêu chí |
|---|---|---|---|
| 1 | `feat/f045-1-account-api` | `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/<new>_f045_phone_length/`, `apps/api/src/generated/prisma/**`, `apps/api/src/modules/account/` (mới), `apps/api/src/app.module.ts`, `apps/api/src/modules/auth/` (bộ đếm giới hạn tần suất, `hasPassword`, `SessionUser`), `apps/api/src/modules/bookings/` và `apps/api/src/modules/matches/` (chỉ kiểm tra `FOR SHARE` của BR-63 và số điện thoại `null` của AC-19), `apps/api/src/modules/finance/` (chỉ AC-19: nhóm khách hàng theo `createdById` cho các lịch đặt sân `APP`), `apps/api/src/modules/push/` (chỉ kiểm tra `deletedAt` của BR-63), `apps/api/src/modules/idor.e2e.test.ts`, `packages/shared/src/account-data.ts`, `packages/shared/src/booking.ts` (`SessionUser`), `packages/shared/src/match.ts` và `packages/shared/src/match.test.ts` (phần refine của `MatchDetailView` cho phép số điện thoại `null` đối với người chơi đã xóa khi người xem là chủ trận), `packages/shared/src/index.ts`, các bài kiểm thử nằm cạnh chúng, các bài kiểm thử và fixture khởi tạo `SessionUser` trong `apps/web/src/` và `apps/mobile/src/` (chỉ thêm trường), `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, `PROGRESS.md`, `@map.md` | AC-1 đến AC-20 |
| 2 | `feat/f045-2-web-account-data` | `apps/web/src/features/account/` (mới), `apps/web/src/app/pages.tsx` (chỉ `ProfilePage`: hiển thị mục dữ liệu tài khoản, truyền `hasPassword`, xóa phiên đăng nhập và mở `/`), `packages/client/src/` (`blockers` của lỗi 409 trên `ApiError`, và hàm tải tệp đọc `Content-Disposition`; các bài kiểm thử nằm cạnh chúng), `apps/web/src/app/styles.css`, `packages/shared/src/legal/`, `packages/shared/src/account.ts` (`PRIVACY_NOTICE`), `packages/shared/src/legal.test.ts`, `packages/shared/src/account.test.ts`, các bài kiểm thử nằm cạnh chúng, `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` (C8, C17), `PROGRESS.md`, `@map.md` | AC-21 đến AC-30 |
| 3 | `feat/f045-3-mobile-account-data`. Bắt đầu khi bước 2 chạy ổn định trên môi trường thực tế | `apps/mobile/src/features/auth/ToiScreen.tsx`, `apps/mobile/src/features/account/` (mới), `packages/shared/src/legal/` và `packages/shared/src/legal.test.ts` (chỉ phần văn bản nêu nơi tính năng chạy), các bài kiểm thử nằm cạnh chúng, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-21 đến AC-27 trên ứng dụng (tab "Tôi") |

Mỗi bước là một pull request tự vượt qua `pnpm check`. Văn bản pháp lý thay đổi ở bước 2, cùng lúc với màn hình web, để không có văn bản nào hứa hẹn một chức năng chưa hoạt động trên thực tế.

## Ranh giới chỉnh sửa

- Được phép sửa: các đường dẫn trong mục "Các bước thực hiện", đúng theo bước của mình.
- Giữ nguyên nếu chưa được chấp thuận: `apps/api-rs/`, `apps/web/src/features/auth/` (trừ các bài kiểm thử khởi tạo `SessionUser`), biểu mẫu đặt sân, `DESIGN.md`, `REVIEW.md`.

## Đánh giá

Bước 1 thay đổi lược đồ cơ sở dữ liệu, dữ liệu cá nhân và xử lý đồng thời: dùng mô hình mạnh nhất, Neon Reviewer, một lượt Carbon, `security-auditor` và skill `rule-review` (`AGENTS.md`, mục "Autonomy"). Bước 2 thay đổi văn bản pháp lý và một màn hình: Neon Reviewer, `rule-review` và `verify-flow` trên máy cục bộ.

| Rủi ro | Vị trí | Biện pháp kiểm soát |
|---|---|---|
| Việc xóa để sót dữ liệu cá nhân trong một dòng | Bước 1 | AC-7, AC-8. Một bài kiểm thử liệt kê mọi trường của `User` và mọi bảng có `userId`, và báo lỗi nếu có trường hoặc bảng mới chưa có quy tắc trong BR-62 |
| Tính năng tải dữ liệu làm rò rỉ dữ liệu của người khác | Bước 1 | AC-2, AC-3. Bài kiểm thử IDOR trong `apps/api/src/modules/idor.e2e.test.ts` |
| Một lịch đặt sân được tạo cho tài khoản đang trong quá trình bị xóa | Bước 1 | AC-20, BR-63, thứ tự khóa |
| Tài khoản đã xóa có thể đăng nhập lại | Bước 1 | AC-18 |
| Một khung nhìn gặp lỗi với giá trị `phone` đã mở rộng độ dài | Bước 1 | AC-19. Các khung nhìn trả về `null` đối với tài khoản đã xóa |
| Văn bản pháp lý hứa hẹn nhiều hơn những gì ứng dụng thực hiện | Bước 2 | AC-29 |

## Giả định

| Giả định | Lý do |
|---|---|
| Việc xóa có hiệu lực ngay lập tức, kèm văn bản xác nhận được nhập và mật khẩu | Đáp ứng ngay thời hạn 20 ngày. Bước xác nhận thay cho thời gian hoàn tác. Mật khẩu chứng minh người đứng trước màn hình là chủ tài khoản |
| Tài khoản chỉ dùng Google xác nhận bằng văn bản | Các tài khoản này không có mật khẩu. Phiên đăng nhập hiện tại vốn là đăng nhập Google. Hỏi lại Google sẽ làm phát sinh thêm luồng chuyển hướng |
| Cột số điện thoại đã xóa lưu `id` tài khoản, không lưu "Người dùng đã xóa" | Cột này là duy nhất, nên một giá trị văn bản cố định không thể dùng cho nhiều tài khoản đã xóa. Chuyển cột thành nullable sẽ làm thay đổi mọi kiểu dữ liệu đọc `User.phone`. Màn hình vẫn hiển thị "Người dùng đã xóa" |
| Các đánh giá nhận được và đã gửi được giữ lại | Tài liệu tiếp nhận V1 giữ lại trận đấu để phục vụ thống kê. Sau khi xóa, các dòng này không còn liên kết tới cá nhân nào |
| `consentAt` và `consentVersion` được giữ lại | Nghị định 356/2025 Điều 6 Khoản 2 đặt nghĩa vụ chứng minh lên bên kiểm soát dữ liệu. Hai giá trị này không chứa dữ liệu cá nhân |
| Người dùng tự hủy hoặc rời các cam kết đang mở trước | Hủy thay cho họ có thể gây thiệt hại cho chủ sân và những người chơi khác (Luật 91/2025 Điều 4 Khoản 3 c). Một lịch đặt sân nằm trong giới hạn 6 giờ (UC-6) sẽ chặn việc xóa cho đến khi kết thúc; thời gian này tối đa là một ngày |
| Tệp tải xuống có định dạng JSON | Là định dạng máy đọc được mà người dùng cũng có thể mở xem. Nghị định 356/2025 không quy định định dạng cụ thể |
| Việc thay đổi văn bản pháp lý làm tăng `LEGAL_DOCS_VERSION` | Giả định của F-044: bất kỳ thay đổi nào đối với văn bản đều yêu cầu mọi người dùng đồng ý lại |

## Quyết định

Agent đã tự quyết định cả hai câu hỏi theo mục "Autonomy" của `AGENTS.md`: chọn phương án an toàn hơn. Không câu hỏi nào chặn bước thực hiện. Chủ sở hữu có thể thay đổi một trong hai quyết định sau này trong một brief mới.

| Câu hỏi | Quyết định | Lý do |
|---|---|---|
| Chủ sân và nhân viên: tự xóa và tải dữ liệu, hay chỉ qua đầu mối liên hệ? | Đầu mối liên hệ. Chủ nền tảng xử lý yêu cầu thủ công trong vòng 20 ngày (Nghị định 356/2025 Điều 5 Khoản 4). `HUMAN_DECISIONS.md` dòng 6 đã có sẵn mặc định này, nên không thêm dòng mới | Chủ sân quản lý địa điểm, sân, nhân viên và lịch đặt sân của người khác, đồng thời có hợp đồng với nền tảng (Nghị định 248/2026 Điều 18). Việc tự xóa có thể làm hỏng lịch đặt sân của người chơi |
| Việc xóa có nên hủy các lịch đặt sân trong tương lai và rời khỏi các trận đấu của người dùng thay vì chặn không? | Chặn bằng mã 409 (AC-13) | Việc chặn không làm thay đổi dữ liệu của người khác. Hủy thay cho người dùng có thể gây thiệt hại cho chủ sân và những người chơi khác (Luật 91/2025 Điều 4 Khoản 3 c). Người dùng có thể hủy hoặc rời bằng các chức năng hiện có |

## Hoàn tất khi

- Mọi AC đều có bài kiểm thử đạt yêu cầu với nhãn của AC đó trong tên bài kiểm thử.
- `pnpm check` đạt trên pull request cuối cùng của mỗi bước.
- Các lượt đánh giá trong mục "Đánh giá" đã hoàn tất.
- Tài liệu kiểm tra `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` hiển thị C8 là "Partial" (còn chủ sân và nhân viên) và C17 là "Pass".
