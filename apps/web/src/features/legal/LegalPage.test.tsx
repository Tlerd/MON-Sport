import { LEGAL_DOCS, LEGAL_DOCS_EFFECTIVE, LEGAL_DOCS_VERSION } from '@monsport/shared';
import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { LegalPage } from './LegalPage.tsx';

describe('LegalPage (F-043)', () => {
  afterEach(() => {
    cleanup();
  });

  it.each(Object.values(LEGAL_DOCS))(
    'AC-8: renders $title with draft label, version, effective date, and every section',
    (doc) => {
      render(<LegalPage doc={doc} />);

      expect(screen.getByRole('heading', { level: 1, name: doc.title })).toBeTruthy();
      expect(screen.getByText('Bản nháp, chưa vận hành chính thức')).toBeTruthy();
      expect(
        screen.getByText(`Phiên bản ${LEGAL_DOCS_VERSION}, hiệu lực ${LEGAL_DOCS_EFFECTIVE}`),
      ).toBeTruthy();

      for (const section of doc.sections) {
        const heading = screen.getByRole('heading', { level: 2, name: section.heading });
        const container = heading.closest('section');
        expect(container).toBeTruthy();
        for (const paragraph of section.paragraphs) {
          expect(within(container!).getByText(paragraph)).toBeTruthy();
        }
      }
    },
  );
});
