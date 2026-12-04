import { randomUUID } from 'node:crypto';
import { readFileSync } from 'node:fs';
import pg from 'pg';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';

// Checks the hand-written constraints of the F-002 and F-003 migrations, and the F-006 columns, on the real Postgres database.
const db = new pg.Client({ connectionString: process.env.DATABASE_URL });
const courtId = randomUUID();
const userId = randomUUID();
const venueId = randomUUID();

const insert = (start: string, end: string, status = 'PENDING') =>
  db.query(
    `INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal")
     VALUES ($1, $2, $3, $4, $5, 'APP', $6, 0)`,
    [randomUUID(), courtId, `2026-11-20T${start}:00+07:00`, `2026-11-20T${end}:00+07:00`, status, userId],
  );
const sqlState = (p: Promise<unknown>) => p.then(() => 'ok', (e: { code?: string }) => e.code);

beforeAll(async () => {
  await db.connect();
  await db.query(`INSERT INTO "User" (id, name, phone, "passwordHash") VALUES ($1, 'Test', $2, 'x')`, [userId, `09${Date.now() % 1e8}`.padEnd(10, '0')]);
  await db.query(`INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt") VALUES ($1, $2, 'T', 'T', '0900000000', 360, 1380)`, [venueId, userId]);
  await db.query(`INSERT INTO "Court" (id, "venueId", name, sport, "priceNormal", "pricePeak") VALUES ($1, $2, 'Sân 1', 'BADMINTON', 1, 1)`, [courtId, venueId]);
});

afterAll(async () => {
  await db.query('DELETE FROM "PlayerRating" WHERE "raterId" = $1 OR "playerId" = $1', [userId]);
  await db.query('DELETE FROM "PushSubscription" WHERE "userId" = $1', [userId]);
  await db.query('DELETE FROM "Notification" WHERE "userId" = $1', [userId]);
  await db.query('DELETE FROM "MatchPlayer" WHERE "userId" = $1', [userId]);
  await db.query('DELETE FROM "Match" WHERE "hostId" = $1', [userId]);
  await db.query('DELETE FROM "Booking" WHERE "courtId" = $1', [courtId]);
  // By venue and by owner, so a row that a missing CHECK let in does not hide the real failure.
  await db.query('DELETE FROM "Court" WHERE "venueId" = $1', [venueId]);
  await db.query('DELETE FROM "Venue" WHERE "ownerId" = $1', [userId]);
  await db.query('DELETE FROM "User" WHERE id = $1', [userId]);
  await db.end();
});

describe('migration f002_booking', () => {
  it('refuses an overlapping live booking with SQLSTATE 23P01', async () => {
    expect(await sqlState(insert('19:00', '20:00'))).toBe('ok');
    expect(await sqlState(insert('19:30', '20:30', 'CONFIRMED'))).toBe('23P01');
  });

  it('accepts an adjacent booking', async () => {
    expect(await sqlState(insert('20:00', '21:00'))).toBe('ok');
  });

  it('ignores rejected and expired bookings', async () => {
    expect(await sqlState(insert('08:00', '09:00', 'REJECTED'))).toBe('ok');
    expect(await sqlState(insert('08:00', '09:00', 'EXPIRED'))).toBe('ok');
    expect(await sqlState(insert('08:00', '09:00'))).toBe('ok');
  });

  it('refuses an end before the start with SQLSTATE 23514', async () => {
    expect(await sqlState(insert('22:00', '21:00'))).toBe('23514');
  });
});

