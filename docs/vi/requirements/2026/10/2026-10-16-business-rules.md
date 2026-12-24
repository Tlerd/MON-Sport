---
ba_doc: business-rules
style: ste80
lang: vi
req_keyword: must
---
<!-- vi: translated from docs/en/requirements/2026/10/2026-10-16-business-rules.md sha256:f2746f7effe6. Edit the English file, then run pnpm docs:vi. -->

# Quy tắc nghiệp vụ

Nguồn: `intake-monsport-v1.md`, các mục Rules, Data và Assumptions (được duyệt ngày 16/10/2026).

| ID | Định nghĩa quy tắc | Loại quy tắc | Tĩnh hay động | Nguồn |
|---|---|---|---|---|
| BR-1 | Hai booking ở trạng thái "Chờ xác nhận" hoặc "Đã xác nhận" trên cùng một sân không được chồng giờ. Hai khung giờ liền kề (19:00–20:00 và 20:00–21:00) được phép | ràng buộc | tĩnh | Intake, Overlap blocking |
| BR-2 | Giờ bắt đầu và giờ kết thúc của một booking nằm trên lưới 30 phút | ràng buộc | tĩnh | Intake, Time grid and pricing |
| BR-3 | Một booking kéo dài ít nhất 1 giờ | ràng buộc | tĩnh | Intake, Time grid and pricing |
| BR-4 | Giờ cao điểm bắt đầu lúc 17:00 và kết thúc lúc 22:00. Khoảng 30 phút bắt đầu lúc 22:00 thuộc giờ thường | dữ kiện | động | Intake, Time grid and pricing |
| BR-5 | Giá booking bằng tổng giá của các khoảng 30 phút trong booking đó. Mỗi khoảng lấy một nửa giá theo giờ của khung giờ chứa nó | tính toán | tĩnh | Intake, Assumptions |
| BR-6 | Giá booking được tính tại thời điểm đặt sân. Việc thay đổi giá sau đó không làm thay đổi giá của booking đã tồn tại | ràng buộc | tĩnh | Intake, Acceptance UC-11 |
| BR-7 | Hạn chót xác nhận là thời điểm sớm hơn trong hai thời điểm: thời điểm gửi yêu cầu cộng 2 giờ, và giờ bắt đầu trừ 1 giờ | tính toán | động | Intake, Booking status |
| BR-8 | Khi quá hạn chót xác nhận mà chủ sân chưa xác nhận, booking chuyển sang trạng thái "Hết hạn" | kích hoạt hành động | tĩnh | Intake, Booking status |
| BR-9 | Không chấp nhận yêu cầu đặt sân khi hạn chót xác nhận của nó đã qua tại thời điểm gửi yêu cầu | ràng buộc | tĩnh | Intake, Assumptions |
| BR-10 | Booking do chủ sân nhập cho khách gọi điện ở trạng thái "Đã xác nhận" ngay lập tức | dữ kiện | tĩnh | Intake, Booking status |
| BR-11 | Người đặt sân có thể tự hủy booking "Đã xác nhận" khi còn từ 6 giờ trở lên trước giờ bắt đầu | ràng buộc | động | Intake, Booking status |
| BR-12 | Người đặt sân có thể tự hủy booking "Chờ xác nhận" vào bất kỳ lúc nào trước giờ bắt đầu | ràng buộc | tĩnh | Intake, Assumptions |
| BR-13 | Một trận được gắn với đúng một booking "Chờ xác nhận" hoặc "Đã xác nhận" của host. Một booking có tối đa một trận | ràng buộc | tĩnh | Intake, Match status |
| BR-14 | Host chiếm 1 suất trong trận của chính mình | dữ kiện | tĩnh | Intake, Assumptions |
| BR-15 | Một trận ở trạng thái "Đầy" khi số người chơi trong trận bằng số suất. Trận quay về "Mở" khi có người rời trận | tính toán | tĩnh | Intake, Match status |
| BR-16 | Khi booking của trận bị từ chối hoặc hết hạn, trận chuyển sang "Đã hủy" | kích hoạt hành động | tĩnh | Intake, Match status |
| BR-17 | Khi host hủy trận, booking của trận chuyển sang "Đã hủy" | kích hoạt hành động | tĩnh | Intake, Match status |
| BR-18 | Người ghép trận có thể rời trận cho đến trước giờ bắt đầu | ràng buộc | tĩnh | Intake, Assumptions |
| BR-19 | Trận chuyển sang "Đã đá xong" sau khi qua giờ kết thúc của booking | kích hoạt hành động | tĩnh | Intake, Assumptions |
| BR-20 | Chỉ chủ sân của booking và host của trận thấy số điện thoại của người dùng. BR-55 mở rộng quy tắc này cho nhân viên của đơn vị | ràng buộc | tĩnh | Intake, Data |
| BR-21 | Doanh thu chỉ tính các booking "Đã xác nhận" được đánh dấu "đã thu tiền tại sân" | tính toán | tĩnh | Intake, UC-12 |
| BR-22 | Admin không xác nhận và không hủy booking | ràng buộc | tĩnh | Intake, Permissions |
| BR-23 | Chủ sân chỉ xem và sửa dữ liệu của các đơn vị mình quản lý | ràng buộc | tĩnh | Intake, Permissions |
| BR-24 | Một số điện thoại chỉ thuộc về một tài khoản | ràng buộc | tĩnh | Intake, Acceptance UC-1 |
| BR-25 | Tiền là số nguyên theo đơn vị VND | dữ kiện | tĩnh | Intake, Data |
| BR-26 | Khi người dùng xóa tài khoản, tên và số điện thoại được thay bằng "Người dùng đã xóa". Các booking và trận vẫn được giữ lại | kích hoạt hành động | tĩnh | Intake, Data |
| BR-27 | Giờ được hiển thị theo múi giờ `Asia/Ho_Chi_Minh` | dữ kiện | tĩnh | Intake, Time grid and pricing |
| BR-28 | Tài khoản bị admin khóa không thể đăng nhập | ràng buộc | tĩnh | Intake, Permissions |
| BR-29 | Người dùng tự đăng ký phải đồng ý với thông báo bảo vệ dữ liệu cá nhân. Hệ thống lưu thời điểm người dùng đồng ý | ràng buộc | tĩnh | Giả định cho mục mở 4 của intake (Luật 91/2025), brief F-003 |
| BR-30 | Hệ thống giới hạn số lần thử: 10 lần đăng nhập mỗi số điện thoại và 30 lần đăng nhập mỗi IP trong 15 phút, 20 lần đăng ký mỗi IP trong 1 giờ. Đăng nhập thành công sẽ xóa bộ đếm cho số điện thoại đó | ràng buộc | động | Giả định cho mục Quality "Security" của intake, brief F-006 |
| BR-31 | Mật khẩu mới không được nằm trong danh sách mật khẩu phổ biến, không chứa số điện thoại của tài khoản, và không chỉ gồm một ký tự lặp lại | ràng buộc | tĩnh | Giả định cho mục Quality "Security" của intake, brief F-006 |
| BR-32 | Khi admin mở khóa tài khoản, các phiên đăng nhập tạo trước thời điểm mở khóa không còn hợp lệ | ràng buộc | tĩnh | Giả định cho mục Permissions của intake (khóa tài khoản), brief F-006 |
| BR-33 | Đăng nhập Google (`mode` = `login`): khi `googleSub` khớp với một tài khoản, tài khoản bị khóa hoặc đã xóa sẽ bị từ chối. Nếu `phoneVerifiedAt` khác null hoặc `OTP_PROVIDER` rỗng, cho phép đăng nhập. Nếu `phoneVerifiedAt` là null và `OTP_PROVIDER` được cấu hình, phải xác minh mã OTP gửi tới số điện thoại của tài khoản trước khi tạo phiên | kích hoạt hành động | động | Brief F-004 R1, quyết định của chủ sở hữu 2026-12-25 |
| BR-34 | Hoàn tất đăng ký Google tạo tài khoản có role `USER` với `googleSub`, `email`, `consentAt`, không có mật khẩu, cho số điện thoại chưa có tài khoản. Khi `OTP_PROVIDER` được cấu hình, hệ thống yêu cầu mã OTP hợp lệ và gán `phoneVerifiedAt`. Khi `OTP_PROVIDER` rỗng, hệ thống không yêu cầu mã OTP và để `phoneVerifiedAt` là null | kích hoạt hành động | động | Brief F-004 R3, quyết định của chủ sở hữu 2026-12-25 |
| BR-35 | Hoàn tất đăng ký Google từ chối số điện thoại đã có tài khoản (409) và không gửi OTP tới số đó. Hệ thống không tự động liên kết với tài khoản cũ | ràng buộc | tĩnh | Brief F-004, R4 |
| BR-36 | Bắt đầu liên kết Google (`mode` = `link`) yêu cầu nhập lại đúng mật khẩu. Một tài khoản Google chỉ liên kết với một tài khoản MONSPORT và ngược lại. Việc liên kết không làm thay đổi `phoneVerifiedAt`. Khi `phoneVerifiedAt` = null, lần đăng nhập Google tiếp theo phải xác minh OTP (BR-33) | ràng buộc | động | Brief F-004, R5 |
| BR-37 | Hệ thống không dùng email để định danh tài khoản và không tự động liên kết tài khoản theo email. Chỉ `googleSub` định danh một tài khoản Google | ràng buộc | tĩnh | Brief F-004, R7 |
| BR-38 | Khi người dùng xóa tài khoản (BR-26), hệ thống đặt `googleSub`, `email` và `phoneVerifiedAt` về null, và xóa các dòng `PhoneOtp` của số điện thoại đó | kích hoạt hành động | tĩnh | Brief F-004, R8 |
| BR-39 | Mỗi số điện thoại có tối đa một mã OTP hợp lệ cho mỗi `purpose`. Gửi lại mã sẽ thay thế mã cũ và chỉ thực hiện được sau ít nhất 60 giây | ràng buộc | động | Brief F-004, O3 |
| BR-40 | Mỗi mã OTP cho phép nhập sai tối đa 5 lần trong thời gian hiệu lực 5 phút. Lần nhập sai thứ 5 làm mã hết hiệu lực và yêu cầu xin mã mới | ràng buộc | động | Brief F-004, O4 |
| BR-41 | Giới hạn tần suất yêu cầu mã OTP khi `OTP_PROVIDER` được cấu hình: tối đa 10 lần mỗi IP mỗi giờ, 5 lần mỗi Google sub mỗi giờ, và 5 lần mỗi số điện thoại mỗi giờ. Hoàn tất đăng ký Google bị giới hạn 30 lần mỗi IP trong 15 phút và 25 lần mỗi Google sub mỗi giờ. Vượt quá bất kỳ giới hạn nào sẽ trả về 429 | ràng buộc | động | Brief F-004 O5, quyết định của chủ sở hữu 2026-12-25 |
| BR-42 | Hệ thống giới hạn tổng số tin nhắn OTP gửi đi tối đa `OTP_DAILY_CAP` tin nhắn (mặc định 200) mỗi ngày theo múi giờ `Asia/Ho_Chi_Minh`. Vượt quá hạn mức trả về 503 | ràng buộc | động | Brief F-004, O5b |
| BR-43 | Mỗi mã OTP hợp lệ chỉ được dùng một lần. Máy chủ xóa mã theo điều kiện `codeHash` trong cùng transaction tạo hoặc cập nhật tài khoản | ràng buộc | tĩnh | Brief F-004, O6 |
| BR-44 | Yêu cầu mã OTP với mục đích `google_signup` phải có `consent` = `true` trước khi gửi số điện thoại cho bên thứ ba | ràng buộc | tĩnh | Brief F-004, O9 |
| BR-45 | Với mục đích `google_verify`, hệ thống kiểm tra tài khoản không bị khóa, chưa bị xóa, và vẫn có `googleSub` khớp với cookie `google_verify` trước khi gửi OTP và trước khi cập nhật `phoneVerifiedAt`. Nếu kiểm tra thất bại, trả về 403 'Account is locked' | ràng buộc | tĩnh | Brief F-004, O11 |
| BR-46 | Chỉ cho phép hủy liên kết Google khi tài khoản đã có mật khẩu. Tài khoản chỉ dùng Google nhận 400 "Please set a password before unlinking Google" | ràng buộc | tĩnh | Brief F-004, R6 |
| BR-47 | Mỗi mã OTP gắn với một mục đích (`purpose`). Mã của mục đích này không được dùng cho mục đích khác | ràng buộc | tĩnh | Brief F-004, O7 |
| BR-48 | Khi nhà cung cấp nhắn tin gặp lỗi, hệ thống trả về 503 "Unable to send code. Try again later". Máy chủ xóa mã mới theo `codeHash`, và giảm hai bộ đếm đã tăng `otp-phone` và `otp-day` đi 1, không xuống dưới 0 | kích hoạt hành động | động | Brief F-004, O8 |
| BR-49 | Một trận có một chế độ tham gia: "Vào ngay" hoặc "Host duyệt". Host chọn khi mở trận và không thể thay đổi sau đó | ràng buộc | tĩnh | Intake V2, W1, brief F-028 |
| BR-50 | Yêu cầu xin vào trận không giữ suất. Chỉ khi host duyệt thì người đó mới nhận được suất, và chỉ khi trận vẫn còn suất. Kiểm tra và thêm người chơi dưới cùng một lock như BR-15 | ràng buộc | động | Intake V2, W1, brief F-028 |
| BR-51 | Người chơi bị host từ chối không thể gửi lại yêu cầu xin vào trận đó | ràng buộc | động | Intake V2, W1, brief F-028 |
| BR-52 | Yêu cầu "Chờ duyệt" hết hạn khi trận không còn ở trạng thái "Mở" hoặc "Đầy", hoặc khi đã qua giờ bắt đầu. Trận "Đầy" không làm yêu cầu hết hạn. Mọi nơi đọc yêu cầu đều áp dụng cùng quy tắc này | tính toán | động | Intake V2, W1, brief F-028 |
| BR-53 | Trình độ của một trận là trình độ của host. Phòng chờ lọc trận theo trình độ của host. Host chưa chọn trình độ chỉ xuất hiện khi không lọc | ràng buộc | tĩnh | Intake V2, W4, brief F-029 |
| BR-54 | Đặt cố định hằng tuần tạo một booking mỗi tuần dưới lock `Court`. Buổi bị chồng giờ với một booking đang hoạt động sẽ bị bỏ qua và báo lại. Các buổi khác vẫn được tạo. Giá mỗi buổi được tính tại thời điểm đặt sân (BR-6). | kích hoạt hành động | động | Intake V2, W2, brief F-030 |
| BR-55 | Nhân viên làm việc cho một đơn vị. Nhân viên xem và xác nhận yêu cầu, và nhập booking cho khách gọi điện của đơn vị đó. Nhân viên không hủy booking, không đánh dấu đã thu tiền, không xem doanh thu, và không sửa giá. Nhân viên của một đơn vị thấy số điện thoại của khách đặt sân tại đơn vị đó (mở rộng BR-20) | ràng buộc | tĩnh | Intake V2, W3, brief F-031 |
| BR-56 | Host đánh giá từng người chơi có suất trong trận, sau giờ bắt đầu và trong vòng 7 ngày. Mỗi người chơi nhận một đánh giá cho mỗi trận: từ 1 đến 5 sao, hoặc Vắng mặt không có sao. Đánh giá lại sẽ cập nhật đánh giá cũ. | kích hoạt hành động | động | Intake V2, W5, brief F-032 |
| BR-57 | Điểm uy tín của người chơi là số sao trung bình (một chữ số thập phân), số lượt đánh giá sao, và số lần vắng mặt. Chỉ host của trận ở chế độ Host duyệt mới thấy điểm uy tín của người xin vào trận. | tính toán | động | Intake V2, W5, brief F-032 |
| BR-58 | Mỗi người dùng gọi tối đa 60 lệnh công cụ MCP mỗi phút, trong đó có tối đa 10 lệnh ghi. Các lệnh vượt giới hạn bị từ chối với lỗi "Too many commands. Try again later" và không chạm tới dịch vụ | ràng buộc | động | Intake V2, W7, brief F-036 |
| BR-59 | Một người dùng có tối đa 5 access token đang hoạt động. Token có hạn 30 ngày hoặc 90 ngày, chỉ hiển thị một lần khi tạo, và chỉ lưu dưới dạng băm. Người dùng có thể thu hồi từng token. Các token tạo trước khi admin mở khóa tài khoản không còn hợp lệ (BR-32) | ràng buộc | tĩnh | Intake V2, W7 (giả định của agent, `HUMAN_DECISIONS.md` dòng 69), brief F-037 |
| BR-60 | Một người dùng có tối đa 10 kết nối OAuth đang hoạt động. Access token sống trong 1 giờ. Refresh token xoay vòng sau mỗi lần dùng và hết hạn sau 30 ngày không sử dụng. Dùng lại refresh token ngay trước đó sau 60 giây kể từ lúc xoay vòng sẽ thu hồi toàn bộ kết nối. Kết nối không còn token dùng được sẽ không được đếm và không được hiển thị. Một kết nối tồn tại tối đa 90 ngày. Người dùng có thể thu hồi từng kết nối. Các kết nối tạo trước khi admin mở khóa tài khoản không còn hợp lệ (BR-32). Máy chủ chỉ lưu bản băm của token | ràng buộc | tĩnh | Intake V2, W7 (giả định của agent, `HUMAN_DECISIONS.md` các dòng 71 và 72), brief F-038 |

