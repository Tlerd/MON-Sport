---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/briefs/2026/12/2026-12-08-F-045-tu-xoa-tai-khoan-va-tai-du-lieu.md sha256:2def7b630df0. Edit the English file, then run pnpm docs:vi. -->

# F-045: Người dùng tự xóa tài khoản và tải dữ liệu của mình

Trạng thái: sẵn sàng xây dựng
Nguồn: `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, tiêu chí C8, C17 và V2, và mục "What Agents Can Do in Code", dòng 3. Quy tắc xóa: tài liệu tiếp nhận V1, mục "Data", BR-26 và BR-38.

## Mục tiêu

Người chơi (vai trò `USER`) có thể tải bản sao dữ liệu cá nhân của mình và tự xóa tài khoản trên web, không cần gửi yêu cầu cho đơn vị vận hành. Việc xóa có hiệu lực ngay lập tức. Hệ thống thay thế tên và số điện thoại bằng "Người dùng đã xóa", xóa liên kết Google, email, thiết bị, thông báo, token và phiên đăng nhập. Lịch đặt sân, trận và đánh giá được giữ lại phục vụ thống kê và nghĩa vụ lưu trữ theo quy định pháp luật. Chính sách bảo mật, Quy chế hoạt động và `PRIVACY_NOTICE` mô tả các chức năng mới và ngừng nêu rằng ứng dụng không có tính năng xóa.

## Không thuộc phạm vi

| Không thuộc phạm vi | Lý do loại trừ | Khi nào quay lại |
|---|---|---|
| Xóa và tải dữ liệu trên ứng dụng (`apps/mobile`) | Xây dựng bản web trước (`docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`) | Bước 3 của brief này |
| Tự xóa tài khoản cho chủ sân và nhân viên | Chủ sân quản lý cụm sân, sân, nhân viên và lịch đặt sân của người khác. Chủ sân ký hợp đồng với nền tảng (Nghị định 248/2026 Điều 18). Nhân viên thuộc về chủ sân, và chủ sân đã có quyền khóa họ (brief F-031) | "Quyết định", dòng 1 |
| Tải dữ liệu cho chủ sân và nhân viên | Dữ liệu của họ chủ yếu là dữ liệu kinh doanh của cụm sân. Làm một luồng cho người chơi trước | "Quyết định", dòng 1 |
| Tự chỉnh sửa tên và số điện thoại (Luật 91/2025 Điều 13) | Số điện thoại là thông tin đăng nhập và đích nhận OTP. Việc thay đổi cần OTP (brief F-048) | Brief sau F-048 |
| Nút "rút lại sự đồng ý" và "hạn chế xử lý" riêng biệt (Luật 91/2025 Điều 10) | Nếu không có sự đồng ý thì ứng dụng không thể vận hành tài khoản, nên rút lại sự đồng ý tương đương với xóa tài khoản ở đây. Việc hạn chế xử lý cần một trạng thái tài khoản mới | Brief sau. Từ nay đến lúc đó, đầu mối liên hệ sẽ xử lý |
| Xóa dữ liệu khách hàng do chủ sân nhập khi đặt sân qua điện thoại (`Booking.customerName`, `customerPhone`) | Khách hàng không có tài khoản, nên ứng dụng không thể xác minh người yêu cầu | Brief F-046 (kênh khiếu nại) |
| Khoảng thời gian chờ hoặc "hoàn tác" trước khi xóa | Nghị định 356/2025 Điều 5 Khoản 4 cho phép tối đa 20 ngày, nhưng khoảng thời gian hoàn tác làm phát sinh tác vụ định kỳ và trạng thái tài khoản mới. Bước xác nhận bên dưới giúp ngăn thao tác nhầm | Khi người dùng yêu cầu |
| Xóa sạch bản sao lưu Cloud SQL | Bản sao lưu tự hết hạn sau 7 ngày (`docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`). Chính sách bảo mật nêu rõ điều này | Không làm trong mã nguồn |
| Nhật ký đăng nhập và nội dung | Chưa có các nhật ký này (brief F-047) | F-047 quy định cách xử lý nhật ký khi xóa |
| Công cụ MCP để xóa hoặc tải dữ liệu | Việc xóa bắt buộc có bước con người xác nhận trên màn hình | Không bao giờ |

## Nghiên cứu

Agent đã đọc các văn bản này vào ngày 08/12/2026. Kiểm tra lại sau ngày 08/03/2027. Các URL nằm trong `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, nguồn [3], [4], [5] và [9].

