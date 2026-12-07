---
style: ste80
lang: vi
---
<!-- vi: translated from docs/en/briefs/2026/12/2026-12-03-F-043-trang-phap-ly-cong-khai.md sha256:24a296f657b2. Edit the English file, then run pnpm docs:vi. -->

# F-043: Trang quy chế, chính sách bảo mật, liên hệ và khiếu nại

Status: accepted
Source: `docs/vi/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, các tiêu chí C1, C2, C14, C17, V2, V13, và mục "Việc agent làm được trong code", dòng 1. Nguồn luật ở bảng "Research". agy (`gemini-4-neon-high`) phản biện bản đầu: 5 high, 6 medium, 2 low. Bản này sửa cả 13 điểm.

## Goal

Mọi người, kể cả người chưa đăng nhập, đọc được ba trang công khai trên web và app: "Quy chế hoạt động", "Chính sách bảo mật", "Liên hệ và khiếu nại". Nội dung có một nguồn trong `packages/shared`, có số phiên bản và ngày hiệu lực. Ô đồng ý khi đăng ký liên kết tới các trang này. Không trang nào và không thông báo nào hứa điều app chưa làm.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Lưu phiên bản văn bản cùng bằng chứng đồng ý. Ô đồng ý của nhân viên ở `apps/web/src/features/staff/StaffSection.tsx` | Brief F-044 | F-044 |
| Form khiếu nại trực tuyến và trang admin xử lý | Brief F-046 | F-046 |
| Chức năng tự xóa tài khoản | Brief F-045 | F-045 |
| Thông tin bắt buộc trên form đặt sân trước khi gửi (NĐ 248/2026 Đ15 K2, Luật 19/2023 Đ37 K1) | Đổi form đặt sân của web và app. Cần brief riêng | Brief sau F-046 |
| Tên pháp nhân, mã số thuế, địa chỉ, email và số điện thoại thật | Chủ dự án chưa lập pháp nhân (`HUMAN_DECISIONS.md`, dòng 82) | Khi có dòng 82 |
| Đóng đăng ký công khai tới khi có pháp nhân | Quyết định sản phẩm của chủ dự án | Câu hỏi mở 1 |
| Hỏi tuổi và xin đồng ý của người đại diện khi người dùng dưới 16 tuổi | Đổi luồng đăng ký. Tuổi "trẻ em" chưa có nguồn gốc | Câu hỏi mở 3 |

## Research

Agent mở các văn bản này ngày 03/12/2026. Kiểm lại sau 03/03/2027.

| Yêu cầu | Căn cứ | URL |
|---|---|---|
| Quy chế có thông tin chủ quản, chính sách bảo mật, quyền và nghĩa vụ các bên, cách giải quyết khiếu nại. Viết tiếng Việt, đặt ở vị trí dễ thấy | Luật 122/2025/QH15 Đ11 K1 a–d, K2 | https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/01/luat122.2025.qh15.pdf |
| Nền tảng có đặt hàng trực tuyến thêm chính sách giá, điều kiện và giới hạn, cách cung cấp dịch vụ, thanh toán, và chính sách hủy và hoàn tiền | Luật 122/2025 Đ11 K3 a, c. NĐ 248/2026 (gồm Đ9 K2, Đ16; số điều về giá, thanh toán và phương thức cung cấp dịch vụ chưa đối chiếu PDF gốc) | như trên. https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/7/248-ndcp.signed.pdf |
| Thông tin chủ quản: tên, địa chỉ, mã số đăng ký kinh doanh hoặc mã số thuế cá nhân | NĐ 248/2026 Đ4 | như NĐ 248 |
| Quyền và nghĩa vụ của chủ quản, người bán (chủ sân), người mua, gồm khóa và chấm dứt tài khoản | NĐ 248/2026 Đ6 K1–3 | như NĐ 248 |
| Tiêu chí sắp xếp khi nền tảng xếp thứ tự đơn vị hoặc trận | NĐ 248/2026 Đ11 | như NĐ 248 |
| Liên kết từ màn hình chính, có dấu hiệu rõ | NĐ 248/2026 Đ17 K1 điểm a | như NĐ 248 |
| Chính sách bảo mật có 8 mục bắt buộc. Bốn mục đầu: mục đích và phạm vi thu thập, phạm vi sử dụng, thời gian lưu, người được truy cập | NĐ 248/2026 Đ5 K1 a–d | như NĐ 248 |
| Bốn mục sau: biện pháp bảo mật, cách xem và sửa, cách xóa hoặc hạn chế, quy trình khiếu nại về dữ liệu | NĐ 248/2026 Đ5 K1 đ–h | như NĐ 248 |
| Đồng ý chỉ có hiệu lực khi người dùng biết loại dữ liệu, mục đích, bên kiểm soát và quyền của mình | Luật 91/2025/QH15 Đ9 K2 a–c | https://datafiles.chinhphu.vn/cpp/files/vbpq/2025/7/91qh.signed.pdf |
| Phản hồi yêu cầu về quyền dữ liệu trong 2 ngày làm việc. Thời hạn hoàn thành theo từng quyền: xem mục "Thời hạn quyền dữ liệu" | NĐ 356/2025/NĐ-CP Đ5 | https://congbao.chinhphu.vn/van-ban/nghi-dinh-so-356-2025-nd-cp-468371.htm |
| Lưu trên đám mây của nhà cung cấp nước ngoài là chuyển dữ liệu ra nước ngoài | NĐ 356/2025 Đ17 K1 điểm a | như NĐ 356 |
| Người đại diện theo pháp luật thực hiện quyền thay trẻ em. Xử lý nhằm công bố, tiết lộ đời sống riêng tư, bí mật cá nhân của trẻ từ đủ 7 tuổi: cần cả trẻ và người đại diện đồng ý | Luật 91/2025 Đ24 | như Luật 91 |
| Có kênh khiếu nại trực tuyến, các bước, thời hạn phản hồi đầu, và thời hạn giải quyết dự kiến cho từng loại vấn đề | NĐ 248/2026 Đ7 K1–4 | như NĐ 248 |
| Có đầu mối khiếu nại công khai. Thương lượng trong 7 ngày làm việc từ khi nhận yêu cầu | Luật 19/2023/QH15 Đ39 K3 điểm a, e. Luật 19/2023 Đ57 K2 | https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/3/47-vbhn-vpqh.pdf |

### Thời hạn quyền dữ liệu

Agent đọc NĐ 356/2025 Đ5 ngày 03/12/2026. Mọi quyền có mốc phản hồi đầu 2 ngày làm việc. Thời hạn hoàn thành tính theo ngày, không phải ngày làm việc.

| Quyền | NĐ 356/2025 Đ5 | Hoàn thành | Qua bên xử lý hoặc bên thứ ba | Gia hạn tối đa một lần |
|---|---|---|---|---|
| Rút đồng ý, hạn chế, phản đối | K2 | 15 ngày | 20 ngày | 15 ngày |
| Xem, sửa, cung cấp dữ liệu | K3 | 10 ngày | 15 ngày (sửa) | 10 ngày |
| Xóa | K4 | 20 ngày | 30 ngày | 20 ngày |
| Yêu cầu biện pháp bảo vệ | K5 | 15 ngày | Không có | 15 ngày |

Khi gia hạn, bên kiểm soát báo lý do cho người dùng. Luật 91/2025 không định nghĩa tuổi "trẻ em" và không dẫn tới Luật Trẻ em. Điểm này UNSETTLED.

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | `packages/shared/src/legal/` | Đọc `LEGAL_DOCS` | Có 3 văn bản `QUY_CHE`, `BAO_MAT`, `LIEN_HE`. Mỗi văn bản có `title`, `path` (`/quy-che`, `/chinh-sach-bao-mat`, `/lien-he`), và `sections`. Mỗi mục có `id`, `heading` và `paragraphs`. `LEGAL_DOCS_VERSION` khớp `YYYY-MM-DD`. `LEGAL_DOCS_EFFECTIVE` khớp `DD/MM/YYYY` |
| AC-2 | `LEGAL_DOCS.QUY_CHE` | Đọc `id` của các mục | Có đủ `chu-quan`, `quyen-nghia-vu`, `khoa-tai-khoan`, `dat-san`, `thanh-toan`, `huy`, `xep-thu-tu`, `khieu-nai`, `bao-mat` |
| AC-3 | `QUY_CHE`, các mục `quyen-nghia-vu`, `dat-san`, `thanh-toan`, `huy`, `xep-thu-tu` | Đọc `paragraphs` | `quyen-nghia-vu` nói tới MONSPORT, chủ sân, nhân viên đơn vị, người chơi. `dat-san` nêu bước 30 phút, tối thiểu 1 giờ, hạn xác nhận 2 giờ và chậm nhất 1 giờ trước giờ bắt đầu (BR-2, BR-3, BR-7 đến BR-9). `thanh-toan` nêu app không thu tiền, không tính phí nền tảng, trả tại sân, MONSPORT không giữ và không hoàn tiền. `huy` nêu BR-11, BR-12, BR-16 đến BR-18, giới hạn 6 giờ khi host hủy trận có booking đã xác nhận, host không rời trận lẻ, và chủ sân hủy booking đã xác nhận làm hủy trận kèm theo. `xep-thu-tu` nêu đơn vị theo tên A đến Z, trận theo giờ bắt đầu, không có trả phí để lên đầu |
| AC-4 | `LEGAL_DOCS.BAO_MAT` | Đọc `id` của các mục | Có 8 mục của NĐ 248/2026 Đ5 K1: `muc-dich`, `pham-vi-su-dung`, `thoi-gian-luu`, `nguoi-truy-cap`, `bien-phap`, `xem-sua`, `xoa-han-che`, `khieu-nai-du-lieu`. Có thêm `ben-kiem-soat`, `ra-nuoc-ngoai`, `tre-em` |
| AC-5 | `BAO_MAT`, các mục `ra-nuoc-ngoai`, `tre-em`, `xem-sua` | Đọc `paragraphs` | `ra-nuoc-ngoai` nêu Google Cloud Singapore, Google khi đăng nhập, Web Push qua Google, Apple, Mozilla, Microsoft, AI client qua MCP, Google Fonts (khi chưa tự lưu), và nhà cung cấp SMS (chưa bật gửi thật). `tre-em` nêu Điều 24 Luật 91/2025/QH15, người đại diện theo pháp luật thực hiện quyền, đồng ý kép khi công bố/tiết lộ đời sống riêng tư của trẻ từ đủ 7 tuổi, và nói app chưa xác minh tuổi. `xem-sua` nêu chưa tự xem đầy đủ, chưa tự sửa, chưa tự tải bản sao, mốc 2 ngày làm việc và thời hạn 10 ngày (15 ngày qua bên xử lý/bên thứ ba, gia hạn 1 lần 10 ngày). `xoa-han-che` nêu 15 ngày cho rút đồng ý và hạn chế (20 ngày qua bên xử lý/bên thứ ba), và 20 ngày cho xóa (30 ngày qua bên xử lý/bên thứ ba), kèm gia hạn 1 lần |
| AC-6 | `LEGAL_DOCS.LIEN_HE` | Đọc `paragraphs` | Có đầu mối liên hệ lấy từ `OPERATOR_INFO` và các bước khiếu nại. Có mốc phản hồi đầu 2 ngày làm việc. Có thời hạn giải quyết dự kiến cho booking, tài khoản, và dữ liệu cá nhân. Có cam kết thương lượng trong 7 ngày làm việc. Có câu: kênh tiếp nhận chính thức chưa mở, và các thời hạn áp dụng từ khi MONSPORT công bố đầu mối liên hệ |
| AC-7 | `OPERATOR_INFO` | Đọc mọi trường, và toàn văn `LEGAL_DOCS` và `PRIVACY_NOTICE` | Mọi trường của `OPERATOR_INFO` bằng "Đang cập nhật". Toàn văn không khớp `/\b0\d{8,9}\b/`, `/@/`, `/\b\d{10}(-\d{3})?\b/`, "Công ty TNHH", "Công ty Cổ phần" |
| AC-8 | Web, mọi vai trò kể cả chưa đăng nhập | Mở `/quy-che`, `/chinh-sach-bao-mat`, `/lien-he` | Mỗi trang hiện tiêu đề, nhãn "Bản nháp, chưa vận hành chính thức", dòng "Phiên bản <LEGAL_DOCS_VERSION>, hiệu lực <LEGAL_DOCS_EFFECTIVE>", và mọi mục |
| AC-9 | Web, trang của người chơi và của chủ sân | Xem `<footer>` | Có liên kết "Quy chế hoạt động" (`/quy-che`), "Chính sách bảo mật" (`/chinh-sach-bao-mat`), "Liên hệ và khiếu nại" (`/lien-he`) |
| AC-10 | Web, form đăng ký và form hoàn tất Google | Xem ô đồng ý | Có liên kết "Chính sách bảo mật" và "Quy chế hoạt động" với `target="_blank"` và `rel="noopener noreferrer"`, nằm ngoài `<label>` của ô đồng ý. Bấm liên kết không đổi trạng thái ô |
| AC-11 | App `/app/`, mọi vai trò kể cả chưa đăng nhập, `ADMIN` và `STAFF` | Mở `/app/quy-che`, `/app/chinh-sach-bao-mat`, `/app/lien-he` | Trang hiện nội dung như AC-8. Thanh trên có tiêu đề và nút quay lại (`setTitle`, `setOnBack`) |
| AC-12 | App, màn "Đặt sân" (`VenueListScreen`) và tab "Tôi" (`ToiScreen`) | Xem cuối màn | Có ba liên kết tới ba trang của AC-11, mỗi liên kết có `minHeight: '44px'` |
| AC-13 | App, sheet đăng ký | Xem ô đồng ý | Có liên kết `/app/chinh-sach-bao-mat` và `/app/quy-che` với `target="_blank"` và `rel="noopener noreferrer"`, nằm ngoài `<label>`. Dữ liệu sheet giữ nguyên |
| AC-14 | `PRIVACY_NOTICE` | Đọc 5 đoạn | Vẫn 5 đoạn. Có bên kiểm soát dữ liệu lấy từ `OPERATOR_INFO`. Không còn câu "Khi bạn xóa tài khoản" và "Hãy liên hệ admin của MONSPORT". Đoạn cuối chỉ tới trang "Liên hệ và khiếu nại" theo tên, không ghi đường dẫn, và nêu mốc 2 ngày làm việc |

## Contract

`packages/shared/src/legal/` (thư mục mới): `operator.ts`, `quy-che.ts`, `bao-mat.ts`, `lien-he.ts`, `index.ts`. Mỗi file tối đa 300 dòng. `packages/shared/src/index.ts` export `./legal/index.ts`.

```ts
export const LEGAL_DOCS_VERSION: string;
export const LEGAL_DOCS_EFFECTIVE: string;
export const OPERATOR_INFO: { name: string; taxCode: string; address: string; email: string; phone: string };
export interface LegalSection { id: string; heading: string; paragraphs: readonly string[] }
export interface LegalDoc { title: string; path: '/quy-che' | '/chinh-sach-bao-mat' | '/lien-he'; sections: readonly LegalSection[] }
export const LEGAL_DOCS: { QUY_CHE: LegalDoc; BAO_MAT: LegalDoc; LIEN_HE: LegalDoc };
```

Không có route API mới. Không đổi schema.

## Steps

One pull request for each row. Each pull request passes the check command on its own. `PRIVACY_NOTICE` đổi ở bước 3, khi web đã có trang "Liên hệ và khiếu nại". App nhận ba trang ở bước 4, sau khi web chạy ổn.

| # | Branch | Paths | Tests |
|---|---|---|---|
| 1 | `feat/f043-1-legal-content` | `packages/shared/src/legal/`, `packages/shared/src/legal.test.ts`, `packages/shared/src/index.ts`, `docs/vi/briefs/2026/12/2026-12-03-F-043-trang-phap-ly-cong-khai.md`, `HUMAN_DECISIONS.md` (thêm 3 câu hỏi mở theo số tiếp theo), `PROGRESS.md`, `@map.md` | AC-1 đến AC-7 |
| 2 | `feat/f043-2-web-legal-pages` | `apps/web/src/features/legal/`, `apps/web/src/app/router.tsx`, `apps/web/src/app/shells/PlayerShell.tsx`, `apps/web/src/app/shells/OwnerShell.tsx`, `apps/web/src/app/styles.css`, `apps/web/src/features/auth/RegisterForm.tsx`, `apps/web/src/features/auth/GoogleComplete.tsx`, các test cạnh chúng, `PROGRESS.md`, `@map.md` | AC-8 đến AC-10 |
| 3 | `feat/f043-3-privacy-notice` | `packages/shared/src/account.ts`, `packages/shared/src/account.test.ts`, `apps/web/src/features/auth/` (chỉ test nếu chữ thông báo đổi), `docs/vi/briefs/2026/12/2026-12-03-F-043-trang-phap-ly-cong-khai.md`, `PROGRESS.md`, `COMPLETED.md`, `docs/vi/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, `@map.md` | AC-14 |
| 4 | `feat/f043-4-mobile-legal-pages`. Chờ web ổn: bước này chỉ bắt đầu khi trang web của bước 2 đã chạy ổn trên live (`docs/vi/design/2026/11/2026-11-10-ke-hoach-v2.md`, "Làm web trước") | `apps/mobile/src/features/legal/`, `apps/mobile/src/app/router.tsx`, `apps/mobile/src/app/App.tsx`, `apps/mobile/src/features/venues/VenueListScreen.tsx`, `apps/mobile/src/features/auth/ToiScreen.tsx`, `apps/mobile/src/features/auth/RegisterSheet.tsx`, các test cạnh chúng, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-11 đến AC-13 |

