---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/briefs/2026/12/2026-12-08-F-045-tu-xoa-tai-khoan-va-tai-du-lieu.md sha256:0867c561eaa6. Edit the English file, then run pnpm docs:vi. -->

# F-045: Người dùng tự xóa tài khoản và tải dữ liệu

Trạng thái: sẵn sàng triển khai
Nguồn: `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, tiêu chí C8, C17 và V2, và mục "What Agents Can Do in Code", dòng 3. Quy tắc xóa: intake V1, mục "Data", BR-26 và BR-38.

## Mục tiêu

Người chơi (vai trò `USER`) có thể tải xuống bản sao dữ liệu cá nhân và tự xóa tài khoản trên web mà không cần gửi yêu cầu cho đơn vị vận hành. Việc xóa có hiệu lực ngay lập tức. Hệ thống thay thế tên và số điện thoại thành "Người dùng đã xóa", xóa liên kết Google, email, thiết bị, thông báo, token và phiên đăng nhập. Lịch đặt, trận và đánh giá được giữ lại phục vụ thống kê và nghĩa vụ lưu trữ theo quy định pháp luật. Chính sách bảo mật, Quy chế hoạt động và `PRIVACY_NOTICE` mô tả các chức năng mới này và bỏ câu nói rằng ứng dụng chưa có tính năng xóa.

## Ngoài phạm vi

| Nội dung ngoài phạm vi | Lý do loại trừ | Khi nào quay lại |
|---|---|---|
| Xóa và tải dữ liệu trên ứng dụng (`apps/mobile`) | Xây dựng trên web trước (`docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`) | Bước 3 của brief này |
| Tự xóa tài khoản cho chủ sân và nhân viên | Chủ sân quản lý các sân, sân con, nhân viên và lịch đặt của người khác. Chủ sân ký hợp đồng với nền tảng (Nghị định 248/2026 Điều 18). Nhân viên thuộc về chủ sân, và chủ sân đã có thể khóa tài khoản nhân viên (brief F-031) | "Quyết định", dòng 1 |
| Tải dữ liệu cho chủ sân và nhân viên | Dữ liệu của họ chủ yếu là dữ liệu kinh doanh của sân. Làm luồng cho người chơi trước | "Quyết định", dòng 1 |
| Tự sửa tên và số điện thoại (Luật 91/2025 Điều 13) | Số điện thoại là thông tin đăng nhập và nơi nhận OTP. Việc thay đổi cần OTP (brief F-048) | Brief sau F-048 |
| Nút "rút lại sự đồng ý" và "hạn chế xử lý" riêng biệt (Luật 91/2025 Điều 10) | Nếu không có sự đồng ý, ứng dụng không thể vận hành tài khoản, nên rút lại sự đồng ý tương đương với xóa tài khoản ở đây. Hạn chế xử lý cần một trạng thái tài khoản mới | Brief sau. Cho đến lúc đó, đầu mối liên hệ sẽ xử lý |
| Xóa dữ liệu khách hàng do chủ sân nhập cho lịch đặt qua điện thoại (`Booking.customerName`, `customerPhone`) | Khách hàng không có tài khoản, nên ứng dụng không thể chứng minh ai là người yêu cầu | Brief F-046 (kênh khiếu nại) |
| Thời gian trễ hoặc "hoàn tác" trước khi xóa | Nghị định 356/2025 Điều 5 Khoản 4 cho phép 20 ngày, nhưng thời gian hoàn tác cần thêm tác vụ định kỳ và trạng thái tài khoản mới. Bước xác nhận bên dưới giúp tránh thao tác nhầm | Khi người dùng yêu cầu |
| Xóa sạch bản sao lưu Cloud SQL | Bản sao lưu tự động hết hạn sau 7 ngày (`docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`). Chính sách bảo mật nêu rõ điều này | Không bao giờ làm trong code |
| Nhật ký đăng nhập và nội dung | Chưa có các nhật ký này (brief F-047) | F-047 quy định cách xóa xử lý các nhật ký của nó |
| Công cụ MCP để xóa hoặc tải dữ liệu | Việc xóa phải có bước xác nhận của con người trên màn hình | Không bao giờ |

## Nghiên cứu

Agent đã đọc các văn bản này vào ngày 08/12/2026. Kiểm tra lại sau ngày 08/03/2027. Các URL nằm trong `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, nguồn [3], [4], [5] và [9].

