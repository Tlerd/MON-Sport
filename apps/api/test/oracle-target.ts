import { createServer } from 'node:http';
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

export interface CimdReply {
  status?: number;
  headers?: Record<string, string>;
  body?: string;
  hang?: boolean;
}

/** A local server for the client metadata that the Rust fetcher reads. Undefined without ORACLE_BASE_URL. */
export async function startCimdStub() {
  const base = ORACLE_BASE_URL;
  if (!base) return undefined;
  let reply: CimdReply = {};
  const paths: string[] = [];
  const server = createServer((req, res) => {
    paths.push(req.url ?? '');
    if (reply.hang) return;
    res.writeHead(reply.status ?? 200, reply.headers);
    res.end(reply.body ?? '');
  });
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
  const address = server.address();
  if (!address || typeof address === 'string') throw new Error('the metadata stub has no port');
  await request(base).post('/api/__test/cimd').send({ origin: `http://127.0.0.1:${address.port}` }).expect(204);
  return {
    paths,
    set(next: CimdReply): void {
      reply = next;
    },
    reset(): void {
      reply = {};
      paths.length = 0;
    },
    async close(): Promise<void> {
      await request(base).post('/api/__test/cimd').send({ origin: null }).expect(204);
      server.closeAllConnections();
      await new Promise<void>((resolve) => server.close(() => resolve()));
    },
  };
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