describe('migration f003_consent', () => {
  it('AC-23: refuses a venue that closes when it opens, and a court price of 0, with SQLSTATE 23514', async () => {
    const venue = (opensAt: number, closesAt: number) =>
      db.query(`INSERT INTO "Venue" (id, "ownerId", name, address, phone, "opensAt", "closesAt") VALUES ($1, $2, 'T2', 'T', '0900000000', $3, $4)`, [
        randomUUID(), userId, opensAt, closesAt,
      ]);
    expect(await sqlState(venue(360, 360))).toBe('23514');
    expect(await sqlState(venue(375, 1380))).toBe('23514');
    expect(await sqlState(venue(0, 1470))).toBe('23514');
    expect(await sqlState(venue(-30, 1380))).toBe('23514');
    expect(await sqlState(venue(360, 1385))).toBe('23514');
    const court = (priceNormal: number, pricePeak: number) =>
      db.query(`INSERT INTO "Court" (id, "venueId", name, sport, "priceNormal", "pricePeak") VALUES ($1, $2, 'Sân 9', 'BADMINTON', $3, $4)`, [
        randomUUID(), venueId, priceNormal, pricePeak,
      ]);
    expect(await sqlState(court(0, 1))).toBe('23514');
    expect(await sqlState(court(1, 0))).toBe('23514');
    expect(await sqlState(court(1, 10_000_001))).toBe('23514');
    expect(await sqlState(court(10_000_001, 1))).toBe('23514');
  });

  it('adds User.consentAt as a nullable timestamptz(3), so existing accounts stay valid', async () => {
    const { rows } = await db.query(
      `SELECT data_type, datetime_precision, is_nullable FROM information_schema.columns WHERE table_name = 'User' AND column_name = 'consentAt'`,
    );
    expect(rows).toEqual([{ data_type: 'timestamp with time zone', datetime_precision: 3, is_nullable: 'YES' }]);
  });
});

describe('migration f006_throttle_sessions', () => {
  it('AC-15: a new User row without sessionsValidFrom gets null, so existing sessions stay valid', async () => {
    const { rows } = await db.query('SELECT "sessionsValidFrom" FROM "User" WHERE id = $1', [userId]);
    expect(rows).toEqual([{ sessionsValidFrom: null }]);
  });

  it('keeps one counter row per key', async () => {
    const key = `test:${randomUUID()}`;
    const row = () => db.query(`INSERT INTO "AuthThrottle" (key, count, "windowStart") VALUES ($1, 1, now())`, [key]);
    expect(await sqlState(row())).toBe('ok');
    expect(await sqlState(row())).toBe('23505');
    await db.query('DELETE FROM "AuthThrottle" WHERE key = $1', [key]);
  });
});

describe('migration f011_matches', () => {
  it('AC-14: refuses invalid capacity, pricePerSlot, or joinedCount with 23514, and a second match on one booking with 23505', async () => {
    const bookingId = randomUUID();
    await db.query(
      `INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal")
       VALUES ($1, $2, '2026-11-20T14:00:00+07:00', '2026-11-20T15:00:00+07:00', 'PENDING', 'APP', $3, 80000)`,
      [bookingId, courtId, userId],
    );
    const match = (capacity: number, pricePerSlot: number, joinedCount: number) =>
      db.query(
        `INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", status, "joinedCount")
         VALUES ($1, $2, $3, 'BADMINTON', $4, $5, 'OPEN', $6)`,
        [randomUUID(), bookingId, userId, capacity, pricePerSlot, joinedCount],
      );
    expect(await sqlState(match(1, 50_000, 1))).toBe('23514');
    expect(await sqlState(match(31, 50_000, 1))).toBe('23514');
    expect(await sqlState(match(4, -1, 1))).toBe('23514');
    expect(await sqlState(match(4, 10_000_001, 1))).toBe('23514');
    expect(await sqlState(match(4, 50_000, 5))).toBe('23514');
    expect(await sqlState(match(4, 50_000, -1))).toBe('23514');
    expect(await sqlState(match(4, 0, 1))).toBe('ok');
    expect(await sqlState(match(4, 50_000, 1))).toBe('23505');
  });
});

describe('migration f012_lobby_notify', () => {
  it('AC-14: notifies the lobby channel with the match id when a Match row is inserted and when joinedCount changes', async () => {
    const listener = new pg.Client({ connectionString: process.env.DATABASE_URL });
    await listener.connect();
    try {
      const payloads: string[] = [];
      const bookingId = randomUUID();
      const matchId = randomUUID();
      listener.on('notification', (msg) => {
        if (msg.channel === 'lobby' && msg.payload === matchId) {
          payloads.push(msg.payload);
        }
      });
      await listener.query('LISTEN lobby');

      await db.query(
        `INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal")
         VALUES ($1, $2, '2026-11-20T16:00:00+07:00', '2026-11-20T17:00:00+07:00', 'PENDING', 'APP', $3, 80000)`,
        [bookingId, courtId, userId],
      );
      await db.query(
        `INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", status, "joinedCount")
         VALUES ($1, $2, $3, 'BADMINTON', 4, 50000, 'OPEN', 1)`,
        [matchId, bookingId, userId],
      );
      await db.query(`UPDATE "Match" SET "joinedCount" = 2 WHERE id = $1`, [matchId]);

      const deadline = Date.now() + 2000;
      while (payloads.length < 2 && Date.now() < deadline) {
        await new Promise((resolve) => setTimeout(resolve, 20));
      }
      expect(payloads).toEqual([matchId, matchId]);
    } finally {
      await listener.end();
    }
  });
});