| Yêu cầu | Cơ sở pháp lý |
|---|---|
| Chủ thể dữ liệu có quyền yêu cầu cung cấp, xóa, hạn chế xử lý dữ liệu của mình và rút lại sự đồng ý | Luật 91/2025 Điều 4 Khoản 1 điểm b, d |
| Đơn vị vận hành phải tạo điều kiện thuận lợi cho việc thực hiện quyền và không được gây cản trở | Luật 91/2025 Điều 4 Khoản 4 |
| Chủ thể dữ liệu không được cản trở nghĩa vụ pháp lý của bên kiểm soát dữ liệu hoặc xâm phạm quyền của người khác khi thực hiện quyền của mình | Luật 91/2025 Điều 4 Khoản 3 điểm b, c |
| Việc xóa diễn ra theo yêu cầu của chủ thể dữ liệu, khi họ chấp nhận các rủi ro và thiệt hại có thể xảy ra | Luật 91/2025 Điều 14 Khoản 1 điểm a |
| Bên kiểm soát dữ liệu từ chối xóa trong các trường hợp tại Điều 19 (ví dụ: nghĩa vụ theo luật khác). Khi không thể xóa vì lý do chính đáng, bên kiểm soát dữ liệu thông báo cho chủ thể dữ liệu | Luật 91/2025 Điều 14 Khoản 2, Khoản 5 |
| Việc xóa sử dụng các biện pháp an toàn và ngăn chặn khôi phục trái phép | Luật 91/2025 Điều 14 Khoản 3, Khoản 4 |
| Bên kiểm soát dữ liệu cung cấp dữ liệu cho chủ thể dữ liệu theo yêu cầu, trừ trường hợp gây ảnh hưởng đến tính mạng, sức khỏe hoặc tài sản của người khác | Luật 91/2025 Điều 15 Khoản 2 điểm a |
| Việc rút lại sự đồng ý không làm mất hiệu lực của hoạt động xử lý đã thực hiện trước thời điểm rút lại | Luật 91/2025 Điều 10 Khoản 4 |
| Bên kiểm soát dữ liệu công bố quy trình và biểu mẫu rõ ràng cho từng quyền | Nghị định 356/2025 Điều 5 Khoản 1 |
| Cung cấp dữ liệu: phản hồi trong 2 ngày làm việc, hoàn thành trong 10 ngày | Nghị định 356/2025 Điều 5 Khoản 3 |
| Xóa dữ liệu: phản hồi trong 2 ngày làm việc, hoàn thành trong 20 ngày, hoặc 30 ngày nếu qua bên xử lý dữ liệu hoặc bên thứ ba | Nghị định 356/2025 Điều 5 Khoản 4 |
| Bên kiểm soát dữ liệu lưu giữ bằng chứng đồng ý và chịu trách nhiệm chứng minh khi có tranh chấp | Nghị định 356/2025 Điều 6 Khoản 2 |
| Nền tảng cho phép người bán tải dữ liệu hợp đồng trong 3 năm | Nghị định 248/2026 Điều 18 (kiểm tra, tiêu chí V1) |
| Nhật ký hệ thống về tài khoản, đăng nhập, đăng xuất và IP được lưu ít nhất 12 tháng | Nghị định 333/2026 Điều 16 (kiểm tra, tiêu chí V10; chỉ tóm tắt) |

Kết quả cho brief này:

- Tự xóa và tự tải dữ liệu hoàn thành ngay lập tức, nên đáp ứng thời hạn 10 ngày và 20 ngày.
- Các bản ghi được giữ lại (lịch đặt sân, trận, đánh giá) không còn chứa tên, số điện thoại hay email. Chúng chỉ giữ `id` tài khoản, vốn không còn liên kết tới cá nhân nào. Lịch đặt sân được giữ lại để chủ sân lưu giữ dữ liệu hợp đồng của họ (Nghị định 248/2026 Điều 18).
- Việc xóa phải chờ khi người dùng còn lịch đặt sân hoặc trận trong tương lai. Lịch đặt sân là giao dịch với chủ sân, nên việc hủy thay cho người dùng sẽ gây thiệt hại cho chủ sân và những người chơi khác (Luật 91/2025 Điều 4 Khoản 3 điểm c). Người dùng hủy hoặc rời bằng các chức năng hiện có, sau đó mới xóa.

