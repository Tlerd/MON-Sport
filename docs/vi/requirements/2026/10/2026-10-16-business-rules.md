---
ba_doc: business-rules
style: ste80
lang: vi
req_keyword: phải
---
<!-- vi: translated from docs/en/requirements/2026/10/2026-10-16-business-rules.md sha256:eca29d7fb5f4. Edit the English file, then run pnpm docs:vi. -->

# Quy tắc nghiệp vụ

Nguồn: `intake-monsport-v1.md`, mục Rules, Data và Assumptions (đã duyệt ngày 16/10/2026).

| ID | Rule Definition | Type of Rule | Static or Dynamic | Source |
|---|---|---|---|---|
| BR-1 | Hai booking "Chờ xác nhận" hoặc "Đã xác nhận" trên cùng một sân không được chồng giờ. Hai khung liền kề (19:00–20:00 và 20:00–21:00) được phép | constraint | static | Intake, Chặn trùng giờ |
| BR-2 | Giờ bắt đầu và giờ kết thúc của booking nằm trên lưới 30 phút | constraint | static | Intake, Lưới giờ và giá |
| BR-3 | Một booking dài ít nhất 1 giờ | constraint | static | Intake, Lưới giờ và giá |
| BR-4 | Giờ cao điểm bắt đầu lúc 17:00 và kết thúc lúc 22:00. Khoảng 30 phút bắt đầu lúc 22:00 là giờ thường | fact | dynamic | Intake, Lưới giờ và giá |
| BR-5 | Giá booking bằng tổng giá của các khoảng 30 phút trong booking. Mỗi khoảng lấy nửa giá theo giờ của khung giờ chứa nó | computation | static | Intake, Assumptions |
| BR-6 | Giá booking được tính lúc đặt. Đổi giá sau đó không làm đổi giá của booking đã có | constraint | static | Intake, Acceptance UC-11 |
| BR-7 | Hạn xác nhận là thời điểm sớm hơn trong hai thời điểm: lúc gửi cộng 2 giờ, và giờ bắt đầu trừ 1 giờ | computation | dynamic | Intake, Trạng thái của booking |
| BR-8 | Khi hạn xác nhận qua mà chủ sân chưa xác nhận, booking chuyển sang "Hết hạn" | action enabler | static | Intake, Trạng thái của booking |
| BR-9 | Không nhận yêu cầu đặt sân khi hạn xác nhận của nó đã qua lúc gửi | constraint | static | Intake, Assumptions |
| BR-10 | Booking chủ sân nhập cho khách gọi điện ở trạng thái "Đã xác nhận" ngay | fact | static | Intake, Trạng thái của booking |
| BR-11 | Người đặt tự hủy được booking "Đã xác nhận" khi còn từ 6 giờ trở lên tới giờ bắt đầu | constraint | dynamic | Intake, Trạng thái của booking |
| BR-12 | Người đặt tự hủy được booking "Chờ xác nhận" vào bất kỳ lúc nào trước giờ bắt đầu | constraint | static | Intake, Assumptions |
| BR-13 | Một trận gắn với đúng một booking "Chờ xác nhận" hoặc "Đã xác nhận" của host. Một booking có nhiều nhất một trận | constraint | static | Intake, Trạng thái của trận |
| BR-14 | Host chiếm 1 suất trong trận của mình | fact | static | Intake, Assumptions |
| BR-15 | Trận "Đầy" khi số người trong trận bằng số suất. Trận về "Mở" khi có người rời | computation | static | Intake, Trạng thái của trận |
| BR-16 | Khi booking của trận bị từ chối hoặc hết hạn, trận chuyển sang "Đã hủy" | action enabler | static | Intake, Trạng thái của trận |
| BR-17 | Khi host hủy trận, booking của trận chuyển sang "Đã hủy" | action enabler | static | Intake, Trạng thái của trận |
| BR-18 | Người ghép trận rời trận được tới giờ bắt đầu | constraint | static | Intake, Assumptions |
| BR-19 | Trận chuyển sang "Đã đá xong" khi qua giờ kết thúc của booking | action enabler | static | Intake, Assumptions |
| BR-20 | Chỉ chủ sân của booking và host của trận thấy số điện thoại của người dùng. BR-55 mở rộng cho nhân viên của đơn vị | constraint | static | Intake, Data |
| BR-21 | Doanh thu chỉ tính các booking "Đã xác nhận" có đánh dấu "đã thu tiền tại sân" | computation | static | Intake, UC-12 |
| BR-22 | Admin không xác nhận và không hủy booking | constraint | static | Intake, Phân quyền |
| BR-23 | Chủ sân chỉ xem và sửa dữ liệu của các đơn vị mình quản lý | constraint | static | Intake, Phân quyền |
| BR-24 | Một số điện thoại chỉ thuộc một tài khoản | constraint | static | Intake, Acceptance UC-1 |
| BR-25 | Tiền là số nguyên VND | fact | static | Intake, Data |
| BR-26 | Khi người dùng xóa tài khoản, tên và số điện thoại được thay bằng "Người dùng đã xóa". Booking và trận vẫn còn | action enabler | static | Intake, Data |
| BR-27 | Giờ hiển thị theo múi giờ `Asia/Ho_Chi_Minh` | fact | static | Intake, Lưới giờ và giá |
| BR-28 | Tài khoản bị admin khóa không đăng nhập được | constraint | static | Intake, Phân quyền |
| BR-29 | Người dùng tự đăng ký phải đồng ý với thông báo bảo vệ dữ liệu cá nhân. Hệ thống lưu lúc người dùng đồng ý | constraint | static | Giả định cho open item 4 của intake (Luật 91/2025), brief F-003 |
| BR-30 | Hệ thống giới hạn số lần thử: 10 lần đăng nhập mỗi số điện thoại và 30 lần đăng nhập mỗi IP trong 15 phút, 20 lần đăng ký mỗi IP trong 1 giờ. Đăng nhập đúng xóa bộ đếm của số đó | constraint | dynamic | Giả định cho mục Quality "Bảo mật" của intake, brief F-006 |
| BR-31 | Mật khẩu mới không được nằm trong danh sách mật khẩu phổ biến, chứa số điện thoại của tài khoản, hoặc chỉ có một ký tự lặp lại | constraint | static | Giả định cho mục Quality "Bảo mật" của intake, brief F-006 |
| BR-32 | Khi admin mở khóa tài khoản, các phiên tạo trước lúc mở khóa không còn hiệu lực | constraint | static | Giả định cho mục Phân quyền của intake (khóa tài khoản), brief F-006 |
| BR-33 | Đăng nhập Google (`mode` = `login`): khi `googleSub` khớp tài khoản, tài khoản bị khóa hoặc xóa bị từ chối. Nếu `phoneVerifiedAt` khác null thì đăng nhập. Nếu `phoneVerifiedAt` bằng null thì phải xác minh OTP gửi tới số của tài khoản trước khi tạo phiên | action enabler | dynamic | Brief F-004, R1 |
| BR-34 | Hoàn tất đăng ký Google tạo tài khoản vai trò `USER` với `googleSub`, `email`, `consentAt`, `phoneVerifiedAt`, không có mật khẩu, sau khi xác minh đúng mã OTP của số điện thoại chưa có tài khoản | action enabler | static | Brief F-004, R3 |
| BR-35 | Hoàn tất đăng ký Google từ chối số điện thoại đã có tài khoản (409) và không gửi OTP tới số đó. Hệ thống không tự liên kết vào tài khoản cũ | constraint | static | Brief F-004, R4 |
| BR-36 | Bắt đầu liên kết Google (`mode` = `link`) yêu cầu nhập lại đúng mật khẩu. Một tài khoản Google chỉ liên kết một tài khoản MONSPORT và ngược lại. Liên kết không đổi `phoneVerifiedAt`. Khi `phoneVerifiedAt` = null, lần đăng nhập Google tiếp theo phải xác minh OTP (BR-33) | constraint | dynamic | Brief F-004, R5 |
| BR-37 | Hệ thống không dùng email để nhận diện tài khoản và không tự liên kết tài khoản theo email. Chỉ `googleSub` nhận diện tài khoản Google | constraint | static | Brief F-004, R7 |
| BR-38 | Khi người dùng xóa tài khoản (BR-26), hệ thống đặt `googleSub`, `email` và `phoneVerifiedAt` về null, và xóa các dòng `PhoneOtp` của số đó | action enabler | static | Brief F-004, R8 |
| BR-39 | Mỗi số điện thoại có nhiều nhất một mã OTP còn hiệu lực cho mỗi `purpose`. Gửi lại mã thay thế mã cũ và chỉ được thực hiện sau ít nhất 60 giây | constraint | dynamic | Brief F-004, O3 |
| BR-40 | Mỗi mã OTP cho phép nhập sai tối đa 5 lần trong thời hạn hiệu lực 5 phút. Lần nhập sai thứ 5 hủy mã và yêu cầu xin mã mới | constraint | dynamic | Brief F-004, O4 |
| BR-41 | Giới hạn tần suất xin mã OTP: tối đa 10 lần mỗi IP mỗi giờ, 5 lần mỗi Google sub mỗi giờ, và 5 lần mỗi số điện thoại mỗi giờ. Quá giới hạn trả về 429 | constraint | dynamic | Brief F-004, O5 |
| BR-42 | Hệ thống giới hạn tổng số tin OTP gửi đi tối đa `OTP_DAILY_CAP` tin (mặc định 200) mỗi ngày theo múi giờ `Asia/Ho_Chi_Minh`. Quá mức trả về 503 | constraint | dynamic | Brief F-004, O5b |
| BR-43 | Mỗi mã OTP hợp lệ chỉ được dùng một lần. Server xóa mã bằng điều kiện `codeHash` trong cùng transaction tạo hoặc cập nhật tài khoản | constraint | static | Brief F-004, O6 |
| BR-44 | Yêu cầu xin mã OTP với mục đích `google_signup` bắt buộc có `consent` = `true` trước khi gửi số điện thoại cho bên thứ ba | constraint | static | Brief F-004, O9 |
| BR-45 | Với mục đích `google_verify`, hệ thống kiểm tra tài khoản chưa bị khóa, chưa bị xóa và còn `googleSub` khớp cookie `google_verify` trước khi gửi OTP và trước khi cập nhật `phoneVerifiedAt`. Kiểm tra không đạt trả về 403 'Tài khoản đã bị khóa' | constraint | static | Brief F-004, O11 |
| BR-46 | Gỡ liên kết Google chỉ được phép khi tài khoản có mật khẩu. Tài khoản chỉ có Google nhận 400 "Hãy đặt mật khẩu trước khi gỡ Google" | constraint | static | Brief F-004, R6 |
| BR-47 | Mỗi mã OTP gắn với một mục đích (`purpose`). Mã của mục đích này không được dùng cho mục đích khác | constraint | static | Brief F-004, O7 |
| BR-48 | Khi nhà cung cấp tin nhắn lỗi, hệ thống trả về 503 "Không gửi được mã. Thử lại sau". Server xóa mã mới theo `codeHash`, và trừ 1 ở hai bộ đếm `otp-phone` và `otp-day` đã tăng, không xuống dưới 0 | action enabler | dynamic | Brief F-004, O8 |
| BR-49 | Trận có một chế độ vào trận: "Vào ngay" hoặc "Host duyệt". Host chọn lúc mở trận và không đổi sau đó | constraint | static | Intake V2, W1, brief F-028 |
| BR-50 | Yêu cầu vào trận không giữ suất. Chỉ khi host duyệt, người đó mới có suất, và chỉ khi trận còn suất. Kiểm tra và thêm người dưới cùng một khóa với BR-15 | constraint | dynamic | Intake V2, W1, brief F-028 |
| BR-51 | Người bị host từ chối không gửi lại yêu cầu vào trận đó | constraint | dynamic | Intake V2, W1, brief F-028 |
| BR-52 | Yêu cầu "Chờ duyệt" hết hạn khi trận không còn "Mở" hoặc "Đầy", hoặc khi đã qua giờ bắt đầu. Trận "Đầy" không làm yêu cầu hết hạn. Mọi chỗ đọc yêu cầu áp dụng cùng quy tắc này | computation | dynamic | Intake V2, W1, brief F-028 |
| BR-53 | Trình độ của trận là trình độ của host. Phòng chờ lọc trận theo trình độ của host. Host chưa chọn trình độ chỉ hiện khi không lọc | constraint | static | Intake V2, W4, brief F-029 |
| BR-54 | Đặt cố định tạo một booking cho mỗi tuần dưới một khóa `Court`. Buổi trùng giờ với booking active bị bỏ và báo lại. Các buổi khác vẫn được tạo. Giá mỗi buổi tính lúc đặt (BR-6). | action enabler | dynamic | Intake V2, W2, brief F-030 |
| BR-55 | Nhân viên làm cho một đơn vị. Nhân viên xem và xác nhận yêu cầu, và nhập booking gọi điện của đơn vị đó. Nhân viên không hủy booking, không đánh dấu đã thu tiền, không xem doanh thu, không sửa giá. Nhân viên của đơn vị thấy số điện thoại của khách đặt sân ở đơn vị đó (mở rộng BR-20) | constraint | static | Intake V2, W3, brief F-031 |
| BR-56 | Host chấm mỗi người có suất trong trận, sau giờ bắt đầu và trong 7 ngày. Mỗi người một điểm mỗi trận: từ 1 đến 5 sao, hoặc Vắng mặt không có sao. Chấm lại thì sửa điểm cũ. | action enabler | dynamic | Intake V2, W5, brief F-032 |
| BR-57 | Điểm uy tín của người chơi là trung bình số sao (một chữ số thập phân), số điểm có sao và số lần vắng. Chỉ host của trận Host duyệt thấy điểm uy tín của người xin. | computation | dynamic | Intake V2, W5, brief F-032 |
| BR-58 | Mỗi người dùng gọi tối đa 60 lệnh công cụ MCP mỗi phút, trong đó tối đa 10 lệnh ghi. Lệnh vượt mức bị từ chối với lỗi "Quá nhiều lệnh. Thử lại sau" và không chạm service | constraint | dynamic | Intake V2, W7, brief F-036 |
| BR-59 | Người dùng có tối đa 5 mã truy cập còn hiệu lực. Mã có hạn 30 hoặc 90 ngày, chỉ hiện một lần lúc tạo và chỉ được lưu dạng băm. Người dùng thu hồi được từng mã. Mã tạo trước lúc admin mở khóa tài khoản không còn hiệu lực (BR-32) | constraint | static | Intake V2, W7 (giả định của agent, `HUMAN_DECISIONS.md` dòng 69), brief F-037 |
| BR-60 | Người dùng có tối đa 10 kết nối OAuth còn hiệu lực. Access token sống 1 giờ. Refresh token xoay vòng mỗi lần dùng và hết hạn sau 30 ngày không dùng. Dùng lại refresh token ngay trước đó sau 60 giây kể từ lúc xoay vòng thì cả kết nối bị thu hồi. Kết nối không còn token dùng được thì không được tính và không hiện. Một kết nối sống tối đa 90 ngày. Người dùng thu hồi được từng kết nối. Kết nối tạo trước lúc admin mở khóa tài khoản không còn hiệu lực (BR-32). Máy chủ chỉ lưu bản băm của token | constraint | static | Intake V2, W7 (giả định của agent, `HUMAN_DECISIONS.md` dòng 71 và 72), brief F-038 |

