import { LEGAL_DOCS_EFFECTIVE, LEGAL_DOCS_VERSION, type LegalDoc } from '@monsport/shared';

export interface LegalPageProps {
  doc: LegalDoc;
}

export function LegalPage({ doc }: LegalPageProps) {
  return (
    <div className="page narrow legal-page">
      <div className="page-head">
        <div>
          <span className="tag warn">Bản nháp, chưa vận hành chính thức</span>
          <h1>{doc.title}</h1>
          <p className="quiet">{`Phiên bản ${LEGAL_DOCS_VERSION}, hiệu lực ${LEGAL_DOCS_EFFECTIVE}`}</p>
        </div>
      </div>
      <article className="card pad legal-doc">
        {doc.sections.map((section) => (
          <section key={section.id} id={section.id} className="legal-section">
            <h2>{section.heading}</h2>
            {section.paragraphs.map((paragraph, index) => (
              <p key={`${section.id}-${index}`}>{paragraph}</p>
            ))}
          </section>
        ))}
      </article>
    </div>
  );
}
