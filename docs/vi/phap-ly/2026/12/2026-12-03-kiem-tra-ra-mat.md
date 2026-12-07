<!-- vi: translated from docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md sha256:b8f02ef80673. Edit the English file, then run pnpm docs:vi. -->
# Kiểm tra pháp lý trước khi ra mắt MONSPORT

Ngày kiểm: 03/12/2026. Người kiểm: agent (Claude Code), không phải luật sư. Bản kiểm này không thay ý kiến của luật sư.

Phạm vi: code trên `main` tại `d5ec2b8`, bản live https://monsport-774323404592.asia-southeast1.run.app, và văn bản pháp luật có hiệu lực ngày 03/12/2026.

## Điểm

**5/26 tiêu chí áp dụng đạt.** 9 tiêu chí đạt một phần. 12 tiêu chí chưa đạt. 7 tiêu chí không áp dụng.

Kết luận: MONSPORT chưa đủ điều kiện pháp lý để chạy thử nghiệm thật với chủ sân và người chơi thật. Ba việc chặn lớn nhất đều do chủ dự án làm: lập pháp nhân, đăng ký nền tảng với Bộ Công Thương, và chọn nơi lưu dữ liệu.

Bản đầu chấm 6/24. Reviewer agy (`gemini-4-neon-high`) tìm thêm lỗ hổng. Agent đối chiếu với văn bản gốc, rồi sửa C3, C8, C9, C17, V1, V2, V4, V5, V6, V8 đến V13.

## Giả định

Chủ dự án vắng mặt, nên agent tự chọn các giả định sau.

- Chủ dự án hiện là một cá nhân. Chưa có doanh nghiệp hoặc hộ kinh doanh. Repo không có tài liệu nào nói khác.
- Bản live chỉ có dữ liệu demo và tài khoản của chủ dự án. Thử nghiệm thật chưa bắt đầu (`HUMAN_DECISIONS.md`, dòng 2).
- MONSPORT là "nền tảng thương mại điện tử trung gian". Lý do: chủ sân có tài khoản riêng để giới thiệu và cung cấp dịch vụ sân trên nền tảng (Luật 122/2025/QH15, Điều 3 khoản 4).
- MONSPORT có "chức năng đặt hàng trực tuyến". Lý do: người dùng gửi yêu cầu đặt sân, và chủ sân xác nhận trên nền tảng (Luật 122/2025/QH15, Điều 3 khoản 8). Luật sư cần xác nhận điểm này.
- Người dùng ở Việt Nam. App chỉ có tiếng Việt, giá VND và số điện thoại Việt Nam.

## Bảng kiểm

Ký hiệu: **Đạt**, **Một phần**, **Chưa đạt**, **KAD** (không áp dụng). Số nguồn [n] nằm ở mục "Nguồn".

### Tiêu chí chung