## Thuật ngữ

| Thuật ngữ | Ý nghĩa |
|---|---|
| Tài khoản đã xóa | Một bản ghi `User` có `deletedAt` khác null. Tên là "Người dùng đã xóa". Cột `phone` lưu chính `id` của bản ghi đó (xem mục "Dữ liệu") |
| Cam kết đang mở | Một lịch đặt sân có nguồn `APP` do người dùng tạo, `endAt` sau thời điểm hiện tại và trạng thái `CONFIRMED`, hoặc trạng thái `PENDING` với `confirmDeadline` bằng null hoặc chưa quá hạn (BR-8). Hoặc một bản ghi `MatchPlayer` của người dùng trong trận có trạng thái `OPEN` hoặc `FULL` mà lịch đặt sân của trận là cam kết đang mở theo cùng điều kiện: trạng thái `ACTIVE` khi `endAt` của lịch đặt sân sau thời điểm hiện tại, hoặc trạng thái `PENDING` khi `startAt` của lịch đặt sân sau thời điểm hiện tại (BR-52). Trận do người dùng làm chủ trận đã được bao gồm trong lịch đặt sân của trận đó. Trận đã hủy hoặc yêu cầu đã hết hạn không bao giờ chặn việc xóa |
| Bản sao dữ liệu | Tệp JSON `AccountExport` mà thao tác tải dữ liệu trả về |

## Tiêu chí nghiệm thu

### API: tải dữ liệu (bước 1)

| Nhãn | Điều kiện ban đầu | Khi | Kết quả mong đợi |
|---|---|---|---|
| AC-1 | `USER` đã đăng nhập | `GET /api/account/export` | 200, `Content-Type: application/json`, `Content-Disposition: attachment; filename="monsport-du-lieu-<YYYY-MM-DD>.json"`. Nội dung phản hồi phân tích hợp lệ theo `AccountExport` |
| AC-2 | `USER` có lịch đặt sân, trận đã tạo, trận đã tham gia, đánh giá đã nhận, đánh giá đã gửi, thông báo, thiết bị nhận thông báo đẩy, access token và kết nối OAuth | `GET /api/account/export` | Mỗi mục trong `AccountExport` chứa chính xác các bản ghi của người dùng này. Không có bản ghi của người dùng khác |
| AC-3 | Giống AC-2 | `GET /api/account/export` | Nội dung phản hồi không có `passwordHash`, không có mã băm token, không có `p256dh`, không có khóa `auth`, không có đường dẫn push endpoint đầy đủ (chỉ có origin) và không có id người đánh giá trong `ratingsReceived`. Không có lịch đặt sân nào có nguồn `PHONE` |
| AC-4 | Chưa đăng nhập | `GET /api/account/export` | 401 |
| AC-5 | `OWNER`, `STAFF` hoặc `ADMIN` | `GET /api/account/export` | 403 |
| AC-6 | `USER` đã tải dữ liệu 5 lần trong giờ vừa qua | Lần gọi `GET /api/account/export` thứ 6 | 429 với `Messages.tooManyAttempts` và `Retry-After` (bộ đếm `account-export`, BR-61) |

### API: xóa tài khoản (bước 1)

