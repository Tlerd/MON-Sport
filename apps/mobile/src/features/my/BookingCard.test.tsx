import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { MyBookingView } from '@monsport/shared';
import { BookingCard } from './BookingCard';

const baseMatch: NonNullable<MyBookingView['match']> = {
  id: '0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5d',
  status: 'OPEN',
  capacity: 4,
  joinedCount: 1,
  pricePerSlot: 50_000,
};

const baseBooking: MyBookingView = {
  id: '0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b',
  courtId: '0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5c',
  startAt: '2026-11-20T20:00:00+07:00',
  endAt: '2026-11-20T21:00:00+07:00',
  status: 'CONFIRMED',
  source: 'APP',
  priceTotal: 120_000,
  confirmDeadline: null,
  confirmedAt: '2026-11-20T10:00:00+07:00',
  cancelledAt: null,
  createdAt: '2026-11-20T08:00:00+07:00',
  courtName: 'Sân 1',
  venueName: 'Cầu lông A',
  venuePhone: '0911111111',
  sport: 'BADMINTON',
  match: baseMatch,
};

describe('BookingCard', () => {
  afterEach(() => {
    cleanup();
  });

  it('AC-5: shows a 44px "Chấm điểm" button inside the rating window and calls onRate, and hides it before start or when match is null', () => {
    const onRate = vi.fn();
    const insideWindow = new Date('2026-11-21T20:00:00+07:00');

    const { rerender } = render(
      <BookingCard booking={baseBooking} now={insideWindow} onCancel={vi.fn()} onRate={onRate} />,
    );

    const rateButton = screen.getByRole('button', { name: 'Chấm điểm' });
    expect(rateButton.style.minHeight).toBe('44px');
    fireEvent.click(rateButton);
    expect(onRate).toHaveBeenCalledTimes(1);
    expect(onRate).toHaveBeenCalledWith(baseBooking);

    const beforeStart = new Date('2026-11-20T19:59:59+07:00');
    rerender(
      <BookingCard booking={baseBooking} now={beforeStart} onCancel={vi.fn()} onRate={onRate} />,
    );
    expect(screen.queryByRole('button', { name: 'Chấm điểm' })).toBeNull();

    rerender(
      <BookingCard booking={{ ...baseBooking, match: null }} now={insideWindow} onCancel={vi.fn()} onRate={onRate} />,
    );
    expect(screen.queryByRole('button', { name: 'Chấm điểm' })).toBeNull();
  });
});
