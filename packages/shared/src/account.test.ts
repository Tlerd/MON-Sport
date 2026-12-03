import { describe, expect, it } from 'vitest';
import {
  ConsentInput,
  CourtInput,
  CourtUpdate,
  CreateOwnerRequest,
  CreateStaffRequest,
  errorMessage,
  Messages,
  OwnerCourtUpdate,
  OwnerVenueUpdate,
  RegisterRequest,
  PRIVACY_NOTICE,
  STAFF_PHONE_TAKEN,
  StaffView,
  UserSearchRequest,
  VenueInput,
  VenueUpdate,
} from './account.ts';
import { OPERATOR_INFO } from './legal/operator.ts';

const lan = { name: '  Lan ', phone: '0901112233', password: 'san-cau-long-2026', consent: true };
const venue = { ownerId: '0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b', name: 'Cầu lông C', address: '12 Lê Lợi', phone: '0912345680', opensAt: 360, closesAt: 1380 };
const messageOf = (result: { success: boolean; error?: Parameters<typeof errorMessage>[0] }) =>
  result.success ? 'ok' : errorMessage(result.error!);

describe('account contract', () => {
  it('accepts a sign-up and trims the name', () => {
    expect(RegisterRequest.parse(lan)).toEqual({ ...lan, name: 'Lan' });
  });

  it('AC-5: refuses a sign-up without consent, or with consent false', () => {
    expect(messageOf(RegisterRequest.safeParse({ ...lan, consent: false }))).toBe(Messages.consent);
    const { consent: _consent, ...withoutConsent } = lan;
    expect(messageOf(RegisterRequest.safeParse(withoutConsent))).toBe(Messages.consent);
  });

  it('AC-6: refuses a password of 7 characters', () => {
    expect(messageOf(RegisterRequest.safeParse({ ...lan, password: '1234567' }))).toBe(Messages.passwordLength);
  });

  it('AC-10: refuses a common password, in any case, a password with the phone number, and one repeated character', () => {
    for (const password of ['matkhau123', 'PASSWORD123', '12345678', 'aaaaaaaaaa', '0901112233x', '+84901112233'])
      expect(messageOf(RegisterRequest.safeParse({ ...lan, password })), password).toBe(Messages.weakPassword);
    expect(messageOf(CreateOwnerRequest.safeParse({ name: 'Giang', phone: '0912345681', password: 'matkhau123' }))).toBe(Messages.weakPassword);
  });

  it('answers the length text before the weak-password text', () => {
    expect(messageOf(RegisterRequest.safeParse({ ...lan, password: 'aaaa' }))).toBe(Messages.passwordLength);
  });

  it('answers a generic message for an error without a Vietnamese text', () => {
    expect(messageOf(RegisterRequest.safeParse({ ...lan, phone: 42 }))).toBe(Messages.invalid);
  });

  it('accepts a venue that opens at 06:00 and closes at 23:00', () => {
    expect(VenueInput.parse(venue)).toEqual(venue);
  });

  it('AC-18: refuses a venue that closes before it opens', () => {
    expect(messageOf(VenueInput.safeParse({ ...venue, opensAt: 1380, closesAt: 360 }))).toBe(Messages.hours);
  });

  it('refuses opening hours off the 30-minute grid', () => {
    expect(messageOf(VenueInput.safeParse({ ...venue, opensAt: 375 }))).toBe(Messages.grid);
  });

  it('accepts a partial venue update', () => {
    expect(VenueUpdate.parse({ closesAt: 1320 })).toEqual({ closesAt: 1320 });
  });

  it('refuses opening hours outside 00:00-24:00 with the range text', () => {
    expect(messageOf(VenueInput.safeParse({ ...venue, opensAt: 1440, closesAt: 1440 }))).toBe(Messages.range);
  });

  it('refuses a court price of 0, and a price above 10.000.000đ', () => {
    const sanMot = { name: 'Sân 1', sport: 'BADMINTON', priceNormal: 80_000, pricePeak: 120_000 };
    expect(messageOf(CourtInput.safeParse({ ...sanMot, priceNormal: 0 }))).toBe(Messages.price);
    expect(messageOf(CourtInput.safeParse({ ...sanMot, pricePeak: 10_000_001 }))).toBe(Messages.priceMax);
    expect(messageOf(CourtInput.safeParse({ ...sanMot, pricePeak: 80000.5 }))).toBe(Messages.invalid);
  });

  it('refuses a court update that changes the sport', () => {
    expect(CourtUpdate.safeParse({ sport: 'FOOTBALL' }).success).toBe(false);
    expect(CourtUpdate.parse({ pricePeak: 150_000 })).toEqual({ pricePeak: 150_000 });
  });

  it('answers the phone text for a short phone number', () => {
    expect(messageOf(UserSearchRequest.safeParse({ phone: '09' }))).toBe(Messages.phone);
  });
});