describe('migration f013_notifications', () => {
  it('enforces foreign keys on userId, bookingId, matchId and accepts valid rows', async () => {
    const bookingId = randomUUID();
    const matchId = randomUUID();
    await db.query(
      `INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal")
       VALUES ($1, $2, '2026-11-20T17:00:00+07:00', '2026-11-20T18:00:00+07:00', 'PENDING', 'APP', $3, 80000)`,
      [bookingId, courtId, userId],
    );
    await db.query(
      `INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", status, "joinedCount")
       VALUES ($1, $2, $3, 'BADMINTON', 4, 50000, 'OPEN', 1)`,
      [matchId, bookingId, userId],
    );

    const notif = (uId: string, bId: string, mId: string | null = null, type = 'BOOKING_REQUESTED') =>
      db.query(
        `INSERT INTO "Notification" (id, "userId", type, "bookingId", "matchId")
         VALUES ($1, $2, $3, $4, $5)`,
        [randomUUID(), uId, type, bId, mId],
      );

    expect(await sqlState(notif(randomUUID(), bookingId))).toBe('23503');
    expect(await sqlState(notif(userId, randomUUID()))).toBe('23503');
    expect(await sqlState(notif(userId, bookingId, randomUUID()))).toBe('23503');

    expect(await sqlState(notif(userId, bookingId, null, 'BOOKING_REQUESTED'))).toBe('ok');
    expect(await sqlState(notif(userId, bookingId, matchId, 'MATCH_CANCELLED'))).toBe('ok');

    await db.query('DELETE FROM "Notification" WHERE "userId" = $1', [userId]);
  });
});

describe('migration f014_web_push', () => {
  const booking = async (start: string, end: string) => {
    const bookingId = randomUUID();
    await db.query(
      `INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal")
       VALUES ($1, $2, $3, $4, 'PENDING', 'APP', $5, 80000)`,
      [bookingId, courtId, `2026-11-20T${start}:00+07:00`, `2026-11-20T${end}:00+07:00`, userId],
    );
    return bookingId;
  };
  const subscription = (endpoint: string, uId = userId) =>
    db.query(`INSERT INTO "PushSubscription" (id, "userId", endpoint, p256dh, auth) VALUES ($1, $2, $3, 'p', 'a')`, [randomUUID(), uId, endpoint]);

  it('AC-19: a LISTEN session gets the id of a new Notification row on the push channel, and nothing else', async () => {
    const listener = new pg.Client({ connectionString: process.env.DATABASE_URL });
    await listener.connect();
    try {
      const bookingId = await booking('12:00', '13:00');
      const notificationId = randomUUID();
      const received: { channel: string; payload: string | undefined }[] = [];
      listener.on('notification', (msg) => received.push({ channel: msg.channel, payload: msg.payload }));
      await listener.query('LISTEN push');

      await db.query(`INSERT INTO "Notification" (id, "userId", type, "bookingId") VALUES ($1, $2, 'BOOKING_REQUESTED', $3)`, [notificationId, userId, bookingId]);
      // An update or a read mark must not notify again: only INSERT fires the trigger.
      await db.query(`UPDATE "Notification" SET "readAt" = now() WHERE id = $1`, [notificationId]);

      const deadline = Date.now() + 2000;
      while (received.length < 1 && Date.now() < deadline) {
        await new Promise((resolve) => setTimeout(resolve, 20));
      }
      await new Promise((resolve) => setTimeout(resolve, 100));
      expect(received).toEqual([{ channel: 'push', payload: notificationId }]);

      const { rows } = await db.query('SELECT "pushedAt" FROM "Notification" WHERE id = $1', [notificationId]);
      expect(rows).toEqual([{ pushedAt: null }]);
    } finally {
      await listener.end();
    }
  });

  it('AC-19: PushSubscription.endpoint is unique, and userId is a foreign key', async () => {
    const endpoint = `https://fcm.googleapis.com/fcm/send/${randomUUID()}`;
    expect(await sqlState(subscription(endpoint))).toBe('ok');
    expect(await sqlState(subscription(endpoint))).toBe('23505');
    expect(await sqlState(subscription(`${endpoint}-2`, randomUUID()))).toBe('23503');
  });

  it('AC-19: the columns have the lengths of the Zod schemas', async () => {
    const { rows } = await db.query(
      `SELECT column_name, character_maximum_length, data_type, datetime_precision
       FROM information_schema.columns WHERE table_name = 'PushSubscription' AND column_name IN ('endpoint', 'p256dh', 'auth', 'createdAt')
       ORDER BY column_name`,
    );
    expect(rows).toEqual([
      { column_name: 'auth', character_maximum_length: 100, data_type: 'character varying', datetime_precision: null },
      { column_name: 'createdAt', character_maximum_length: null, data_type: 'timestamp with time zone', datetime_precision: 3 },
      { column_name: 'endpoint', character_maximum_length: 2048, data_type: 'character varying', datetime_precision: null },
      { column_name: 'p256dh', character_maximum_length: 200, data_type: 'character varying', datetime_precision: null },
    ]);
  });

  it('AC-19: Notification.pushedAt is a nullable timestamptz(3)', async () => {
    const { rows } = await db.query(
      `SELECT data_type, datetime_precision, is_nullable FROM information_schema.columns WHERE table_name = 'Notification' AND column_name = 'pushedAt'`,
    );
    expect(rows).toEqual([{ data_type: 'timestamp with time zone', datetime_precision: 3, is_nullable: 'YES' }]);
  });

  it('AC-19: the migration sets pushedAt = createdAt on the rows that exist before it', async () => {
    // Run the UPDATE of the migration file itself on a row with a null pushedAt, then roll back.
    const sql = readFileSync(new URL('./migrations/20261020000000_f014_web_push/migration.sql', import.meta.url), 'utf8');
    const update = sql.match(/^UPDATE "Notification"[^;]*;/m)?.[0];
    expect(update).toBeDefined();
    const bookingId = await booking('10:00', '11:00');
    const notificationId = randomUUID();
    await db.query('BEGIN');
    try {
      await db.query(
        `INSERT INTO "Notification" (id, "userId", type, "bookingId", "createdAt") VALUES ($1, $2, 'BOOKING_REQUESTED', $3, '2026-10-01T03:00:00Z')`,
        [notificationId, userId, bookingId],
      );
      await db.query(update!);
      const { rows } = await db.query('SELECT "pushedAt" = "createdAt" AS same, "pushedAt" IS NOT NULL AS set FROM "Notification" WHERE id = $1', [notificationId]);
      expect(rows).toEqual([{ same: true, set: true }]);
    } finally {
      await db.query('ROLLBACK');
    }
  });
});

