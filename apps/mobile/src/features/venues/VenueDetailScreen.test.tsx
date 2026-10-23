import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../lib/api';
import * as sessionModule from '../../lib/session';
import type { ShellContextType } from '../../lib/shell-context';
import { VenueDetailScreen } from './VenueDetailScreen';

describe('VenueDetailScreen', () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  const mockContext: ShellContextType = {
    setTitle: vi.fn(),
    setOnBack: vi.fn(),
    setTopBarActions: vi.fn(),
    setIsSheetOpen: vi.fn(),
    unreadNotifications: 0,
    pendingRequests: 0,
    refreshCounts: vi.fn(),
  };

  const mockVenue = {
    id: 'v1',
    name: 'Cầu lông A',
    address: '12 Lê Lợi, Q.1',
    phone: '0912345678',
    opensAt: 17 * 60, // 17:00
    closesAt: 20 * 60, // 20:00
    courts: [
      { id: 'c1', name: 'Sân 1', sport: 'BADMINTON' as const, priceNormal: 80000, pricePeak: 120000 },
    ],
  };

  it('renders venue details, slots, and tapping a slot reveals ActionBar', async () => {
    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'u1', name: 'An', role: 'USER' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    vi.spyOn(apiModule, 'api').mockImplementation((url: string) => {
      if (url.includes('/api/venues')) return Promise.resolve([mockVenue]);
      if (url.includes('/api/courts/c1/availability')) {
        return Promise.resolve({
          free: [
            {
              startAt: '2026-10-23T17:00:00+07:00',
              endAt: '2026-10-23T19:00:00+07:00',
            },
          ],
        });
      }
      if (url.includes('/api/matches')) return Promise.resolve([]);
      return Promise.resolve([]);
    });

    render(
      <MemoryRouter initialEntries={['/san/v1']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/san/:venueId" element={<VenueDetailScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(await screen.findByText('12 Lê Lợi, Q.1 · 17:00–20:00')).toBeDefined();
    expect(screen.getByText('Sân 1')).toBeDefined();

    // 17:00 slot is free
    const freeSlot = await screen.findByRole('button', { name: /Sân 1 17:00 trống/ });
    expect(freeSlot).toBeDefined();

    // Click free slot
    fireEvent.click(freeSlot);

    // Action bar appears
    expect(screen.getByRole('button', { name: 'Gửi yêu cầu' })).toBeDefined();

    // Click Gửi yêu cầu to open sheet
    fireEvent.click(screen.getByRole('button', { name: 'Gửi yêu cầu' }));
    expect(screen.getByRole('heading', { name: 'Gửi yêu cầu đặt sân' })).toBeDefined();
    expect(screen.getByText(/Chủ sân xác nhận trước 22:00 hôm nay/)).toBeDefined();
  });

  it('with a fixed now, the Tối chip is selected for tomorrow, and the scroll position of a row is the offset of the 17:00 cell', async () => {
    const fixedNow = new Date('2026-10-23T10:00:00+07:00');

    const fullVenue = {
      id: 'v1',
      name: 'Cầu lông A',
      address: '12 Lê Lợi, Q.1',
      phone: '0912345678',
      opensAt: 6 * 60, // 06:00
      closesAt: 23 * 60, // 23:00
      courts: [
        { id: 'c1', name: 'Sân 1', sport: 'BADMINTON' as const, priceNormal: 80000, pricePeak: 120000 },
      ],
    };

    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'u1', name: 'An', role: 'USER' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    vi.spyOn(apiModule, 'api').mockImplementation((url: string) => {
      if (url.includes('/api/venues')) return Promise.resolve([fullVenue]);
      if (url.includes('/api/courts/c1/availability')) return Promise.resolve({ free: [] });
      if (url.includes('/api/matches')) return Promise.resolve([]);
      return Promise.resolve([]);
    });

    const { container } = render(
      <MemoryRouter initialEntries={['/san/v1']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/san/:venueId" element={<VenueDetailScreen now={fixedNow} />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(await screen.findByText('12 Lê Lợi, Q.1 · 06:00–23:00')).toBeDefined();

    const courtRow = container.querySelector('[data-court-row="c1"]') as HTMLElement;
    expect(courtRow).toBeDefined();

    const cell17 = courtRow.querySelector('[data-minute="1020"]') as HTMLElement;
    expect(cell17).toBeDefined();
    Object.defineProperty(cell17, 'offsetLeft', { value: 770, configurable: true });

    // Switch date to tomorrow (24/10)
    const tomorrowBtn = screen.getByRole('button', { name: /24\/10/i });
    fireEvent.click(tomorrowBtn);

    // Tối chip is selected for tomorrow
    const toiChip = await screen.findByRole('button', { name: /Tối 17–23/i });
    expect(toiChip).toBeDefined();
    expect(toiChip.style.backgroundColor).toBe('var(--color-primary)');

    // Scroll position of the row is the offset of the 17:00 cell
    expect(courtRow.scrollLeft).toBe(cell17.offsetLeft);
  });

  it('pins that with now = 18:10 today, the first visible or scrolled-to cell is 18:00', async () => {
    const fixedNow = new Date('2026-10-23T18:10:00+07:00');

    const fullVenue = {
      id: 'v1',
      name: 'Cầu lông A',
      address: '12 Lê Lợi, Q.1',
      phone: '0912345678',
      opensAt: 6 * 60, // 06:00
      closesAt: 23 * 60, // 23:00
      courts: [
        { id: 'c1', name: 'Sân 1', sport: 'BADMINTON' as const, priceNormal: 80000, pricePeak: 120000 },
      ],
    };

    vi.spyOn(sessionModule, 'useSession').mockReturnValue({
      user: { id: 'u1', name: 'An', role: 'USER' },
      setUser: vi.fn(),
      login: vi.fn(),
      logout: vi.fn(),
      refresh: vi.fn(),
      loading: false,
    });

    vi.spyOn(apiModule, 'api').mockImplementation((url: string) => {
      if (url.includes('/api/venues')) return Promise.resolve([fullVenue]);
      if (url.includes('/api/courts/c1/availability')) return Promise.resolve({ free: [] });
      if (url.includes('/api/matches')) return Promise.resolve([]);
      return Promise.resolve([]);
    });

    const offsetLeftSpy = vi
      .spyOn(HTMLElement.prototype, 'offsetLeft', 'get')
      .mockImplementation(function (this: HTMLElement) {
        const m = this.getAttribute('data-minute');
        if (m) return (Number(m) - 360) * 2;
        return 0;
      });

    const { container } = render(
      <MemoryRouter initialEntries={['/san/v1']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/san/:venueId" element={<VenueDetailScreen now={fixedNow} />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    expect(await screen.findByText('12 Lê Lợi, Q.1 · 06:00–23:00')).toBeDefined();

    const courtRow = container.querySelector('[data-court-row="c1"]') as HTMLElement;
    expect(courtRow).toBeDefined();

    const cell18 = courtRow.querySelector('[data-minute="1080"]') as HTMLElement;
    expect(cell18).toBeDefined();

    // With now = 18:10 today, the first visible or scrolled-to cell is 18:00
    expect(courtRow.scrollLeft).toBe(cell18.offsetLeft);

    // The Tối window chip is selected and stays in sync
    const toiChip = await screen.findByRole('button', { name: /Tối 17–23/i });
    expect(toiChip).toBeDefined();
    expect(toiChip.style.backgroundColor).toBe('var(--color-primary)');

    // Scrolling to an earlier window (e.g. Sáng 08:00) keeps the window chips in sync
    const cell08 = courtRow.querySelector('[data-minute="480"]') as HTMLElement;
    courtRow.scrollLeft = cell08.offsetLeft;
    fireEvent.scroll(courtRow);

    const sangChip = await screen.findByRole('button', { name: /Sáng 06–12/i });
    expect(sangChip.style.backgroundColor).toBe('var(--color-primary)');

    offsetLeftSpy.mockRestore();
  });
});