| # | Tiêu chí | Kết quả | Bằng chứng và căn cứ |
|---|---|---|---|
| C1 | Chính sách bảo mật | Một phần | Có `PRIVACY_NOTICE` (`packages/shared/src/account.ts:28`), chỉ hiện ở form đăng ký. Không có trang chính sách công khai. Cập nhật 03/12/2026 (F-043): đã có trang "Chính sách bảo mật" công khai, và `PRIVACY_NOTICE` nêu bên kiểm soát dữ liệu từ `OPERATOR_INFO`. Tên, địa chỉ và đầu mối khiếu nại còn "Đang cập nhật" cho tới khi có công ty. Bắt buộc theo [2] Điều 11 khoản 1 và [3] Điều 4, Điều 5 |
| C2 | Điều khoản sử dụng | Chưa đạt | Không có trang điều khoản hoặc quy chế hoạt động. Nền tảng phải công khai quyền và nghĩa vụ các bên, và người dùng đồng ý trước khi mở tài khoản ([2] Điều 11 khoản 1 điểm c, khoản 4) |
| C3 | Xin đồng ý trước khi thu thập dữ liệu | Một phần | Ô đồng ý không chọn sẵn: web `apps/web/src/features/auth/RegisterForm.tsx:84`, Google `GoogleComplete.tsx:168`, app `apps/mobile/src/features/auth/RegisterSheet.tsx:167`. API bắt buộc `consent: true` (`account.ts:56`). Lỗi: tài khoản nhân viên ghi `consentAt` khi chủ sân tạo, nhân viên chưa đồng ý (`apps/api/src/modules/staff/staff.service.ts:54`). Không lưu phiên bản thông báo đã đồng ý ([5] Điều 6 khoản 1, 2). Tài khoản chủ sân do admin tạo không có bước đồng ý. Khách gọi điện mà chủ sân nhập tên và số (`owner-bookings.service.ts:56`) không nhận thông báo nào. Một ô đồng ý gộp mọi mục đích; luật đòi đồng ý theo từng mục đích ([4] Điều 9 khoản 4). Form không hỏi tuổi; với trẻ em, người đại diện thực hiện quyền thay ([4] Điều 24 khoản 2) |
| C4 | GDPR khi có người dùng EU | KAD | GDPR áp dụng khi bên ngoài EU cung cấp dịch vụ cho người ở EU hoặc theo dõi hành vi tại EU ([10] Điều 3 khoản 2). MONSPORT không nhắm tới EU |
| C5 | CCPA khi có người dùng California | KAD | CCPA chỉ áp dụng cho doanh nghiệp có doanh thu trên 25 triệu USD, hoặc mua bán chia sẻ dữ liệu của từ 100.000 cư dân California, hoặc có từ 50% doanh thu từ bán dữ liệu [11] |
| C6 | Không thu dữ liệu thừa | Đạt | Chỉ lưu tên, số điện thoại, vai trò, trình độ, mã Google và email (intake V1, mục "Data"). `User.lastLoginAt` chỉ làm khi người dùng đồng ý (`HUMAN_DECISIONS.md`, dòng 10a). Không có GPS, ảnh giấy tờ hoặc dữ liệu thanh toán |
| C7 | Mã hóa dữ liệu người dùng | Đạt | Bản live chuyển HTTP sang HTTPS và gửi `strict-transport-security: max-age=31536000` (kiểm bằng `curl -I` ngày 03/12/2026). Mật khẩu băm argon2 (`apps/api/src/modules/auth/passwords.ts:2`). OTP, mã truy cập MCP và mã OAuth chỉ lưu bản băm (`otp.service.ts:23`, `access-tokens.service.ts:40`, `oauth-helpers.ts:39`). Cloud SQL mã hóa dữ liệu nghỉ theo mặc định của Google; agent chưa kiểm cấu hình. Yêu cầu ở [5] Điều 12 khoản 4 |
| C8 | Xóa tài khoản | Chưa đạt | Không có chức năng xóa tài khoản cho người dùng. Không có API admin để xóa. Admin chỉ khóa được (`apps/api/src/modules/admin/accounts.controller.ts:47`). `PRIVACY_NOTICE` không còn bảo "liên hệ admin" (F-043). Nó chỉ tới trang "Liên hệ và khiếu nại", nhưng kênh tiếp nhận chưa mở. Cũng thiếu cách rút lại đồng ý, hạn chế xử lý, sửa tên và số điện thoại ([4] Điều 4, Điều 10, Điều 13, Điều 14). Khi làm chức năng xóa, kiểm xung đột với nghĩa vụ giữ dữ liệu: nhật ký 12 tháng [9], dữ liệu hợp đồng 3 năm ([3] Điều 18) |
| C9 | Banner cookie khi theo dõi | KAD | App chỉ đặt cookie phiên `httpOnly` cho đăng nhập (`apps/api/src/modules/auth/auth-helpers.ts:17`). Không có công cụ phân tích hoặc quảng cáo. Font đã tự host bằng gói `@fontsource` (03/12/2026), nên Google không còn nhận địa chỉ IP người xem khi tải font. App còn ba cookie tạm của luồng Google (`google-auth.controller.ts:50`). Nếu MONSPORT bị xếp là mạng xã hội, phải cho người dùng từ chối cookie và chọn "không theo dõi" ([4] Điều 29 khoản 3, 4) |
| C10 | Tên app không trùng nhãn hiệu đã đăng ký | Một phần | Tìm web ngày 03/12/2026 không thấy doanh nghiệp Việt Nam dùng tên MONSPORT. Có thương hiệu nước ngoài "MonSport Equipment" và "Elis Monsport". Agent không tra được cơ sở dữ liệu của Cục Sở hữu trí tuệ (trang báo lỗi máy chủ) |
| C11 | Không chép thiết kế hay nội dung đối thủ | Một phần | Web theo mẫu tĩnh "Ra Sân" do chủ dự án đưa (`docs/vi/adr/2026/11/2026-11-14-0009-giao-dien-web-theo-mau-ra-san.md`). Repo không ghi nguồn gốc và quyền dùng của mẫu này. Web không dùng dữ liệu giả của mẫu |
| C12 | Giấy phép font, ảnh, icon | Đạt | Font Be Vietnam Pro và Big Shoulders Display của Google Fonts dùng giấy phép SIL Open Font License. Icon `lucide-react` dùng ISC. Icon app trong `apps/web/public` và `apps/mobile/public` không có ghi chú nguồn; agent giả định dự án tự làm |
| C13 | Kiểm giấy phép mã nguồn mở | Đạt | `pnpm licenses list --prod`: 180 gói. MIT 142, ISC 20, Apache-2.0 11, BSD-3-Clause 4, 0BSD 1, "MIT AND ISC" 1, MPL-2.0 1 (`web-push`, dùng nguyên bản). Không có GPL hoặc AGPL |
| C14 | Quy định hoàn tiền và hủy rõ ràng | Một phần | App chặn hủy booking muộn hơn 6 giờ trước giờ đá (intake V1, UC-6). V1 không thu tiền. Không có trang công khai về điều kiện đặt, đổi, hủy. Dịch vụ "đặt trước, dùng sau" phải công khai các điều kiện này ([3] Điều 15 khoản 2, Điều 16) |
| C15 | Hủy gói đăng ký dễ dàng | KAD | MONSPORT không bán gói đăng ký |
| C16 | Không có đánh giá hay lời chứng thực giả | Đạt | Web không hiện dữ liệu giả của mẫu (ADR 0009). Điểm uy tín lấy từ host chấm thật (BR-57) |
| C17 | Không có tuyên bố không chứng minh được | Một phần | Trang chủ không có số liệu quảng cáo hay lời "tốt nhất" (`apps/web/src/features/home/`). `PRIVACY_NOTICE` không còn hứa xóa tài khoản và "liên hệ admin" (F-043 bước 3). Nó ghi rõ app chưa có chức năng xóa và kênh tiếp nhận chưa mở |
| C18 | Ghi rõ nội dung do AI tạo | KAD | App không tạo nội dung bằng AI. Qua MCP, AI client của người dùng gửi yêu cầu đặt sân bằng tài khoản người dùng, và chủ sân vẫn xác nhận bằng tay (intake V2, mục W7). Reviewer nêu Luật Trí tuệ nhân tạo 134/2025/QH15; agent chưa đọc luật này, nên kết quả này cần kiểm lại |
| C19 | Lập công ty (checklist ghi "LLC") | Chưa đạt | Chủ quản nền tảng trung gian phải là pháp nhân ([1] Điều 14 khoản 2). "LLC" là loại hình của Mỹ. Ở Việt Nam, loại hình gần nhất là công ty TNHH |
| C20 | Hỏi luật sư trước khi mở rộng | Chưa đạt | Câu hỏi về Luật 91/2025 vẫn mở (`HUMAN_DECISIONS.md`, dòng 4). Chưa có ý kiến luật sư nào trong repo |