## Các giả định

- Quy tắc giờ cao điểm: mốc 22:00 thuộc giờ thường. Bản intake chỉ ghi "17:00–22:00".
- Quy tắc lưới giờ: giờ kết thúc cũng nằm trên lưới 30 phút. Bản intake chỉ nêu bước 30 phút cho giờ bắt đầu.
- Quy tắc khóa tài khoản: tài khoản bị khóa không thể đăng nhập. Bản intake chỉ nêu admin "locks account".
- Quy tắc đồng ý khi đăng ký: bản intake chưa trả lời việc Luật 91/2025 có bắt buộc đồng ý khi đăng ký hay không (mục mở 4). Ô tích đồng ý bắt buộc là lựa chọn an toàn hơn. Bạn cập nhật quy tắc này khi có tư vấn pháp lý.
- Quy tắc đánh giá (BR-56): đánh giá từ 1 đến 5 sao hoặc vắng mặt không có sao.
- Quy tắc điểm uy tín (BR-57): điểm uy tín gồm số sao trung bình và số lần vắng mặt, không gộp chung thành một công thức (brief F-032).
- Giới hạn lệnh công cụ MCP (BR-58): 60 lệnh và 10 lệnh ghi mỗi phút là giả định của agent, chờ bạn cập nhật. Bộ đếm nằm trong bảng dùng chung `AuthThrottle` (brief F-037, bước 3), nên mọi instance dùng chung một số đếm.
- Giới hạn access token (BR-59): 5 token, hạn 30 ngày hoặc 90 ngày là giả định của agent, chờ bạn cập nhật (`HUMAN_DECISIONS.md`, dòng 69).
- Giới hạn kết nối OAuth (BR-60): 10 kết nối, access token 1 giờ, refresh không dùng 30 ngày, tối đa 90 ngày là giả định của agent, chờ bạn cập nhật (`HUMAN_DECISIONS.md`, các dòng 71 và 72).
