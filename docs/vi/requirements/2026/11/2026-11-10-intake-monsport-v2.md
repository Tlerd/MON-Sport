---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/requirements/2026/11/2026-11-10-intake-monsport-v2.md sha256:477b8650ae2d. Edit the English file, then run pnpm docs:vi. -->

# Intake: MONSPORT V2

Status: proposed

Date: 2026-11-10. Planner viết bản nháp. Bạn chưa duyệt.

Mọi quyết định ở mục "Assumptions" là mặc định của agent, chờ bạn sửa.

Source: bảng "Out of scope" của `intake-monsport-v1.md` và `docs/vi/design/2026/11/2026-11-10-ke-hoach-v2.md`.

V1 vẫn là nguồn sự thật cho mọi thứ V2 không đổi (ADR 0002). Khi bạn duyệt file này, trạng thái chuyển sang `accepted`.

## Kết quả

Người chơi ghép trận có kiểm soát: host chọn ai vào trận. Chủ sân đặt cố định hằng tuần mà không nhập tay từng buổi. Chủ sân giao việc cho nhân viên mà không chia sẻ mật khẩu. Người chơi chọn trận theo trình độ và theo uy tín của người khác.

Kết quả đúng khi các luật V1 giữ nguyên: không có hai booking trùng giờ trên một sân (BR-1), và không có trận nào vượt số suất (BR-15). Làm theo từng đợt W1 đến W5. Mỗi đợt chạy được riêng.

## Phạm vi V2

| Đợt | Tính năng | Use case |
|---|---|---|
| W1 | Hàng chờ và host duyệt người vào trận | UC-7 và UC-8 đổi. UC-15 mới |
| W2 | Đặt cố định hằng tuần | UC-16 |
| W3 | Tài khoản nhân viên của chủ sân | UC-17 |
| W4 | Trình độ người chơi | Không có use case riêng. Luật ở BR-53, brief F-029 (web) và F-039 (app) |
| W5 | Điểm uy tín | UC-19 |
| W7 | MCP cho AI đặt sân | UC-20 |

Trạng thái ngày 03/12/2026: W1 đến W5 và W7 đã xong trên web (brief F-028 đến F-032, F-036 đến F-038). App mobile có W1 (F-035), W4 (F-039), W2 (F-040) và W3 (F-041). App chưa có W5.

Thanh toán trong app (W6) chưa vào V2 cho tới khi bạn duyệt. Xem "Out of scope". MCP (W7) vào phạm vi ngày 16/11/2026, xem mục "W7: MCP cho AI đặt sân".

## Tên gọi mới

| Tên | Nghĩa |
|---|---|
| Chế độ vào trận | "Vào ngay" (như V1) hoặc "Host duyệt". Host chọn lúc mở trận |
| Yêu cầu vào trận | Người ghép trận xin một suất trong trận "Host duyệt". Yêu cầu chưa giữ suất |
| Hàng chờ | Các yêu cầu vào trận đang chờ host, xếp theo thời điểm gửi |

## W1: hàng chờ và host duyệt

### Cách hoạt động

1. Host mở trận (UC-7) và chọn chế độ vào trận. Mặc định là "Vào ngay", giống V1.
2. Trận "Vào ngay": người ghép trận vào ngay, như UC-8 của V1.
3. Trận "Host duyệt": người ghép trận bấm "Xin vào". Hệ thống tạo một yêu cầu vào trận "Chờ duyệt". Yêu cầu không giữ suất.
4. Host thấy hàng chờ của trận. Host bấm "Duyệt" hoặc "Từ chối" cho từng yêu cầu (UC-15).
5. "Duyệt": nếu trận còn suất, người đó có một suất và yêu cầu thành "Đã duyệt". Nếu trận đã đầy, hệ thống từ chối và hiện "Trận đã đủ người". Yêu cầu vẫn "Chờ duyệt".
6. "Từ chối": yêu cầu thành "Bị từ chối". Người đó không xin lại trận này.
7. Người xin hủy được yêu cầu "Chờ duyệt" của mình, và xin lại sau đó.
8. Người đã có suất rời trận như V1 (BR-18). Có suất trống thì host duyệt tiếp được.
9. Yêu cầu "Chờ duyệt" hết hạn khi trận bị hủy hoặc bắt đầu (BR-52). Hết hạn thì host không thấy yêu cầu và người xin không thấy "Chờ duyệt".
10. Trận "Host duyệt" đã "Đầy" vẫn nhận yêu cầu mới. Đó là hàng chờ.

### Luật mới (đề xuất)