### Tiêu chí Việt Nam

| # | Tiêu chí | Kết quả | Bằng chứng và căn cứ |
|---|---|---|---|
| V1 | Đăng ký nền tảng với Bộ Công Thương | Chưa đạt | Nền tảng trung gian chỉ được vận hành sau khi Bộ Công Thương xác nhận đăng ký ([3] Điều 25 khoản 1). Nghĩa vụ này không phụ thuộc thanh toán trực tuyến. Hồ sơ gồm tờ khai, đề án hoạt động và mẫu hợp đồng với người bán ([3] Điều 27). Điều kiện: có nhân sự chuyên trách và đề án ([3] Điều 26). Từ 01/01/2027, nền tảng phải xác thực điện tử danh tính người bán ([3] Điều 52 khoản 2). Luật Bảo vệ quyền lợi người tiêu dùng cũng đòi xác thực danh tính người bán ([8] Điều 39 khoản 3 điểm m). Nền tảng phải cho người bán tải dữ liệu hợp đồng trong 3 năm ([3] Điều 18) |
| V2 | Thông báo và đồng ý theo Luật 91/2025 và Nghị định 356/2025 | Một phần | Đồng ý chỉ có hiệu lực khi người dùng biết bên kiểm soát dữ liệu ([4] Điều 9 khoản 2 điểm b). Thông báo chỉ ghi "MONSPORT", không có tên pháp lý và địa chỉ. Bên kiểm soát phải lưu bằng chứng đồng ý: ai, khi nào, nội dung gì ([5] Điều 6). App lưu `consentAt` nhưng không lưu nội dung. Thiếu hai nghĩa vụ khác: báo vi phạm dữ liệu cho Bộ Công an trong 72 giờ ([4] Điều 23), và hợp đồng nêu rõ trách nhiệm với bên xử lý như Google Cloud và nhà cung cấp SMS ([4] Điều 37 khoản 1 điểm a; [5] Điều 12 khoản 2) |
| V3 | Bộ phận hoặc nhân sự bảo vệ dữ liệu cá nhân | KAD | Nghĩa vụ này chỉ đặt cho "cơ quan, tổ chức" ([4] Điều 33 khoản 2), nên cá nhân chưa phải làm. Sau khi lập công ty: hộ kinh doanh và doanh nghiệp siêu nhỏ được miễn. Doanh nghiệp nhỏ và khởi nghiệp được chọn trong 5 năm. Ngoại lệ: kinh doanh dịch vụ xử lý dữ liệu, xử lý dữ liệu nhạy cảm, hoặc tích lũy từ 100.000 chủ thể ([4] Điều 38 khoản 2, 3; [5] Điều 41). Thời hạn 5 năm tính từ 01/01/2026 |
| V4 | Đánh giá tác động xử lý dữ liệu cá nhân | Chưa đạt | Bên kiểm soát dữ liệu gồm cả cá nhân ([4] Điều 2 khoản 7). Phải nộp hồ sơ trong 60 ngày kể từ lần xử lý đầu ([4] Điều 21 khoản 1). Miễn trừ chỉ dành cho hộ kinh doanh và doanh nghiệp, không cho cá nhân ([4] Điều 38). Sau khi lập công ty nhỏ, việc này thành tùy chọn tới 01/01/2031 |
| V5 | Đánh giá tác động chuyển dữ liệu ra nước ngoài | Chưa đạt | Dữ liệu nằm trên Google Cloud tại Singapore (`PRIVACY_NOTICE`, `docs/vi/van-hanh/2026/10/2026-10-17-deploy-gcp.md`). Đây là chuyển dữ liệu xuyên biên giới ([5] Điều 17 khoản 1 điểm a). Phải nộp hồ sơ cho Bộ Công an trong 60 ngày kể từ lần chuyển đầu ([4] Điều 20 khoản 2). Luật không miễn nghĩa vụ này cho doanh nghiệp nhỏ. Các luồng khác cũng ra nước ngoài: đăng nhập Google, Web Push qua máy chủ của Google, Apple, Mozilla (`packages/shared/src/push.ts:3`), MCP gửi dữ liệu tới AI client như claude.ai |
| V6 | Giấy phép mạng xã hội (Nghị định 147/2024) | Một phần | Định nghĩa mạng xã hội rất rộng: dịch vụ cho người dùng "cung cấp, trao đổi, tương tác, chia sẻ thông tin với nhau" ([7] Điều 3 khoản 25). Phòng chờ cho người dùng đăng trận và người khác vào trận. Nguồn chưa đủ để kết luận phòng chờ là mạng xã hội. Nếu là mạng xã hội dưới 1.000 người dùng thường xuyên mỗi tháng, pháp nhân cần giấy xác nhận thông báo ([7] Điều 24). Ngưỡng "lớn" là từ 10.000 lượt truy cập mỗi tháng hoặc trên 1.000 người dùng thường xuyên; mạng xã hội lớn cần giấy phép. Intake V1 ước 9.000 request mỗi ngày khi thử nghiệm, nên dễ vượt ngưỡng. Lập luận ngược: trang dịch vụ chuyên ngành theo luật chuyên ngành ([7] Điều 24 khoản 4), ở đây là luật thương mại điện tử. Chức năng "trò chuyện" của mẫu web sẽ làm rủi ro rõ hơn |
| V7 | Đăng ký nhãn hiệu tại Cục Sở hữu trí tuệ | Chưa đạt | Chưa có đơn đăng ký nhãn hiệu MONSPORT. Việt Nam xét đơn theo nguyên tắc nộp đơn đầu tiên [12] |
| V8 | Hóa đơn điện tử và thuế khi có doanh thu | Chưa đạt | V1 không thu tiền, nên chưa cần hóa đơn. Nhưng nền tảng thương mại điện tử không có chức năng thanh toán vẫn có thể phải cung cấp thông tin người bán và doanh thu cho cơ quan thuế ([15]; Nghị định 91/2022/NĐ-CP). Agent chỉ đọc trích đoạn [15], chưa đọc Nghị định 91/2022. Cần chuyên gia thuế xác nhận |
| V9 | Xác thực tài khoản bằng số điện thoại (Luật An ninh mạng 2025, Nghị định 333/2026) | Chưa đạt | Doanh nghiệp phải xác thực tài khoản bằng số di động Việt Nam khi đăng ký. Chỉ tài khoản đã xác thực mới được đăng và tương tác ([9] Điều 16). Đăng ký bằng số và mật khẩu không có OTP (`HUMAN_DECISIONS.md`, dòng 45). Tài khoản Google đã xác minh số bằng OTP (dòng 7). Tài khoản chủ sân và nhân viên cũng chưa xác minh số. Điều 16 còn đòi: cung cấp thông tin cho Bộ Công an trong 24 giờ (khẩn cấp 3 giờ), gỡ thông tin vi phạm trong 24 giờ, và khóa tạm thời có thời hạn. Admin hiện chỉ khóa vô thời hạn (`accounts.controller.ts:47`) |
| V10 | Nhật ký hệ thống 12 tháng (Nghị định 333/2026) | Chưa đạt | Nhật ký phải có tài khoản, giờ đăng nhập, đăng xuất, IP, cổng nguồn, và truy xuất được ít nhất 12 tháng ([9] Điều 16). Nhật ký cũng phải có "nhật ký xử lý thông tin được đăng tải". Code không ghi nhật ký đăng nhập. `POST /api/auth/logout` không đọc phiên, nên không biết tài khoản nào đăng xuất (`auth.controller.ts:73`). Cổng nguồn phải lấy từ hạ tầng Cloud Run. Cloud Logging giữ log 30 ngày theo mặc định của Google; agent chưa kiểm cấu hình |
| V11 | Lưu dữ liệu tại Việt Nam (Luật An ninh mạng 2025) | Chưa đạt | Doanh nghiệp trong nước thu thập dữ liệu người dùng phải lưu dữ liệu này tại Việt Nam ([6] Điều 25 khoản 3). Theo tóm tắt của Nghị định 333/2026 Điều 19, nghĩa vụ này không có điều kiện với doanh nghiệp trong nước [13]. Theo tóm tắt đó, dữ liệu phải lưu gồm thông tin cá nhân và dữ liệu người dùng tạo ra (tên tài khoản, thời gian dùng, email, IP, số điện thoại), tối thiểu 24 tháng. Agent chưa đọc toàn văn Điều 19. Dữ liệu hiện ở Singapore. Nghĩa vụ phát sinh khi chủ dự án lập doanh nghiệp |
| V12 | Giấy phép Ngân hàng Nhà nước (thanh toán, ví, cho vay) | KAD | V1 không thu tiền. W6 chưa bắt đầu (`HUMAN_DECISIONS.md`, dòng 54). Dịch vụ trung gian thanh toán cần giấy phép theo [14]. Trước W6, dùng một đơn vị trung gian thanh toán đã có giấy phép. Nếu nền tảng giữ tiền của chủ sân, hợp đồng điện tử phải quy định giữ tiền, đối soát, thanh toán và rút tiền ([3] Điều 26 khoản 2 điểm b) |
| V13 | Khiếu nại, quy chế và đánh giá theo Luật Bảo vệ quyền lợi người tiêu dùng 2023 | Một phần | Nền tảng số trung gian phải công bố đầu mối liên hệ, quy chế hoạt động, đầu mối khiếu nại. Nền tảng cũng phải cho người tiêu dùng đánh giá người bán ([8] Điều 39 khoản 3). Nền tảng còn phải cho người tiêu dùng tải và in chứng từ giao dịch (điểm h), giữ tài khoản báo cáo trực tuyến (điểm l), và xác thực danh tính người bán (điểm m). Trước khi giao kết, phải cho người tiêu dùng biết mã số doanh nghiệp hoặc mã số thuế, giá, phí và điều kiện hủy ([8] Điều 37 khoản 1). App có quy định hủy và thông báo, nhưng không có kênh khiếu nại, quy chế hay đánh giá đơn vị. Nội dung tối thiểu của kênh khiếu nại ở [3] Điều 7 |

