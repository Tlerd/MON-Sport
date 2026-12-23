---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/briefs/2026/11/2026-11-14-F-033-giao-dien-web-moi.md sha256:4bbfac67dd7a. Edit the English file, then run pnpm docs:vi. -->

# F-033: Giao diện web mới theo mẫu "Ra Sân"

Trạng thái: đã duyệt
Nguồn:

- Người dùng, 14/11/2026: "remove all of the old interface, use this new interface (web only), for features not yet built show coming soon when clicking a button, if any process in the project is missing then add it yourself". <!-- lint-ok -->
- Mẫu thiết kế: `docs/en/design/2026/11/2026-11-14-web-ui-v3/` (`index.html`, `styles.css`, `app.js`, `data.js`).
- `docs/en/adr/2026/11/2026-11-14-0009-giao-dien-web-theo-mau-ra-san.md`: mẫu thiết kế là nguồn cho giao diện web, và quy tắc "Coming soon".
- Tài liệu yêu cầu `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`: bảng "Terms", UC-2 (câu "App coming soon..."), "Quality" (web vẫn dùng được ở chiều rộng màn hình 390px).

## Mục tiêu

Người dùng, chủ sân, nhân viên và quản trị viên sử dụng web với khung, màu sắc, kiểu chữ và bố cục của mẫu thiết kế. Mọi tính năng hiện có tiếp tục hoạt động như trước. Mỗi nút trong mẫu chưa có tính năng thật sẽ hiển thị "Coming soon".

## Ngoài phạm vi

| Ngoài phạm vi | Lý do nằm ngoài phạm vi | Khi nào quay lại |
|---|---|---|
| `apps/mobile` | Người dùng nói "web only". Ứng dụng giữ `DESIGN.md` | Khi người dùng yêu cầu |
| Thay đổi API, schema, `packages/shared`, quy tắc nghiệp vụ | Brief này chỉ thay đổi màn hình | Chưa có kế hoạch |
| Xây dựng tính năng mới từ mẫu thiết kế. Người chơi: đội, trận đấu giữa các đội, trò chuyện, mời chơi, chia sẻ, sửa hồ sơ, tìm kiếm toàn trang. Chủ sân: khóa khung giờ, bật/tắt sân, đăng ký cơ sở mới. Quản trị viên: báo cáo vi phạm, bật/tắt môn thể thao. Cơ sở: đánh giá và khoảng cách | Chưa có trong tài liệu yêu cầu | Khi tài liệu yêu cầu và brief của từng tính năng được duyệt |
| Chuyển đổi vai trò trong menu tài khoản | Mẫu thiết kế dùng để xem trước. Vai trò thật lấy từ tài khoản | Chưa có kế hoạch |

## Quy tắc chung

1. Bố cục, lớp CSS và token lấy từ `docs/en/design/2026/11/2026-11-14-web-ui-v3/styles.css` và `app.js`. Tệp `apps/web/src/app/styles.css` cũ bị xóa hoàn toàn và viết lại từ `styles.css` của mẫu thiết kế. Không còn lớp nào từ giao diện cũ trong `apps/web/src`, ngoại trừ các lớp được liệt kê trong "Các lớp giữ lại".
2. Các token nằm trong `apps/web/src/app/theme.css` (sao chép từ `:root` của mẫu thiết kế). Các component không viết mã màu thô.
3. Tên sản phẩm là MONSPORT. Logo là quả bóng màu `--lime` và chữ "MONSPORT" bằng họ phông chữ hiển thị.
4. Dùng các thuật ngữ từ tài liệu yêu cầu: "match" (không dùng "kèo"), "venue" (không dùng "cụm sân"), "court", "host", "lobby". Giữ nguyên văn bản của mọi nút, tiêu đề và thông báo hiện có, trừ khi bảng "Màn hình" quy định khác.
5. Không hiển thị dữ liệu mẫu từ mẫu thiết kế. Một khối chưa có dữ liệu thật hiển thị trạng thái trống "Coming soon". Một nút chưa có tính năng thật gọi `comingSoon()`: thông báo nổi "Coming soon", không đổi route, không gọi API.
6. Không có dòng "Sample interface, mock data" và không có tên mô hình trong sản phẩm.
7. Bố cục đáp ứng theo chiều rộng tuân theo `docs/en/design/2026/11/2026-11-14-web-responsive.md`, không theo các quy tắc `@media` của mẫu thiết kế và không theo `DESIGN.md`. Các trang không cuộn ngang từ 360px trở lên. Xóa `min-width: 720px` khỏi mẫu thiết kế.
8. Biểu tượng giao diện dùng `lucide-react` như hiện tại. Biểu tượng môn thể thao và hình minh họa sân (`courtArt`) được sao chép từ `app.js` vào các component React.
9. Giữ tiêu điểm bàn phím hiển thị rõ, `prefers-reduced-motion` và các nhãn `aria` hiện có.