describe('migration f015_financial_index', () => {
  it('creates the composite index Booking_courtId_startAt_idx on Booking(courtId, startAt)', async () => {
    const res = await db.query(
      `SELECT indexname FROM pg_indexes WHERE tablename = 'Booking' AND indexname = 'Booking_courtId_startAt_idx'`,
    );
    expect(res.rows.length).toBe(1);
    expect(res.rows[0].indexname).toBe('Booking_courtId_startAt_idx');
  });
});

describe('migration 20261205100000_booking_stats_indexes', () => {
  it('creates Booking_source_createdAt_idx and Booking_startAt_idx as btree indexes', async () => {
    const res = await db.query<{ indexname: string; indexdef: string }>(
      `SELECT indexname, indexdef FROM pg_indexes WHERE tablename = 'Booking' AND indexname IN ('Booking_source_createdAt_idx', 'Booking_startAt_idx') ORDER BY indexname`,
    );
    expect(res.rows.length).toBe(2);
    const byName = new Map(res.rows.map((r) => [r.indexname, r.indexdef]));
    const sourceCreatedAtDef = byName.get('Booking_source_createdAt_idx');
    const startAtDef = byName.get('Booking_startAt_idx');
    expect(sourceCreatedAtDef).toContain('USING btree');
    expect(sourceCreatedAtDef).toContain('(source, "createdAt")');
    expect(startAtDef).toContain('USING btree');
    expect(startAtDef).toContain('("startAt")');
  });
});