| Yêu cầu | Cơ sở pháp lý |
|---|---|
| Chủ thể dữ liệu có quyền yêu cầu cung cấp, xóa và hạn chế xử lý dữ liệu của mình, cũng như rút lại sự đồng ý | Luật 91/2025 Điều 4 Khoản 1 b, d |
| Đơn vị vận hành phải tạo điều kiện thuận lợi cho việc thực hiện quyền và không được gây cản trở | Luật 91/2025 Điều 4 Khoản 4 |
| Chủ thể dữ liệu không được cản trở nghĩa vụ pháp lý của bên kiểm soát dữ liệu hoặc xâm phạm quyền của người khác khi thực hiện quyền của mình | Luật 91/2025 Điều 4 Khoản 3 b, c |
| Việc xóa diễn ra theo yêu cầu của chủ thể dữ liệu khi họ chấp nhận các rủi ro và thiệt hại có thể xảy ra | Luật 91/2025 Điều 14 Khoản 1 a |
| Bên kiểm soát dữ liệu từ chối xóa trong các trường hợp tại Điều 19 (ví dụ: nghĩa vụ theo luật khác). Khi không thể xóa vì lý do chính đáng, phải thông báo cho chủ thể dữ liệu | Luật 91/2025 Điều 14 Khoản 2, Khoản 5 |
| Việc xóa sử dụng các biện pháp an toàn và ngăn chặn khôi phục trái phép | Luật 91/2025 Điều 14 Khoản 3, Khoản 4 |
| Bên kiểm soát dữ liệu cung cấp dữ liệu cho chủ thể dữ liệu khi có yêu cầu, trừ trường hợp ảnh hưởng đến tính mạng, sức khỏe hoặc tài sản của người khác | Luật 91/2025 Điều 15 Khoản 2 a |
| Việc rút lại sự đồng ý không làm mất hiệu lực của hoạt động xử lý đã thực hiện trước đó | Luật 91/2025 Điều 10 Khoản 4 |
| Bên kiểm soát dữ liệu công bố quy trình và biểu mẫu rõ ràng cho từng quyền | Nghị định 356/2025 Điều 5 Khoản 1 |
| Cung cấp dữ liệu: phản hồi trong 2 ngày làm việc, hoàn tất trong 10 ngày | Nghị định 356/2025 Điều 5 Khoản 3 |
| Xóa dữ liệu: phản hồi trong 2 ngày làm việc, hoàn tất trong 20 ngày, hoặc 30 ngày nếu thông qua bên xử lý dữ liệu hoặc bên thứ ba | Nghị định 356/2025 Điều 5 Khoản 4 |
| Bên kiểm soát dữ liệu lưu giữ bằng chứng đồng ý và chịu trách nhiệm chứng minh khi có tranh chấp | Nghị định 356/2025 Điều 6 Khoản 2 |
| Nền tảng cho phép người bán tải dữ liệu hợp đồng trong 3 năm | Nghị định 248/2026 Điều 18 (bản kiểm tra, tiêu chí V1) |
| Nhật ký hệ thống về tài khoản, đăng nhập, đăng xuất và IP được lưu ít nhất 12 tháng | Nghị định 333/2026 Điều 16 (bản kiểm tra, tiêu chí V10; chỉ tóm tắt) |

Kết quả cho brief này:

- Tự xóa và tự tải dữ liệu hoàn tất ngay lập tức, nên đáp ứng được giới hạn 10 ngày và 20 ngày.
- Các dòng dữ liệu được giữ lại (lịch đặt, trận, đánh giá) không còn chứa tên, số điện thoại hoặc email. Chúng chỉ giữ `id` tài khoản, vốn không còn liên kết với một cá nhân nào. Lịch đặt được giữ lại vì chủ sân cần lưu trữ dữ liệu hợp đồng của họ (Nghị định 248/2026 Điều 18).
- Việc xóa phải chờ khi người dùng còn lịch đặt trong tương lai hoặc trận trong tương lai. Lịch đặt là giao dịch với chủ sân, nên việc tự ý hủy thay cho người dùng sẽ gây thiệt hại cho chủ sân và những người chơi khác (Luật 91/2025 Điều 4 Khoản 3 c). Người dùng hủy lịch đặt hoặc rời trận bằng các chức năng hiện có, sau đó mới xóa tài khoản.

## Thuật ngữ