describe('owner edits, brief F-005', () => {
  it('accepts opening hours alone, a price alone, or both prices', () => {
    expect(OwnerVenueUpdate.parse({ opensAt: 420, closesAt: 1320 })).toEqual({ opensAt: 420, closesAt: 1320 });
    expect(OwnerVenueUpdate.parse({ closesAt: 1320 })).toEqual({ closesAt: 1320 });
    expect(OwnerCourtUpdate.parse({ pricePeak: 150_000 })).toEqual({ pricePeak: 150_000 });
    expect(OwnerCourtUpdate.parse({ priceNormal: 90_000, pricePeak: 150_000 })).toEqual({ priceNormal: 90_000, pricePeak: 150_000 });
  });

  it('AC-8: refuses hours off the grid or out of range, and a price of 0, above 10.000.000đ, or not whole', () => {
    expect(messageOf(OwnerVenueUpdate.safeParse({ opensAt: 375 }))).toBe(Messages.grid);
    expect(messageOf(OwnerVenueUpdate.safeParse({ closesAt: 1470 }))).toBe(Messages.range);
    expect(messageOf(OwnerCourtUpdate.safeParse({ pricePeak: 0 }))).toBe(Messages.price);
    expect(messageOf(OwnerCourtUpdate.safeParse({ pricePeak: 10_000_001 }))).toBe(Messages.priceMax);
    expect(messageOf(OwnerCourtUpdate.safeParse({ pricePeak: 150_000.5 }))).toBe(Messages.invalid);
  });

  it('AC-9: refuses a field of the admin, and an empty body, with the generic text', () => {
    const ownerId = '0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b';
    for (const body of [{ name: 'Cầu lông Z' }, { ownerId }, { opensAt: 420, phone: '0999999999' }, {}])
      expect(messageOf(OwnerVenueUpdate.safeParse(body)), JSON.stringify(body)).toBe(Messages.invalid);
    for (const body of [{ name: 'Sân 9' }, { sport: 'FOOTBALL' }, {}])
      expect(messageOf(OwnerCourtUpdate.safeParse(body)), JSON.stringify(body)).toBe(Messages.invalid);
  });
});

describe('player skill level, brief F-029', () => {
  it('AC-1: RegisterRequest accepts each of the 3 levels and accepts no skillLevel; rejects EXPERT', () => {
    for (const level of ['BEGINNER', 'INTERMEDIATE', 'ADVANCED'] as const) {
      expect(RegisterRequest.parse({ ...lan, skillLevel: level }).skillLevel).toBe(level);
    }
    expect(RegisterRequest.parse(lan).skillLevel).toBeUndefined();
    expect(RegisterRequest.safeParse({ ...lan, skillLevel: 'EXPERT' }).success).toBe(false);
  });

  it('AC-10: PRIVACY_NOTICE states skill level is collected and public in the lobby', () => {
    expect(PRIVACY_NOTICE).toContain('trình độ');
    expect(PRIVACY_NOTICE).toContain('Mọi người, kể cả người chưa đăng nhập, thấy tên và trình độ của host trong phòng chờ.');
  });
});