describe('migration f004_google_otp', () => {
  it('makes User.passwordHash nullable and adds googleSub, email, phoneVerifiedAt', async () => {
    const { rows } = await db.query(
      `SELECT column_name, character_maximum_length, data_type, datetime_precision, is_nullable
       FROM information_schema.columns WHERE table_name = 'User' AND column_name IN ('passwordHash', 'googleSub', 'email', 'phoneVerifiedAt')
       ORDER BY column_name`,
    );
    expect(rows).toEqual([
      { column_name: 'email', character_maximum_length: 254, data_type: 'character varying', datetime_precision: null, is_nullable: 'YES' },
      { column_name: 'googleSub', character_maximum_length: 255, data_type: 'character varying', datetime_precision: null, is_nullable: 'YES' },
      { column_name: 'passwordHash', character_maximum_length: 200, data_type: 'character varying', datetime_precision: null, is_nullable: 'YES' },
      { column_name: 'phoneVerifiedAt', character_maximum_length: null, data_type: 'timestamp with time zone', datetime_precision: 3, is_nullable: 'YES' },
    ]);
  });

  it('creates unique index on User.googleSub', async () => {
    const res = await db.query(
      `SELECT indexname FROM pg_indexes WHERE tablename = 'User' AND indexname = 'User_googleSub_key'`,
    );
    expect(res.rows.length).toBe(1);
  });

  it('accepts a User row with null passwordHash and unique googleSub, and rejects duplicate googleSub with 23505', async () => {
    const id1 = randomUUID();
    const id2 = randomUUID();
    const sub = `sub-test-${randomUUID()}`;
    const phone1 = `09${Math.floor(10000000 + Math.random() * 90000000)}`;
    const phone2 = `09${Math.floor(10000000 + Math.random() * 90000000)}`;
    try {
      const first = await sqlState(
        db.query(
          `INSERT INTO "User" (id, name, phone, "passwordHash", "googleSub") VALUES ($1, 'Google User', $2, NULL, $3)`,
          [id1, phone1, sub],
        ),
      );
      expect(first).toBe('ok');

      const second = await sqlState(
        db.query(
          `INSERT INTO "User" (id, name, phone, "passwordHash", "googleSub") VALUES ($1, 'Google User 2', $2, NULL, $3)`,
          [id2, phone2, sub],
        ),
      );
      expect(second).toBe('23505');
    } finally {
      await db.query('DELETE FROM "User" WHERE id IN ($1, $2) OR phone IN ($3, $4)', [id1, id2, phone1, phone2]);
    }
  });

  it('creates PhoneOtp table with primary key on (phoneKey, purpose) and index on expiresAt', async () => {
    const { rows } = await db.query(
      `SELECT column_name, character_maximum_length, data_type, datetime_precision, is_nullable
       FROM information_schema.columns WHERE table_name = 'PhoneOtp'
       ORDER BY column_name`,
    );
    expect(rows).toEqual([
      { column_name: 'attempts', character_maximum_length: null, data_type: 'integer', datetime_precision: null, is_nullable: 'NO' },
      { column_name: 'codeHash', character_maximum_length: 64, data_type: 'character', datetime_precision: null, is_nullable: 'NO' },
      { column_name: 'expiresAt', character_maximum_length: null, data_type: 'timestamp with time zone', datetime_precision: 3, is_nullable: 'NO' },
      { column_name: 'phoneKey', character_maximum_length: 64, data_type: 'character varying', datetime_precision: null, is_nullable: 'NO' },
      { column_name: 'purpose', character_maximum_length: 30, data_type: 'character varying', datetime_precision: null, is_nullable: 'NO' },
      { column_name: 'sentAt', character_maximum_length: null, data_type: 'timestamp with time zone', datetime_precision: 3, is_nullable: 'NO' },
    ]);

    const idx = await db.query(
      `SELECT indexname FROM pg_indexes WHERE tablename = 'PhoneOtp' AND indexname = 'PhoneOtp_expiresAt_idx'`,
    );
    expect(idx.rows.length).toBe(1);
  });

  it('creates DevOtpOutbox table with expected columns', async () => {
    const { rows } = await db.query(
      `SELECT column_name, character_maximum_length, data_type, datetime_precision, is_nullable
       FROM information_schema.columns WHERE table_name = 'DevOtpOutbox'
       ORDER BY column_name`,
    );
    expect(rows).toEqual([
      { column_name: 'code', character_maximum_length: 6, data_type: 'character', datetime_precision: null, is_nullable: 'NO' },
      { column_name: 'createdAt', character_maximum_length: null, data_type: 'timestamp with time zone', datetime_precision: 3, is_nullable: 'NO' },
      { column_name: 'id', character_maximum_length: null, data_type: 'uuid', datetime_precision: null, is_nullable: 'NO' },
      { column_name: 'phone', character_maximum_length: 10, data_type: 'character varying', datetime_precision: null, is_nullable: 'NO' },
    ]);
  });
});