## Edit boundaries

- May edit: các đường dẫn trong "Steps", đúng bước của chúng.
- Leave unchanged without approval: `apps/api/`, schema, `apps/web/src/app/pages.tsx` (284 dòng), `DESIGN.md`, `REVIEW.md`, form đặt sân.

## Review

Văn bản về dữ liệu cá nhân, nên mỗi bước có Reviewer Neon và lượt Carbon song song (`HUMAN_DECISIONS.md`, dòng 79). Bước 1 và bước 3 thêm skill `rule-review`. Bước 2 và 3 chạy `verify-flow` trên máy trước PR.

| Risk | Where | Control |
|---|---|---|
| Văn bản sai luật | Bước 1 | Mỗi mục dựa trên bảng "Research" |
| Văn bản hứa điều app chưa làm | Bước 1, 3 | AC-6, AC-14. Xóa tài khoản và khiếu nại làm qua đầu mối liên hệ khi đầu mối được công bố |
| Thông tin chủ quản bịa | Bước 1 | AC-7 |
| Hồi quy form đăng ký | Bước 2, 3 | Các test hiện có của form đăng ký pass. `PRIVACY_NOTICE` giữ 5 đoạn |

## Assumptions

| Assumption | Why |
|---|---|
| "Điều khoản sử dụng" nằm trong "Quy chế hoạt động", mục `quyen-nghia-vu` | Luật 122/2025 Đ11 K1 điểm c gộp quyền và nghĩa vụ các bên vào quy chế. Một văn bản ít trùng lặp hơn |
| Văn bản là bản nháp, có nhãn "Bản nháp, chưa vận hành chính thức" | Luật 122/2025 Đ14 K2 và NĐ 248/2026 Đ25 K1: chưa có pháp nhân và đăng ký Bộ Công Thương thì chưa vận hành chính thức. Luật sư duyệt văn bản cuối (dòng 86) |
| Thời hạn phản hồi đầu 2 ngày làm việc, thương lượng trong 7 ngày làm việc | 2 ngày theo NĐ 356/2025 Đ5. 7 ngày theo Luật 19/2023 Đ57 K2 |
| Ba trang có một nguồn văn bản trong `packages/shared` | Web và app hiện cùng nội dung |

## Open questions

Bước 1 thêm ba câu này vào `HUMAN_DECISIONS.md` theo số tiếp theo.

| Question | Owner | Blocks |
|---|---|---|
| Đóng đăng ký công khai tới khi có pháp nhân và đăng ký Bộ Công Thương? Mặc định: giữ mở, vì bản live chỉ có dữ liệu demo. Nguồn: Luật 122/2025 Đ14 K2, NĐ 248/2026 Đ25 K1 | Chủ dự án | none |
| Đầu mối liên hệ và thời hạn giải quyết khiếu nại. Mặc định: kênh chưa mở. Khi mở: 2 ngày làm việc phản hồi đầu, 7 ngày làm việc thương lượng | Chủ dự án | none |
| Người dùng dưới 16 tuổi: hỏi tuổi và xin đồng ý của người đại diện khi đăng ký? Mặc định an toàn: có. Mặc định đang chạy: chưa làm, văn bản nói app chưa xác minh tuổi. Nguồn: Điều 24 Luật 91/2025/QH15. Tuổi 16 cần đối chiếu Luật Trẻ em | Chủ dự án | Thử nghiệm thật |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Review" are complete.
