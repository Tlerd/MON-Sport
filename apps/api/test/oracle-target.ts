import type { INestApplication } from '@nestjs/common';
import request from 'supertest';

export const ORACLE_BASE_URL = process.env.ORACLE_BASE_URL;

export function oracleHttp(app: INestApplication) {
  return () => request(ORACLE_BASE_URL ?? app.getHttpServer());
}

export async function setOracleClock(at: Date | null): Promise<void> {
  if (!ORACLE_BASE_URL) return;
  await request(ORACLE_BASE_URL)
    .post('/api/__test/clock')
    .send({ at: at?.toISOString() ?? null })
    .expect(204);
}