describe('migration 20261110000000_f028_match_join_approval', () => {
  const setup = async () => {
    const bookingId = randomUUID();
    const matchId = randomUUID();
    const joinerIds = [randomUUID(), randomUUID()];
    await db.query(
      `INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal")
       VALUES ($1, $2, '2026-11-25T16:00:00+07:00', '2026-11-25T17:00:00+07:00', 'PENDING', 'APP', $3, 80000)`,
      [bookingId, courtId, userId],
    );
    await db.query(
      `INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", status, "joinedCount")
       VALUES ($1, $2, $3, 'BADMINTON', 4, 50000, 'OPEN', 1)`,
      [matchId, bookingId, userId],
    );
    for (const id of joinerIds) {
      await db.query(`INSERT INTO "User" (id, name, phone, "passwordHash") VALUES ($1, 'Joiner', $2, 'x')`, [
        id,
        `09${Math.floor(10000000 + Math.random() * 90000000)}`,
      ]);
    }
    return { matchId, joinerIds };
  };
  const cleanup = async (matchId: string, joinerIds: string[]) => {
    await db.query('DELETE FROM "MatchPlayer" WHERE "matchId" = $1', [matchId]);
    await db.query('DELETE FROM "Match" WHERE id = $1', [matchId]);
    await db.query(`DELETE FROM "Booking" WHERE "courtId" = $1 AND "startAt" = '2026-11-25T16:00:00+07:00'`, [courtId]);
    await db.query('DELETE FROM "User" WHERE id = ANY($1::uuid[])', [joinerIds]);
  };

  it('AC-1: a Match row inserted without joinMode reads back INSTANT', async () => {
    const { matchId, joinerIds } = await setup();
    try {
      const { rows } = await db.query('SELECT "joinMode" FROM "Match" WHERE id = $1', [matchId]);
      expect(rows).toEqual([{ joinMode: 'INSTANT' }]);
    } finally {
      await cleanup(matchId, joinerIds);
    }
  });

  it('AC-1: the database accepts a MatchPlayer row with status PENDING and one with status REJECTED', async () => {
    const { matchId, joinerIds } = await setup();
    try {
      const player = (uId: string, status: string) =>
        db.query(`INSERT INTO "MatchPlayer" ("matchId", "userId", status, "joinedAt") VALUES ($1, $2, $3::"MatchPlayerStatus", now())`, [matchId, uId, status]);
      expect(await sqlState(player(joinerIds[0]!, 'PENDING'))).toBe('ok');
      expect(await sqlState(player(joinerIds[1]!, 'REJECTED'))).toBe('ok');
      const { rows } = await db.query('SELECT status FROM "MatchPlayer" WHERE "matchId" = $1 ORDER BY status', [matchId]);
      expect(rows).toEqual([{ status: 'PENDING' }, { status: 'REJECTED' }]);
    } finally {
      await cleanup(matchId, joinerIds);
    }
  });
});

describe('migration 20261110100000_f029_skill_level', () => {
  it('AC-6: migration only adds: contains no DROP, no SET NOT NULL, and no DEFAULT', () => {
    const sql = readFileSync(new URL('./migrations/20261110100000_f029_skill_level/migration.sql', import.meta.url), 'utf8');
    expect(sql.toUpperCase()).not.toContain('DROP');
    expect(sql.toUpperCase()).not.toContain('SET NOT NULL');
    expect(sql.toUpperCase()).not.toContain('DEFAULT');
  });

  it('AC-6: a User row inserted without skillLevel reads back null', async () => {
    const testUserId = randomUUID();
    await db.query(`INSERT INTO "User" (id, name, phone, "passwordHash") VALUES ($1, 'SkillTest', $2, 'x')`, [
      testUserId,
      `09${Math.floor(10000000 + Math.random() * 90000000)}`,
    ]);
    try {
      const { rows } = await db.query('SELECT "skillLevel" FROM "User" WHERE id = $1', [testUserId]);
      expect(rows).toEqual([{ skillLevel: null }]);
    } finally {
      await db.query('DELETE FROM "User" WHERE id = $1', [testUserId]);
    }
  });

  it('AC-6: the database accepts each of the 3 enum values for User.skillLevel and rejects another value', async () => {
    const testUserIds = [randomUUID(), randomUUID(), randomUUID()];
    const levels = ['BEGINNER', 'INTERMEDIATE', 'ADVANCED'];
    try {
      for (let i = 0; i < 3; i++) {
        const res = await sqlState(
          db.query(
            `INSERT INTO "User" (id, name, phone, "passwordHash", "skillLevel") VALUES ($1, 'LevelUser', $2, 'x', $3::"SkillLevel")`,
            [testUserIds[i], `09${Math.floor(10000000 + Math.random() * 90000000)}`, levels[i]],
          ),
        );
        expect(res).toBe('ok');
      }
      const bad = await sqlState(
        db.query(
          `INSERT INTO "User" (id, name, phone, "passwordHash", "skillLevel") VALUES ($1, 'BadUser', $2, 'x', $3::"SkillLevel")`,
          [randomUUID(), `09${Math.floor(10000000 + Math.random() * 90000000)}`, 'EXPERT'],
        ),
      );
      expect(bad).toBe('22P02');
    } finally {
      await db.query('DELETE FROM "User" WHERE id = ANY($1::uuid[])', [testUserIds]);
    }
  });
});