| Thuật ngữ | Ý nghĩa |
|---|---|
| Tài khoản đã xóa | Một dòng `User` có `deletedAt` khác null. Tên của nó là "Người dùng đã xóa". Cột phone của nó lưu chính `id` của nó (xem mục "Dữ liệu") |
| Cam kết đang mở | Một lịch đặt có nguồn `APP` do người dùng tạo, `endAt` sau thời điểm hiện tại, và trạng thái `CONFIRMED`, hoặc trạng thái `PENDING` với `confirmDeadline` bằng null hoặc chưa quá hạn (BR-8). Hoặc một dòng `MatchPlayer` của người dùng trong một trận có trạng thái `OPEN` hoặc `FULL` mà lịch đặt của trận đó là cam kết đang mở theo cùng điều kiện: trạng thái `ACTIVE` khi `endAt` của lịch đặt sau thời điểm hiện tại, hoặc trạng thái `PENDING` khi `startAt` của lịch đặt sau thời điểm hiện tại (BR-52). Trận do người dùng tạo đã được bao gồm trong lịch đặt của chính nó. Trận đã hủy hoặc yêu cầu đã hết hạn không bao giờ chặn việc xóa |
| Bản sao dữ liệu | Tệp JSON `AccountExport` mà tính năng tải dữ liệu trả về |

## Tiêu chí chấp nhận

### API: tải dữ liệu (bước 1)

| Nhãn | Điều kiện ban đầu (Given) | Hành động (When) | Kết quả mong đợi (Then) |
|---|---|---|---|
| AC-1 | `USER` đã đăng nhập | `GET /api/account/export` | 200, `Content-Type: application/json`, `Content-Disposition: attachment; filename="monsport-du-lieu-<YYYY-MM-DD>.json"`. Phần thân phân tích hợp lệ theo `AccountExport` |
| AC-2 | `USER` có lịch đặt, trận đã tạo, trận đã tham gia, đánh giá nhận được, đánh giá đã gửi, thông báo, thiết bị đẩy, token truy cập và kết nối OAuth | `GET /api/account/export` | Mỗi mục trong `AccountExport` chứa chính xác các dòng của người dùng này. Các dòng của người dùng khác không xuất hiện |
| AC-3 | Giống AC-2 | `GET /api/account/export` | Phần thân không có `passwordHash`, không có token hash, không có `p256dh`, không có khóa `auth`, không có endpoint đẩy đầy đủ (chỉ có origin), và không có id người đánh giá trong `ratingsReceived`. Không có lịch đặt nào có nguồn `PHONE` |
| AC-4 | Chưa đăng nhập | `GET /api/account/export` | 401 |
| AC-5 | `OWNER`, `STAFF`, hoặc `ADMIN` | `GET /api/account/export` | 403 |
| AC-6 | `USER` đã tải xuống 5 lần trong giờ qua | Lần gọi `GET /api/account/export` thứ sáu | 429 với `Messages.tooManyAttempts` và `Retry-After` (bộ đếm `account-export`, BR-61) |

### API: xóa tài khoản (bước 1)