## Assumptions

- Quy tắc giờ cao điểm: mốc 22:00 thuộc giờ thường. Bản intake chỉ ghi "17:00–22:00".
- Quy tắc lưới giờ: giờ kết thúc cũng nằm trên lưới 30 phút. Bản intake chỉ ghi bước 30 phút cho giờ bắt đầu.
- Quy tắc khóa tài khoản: tài khoản bị khóa không đăng nhập được. Bản intake chỉ ghi admin "khóa tài khoản".
- Quy tắc đồng ý lúc đăng ký: intake chưa trả lời Luật 91/2025 có yêu cầu đồng ý lúc đăng ký hay không (open item 4). Ô đồng ý bắt buộc là lựa chọn an toàn hơn. Bạn sửa quy tắc này khi có ý kiến của người tư vấn luật.
- Quy tắc chấm điểm (BR-56): điểm từ 1 đến 5 sao hoặc vắng mặt không có sao.
- Quy tắc điểm uy tín (BR-57): điểm uy tín là trung bình số sao và số lần vắng mặt, không gộp công thức (brief F-032).
- Giới hạn lệnh công cụ MCP (BR-58): 60 lệnh và 10 lệnh ghi mỗi phút là giả định của agent, chờ bạn sửa. Bộ đếm nằm trong bảng dùng chung `AuthThrottle` (brief F-037, bước 3), nên mọi instance dùng chung một số đếm.
- Giới hạn mã truy cập (BR-59): 5 mã, hạn 30 hoặc 90 ngày là giả định của agent, chờ bạn sửa (`HUMAN_DECISIONS.md`, dòng 69).
- Giới hạn kết nối OAuth (BR-60): 10 kết nối, access token 1 giờ, refresh 30 ngày không dùng, tối đa 90 ngày là giả định của agent, chờ bạn sửa (`HUMAN_DECISIONS.md`, dòng 71 và 72).