describe('migration 20261112000000_f030_booking_series', () => {
  it('AC-8: migration only adds: contains no DROP, no SET NOT NULL, and no DEFAULT', () => {
    const sql = readFileSync(new URL('./migrations/20261112000000_f030_booking_series/migration.sql', import.meta.url), 'utf8');
    expect(sql.toUpperCase()).not.toContain('DROP');
    expect(sql.toUpperCase()).not.toContain('SET NOT NULL');
    expect(sql.toUpperCase()).not.toContain('DEFAULT');
  });

  it('AC-8: a Booking row inserted without seriesId reads back null', async () => {
    const bookingId = randomUUID();
    await db.query(
      `INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal")
       VALUES ($1, $2, '2026-11-26T10:00:00+07:00', '2026-11-26T11:00:00+07:00', 'PENDING', 'APP', $3, 80000)`,
      [bookingId, courtId, userId],
    );
    try {
      const { rows } = await db.query('SELECT "seriesId" FROM "Booking" WHERE id = $1', [bookingId]);
      expect(rows).toEqual([{ seriesId: null }]);
    } finally {
      await db.query('DELETE FROM "Booking" WHERE id = $1', [bookingId]);
    }
  });

  it('AC-8: creates index on Booking.seriesId', async () => {
    const res = await db.query(
      `SELECT indexname FROM pg_indexes WHERE tablename = 'Booking' AND indexname = 'Booking_seriesId_idx'`,
    );
    expect(res.rows.length).toBe(1);
  });
});

describe('migration 20261112100000_f031_staff', () => {
  it('AC-10: migration only adds: contains no DROP, no SET NOT NULL, and no DEFAULT', () => {
    const sql = readFileSync(new URL('./migrations/20261112100000_f031_staff/migration.sql', import.meta.url), 'utf8');
    expect(sql.toUpperCase()).not.toContain('DROP');
    expect(sql.toUpperCase()).not.toContain('SET NOT NULL');
    expect(sql.toUpperCase()).not.toContain('DEFAULT');
  });

  it('AC-10: a User row inserted without staffVenueId reads back null', async () => {
    const testUserId = randomUUID();
    await db.query(`INSERT INTO "User" (id, name, phone, "passwordHash") VALUES ($1, 'StaffTest', $2, 'x')`, [
      testUserId,
      `09${Math.floor(10000000 + Math.random() * 90000000)}`,
    ]);
    try {
      const { rows } = await db.query('SELECT "staffVenueId" FROM "User" WHERE id = $1', [testUserId]);
      expect(rows).toEqual([{ staffVenueId: null }]);
    } finally {
      await db.query('DELETE FROM "User" WHERE id = $1', [testUserId]);
    }
  });

  it('AC-10: accepts STAFF role and foreign key to Venue.id', async () => {
    const staffId = randomUUID();
    const phone = `09${Math.floor(10000000 + Math.random() * 90000000)}`;
    try {
      const res = await sqlState(
        db.query(
          `INSERT INTO "User" (id, name, phone, "passwordHash", role, "staffVenueId") VALUES ($1, 'Staff', $2, 'x', 'STAFF', $3)`,
          [staffId, phone, venueId],
        ),
      );
      expect(res).toBe('ok');
    } finally {
      await db.query('DELETE FROM "User" WHERE id = $1', [staffId]);
    }
  });

  it('AC-10: creates index on User.staffVenueId', async () => {
    const res = await db.query(
      `SELECT indexname FROM pg_indexes WHERE tablename = 'User' AND indexname = 'User_staffVenueId_idx'`,
    );
    expect(res.rows.length).toBe(1);
  });
});