| Nhãn | Điều kiện ban đầu | Khi | Kết quả mong đợi |
|---|---|---|---|
| AC-7 | `USER` có mật khẩu, không có cam kết đang mở | `POST /api/account/delete` với `{ confirm: "XÓA TÀI KHOẢN", password: <correct> }` | 204. Cookie phiên bị xóa. Trong DB: `deletedAt` = thời điểm hiện tại, `name` = "Người dùng đã xóa", `phone` = `id` của người dùng, `passwordHash`, `googleSub`, `email`, `phoneVerifiedAt`, `skillLevel` = null, `sessionsValidFrom` = thời điểm hiện tại |
| AC-8 | Giống AC-7 | Cùng lời gọi đó | Trong cùng một giao dịch: các bản ghi `PhoneOtp` của khóa số điện thoại cũ, các bản ghi `Notification` và `PushSubscription` của người dùng bị xóa. Các bản ghi `AccessToken` và `OAuthConnection` của người dùng được gán `revokedAt` = thời điểm hiện tại nếu đang là null (BR-62). Các bản ghi `OAuthRequest` không bị đụng tới trong giao dịch này: chúng hết hạn sau 10 phút (mã hết hạn sau 1 phút) và bị xóa sạch sau khi hết hạn 1 ngày, đồng thời bước đổi mã đã từ chối người dùng bị xóa |
| AC-9 | Giống AC-7 | Cùng lời gọi đó | Các bản ghi `Booking`, `Match`, `MatchPlayer` và `PlayerRating` của người dùng giữ nguyên. `id`, `role`, `lockedAt`, `staffVenueId`, `consentAt`, `consentVersion` và `createdAt` giữ nguyên |
| AC-10 | `USER` đăng ký bằng Google, không có mật khẩu | `POST /api/account/delete` với `{ confirm: "XÓA TÀI KHOẢN" }` | Giống AC-7 và AC-8. Không yêu cầu mật khẩu |
| AC-11 | `USER` có mật khẩu | Body sai hoặc thiếu `password` | 403 "Mật khẩu không đúng". DB giữ nguyên. Lời gọi được tính vào bộ đếm `account-delete` (BR-61) |
| AC-12 | Bất kỳ `USER` nào | `confirm` không khớp chính xác với "XÓA TÀI KHOẢN" | 400 `Messages.invalid`. DB giữ nguyên |
| AC-13 | `USER` có cam kết đang mở | Lời gọi xóa hợp lệ | 409 với thông báo "Bạn còn lịch đặt sân hoặc trận chưa diễn ra. Hãy hủy hoặc rời trước khi xóa tài khoản" và `blockers`: danh sách `{ kind: "BOOKING" \| "MATCH", id, startAt }`. DB giữ nguyên |
| AC-14 | `USER` có các cam kết đang mở đều đã kết thúc (`endAt` trước thời điểm hiện tại) | Lời gọi xóa hợp lệ | 204 như trong AC-7 |
| AC-15 | `OWNER`, `STAFF` hoặc `ADMIN` | `POST /api/account/delete` | 403. DB giữ nguyên |
| AC-16 | Chưa đăng nhập | `POST /api/account/delete` | 401 |
| AC-17 | 5 lần gọi xóa thất bại của người dùng trong 15 phút | Lần gọi thứ 6 | 429 với `Messages.tooManyAttempts` và `Retry-After` (BR-61) |
| AC-18 | Tài khoản đã xóa | Đăng nhập bằng số điện thoại và mật khẩu cũ, đăng nhập Google bằng tài khoản Google cũ, cookie phiên cũ, access token cũ, OAuth token cũ | Mọi trường hợp đều thất bại giống như đối với tài khoản không tồn tại. Số điện thoại cũ và tài khoản Google cũ có thể đăng ký tài khoản mới |
| AC-19 | Tài khoản đã xóa từng là người chơi trong một trận cũ hoặc là người tạo một lịch đặt sân cũ | Chủ trận mở trận. Chủ sân hoặc nhân viên mở danh sách đặt sân, lịch sân hoặc trang tài chính | Tên hiển thị "Người dùng đã xóa". Số điện thoại là `null`, kể cả trong `MatchDetailView` đối với chủ trận. Không có màn hình nào trả về giá trị số điện thoại đang lưu của tài khoản đã xóa. Trang tài chính vẫn đếm các lịch đặt sân của tài khoản đã xóa trong `totalCustomers` và `returningCustomers` |
| AC-20 | Người dùng gửi yêu cầu đặt sân, mở trận hoặc tham gia trận song song với thao tác xóa | Cả hai lời gọi cùng chạy | Hoặc thao tác xóa trả về 409 (bản ghi mới là cam kết đang mở), hoặc lời gọi kia trả về 401. Không tồn tại cam kết đang mở nào thuộc về tài khoản đã xóa (BR-63) |

### Web (bước 2)

