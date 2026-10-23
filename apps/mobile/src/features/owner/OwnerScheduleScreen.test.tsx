import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { MemoryRouter, Outlet, Route, Routes } from 'react-router';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../lib/api.ts';
import type { ShellContextType } from '../../lib/shell-context.ts';
import { OwnerScheduleScreen } from './OwnerScheduleScreen.tsx';

const mockVenues = [
  {
    id: 'venue-1',
    name: 'Cầu lông A',
    address: '123 Đường 1',
    sport: 'BADMINTON',
    opensAt: 1020, // 17:00
    closesAt: 1200, // 20:00 (slots: 17:00, 18:00, 19:00)
    courts: [
      { id: 'court-1', name: 'Sân 1', priceNormal: 80000, pricePeak: 120000 },
    ],
  },
];

const todayVNStr = new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Ho_Chi_Minh' }).format(new Date());

const mockConfirmed = [
  {
    id: 'b-1',
    courtId: 'court-1',
    startAt: `${todayVNStr}T10:00:00.000Z`, // 17:00 VN
    endAt: `${todayVNStr}T11:00:00.000Z`, // 18:00 VN
    status: 'CONFIRMED',
    source: 'APP',
    priceTotal: 120_000,
    confirmDeadline: null,
    confirmedAt: '2026-11-20T10:00:00.000Z',
    cancelledAt: null,
    createdAt: '2026-11-20T09:00:00.000Z',
    paidAtVenue: true,
    customer: { name: 'An', phone: '0901234567' },
  },
];

describe('OwnerScheduleScreen', () => {
  const mockSetTitle = vi.fn();
  const mockSetOnBack = vi.fn();
  const mockSetTopBarActions = vi.fn();
  const mockRefreshCounts = vi.fn();

  const mockContext: ShellContextType = {
    setTitle: mockSetTitle,
    setOnBack: mockSetOnBack,
    setTopBarActions: mockSetTopBarActions,
    setIsSheetOpen: vi.fn(),
    unreadNotifications: 0,
    pendingRequests: 0,
    refreshCounts: mockRefreshCounts,
  };

  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  beforeEach(() => {
    vi.spyOn(apiModule, 'api').mockImplementation((path: string, options?: any) => {
      if (path.includes('/api/owner/venues')) {
        return Promise.resolve(mockVenues);
      }
      if (path.includes('/api/owner/bookings?status=CONFIRMED')) {
        return Promise.resolve(mockConfirmed);
      }
      if (path.includes('/api/owner/bookings?status=PENDING')) {
        return Promise.resolve([]);
      }
      if (path.includes('/api/owner/bookings') && options?.method === 'POST') {
        const body = JSON.parse(options.body);
        return Promise.resolve({
          id: 'b-new',
          courtId: body.courtId,
          startAt: body.startAt,
          endAt: body.endAt,
          status: 'CONFIRMED',
          source: 'PHONE',
          priceTotal: 120_000,
          customer: { name: body.customerName || 'Khách gọi', phone: body.customerPhone || null },
        });
      }
      return Promise.reject(new Error(`Unhandled api: ${path}`));
    });
  });

  const renderComponent = () =>
    render(
      <MemoryRouter initialEntries={['/chu-san/lich']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/chu-san/lich" element={<OwnerScheduleScreen />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

  it('renders date chips, court row with booked slot An and free slot Trống', async () => {
    renderComponent();

    expect(mockSetTitle).toHaveBeenCalledWith('Lịch sân');

    await waitFor(() => {
      expect(screen.getByText('Hôm qua')).toBeDefined();
      expect(screen.getByText('Hôm nay')).toBeDefined();
      expect(screen.getByText('Ngày mai')).toBeDefined();
      expect(screen.getByText('Sân 1')).toBeDefined();
      expect(screen.getByText('An')).toBeDefined();
      expect(screen.getAllByText('Trống').length).toBeGreaterThan(0);
    });
  });

  it('opens phone booking sheet when tapping a free slot, and saves booking', async () => {
    renderComponent();

    await waitFor(() => {
      expect(screen.getByText('An')).toBeDefined();
    });

    const freeSlotBtn = screen.getByLabelText(/Sân 1 18:00 trống/i);
    fireEvent.click(freeSlotBtn);

    // Sheet should be opened
    await waitFor(() => {
      expect(screen.getByText('Booking khách gọi điện')).toBeDefined();
    });

    // Fill customer name
    const nameInput = screen.getByLabelText(/Tên khách/i);
    fireEvent.change(nameInput, { target: { value: 'Bình' } });

    // Submit booking
    const saveBtn = screen.getByRole('button', { name: /Lưu booking/i });
    fireEvent.click(saveBtn);

    await waitFor(() => {
      expect(apiModule.api).toHaveBeenCalledWith('/api/owner/bookings', expect.objectContaining({ method: 'POST' }));
      expect(mockRefreshCounts).toHaveBeenCalled();
      expect(screen.getByText('Bình')).toBeDefined();
    });
  });

  it('disables slots before current time on today with label đã qua and displays window chips', async () => {
    // 18:30 VN time
    const fixedNow = new Date(`${todayVNStr}T11:30:00.000Z`); // 18:30 VN

    render(
      <MemoryRouter initialEntries={['/chu-san/lich']}>
        <Routes>
          <Route element={<Outlet context={mockContext} />}>
            <Route path="/chu-san/lich" element={<OwnerScheduleScreen now={fixedNow} />} />
          </Route>
        </Routes>
      </MemoryRouter>,
    );

    // Window chip
    await waitFor(() => {
      expect(screen.getByText(/Tối 17–20 · 0 chờ/)).toBeDefined();
    });

    // 18:00 is before 18:30, so 18:00 should be "đã qua"
    expect(screen.getByLabelText(/Sân 1 18:00 đã qua/i)).toBeDefined();
  });
});
