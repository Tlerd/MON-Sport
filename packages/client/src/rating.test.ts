import { expect, test } from 'vitest';
import { RATE_WINDOW_DAYS, type MyBookingView } from '@monsport/shared';
import { canRateBooking, formatReputation } from '@monsport/client';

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

test('AC-1: formatReputation formats undefined, rated with no-shows, no-shows only, and all zeros', () => {
  expect(formatReputation(undefined)).toBe('Chưa có đánh giá');
  expect(formatReputation({ ratingAvg: 4.5, ratingCount: 12, noShowCount: 1 })).toBe('4,5 ★ (12) · 1 lần vắng');
  expect(formatReputation({ ratingAvg: null, ratingCount: 0, noShowCount: 2 })).toBe('Chưa có sao · 2 lần vắng');
  expect(formatReputation({ ratingAvg: 0, ratingCount: 0, noShowCount: 0 })).toBe('Chưa có đánh giá');
});

test('AC-2: canRateBooking allows rating from startAt through 7 days later and rejects invalid states', () => {
  const startMs = Date.parse(baseBooking.startAt);
  const windowMs = RATE_WINDOW_DAYS * 24 * 60 * 60 * 1000;

  expect(canRateBooking(baseBooking, new Date(startMs))).toBe(true);
  expect(canRateBooking(baseBooking, new Date(startMs + windowMs))).toBe(true);

  expect(canRateBooking({ ...baseBooking, match: null }, new Date(startMs))).toBe(false);
  expect(
    canRateBooking({ ...baseBooking, match: { ...baseMatch, status: 'CANCELLED' } }, new Date(startMs)),
  ).toBe(false);
  expect(canRateBooking({ ...baseBooking, status: 'PENDING' }, new Date(startMs))).toBe(false);
  expect(canRateBooking(baseBooking, new Date(startMs - 1))).toBe(false);
  expect(canRateBooking(baseBooking, new Date(startMs + windowMs + 1))).toBe(false);
});
