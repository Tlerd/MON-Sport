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
    expect(LEGAL_DOCS_VERSION).toBe('2026-12-03');
    expect(LEGAL_DOCS_EFFECTIVE).toMatch(/^\d{2}\/\d{2}\/\d{4}$/);
    expect(LEGAL_DOCS_EFFECTIVE).toBe('03/12/2026');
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
    for (const phrase of ['MONSPORT', 'chủ sân', 'nhân viên đơn vị', 'người chơi']) {
      expect(roles).toContain(phrase);
    }

    const booking = sectionText(LEGAL_DOCS.QUY_CHE, 'dat-san');
    for (const phrase of ['30 phút', '1 giờ', '2 giờ', '1 giờ trước giờ bắt đầu']) {
      expect(booking).toContain(phrase);
    }

    const payment = sectionText(LEGAL_DOCS.QUY_CHE, 'thanh-toan');
    for (const phrase of ['không thu tiền', 'tại sân', 'không giữ tiền', 'không hoàn tiền']) {
      expect(payment).toContain(phrase);
    }

    const cancel = sectionText(LEGAL_DOCS.QUY_CHE, 'huy');
    for (const phrase of [
      'Chờ xác nhận',
      'Đã xác nhận',
      '6 giờ',
      'từ chối',
      'hết hạn',
      'host hủy trận',
      'Đã hủy',
      'Người ghép trận',
      'rời trận',
      'trước giờ bắt đầu',
    ]) {
      expect(cancel).toContain(phrase);
    }

    const sort = sectionText(LEGAL_DOCS.QUY_CHE, 'xep-thu-tu');
    for (const phrase of ['tên A đến Z', 'giờ bắt đầu', 'trả phí để lên đầu']) {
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

  it('AC-5: BAO_MAT states cross-border transfers, children law, and data rights deadlines', () => {
    const crossBorder = sectionText(LEGAL_DOCS.BAO_MAT, 'ra-nuoc-ngoai');
    for (const phrase of [
      'Google Cloud',
      'Singapore',
      'Google',
      'Apple',
      'Mozilla',
      'Microsoft',
      'MCP',
      'SMS',
      'chưa bật gửi thật',
    ]) {
      expect(crossBorder).toContain(phrase);
    }

    const children = sectionText(LEGAL_DOCS.BAO_MAT, 'tre-em');
    for (const phrase of ['Luật 91/2025/QH15', 'Điều 24', 'khoản 1', 'chưa xác minh tuổi']) {
      expect(children).toContain(phrase);
    }

    const viewEdit = sectionText(LEGAL_DOCS.BAO_MAT, 'xem-sua');
    for (const phrase of ['2 ngày làm việc', '10 ngày']) {
      expect(viewEdit).toContain(phrase);
    }

    const deleteRestrict = sectionText(LEGAL_DOCS.BAO_MAT, 'xoa-han-che');
    for (const phrase of ['15 ngày', 'rút đồng ý', 'hạn chế', '20 ngày', 'xóa']) {
      expect(deleteRestrict).toContain(phrase);
    }
  });

  it('AC-6: LIEN_HE states contact info, complaint steps, deadlines, negotiation and not-open notice', () => {
    const text = LEGAL_DOCS.LIEN_HE.sections.flatMap((s) => s.paragraphs).join('\n');
    for (const phrase of [
      OPERATOR_INFO.name,
      OPERATOR_INFO.address,
      OPERATOR_INFO.email,
      OPERATOR_INFO.phone,
      'Bước 1',
      'Bước 2',
      '2 ngày làm việc',
      'booking',
      'tài khoản',
      'dữ liệu cá nhân',
      '7 ngày làm việc',
      '10 ngày',
      '15 ngày',
      '20 ngày',
      'chưa mở',
      'Kênh tiếp nhận chính thức chưa mở, và các thời hạn áp dụng từ khi MONSPORT công bố đầu mối liên hệ.',
    ]) {
      expect(text).toContain(phrase);
    }
  });

  it('AC-7: OPERATOR_INFO fields are placeholder and no legal text invents company or contact details', () => {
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
      expect(text).not.toMatch(/\b0\d{8,9}\b/);
      expect(text).not.toMatch(/@/);
      expect(text).not.toMatch(/\b\d{10}(-\d{3})?\b/);
      expect(text).not.toContain('Công ty TNHH');
      expect(text).not.toContain('Công ty Cổ phần');
    }
  });
});
