import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from 'vitest';
import {
  addDaysYmd,
  bookingPrice,
  confirmDeadline,
  freeRanges,
  isLongEnough,
  isOnGrid,
  isRealDate,
  minuteOfDayVN,
  startOfDayVN,
  userCancelDecision,
  vnDateString,
  vnWeekRange,
} from '../../packages/shared/src/index.ts';

const vectors = JSON.parse(readFileSync(join(import.meta.dirname, 'vectors.json'), 'utf8'));

test('golden vectors match packages/shared freeRanges', () => {
  for (const item of vectors.freeRanges) {
    const actual = freeRanges({
      date: item.input.date,
      opensAt: item.input.opensAt,
      closesAt: item.input.closesAt,
      now: new Date(item.input.now),
      busy: item.input.busy.map((b) => ({ startAt: new Date(b.startAt), endAt: new Date(b.endAt) })),
    });
    expect(actual, item.name).toEqual(item.expected);
  }
});

test('golden vectors match packages/shared booking-time helpers', () => {
  for (const item of vectors.startOfDayVN) {
    expect(startOfDayVN(item.date).toISOString(), item.date).toBe(item.expected);
  }
  for (const item of vectors.minuteOfDayVN) {
    expect(minuteOfDayVN(new Date(item.at)), item.at).toBe(item.expected);
  }
  for (const item of vectors.isOnGrid) {
    expect(isOnGrid(new Date(item.at)), item.at).toBe(item.expected);
  }
  for (const item of vectors.isLongEnough) {
    expect(isLongEnough(new Date(item.startAt), new Date(item.endAt))).toBe(item.expected);
  }
  for (const item of vectors.bookingPrice) {
    expect(bookingPrice(new Date(item.startAt), new Date(item.endAt), item.priceNormal, item.pricePeak)).toBe(item.expected);
  }
  for (const item of vectors.confirmDeadline) {
    expect(confirmDeadline(new Date(item.requestedAt), new Date(item.startAt)).toISOString()).toBe(item.expected);
  }
  for (const item of vectors.userCancelDecision) {
    expect(userCancelDecision({ status: item.status, startAt: new Date(item.startAt) }, new Date(item.now))).toBe(item.expected);
  }
  for (const item of vectors.vnDateString) {
    expect(vnDateString(new Date(item.at)), item.at).toBe(item.expected);
  }
  for (const item of vectors.isRealDate) {
    expect(isRealDate(item.ymd), item.ymd).toBe(item.expected);
  }
  for (const item of vectors.addDaysYmd) {
    expect(addDaysYmd(item.ymd, item.days)).toBe(item.expected);
  }
  for (const item of vectors.vnWeekRange) {
    const r = vnWeekRange(item.ymd);
    expect({ weekStart: r.weekStart, weekEnd: r.weekEnd, from: r.from.toISOString(), to: r.to.toISOString() }).toEqual(item.expected);
  }
});
