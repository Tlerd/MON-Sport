import { createServer, type Server } from 'node:http';
import type { AddressInfo } from 'node:net';
import 'reflect-metadata';
import { Controller, Get, type INestApplication, Module } from '@nestjs/common';
import { Test } from '@nestjs/testing';
import request from 'supertest';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { matchesRoute, parseRustRoutes, rustProxy, startRust } from './rust-proxy.js';

describe('parseRustRoutes', () => {
  it('splits, trims and drops entries without a leading slash', () => {
    expect(parseRustRoutes(' /api/health , ,api/x,/api/venues')).toEqual(['/api/health', '/api/venues']);
    expect(parseRustRoutes(undefined)).toEqual([]);
    expect(parseRustRoutes('')).toEqual([]);
  });
});

describe('matchesRoute', () => {
  it('matches the prefix on a path boundary only', () => {
    expect(matchesRoute(['/api/health'], '/api/health')).toBe(true);
    expect(matchesRoute(['/api/venues'], '/api/venues/1')).toBe(true);
    expect(matchesRoute(['/api/venues'], '/api/venues-old')).toBe(false);
    expect(matchesRoute([], '/api/health')).toBe(false);
  });
});

describe('rustProxy', () => {
  let upstream: Server;
  let target = '';

  beforeAll(async () => {
    upstream = createServer((req, res) => {
      res.writeHead(503, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ from: 'rust', url: req.url }));
    });
    await new Promise<void>((resolve) => upstream.listen(0, '127.0.0.1', resolve));
    target = `http://127.0.0.1:${(upstream.address() as AddressInfo).port}`;
  });

  afterAll(() => {
    upstream.close();
  });

  @Controller('api/other')
  class OtherController {
    @Get()
    get() {
      return { from: 'nest' };
    }
  }

  @Module({ controllers: [OtherController] })
  class OtherModule {}

  const apps: INestApplication[] = [];
  afterAll(async () => {
    await Promise.all(apps.map((app) => app.close()));
  });

  const nest = async (routes: string[], to: string) => {
    const moduleRef = await Test.createTestingModule({ imports: [OtherModule] }).compile();
    const app = moduleRef.createNestApplication();
    app.use(rustProxy(routes, to));
    await app.init();
    apps.push(app);
    return app.getHttpServer();
  };

  it('forwards a listed path with status, body and query string', async () => {
    const res = await request(await nest(['/api/health'], target)).get('/api/health?x=1');
    expect(res.status).toBe(503);
    expect(res.body).toEqual({ from: 'rust', url: '/api/health?x=1' });
  });

  it('leaves an unlisted path to the next handler', async () => {
    const res = await request(await nest(['/api/health'], target)).get('/api/other');
    expect(res.body).toEqual({ from: 'nest' });
  });

  it('answers 502 when Rust is not running', async () => {
    const res = await request(await nest(['/api/health'], 'http://127.0.0.1:1')).get('/api/health');
    expect(res.status).toBe(502);
  });
});

describe('startRust', () => {
  it('does nothing without a binary and reports the exit code of the child', async () => {
    expect(startRust(undefined, () => undefined)).toBeUndefined();
    const code = await new Promise<number>((resolve) => startRust('false', resolve));
    expect(code).toBe(1);
  });
});