describe('staff contract, brief F-031', () => {
  const staffInput = {
    name: '  Lê Văn A ',
    phone: '0901112233',
    password: 'san-cau-long-2026',
    consent: true,
  };

  it('AC-1: CreateStaffRequest accepts name, phone, password and consent: true, and trims name', () => {
    expect(CreateStaffRequest.parse(staffInput)).toEqual({
      name: 'Lê Văn A',
      phone: '0901112233',
      password: 'san-cau-long-2026',
      consent: true,
    });
  });

  it('AC-1: CreateStaffRequest refuses without consent or with consent: false', () => {
    expect(messageOf(CreateStaffRequest.safeParse({ ...staffInput, consent: false }))).toBe(Messages.consent);
    const { consent: _consent, ...withoutConsent } = staffInput;
    expect(messageOf(CreateStaffRequest.safeParse(withoutConsent))).toBe(Messages.consent);
  });

  it('AC-1: CreateStaffRequest refuses password of 7 characters', () => {
    expect(messageOf(CreateStaffRequest.safeParse({ ...staffInput, password: '1234567' }))).toBe(Messages.passwordLength);
  });

  it('AC-1: CreateStaffRequest refuses weak password or password containing phone', () => {
    for (const password of ['matkhau123', 'PASSWORD123', '12345678', 'aaaaaaaaaa', '0901112233x', '+84901112233']) {
      expect(messageOf(CreateStaffRequest.safeParse({ ...staffInput, password }))).toBe(Messages.weakPassword);
    }
  });

  it('AC-1: CreateStaffRequest is strict and refuses extra fields', () => {
    expect(CreateStaffRequest.safeParse({ ...staffInput, extra: 'forbidden' }).success).toBe(false);
  });

  it('AC-1: StaffView contains id, name, phone, venueId, lockedAt', () => {
    const validView = {
      id: '0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b',
      name: 'Lê Văn A',
      phone: '0901112233',
      venueId: '0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5c',
      lockedAt: null,
    };
    expect(StaffView.parse(validView)).toEqual(validView);
    expect(
      StaffView.parse({
        ...validView,
        lockedAt: '2026-11-20T17:00:00+07:00',
      }),
    ).toEqual({
      ...validView,
      lockedAt: '2026-11-20T17:00:00+07:00',
    });
    expect(StaffView.safeParse({ ...validView, id: 'not-a-uuid' }).success).toBe(false);
    expect(StaffView.safeParse({ ...validView, venueId: 'not-a-uuid' }).success).toBe(false);
    expect(StaffView.safeParse({ ...validView, phone: '123' }).success).toBe(false);
  });

  it('AC-1: STAFF_PHONE_TAKEN has exact Vietnamese message', () => {
    expect(STAFF_PHONE_TAKEN).toBe('Số này đã có tài khoản');
  });

  it('AC-14: PRIVACY_NOTICE states staff of a venue see customer name and phone', () => {
    expect(PRIVACY_NOTICE).toContain('Nhân viên của đơn vị thấy tên và số điện thoại của khách đặt sân ở đơn vị đó.');
  });
});

describe('privacy notice, brief F-043', () => {
  it('AC-14 (F-043): PRIVACY_NOTICE keeps 5 paragraphs and names the data controller from OPERATOR_INFO', () => {
    expect(PRIVACY_NOTICE.split('\n')).toHaveLength(5);
    expect(PRIVACY_NOTICE).toContain(`Bên kiểm soát dữ liệu: ${OPERATOR_INFO.name}.`);
  });

  it('AC-14 (F-043): PRIVACY_NOTICE drops the delete-account and contact-admin promises', () => {
    expect(PRIVACY_NOTICE).not.toContain('Khi bạn xóa tài khoản');
    expect(PRIVACY_NOTICE).not.toContain('Hãy liên hệ admin của MONSPORT');
  });

  it('AC-14 (F-043): last paragraph points to the contact page by name with the 2 working day mark', () => {
    const last = PRIVACY_NOTICE.split('\n').at(-1) ?? '';
    expect(last).toContain('Liên hệ và khiếu nại');
    expect(last).toContain('2 ngày làm việc');
    expect(last).not.toContain('/lien-he');
    expect(last).toContain('chưa mở');
  });
});

describe('player rating privacy, brief F-032', () => {

  it('AC-7: PRIVACY_NOTICE states host rates players and host sees reputation in approval matches', () => {
    expect(PRIVACY_NOTICE).toContain('Host chấm điểm người chơi sau trận.');
    expect(PRIVACY_NOTICE).toContain('Host của trận "Host duyệt" thấy điểm uy tín của người xin.');
  });
});



describe('brief F-044', () => {
  it('AC-6: ConsentInput accepts only consent true and names Messages.consent otherwise', () => {
    expect(ConsentInput.parse({ consent: true })).toEqual({ consent: true });
    for (const body of [{}, { consent: false }, { consent: 'true' }]) {
      const result = ConsentInput.safeParse(body);
      expect(result.success).toBe(false);
      if (!result.success) expect(errorMessage(result.error)).toBe(Messages.consent);
    }
  });
});