| Nhãn | Điều kiện ban đầu | Khi | Kết quả mong đợi |
|---|---|---|---|
| AC-21 | `USER` ở trang `/ho-so` | Trang tải xong | Mục "Dữ liệu của bạn" có nút "Tải dữ liệu" và nút "Xóa tài khoản" |
| AC-22 | AC-21 | Nhấn "Tải dữ liệu" | Trình duyệt lưu tệp từ AC-1. Lỗi API hiển thị bằng `errorMessage` |
| AC-23 | AC-21 | Nhấn "Xóa tài khoản" | Hộp thoại nêu rõ dữ liệu nào bị xóa, dữ liệu nào được giữ lại, việc xóa không thể hoàn tác và dẫn liên kết tới "Chính sách bảo mật". Hộp thoại gợi ý "Tải dữ liệu" trước. Hộp thoại có ô nhập chữ "XÓA TÀI KHOẢN", ô nhập mật khẩu chỉ hiện khi tài khoản có mật khẩu, nút "Xóa vĩnh viễn" đang bị vô hiệu hóa và nút "Hủy" |
| AC-24 | Hộp thoại từ AC-23 | Chuỗi nhập vào không khớp chính xác với "XÓA TÀI KHOẢN" | Nút "Xóa vĩnh viễn" vẫn bị vô hiệu hóa. Không gọi API |
| AC-25 | Hộp thoại từ AC-23 | Dữ liệu nhập hợp lệ, API trả về 204 | Web xóa trạng thái phiên và mở `/` kèm thông báo "Tài khoản của bạn đã được xóa" |
| AC-26 | Hộp thoại từ AC-23 | API trả về 409 | Hộp thoại liệt kê từng yếu tố chặn kèm ngày và liên kết tới `/lich-cua-toi`. Hộp thoại không đóng |
| AC-27 | Hộp thoại từ AC-23 | Ở chiều rộng 390px | Không có thanh cuộn ngang. Các nút cao tối thiểu 44px. Tiêu điểm bàn phím giữ trong hộp thoại và phím Esc đóng hộp thoại |
| AC-28 | `SessionUser` từ `/api/auth/me` | Trang `/ho-so` | Ô mật khẩu chỉ hiển thị khi `SessionUser.hasPassword` là true |

### Văn bản pháp lý (bước 2)

| Nhãn | Điều kiện ban đầu | Khi | Kết quả mong đợi |
|---|---|---|---|
| AC-29 | `PRIVACY_NOTICE`, các mục `thoi-gian-luu`, `xem-sua`, `xoa-han-che` của "Chính sách bảo mật" và mục về xóa tài khoản của "Quy chế hoạt động" | Kiểm thử đọc văn bản | Không có câu nào nói ứng dụng không có chức năng tự xóa hoặc không có tải dữ liệu. Văn bản nêu tên trang `/ho-so`, mục "Dữ liệu của bạn", dữ liệu được giữ lại khi xóa và thời hạn sao lưu 7 ngày. Chủ sân và nhân viên vẫn sử dụng đầu mối liên hệ |
| AC-30 | Văn bản pháp lý đã thay đổi | Kiểm thử đọc `LEGAL_DOCS_VERSION` và `LEGAL_DOCS_EFFECTIVE` | Cả hai đều bằng ngày thực hiện bước 2. Người dùng nhìn thấy lại màn hình đồng ý của F-044 |

## Giao ước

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

API (module mới `apps/api/src/modules/account/`):

- `GET /api/account/export`, phiên đăng nhập, vai trò `USER`. Trả về `AccountExport` dưới dạng tệp đính kèm.
- `POST /api/account/delete`, phiên đăng nhập, vai trò `USER`, body `DeleteAccountRequest`. Trả về 204, 400, 403, 409 `{ message, blockers: DeleteAccountBlocker[] }` hoặc 429.