## Màn hình

Các route hiện có giữ nguyên. Các route mới được đánh dấu "(mới)".

| Vai trò | Route | Màn hình mẫu | Nội dung thật | "Coming soon" |
|---|---|---|---|---|
| Mọi vai trò | shell | `topbar` | Logo dẫn về route trang chủ của vai trò. Chuông là `Notifications` (không có đối với nhân viên). Menu tài khoản (`pop`): tên, vai trò, `GoogleAccountActions` (người dùng), "Hồ sơ" (người dùng), "Đăng xuất". Khách thấy liên kết "Đăng nhập" (thẻ `a`). Tên người dùng luôn hiển thị trên thanh trên cùng ở mọi kích thước màn hình, bên trong `.who .name` | — |
| Khách, người dùng | shell | các tab `topbar` | "Trang chủ" `/`, "Vào trận" `/phong-cho`, "Sân" `/san`, "Đội" `/doi`, "Lịch của tôi" `/lich-cua-toi`. Nút "Tạo trận": người dùng đi tới `/lich-cua-toi`, khách đi tới `/dang-nhap` (trận mở từ một lượt đặt sân). Ô tìm kiếm: nhấn Enter mở `/san?q=<text>`, và `/san` điền ô tìm kiếm theo tên cơ sở (F-010) từ `q` | Nút "Tin nhắn" |
| Khách, người dùng | `/` | `home` (3 cột) | Cột trái: thẻ tên dẫn tới `/ho-so` (khách thấy liên kết "Đăng nhập"), các liên kết "Lịch của tôi", "Vào trận", "Tìm sân". Giữa: hộp tạo trận, thẻ chọn môn thể thao, danh sách trận đang mở từ `GET /api/matches` dạng thẻ cuống vé. Nhấp vào thẻ dẫn tới `/phong-cho?tran=<id>`. Cột phải: "Sân sắp tới" (các lượt đặt sân sắp tới của người dùng, tối đa 2), "Cơ sở" (3 cơ sở đầu tiên từ `GET /api/venues`, dẫn tới `/san/<id>`). Xử lý `?google=` và `?google_error=` vẫn ở `/` | "Tạo trận đội", bộ lọc "Trận đội", "Đội của tôi", "Thành tích", khối "Người chơi quen" |
| Khách, người dùng | `/phong-cho` | `matchesPage` (danh sách và chi tiết) | `Lobby` với các thẻ `mc compact`, khung `detail` (hero, `facts`, người chơi, hàng đợi F-028, điểm uy tín F-032, trình độ F-029). `?tran=<id>` mở chi tiết của trận đó | Bộ lọc "Trận đội", khối "Trò chuyện trận", "Chia sẻ trận" |
| Khách, người dùng | `/san` (mới) | `venuesPage` | Lưới thẻ cơ sở từ `GET /api/venues`: hình minh họa sân, biểu tượng môn thể thao, tên, địa chỉ, số lượng sân, giá thấp nhất. Phần tìm kiếm theo tên cơ sở (F-010) và "Khung giờ trống" (F-008) của `VenueBrowser` nằm tại đây, kèm câu UC-2 đầy đủ. Mọi màn hình hiển thị khung giờ trống đều hiển thị câu UC-2 đầy đủ, một lần | — |
| Khách, người dùng | `/san/:id` | `venuePage` | Tiêu đề cơ sở, dải ngày, `CourtPicker` (từ 2026-12-22: thẻ chọn thời lượng và buổi, một thẻ cho mỗi sân, các nút giờ bắt đầu kèm giá; `SlotGrid` giữ ở lịch của chủ sân), khối tóm tắt bên phải gồm giá, "Gọi chủ sân", câu UC-2 đầy đủ và nút gửi yêu cầu | — |
| Khách, người dùng | `/doi` (mới) | `teamsPage` | Tiêu đề "Đội" | Toàn bộ trang: trạng thái trống "Coming soon". Nút "Tạo đội mới" |
| Người dùng | `/lich-cua-toi` | `schedulePage` | Hai tab "Sắp tới" và "Trận đã tham gia" dạng `seg`. `MyBookings` (mở trận, hủy, đánh giá) và `JoinedMatches` | — |
| Người dùng | `/ho-so` (mới) | `profilePage` | Tên và số điện thoại của chính người dùng, trình độ nếu có trong phiên | "Sửa hồ sơ", các ô chỉ số, "Trận gần đây" |
| Khách | `/dang-nhap` | `card` căn giữa | `AuthPanel` và các màn hình Google | — |
| Chủ sân, nhân viên | shell | `dash` | Thanh bên: "Tổng quan" (chỉ chủ sân), "Yêu cầu" (kèm số lượng), "Lịch sân", "Doanh thu" (chỉ chủ sân), "Cơ sở và giá" (chỉ chủ sân). Thanh trên cùng có nhãn "Cổng chủ sân" | — |
| Chủ sân | `/chu-san/tong-quan` (mới) | `ownerOverview` | Hai lệnh gọi: `GET /api/owner/bookings?status=PENDING` và `GET /api/owner/bookings?status=CONFIRMED` (không có `status`, API chỉ trả về `PENDING`). Ô "Yêu cầu chờ duyệt" đếm kết quả lệnh gọi thứ nhất. Ô "Lượt đặt hôm nay" đếm các lượt đặt từ lệnh gọi thứ hai có `vnDateString(startAt) === vnDateString(now)`, 3 yêu cầu chờ duyệt có giờ bắt đầu sớm nhất kèm liên kết tới `/chu-san/yeu-cau`. Không hiển thị số tiền trên màn hình này | Biểu đồ "Doanh thu 7 ngày", ô "Tỷ lệ lấp đầy giờ cao điểm", "Lịch hôm nay" |
| Chủ sân, nhân viên | `/chu-san/yeu-cau` | `ownerRequests` | `OwnerRequests` và `PhoneBookings` dạng các hàng `req` | — |
| Chủ sân, nhân viên | `/chu-san/lich` | `ownerCalendar` | `SchedulePage` (lịch, nhập lượt đặt qua điện thoại, lượt đặt định kỳ) | Không thêm khóa khung giờ |
| Chủ sân | `/chu-san/don-vi` | `ownerCourts` | `MyVenues` dạng `ov` và `tbl`, `StaffSection` | "Đăng ký cơ sở mới" |
| Chủ sân | `/chu-san/doanh-thu` | `ownerRevenue` | `FinancialDashboard` dạng `tiles` | — |
| Quản trị viên | shell | `dash` | Thanh bên: "Tổng quan" `/admin`, "Tài khoản và cơ sở" `/admin/tai-khoan` (mới), "Báo cáo vi phạm" `/admin/bao-cao` (mới), "Môn thể thao" `/admin/mon` (mới). Thanh trên cùng có nhãn "Cổng quản trị" | — |
| Quản trị viên | `/admin` | `adminOverview` | `AdminStats` ("Chỉ số toàn trang") dạng `tiles` và `tbl` | — |
| Quản trị viên | `/admin/tai-khoan` | `adminUsers`, `adminVenues` | Mục chủ sân, khóa tài khoản và cơ sở của `AdminPanel` | — |
| Quản trị viên | `/admin/bao-cao`, `/admin/mon` | `adminReports`, `adminSports` | Tiêu đề trang | Toàn bộ trang: trạng thái trống "Coming soon" |

