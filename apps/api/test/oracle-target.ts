import { createServer, type Server } from 'node:http';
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

/** Listens on a free local port and returns the origin. */
async function listen(server: Server): Promise<string> {
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
  const address = server.address();
  if (!address || typeof address === 'string') throw new Error('the stub has no port');
  return `http://127.0.0.1:${address.port}`;
}

async function stop(server: Server): Promise<void> {
  server.closeAllConnections();
  await new Promise<void>((resolve) => server.close(() => resolve()));
}

/**
 * A local eSMS gateway. The Rust server sends each OTP here, and `send` gets the phone and the code.
 * When `send` throws, the gateway refuses the message. Undefined without ORACLE_BASE_URL.
 */
export async function startEsmsStub(send: (phone: string, code: string) => unknown) {
  const base = ORACLE_BASE_URL;
  if (!base) return undefined;
  const server = createServer(async (req, res) => {
    let raw = '';
    for await (const chunk of req.setEncoding('utf8')) raw += chunk;
    const { Phone, Content } = JSON.parse(raw) as { Phone: string; Content: string };
    let CodeResult = '100';
    try {
      await send(Phone, Content.slice(-6));
    } catch {
      CodeResult = '99';
    }
    res.writeHead(200, { 'content-type': 'application/json' });
    res.end(JSON.stringify({ CodeResult }));
  });
  const esmsUrl = `${await listen(server)}/send`;
  const configure = async (dailyCap?: number): Promise<void> => {
    await request(base).post('/api/__test/otp').send({ esmsUrl, dailyCap }).expect(204);
  };
  await configure();
  return {
    setDailyCap: configure,
    async close(): Promise<void> {
      await request(base).post('/api/__test/otp').send({}).expect(204);
      await stop(server);
    },
  };
}

/** The OTP service of the Rust server, behind its test routes. It throws like the NestJS service. */
export function oracleOtp() {
  const call = async (path: string, body: object) => {
    const res = await request(ORACLE_BASE_URL!).post(`/api/__test/otp/${path}`).send(body);
    if (res.status >= 400) {
      throw Object.assign(new Error(res.body.message), { status: res.status, retryAfter: res.body.retryAfter });
    }
    return res.body;
  };
  return {
    issue: (phone: string, purpose: string): Promise<{ resendAfter: number }> => call('issue', { phone, purpose }),
    async consume(_tx: unknown, phone: string, purpose: string, code: string): Promise<void> {
      await call('consume', { phone, purpose, code });
    },
  };
}

export interface GoogleTarget {
  enabled: boolean;
  clientId?: string;
  clientSecret?: string;
  redirectUri?: string;
  /** The provider metadata to use. Without it, the server runs discovery at `discoveryUrl`. */
  provider?: object;
  discoveryUrl?: string;
}

/** A local Google token endpoint for the Rust server. Undefined without ORACLE_BASE_URL. */
export async function startGoogleStub(token: () => Promise<Response>) {
  const base = ORACLE_BASE_URL;
  if (!base) return undefined;
  const server = createServer(async (req, res) => {
    if (req.method !== 'POST' || req.url !== '/token') {
      res.writeHead(404);
      res.end();
      return;
    }
    const reply = await token();
    res.writeHead(reply.status, Object.fromEntries(reply.headers));
    res.end(await reply.text());
  });
  const url = await listen(server);
  return {
    url,
    async configure(target: GoogleTarget): Promise<void> {
      await request(base).post('/api/__test/google').send(target).expect(204);
    },
    async close(): Promise<void> {
      await request(base).post('/api/__test/google').send({}).expect(204);
      await stop(server);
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