Tiêu chí "lập công ty" của phần Việt Nam trùng C19, nên bảng chỉ tính một lần.

## Điểm sai hoặc cũ trong checklist

1. **"Thông báo Bộ Công Thương theo Nghị định 52/2013" đã cũ.** Nghị định 52/2013 và 85/2021 hết hiệu lực từ 01/07/2026 [3, Điều 52]. Quy định hiện hành là Luật Thương mại điện tử 122/2025/QH15 [1] và Nghị định 248/2026/NĐ-CP [3].
2. **"Khi có thanh toán trực tuyến" là sai.** Nền tảng trung gian phải đăng ký, không chỉ thông báo, dù không thu tiền ([1] Điều 14 khoản 2). Chỉ nền tảng tự bán hàng mới thông báo ([1] Điều 14 khoản 1).
3. **Nghị định 13/2023 đã hết hiệu lực** từ 01/01/2026. Nghị định 356/2025/NĐ-CP thay nó ([5] Điều 42).
4. **Luật 91/2025/QH15 có hiệu lực từ 01/01/2026** ([4] Điều 38). Nghị định hướng dẫn là Nghị định 356/2025/NĐ-CP.
5. **Luật An toàn thông tin mạng 2015 và Luật An ninh mạng 2018 đã hết hiệu lực** từ 01/07/2026. Luật An ninh mạng 116/2025/QH15 thay cả hai ([6] Điều 44). Nghị định hướng dẫn là Nghị định 333/2026/NĐ-CP, hiệu lực từ 19/08/2026 [9].
6. **"GDPR nếu có người dùng EU" không chính xác.** GDPR áp dụng khi cung cấp dịch vụ cho người ở EU hoặc theo dõi hành vi tại EU. Một vài người dùng EU tự tìm đến không đủ ([10] Điều 3 khoản 2).
7. **"CCPA nếu có người dùng California" là sai.** CCPA có ngưỡng doanh thu và số người [11].
8. **"Lập LLC" là khái niệm của Mỹ.** Ở đây pháp nhân là điều kiện bắt buộc, không chỉ là lời khuyên ([1] Điều 14 khoản 2).
9. **"Banner cookie khi theo dõi" đúng một phần.** Luật 91/2025 đòi mạng xã hội và dịch vụ truyền thông trực tuyến cho người dùng từ chối cookie và chọn "không theo dõi" ([4] Điều 29 khoản 3, 4). Với dịch vụ khác, agent không thấy quy định riêng. Dữ liệu theo dõi hành vi trên mạng là dữ liệu nhạy cảm ([5] Điều 4 khoản 1 điểm l).
10. **Checklist thiếu nhiều nghĩa vụ lớn**: xác thực tài khoản bằng số di động [9], lưu dữ liệu tại Việt Nam [6], đánh giá tác động xử lý và chuyển dữ liệu [4], báo vi phạm trong 72 giờ [4], và xác thực danh tính người bán [3, 8].