NestJS API (`apps/api`) chứa tính năng này. Bước 6 chuyển đổi sang Rust (pull request #365) chuyển các route xác thực lõi, bao gồm `/api/auth/me`, sang `apps/api-rs` với sự tương đương giao ước. Nếu bước đó đã có trên `main` khi bước 1 bắt đầu, bước 1 cũng thêm `hasPassword` vào phản hồi `me` của Rust và giữ các bước kiểm tra `deletedAt` của AC-18 trong các route xác thực Rust, để các bài kiểm thử tương đương vẫn xanh. Các route tài khoản vẫn nằm ở NestJS.

## Dữ liệu

- `User.phone` đổi từ `VarChar(10)` sang `VarChar(36)`, để tài khoản đã xóa có thể lưu chính `id` của nó. Giá trị vẫn là duy nhất và không khớp biểu thức chính quy `Phone`, nên không có lượt đăng nhập hay tìm kiếm nào khớp với nó. Migration chỉ nới rộng cột. Không chèn bù dữ liệu.
- Không có bảng mới. Không có cột mới.
- Cập nhật `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`: `User.phone` (độ dài, giá trị đối với tài khoản đã xóa), `User.deletedAt` (BR-26, BR-62).
- Thêm vào `docs/en/requirements/2026/10/2026-10-16-business-rules.md`:
  - BR-61: Người dùng được tải dữ liệu của mình tối đa 5 lần mỗi giờ (bộ đếm `account-export`). Lời gọi xóa cho phép tối đa 5 lần thất bại trong 15 phút cho mỗi người dùng (bộ đếm `account-delete`).
  - BR-62: Việc xóa (BR-26, BR-38) cũng đặt `passwordHash` và `skillLevel` thành null, gán `phone` bằng `id` tài khoản, xóa các bản ghi `Notification` và `PushSubscription` của người dùng, thu hồi các access token và kết nối OAuth của người dùng, và chấm dứt mọi phiên đăng nhập. `consentAt` và `consentVersion` được giữ lại làm bằng chứng đồng ý (Nghị định 356/2025 Điều 6 Khoản 2). Các bản ghi `OAuthRequest` hết hạn sau 10 phút và bị xóa sạch sau đó 1 ngày. Việc xóa không thay đổi chúng. Mọi trường khác của `User` giữ nguyên (AC-9).
  - BR-63: Người dùng có cam kết đang mở không thể xóa tài khoản. Giao dịch xóa khóa bản ghi `User` theo chế độ `FOR UPDATE` trước khi kiểm tra. Các giao dịch yêu cầu đặt sân, mở trận và tham gia trận khóa cùng bản ghi `User` đó theo chế độ `FOR SHARE` và kiểm tra `deletedAt`. Thứ tự khóa: `Venue` (`FOR SHARE`, ở nơi luồng có khóa), sau đó `User`, sau đó `Court`, sau đó `Booking` hoặc `Match`. Giao dịch xóa chỉ khóa bản ghi `User`, sau đó xóa các bản ghi `PhoneOtp`, `Notification` và `PushSubscription`. Nó không bao giờ khóa `Venue`, `Court`, `Booking` hoặc `Match`, và không bao giờ gọi `expireBookings`. Nó chạy qua `retryOnDeadlock`. `GoogleAuthService.verify` và `GoogleAuthService.callbackLink` khóa hoặc cập nhật bản ghi `User` trước khi chạm tới `PhoneOtp`, và chỉ ghi khi `deletedAt` là null. `SubscriptionsService.save` kiểm tra `deletedAt` sau khi khóa `User`.
- Sửa BR-26: tên được thay thế bằng "Người dùng đã xóa"; số điện thoại được thay thế bằng `id` tài khoản và không bao giờ hiển thị.

## Các bước

| Bước | Nhánh | Đường dẫn | Tiêu chí |
|---|---|---|---|
| 1 | `feat/f045-1-account-api` | `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/<new>_f045_phone_length/`, `apps/api/src/generated/prisma/**`, `apps/api/src/modules/account/` (mới), `apps/api/src/app.module.ts`, `apps/api/src/modules/auth/` (bộ đếm giới hạn tần suất, `hasPassword`, `SessionUser` và `GoogleAuthService` cho BR-63), `apps/api/src/modules/bookings/` và `apps/api/src/modules/matches/` (chỉ kiểm tra `FOR SHARE` của BR-63 và số điện thoại `null` của AC-19), `apps/api/src/modules/finance/` (chỉ AC-19: nhóm khách hàng theo `createdById` cho lịch đặt sân `APP`), `apps/api/src/modules/push/` (chỉ kiểm tra `deletedAt` của BR-63), `apps/api/src/modules/idor.e2e.test.ts`, `apps/api-rs/src/modules/auth/` và `harness/contract-parity/` (chỉ khi bước 6 Rust đã gộp: `hasPassword` và AC-18), `packages/shared/src/account-data.ts`, `packages/shared/src/booking.ts` (`SessionUser`), `packages/shared/src/match.ts` và `packages/shared/src/match.test.ts` (hàm refine của `MatchDetailView` cho phép số điện thoại `null` đối với người chơi đã xóa khi người xem là chủ trận), `packages/shared/src/index.ts`, các bài kiểm thử bên cạnh chúng, các bài kiểm thử và fixture tạo `SessionUser` trong `apps/web/src/` và `apps/mobile/src/` (chỉ thêm trường), `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, `PROGRESS.md`, `@map.md` | AC-1 đến AC-20 |
| 2 | `feat/f045-2-web-account-data` | `apps/web/src/features/account/` (mới), `apps/web/src/app/pages.tsx` (chỉ `ProfilePage`: hiển thị mục dữ liệu tài khoản, truyền `hasPassword`, xóa phiên và mở `/`), `packages/client/src/` (`blockers` của lỗi 409 trên `ApiError`, và hàm tải tệp đọc `Content-Disposition`; các bài kiểm thử bên cạnh), `apps/web/src/app/styles.css`, `packages/shared/src/legal/`, `packages/shared/src/account.ts` (`PRIVACY_NOTICE`), `packages/shared/src/legal.test.ts`, `packages/shared/src/account.test.ts`, các bài kiểm thử bên cạnh chúng, `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` (C8, C17), `PROGRESS.md`, `@map.md` | AC-21 đến AC-30 |
| 3 | `feat/f045-3-mobile-account-data`. Bắt đầu khi bước 2 chạy ổn định trên live | `apps/mobile/src/features/auth/ToiScreen.tsx`, `apps/mobile/src/features/account/` (mới), `packages/shared/src/legal/`, `packages/shared/src/legal.test.ts`, `packages/shared/src/account.ts` và `packages/shared/src/account.test.ts` (chỉ phần văn bản nêu nơi chức năng chạy; thay đổi văn bản sẽ tăng `LEGAL_DOCS_VERSION` và `LEGAL_DOCS_EFFECTIVE` như trong AC-30), các bài kiểm thử bên cạnh chúng, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-21 đến AC-27 trên ứng dụng (tab "Tôi") |

Mỗi bước là một pull request tự vượt qua `pnpm check`. Văn bản pháp lý thay đổi ở bước 2, cùng với màn hình web, để không có văn bản nào hứa hẹn một chức năng chưa có trên live.

## Phạm vi chỉnh sửa

- Được phép sửa: các đường dẫn trong mục "Các bước", đúng theo từng bước.
- Giữ nguyên nếu chưa có phê duyệt: `apps/api-rs/` (trừ các đường dẫn bước 1 ở trên), `apps/web/src/features/auth/` (trừ các bài kiểm thử tạo `SessionUser`), biểu mẫu đặt sân, `DESIGN.md`, `REVIEW.md`.

## Rà soát

Bước 1 thay đổi lược đồ cơ sở dữ liệu, dữ liệu cá nhân và xử lý đồng thời: dùng mô hình mạnh nhất, Neon Reviewer, `security-auditor` và kỹ năng `rule-review` (`AGENTS.md`, mục "Autonomy"). Bước 2 thay đổi văn bản pháp lý và một màn hình: Neon Reviewer, `rule-review` và `verify-flow` ở máy cục bộ.

| Rủi ro | Vị trí | Biện pháp kiểm soát |
|---|---|---|
| Việc xóa để sót dữ liệu cá nhân trong một bản ghi | Bước 1 | AC-7, AC-8. Một bài kiểm thử liệt kê mọi trường của `User` và mọi bảng có `userId`, và báo lỗi nếu có trường hoặc bảng mới chưa có quy tắc trong BR-62 |
| Tải dữ liệu làm lộ dữ liệu của người khác | Bước 1 | AC-2, AC-3. Kiểm thử IDOR trong `apps/api/src/modules/idor.e2e.test.ts` |
| Lịch đặt sân được tạo cho một tài khoản đang bị xóa | Bước 1 | AC-20, BR-63, thứ tự khóa |
| Tài khoản đã xóa có thể đăng nhập lại | Bước 1 | AC-18 |
| Một màn hình gặp lỗi với giá trị `phone` đã nới rộng | Bước 1 | AC-19. Các màn hình trả về `null` cho tài khoản đã xóa |
| Văn bản pháp lý hứa hẹn nhiều hơn những gì ứng dụng thực hiện | Bước 2 | AC-29 |

## Giả định

| Giả định | Lý do |
|---|---|
| Việc xóa có hiệu lực ngay lập tức, với chuỗi xác nhận gõ tay và mật khẩu | Đáp ứng ngay thời hạn 20 ngày. Bước xác nhận thay thế cho khoảng thời gian hoàn tác. Mật khẩu chứng minh người đứng trước màn hình là chủ tài khoản |
| Tài khoản chỉ dùng Google xác nhận bằng chuỗi chữ | Các tài khoản này không có mật khẩu. Phiên hiện tại vốn là phiên đăng nhập Google. Hỏi lại Google sẽ phát sinh thêm luồng chuyển hướng |
| Cột `phone` đã xóa lưu `id` tài khoản, không lưu "Người dùng đã xóa" | Cột này là duy nhất, nên một giá trị chữ không thể dùng cho nhiều tài khoản đã xóa. Đổi thành nullable sẽ làm thay đổi mọi kiểu dữ liệu đọc `User.phone`. Trên màn hình vẫn hiển thị "Người dùng đã xóa" |
| Đánh giá đã nhận và đã gửi được giữ lại | Tài liệu tiếp nhận V1 giữ lại trận để thống kê. Sau khi xóa, các bản ghi không còn liên kết tới cá nhân nào |
| `consentAt` và `consentVersion` được giữ lại | Nghị định 356/2025 Điều 6 Khoản 2 đặt nghĩa vụ chứng minh lên bên kiểm soát dữ liệu. Các giá trị này không chứa dữ liệu cá nhân |
| Người dùng tự hủy hoặc rời các cam kết đang mở trước | Hủy thay cho người dùng có thể gây thiệt hại cho chủ sân và những người chơi khác (Luật 91/2025 Điều 4 Khoản 3 điểm c). Một lịch đặt sân nằm trong giới hạn 6 giờ (UC-6) sẽ chặn việc xóa cho đến khi kết thúc; thời gian này tối đa là một ngày |
| Tệp tải về là tệp JSON | Định dạng máy đọc được mà người dùng cũng có thể mở xem. Nghị định 356/2025 không quy định định dạng cụ thể |
| Thay đổi văn bản pháp lý sẽ tăng `LEGAL_DOCS_VERSION` | Giả định của F-044: bất kỳ thay đổi tài liệu nào đều khiến mọi người dùng phải đồng ý lại |

## Quyết định

Agent đã tự quyết định cả hai câu hỏi theo mục "Autonomy" của `AGENTS.md`: chọn phương án an toàn hơn. Không câu hỏi nào chặn bước thực hiện. Chủ sở hữu có thể thay đổi một trong hai quyết định sau trong một brief mới.

| Câu hỏi | Quyết định | Lý do |
|---|---|---|
| Chủ sân và nhân viên: tự xóa và tự tải dữ liệu, hay chỉ qua đầu mối liên hệ? | Đầu mối liên hệ. Chủ nền tảng xử lý yêu cầu thủ công trong vòng 20 ngày (Nghị định 356/2025 Điều 5 Khoản 4). `HUMAN_DECISIONS.md` dòng 6 đã lưu mặc định này, nên không thêm dòng mới | Chủ sân quản lý cụm sân, sân, nhân viên và lịch đặt sân của người khác, và có hợp đồng với nền tảng (Nghị định 248/2026 Điều 18). Việc tự xóa có thể làm hỏng lịch đặt sân của người chơi |
| Việc xóa có nên tự hủy lịch đặt sân tương lai và rời các trận của người dùng thay vì chặn không? | Chặn bằng mã 409 (AC-13) | Việc chặn không làm thay đổi dữ liệu của người khác. Hủy thay cho người dùng có thể gây thiệt hại cho chủ sân và những người chơi khác (Luật 91/2025 Điều 4 Khoản 3 điểm c). Người dùng có thể hủy hoặc rời bằng các chức năng hiện có |

## Hoàn thành khi

- Mọi AC đều có bài kiểm thử đạt yêu cầu với nhãn của AC trong tên bài kiểm thử.
- `pnpm check` đạt trên pull request cuối cùng của mỗi bước.
- Các lượt rà soát trong mục "Rà soát" đã hoàn tất.
- Bản kiểm tra `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` ghi nhận C8 ở trạng thái "Partial" (còn chủ sân và nhân viên) và C17 ở trạng thái "Pass".