Route trang chủ sau khi đăng nhập: người dùng `/`, chủ sân `/chu-san/tong-quan` (dòng 66, chốt ngày 14/11/2026), nhân viên `/chu-san/lich`, quản trị viên `/admin`.

## Tiêu chí nghiệm thu

Mỗi tiêu chí có một bài kiểm thử. Tên bài kiểm thử bắt đầu bằng nhãn, ví dụ `AC-1`.

| Nhãn | Cho trước | Khi | Thì |
|---|---|---|---|
| AC-1 | Một màn hình bên trong `ToastProvider` | Mã gọi `comingSoon()` | Vùng `role="status"` hiển thị chính xác văn bản "Coming soon". Sau 3400 ms, văn bản biến mất. Kiểm thử: `apps/web/src/components/Toast.test.tsx` (mới) |
| AC-2 | Khách mở `/` | Thanh trên cùng hiển thị | Có các liên kết "Trang chủ" (`/`), "Vào trận" (`/phong-cho`), "Sân" (`/san`), "Đội" (`/doi`), "Lịch của tôi" (`/lich-cua-toi`), và chữ "MONSPORT". Kiểm thử: `apps/web/src/app/App.test.tsx` |
| AC-3 | Người dùng mở `/` | Người dùng nhấp "Tin nhắn", sau đó nhấp "Tạo trận đội" | Mỗi lần nhấp hiển thị "Coming soon". Route giữ nguyên `/`. Không có lệnh gọi `fetch` mới. Kiểm thử: `apps/web/src/app/App.test.tsx` |
| AC-4 | `GET /api/matches` trả về 2 trận đang mở | Khách mở `/` | Trang hiển thị 2 thẻ trận, mỗi thẻ là một liên kết tới `/phong-cho?tran=<id>`. Trang không có lưới khung giờ. Kiểm thử: `apps/web/src/app/HomePage.test.tsx` (mới) |
| AC-5 | Khách ở `/`, sau đó người dùng ở `/` | Mỗi người nhấp "Tạo trận" | Khách đi tới `/dang-nhap`. Người dùng đi tới `/lich-cua-toi`. Kiểm thử: `apps/web/src/app/HomePage.test.tsx` |
| AC-6 | `GET /api/matches` trả về trận A và B | Người dùng mở `/phong-cho?tran=<id of B>` | Khung chi tiết hiển thị trận B. Kiểm thử: `apps/web/src/features/matches/Lobby.test.tsx` |
| AC-7 | `GET /api/venues` trả về 2 cơ sở | Khách mở `/san` | Trang hiển thị 2 thẻ cơ sở, mỗi thẻ là một liên kết tới `/san/<id>`. Nhấp vào một thẻ mở `CourtPicker` của cơ sở đó và câu UC-2 đầy đủ. Kiểm thử: `apps/web/src/app/VenuesPage.test.tsx` (mới) |
| AC-8 | Người dùng mở `/doi` | Trang hiển thị | Có tiêu đề "Đội" và văn bản "Coming soon". Nhấp "Tạo đội mới" hiển thị thông báo nổi "Coming soon". Kiểm thử: `apps/web/src/app/App.test.tsx` |
| AC-9 | Chủ sân có 2 lượt đặt sân `PENDING` và 1 lượt đặt sân `CONFIRMED` hôm nay. `now` được cố định | Chủ sân mở `/chu-san/tong-quan` | Web gọi chính xác hai route `?status=PENDING` và `?status=CONFIRMED`. Ô "Yêu cầu chờ duyệt" hiển thị 2. Ô "Lượt đặt hôm nay" hiển thị 1. Trang không hiển thị số tiền nào. Kiểm thử: `apps/web/src/app/OwnerOverview.test.tsx` (mới) |
| AC-10 | Nhân viên đã đăng nhập | Nhân viên mở `/chu-san/tong-quan` | Web chuyển hướng tới `/chu-san/lich`. Thanh bên không có "Tổng quan". Kiểm thử: `apps/web/src/app/App.test.tsx` |
| AC-11 | Quản trị viên đã đăng nhập | Quản trị viên mở `/admin`, sau đó nhấp "Tài khoản và cơ sở", "Báo cáo vi phạm", "Môn thể thao" | `/admin` hiển thị "Chỉ số toàn trang". `/admin/tai-khoan` hiển thị tiêu đề "Chủ sân". Hai trang còn lại hiển thị "Coming soon". Kiểm thử: `apps/web/src/app/App.test.tsx` |
| AC-12 | Người dùng "Lan" đã đăng nhập | Người dùng mở `/ho-so` và nhấp "Sửa hồ sơ" | Trang hiển thị tên "Lan". Thông báo nổi "Coming soon" xuất hiện. Kiểm thử: `apps/web/src/app/App.test.tsx` |
| AC-13 | Chủ sân | Chủ sân đăng nhập, hoặc mở `/`, hoặc mở `/admin` | Web chuyển hướng tới `/chu-san/tong-quan` và hiển thị tiêu đề "Tổng quan". Logo trên thanh trên cùng liên kết tới `/chu-san/tong-quan`. Kiểm thử: `apps/web/src/app/App.test.tsx` |