| Nhãn | Điều kiện ban đầu (Given) | Hành động (When) | Kết quả mong đợi (Then) |
|---|---|---|---|
| AC-7 | `USER` có mật khẩu, không có cam kết đang mở | `POST /api/account/delete` với `{ confirm: "XÓA TÀI KHOẢN", password: <correct> }` | 204. Cookie phiên bị xóa. Trong DB: `deletedAt` = hiện tại, `name` = "Người dùng đã xóa", `phone` = `id` của người dùng, `passwordHash`, `googleSub`, `email`, `phoneVerifiedAt`, `skillLevel` = null, `sessionsValidFrom` = hiện tại |
| AC-8 | Giống AC-7 | Cùng lần gọi đó | Trong cùng transaction: các dòng `PhoneOtp` của khóa số điện thoại cũ, các dòng `Notification` và `PushSubscription` của người dùng bị xóa. Các dòng `AccessToken` và `OAuthConnection` của người dùng được gán `revokedAt` = hiện tại nếu đang là null (BR-62). Các dòng `OAuthRequest` không bị đụng tới trong transaction này: chúng hết hạn sau 10 phút (mã xác thực sau 1 phút) và bị dọn sạch 1 ngày sau khi hết hạn, và bước đổi mã đã từ chối người dùng đã xóa |
| AC-9 | Giống AC-7 | Cùng lần gọi đó | Các dòng `Booking`, `Match`, `MatchPlayer` và `PlayerRating` của người dùng giữ nguyên. `id`, `role`, `lockedAt`, `staffVenueId`, `consentAt`, `consentVersion` và `createdAt` giữ nguyên |
| AC-10 | `USER` đăng ký bằng Google, không có mật khẩu | `POST /api/account/delete` với `{ confirm: "XÓA TÀI KHOẢN" }` | Giống AC-7 và AC-8. Không yêu cầu mật khẩu |
| AC-11 | `USER` có mật khẩu | Phần thân thiếu `password` hoặc `password` sai | 403 "Mật khẩu không đúng". DB giữ nguyên. Lần gọi được tính vào bộ đếm `account-delete` (BR-61) |
| AC-12 | Bất kỳ `USER` nào | `confirm` không khớp chính xác "XÓA TÀI KHOẢN" | 400 `Messages.invalid`. DB giữ nguyên |
| AC-13 | `USER` có cam kết đang mở | Lệnh gọi xóa hợp lệ | 409 với thông báo "Bạn còn lịch đặt sân hoặc trận chưa diễn ra. Hãy hủy hoặc rời trước khi xóa tài khoản" và `blockers`: danh sách `{ kind: "BOOKING" \| "MATCH", id, startAt }`. DB giữ nguyên |
| AC-14 | `USER` có các cam kết đã kết thúc hết (`endAt` trước thời điểm hiện tại) | Lệnh gọi xóa hợp lệ | 204 như trong AC-7 |
| AC-15 | `OWNER`, `STAFF`, hoặc `ADMIN` | `POST /api/account/delete` | 403. DB giữ nguyên |
| AC-16 | Chưa đăng nhập | `POST /api/account/delete` | 401 |
| AC-17 | 5 lần gọi xóa thất bại cho người dùng trong 15 phút | Lần gọi thứ sáu | 429 với `Messages.tooManyAttempts` và `Retry-After` (BR-61) |
| AC-18 | Tài khoản đã xóa | Đăng nhập bằng số điện thoại và mật khẩu cũ, đăng nhập Google bằng tài khoản Google cũ, cookie phiên cũ, token truy cập cũ, token OAuth cũ | Mọi cách đều thất bại giống như đối với tài khoản không tồn tại. Số điện thoại cũ và tài khoản Google cũ có thể đăng ký tài khoản mới |
| AC-19 | Tài khoản đã xóa từng là người chơi trong một trận đã qua hoặc người tạo một lịch đặt đã qua | Chủ trận mở trận. Chủ sân hoặc nhân viên mở danh sách lịch đặt, lịch sân hoặc trang tài chính | Tên hiển thị "Người dùng đã xóa". Số điện thoại là `null`, kể cả trong `MatchDetailView` đối với chủ trận. Không có view nào trả về giá trị số điện thoại đang lưu của tài khoản đã xóa. Trang tài chính vẫn tính các lịch đặt của tài khoản đã xóa vào `totalCustomers` và `returningCustomers` |
| AC-20 | Người dùng gửi yêu cầu đặt sân, mở trận hoặc tham gia trận song song với thao tác xóa | Cả hai lệnh gọi cùng chạy | Hoặc thao tác xóa trả về 409 (dòng mới là một cam kết đang mở), hoặc lệnh gọi kia trả về 401. Không có cam kết đang mở nào tồn tại cho một tài khoản đã xóa (BR-63) |

### Web (bước 2)

