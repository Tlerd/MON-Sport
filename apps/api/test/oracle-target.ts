import type { INestApplication } from '@nestjs/common';
import { PrismaPg } from '@prisma/adapter-pg';
import request from 'supertest';
import { PrismaClient } from '../src/generated/prisma/client.js';

const POOL_MAX = 6;

export const ORACLE_BASE_URL = process.env.ORACLE_BASE_URL?.trim() || undefined;

export const ORACLE_STREAM_BASE_URL = process.env.ORACLE_STREAM_BASE_URL?.trim() || undefined;

export async function oracleLobbyCaps(total?: number, perIp?: number): Promise<void> {
  if (!ORACLE_BASE_URL) return;
  await request(ORACLE_BASE_URL).post('/api/__test/lobby-caps').send({ total, perIp }).expect(204);
}

let clockAt: Date | null = null;

export const oracleClock = {
  now(): Date {
    return clockAt ?? new Date();
  },
  async set(at: Date | null): Promise<void> {
    clockAt = at;
    if (!ORACLE_BASE_URL) return;
    await request(ORACLE_BASE_URL)
      .post('/api/__test/clock')
      .send({ at: at?.toISOString() ?? null })
      .expect(204);
  },
};

export function oracleHttp(app?: INestApplication) {
  return () => {
    if (ORACLE_BASE_URL) return request(ORACLE_BASE_URL);
    if (!app) throw new Error('oracleHttp requires an INestApplication when ORACLE_BASE_URL is unset');
    return request(app.getHttpServer());
  };
}

let sharedDb: PrismaClient | undefined;

export function oracleDb(): PrismaClient {
  return (sharedDb ??= new PrismaClient({
    adapter: new PrismaPg({ connectionString: process.env.DATABASE_URL, options: '-c TimeZone=UTC', max: POOL_MAX }),
    transactionOptions: { maxWait: 10_000, timeout: 10_000 },
  }));
}