Kiểm chứng bằng skill `verify-flow` ở các kích thước 390px, 768px, 1024px và 1440px: không có màn hình nào rộng hơn khung nhìn (`document.documentElement.scrollWidth <= innerWidth`). Các màn hình: `/`, `/phong-cho`, `/san`, `/san/:id`, `/doi`, `/lich-cua-toi`, `/ho-so`, `/dang-nhap`, `/chu-san/tong-quan`, `/chu-san/yeu-cau`, `/chu-san/lich`, `/chu-san/doanh-thu`, `/chu-san/don-vi`, `/admin`, `/admin/tai-khoan`, `/admin/bao-cao`, `/admin/mon`.

## Hợp đồng API

Không thay đổi. `packages/shared` và `apps/api` giữ nguyên.

## Dữ liệu

Không thay đổi.

## Thứ tự xây dựng

Người dùng muốn một pull request cho một thay đổi lớn (13/11/2026, PR #244). Brief này có một bước, với ba commit theo thứ tự: nền tảng và shell, màn hình khách và người dùng, màn hình chủ sân và quản trị viên.

| # | Pull request | Đường dẫn | Kiểm thử |
|---|---|---|---|
| 1 | Giao diện web mới | `apps/web/`, `.agents/skills/verify-flow/`, `docs/en/design/2026/11/2026-11-14-web-ui-v3/`, `docs/en/design/2026/11/2026-11-14-web-responsive.md`, `docs/en/adr/2026/11/2026-11-14-0009-giao-dien-web-theo-mau-ra-san.md`, `docs/en/briefs/2026/11/2026-11-14-F-033-giao-dien-web-moi.md`, `DESIGN.md`, `scripts/design-tokens.mjs`, `PROGRESS.md`, `COMPLETED.md`, `HUMAN_DECISIONS.md`, `@map.md` | AC-1 đến AC-12, toàn bộ kiểm thử hiện có của `apps/web`, và `verify-flow` đạt trong kiểm tra `image` |

## Phạm vi chỉnh sửa

- Được phép sửa: các đường dẫn trong "Thứ tự xây dựng".
- Giữ nguyên nếu chưa được duyệt: `apps/api/`, `packages/`, `apps/mobile/`, `docs/en/requirements/`, các tệp trong `docs/en/design/2026/11/2026-11-14-web-ui-v3/` (pull request chỉ thêm chúng và không bao giờ sửa chúng).

## Các lớp giữ lại

Các luồng `verify-flow` và các bài kiểm thử đọc các lớp sau. Người lập trình giữ chúng trên các phần tử có cùng ý nghĩa, hoặc đổi bộ chọn và thêm một hàng vào "Các kiểm thử và luồng có bộ chọn thay đổi".

- Kiểm thử: `.slot-grid`, `.slot-grid-scroll`, `.slot-grid-h`, `.status`, `.filter-chips-row`, `.lobby-split`, `.lobby-list-pane`, `.lobby-detail-pane`, `.icon-button`, `.count-badge`, `active` trên nút đang chọn.
- Luồng: `.who .name`, `.venue-card`, `.slot-cell[data-court-id]`, `.slot-windows`, `.slot-grid-court-label`, `.date-chips`, `.total strong`, `.ticket`, `.ticket.result[data-status]`, `.stub strong`, `section.panel`, `.match-detail`, `.queue-section`, `.players-section`, `li.match-ticket`, `.lobby-page`.
- `lib.mjs` che dữ liệu cá nhân trong ảnh chụp màn hình của `verify-flow` (dòng có `.customer, .who, .hero h1, .call`). Thêm vào danh sách che mọi phần tử mới hiển thị tên người, số điện thoại hoặc tin nhắn.
- Đã thêm che dữ liệu cá nhân: `data-field="phone"` trên `span.phone` trong bảng chủ sân của quản trị viên (`AdminPanel.tsx`), `data-field="customer"` trên `"Owner: ..."` (`VenueAdmin.tsx`), `.composer-in` (`HomePage.tsx`), chủ trận trong `dl.facts` (`Lobby.tsx`), `"Host: ..."` (`MatchCard.tsx`), `.cell-text` (`SlotGrid.tsx`), `.rating-player-name` (`RatingPanel.tsx`), thông báo khóa (`AccountLock.tsx`), `GoogleComplete.tsx`, và `.cell-text`, `.rating-player-name`, `input[inputmode="tel"]` trong `lib.mjs`.

## Các kiểm thử và luồng có bộ chọn thay đổi

Shell mới thay đổi văn bản, vai trò và route của một số phần tử. Người lập trình thêm một hàng cho mỗi bộ chọn thay đổi, trong cùng một pull request. Mỗi bài kiểm thử vẫn kiểm tra cùng một tính năng. Không có bài kiểm thử nào bị xóa, bỏ qua hoặc làm yếu đi.

| Kiểm thử hoặc luồng | Bộ chọn cũ | Bộ chọn mới | Lý do |
|---|---|---|---|
| `apps/web/src/app/App.test.tsx` (màn hình đặt sân ở `/`) | màn hình hiển thị ở `/` | mở `/san` hoặc `/san/<id>` trước | `/` là trang chủ. Đặt sân nằm ở `/san` |
| `apps/web/src/app/App.test.tsx` (quản trị viên) | `findByRole('heading', { name: 'Chủ sân' })` sau khi đăng nhập | `'Chỉ số toàn trang'`, hoặc mở `/admin/tai-khoan` trước | `/admin` là "Tổng quan" |
| `apps/web/src/features/admin/AdminPanel.test.tsx` | các nút tab "Tài khoản và cơ sở", "Chỉ số" | các liên kết thanh bên, hoặc prop `view` | Các tab trở thành mục điều hướng có route |
| `.agents/skills/verify-flow/scripts/player-request.mjs` | bắt đầu ở `/`, nhấp `.venue-card` | bắt đầu ở `/san` | Đặt sân nằm ở `/san` |
| `.agents/skills/verify-flow/scripts/player-request.mjs` | liên kết "Lịch của tôi" | liên kết "Lịch của tôi" | Tab thanh trên cùng được đổi tên |
| `apps/web/src/app/App.test.tsx` (AC-16, AC-13, thanh trên cùng) | các liên kết "Phòng chờ", "Đặt sân", "Lịch của tôi" | các liên kết "Vào trận", "Sân", "Lịch của tôi" | Các tab thanh trên cùng được đổi tên. Tiêu đề màn hình "Phòng chờ" giữ nguyên |
| `apps/web/src/app/App.test.tsx` (AC-20, AC-22) | tìm trực tiếp nút `"Sign out"` | mở menu tài khoản (`/An/`) trước khi tìm nút `"Sign out"` | Nút `"Sign out"` nằm bên trong popup tài khoản trên thanh trên cùng |
| `apps/web/src/app/App.test.tsx` (AC-25, AC-14) | tiêu đề "Đặt sân" ở `/` | tiêu đề "Đặt sân" ở `/san/<id>` | Đặt sân nằm ở `/san/<id>` |
| `apps/web/src/pwa.test.ts` | `<meta name="theme-color" content="#082f26">` | `<meta name="theme-color" content="#101915">` | Màu nền thanh trên cùng đổi sang `--ink` (`#101915`) |
| `apps/web/src/app/BookPage.test.tsx` | mở `/` trực tiếp rồi tìm cả "Khung giờ trống" và chọn khung giờ | mở `/san` cho kiểm thử tìm sân, mở `/san/<id>` cho kiểm thử đặt sân | Danh sách cơ sở nằm ở `/san`, màn hình đặt sân chi tiết nằm ở `/san/<id>` |
| `apps/web/src/app/App.test.tsx` (AC-25, AC-14, AC-7) | mở `/` rồi tìm "Khung giờ trống" và "Đặt sân" trên cùng một trang | AC-25 kiểm tra "Trận đang mở" ở `/` rồi đi tới `/san/<id>` để kiểm tra "Đặt sân"; AC-14 và AC-7 mở `/san` rồi nhấp tiếp tới `/san/<id>` | Tách `/san` ("Khung giờ trống" + tìm sân) và `/san/<id>` ("Đặt sân") |
| `apps/web/src/app/App.test.tsx` (rà soát F-004) | `findByRole('heading', { name: 'Đặt sân' })` ở `/?google_error=taken` | `findByRole('heading', { name: 'Trận đang mở' })` ở `/?google_error=taken` | Trang `/` là trang chủ (`HomePage`) |
| `apps/web/src/app/App.test.tsx` (AC-20, AC-22) | `findByRole('button', { name: /An/ })` trên toàn trang | `within(screen.getByRole('banner')).findByRole('button', { name: /An/ })` | Trang chủ thêm nút soạn "Hôm nay chơi môn gì, An?" |
| `apps/web/src/features/matches/Lobby.test.tsx` (AC-11) | `screen.getByText('An')` trên toàn trang | `within(playersSection).getByText('An')` bên trong `.players-section` | Chi tiết trận hiển thị tên chủ trận trong phần thông tin chung (`facts`) và trong danh sách người chơi |
| `apps/web/src/features/venues/MyVenues.test.tsx` (AC-13, AC-14, AC-15) | `.closest('li')` trên tên sân | `.closest('tr')` | Bảng sân của chủ sân đổi từ danh sách `<ul>` sang bảng `.tbl.courts-tbl` theo mẫu `ownerCourts` |
| `apps/web/src/features/admin/AdminStats.test.tsx` (AC-28) | `.metric-label` / `.metric-card` | `.k` / `.tile` | Các thẻ chỉ số toàn trang đổi sang `.tiles` / `.tile` / `.k` theo mẫu `adminOverview` |
| `.agents/skills/verify-flow/scripts/lobby-approval.mjs` | `[390, 1024, 1440]` | `[390, 768, 1024, 1440]` | Đã thêm kiểm tra tràn ngang ở chiều rộng 768px theo `docs/en/design/2026/11/2026-11-14-web-responsive.md` |
| `.agents/skills/verify-flow/scripts/web-responsive.mjs` (mới) | Chưa có | Kiểm tra 17 route web ở 390, 768, 1024 và 1440px | Đảm bảo không route nào cuộn ngang theo tiêu chí F-033 |
| `.agents/skills/verify-flow/scripts/lib.mjs` | `.who .name` | `.top .me-btn .name` | Tên nằm bên trong nút tài khoản trên thanh trên cùng |
| `apps/web/src/app/App.test.tsx` ("shows the owner requests to an owner", AC-14, AC-13, AC-10, AC-11 cho chủ sân) | chủ sân mở `/` rồi chờ tiêu đề "Yêu cầu đặt sân" | chờ tiêu đề "Tổng quan". Bài kiểm thử đầu tiên trở thành `AC-13` và cũng kiểm tra route | Route trang chủ của chủ sân là `/chu-san/tong-quan` (dòng 66, đã chốt) |

## Rủi ro và rà soát

| Rủi ro | Ở đâu | Biện pháp kiểm soát |
|---|---|---|
| Màn hình cũ mất chức năng khi đổi shell | `apps/web/src/app/`, `apps/web/src/features/` | Số lượng kiểm thử `AC-n` hiện có của `apps/web` không giảm. Người rà soát so sánh tên các bài kiểm thử trước và sau, và đọc bảng bộ chọn |
| Rò rỉ dữ liệu cá nhân (BR-20) trên thẻ trận, trang chủ, hồ sơ hoặc ảnh chụp màn hình của `verify-flow` | Trang chủ, `/phong-cho`, `/ho-so`, `lib.mjs` | Thẻ trận chỉ hiển thị những gì `GET /api/matches` đã trả về cho vai trò đó. `/ho-so` chỉ hiển thị dữ liệu của chính người dùng. Vòng rà soát cũng chạy skill `rule-review` |
| Nhân viên thấy màn hình của chủ sân (BR-55) | `router.tsx`, shell chủ sân | AC-10 và các kiểm thử `AC-12` hiện có của F-031 |
| Dữ liệu mẫu từ mẫu thiết kế lọt vào sản phẩm | Mọi màn hình | Người rà soát tìm kiếm các tên và con số từ `data.js` trong `apps/web/src` |
| Tràn ngang ở 390px | Mọi màn hình | `verify-flow` ở 4 kích thước màn hình |

Không thay đổi về tiền, khóa hoặc schema.

## Giả định

1. Tên sản phẩm giữ là MONSPORT, không phải "Ra Sân" (`HUMAN_DECISIONS.md`, dòng 63, đã chốt).
2. Web dùng các thuật ngữ từ tài liệu yêu cầu thay cho "kèo" và "cụm sân" (dòng 64, đã chốt).
3. Web co giãn theo các quy tắc riêng trong `docs/en/design/2026/11/2026-11-14-web-responsive.md`. Người dùng đã giao quyết định này cho agent (dòng 65, đã chốt).
4. "Tạo trận" đưa người dùng tới `/lich-cua-toi`, vì một trận mở từ một lượt đặt sân (tài liệu yêu cầu, "Terms"). Hộp tạo trận của mẫu thiết kế không được xây dựng.
5. Thay đổi ngày 14/11/2026: người dùng đã chốt route trang chủ của chủ sân là `/chu-san/tong-quan` (dòng 66). Giả định trước đó là `/chu-san/yeu-cau`.
6. "Tổng quan" của chủ sân không hiển thị tiền, nên không thêm quy tắc nào về doanh thu. Doanh thu chỉ giữ lại ở `/chu-san/doanh-thu`.
7. "Approve courts" của mẫu thiết kế không tồn tại trong MONSPORT: quản trị viên tạo cơ sở và sân. Màn hình quản trị viên giữ nguyên chức năng hiện có dưới tên "Tài khoản và cơ sở".
8. Một bước lớn hơn 400 dòng, vì phần lớn là CSS và JSX của các màn hình hiện có. Chia nhỏ hơn sẽ làm vỡ màn hình giữa chừng.

## Câu hỏi mở

| Câu hỏi | Người phụ trách | Chặn |
|---|---|---|
| Thứ tự xây dựng các tính năng "Coming soon" | Người dùng | không có |

## Hoàn tất khi

- Mọi AC đều có bài kiểm thử đạt với nhãn của nó trong tên.
- Lệnh kiểm tra đạt trên pull request.
- Các bước rà soát trong "Rủi ro và rà soát" đã hoàn tất.
- `verify-flow` đạt ở các kích thước 390px, 768px, 1024px và 1440px.