| Nhãn | Điều kiện ban đầu (Given) | Hành động (When) | Kết quả mong đợi (Then) |
|---|---|---|---|
| AC-21 | `USER` ở trang `/ho-so` | Tải trang | Có mục "Dữ liệu của bạn" với nút "Tải dữ liệu" và nút "Xóa tài khoản" |
| AC-22 | AC-21 | Nhấn "Tải dữ liệu" | Trình duyệt lưu tệp từ AC-1. Lỗi API hiển thị bằng `errorMessage` |
| AC-23 | AC-21 | Nhấn "Xóa tài khoản" | Một hộp thoại nêu rõ những gì bị xóa, những gì được giữ lại, việc xóa không thể hoàn tác, và liên kết đến "Chính sách bảo mật". Hộp thoại gợi ý nhấn "Tải dữ liệu" trước. Có ô nhập văn bản cho "XÓA TÀI KHOẢN", ô mật khẩu chỉ hiện khi tài khoản có mật khẩu, nút "Xóa vĩnh viễn" đang bị vô hiệu hóa, và nút "Hủy" |
| AC-24 | Hộp thoại từ AC-23 | Văn bản đã nhập không khớp chính xác "XÓA TÀI KHOẢN" | Nút "Xóa vĩnh viễn" vẫn bị vô hiệu hóa. Không gọi API |
| AC-25 | Hộp thoại từ AC-23 | Dữ liệu nhập hợp lệ, API trả về 204 | Web xóa trạng thái phiên và mở `/` kèm thông báo "Tài khoản của bạn đã được xóa" |
| AC-26 | Hộp thoại từ AC-23 | API trả về 409 | Hộp thoại liệt kê từng mục đang chặn kèm ngày giờ và liên kết tới `/lich-cua-toi`. Hộp thoại không đóng lại |
| AC-27 | Hộp thoại từ AC-23 | Ở độ rộng 390px | Không có thanh cuộn ngang. Các nút cao tối thiểu 44px. Focus nằm trong hộp thoại và phím Esc đóng hộp thoại |
| AC-28 | `SessionUser` từ `/api/auth/me` | Trang `/ho-so` | Ô mật khẩu chỉ hiển thị khi `SessionUser.hasPassword` là true |

### Văn bản pháp lý (bước 2)

| Nhãn | Điều kiện ban đầu (Given) | Hành động (When) | Kết quả mong đợi (Then) |
|---|---|---|---|
| AC-29 | `PRIVACY_NOTICE`, các mục `thoi-gian-luu`, `xem-sua`, `xoa-han-che` của "Chính sách bảo mật", và mục xóa tài khoản của "Quy chế hoạt động" | Kiểm thử đọc văn bản | Không có câu nào nói ứng dụng chưa có tính năng tự xóa hoặc tải dữ liệu. Văn bản nêu rõ trang `/ho-so`, mục "Dữ liệu của bạn", những gì được giữ lại khi xóa và thời hạn lưu bản sao lưu 7 ngày. Chủ sân và nhân viên vẫn sử dụng đầu mối liên hệ |
| AC-30 | Văn bản pháp lý thay đổi | Kiểm thử đọc `LEGAL_DOCS_VERSION` và `LEGAL_DOCS_EFFECTIVE` | Cả hai đều bằng ngày của bước 2. Người dùng thấy lại màn hình đồng ý của F-044 |

## Hợp đồng dữ liệu (Contract)

`packages/shared/src/account-data.ts` (mới):

- `DELETE_CONFIRM_TEXT = 'XÓA TÀI KHOẢN'`.
- `DeleteAccountRequest = z.object({ confirm: z.literal(DELETE_CONFIRM_TEXT), password: z.string().min(1).max(128).optional() }).strict()`.
- `DeleteAccountBlocker = z.object({ kind: z.enum(['BOOKING', 'MATCH']), id: z.uuid(), startAt: Instant })`.
- `AccountExport = z.object({ exportedAt, legalDocsVersion, account, bookings, matchesHosted, matchesJoined, ratingsReceived, ratingsGiven, notifications, pushDevices, accessTokens, oauthConnections })`.
  - `account`: `id`, `name`, `phone`, `role`, `email` (có thể null), `googleLinked` (boolean), `phoneVerifiedAt`, `skillLevel`, `consentAt`, `consentVersion`, `createdAt`.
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

- `GET /api/account/export`, dùng session, vai trò `USER`. Trả về `AccountExport` dưới dạng tệp đính kèm.
- `POST /api/account/delete`, dùng session, vai trò `USER`, phần thân `DeleteAccountRequest`. Trả về 204, 400, 403, 409 `{ message, blockers: DeleteAccountBlocker[] }`, hoặc 429.