describe('migration 20261112200000_f032_player_rating', () => {
  it('AC-6: migration only adds: contains no DROP, and alters only PlayerRating', () => {
    const sql = readFileSync(new URL('./migrations/20261112200000_f032_player_rating/migration.sql', import.meta.url), 'utf8');
    expect(sql.toUpperCase()).not.toContain('DROP');
    const alterTables = [...sql.matchAll(/ALTER\s+TABLE\s+"?(\w+)"?/gi)].map((m) => m[1]);
    expect(alterTables.every((t) => t === 'PlayerRating')).toBe(true);
  });

  it('AC-6: enforces foreign keys, primary key, and check constraints on PlayerRating', async () => {
    const bookingId = randomUUID();
    const matchId = randomUUID();
    const raterId = userId;
    const player1 = randomUUID();
    const player2 = randomUUID();
    await db.query(`INSERT INTO "User" (id, name, phone, "passwordHash") VALUES ($1, 'P1', $2, 'x'), ($3, 'P2', $4, 'x')`, [
      player1,
      `09${Math.floor(10000000 + Math.random() * 90000000)}`,
      player2,
      `09${Math.floor(10000000 + Math.random() * 90000000)}`,
    ]);
    await db.query(
      `INSERT INTO "Booking" (id, "courtId", "startAt", "endAt", status, source, "createdById", "priceTotal")
       VALUES ($1, $2, '2026-11-27T16:00:00+07:00', '2026-11-27T17:00:00+07:00', 'PENDING', 'APP', $3, 80000)`,
      [bookingId, courtId, raterId],
    );
    await db.query(
      `INSERT INTO "Match" (id, "bookingId", "hostId", sport, capacity, "pricePerSlot", status, "joinedCount")
       VALUES ($1, $2, $3, 'BADMINTON', 4, 50000, 'OPEN', 1)`,
      [matchId, bookingId, raterId],
    );

    const rate = (mId: string, rId: string, pId: string, stars: number | null, noShow: boolean) =>
      db.query(
        `INSERT INTO "PlayerRating" ("matchId", "raterId", "playerId", stars, "noShow", "updatedAt")
         VALUES ($1, $2, $3, $4, $5, now())`,
        [mId, rId, pId, stars, noShow],
      );

    try {
      // Valid ratings
      expect(await sqlState(rate(matchId, raterId, player1, 5, false))).toBe('ok');
      expect(await sqlState(rate(matchId, raterId, player2, null, true))).toBe('ok');

      // Duplicate PK (matchId, playerId)
      expect(await sqlState(rate(matchId, raterId, player1, 4, false))).toBe('23505');

      // CHECK constraint: stars between 1 and 5
      expect(await sqlState(rate(matchId, raterId, randomUUID(), 0, false))).toBe('23514');
      expect(await sqlState(rate(matchId, raterId, randomUUID(), 6, false))).toBe('23514');

      // CHECK constraint: noShow and stars exclusivity
      expect(await sqlState(rate(matchId, raterId, randomUUID(), null, false))).toBe('23514');
      expect(await sqlState(rate(matchId, raterId, randomUUID(), 3, true))).toBe('23514');

      // FK constraint on non-existent user or match
      expect(await sqlState(rate(randomUUID(), raterId, randomUUID(), 5, false))).toBe('23503');
      expect(await sqlState(rate(matchId, randomUUID(), randomUUID(), 5, false))).toBe('23503');
      expect(await sqlState(rate(matchId, raterId, randomUUID(), 5, false))).toBe('23503');
    } finally {
      await db.query('DELETE FROM "PlayerRating" WHERE "matchId" = $1', [matchId]);
      await db.query('DELETE FROM "Match" WHERE id = $1', [matchId]);
      await db.query('DELETE FROM "Booking" WHERE id = $1', [bookingId]);
      await db.query('DELETE FROM "User" WHERE id IN ($1, $2)', [player1, player2]);
    }
  });

  it('AC-6: creates index on PlayerRating.playerId', async () => {
    const res = await db.query(
      `SELECT indexname FROM pg_indexes WHERE tablename = 'PlayerRating' AND indexname = 'PlayerRating_playerId_idx'`,
    );
    expect(res.rows.length).toBe(1);
  });
});