## Lỗ hổng theo mức rủi ro

1. **Không có pháp nhân và chưa đăng ký nền tảng với Bộ Công Thương** (C19, V1). Vận hành nền tảng trung gian khi chưa đăng ký là vi phạm [1, 3]. Chặn thử nghiệm thật.
2. **Đăng ký không xác thực số điện thoại, không có nhật ký đăng nhập 12 tháng, không xác thực danh tính chủ sân** (V1, V9, V10). Vi phạm Nghị định 333/2026 khi có doanh nghiệp [9]. Xác thực người bán bắt buộc từ 01/01/2027 [3].
3. **Dữ liệu ở Singapore, chưa có hồ sơ đánh giá tác động** (V4, V5, V11). Cần hồ sơ xử lý và hồ sơ chuyển dữ liệu ra nước ngoài, mỗi hồ sơ trong 60 ngày [4]. Khi có doanh nghiệp, Luật An ninh mạng 2025 đòi lưu tại Việt Nam [6]. Đổi nơi lưu tốn kém, nên cần quyết định sớm.
4. **Thiếu trang công khai: điều khoản, quy chế, chính sách bảo mật, kênh khiếu nại** (C1, C2, C14, V13). Bắt buộc theo [2] Điều 11, [3] Điều 4 đến 7, 15, 16 và [8] Điều 39.
5. **Thiếu chức năng xóa tài khoản và kênh thực hiện quyền dữ liệu; đồng ý của nhân viên bị ghi sai; thông báo hứa điều chưa có** (C3, C8, C17, V2). Vi phạm [4] Điều 4, Điều 9, Điều 14 và [5] Điều 6.
6. **Câu hỏi mạng xã hội chưa có kết luận** (V6). Hỏi luật sư trước khi thêm trò chuyện hoặc bình luận.
7. **Chưa đăng ký nhãn hiệu, chưa rõ nguồn mẫu "Ra Sân"** (C10, C11, V7).
8. **Font tải từ Google** (C9). Đã sửa: font tự host từ 03/12/2026.