NestJS API (`apps/api`) chứa tính năng này. Bước 6 chuyển đổi sang Rust (pull request #365) chuyển các route xác thực cốt lõi, bao gồm `/api/auth/me`, sang `apps/api-rs` với sự tương đồng về hợp đồng dữ liệu. Nếu bước đó đã ở trên `main` khi bước 1 bắt đầu, bước 1 cũng thêm `hasPassword` vào phản hồi `me` của Rust và giữ các kiểm tra `deletedAt` của AC-18 trong các route xác thực Rust, để các kiểm thử tương thích vẫn xanh. Các route tài khoản vẫn giữ ở NestJS.

## Dữ liệu

- `User.phone` đổi từ `VarChar(10)` sang `VarChar(36)`, để tài khoản đã xóa có thể lưu chính `id` của nó. Giá trị vẫn duy nhất và không khớp biểu thức chính quy `Phone`, nên không có lượt đăng nhập hoặc tìm kiếm nào khớp với nó. Migration chỉ mở rộng độ dài cột. Không backfill dữ liệu.
- Không có bảng mới. Không có cột mới.
- Cập nhật `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`: `User.phone` (độ dài, giá trị cho tài khoản đã xóa), `User.deletedAt` (BR-26, BR-62).
- Thêm vào `docs/en/requirements/2026/10/2026-10-16-business-rules.md`:
  - BR-61: Một người dùng được tải dữ liệu của mình tối đa 5 lần mỗi giờ (bộ đếm `account-export`). Lệnh gọi xóa cho phép tối đa 5 lần thất bại trong 15 phút cho mỗi người dùng (bộ đếm `account-delete`).
  - BR-62: Việc xóa (BR-26, BR-38) cũng gán null cho `passwordHash` và `skillLevel`, đặt `phone` thành `id` tài khoản, xóa các dòng `Notification` và `PushSubscription` của người dùng, thu hồi các token truy cập và kết nối OAuth của người dùng, và kết thúc mọi phiên đăng nhập. `consentAt` và `consentVersion` được giữ lại làm bằng chứng đồng ý (Nghị định 356/2025 Điều 6 Khoản 2). Các dòng `OAuthRequest` hết hạn sau 10 phút và bị dọn sạch 1 ngày sau đó. Việc xóa không thay đổi chúng. Mọi trường khác của `User` được giữ nguyên (AC-9).
  - BR-63: Người dùng có cam kết đang mở không thể xóa tài khoản. Transaction xóa khóa dòng `User` bằng `FOR UPDATE` trước khi kiểm tra. Các transaction yêu cầu đặt sân, mở trận và tham gia trận khóa cùng dòng `User` đó bằng `FOR SHARE` và kiểm tra `deletedAt`. Thứ tự khóa: `Venue` (`FOR SHARE`, ở nơi luồng có khóa nó), rồi `User`, rồi `Court`, rồi `Booking` hoặc `Match`. Transaction xóa chỉ khóa dòng `User`, sau đó xóa các dòng `PhoneOtp`, `Notification` và `PushSubscription`. Nó không bao giờ khóa `Venue`, `Court`, `Booking` hoặc `Match`, và không bao giờ gọi `expireBookings`. Nó chạy qua `retryOnDeadlock`. `GoogleAuthService.verify` và `GoogleAuthService.callbackLink` khóa hoặc cập nhật dòng `User` trước khi chạm tới `PhoneOtp`, và chỉ ghi khi `deletedAt` là null. `SubscriptionsService.save` kiểm tra `deletedAt` sau khi khóa `User`.
- Sửa đổi BR-26: tên được thay bằng "Người dùng đã xóa"; số điện thoại được thay bằng `id` tài khoản và không bao giờ được hiển thị.

## Các bước triển khai

| Bước | Nhánh | Đường dẫn | Tiêu chí |
|---|---|---|---|
| 1 | `feat/f045-1-account-api` | `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/<new>_f045_phone_length/`, `apps/api/src/generated/prisma/**`, `apps/api/src/modules/account/` (mới), `apps/api/src/app.module.ts`, `apps/api/src/modules/auth/` (bộ đếm giới hạn tần suất, `hasPassword`, `SessionUser`, và `GoogleAuthService` cho BR-63), `apps/api/src/modules/bookings/` và `apps/api/src/modules/matches/` (chỉ kiểm tra `FOR SHARE` của BR-63 và số điện thoại `null` của AC-19), `apps/api/src/modules/finance/` (chỉ AC-19: nhóm khách hàng theo `createdById` cho lịch đặt `APP`), `apps/api/src/modules/push/` (chỉ kiểm tra `deletedAt` của BR-63), `apps/api/src/modules/idor.e2e.test.ts`, `apps/api-rs/src/modules/auth/` và `harness/contract-parity/` (chỉ khi bước 6 Rust đã được merge: `hasPassword` và AC-18), `packages/shared/src/account-data.ts`, `packages/shared/src/booking.ts` (`SessionUser`), `packages/shared/src/match.ts` và `packages/shared/src/match.test.ts` (phần refine của `MatchDetailView` cho phép số điện thoại `null` đối với người chơi đã xóa khi người xem là chủ trận), `packages/shared/src/index.ts`, các kiểm thử bên cạnh chúng, các kiểm thử và fixture khởi tạo `SessionUser` trong `apps/web/src/` và `apps/mobile/src/` (chỉ thêm trường), `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, `PROGRESS.md`, `@map.md` | AC-1 đến AC-20 |
| 2 | `feat/f045-2-web-account-data` | `apps/web/src/features/account/` (mới), `apps/web/src/app/pages.tsx` (chỉ `ProfilePage`: hiển thị mục dữ liệu tài khoản, truyền `hasPassword`, xóa phiên và mở `/`), `packages/client/src/` (trường `blockers` cho mã 409 trên `ApiError`, và tải tệp đọc từ `Content-Disposition`; các kiểm thử bên cạnh chúng), `apps/web/src/app/styles.css`, `packages/shared/src/legal/`, `packages/shared/src/account.ts` (`PRIVACY_NOTICE`), `packages/shared/src/legal.test.ts`, `packages/shared/src/account.test.ts`, các kiểm thử bên cạnh chúng, `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` (C8, C17), `PROGRESS.md`, `@map.md` | AC-21 đến AC-30 |
| 3 | `feat/f045-3-mobile-account-data`. Bắt đầu khi bước 2 chạy ổn định trên live | `apps/mobile/src/features/auth/ToiScreen.tsx`, `apps/mobile/src/features/account/` (mới), `packages/shared/src/legal/`, `packages/shared/src/legal.test.ts`, `packages/shared/src/account.ts`, và `packages/shared/src/account.test.ts` (chỉ phần văn bản nêu nơi chức năng hoạt động; thay đổi văn bản sẽ tăng `LEGAL_DOCS_VERSION` và `LEGAL_DOCS_EFFECTIVE` như trong AC-30), các kiểm thử bên cạnh chúng, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-21 đến AC-27 trên ứng dụng (tab "Tôi") |

Mỗi bước là một pull request tự vượt qua `pnpm check`. Văn bản pháp lý thay đổi ở bước 2, cùng với màn hình web, để không có văn bản nào hứa hẹn một chức năng chưa chạy trên thực tế.

## Ranh giới chỉnh sửa

- Được phép sửa: các đường dẫn trong mục "Các bước triển khai", đúng theo từng bước tương ứng.
- Giữ nguyên nếu chưa được phê duyệt: `apps/api-rs/` (trừ các đường dẫn của bước 1 nêu trên), `apps/web/src/features/auth/` (trừ các kiểm thử khởi tạo `SessionUser`), biểu mẫu đặt sân, `DESIGN.md`, `REVIEW.md`.

## Đánh giá

Bước 1 thay đổi schema, dữ liệu cá nhân và xử lý đồng thời: dùng mô hình mạnh nhất, Neon Reviewer, một lượt Carbon, `security-auditor`, và skill `rule-review` (`AGENTS.md`, "Autonomy"). Bước 2 thay đổi văn bản pháp lý và một màn hình: Neon Reviewer, `rule-review`, và `verify-flow` cục bộ.

| Rủi ro | Vị trí | Biện pháp kiểm soát |
|---|---|---|
| Việc xóa để sót dữ liệu cá nhân trong một dòng | Bước 1 | AC-7, AC-8. Một kiểm thử liệt kê mọi trường của `User` và mọi bảng có `userId`, và báo lỗi nếu có trường hoặc bảng mới chưa có quy tắc trong BR-62 |
| Tải dữ liệu làm rò rỉ dữ liệu của người khác | Bước 1 | AC-2, AC-3. Kiểm thử IDOR trong `apps/api/src/modules/idor.e2e.test.ts` |
| Một lịch đặt được tạo cho tài khoản đang trong quá trình xóa | Bước 1 | AC-20, BR-63, thứ tự khóa |
| Tài khoản đã xóa có thể đăng nhập lại | Bước 1 | AC-18 |
| Một view bị lỗi với giá trị `phone` đã mở rộng độ dài | Bước 1 | AC-19. Các view trả về `null` đối với tài khoản đã xóa |
| Văn bản pháp lý hứa hẹn nhiều hơn những gì ứng dụng thực hiện | Bước 2 | AC-29 |

## Giả định

| Giả định | Lý do |
|---|---|
| Việc xóa có hiệu lực ngay, với văn bản xác nhận nhập tay và mật khẩu | Đáp ứng ngay giới hạn 20 ngày. Bước xác nhận thay cho thời gian hoàn tác. Mật khẩu chứng minh người đang ở trước màn hình là chủ tài khoản |
| Tài khoản chỉ dùng Google xác nhận bằng văn bản | Họ không có mật khẩu. Phiên hiện tại đã là đăng nhập Google. Hỏi lại Google sẽ phát sinh thêm luồng chuyển hướng |
| Cột phone đã xóa lưu `id` tài khoản, không phải "Người dùng đã xóa" | Cột này là duy nhất, nên một giá trị văn bản không thể dùng cho nhiều tài khoản đã xóa. Đổi sang nullable sẽ làm thay đổi mọi kiểu dữ liệu đang đọc `User.phone`. Màn hình vẫn hiển thị "Người dùng đã xóa" |
| Đánh giá nhận được và đã gửi được giữ lại | Tài liệu intake V1 giữ lại các trận để phục vụ thống kê. Sau khi xóa, các dòng này không còn liên kết tới cá nhân nào |
| `consentAt` và `consentVersion` được giữ lại | Nghị định 356/2025 Điều 6 Khoản 2 đặt nghĩa vụ chứng minh lên bên kiểm soát dữ liệu. Các giá trị này không chứa dữ liệu cá nhân |
| Người dùng phải tự hủy hoặc rời các cam kết đang mở trước | Việc tự ý hủy thay cho họ có thể gây thiệt hại cho chủ sân và những người chơi khác (Luật 91/2025 Điều 4 Khoản 3 c). Một lịch đặt nằm trong giới hạn 6 giờ (UC-6) sẽ chặn việc xóa cho đến khi kết thúc; thời gian này tối đa là một ngày |
| Tệp tải xuống là tệp JSON | Định dạng máy có thể đọc được và người dùng cũng có thể mở xem. Nghị định 356/2025 không quy định định dạng cụ thể |
| Thay đổi văn bản pháp lý làm tăng `LEGAL_DOCS_VERSION` | Giả định của F-044: bất kỳ thay đổi tài liệu nào đều khiến mọi người dùng phải đồng ý lại |

## Quyết định

Agent đã tự quyết định cả hai câu hỏi theo mục "Autonomy" của `AGENTS.md`: chọn phương án an toàn hơn. Không câu hỏi nào chặn bước triển khai. Chủ sở hữu có thể thay đổi một trong hai quyết định sau trong một brief mới.

| Câu hỏi | Quyết định | Lý do |
|---|---|---|
| Chủ sân và nhân viên: tự xóa và tự tải dữ liệu, hay chỉ qua đầu mối liên hệ? | Qua đầu mối liên hệ. Chủ nền tảng xử lý yêu cầu thủ công trong vòng 20 ngày (Nghị định 356/2025 Điều 5 Khoản 4). `HUMAN_DECISIONS.md` dòng 6 đã lưu mặc định này, nên không thêm dòng mới | Chủ sân quản lý các sân, sân con, nhân viên và lịch đặt của người khác, đồng thời có hợp đồng với nền tảng (Nghị định 248/2026 Điều 18). Việc tự xóa có thể làm hỏng lịch đặt của người chơi |
| Việc xóa có nên tự động hủy lịch đặt trong tương lai và rời khỏi các trận của người dùng, thay vì chặn không? | Chặn với mã 409 (AC-13) | Việc chặn không làm thay đổi dữ liệu của người khác. Tự ý hủy thay cho người dùng có thể gây thiệt hại cho chủ sân và những người chơi khác (Luật 91/2025 Điều 4 Khoản 3 c). Người dùng có thể tự hủy hoặc rời bằng các chức năng hiện có |

## Hoàn tất khi

- Mọi AC đều có kiểm thử đạt yêu cầu với nhãn của nó trong tên kiểm thử.
- `pnpm check` đạt trên pull request cuối cùng của mỗi bước.
- Các lượt đánh giá trong mục "Đánh giá" đã hoàn tất.
- Bản kiểm tra `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md` ghi nhận C8 là "Partial" (còn chủ sân và nhân viên) và C17 là "Pass".
