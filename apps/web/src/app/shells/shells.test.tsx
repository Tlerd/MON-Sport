import { LEGAL_DOCS, type Role } from '@monsport/shared';
import { cleanup, render, screen, within } from '@testing-library/react';
import { MemoryRouter, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ToastProvider } from '../../components/Toast.tsx';
import { SessionProvider } from '../session.tsx';
import { OwnerShell } from './OwnerShell.tsx';
import { PlayerShell } from './PlayerShell.tsx';

function stubAuth(role: Role | null) {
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
}

function assertFooterLinks() {
  const footer = screen.getByRole('contentinfo');
  for (const doc of [LEGAL_DOCS.QUY_CHE, LEGAL_DOCS.BAO_MAT, LEGAL_DOCS.LIEN_HE]) {
    const link = within(footer).getByRole('link', { name: doc.title });
    expect(link.getAttribute('href')).toBe(doc.path);
  }
}

describe('Shells footer (F-043)', () => {
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it.each([null, 'USER'] as const)(
    'AC-9: PlayerShell renders a footer with all three legal links (%s)',
    async (role) => {
      stubAuth(role);
      render(
        <MemoryRouter initialEntries={['/']}>
          <ToastProvider>
            <SessionProvider>
              <Routes>
                <Route element={<PlayerShell />}>
                  <Route path="/" element={<p>Nội dung người chơi</p>} />
                </Route>
              </Routes>
            </SessionProvider>
          </ToastProvider>
        </MemoryRouter>,
      );

      await screen.findByText('Nội dung người chơi');
      assertFooterLinks();
    },
  );

  it.each(['OWNER', 'STAFF'] as const)(
    'AC-9: OwnerShell renders a footer with all three legal links (%s)',
    async (role) => {
      stubAuth(role);
      render(
        <MemoryRouter initialEntries={['/chu-san/tong-quan']}>
          <ToastProvider>
            <SessionProvider>
              <Routes>
                <Route element={<OwnerShell />}>
                  <Route path="/chu-san/tong-quan" element={<p>Nội dung chủ sân</p>} />
                </Route>
              </Routes>
            </SessionProvider>
          </ToastProvider>
        </MemoryRouter>,
      );

      await screen.findByText('Nội dung chủ sân');
      assertFooterLinks();
    },
  );
});