## Việc agent làm được trong code

Mỗi dòng là tên brief đề xuất. Agent viết brief theo `docs/vi/briefs/` và làm theo thứ tự này. Các brief đổi dữ liệu cá nhân dùng model mạnh nhất và skill `rule-review` (`AGENTS.md`, "Autonomy").

1. **F-043: Trang điều khoản, quy chế và chính sách bảo mật công khai.** Thêm trang công khai theo [3] Điều 4 đến 7, 15, 16. Thêm liên kết ở chân trang và ở ô đồng ý. Văn bản pháp lý cuối cùng chờ luật sư (dòng 4).
2. **F-044: Lưu bằng chứng đồng ý theo phiên bản.** Lưu mã phiên bản thông báo cùng `consentAt`. Bỏ `consentAt` khi chủ sân tạo nhân viên. Nhân viên đồng ý ở lần đăng nhập đầu.
3. **F-045: Người dùng tự xóa tài khoản và tải dữ liệu của mình.** Làm đúng quy tắc xóa của intake V1, mục "Data".
4. **F-046: Kênh phản ánh và khiếu nại trong app.** Có một form trực tuyến, thời hạn phản hồi, và trang admin xử lý ([3] Điều 7).
5. **F-047: Nhật ký đăng nhập và nhật ký nội dung 12 tháng.** Ghi tài khoản, giờ đăng nhập, đăng xuất, IP, cổng nguồn, và thao tác đăng trận ([9] Điều 16). Ghi thêm vào chính sách bảo mật.
6. **F-048: OTP bắt buộc khi đăng ký bằng số điện thoại.** Áp dụng cả tài khoản chủ sân và nhân viên. Code OTP đã có từ F-004. Cần nhà cung cấp SMS (dòng 11).
7. **F-049: Người dùng đánh giá đơn vị sau booking.** Theo [8] Điều 39 khoản 3 điểm d.
8. **F-050: Khóa tài khoản có thời hạn và gỡ trận vi phạm.** Theo [9] Điều 16.
9. **chore: Tự lưu font trên máy chủ.** Đã xong (03/12/2026).

