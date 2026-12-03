import { BAO_MAT } from './bao-mat.ts';
import { LIEN_HE } from './lien-he.ts';
import { type LegalDoc, type LegalSection, OPERATOR_INFO, type OperatorInfo } from './operator.ts';
import { QUY_CHE } from './quy-che.ts';

export const LEGAL_DOCS_VERSION = '2026-12-03';
export const LEGAL_DOCS_EFFECTIVE = '03/12/2026';

export { OPERATOR_INFO, type OperatorInfo, type LegalDoc, type LegalSection };

export const LEGAL_DOCS: {
  QUY_CHE: LegalDoc;
  BAO_MAT: LegalDoc;
  LIEN_HE: LegalDoc;
} = {
  QUY_CHE,
  BAO_MAT,
  LIEN_HE,
};
