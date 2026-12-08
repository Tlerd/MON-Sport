import 'reflect-metadata';
import type { INestApplication } from '@nestjs/common';
import { Test } from '@nestjs/testing';
import { hash } from '@node-rs/argon2';
import { LEGAL_DOCS_VERSION, Messages, SessionUser } from '@monsport/shared';
import { afterAll, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { AppModule } from '../../app.module.js';
import type { PrismaClient } from '../../generated/prisma/client.js';
import { setupApp } from '../../setup-app.js';
import { ORACLE_BASE_URL, oracleClock, oracleDb, oracleHttp } from '../../../test/oracle-target.js';
import { Clock } from '../database/clock.js';
import { issueSession } from './session.js';

const SIGN_UP_AT = new Date('2026-12-03T09:00:00+07:00');
const LATER = new Date('2026-12-03T10:30:00+07:00');
const PASSWORD = 'san-cau-long-2026';
const OLD_VERSION = '2026-10-17';

let app: INestApplication | undefined;
let db: PrismaClient;
const ids: Record<string, string> = {};
const http = () => oracleHttp(app)();
const cookie = (who: string) => `session=${issueSession(ids[who], oracleClock.now())}`;
const me = (who: string) => http().get('/api/auth/me').set('Cookie', cookie(who));
const consent = (who: string, body?: object) => http().post('/api/auth/consent').set('Cookie', cookie(who)).send(body);

beforeAll(async () => {
  db = oracleDb();
  if (ORACLE_BASE_URL) return;
  const moduleRef = await Test.createTestingModule({ imports: [AppModule] }).overrideProvider(Clock).useValue(oracleClock).compile();
  app = setupApp(moduleRef.createNestApplication());
  await app.init();
});

afterAll(async () => {
  await oracleClock.set(null);
  await app?.close();
  await db?.$disconnect();
});

beforeEach(async () => {
  await oracleClock.set(SIGN_UP_AT);
  await db.$executeRawUnsafe('TRUNCATE "Booking", "Court", "Venue", "User", "AuthThrottle" CASCADE');
  const passwordHash = await hash(PASSWORD);
  const accounts = [
    { name: 'admin', phone: '0900000000', role: 'ADMIN' as const, consentAt: null, consentVersion: null },
    { name: 'Bình', phone: '0912345678', role: 'OWNER' as const, consentAt: null, consentVersion: null },
    { name: 'An', phone: '0901234567', role: 'USER' as const, consentAt: SIGN_UP_AT, consentVersion: OLD_VERSION },
    { name: 'Chi', phone: '0901234568', role: 'USER' as const, consentAt: SIGN_UP_AT, consentVersion: LEGAL_DOCS_VERSION },
    { name: 'Hà', phone: '0901234569', role: 'STAFF' as const, consentAt: null, consentVersion: null },
  ];
  for (const account of accounts) ids[account.name] = (await db.user.create({ data: { ...account, passwordHash } })).id;
});

describe('brief F-044: consent with a document version', () => {
  it('AC-1: a phone sign-up stores consentAt as the creation time and consentVersion as LEGAL_DOCS_VERSION', async () => {
    const res = await http()
      .post('/api/auth/register')
      .send({ name: 'Lan', phone: '0901112233', password: PASSWORD, consent: true })
      .expect(201);
    expect(res.body).toEqual({ id: expect.any(String), name: 'Lan', role: 'USER', consentRequired: false });
    const stored = await db.user.findUniqueOrThrow({ where: { phone: '0901112233' } });
    expect(stored.consentAt).toEqual(SIGN_UP_AT);
    expect(stored.consentVersion).toBe(LEGAL_DOCS_VERSION);
  });

  it('AC-4: GET /api/auth/me gives consentRequired true for an old or null version, false for the current version and for an admin', async () => {
    const expected = { An: true, Bình: true, Hà: true, Chi: false, admin: false };
    for (const [who, required] of Object.entries(expected)) {
      const res = await me(who).expect(200);
      expect(SessionUser.parse(res.body)).toEqual(res.body);
      expect({ who, consentRequired: res.body.consentRequired }).toEqual({ who, consentRequired: required });
    }
  });

  it('AC-4: POST /api/auth/login returns consentRequired from the stored version', async () => {
    const an = await http().post('/api/auth/login').send({ phone: '0901234567', password: PASSWORD }).expect(200);
    expect(an.body).toEqual({ id: ids.An, name: 'An', role: 'USER', consentRequired: true });
    const chi = await http().post('/api/auth/login').send({ phone: '0901234568', password: PASSWORD }).expect(200);
    expect(chi.body.consentRequired).toBe(false);
  });

  it('AC-5: POST /api/auth/consent stores the call time and LEGAL_DOCS_VERSION, and returns consentRequired false', async () => {
    await oracleClock.set(LATER);
    for (const who of ['An', 'Bình', 'Hà']) {
      const res = await consent(who, { consent: true }).expect(200);
      expect(res.body).toEqual({ id: ids[who], name: who, role: expect.any(String), consentRequired: false });
      const stored = await db.user.findUniqueOrThrow({ where: { id: ids[who] } });
      expect(stored.consentAt).toEqual(LATER);
      expect(stored.consentVersion).toBe(LEGAL_DOCS_VERSION);
      expect((await me(who).expect(200)).body.consentRequired).toBe(false);
    }
  });

  it('AC-5: a repeat call for the current version keeps the first consentAt', async () => {
    await oracleClock.set(LATER);
    await consent('An', { consent: true }).expect(200);
    await oracleClock.set(new Date('2026-12-03T11:00:00+07:00'));
    const res = await consent('An', { consent: true }).expect(200);
    expect(res.body.consentRequired).toBe(false);
    const stored = await db.user.findUniqueOrThrow({ where: { id: ids.An } });
    expect(stored.consentAt).toEqual(LATER);
    expect(stored.consentVersion).toBe(LEGAL_DOCS_VERSION);
  });

  it('AC-6: a body without consent true gets 400 with Messages.consent and leaves the database unchanged', async () => {
    await oracleClock.set(LATER);
    for (const body of [undefined, {}, { consent: false }, { consent: 'true' }]) {
      const res = await consent('An', body).expect(400);
      expect(res.body.message).toBe(Messages.consent);
    }
    const stored = await db.user.findUniqueOrThrow({ where: { id: ids.An } });
    expect(stored.consentAt).toEqual(SIGN_UP_AT);
    expect(stored.consentVersion).toBe(OLD_VERSION);
  });

  it('AC-7: a call without a session gets 401', async () => {
    await http().post('/api/auth/consent').send({ consent: true }).expect(401);
  });

  it('AC-8: an admin gets 403 and the database stays unchanged', async () => {
    await oracleClock.set(LATER);
    await consent('admin', { consent: true }).expect(403);
    const stored = await db.user.findUniqueOrThrow({ where: { id: ids.admin } });
    expect(stored.consentAt).toBeNull();
    expect(stored.consentVersion).toBeNull();
  });
});
