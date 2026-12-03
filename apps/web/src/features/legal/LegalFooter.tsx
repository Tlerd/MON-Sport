import { LEGAL_DOCS } from '@monsport/shared';
import { Link } from 'react-router';

const FOOTER_DOCS = [LEGAL_DOCS.QUY_CHE, LEGAL_DOCS.BAO_MAT, LEGAL_DOCS.LIEN_HE] as const;

export function LegalFooter() {
  return (
    <footer className="site-foot">
      <nav aria-label="Thông tin pháp lý">
        {FOOTER_DOCS.map((doc) => (
          <Link key={doc.path} to={doc.path}>
            {doc.title}
          </Link>
        ))}
      </nav>
    </footer>
  );
}