## Việc chỉ chủ dự án làm được

Các việc này nằm ở `HUMAN_DECISIONS.md`, dòng 82 đến 88.

1. **Lập pháp nhân** (công ty TNHH hoặc loại hình khác). Đây là điều kiện để đăng ký nền tảng [1].
2. **Đăng ký nền tảng thương mại điện tử trung gian với Bộ Công Thương** trước thử nghiệm thật [3]. Cần đề án hoạt động, mẫu hợp đồng với chủ sân, và nhân sự chuyên trách.
3. **Chọn nơi lưu dữ liệu và nộp hồ sơ đánh giá tác động.** Khi còn là cá nhân, giữ Singapore được nếu nộp hồ sơ chuyển dữ liệu [4]. Khi đã là doanh nghiệp, Luật An ninh mạng 2025 đòi lưu tại Việt Nam [6]. Vì vậy, chuyển máy chủ về Việt Nam là phương án an toàn. Quyết định này cần ADR.
4. **Ký hợp đồng xử lý dữ liệu** với Google Cloud và nhà cung cấp SMS, và lập quy trình báo vi phạm trong 72 giờ [4].
5. **Tra và nộp đơn nhãn hiệu MONSPORT** tại Cục Sở hữu trí tuệ (wipopublish.ipvietnam.gov.vn).
6. **Thuê luật sư và chuyên gia thuế** để trả lời dòng 4, câu hỏi mạng xã hội (V6), nghĩa vụ lưu dữ liệu (V11), nghĩa vụ thuế (V8), Luật Trí tuệ nhân tạo (C18), và duyệt văn bản điều khoản và chính sách.
7. **Xác nhận nguồn và quyền dùng của mẫu "Ra Sân".**
8. **Trước W6**: chọn đơn vị trung gian thanh toán có giấy phép, và đăng ký hóa đơn điện tử khi có doanh thu.

## Nguồn

Agent đọc toàn văn các văn bản [1] đến [8] và [10]. Nguồn [9] là bài của Cổng Thông tin điện tử Chính phủ tóm tắt Nghị định 333/2026. Nguồn [12] và [13] là bài phân tích, không phải văn bản luật. Nguồn [15] agent chỉ đọc trích đoạn. Nguyên tắc nộp đơn đầu tiên nằm ở Điều 90 Luật Sở hữu trí tuệ 50/2005/QH11; agent chưa đọc văn bản gốc.

