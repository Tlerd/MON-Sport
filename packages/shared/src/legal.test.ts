import { describe, expect, it } from 'vitest';
import {
  LEGAL_DOCS,
  LEGAL_DOCS_EFFECTIVE,
  LEGAL_DOCS_VERSION,
  OPERATOR_INFO,
  PRIVACY_NOTICE,
} from '@monsport/shared';

function sectionText(doc: (typeof LEGAL_DOCS)[keyof typeof LEGAL_DOCS], id: string): string {
  const section = doc.sections.find((s) => s.id === id);
  expect(section, `missing section ${id}`).toBeDefined();
  return section!.paragraphs.join('\n');
}

describe('legal documents, brief F-043', () => {
  it('AC-1: LEGAL_DOCS has QUY_CHE, BAO_MAT, LIEN_HE with paths, sections, version and effective date', () => {
    expect(Object.keys(LEGAL_DOCS).sort()).toEqual(['BAO_MAT', 'LIEN_HE', 'QUY_CHE']);
    expect(LEGAL_DOCS.QUY_CHE.path).toBe('/quy-che');
    expect(LEGAL_DOCS.BAO_MAT.path).toBe('/chinh-sach-bao-mat');
    expect(LEGAL_DOCS.LIEN_HE.path).toBe('/lien-he');

    for (const doc of Object.values(LEGAL_DOCS)) {
      expect(doc.title.trim().length).toBeGreaterThan(0);
      expect(doc.sections.length).toBeGreaterThan(0);
      for (const section of doc.sections) {
        expect(section.id.trim().length).toBeGreaterThan(0);
        expect(section.heading.trim().length).toBeGreaterThan(0);
        expect(section.paragraphs.length).toBeGreaterThan(0);
        for (const p of section.paragraphs) {
          expect(p.trim().length).toBeGreaterThan(0);
        }
      }
    }

    expect(LEGAL_DOCS_VERSION).toMatch(/^\d{4}-\d{2}-\d{2}$/);
    expect(LEGAL_DOCS_EFFECTIVE).toMatch(/^\d{2}\/\d{2}\/\d{4}$/);
    const [year, month, day] = LEGAL_DOCS_VERSION.split('-');
    expect(LEGAL_DOCS_EFFECTIVE).toBe(`${day}/${month}/${year}`);
  });

  it('AC-2: QUY_CHE contains all required section ids', () => {
    const ids = LEGAL_DOCS.QUY_CHE.sections.map((s) => s.id);
    for (const required of [
      'chu-quan',
      'quyen-nghia-vu',
      'khoa-tai-khoan',
      'dat-san',
      'thanh-toan',
      'huy',
      'xep-thu-tu',
      'khieu-nai',
      'bao-mat',
    ]) {
      expect(ids).toContain(required);
    }
  });

  it('AC-3: QUY_CHE covers roles, booking rules, no payment, cancel rules and sort criteria', () => {
    const roles = sectionText(LEGAL_DOCS.QUY_CHE, 'quyen-nghia-vu');
    for (const phrase of [
      'MONSPORT không sở hữu sân, không thu tiền sân',
      'Chủ sân xác nhận hoặc từ chối yêu cầu đặt sân, hủy booking đã xác nhận trước giờ bắt đầu',
      'Nhân viên đơn vị xem, xác nhận hoặc từ chối yêu cầu đặt sân của đơn vị mình',
      'Nhân viên đơn vị không hủy booking, không đánh dấu thu tiền, không xem doanh thu và không sửa giá',
      'Người chơi trả tiền trực tiếp cho chủ sân hoặc host tại sân',
    ]) {
      expect(roles).toContain(phrase);
    }

    const lockAccount = sectionText(LEGAL_DOCS.QUY_CHE, 'khoa-tai-khoan');
    for (const phrase of [
      'khi admin khóa chủ sân, toàn bộ tài khoản nhân viên của chủ sân đó cũng bị khóa',
      'Chủ sân khóa được tài khoản nhân viên của đơn vị mình',
      'mọi phiên đăng nhập, mã truy cập MCP và kết nối OAuth tạo trước đó đều hết hiệu lực',
      'Ứng dụng và trang quản trị hiện chưa có chức năng xóa tài khoản',
    ]) {
      expect(lockAccount).toContain(phrase);
    }
    expect(lockAccount).not.toContain('Người dùng đã xóa');

    const booking = sectionText(LEGAL_DOCS.QUY_CHE, 'dat-san');
    for (const phrase of [
      'Giờ bắt đầu và giờ kết thúc của booking nằm trên bước 30 phút',
      'Mỗi booking dài tối thiểu 1 giờ',
      'Hạn xác nhận là mốc sớm hơn giữa lúc gửi cộng 2 giờ và giờ bắt đầu trừ 1 giờ',
      'trong 1 giờ trước giờ bắt đầu',
    ]) {
      expect(booking).toContain(phrase);
    }
    expect(booking).not.toContain('Điều 16');

    const payment = sectionText(LEGAL_DOCS.QUY_CHE, 'thanh-toan');
    for (const phrase of [
      'Ứng dụng không thu tiền trực tuyến',
      'MONSPORT không thu, không giữ tiền và không hoàn tiền',
      'ứng dụng không tính thêm phí nền tảng hay phụ phí đặt sân',
    ]) {
      expect(payment).toContain(phrase);
    }
    expect(payment).not.toContain('Điều 9');

    const cancel = sectionText(LEGAL_DOCS.QUY_CHE, 'huy');
    for (const phrase of [
      'Người đặt tự hủy được booking "Chờ xác nhận" vào bất kỳ lúc nào trước giờ bắt đầu',
      'Người đặt tự hủy được booking "Đã xác nhận" khi còn từ 6 giờ trở lên tới giờ bắt đầu',
      'Khi còn dưới 6 giờ tới giờ bắt đầu, người đặt phải gọi trực tiếp chủ sân',
      'Chủ sân hủy được booking "Đã xác nhận" trước giờ bắt đầu; khi đó trận gắn với booking này cũng chuyển sang "Đã hủy"',
      'Khi booking của trận bị chủ sân từ chối hoặc hết hạn, trận chuyển sang "Đã hủy"',
      'Host tự hủy trận có booking "Chờ xác nhận" vào bất kỳ lúc nào trước giờ bắt đầu',
      'host tự hủy trận có booking "Đã xác nhận" chỉ thực hiện được khi còn từ 6 giờ trở lên tới giờ bắt đầu (dưới 6 giờ phải gọi chủ sân)',
      'Khi host hủy trận, booking gắn với trận đó cũng chuyển sang "Đã hủy"',
      'Host không rời trận lẻ được mà phải hủy trận',
      'Người ghép trận rời trận được vào bất kỳ lúc nào trước giờ bắt đầu',
    ]) {
      expect(cancel).toContain(phrase);
    }

    const sort = sectionText(LEGAL_DOCS.QUY_CHE, 'xep-thu-tu');
    for (const phrase of [
      'Danh sách đơn vị được sắp xếp theo tên A đến Z',
      'Danh sách trận trong phòng chờ được sắp xếp theo giờ bắt đầu từ sớm đến muộn',
      'MONSPORT không bán vị trí ưu tiên và không có hình thức trả phí để lên đầu',
    ]) {
      expect(sort).toContain(phrase);
    }
  });

  it('AC-4: BAO_MAT contains all 11 required section ids', () => {
    const ids = LEGAL_DOCS.BAO_MAT.sections.map((s) => s.id);
    for (const required of [
      'muc-dich',
      'pham-vi-su-dung',
      'thoi-gian-luu',
      'nguoi-truy-cap',
      'bien-phap',
      'xem-sua',
      'xoa-han-che',
      'khieu-nai-du-lieu',
      'ben-kiem-soat',
      'ra-nuoc-ngoai',
      'tre-em',
    ]) {
      expect(ids).toContain(required);
    }
  });

  it('AC-5: BAO_MAT states cross-border transfers, children law, visibility and data rights deadlines', () => {
    const retention = sectionText(LEGAL_DOCS.BAO_MAT, 'thoi-gian-luu');
    expect(retention).toContain('Ứng dụng và trang quản trị hiện chưa có chức năng tự xóa tài khoản');
    expect(retention).not.toContain('Người dùng đã xóa');

    const access = sectionText(LEGAL_DOCS.BAO_MAT, 'nguoi-truy-cap');
    for (const phrase of [
      'Chủ sân và nhân viên đơn vị thấy tên và số điện thoại của khách đặt sân',
      'ngay khi bạn gửi yêu cầu xin vào trận, host thấy tên, số điện thoại và điểm uy tín của bạn',
      'người dùng đã đăng nhập xem chi tiết trận thấy tên của bạn, không thấy số điện thoại',
      'Admin của MONSPORT thấy tên, số điện thoại và vai trò',
    ]) {
      expect(access).toContain(phrase);
    }

    const crossBorder = sectionText(LEGAL_DOCS.BAO_MAT, 'ra-nuoc-ngoai');
    for (const phrase of [
      'lưu trên máy chủ Google Cloud tại Singapore',
      'dùng Google để đăng nhập',
      'Web Push đi qua dịch vụ đẩy của Google, Apple, Mozilla hoặc Microsoft',
      'kết nối AI client qua MCP, dữ liệu tên, booking, trận và phòng chờ đi tới AI client đó; số điện thoại, mật khẩu và email không được gửi',
      'nhà cung cấp SMS, hiện chưa bật gửi thật',
      'tải font từ Google Fonts',
    ]) {
      expect(crossBorder).toContain(phrase);
    }

    const children = sectionText(LEGAL_DOCS.BAO_MAT, 'tre-em');
    for (const phrase of [
      'Theo Điều 24 Luật 91/2025/QH15, người đại diện theo pháp luật thực hiện các quyền về dữ liệu cá nhân thay trẻ em',
      'công bố, tiết lộ thông tin về đời sống riêng tư, bí mật cá nhân của trẻ từ đủ 7 tuổi trở lên cần sự đồng ý của cả trẻ em và người đại diện theo pháp luật',
      'Hiện tại ứng dụng MONSPORT chưa xác minh tuổi của người dùng khi đăng ký',
      'khi kênh tiếp nhận chính thức mở',
    ]) {
      expect(children).toContain(phrase);
    }
    expect(children).not.toContain('khoản 1');
    expect(children).not.toContain('khoản 2');

    const viewEdit = sectionText(LEGAL_DOCS.BAO_MAT, 'xem-sua');
    for (const phrase of [
      'Ứng dụng chỉ hiển thị tên và vai trò đang đăng nhập cùng danh sách booking và trận của bạn',
      'chưa có chức năng tự xem đầy đủ hồ sơ, tự sửa thông tin cá nhân hay tự tải bản sao dữ liệu',
      'phản hồi trong 2 ngày làm việc và hoàn thành việc xem, sửa hoặc cung cấp dữ liệu trong 10 ngày',
      'qua bên xử lý hoặc bên thứ ba, thời hạn là 15 ngày',
      'gia hạn tối đa một lần thêm 10 ngày kèm lý do',
    ]) {
      expect(viewEdit).toContain(phrase);
    }

    const deleteRestrict = sectionText(LEGAL_DOCS.BAO_MAT, 'xoa-han-che');
    for (const phrase of [
      'Trên phiên bản web, người dùng không phải nhân viên có thể tắt thông báo Web Push',
      'thu hồi mã truy cập MCP, kết nối OAuth hoặc gỡ liên kết Google',
      'chưa có trên phiên bản di động (/app/)',
      'Ứng dụng chưa có chức năng tự xóa tài khoản, tự xóa dữ liệu hay tự hạn chế xử lý',
      'phản hồi mọi yêu cầu trong 2 ngày làm việc',
      'thời hạn rút đồng ý, hạn chế, phản đối hoặc yêu cầu bảo vệ là 15 ngày',
      'qua bên xử lý hoặc bên thứ ba, thời hạn rút đồng ý, hạn chế hoặc phản đối là 20 ngày',
      'gia hạn tối đa một lần thêm 15 ngày và thông báo rõ lý do',
      'thời hạn xóa dữ liệu là 20 ngày, hoặc 30 ngày nếu qua bên xử lý hoặc bên thứ ba',
      'Thời hạn xóa có thể gia hạn tối đa một lần thêm 20 ngày và thông báo rõ lý do',
    ]) {
      expect(deleteRestrict).toContain(phrase);
    }
  });

  it('AC-6: LIEN_HE states contact info, complaint steps, deadlines, negotiation and not-open notice', () => {
    const text = LEGAL_DOCS.LIEN_HE.sections.flatMap((s) => s.paragraphs).join('\n');
    for (const phrase of [
      `Đơn vị tiếp nhận: ${OPERATOR_INFO.name}.`,
      `Địa chỉ: ${OPERATOR_INFO.address}.`,
      `Email: ${OPERATOR_INFO.email}.`,
      `Số điện thoại: ${OPERATOR_INFO.phone}.`,
      'Bước 1:',
      'Bước 2:',
      'gửi phản hồi đầu trong 2 ngày làm việc',
      'khiếu nại về booking là trong 7 ngày làm việc',
      'vấn đề về tài khoản là trong 7 ngày làm việc',
      'xem, sửa hoặc cung cấp dữ liệu là 10 ngày',
      'rút đồng ý, hạn chế hoặc phản đối xử lý dữ liệu cá nhân là 15 ngày',
      'xóa dữ liệu cá nhân là 20 ngày',
      'cam kết thương lượng trong 7 ngày làm việc',
      'Kênh tiếp nhận chính thức chưa mở, và các thời hạn áp dụng từ khi MONSPORT công bố đầu mối liên hệ.',
    ]) {
      expect(text).toContain(phrase);
    }
  });

  it('AC-7: OPERATOR_INFO fields are placeholder and no legal text invents company or contact details', () => {
    expect(Object.keys(OPERATOR_INFO).sort()).toEqual(['address', 'email', 'name', 'phone', 'taxCode']);
    for (const value of Object.values(OPERATOR_INFO)) {
      expect(value).toBe('Đang cập nhật');
    }

    const texts: string[] = [PRIVACY_NOTICE];
    for (const doc of Object.values(LEGAL_DOCS)) {
      texts.push(doc.title);
      for (const section of doc.sections) {
        texts.push(section.heading, ...section.paragraphs);
      }
    }

    for (const text of texts) {
      expect(text).not.toMatch(/(?:\b0|\+84)[\d.\s-]{8,13}\d\b/);
      expect(text).not.toMatch(/\b1[89]00[\d.\s-]{4,8}\b/);
      expect(text).not.toMatch(/@/);
      expect(text).not.toMatch(/\b\d{10}(-\d{3})?\b/);
      expect(text).not.toMatch(/công ty\s*(tnhh|cổ phần)/i);
      expect(text).not.toMatch(/\bctcp\b/i);
      expect(text).not.toMatch(/hộ kinh doanh/i);
    }
  });
});
