---
ba_doc: business-rules
style: ste80
lang: en
req_keyword: must
---
<!-- vi: translated from docs/en/requirements/2026/10/2026-10-16-business-rules.md sha256:1ec68274abd5. Edit the English file, then run pnpm docs:vi. -->

# Quy tắc nghiệp vụ

Nguồn: `intake-monsport-v1.md`, các mục Rules, Data, và Assumptions (được phê duyệt ngày 16/10/2026).

| ID | Định nghĩa quy tắc | Loại quy tắc | Tĩnh hoặc Động | Nguồn |
|---|---|---|---|---|
| BR-1 | Hai lượt đặt sân ở trạng thái "Chờ xác nhận" hoặc "Đã xác nhận" trên cùng một sân không được trùng giờ nhau. Hai khung giờ liền kề (19:00–20:00 và 20:00–21:00) được phép | ràng buộc | tĩnh | Intake, Overlap blocking |
| BR-2 | Thời điểm bắt đầu và thời điểm kết thúc của một lượt đặt sân phải nằm trên mốc 30 phút | ràng buộc | tĩnh | Intake, Time grid and pricing |
| BR-3 | Một lượt đặt sân có thời lượng tối thiểu 1 giờ | ràng buộc | tĩnh | Intake, Time grid and pricing |
| BR-4 | Giờ cao điểm bắt đầu lúc 17:00 và kết thúc lúc 22:00. Khoảng 30 phút bắt đầu lúc 22:00 thuộc giờ thấp điểm | thực tế | động | Intake, Time grid and pricing |
| BR-5 | Giá lượt đặt sân bằng tổng giá của các khoảng 30 phút trong lượt đặt sân đó. Mỗi khoảng lấy một nửa giá theo giờ của khung giờ chứa nó | tính toán | tĩnh | Intake, Assumptions |
| BR-6 | Giá lượt đặt sân được tính tại thời điểm đặt sân. Việc thay đổi giá sau đó không làm thay đổi giá của lượt đặt sân đã có | ràng buộc | tĩnh | Intake, Acceptance UC-11 |
| BR-7 | Hạn xác nhận là thời điểm sớm hơn giữa hai mốc: thời điểm gửi yêu cầu cộng 2 giờ, và thời điểm bắt đầu trừ 1 giờ | tính toán | động | Intake, Booking status |
| BR-8 | Khi hết hạn xác nhận mà chủ sân chưa xác nhận, lượt đặt sân chuyển sang trạng thái "Hết hạn" | kích hoạt hành động | tĩnh | Intake, Booking status |
| BR-9 | Không chấp nhận yêu cầu đặt sân khi hạn xác nhận của nó đã qua tại thời điểm gửi yêu cầu | ràng buộc | tĩnh | Intake, Assumptions |
| BR-10 | Một lượt đặt sân do chủ sân nhập cho khách đặt qua điện thoại có ngay trạng thái "Đã xác nhận" | thực tế | tĩnh | Intake, Booking status |
| BR-11 | Người đặt sân có thể tự hủy lượt đặt sân ở trạng thái "Đã xác nhận" khi còn từ 6 giờ trở lên trước thời điểm bắt đầu | ràng buộc | động | Intake, Booking status |
| BR-12 | Người đặt sân có thể tự hủy lượt đặt sân ở trạng thái "Chờ xác nhận" bất kỳ lúc nào trước thời điểm bắt đầu | ràng buộc | tĩnh | Intake, Assumptions |
| BR-13 | Một trận đấu gắn với đúng một lượt đặt sân ở trạng thái "Chờ xác nhận" hoặc "Đã xác nhận" của người tạo trận. Một lượt đặt sân có tối đa một trận đấu | ràng buộc | tĩnh | Intake, Match status |
| BR-14 | Người tạo trận chiếm 1 suất trong chính trận đấu của mình | thực tế | tĩnh | Intake, Assumptions |
| BR-15 | Một trận đấu ở trạng thái "Đã đủ người" khi số người chơi trong trận bằng số suất. Trận đấu trở lại trạng thái "Đang mở" khi có người rời trận | tính toán | tĩnh | Intake, Match status |
| BR-16 | Khi lượt đặt sân của trận đấu bị từ chối hoặc hết hạn, trận đấu chuyển sang trạng thái "Đã hủy" | kích hoạt hành động | tĩnh | Intake, Match status |
| BR-17 | Khi người tạo trận hủy trận đấu, lượt đặt sân của trận đấu chuyển sang trạng thái "Đã hủy" | kích hoạt hành động | tĩnh | Intake, Match status |
| BR-18 | Người tham gia trận đấu có thể rời trận cho đến trước thời điểm bắt đầu | ràng buộc | tĩnh | Intake, Assumptions |
| BR-19 | Một trận đấu chuyển sang trạng thái "Đã hoàn thành" sau khi thời điểm kết thúc của lượt đặt sân trôi qua | kích hoạt hành động | tĩnh | Intake, Assumptions |
| BR-20 | Chỉ chủ sân của lượt đặt sân và người tạo trận của trận đấu mới nhìn thấy số điện thoại của người dùng. BR-55 mở rộng quy tắc này cho nhân viên của cụm sân | ràng buộc | tĩnh | Intake, Data |
| BR-21 | Doanh thu chỉ tính các lượt đặt sân ở trạng thái "Đã xác nhận" được đánh dấu là "đã thanh toán tại sân" | tính toán | tĩnh | Intake, UC-12 |
| BR-22 | Admin không xác nhận và không hủy lượt đặt sân | ràng buộc | tĩnh | Intake, Permissions |
| BR-23 | Chủ sân chỉ xem và chỉnh sửa dữ liệu của các cụm sân mà họ quản lý | ràng buộc | tĩnh | Intake, Permissions |
| BR-24 | Một số điện thoại chỉ thuộc về một tài khoản | ràng buộc | tĩnh | Intake, Acceptance UC-1 |
| BR-25 | Tiền là số nguyên tính bằng VND | thực tế | tĩnh | Intake, Data |
| BR-26 | Khi người dùng xóa tài khoản, tên và số điện thoại được thay thế bằng "Người dùng đã xóa". Các lượt đặt sân và trận đấu vẫn được giữ nguyên | kích hoạt hành động | tĩnh | Intake, Data |
| BR-27 | Thời gian được hiển thị theo múi giờ `Asia/Ho_Chi_Minh` | thực tế | tĩnh | Intake, Time grid and pricing |
| BR-28 | Tài khoản bị Admin khóa không thể đăng nhập | ràng buộc | tĩnh | Intake, Permissions |
| BR-29 | Người dùng tự đăng ký phải đồng ý với thông báo bảo vệ dữ liệu cá nhân. Hệ thống lưu lại thời điểm người dùng đồng ý | ràng buộc | tĩnh | Giả định cho mục mở 4 của intake (Luật 91/2025), brief F-003 |
| BR-30 | Hệ thống giới hạn số lần thử: 10 lần đăng nhập mỗi số điện thoại và 30 lần đăng nhập mỗi IP trong 15 phút, 20 lần đăng ký mỗi IP trong 1 giờ. Đăng nhập thành công sẽ xóa bộ đếm của số điện thoại đó | ràng buộc | động | Giả định cho mục Quality "Security" của intake, brief F-006 |
| BR-31 | Mật khẩu mới không được nằm trong danh sách mật khẩu phổ biến, không chứa số điện thoại của tài khoản, hoặc chỉ gồm một ký tự lặp lại | ràng buộc | tĩnh | Giả định cho mục Quality "Security" của intake, brief F-006 |
| BR-32 | Khi Admin mở khóa tài khoản, các phiên đăng nhập được tạo trước thời điểm mở khóa không còn hợp lệ | ràng buộc | tĩnh | Giả định cho mục Permissions của intake (khóa tài khoản), brief F-006 |
| BR-33 | Đăng nhập Google (`mode` = `login`): khi `googleSub` khớp với một tài khoản, tài khoản bị khóa hoặc đã xóa sẽ bị từ chối. Nếu `phoneVerifiedAt` khác null hoặc `OTP_PROVIDER` chưa được đặt hoặc trống, cho phép đăng nhập. Nếu `phoneVerifiedAt` là null và `OTP_PROVIDER` được đặt thành một giá trị không trống bất kỳ, mã OTP gửi tới số điện thoại của tài khoản phải được xác minh trước khi tạo phiên đăng nhập | kích hoạt hành động | động | Brief F-004 R1, quyết định của chủ sở hữu ngày 2026-12-25 |
| BR-34 | Hoàn tất đăng ký Google tạo một tài khoản có role `USER` với `googleSub`, `email`, `consentAt`, không có mật khẩu, cho một số điện thoại chưa có tài khoản. Khi `OTP_PROVIDER` được đặt thành một giá trị không trống bất kỳ, hệ thống yêu cầu mã OTP hợp lệ và gán `phoneVerifiedAt`. Khi `OTP_PROVIDER` chưa được đặt hoặc trống, hệ thống không yêu cầu mã OTP và để `phoneVerifiedAt` là null | kích hoạt hành động | động | Brief F-004 R3, quyết định của chủ sở hữu ngày 2026-12-25 |
| BR-35 | Hoàn tất đăng ký Google từ chối số điện thoại đã có tài khoản (409) và không gửi OTP tới số đó. Hệ thống không tự động liên kết với tài khoản cũ | ràng buộc | tĩnh | Brief F-004, R4 |
| BR-36 | Bắt đầu liên kết Google (`mode` = `link`) yêu cầu nhập lại đúng mật khẩu. Một tài khoản Google chỉ liên kết với một tài khoản MONSPORT và ngược lại. Việc liên kết không làm thay đổi `phoneVerifiedAt`. Khi `phoneVerifiedAt` = null và `OTP_PROVIDER` được đặt thành một giá trị không trống, lần đăng nhập Google tiếp theo phải xác minh OTP (BR-33) | ràng buộc | động | Brief F-004, R5, quyết định của chủ sở hữu ngày 2026-12-25 |
| BR-37 | Hệ thống không dùng email để định danh tài khoản và không tự động liên kết tài khoản theo email. Chỉ `googleSub` định danh một tài khoản Google | ràng buộc | tĩnh | Brief F-004, R7 |
| BR-38 | Khi người dùng xóa tài khoản (BR-26), hệ thống đặt `googleSub`, `email`, và `phoneVerifiedAt` về null, và xóa các dòng `PhoneOtp` của số điện thoại đó | kích hoạt hành động | tĩnh | Brief F-004, R8 |
| BR-39 | Mỗi số điện thoại có tối đa một mã OTP hợp lệ cho mỗi `purpose`. Gửi lại mã sẽ thay thế mã cũ và chỉ có thể thực hiện sau ít nhất 60 giây | ràng buộc | động | Brief F-004, O3 |
| BR-40 | Mỗi mã OTP cho phép nhập sai tối đa 5 lần trong thời hạn hiệu lực 5 phút. Lần nhập sai thứ 5 làm mã hết hiệu lực và yêu cầu gửi lại mã mới | ràng buộc | động | Brief F-004, O4 |
| BR-41 | Giới hạn tần suất yêu cầu mã OTP khi `OTP_PROVIDER` được đặt thành một giá trị không trống bất kỳ: tối đa 10 lần mỗi IP mỗi giờ, 5 lần mỗi Google sub mỗi giờ, và 5 lần mỗi số điện thoại mỗi giờ. Hoàn tất đăng ký Google bị giới hạn 30 lần mỗi IP trong 15 phút và 25 lần mỗi Google sub mỗi giờ. Vượt quá bất kỳ giới hạn nào sẽ trả về 429 | ràng buộc | động | Brief F-004 O5, quyết định của chủ sở hữu ngày 2026-12-25 |
| BR-42 | Hệ thống giới hạn tổng số tin nhắn OTP được gửi tối đa `OTP_DAILY_CAP` tin nhắn (mặc định 200) mỗi ngày theo múi giờ `Asia/Ho_Chi_Minh`. Vượt quá giới hạn sẽ trả về 503 | ràng buộc | động | Brief F-004, O5b |
| BR-43 | Mỗi mã OTP hợp lệ chỉ được dùng một lần. Máy chủ xóa mã theo điều kiện `codeHash` trong cùng một transaction tạo hoặc cập nhật tài khoản | ràng buộc | tĩnh | Brief F-004, O6 |
| BR-44 | Yêu cầu mã OTP với mục đích `google_signup` phải có `consent` = `true` trước khi gửi số điện thoại cho bên thứ ba | ràng buộc | tĩnh | Brief F-004, O9 |
| BR-45 | Với mục đích `google_verify`, hệ thống kiểm tra tài khoản không bị khóa, chưa bị xóa, và vẫn có `googleSub` khớp với cookie `google_verify` trước khi gửi OTP và trước khi cập nhật `phoneVerifiedAt`. Không đạt kiểm tra sẽ trả về 403 'Account is locked' | ràng buộc | tĩnh | Brief F-004, O11 |
| BR-46 | Chỉ được hủy liên kết Google khi tài khoản đã có mật khẩu. Tài khoản chỉ dùng Google nhận về 400 "Please set a password before unlinking Google" | ràng buộc | tĩnh | Brief F-004, R6 |
| BR-47 | Mỗi mã OTP gắn với một mục đích (`purpose`). Mã của mục đích này không được dùng cho mục đích khác | ràng buộc | tĩnh | Brief F-004, O7 |
| BR-48 | Khi nhà cung cấp dịch vụ nhắn tin gặp lỗi, hệ thống trả về 503 "Unable to send code. Try again later". Máy chủ xóa mã mới theo `codeHash`, và giảm hai bộ đếm đã tăng `otp-phone` và `otp-day` đi 1, không xuống dưới 0 | kích hoạt hành động | động | Brief F-004, O8 |
| BR-49 | Một trận đấu có một chế độ tham gia: "Vào ngay" hoặc "Người tạo trận duyệt". Người tạo trận chọn khi mở trận đấu và không thể thay đổi sau đó | ràng buộc | tĩnh | Intake V2, W1, brief F-028 |
| BR-50 | Yêu cầu tham gia không giữ suất. Chỉ khi người tạo trận duyệt thì người đó mới nhận được suất, và chỉ khi trận đấu vẫn còn suất. Kiểm tra và thêm người chơi dưới cùng một khóa với BR-15 | ràng buộc | động | Intake V2, W1, brief F-028 |
| BR-51 | Người chơi bị người tạo trận từ chối không thể gửi lại yêu cầu tham gia trận đấu đó | ràng buộc | động | Intake V2, W1, brief F-028 |
| BR-52 | Yêu cầu ở trạng thái "Chờ duyệt" hết hạn khi trận đấu không còn ở trạng thái "Đang mở" hoặc "Đã đủ người", hoặc khi thời điểm bắt đầu đã qua. Trận đấu ở trạng thái "Đã đủ người" không làm hết hạn yêu cầu. Mọi nơi đọc yêu cầu đều áp dụng cùng quy tắc này | tính toán | động | Intake V2, W1, brief F-028 |
| BR-53 | Trình độ của trận đấu là trình độ của người tạo trận. Sảnh chờ lọc các trận đấu theo trình độ của người tạo trận. Người tạo trận chưa chọn trình độ chỉ xuất hiện khi không lọc | ràng buộc | tĩnh | Intake V2, W4, brief F-029 |
| BR-54 | Đặt sân định kỳ tạo một lượt đặt sân mỗi tuần dưới khóa `Court`. Buổi trùng giờ với một lượt đặt sân đang hoạt động sẽ bị bỏ qua và báo cáo lại. Các buổi khác vẫn được tạo. Giá của mỗi buổi được tính tại thời điểm đặt sân (BR-6). | kích hoạt hành động | động | Intake V2, W2, brief F-030 |
| BR-55 | Nhân viên làm việc cho một cụm sân. Nhân viên xem và xác nhận yêu cầu, và nhập lượt đặt sân qua điện thoại cho cụm sân đó. Nhân viên không hủy lượt đặt sân, không đánh dấu đã thanh toán, không xem doanh thu, và không sửa giá. Nhân viên của một cụm sân nhìn thấy số điện thoại của khách hàng đặt sân tại cụm sân đó (mở rộng BR-20) | ràng buộc | tĩnh | Intake V2, W3, brief F-031 |
| BR-56 | Người tạo trận đánh giá từng người chơi có suất trong trận đấu, sau thời điểm bắt đầu và trong vòng 7 ngày. Mỗi người chơi nhận một đánh giá cho mỗi trận đấu: từ 1 đến 5 sao, hoặc Vắng mặt không có sao. Đánh giá lại sẽ cập nhật đánh giá cũ. | kích hoạt hành động | động | Intake V2, W5, brief F-032 |
| BR-57 | Điểm uy tín của người chơi là điểm sao trung bình (một chữ số thập phân), tổng số lượt đánh giá sao, và số lần vắng mặt. Chỉ người tạo trận của trận đấu ở chế độ Người tạo trận duyệt mới nhìn thấy điểm uy tín của người gửi yêu cầu. | tính toán | động | Intake V2, W5, brief F-032 |
| BR-58 | Mỗi người dùng gọi tối đa 60 lệnh công cụ MCP mỗi phút, bao gồm tối đa 10 lệnh ghi. Các lệnh vượt quá giới hạn bị từ chối với lỗi "Too many commands. Try again later" và không chạm tới dịch vụ | ràng buộc | động | Intake V2, W7, brief F-036 |
| BR-59 | Một người dùng có tối đa 5 access token đang hoạt động. Một token có thời hạn 30 ngày hoặc 90 ngày, chỉ hiển thị một lần khi tạo, và chỉ được lưu dưới dạng băm. Người dùng có thể thu hồi từng token riêng lẻ. Các token được tạo trước khi Admin mở khóa tài khoản không còn hợp lệ (BR-32) | ràng buộc | tĩnh | Intake V2, W7 (giả định của agent, `HUMAN_DECISIONS.md` dòng 69), brief F-037 |
| BR-60 | Một người dùng có tối đa 10 kết nối OAuth đang hoạt động. Một access token có thời hạn 1 giờ. Một refresh token xoay vòng sau mỗi lần sử dụng và hết hạn sau 30 ngày không sử dụng. Sử dụng lại refresh token liền trước đó sau 60 giây kể từ lúc xoay vòng sẽ thu hồi toàn bộ kết nối. Kết nối không còn token sử dụng được sẽ không được tính và không hiển thị. Một kết nối tồn tại tối đa 90 ngày. Người dùng có thể thu hồi từng kết nối riêng lẻ. Các kết nối được tạo trước khi Admin mở khóa tài khoản không còn hợp lệ (BR-32). Máy chủ chỉ lưu giá trị băm của token | ràng buộc | tĩnh | Intake V2, W7 (giả định của agent, `HUMAN_DECISIONS.md` dòng 71 và 72), brief F-038 |