1. Luật Thương mại điện tử số 122/2025/QH15, hiệu lực 01/07/2026. https://thuvienphapluat.vn/van-ban/Thuong-mai/Luat-Thuong-mai-dien-tu-2025-so-122-2025-QH15-662035.aspx và https://vanban.chinhphu.vn/?pageid=27160&docid=216503
2. Như [1], Điều 11 (nội dung công khai trên nền tảng).
3. Nghị định 248/2026/NĐ-CP quy định chi tiết Luật Thương mại điện tử, hiệu lực 01/07/2026. https://thuvienphapluat.vn/van-ban/Thuong-mai/Nghi-dinh-248-2026-ND-CP-huong-dan-Luat-Thuong-mai-dien-tu-713280.aspx và https://vanban.chinhphu.vn/?pageid=27160&docid=218747
4. Luật Bảo vệ dữ liệu cá nhân số 91/2025/QH15, hiệu lực 01/01/2026. https://thuvienphapluat.vn/van-ban/Bo-may-hanh-chinh/Luat-Bao-ve-du-lieu-ca-nhan-2025-so-91-2025-QH15-625628.aspx
5. Nghị định 356/2025/NĐ-CP hướng dẫn Luật Bảo vệ dữ liệu cá nhân, hiệu lực 01/01/2026. https://thuvienphapluat.vn/van-ban/Cong-nghe-thong-tin/Decree-356-2025-ND-CP-elaborating-on-certain-articles-of-Law-on-personal-data-protection-689146.aspx
6. Luật An ninh mạng số 116/2025/QH15, hiệu lực 01/07/2026. https://thuvienphapluat.vn/van-ban/Cong-nghe-thong-tin/Luat-An-ninh-mang-2025-so-116-2025-QH15-666020.aspx và https://vanban.chinhphu.vn/?pageid=27160&docid=216499
7. Nghị định 147/2024/NĐ-CP quản lý, cung cấp, sử dụng dịch vụ Internet và thông tin trên mạng, hiệu lực 25/12/2024. https://thuvienphapluat.vn/van-ban/Cong-nghe-thong-tin/Nghi-dinh-147-2024-ND-CP-quan-ly-cung-cap-su-dung-dich-vu-Internet-thong-tin-tren-mang-480755.aspx và https://vanban.chinhphu.vn/?pageid=27160&docid=211654
8. Luật Bảo vệ quyền lợi người tiêu dùng số 19/2023/QH15, hiệu lực 01/07/2024. https://thuvienphapluat.vn/van-ban/Thuong-mai/Luat-Bao-ve-quyen-loi-nguoi-tieu-dung-2023-19-2023-QH15-500102.aspx
9. Nghị định 333/2026/NĐ-CP quy định chi tiết Luật An ninh mạng, hiệu lực 19/08/2026. Văn bản: https://vanban.chinhphu.vn/?pageid=27160&docid=219244. Tóm tắt Điều 16: https://vpcp.chinhphu.vn/quy-dinh-ve-hoat-dong-bao-dam-an-ninh-thong-tin-mang-cua-doanh-nghiep-102260821172801034.htm
10. GDPR, Điều 3. https://gdpr-info.eu/art-3-gdpr/
11. California Consumer Privacy Act, trang của Bộ Tư pháp California. https://oag.ca.gov/privacy/ccpa
12. Nguyên tắc nộp đơn đầu tiên đối với nhãn hiệu (bài phân tích). https://thuvienphapluat.vn/phap-luat/nguyen-tac-nop-don-dau-tien-doi-voi-don-dang-ky-nhan-hieu-la-gi-danh-gia-nguyen-tac-nop-don-dau-tie-936491-267489.html
13. Nghị định 333/2026/NĐ-CP về lưu dữ liệu tại Việt Nam (bài phân tích). https://luatvietnam.vn/linh-vuc-khac/nghi-dinh-333-2026-nd-cp-quy-dinh-viec-luu-tru-du-lieu-tai-viet-nam-ra-sao-883-114886-article.html
14. Nghị định 52/2024/NĐ-CP về thanh toán không dùng tiền mặt. https://thuvienphapluat.vn/van-ban/Tien-te-Ngan-hang/Nghi-dinh-52-2024-ND-CP-thanh-toan-khong-dung-tien-mat-427855.aspx. Agent chỉ đọc tên văn bản, chưa đọc nội dung.
15. Nghị định 117/2025/NĐ-CP về quản lý thuế với hoạt động kinh doanh trên nền tảng thương mại điện tử. https://thuvienphapluat.vn/van-ban/Thuong-mai/Nghi-dinh-117-2025-ND-CP-quan-ly-thue-hoat-dong-kinh-doanh-tren-nen-tang-thuong-mai-dien-tu-641913.aspx và https://vanban.chinhphu.vn/?pageid=27160&docid=213883

## Việc chưa kiểm

- Luật Trí tuệ nhân tạo 134/2025/QH15 và nghĩa vụ ghi nhãn nội dung AI.
- Nghị định 91/2022/NĐ-CP và Nghị định 117/2025/NĐ-CP về nghĩa vụ thuế của nền tảng.
- Toàn văn Nghị định 333/2026, Điều 19 (lưu dữ liệu tại Việt Nam).
- Cơ sở dữ liệu nhãn hiệu của Cục Sở hữu trí tuệ.
- Cấu hình mã hóa của Cloud SQL và thời gian giữ log của Cloud Logging trong dự án.
- Mức phạt cụ thể cho từng vi phạm. Luật 91/2025 đặt mức phạt tối đa 3 tỷ đồng cho tổ chức với phần lớn vi phạm ([4] Điều 8 khoản 5).