| # | Luật |
|---|---|
| BR-49 | Trận có một chế độ vào trận: "Vào ngay" hoặc "Host duyệt". Host chọn lúc mở trận và không đổi sau đó |
| BR-50 | Yêu cầu vào trận không giữ suất. Chỉ khi host duyệt, người đó mới có suất, và chỉ khi trận còn suất. Kiểm tra và thêm người dưới cùng một khóa với BR-15 |
| BR-51 | Người bị host từ chối không gửi lại yêu cầu vào trận đó |
| BR-52 | Yêu cầu "Chờ duyệt" hết hạn khi trận không còn "Mở" hoặc "Đầy", hoặc khi đã qua giờ bắt đầu. Trận "Đầy" không làm yêu cầu hết hạn. Mọi chỗ đọc yêu cầu áp dụng cùng quy tắc này |

BR-33 đến BR-48 đã có trong `business-rules.md` (đăng nhập Google và OTP). Các luật mới của V2 bắt đầu từ BR-49.

BR-20 áp dụng cho yêu cầu: host thấy số điện thoại của người xin.

### Thông báo (đổi UC-14)

| Sự kiện | Ai nhận |
|---|---|
| Có yêu cầu vào trận mới | Host |
| Yêu cầu được duyệt hoặc bị từ chối | Người xin |

### Acceptance (mức intake)

- Hai host duyệt cùng lúc hai người vào suất cuối: một người có suất, người kia nhận "Trận đã đủ người".
- Trận "Vào ngay" của V1 chạy như cũ. Các test hiện có của UC-8 vẫn pass.
- Yêu cầu bị từ chối không gửi lại được. Yêu cầu bị hủy gửi lại được.
- Phòng chờ hiện đúng chế độ của từng trận, trong vòng 2 giây sau khi trận đổi.

## W7: MCP cho AI đặt sân

Bạn cho bắt đầu ngày 16/11/2026: "Bắt đầu port app mobile cho W1, làm phần dọn dẹp, nếu được làm MCP, chạy verify-flow." (`HUMAN_DECISIONS.md`, dòng 26; ADR 0008).

### Mục tiêu

Một AI client của người dùng gọi các chức năng của MONSPORT như công cụ MCP. AI tìm sân, xem giờ trống và gửi yêu cầu đặt sân thay người dùng. Kế hoạch nằm trong `docs/vi/design/2026/11/2026-11-03-ke-hoach-mcp.md`.

### Tác nhân

Người dùng đã đăng nhập, qua AI client của họ. AI hành động bằng tài khoản của người dùng đó và có quyền của vai trò người dùng. Chủ sân, nhân viên và admin chưa có công cụ (`HUMAN_DECISIONS.md`, dòng 27).

### Cách hoạt động

1. Người dùng nối AI client với MONSPORT. Có hai cách: mã truy cập cá nhân (PAT, brief F-037) và OAuth (brief F-038). Chủ dự án nối claude.ai bằng OAuth (tài khoản người dùng) ngày 19/11/2026.
2. AI gọi công cụ: tìm đơn vị, xem giờ trống, gửi yêu cầu đặt sân, xem và hủy booking của người dùng, xem phòng chờ, mở trận, vào và rời trận (UC-20).
3. Mỗi công cụ gọi cùng service với web và app. Công cụ không có luật riêng.
4. Yêu cầu đặt sân qua AI ở trạng thái "Chờ xác nhận". Chủ sân vẫn xác nhận bằng tay (UC-4).

### Luật

Mọi luật V1 và V2 giữ nguyên: BR-1, BR-6, BR-7, BR-9, BR-11, BR-12, BR-15, BR-20, BR-22. Luật mới: BR-58 giới hạn số lệnh công cụ của một người dùng. BR-59 giới hạn mã truy cập cá nhân. BR-59 là giả định của agent ngày 17/11/2026, chờ bạn sửa (`HUMAN_DECISIONS.md`, dòng 69; brief F-037). BR-60 giới hạn kết nối OAuth, là giả định của agent, chờ bạn sửa (dòng 71 và 72; brief F-038).

### Acceptance (mức intake)

- Yêu cầu đặt sân qua công cụ cho kết quả giống `POST /api/bookings`: cùng trạng thái, giá, hạn xác nhận và cùng lỗi.
- Người dùng A không xem và không sửa được booking hay trận của người dùng B qua công cụ.
- Chủ sân, nhân viên và admin không có công cụ nào.
- Công cụ không trả số điện thoại hay dữ liệu cá nhân của người dùng khác (BR-20).

## W2 đến W5

Các đợt này đã xong. Brief F-029 (W4), F-030 (W2), F-031 (W3) và F-032 (W5) ghi chi tiết và các quyết định đã chốt. Bảng dưới giữ hướng đi ban đầu.

