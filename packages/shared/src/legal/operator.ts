export interface OperatorInfo {
  name: string;
  taxCode: string;
  address: string;
  email: string;
  phone: string;
}

export const OPERATOR_INFO: OperatorInfo = {
  name: 'Đang cập nhật',
  taxCode: 'Đang cập nhật',
  address: 'Đang cập nhật',
  email: 'Đang cập nhật',
  phone: 'Đang cập nhật',
};

export interface LegalSection {
  id: string;
  heading: string;
  paragraphs: readonly string[];
}

export interface LegalDoc {
  title: string;
  path: '/quy-che' | '/chinh-sach-bao-mat' | '/lien-he';
  sections: readonly LegalSection[];
}
