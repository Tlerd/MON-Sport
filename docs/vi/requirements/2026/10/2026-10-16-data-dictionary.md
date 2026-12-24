---
ba_doc: data-dictionary
style: ste80
lang: vi
req_keyword: must
---
<!-- vi: translated from docs/en/requirements/2026/10/2026-10-16-data-dictionary.md sha256:c0c52f981f85. Edit the English file, then run pnpm docs:vi. -->

# Từ điển dữ liệu

Nguồn: `intake-monsport-v1.md` (mục Data), `business-rules.md`, `use-cases.md`. Tên bảng và tên trường là các tên dùng trong code, theo `AGENTS.md`. Sơ đồ ERD và sơ đồ trạng thái nằm trong `models.md`.

| Phần tử dữ liệu | Mô tả | Thành phần hoặc kiểu dữ liệu | Độ dài | Giá trị |
|---|---|---|---|---|
| AccessToken | Token truy cập cá nhân để AI client gọi các MCP tool bằng tài khoản của người dùng. Chỉ lưu hash | id + userId + name + scope + prefix + tokenHash + expiresAt + (lastUsedAt) + (revokedAt) + createdAt | — | BR-59, brief F-037. Tối đa 5 token đang hoạt động cho mỗi người dùng |
| AccessToken.expiresAt | Thời điểm token hết hạn | timestamptz(3) | — | `createdAt` cộng 30 hoặc 90 ngày |
| AccessToken.lastUsedAt | Lần gần nhất token được dùng | timestamptz(3) | — | Ghi tối đa một lần mỗi 60 giây. Null khi chưa dùng |
| AccessToken.name | Tên do người dùng đặt cho token | text | 1–50 ký tự | — |
| AccessToken.prefix | Tiền tố của token để hiển thị | text | 12 | 12 ký tự đầu của token |
| AccessToken.revokedAt | Thời điểm người dùng thu hồi token | timestamptz(3) | — | Null khi token chưa bị thu hồi |
| AccessToken.scope | Phạm vi của token | enum | — | READ · BOOK |
| AccessToken.tokenHash | Hash của token | text | 64 | SHA-256 hex, 64 ký tự. Duy nhất. Không lưu token gốc |
| AccessToken.userId | Người dùng sở hữu token | id của User | 36 | — |
| AuthThrottle | Bộ đếm số lần thử đăng nhập hoặc đăng ký, hoặc số lượt gọi MCP, trong một khung thời gian (BR-30, BR-58) | key + count + windowStart | — | Dùng chung trên tất cả các instance của API. Một dòng cũ hơn 1 ngày sẽ bị xóa ở lần tiếp theo khi bộ đếm mở khung thời gian mới (brief F-006) |
| AuthThrottle.count | Số lần thử trong khung thời gian | integer | ≥ 1 | — |
| AuthThrottle.key | Tên bộ đếm và HMAC-SHA256 của số điện thoại, IP, hoặc `userId` (bộ đếm `mcp-call`, `mcp-write`, BR-58) | text | ≤ 100 | Duy nhất. Không chứa số điện thoại hoặc IP đọc được |
| AuthThrottle.windowStart | Thời điểm khung thời gian bắt đầu | timestamptz(3) | — | — |
| Booking | Một khoảng giờ trên một sân | id + courtId + startAt + endAt + status + source + createdById + (customerName) + (customerPhone) + priceTotal + paidAtVenue + (confirmDeadline) + (confirmedAt) + (cancelledAt) + (seriesId) + createdAt | — | `CHECK (endAt > startAt)`. Hai booking `PENDING` hoặc `CONFIRMED` trên cùng một `courtId` không trùng nhau trong `[startAt, endAt)` (BR-1) |
| Booking.cancelledAt | Thời điểm booking bị hủy | timestamptz(3) | — | Có mặt khi `status` = `CANCELLED` |
| Booking.confirmDeadline | Hạn xác nhận | timestamptz(3) | — | Theo BR-7. Có mặt khi `source` = `APP` |
| Booking.confirmedAt | Thời điểm chủ sân xác nhận | timestamptz(3) | — | Có mặt khi `status` = `CONFIRMED` |
| Booking.courtId | Sân của booking | id của Court | 36 | — |
| Booking.createdById | Người tạo booking: người đặt, hoặc chủ sân tạo cho khách gọi điện | id của User | 36 | — |
| Booking.customerName | Tên của khách gọi điện | text | 1–100 ký tự | Chỉ có khi `source` = `PHONE` |
| Booking.customerPhone | Số điện thoại của khách gọi điện | phone | 10 | Chỉ có khi `source` = `PHONE` |
| Booking.endAt | Giờ kết thúc | timestamptz(3) | — | Theo mốc 30 phút. Ít nhất 1 giờ sau `startAt` (BR-2, BR-3) |
| Booking.paidAtVenue | Chủ sân đã thu tiền tại sân | boolean | — | Mặc định `false` (BR-21) |
| Booking.priceTotal | Giá booking tính tại thời điểm đặt | money | — | Theo BR-5. Không đổi sau khi tạo (BR-6) |
| Booking.seriesId | Chuỗi booking lặp lại hằng tuần | uuid | 36 | Nullable. Có chỉ mục (BR-54, brief F-030) |
| Booking.source | Nguồn của booking | BookingSource | — | — |
| Booking.startAt | Giờ bắt đầu | timestamptz(3) | — | Theo mốc 30 phút (BR-2) |
| Booking.status | Trạng thái booking | BookingStatus | — | Mặc định `PENDING` khi `source` = `APP`, `CONFIRMED` khi `source` = `PHONE` (BR-10) |
| BookingSource | Nguồn của booking | enum | — | `APP` (người dùng gửi qua app) · `PHONE` (chủ sân nhập cho khách gọi điện) |
| BookingStatus | Trạng thái của booking | enum | — | `PENDING` Chờ xác nhận · `CONFIRMED` Đã xác nhận · `REJECTED` Đã từ chối · `EXPIRED` Hết hạn · `CANCELLED` Đã hủy |
| Court | Một sân trong một đơn vị | id + venueId + name + sport + priceNormal + pricePeak | — | — |
| Court.name | Tên sân | text | 1–50 ký tự | Duy nhất trong một đơn vị |
| Court.priceNormal | Giá theo giờ, giờ thường | money | — | Lớn hơn 0, tối đa 10.000.000 (brief F-003) |
| Court.pricePeak | Giá theo giờ, giờ cao điểm | money | — | Lớn hơn 0, tối đa 10.000.000 (BR-4, brief F-003) |
| Court.sport | Môn thể thao của sân | Sport | — | — |
| Court.venueId | Đơn vị chứa sân | id của Venue | 36 | — |
| createdAt | Thời điểm bản ghi được tạo | timestamptz(3) | — | Do hệ thống ghi |
| DevOtpOutbox | Hộp thư đi lưu mã OTP khi chạy ở môi trường dev (brief F-004) | id + phone + code + createdAt | — | Chỉ dùng khi `OTP_PROVIDER` = `dev`. Bảng trống trên production (AC-34) |
| DevOtpOutbox.code | Mã OTP | char(6) | 6 | 6 chữ số |
| DevOtpOutbox.createdAt | Thời điểm mã được tạo | timestamptz(3) | — | Do hệ thống ghi |
| DevOtpOutbox.id | Khóa của bản ghi | uuid | 36 | Do hệ thống tạo |
| DevOtpOutbox.phone | Số điện thoại nhận mã | phone | 10 | — |
| id | Khóa của một bản ghi | uuid | 36 | Do hệ thống tạo |
| JoinMode | Chế độ vào trận (BR-49) | enum | — | `INSTANT` Vào ngay (mặc định) · `APPROVAL` Host duyệt |
| Match | Một trận trong phòng chờ | id + bookingId + hostId + sport + capacity + pricePerSlot + status + joinedCount + joinMode + createdAt | — | — |
| Match.bookingId | Booking của trận | id của Booking | 36 | Duy nhất (BR-13) |
| Match.capacity | Số suất, tính cả host | integer | — | 2–30 |
| Match.hostId | Host của trận | id của User | 36 | Bằng `Booking.createdById` (BR-13) |
| Match.joinedCount | Số người hiện đang có suất | integer | — | 0 đến `capacity`. Bằng số lượng bản ghi MatchPlayer có trạng thái `ACTIVE` |
| Match.joinMode | Chế độ vào trận. Do host chọn khi mở trận và không đổi sau đó (BR-49) | JoinMode | — | Mặc định `INSTANT` |
| Match.pricePerSlot | Giá mỗi suất, chỉ để hiển thị | money | — | 0 trở lên |
| Match.sport | Môn thể thao của trận | Sport | — | Bằng `Court.sport` của sân |
| Match.status | Trạng thái trận | MatchStatus | — | Mặc định `OPEN` |
| MatchPlayer | Một người trong trận | matchId + userId + status + joinedAt + (leftAt) | — | Duy nhất trên (`matchId`, `userId`). Vào lại sẽ cập nhật dòng hiện có. Hủy yêu cầu sẽ xóa dòng `PENDING` |
| MatchPlayer.joinedAt | Thời điểm người chơi vào trận lần gần nhất, hoặc gửi yêu cầu lần gần nhất khi `status` là `PENDING` | timestamptz(3) | — | Duyệt yêu cầu đặt `status` thành `ACTIVE` và `joinedAt` thành thời điểm duyệt. Nếu người gửi hủy yêu cầu, dòng `PENDING` bị xóa |
| MatchPlayer.leftAt | Thời điểm người chơi rời trận | timestamptz(3) | — | Có mặt khi `status` = `LEFT` |
| MatchPlayer.matchId | Trận | id của Match | 36 | — |
| MatchPlayer.status | Trạng thái của người đó trong trận: đã có suất, đã rời, chờ duyệt, hoặc bị từ chối | MatchPlayerStatus | — | — |
| MatchPlayer.userId | Người trong trận | id của User | 36 | — |
| MatchPlayerStatus | Trạng thái của một người trong trận | enum | — | `ACTIVE` đã có suất · `LEFT` đã rời · `PENDING` Chờ duyệt (chưa có suất, BR-50) · `REJECTED` Bị từ chối (BR-51) |
| MatchStatus | Trạng thái của trận | enum | — | `OPEN` Đang mở · `FULL` Đủ người · `CANCELLED` Đã hủy · `FINISHED` Đã xong |
| money | Số tiền | integer | — | Đơn vị VND, số nguyên (BR-25) |
| Notification | Một thông báo trong app | id + userId + type + bookingId + (matchId) + (readAt) + (pushedAt) + createdAt | — | — |
| Notification.bookingId | Booking của sự kiện | id của Booking | 36 | — |
| Notification.matchId | Trận của sự kiện | id của Match | 36 | Có mặt khi `type` = `MATCH_CANCELLED` |
| Notification.pushedAt | Thời điểm một instance của API nhận gửi Web Push cho thông báo này | timestamptz(3) | — | Null khi chưa gửi. Các dòng có trước F-014 mang giá trị của `createdAt` |
| Notification.readAt | Thời điểm người nhận đọc thông báo | timestamptz(3) | — | — |
| Notification.type | Loại sự kiện | NotificationType | — | — |
| Notification.userId | Người nhận | id của User | 36 | — |
| NotificationType | Loại thông báo | enum | — | `BOOKING_REQUESTED` · `BOOKING_CONFIRMED` · `BOOKING_REJECTED` · `MATCH_CANCELLED` · `MATCH_JOIN_REQUESTED` · `MATCH_JOIN_APPROVED` · `MATCH_JOIN_REJECTED` |
| OAuthConnection | Kết nối giữa một AI client và tài khoản người dùng qua OAuth. Chỉ lưu hash của token | id + userId + clientId + clientName + scope + accessTokenHash + accessExpiresAt + (refreshTokenHash) + (previousRefreshTokenHash) + (refreshRotatedAt) + (refreshExpiresAt) + (lastUsedAt) + (revokedAt) + createdAt | — | BR-60, brief F-038. Tối đa 10 kết nối đang hoạt động cho mỗi người dùng |
| OAuthConnection.accessExpiresAt | Thời điểm access token hết hạn | timestamptz(3) | — | Thời điểm cấp cộng 1 giờ |
| OAuthConnection.accessTokenHash | Hash của access token | text | 64 | SHA-256 hex. Duy nhất. Không lưu token gốc |
| OAuthConnection.clientId | URL của tài liệu CIMD của client | text | ≤ 500 | — |
| OAuthConnection.clientName | Tên của client để hiển thị | text | 1–100 ký tự | Lấy từ tài liệu CIMD |
| OAuthConnection.lastUsedAt | Lần gần nhất access token được dùng | timestamptz(3) | — | Null khi chưa dùng |
| OAuthConnection.previousRefreshTokenHash | Hash của refresh token liền trước | text | 64 | SHA-256 hex. Duy nhất. Dùng để phát hiện việc dùng lại sau khi xoay vòng |
| OAuthConnection.refreshExpiresAt | Thời điểm refresh token hết hạn | timestamptz(3) | — | 30 ngày sau lần dùng cuối. Null khi không có refresh token |
| OAuthConnection.refreshRotatedAt | Thời điểm refresh token được xoay vòng gần nhất | timestamptz(3) | — | Null khi chưa xoay vòng |
| OAuthConnection.refreshTokenHash | Hash của refresh token | text | 64 | SHA-256 hex. Duy nhất. Null khi thiếu `offline_access` |
| OAuthConnection.revokedAt | Thời điểm kết nối bị thu hồi | timestamptz(3) | — | Null khi chưa bị thu hồi |
| OAuthConnection.scope | Phạm vi của kết nối | enum | — | READ · BOOK |
| OAuthConnection.userId | Người dùng sở hữu kết nối | id của User | 36 | — |
| OAuthRequest | Yêu cầu ủy quyền từ một AI client, và mã mà client nhận được sau khi người dùng bấm "Allow" | id + clientId + clientName + redirectUri + codeChallenge + scope + (state) + resource + expiresAt + (userId) + (grantedScope) + (codeHash) + (codeExpiresAt) + (codeUsedAt) + (deniedAt) + (connectionId) + createdAt | — | Brief F-038. Hết hạn sau 10 phút. Các dòng đã hết hạn và cũ hơn 1 ngày sẽ bị xóa ở lần gọi `authorize` tiếp theo |
| OAuthRequest.clientId | URL của tài liệu CIMD của client | text | ≤ 500 | — |
| OAuthRequest.clientName | Tên của client | text | 1–100 ký tự | — |
| OAuthRequest.codeChallenge | Giá trị PKCE | text | 43 | base64url của SHA-256, 43 ký tự |
| OAuthRequest.codeExpiresAt | Thời điểm mã hết hạn | timestamptz(3) | — | Thời điểm chấp thuận cộng 60 giây |
| OAuthRequest.codeHash | Hash của mã | text | 64 | SHA-256 hex. Duy nhất. Không lưu mã gốc |
| OAuthRequest.codeUsedAt | Thời điểm mã được đổi lấy token | timestamptz(3) | — | Null khi chưa đổi |
| OAuthRequest.connectionId | Kết nối được tạo từ mã này | id của OAuthConnection | 36 | Duy nhất. Null khi mã chưa được đổi |
| OAuthRequest.deniedAt | Thời điểm người dùng từ chối | timestamptz(3) | — | Null khi chưa từ chối |
| OAuthRequest.expiresAt | Thời điểm yêu cầu hết hạn | timestamptz(3) | — | `createdAt` cộng 10 phút |
| OAuthRequest.grantedScope | Phạm vi được người dùng cho phép | text | ≤ 100 | `read`, `book`, `offline_access`, cách nhau bằng dấu cách |
| OAuthRequest.redirectUri | Redirect URI đã khớp với tài liệu CIMD | text | ≤ 500 | — |
| OAuthRequest.resource | Tài nguyên mà client yêu cầu token cho nó | text | ≤ 500 | `PUBLIC_ORIGIN/api/mcp` |
| OAuthRequest.scope | Phạm vi mà client yêu cầu | text | ≤ 100 | `read`, `book`, `offline_access`, cách nhau bằng dấu cách |
| OAuthRequest.state | Giá trị `state` của client | text | ≤ 500 | Null khi client không gửi |
| OAuthRequest.userId | Người dùng đã chấp thuận yêu cầu | id của User | 36 | Null khi chưa chấp thuận |
| phone | Số điện thoại Việt Nam | text | 10 | 10 chữ số, bắt đầu bằng `0` |
| PhoneOtp | Mã OTP đang chờ xác minh số điện thoại (brief F-004) | phoneKey + purpose + codeHash + attempts + sentAt + expiresAt | — | Khóa chính (`phoneKey`, `purpose`). Chỉ mục trên `expiresAt` cho O10 |
| PhoneOtp.attempts | Số lần nhập sai | integer | — | 0–5 |
| PhoneOtp.codeHash | Hash HMAC-SHA256 của số điện thoại và mã | char(64) | 64 | Mã không được lưu ở dạng đọc được (O2) |
| PhoneOtp.expiresAt | Thời điểm mã hết hạn | timestamptz(3) | — | 5 phút sau `sentAt` |
| PhoneOtp.phoneKey | keyedDigest(phone) giống AuthThrottle, không lưu số | varchar(64) | 64 | — |
| PhoneOtp.purpose | Mục đích tạo mã | varchar(30) | ≤ 30 | `google_signup` · `google_verify` |
| PhoneOtp.sentAt | Thời điểm mã được gửi | timestamptz(3) | — | — |
| PlayerRating | Đánh giá của host dành cho một người chơi trong trận (BR-56, brief F-032) | matchId + raterId + playerId + (stars) + noShow + createdAt + updatedAt | — | Khóa chính (`matchId`, `playerId`). Chỉ mục trên `playerId`. CHECK (`stars` từ 1 đến 5, hoặc `noShow` không có sao) |
| PlayerRating.createdAt | Thời điểm đánh giá được tạo | timestamptz(3) | — | Do hệ thống ghi |
| PlayerRating.matchId | Trận được đánh giá | id của Match | 36 | Khóa ngoại tới Match |
| PlayerRating.noShow | Đánh dấu người chơi vắng mặt và không đến sân | boolean | — | Khi `true`, `stars` là null |
| PlayerRating.playerId | Người chơi được đánh giá | id của User | 36 | Khóa ngoại tới User. Người dùng có suất `ACTIVE` trong trận |
| PlayerRating.raterId | Host thực hiện đánh giá | id của User | 36 | Khóa ngoại tới User. Host của trận |
| PlayerRating.stars | Số sao đánh giá | integer | — | 1–5 khi `noShow` = `false`. Null khi `noShow` = `true` |
| PlayerRating.updatedAt | Thời điểm đánh giá được cập nhật gần nhất | timestamptz(3) | — | Do hệ thống ghi khi host sửa đánh giá |
| PushSubscription | Thiết bị nhận Web Push | id + userId + endpoint + p256dh + auth + createdAt | — | — |
| PushSubscription.auth | Khóa xác thực Web Push | text | ≤ 100 | — |
| PushSubscription.endpoint | Endpoint đẩy của trình duyệt | text | ≤ 2048 | Duy nhất |
| PushSubscription.p256dh | Khóa công khai Web Push | text | ≤ 200 | — |
| PushSubscription.userId | Chủ sở hữu thiết bị | id của User | 36 | — |
| Role | Vai trò tài khoản | enum | — | `ADMIN` · `OWNER` (chủ sân) · `STAFF` (nhân viên) · `USER` (người dùng) |
| SkillLevel | Trình độ của người chơi (brief F-029) | enum | — | `BEGINNER` Mới chơi · `INTERMEDIATE` Trung bình · `ADVANCED` Nâng cao |
| Sport | Môn thể thao | enum | — | `FOOTBALL` bóng đá · `BADMINTON` cầu lông |
| timestamptz(3) | Mốc thời gian | timestamp kèm múi giờ, mili-giây | — | Lưu theo UTC. Hiển thị theo `Asia/Ho_Chi_Minh` (BR-27) |
| User | Một tài khoản | id + name + phone + (passwordHash) + role + (googleSub) + (email) + (phoneVerifiedAt) + (lockedAt) + (deletedAt) + (consentAt) + (consentVersion) + (skillLevel) + (sessionsValidFrom) + (staffVenueId) + createdAt | — | — |
| User.consentAt | Thời điểm người dùng đồng ý với thông báo bảo vệ dữ liệu cá nhân, khi đăng ký hoặc qua `POST /api/auth/consent` | timestamptz(3) | — | Có mặt khi người dùng tự đăng ký hoặc đồng ý lại. Null với tài khoản do admin hoặc chủ sân tạo. Seed ghi trường này lúc seed cho mọi tài khoản trừ admin, để luồng test trên dữ liệu mẫu không vướng màn hình đồng ý (brief F-003, F-044) |
| User.consentVersion | Mã phiên bản của tài liệu (`LEGAL_DOCS_VERSION`) mà người dùng đã đồng ý tại `consentAt` | varchar(20) | ≤ 20 | Null khi chưa đồng ý với tài liệu có phiên bản nào. Nếu khác `LEGAL_DOCS_VERSION`, `SessionUser.consentRequired` là true, trừ admin (brief F-044) |
| User.deletedAt | Thời điểm người dùng xóa tài khoản | timestamptz(3) | — | Khi có mặt, `name` và `phone` đã được thay thế (BR-26) |
| User.email | Email lấy từ Google khi `email_verified` = true | varchar(254) | ≤ 254 | Nullable. Chỉ dùng để hiển thị (brief F-004) |
| User.googleSub | Mã định danh người dùng từ Google (sub) | varchar(255) | ≤ 255 | Duy nhất, nullable. Định danh tài khoản Google (brief F-004) |
| User.lockedAt | Thời điểm admin khóa tài khoản | timestamptz(3) | — | Khi có mặt, tài khoản không thể đăng nhập (BR-28) |
| User.name | Tên hiển thị | text | 1–100 ký tự | — |
| User.passwordHash | Hash Argon2 của mật khẩu | text | ≤ 200 | Không bao giờ trả về qua API. Nullable với tài khoản chỉ dùng Google (brief F-004) |
| User.phone | Số điện thoại đăng nhập | phone | 10 | Duy nhất (BR-24) |
| User.phoneVerifiedAt | Thời điểm số điện thoại được xác minh bằng OTP | timestamptz(3) | — | Nullable. Null với tài khoản cũ và tài khoản Google đăng ký khi `OTP_PROVIDER` chưa đặt hoặc để trống (brief F-004, BR-34) |
| User.role | Vai trò | Role | — | Mặc định `USER` |
| User.sessionsValidFrom | Các phiên tạo trước thời điểm này không còn hợp lệ | timestamptz(3) | — | Khi admin mở khóa tài khoản, đặt thành thời điểm mở khóa (BR-32). Null nghĩa là không giới hạn (brief F-006) |
| User.skillLevel | Trình độ người chơi chọn khi đăng ký trên web | SkillLevel | — | Nullable. Null với tài khoản app, Google, admin và seed (brief F-029) |
| User.staffVenueId | Đơn vị nơi nhân viên làm việc | id của Venue | 36 | Nullable. Chỉ có mặt khi role = STAFF (brief F-031) |
| Venue | Một đơn vị | id + ownerId + name + address + phone + opensAt + closesAt | — | — |
| Venue.address | Địa chỉ | text | 1–200 ký tự | — |
| Venue.closesAt | Giờ đóng cửa, tính bằng phút từ 00:00 | integer | — | 30–1440, bội số của 30. Lớn hơn `opensAt` |
| Venue.name | Tên đơn vị | text | 1–100 ký tự | — |
| Venue.opensAt | Giờ mở cửa, tính bằng phút từ 00:00 | integer | — | 0–1410, bội số của 30 |
| Venue.ownerId | Chủ sân của đơn vị | id của User | 36 | `User.role` = `OWNER` |
| Venue.phone | Số điện thoại cho nút Gọi chủ sân | phone | 10 | — |

## Giả định

- Mỗi đơn vị có một giờ mở cửa và một giờ đóng cửa cho mọi ngày. Các đơn vị không mở qua nửa đêm.
- Giá được đặt theo từng sân, vì sân bóng đá và sân cầu lông có giá khác nhau.
- Số suất trong một trận là từ 2 đến 30.
