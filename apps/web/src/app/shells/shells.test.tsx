import { LEGAL_DOCS, type Role } from '@monsport/shared';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { MemoryRouter, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ToastProvider } from '../../components/Toast.tsx';
import { SessionProvider } from '../session.tsx';
import { AdminShell } from './AdminShell.tsx';
import { OwnerShell } from './OwnerShell.tsx';
import { PlayerShell } from './PlayerShell.tsx';

function stubNarrow(matches: boolean) {
  vi.stubGlobal(
    'matchMedia',
    vi.fn((query: string) => ({
      matches: query.includes('719px') ? matches : false,
      media: query,
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      addListener: vi.fn(),
      removeListener: vi.fn(),
      onchange: null,
      dispatchEvent: vi.fn(),
    })),
  );
}

function stubAuth(role: Role | null, bookings: Array<{ status: string }> = []) {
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
      if (url === '/api/owner/bookings') {
        return Promise.resolve({ ok: true, status: 200, json: () => Promise.resolve(bookings) });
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

  it('AC-2: OwnerShell shows narrow tab row with Tổng quan, Yêu cầu (with pending badge), Lịch sân, Doanh thu, Đơn vị on narrow screens', async () => {
    stubNarrow(true);
    stubAuth('OWNER', [
      { status: 'PENDING' },
      { status: 'PENDING' },
      { status: 'CONFIRMED' },
    ]);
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
    const banner = screen.getByRole('banner');
    const nav = within(banner).getByRole('navigation', { name: 'Điều hướng chủ sân' });
    const links = within(nav).getAllByRole('link');
    expect(links).toHaveLength(5);
    expect(within(nav).getByRole('link', { name: 'Tổng quan' }).getAttribute('href')).toBe('/chu-san/tong-quan');
    const reqLink = within(nav).getByRole('link', { name: /Yêu cầu/ });
    expect(reqLink.getAttribute('href')).toBe('/chu-san/yeu-cau');
    expect(await within(reqLink).findByText('2')).toBeTruthy();
    expect(within(nav).getByRole('link', { name: 'Lịch sân' }).getAttribute('href')).toBe('/chu-san/lich');
    expect(within(nav).getByRole('link', { name: 'Doanh thu' }).getAttribute('href')).toBe('/chu-san/doanh-thu');
    expect(within(nav).getByRole('link', { name: 'Đơn vị' }).getAttribute('href')).toBe('/chu-san/don-vi');
  });

  it('AC-2: OwnerShell shows only Yêu cầu and Lịch sân in narrow tab row for STAFF', async () => {
    stubNarrow(true);
    stubAuth('STAFF', [{ status: 'PENDING' }]);
    render(
      <MemoryRouter initialEntries={['/chu-san/lich']}>
        <ToastProvider>
          <SessionProvider>
            <Routes>
              <Route element={<OwnerShell />}>
                <Route path="/chu-san/lich" element={<p>Lịch nhân viên</p>} />
              </Route>
            </Routes>
          </SessionProvider>
        </ToastProvider>
      </MemoryRouter>,
    );

    await screen.findByText('Lịch nhân viên');
    const banner = screen.getByRole('banner');
    const nav = within(banner).getByRole('navigation', { name: 'Điều hướng chủ sân' });
    const links = within(nav).getAllByRole('link');
    expect(links).toHaveLength(2);
    expect(within(nav).getByRole('link', { name: /Yêu cầu/ })).toBeTruthy();
    expect(within(nav).getByRole('link', { name: 'Lịch sân' })).toBeTruthy();
    expect(within(nav).queryByRole('link', { name: 'Tổng quan' })).toBeNull();
    expect(within(nav).queryByRole('link', { name: 'Doanh thu' })).toBeNull();
    expect(within(nav).queryByRole('link', { name: 'Đơn vị' })).toBeNull();
  });

  it('AC-2: AdminShell shows narrow tab row with Tổng quan and Tài khoản on narrow screens, and omits it on wide screens', async () => {
    stubNarrow(true);
    stubAuth('ADMIN');
    const first = render(
      <MemoryRouter initialEntries={['/admin']}>
        <ToastProvider>
          <SessionProvider>
            <Routes>
              <Route element={<AdminShell />}>
                <Route path="/admin" element={<p>Nội dung quản trị</p>} />
              </Route>
            </Routes>
          </SessionProvider>
        </ToastProvider>
      </MemoryRouter>,
    );

    await screen.findByText('Nội dung quản trị');
    const banner = screen.getByRole('banner');
    const nav = within(banner).getByRole('navigation', { name: 'Điều hướng quản trị' });
    const links = within(nav).getAllByRole('link');
    expect(links).toHaveLength(2);
    expect(within(nav).getByRole('link', { name: 'Tổng quan' }).getAttribute('href')).toBe('/admin');
    expect(within(nav).getByRole('link', { name: 'Tài khoản' }).getAttribute('href')).toBe('/admin/tai-khoan');
    first.unmount();

    stubNarrow(false);
    stubAuth('ADMIN');
    render(
      <MemoryRouter initialEntries={['/admin']}>
        <ToastProvider>
          <SessionProvider>
            <Routes>
              <Route element={<AdminShell />}>
                <Route path="/admin" element={<p>Nội dung quản trị</p>} />
              </Route>
            </Routes>
          </SessionProvider>
        </ToastProvider>
      </MemoryRouter>,
    );

    await screen.findByText('Nội dung quản trị');
    expect(within(screen.getByRole('banner')).queryByRole('navigation')).toBeNull();
  });

  it('AC-6: PlayerShell marks "Đội" tab, chat button, and drawer "Đội của tôi" / "Thành tích" with "Sắp ra mắt"', async () => {
    stubAuth('USER');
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
    const banner = screen.getByRole('banner');
    const doiTab = within(banner).getByRole('link', { name: 'Đội' });
    expect(within(doiTab).getByText('Sắp ra mắt')).toBeTruthy();

    const chatBtn = within(banner).getByRole('button', { name: /Tin nhắn.*Sắp ra mắt/ });
    expect(chatBtn).toBeTruthy();

    fireEvent.click(within(banner).getByRole('button', { name: 'Mở menu' }));
    const drawer = screen.getByRole('complementary', { name: 'Menu điều hướng' });
    expect(within(within(drawer).getByRole('button', { name: /Đội của tôi/ })).getByText('Sắp ra mắt')).toBeTruthy();
    expect(within(within(drawer).getByRole('button', { name: /Thành tích/ })).getByText('Sắp ra mắt')).toBeTruthy();
  });
});
