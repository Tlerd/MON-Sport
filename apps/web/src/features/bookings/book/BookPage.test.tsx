import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { MemoryRouter, Route, Routes } from 'react-router';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { BookPage } from './BookPage.tsx';

describe('BookPage (F-017)', () => {
  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: true, toFake: ['Date'] });
    vi.setSystemTime(new Date('2026-11-20T22:30:00Z'));
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  const venue = {
    id: '0199a1b2-0000-7000-8000-000000000001',
    name: 'Cầu lông A',
    address: '123 Đường 3/2',
    phone: '0912345678',
    opensAt: 360,
    closesAt: 1380,
    courts: [
      {
        id: 'court-1',
        venueId: '0199a1b2-0000-7000-8000-000000000001',
        name: 'Sân 1',
        sport: 'BADMINTON' as const,
        priceNormal: 50_000,
        pricePeak: 70_000,
      },
    ],
  };

  const user = {
    id: '0199a1b2-0000-7000-8000-000000000002',
    name: 'An',
    role: 'USER' as const,
    consentRequired: false,
  };

  let currentUser: typeof user | null = user;

  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.useRealTimers();
  });

  function setupFetch(options: { authed?: boolean; phone?: string; freeGap?: boolean } = {}) {
    currentUser = options.authed ? user : null;
    const v = options.phone ? { ...venue, phone: options.phone } : venue;
    const fetchMock = vi.fn((url: string) => {
      if (url === '/api/auth/me') {
        if (options.authed) {
          return Promise.resolve({ ok: true, status: 200, json: () => Promise.resolve(user) });
        }
        return Promise.resolve({ ok: false, status: 401, json: () => Promise.resolve({ message: 'Bạn cần đăng nhập' }) });
      }
      if (url === '/api/venues') {
        return Promise.resolve({ ok: true, status: 200, json: () => Promise.resolve([v]) });
      }
      if (url.startsWith('/api/courts/court-1/availability')) {
        const u = new URL(url, 'http://localhost');
        const qDate = u.searchParams.get('date') ?? '2026-11-21';
        const free = options.freeGap
          ? [
              {
                startAt: new Date(`${qDate}T06:00:00+07:00`).toISOString(),
                endAt: new Date(`${qDate}T11:00:00+07:00`).toISOString(),
              },
              {
                startAt: new Date(`${qDate}T12:00:00+07:00`).toISOString(),
                endAt: new Date(`${qDate}T23:00:00+07:00`).toISOString(),
              },
            ]
          : [
              {
                startAt: new Date(`${qDate}T06:00:00+07:00`).toISOString(),
                endAt: new Date(`${qDate}T23:00:00+07:00`).toISOString(),
              },
            ];
        return Promise.resolve({
          ok: true,
          status: 200,
          json: () => Promise.resolve({ courtId: 'court-1', free }),
        });
      }
      return Promise.resolve({ ok: true, status: 200, json: () => Promise.resolve([]) });
    });
    vi.stubGlobal('fetch', fetchMock);
    return fetchMock;
  }

  function renderPage(initialPath = `/san/${venue.id}`) {
    return render(
      <MemoryRouter initialEntries={[initialPath]}>
        <Routes>
          <Route path="/san/:id" element={<BookPage user={currentUser} />} />
        </Routes>
      </MemoryRouter>,
    );
  }

  it('AC-3: pick 16:30 of Sân 1 in Chiều, set the duration select to value 60 ("1 giờ"), click the Tối window chip: the summary shows "16:30–17:30" and 16:30 of Sân 1 stays selected', async () => {
    setupFetch({ authed: true });
    renderPage();

    expect(await screen.findByRole('heading', { name: 'Cầu lông A' })).toBeTruthy();

    const chieuChip = await screen.findByRole('button', { name: /^Chiều/ });
    fireEvent.click(chieuChip);

    const cell1630 = await screen.findByLabelText('Sân 1 16:30 trống');
    fireEvent.click(cell1630);

    const durationSelect = screen.getByLabelText('Thời lượng') as HTMLSelectElement;
    fireEvent.change(durationSelect, { target: { value: '60' } });
    expect(durationSelect.value).toBe('60');

    const toiChip = screen.getByRole('button', { name: /^Tối/ });
    fireEvent.click(toiChip);

    expect(screen.getByText('16:30–17:30')).toBeTruthy();

    fireEvent.click(screen.getByRole('button', { name: /^Chiều/ }));
    const cell1630After = screen.getByLabelText('Sân 1 16:30 trống');
    expect(cell1630After.classList.contains('on')).toBe(true);
    expect(cell1630After.getAttribute('aria-pressed')).toBe('true');
  });

  it('AC-4: venue phone 0912345678, opens 06:00–23:00, notice text in full with no selection', async () => {
    setupFetch({ authed: true, phone: '0912345678' });
    renderPage();

    expect(await screen.findByRole('heading', { name: 'Cầu lông A' })).toBeTruthy();
    expect(screen.getByText('App mới ra mắt. Hãy gọi chủ sân và xem kỹ thông tin trước khi đặt.')).toBeTruthy();
    expect(screen.getAllByText('Chưa chọn')).toHaveLength(2);
  });

  it('AC-5: after picking a free cell a link with href "tel:0912345678" and text "Gọi chủ sân"', async () => {
    setupFetch({ authed: true, phone: '0912345678' });
    renderPage();

    expect(await screen.findByRole('heading', { name: 'Cầu lông A' })).toBeTruthy();

    const submitBtn = screen.getByRole('button', { name: 'Gửi yêu cầu' });
    const summarySection = submitBtn.closest('section')!;
    expect(within(summarySection).queryByRole('link', { name: 'Gọi chủ sân' })).toBeNull();

    const chieuChip = await screen.findByRole('button', { name: /^Chiều/ });
    fireEvent.click(chieuChip);
    const cell1630 = await screen.findByLabelText('Sân 1 16:30 trống');
    fireEvent.click(cell1630);

    const callLink = await within(summarySection).findByRole('link', { name: 'Gọi chủ sân' });
    expect(callLink.getAttribute('href')).toBe('tel:0912345678');
  });

  it('changing duration hides starts that do not fit and clears selectedStart if it no longer fits', async () => {
    setupFetch({ authed: true, freeGap: true });
    renderPage();

    expect(await screen.findByRole('heading', { name: 'Cầu lông A' })).toBeTruthy();

    const cell1000 = await screen.findByLabelText('Sân 1 10:00 trống');
    fireEvent.click(cell1000);
    expect(screen.getByText('10:00–11:00')).toBeTruthy();

    const durationSelect = screen.getByLabelText('Thời lượng') as HTMLSelectElement;
    fireEvent.change(durationSelect, { target: { value: '90' } });
    expect(durationSelect.value).toBe('90');
    expect(screen.queryByText('10:00–11:30')).toBeNull();
    expect(screen.getByText('Chưa chọn')).toBeTruthy();

    fireEvent.change(durationSelect, { target: { value: '180' } });
    const toiChip = screen.getByRole('button', { name: /^Tối/ });
    fireEvent.click(toiChip);
    expect(screen.queryByLabelText(/^Sân 1 22:00/)).toBeNull();
    expect(screen.getByLabelText('Sân 1 20:00 trống')).toBeTruthy();
  });

  it('the last hour before closing can be booked, and 22:30 is not offered', async () => {
    setupFetch({ authed: true });
    renderPage();

    expect(await screen.findByRole('heading', { name: 'Cầu lông A' })).toBeTruthy();

    const toiChip = await screen.findByRole('button', { name: /^Tối/ });
    fireEvent.click(toiChip);

    fireEvent.click(await screen.findByLabelText('Sân 1 22:00 trống'));
    expect(screen.getByText('22:00–23:00')).toBeTruthy();
    expect(screen.queryByLabelText(/Sân 1 22:30/)).toBeNull();
  });

  it('AC-4: shows pick-time hint next to disabled "Gửi yêu cầu" and hides it once price is shown', async () => {
    setupFetch({ authed: true });
    renderPage();

    expect(await screen.findByRole('heading', { name: 'Cầu lông A' })).toBeTruthy();
    const submitBtn = screen.getByRole('button', { name: 'Gửi yêu cầu' }) as HTMLButtonElement;
    expect(submitBtn.disabled).toBe(true);
    expect(screen.getByText('Bấm vào ô trống trên lưới giờ để chọn giờ.')).toBeTruthy();

    const cell0600 = await screen.findByLabelText('Sân 1 06:00 trống');
    fireEvent.click(cell0600);

    expect(submitBtn.disabled).toBe(false);
    expect(screen.queryByText('Bấm vào ô trống trên lưới giờ để chọn giờ.')).toBeNull();
  });
});
