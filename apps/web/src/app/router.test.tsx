import { LEGAL_DOCS, LEGAL_DOCS_EFFECTIVE, LEGAL_DOCS_VERSION, type Role } from '@monsport/shared';
import { cleanup, render, screen } from '@testing-library/react';
import { createMemoryRouter } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { App } from './App.tsx';
import { routes } from './router.tsx';

const ROLES: Array<Role | null> = [null, 'USER', 'OWNER', 'STAFF', 'ADMIN'];
const DOCS = Object.values(LEGAL_DOCS);

describe('Legal routes (F-043)', () => {
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it.each(
    ROLES.flatMap((role) => DOCS.map((doc) => ({ roleLabel: role ?? 'GUEST', role, doc }))),
  )(
    'AC-8: $roleLabel can open $doc.path and see title, draft label, version, and sections',
    async ({ role, doc }) => {
      vi.stubGlobal(
        'fetch',
        vi.fn((url: string) => {
          if (url === '/api/auth/me') {
            return role
              ? Promise.resolve({
                  ok: true,
                  status: 200,
                  json: () => Promise.resolve({ id: 'u-1', name: 'An', role }),
                })
              : Promise.resolve({
                  ok: false,
                  status: 401,
                  json: () => Promise.resolve({ message: 'Bạn cần đăng nhập' }),
                });
          }
          if (url === '/api/notifications') {
            return Promise.resolve({
              ok: true,
              status: 200,
              json: () => Promise.resolve({ unreadCount: 0, items: [] }),
            });
          }
          return Promise.resolve({ ok: true, status: 200, json: () => Promise.resolve([]) });
        }),
      );

      const router = createMemoryRouter(routes, { initialEntries: [doc.path] });
      render(<App router={router} />);

      expect(await screen.findByRole('heading', { level: 1, name: doc.title })).toBeTruthy();
      expect(screen.getByText('Bản nháp, chưa vận hành chính thức')).toBeTruthy();
      expect(
        screen.getByText(`Phiên bản ${LEGAL_DOCS_VERSION}, hiệu lực ${LEGAL_DOCS_EFFECTIVE}`),
      ).toBeTruthy();
      for (const section of doc.sections) {
        expect(screen.getByRole('heading', { level: 2, name: section.heading })).toBeTruthy();
      }
    },
  );
});