## Giả định

- Quy tắc giờ cao điểm: mốc 22:00 thuộc giờ thấp điểm. Tài liệu intake chỉ nêu "17:00–22:00".
- Quy tắc mốc thời gian: thời điểm kết thúc cũng nằm trên mốc 30 phút. Tài liệu intake chỉ nêu bước 30 phút cho thời điểm bắt đầu.
- Quy tắc khóa tài khoản: tài khoản bị khóa không thể đăng nhập. Tài liệu intake chỉ nêu admin "locks account".
- Quy tắc đồng ý khi đăng ký: tài liệu intake chưa trả lời việc Luật 91/2025 có yêu cầu sự đồng ý khi đăng ký hay không (mục mở 4). Ô chọn đồng ý bắt buộc là lựa chọn an toàn hơn. Bạn sẽ cập nhật quy tắc này khi có tư vấn pháp lý.
- Quy tắc đánh giá (BR-56): đánh giá từ 1 đến 5 sao hoặc vắng mặt không có sao.
- Quy tắc điểm uy tín (BR-57): điểm uy tín là điểm sao trung bình và số lần vắng mặt, không gộp vào một công thức chung (brief F-032).
- Giới hạn lệnh công cụ MCP (BR-58): 60 lệnh và 10 lệnh ghi mỗi phút là giả định của agent, đang chờ bạn cập nhật. Bộ đếm nằm trong bảng dùng chung `AuthThrottle` (brief F-037, bước 3), nên mọi instance dùng chung một bộ đếm.
- Giới hạn access token (BR-59): 5 token, thời hạn 30 ngày hoặc 90 ngày là giả định của agent, đang chờ bạn cập nhật (`HUMAN_DECISIONS.md`, dòng 69).
- Giới hạn kết nối OAuth (BR-60): 10 kết nối, access token 1 giờ, refresh token không dùng hết hạn sau 30 ngày, tối đa 90 ngày là giả định của agent, đang chờ bạn cập nhật (`HUMAN_DECISIONS.md`, dòng 71 và 72).