| Đợt | Hướng đi | Chốt trước brief |
|---|---|---|
| W2 | Chủ sân chọn sân, giờ, ngày bắt đầu và số tuần. Hệ thống tạo một booking cho mỗi tuần, qua cùng khóa `Court` (BR-6) | Buổi bị trùng giờ: bỏ buổi đó và báo, hay hủy cả chuỗi |
| W3 | Chủ sân tạo tài khoản nhân viên cho đơn vị của mình. Nhân viên xác nhận yêu cầu và nhập booking. Không xem doanh thu, không sửa giá | Nhân viên có xóa được booking không |
| W4 | Người chơi chọn một trong ba mức khi đăng ký. Phòng chờ lọc trận theo mức | Số mức và tên mỗi mức |
| W5 | Host chấm điểm người đã đá cùng. Điểm hiện trong yêu cầu vào trận | Luật tính điểm và vắng mặt |

## Luật mới của W2 đến W5 và W7

Nguồn đầy đủ là `business-rules.md`. Bảng này tóm tắt.

| # | Luật |
|---|---|
| BR-53 | Trình độ của trận là trình độ của host. Phòng chờ lọc trận theo trình độ của host. Host chưa chọn trình độ chỉ hiện khi không lọc |
| BR-54 | Đặt cố định tạo một booking cho mỗi tuần dưới một khóa `Court`. Buổi trùng giờ với booking active bị bỏ và báo lại. Các buổi khác vẫn được tạo. Giá mỗi buổi tính lúc đặt (BR-6) |
| BR-55 | Nhân viên làm cho một đơn vị. Nhân viên xem và xác nhận yêu cầu, và nhập booking gọi điện. Nhân viên không hủy booking, không đánh dấu đã thu tiền, không xem doanh thu, không sửa giá. Nhân viên thấy số điện thoại khách của đơn vị đó (mở rộng BR-20) |
| BR-56 | Host chấm mỗi người có suất trong trận, sau giờ bắt đầu và trong 7 ngày. Mỗi người một điểm mỗi trận: từ 1 đến 5 sao, hoặc Vắng mặt không có sao. Chấm lại thì sửa điểm cũ |
| BR-57 | Điểm uy tín là trung bình số sao (một chữ số thập phân), số điểm có sao và số lần vắng. Chỉ host của trận Host duyệt thấy điểm uy tín của người xin |
| BR-60 | Người dùng có tối đa 10 kết nối OAuth còn hiệu lực. Access token sống 1 giờ. Refresh token xoay vòng mỗi lần dùng và hết hạn sau 30 ngày không dùng. Một kết nối sống tối đa 90 ngày. Người dùng thu hồi được từng kết nối |

## Assumptions

- Mọi luật V1 giữ nguyên. V2 chỉ thêm luật.
- BR-53 đến BR-57 và BR-60 là giả định của agent, chờ bạn sửa. BR-60: 10 kết nối, access token 1 giờ, refresh 30 ngày không dùng, tối đa 90 ngày (`HUMAN_DECISIONS.md`, dòng 71 và 72).
- Chế độ mặc định của trận là "Vào ngay". Host cũ và trận cũ không đổi hành vi.
- Chế độ vào trận không đổi sau khi mở trận. Lý do: đổi chế độ lúc đang có người ở hàng chờ tạo thêm trạng thái.
- Yêu cầu vào trận không giữ suất. Lý do: giữ suất cho yêu cầu chưa duyệt làm trận trông đầy khi chưa đầy.
- Người bị từ chối không xin lại. Lý do: tránh gửi lặp.
- Yêu cầu "Chờ duyệt" hết hạn một cách lazy, khi có người đọc, giống `GET /api/bookings/mine`. Không thêm công việc nền.
- Host thấy số điện thoại của người xin, theo BR-20.

## Open items

| # | Mục | Ai trả lời |
|---|---|---|
| 1 | Duyệt thứ tự W1 đến W5 | Bạn |
| 2 | Host có đổi được chế độ vào trận sau khi mở không | Bạn. Mặc định: không |
| 3 | Trận "Host duyệt" có tự duyệt người đã đá cùng host trước đó không | Bạn. Mặc định: không |
| 4 | Các mục "Chốt trước brief" của W2 đến W5 | Bạn |
| 5 | Giới hạn lệnh công cụ của BR-58 (60 lệnh và 10 lệnh ghi mỗi phút) | Bạn. Mặc định: như BR-58 |

## Out of scope

| Mục | Lý do |
|---|---|
| Thanh toán trong app (W6) | Cần ADR, nhà cung cấp và pháp lý. Bạn duyệt trước khi bắt đầu |
| Định vị GPS của W7 | Chưa làm, chưa có brief. OAuth đã xong (brief F-038) và PAT đã xong (brief F-037) |
| Công cụ MCP cho chủ sân và admin | `HUMAN_DECISIONS.md`, dòng 27. Mặc định: không |
| App native Android và iOS (qua store) | Như V1. App mobile là PWA |
| App mobile cho W5 (điểm uy tín) | Chưa có brief. App đã có W1 (F-035), W4 (F-039), W2 (F-040) và W3 (F-041) |
