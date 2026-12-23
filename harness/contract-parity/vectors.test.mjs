import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from 'vitest';
import { issueSession } from '../../apps/api/src/modules/auth/session.ts';
import {
  ConsentInput,
  CreateBookingRequest,
  CreatePhoneBookingRequest,
  RecurringPhoneBookingRequest,
  UpdatePaidAtVenueSchema,
  LEGAL_DOCS_VERSION,
  LoginRequest,
  Messages,
  RegisterRequest,
  addDaysYmd,
  bookingPrice,
  confirmDeadline,
  errorMessage,
  formatNotificationContent,
  freeRanges,
  isLongEnough,
  isOnGrid,
  isRealDate,
  isWeakPassword,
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

test('golden vectors match packages/shared auth validators and legalDocsVersion', () => {
  expect(LEGAL_DOCS_VERSION).toBe(vectors.legalDocsVersion);

  for (const item of vectors.isWeakPassword) {
    expect(isWeakPassword(item.password, item.phone), item.password).toBe(item.expected);
  }

  for (const item of vectors.registerRequest) {
    const parsed = RegisterRequest.safeParse(item.input);
    if (item.expected.ok) {
      expect(parsed.success, item.name).toBe(true);
      expect({ ...parsed.data, skillLevel: parsed.data.skillLevel ?? null }, item.name).toEqual(item.expected.data);
    } else {
      expect(parsed.success, item.name).toBe(false);
      expect(errorMessage(parsed.error), item.name).toBe(item.expected.message);
    }
  }

  for (const item of vectors.loginRequest) {
    const parsed = LoginRequest.safeParse(item.input);
    expect(parsed.success, item.name).toBe(item.expected.ok);
  }

  for (const item of vectors.consentInput) {
    const parsed = ConsentInput.safeParse(item.input);
    expect(parsed.success, item.name).toBe(item.expected.ok);
    if (!parsed.success) {
      expect(errorMessage(parsed.error), item.name).toBe(Messages.consent);
      expect(item.expected.message).toBe(Messages.consent);
    }
  }

  const actualSession = issueSession(vectors.sessionCookie.userId, new Date(vectors.sessionCookie.now));
  expect(actualSession, `sessionCookie actual=${actualSession}`).toBe(vectors.sessionCookie.expected);
});

test('golden vectors match packages/shared formatNotificationContent', () => {
  for (const item of vectors.notificationContent) {
    expect(
      formatNotificationContent({
        type: item.type,
        venueName: item.venueName,
        courtName: item.courtName,
        startAt: item.startAt,
        endAt: item.endAt,
      }),
      item.type,
    ).toEqual({ title: item.title, message: item.message });
  }
});

test('golden booking request vectors match packages/shared', () => {
  const schemas = {
    create: CreateBookingRequest,
    phone: CreatePhoneBookingRequest,
    recurring: RecurringPhoneBookingRequest,
    paid: UpdatePaidAtVenueSchema,
  };
  const cases = JSON.parse(readFileSync(join(import.meta.dirname, 'booking-vectors.json'), 'utf8'));
  for (const item of cases) {
    const parsed = schemas[item.kind].safeParse(item.input);
    expect(parsed.success, item.name).toBe(item.ok);
    const phoneIssue = !parsed.success && parsed.error.issues.some((issue) => issue.path[0] === 'customerPhone');
    if (!item.ok) expect(phoneIssue, item.name).toBe(item.phone ?? false);
  }
});
