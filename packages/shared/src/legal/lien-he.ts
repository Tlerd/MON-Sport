import { type LegalDoc, OPERATOR_INFO } from './operator.ts';

export const LIEN_HE: LegalDoc = {
  title: 'Liên hệ và khiếu nại',
  path: '/lien-he',
  sections: [
    {
      id: 'dau-moi',
      heading: 'Đầu mối liên hệ và tình trạng kênh',
      paragraphs: [
        'Đầu mối liên hệ công bố theo Điều 39 Luật 19/2023/QH15 và Điều 7 Nghị định 248/2026/NĐ-CP.',
        `Đơn vị tiếp nhận: ${OPERATOR_INFO.name}.`,
        `Địa chỉ: ${OPERATOR_INFO.address}.`,
        `Email: ${OPERATOR_INFO.email}.`,
        `Số điện thoại: ${OPERATOR_INFO.phone}.`,
        'Kênh tiếp nhận chính thức chưa mở, và các thời hạn áp dụng từ khi MONSPORT công bố đầu mối liên hệ.',
        'Ứng dụng hiện chưa có biểu mẫu gửi khiếu nại trực tuyến.',
      ] as const,
    },
    {
      id: 'cac-buoc',
      heading: 'Các bước giải quyết khiếu nại',
      paragraphs: [
        'Các bước giải quyết khiếu nại thực hiện theo Điều 7 Nghị định 248/2026/NĐ-CP.',
        'Bước 1: Người dùng gửi mô tả sự việc, mã booking và thông tin liên quan qua đầu mối liên hệ khi kênh mở.',
        'Bước 2: MONSPORT xác nhận đã nhận và gửi phản hồi đầu trong 2 ngày làm việc.',
        'Bước 3: MONSPORT kiểm tra dữ liệu hệ thống, trao đổi với chủ sân hoặc bên liên quan và thương lượng.',
        'Công cụ hỗ trợ gồm đối chiếu dữ liệu booking, lịch sử trận và nhật ký thao tác trên hệ thống, liên hệ các bên liên quan qua thông tin đăng ký, và khóa tài khoản vi phạm khi cần.',
        'Bước 4: MONSPORT thông báo kết quả giải quyết cho người dùng theo đúng thời hạn từng loại vấn đề.',
      ] as const,
    },
    {
      id: 'thoi-han',
      heading: 'Thời hạn giải quyết dự kiến và thương lượng',
      paragraphs: [
        'Mọi yêu cầu khiếu nại và yêu cầu quyền dữ liệu được phản hồi đầu trong 2 ngày làm việc.',
        'Thời hạn giải quyết dự kiến cho khiếu nại về booking là trong 7 ngày làm việc.',
        'Thời hạn giải quyết dự kiến cho vấn đề về tài khoản là trong 7 ngày làm việc.',
        'Với dữ liệu cá nhân theo Nghị định 356/2025/NĐ-CP, thời hạn xem, sửa hoặc cung cấp dữ liệu là 10 ngày (trường hợp qua bên xử lý, bên thứ ba hoặc gia hạn xem tại trang "Chính sách bảo mật").',
        'Thời hạn rút đồng ý, hạn chế hoặc phản đối xử lý dữ liệu cá nhân là 15 ngày.',
        'Thời hạn xóa dữ liệu cá nhân là 20 ngày.',
        'Theo khoản 2 Điều 57 Luật 19/2023/QH15, MONSPORT cam kết thương lượng trong 7 ngày làm việc từ khi nhận yêu cầu.',
        'Nếu thương lượng không thành, các bên có quyền đưa vụ việc tới cơ quan bảo vệ người tiêu dùng hoặc tòa án.',
      ] as const,
    },
  ] as const,
};
