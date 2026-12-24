import { EventEmitter } from 'node:events';
import { createServer, get as httpGet, type Server } from 'node:http';
import type { AddressInfo } from 'node:net';
import 'reflect-metadata';
import { Controller, Get, HttpException, type INestApplication, Module } from '@nestjs/common';
import { Test } from '@nestjs/testing';
import request from 'supertest';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { matchesRoute, parseRustRoutes, RustDrain, rustHealthGuard, rustProxy, startRust, waitForRust } from './rust-proxy.js';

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

@Controller('api/other')
class OtherController {
  @Get()
  get() {
    return { from: 'nest' };
  }
}

@Controller('api/health')
class HealthController {
  @Get()
  get() {
    return { status: 'ok', db: 'up' };
  }
}

@Module({ controllers: [OtherController, HealthController] })
class OtherModule {}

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

  it('destroys client response when upstream cuts mid-body', async () => {
    const server = createServer((_req, res) => {
      res.writeHead(200, { 'content-type': 'text/plain', 'content-length': '100' });
      res.write('partial');
      setTimeout(() => res.destroy(), 20);
    });
    await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
    const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;

    const moduleRef = await Test.createTestingModule({ imports: [OtherModule] }).compile();
    const app = moduleRef.createNestApplication();
    app.use(rustProxy(['/api/cut'], url));
    await app.listen(0, '127.0.0.1');
    const port = (app.getHttpServer().address() as AddressInfo).port;

    try {
      const result = await new Promise<{ body: string; complete: boolean; errored: boolean }>((resolve) => {
        let body = '';
        let errored = false;
        const clientReq = httpGet(`http://127.0.0.1:${port}/api/cut`, (res) => {
          res.on('data', (chunk: Buffer) => {
            body += chunk.toString('utf8');
          });
          res.on('error', () => {
            errored = true;
            resolve({ body, complete: res.complete, errored });
          });
          res.on('close', () => {
            resolve({ body, complete: res.complete, errored });
          });
        });
        clientReq.setTimeout(1000, () => {
          clientReq.destroy();
          resolve({ body, complete: false, errored: true });
        });
      });
      expect(result.body).toBe('partial');
      expect(result.complete).toBe(false);
    } finally {
      await app.close();
      await new Promise<void>((resolve) => server.close(() => resolve()));
    }
  });

  it('destroys upstream request when client aborts mid-stream', async () => {
    let markUpstreamClosed!: () => void;
    const upstreamClosed = new Promise<void>((resolve) => {
      markUpstreamClosed = resolve;
    });
    const server = createServer((_req, res) => {
      res.writeHead(200, { 'content-type': 'text/plain' });
      res.write('open');
      res.on('close', () => markUpstreamClosed());
    });
    await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
    const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;

    const moduleRef = await Test.createTestingModule({ imports: [OtherModule] }).compile();
    const app = moduleRef.createNestApplication();
    app.use(rustProxy(['/api/stream'], url));
    await app.listen(0, '127.0.0.1');
    const port = (app.getHttpServer().address() as AddressInfo).port;

    try {
      await new Promise<void>((resolve, reject) => {
        const clientReq = httpGet(`http://127.0.0.1:${port}/api/stream`, (res) => {
          res.once('data', () => {
            clientReq.destroy();
            resolve();
          });
        });
        clientReq.on('error', reject);
      });
      await Promise.race([
        upstreamClosed,
        new Promise<never>((_, reject) => setTimeout(() => reject(new Error('upstream stayed open')), 1000)),
      ]);
    } finally {
      await app.close();
      await new Promise<void>((resolve) => server.close(() => resolve()));
    }
  });
});

describe('rustHealthGuard', () => {
  const apps: INestApplication[] = [];
  afterAll(async () => {
    await Promise.all(apps.map((app) => app.close()));
  });

  const mount = async (to: string, timeoutMs?: number) => {
    const moduleRef = await Test.createTestingModule({ imports: [OtherModule] }).compile();
    const app = moduleRef.createNestApplication();
    app.use(rustHealthGuard(to, timeoutMs));
    app.use(rustProxy(['/api/other-rust'], to));
    await app.init();
    apps.push(app);
    return app.getHttpServer();
  };

  it('calls next when Rust /api/health returns 200', async () => {
    const server = createServer((_req, res) => {
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ status: 'ok', db: 'up' }));
    });
    await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
    const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
    try {
      const res = await request(await mount(url)).get('/api/health');
      expect(res.status).toBe(200);
      expect(res.body).toEqual({ status: 'ok', db: 'up' });

      const trailing = await request(await mount(url)).get('/api/health/');
      expect(trailing.status).toBe(200);
      expect(trailing.body).toEqual({ status: 'ok', db: 'up' });
    } finally {
      await new Promise<void>((resolve) => server.close(() => resolve()));
    }
  });

  it('answers 503 when Rust /api/health returns non-200 or errors', async () => {
    const server = createServer((_req, res) => {
      res.writeHead(503, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ status: 'error', db: 'down' }));
    });
    await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
    const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
    try {
      const unhealthy = await request(await mount(url)).get('/api/health');
      expect(unhealthy.status).toBe(503);
      expect(unhealthy.body).toEqual({ status: 'error', db: 'down' });

      const down = await request(await mount('http://127.0.0.1:1')).get('/api/health');
      expect(down.status).toBe(503);
      expect(down.body).toEqual({ status: 'error', db: 'down' });
    } finally {
      await new Promise<void>((resolve) => server.close(() => resolve()));
    }
  });

  it('answers 503 when Rust /api/health times out', async () => {
    const server = createServer((_req, res) => {
      setTimeout(() => {
        if (!res.destroyed) res.end();
      }, 500);
    });
    await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
    const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
    try {
      const res = await request(await mount(url, 80)).get('/api/health');
      expect(res.status).toBe(503);
      expect(res.body).toEqual({ status: 'error', db: 'down' });
    } finally {
      await new Promise<void>((resolve) => server.close(() => resolve()));
    }
  });
});

@Controller('api/health')
class UnhealthyController {
  @Get()
  get() {
    throw new HttpException({ status: 'error', db: 'down' }, 503);
  }
}

@Module({ controllers: [UnhealthyController] })
class UnhealthyModule {}

describe('health with guard and proxy on /api/health', () => {
  it('checks Rust once and lets NestJS answer 503', async () => {
    let probes = 0;
    let proxied = 0;
    const server = createServer((req, res) => {
      if (req.headers['x-forwarded-for'] !== undefined) proxied += 1;
      probes += 1;
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ status: 'ok', db: 'up' }));
    });
    await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
    const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
    const moduleRef = await Test.createTestingModule({ imports: [UnhealthyModule] }).compile();
    const app = moduleRef.createNestApplication();
    app.use(rustHealthGuard(url));
    app.use(rustProxy(['/api/health'], url, { skipHealth: true }));
    await app.init();
    try {
      const res = await request(app.getHttpServer()).get('/api/health');
      expect(res.status).toBe(503);
      expect(res.body).toEqual({ status: 'error', db: 'down' });
      expect(probes).toBe(1);
      expect(proxied).toBe(0);

      const trailing = await request(app.getHttpServer()).get('/api/health/');
      expect(trailing.status).toBe(503);
      expect(trailing.body).toEqual({ status: 'error', db: 'down' });
      expect(probes).toBe(2);
      expect(proxied).toBe(0);
    } finally {
      await app.close();
      await new Promise<void>((resolve) => server.close(() => resolve()));
    }
  });
});

describe('waitForRust', () => {
  it('resolves when Rust answers HTTP (any status) and rejects on timeout', async () => {
    const server = createServer((_req, res) => {
      res.writeHead(503);
      res.end();
    });
    await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
    const port = (server.address() as AddressInfo).port;
    try {
      await expect(waitForRust(`http://127.0.0.1:${port}`, { timeoutMs: 500, intervalMs: 20 })).resolves.toBeUndefined();
    } finally {
      await new Promise<void>((resolve) => server.close(() => resolve()));
    }

    await expect(waitForRust('http://127.0.0.1:1', { timeoutMs: 120, intervalMs: 20, probeTimeoutMs: 50 })).rejects.toThrow();
  });
});

describe('startRust', () => {
  it('does nothing without a binary and reports the exit code of the child', async () => {
    expect(startRust(undefined, () => undefined)).toBeUndefined();
    const code = await new Promise<number>((resolve) => startRust('false', resolve));
    expect(code).toBe(1);
  });

  it('exits non-zero on unexpected 0 exit and skips onExit when stopped by signal', async () => {
    const signalsA = new EventEmitter();
    const unexpectedCode = await new Promise<number>((resolve) =>
      startRust(process.execPath, resolve, { args: ['-e', 'process.exit(0)'], signals: signalsA }),
    );
    expect(unexpectedCode).toBe(1);

    const signalsB = new EventEmitter();
    let exitCalled = false;
    const child = startRust(
      process.execPath,
      () => {
        exitCalled = true;
      },
      { args: ['-e', 'setInterval(() => {}, 1000)'], signals: signalsB },
    )!;
    const closed = new Promise<void>((resolve) => child.once('exit', () => resolve()));
    signalsB.emit('SIGTERM');
    expect(signalsB.listenerCount('SIGTERM')).toBe(0);
    await closed;
    expect(exitCalled).toBe(false);
    expect(signalsB.listenerCount('SIGINT')).toBe(0);
  });
});

describe('RustDrain', () => {
  const exited = (child: ReturnType<typeof startRust>) => child?.exitCode !== null || child.signalCode !== null;
  const start = (script: string) => startRust(process.execPath, () => undefined, { args: ['-e', script], signals: new EventEmitter() })!;

  it('AC-4: closing the app waits for the Rust child to exit', async () => {
    const moduleRef = await Test.createTestingModule({ providers: [RustDrain] }).compile();
    const app = moduleRef.createNestApplication();
    await app.init();
    const child = start('setTimeout(() => {}, 500)');
    app.get(RustDrain).watch(child);
    await app.close();
    expect(exited(child)).toBe(true);
    expect(child.exitCode).toBe(0);
  });

  it('AC-4: kills a child that does not drain in time', async () => {
    const drain = new RustDrain();
    const child = start('setInterval(() => {}, 1000)');
    drain.watch(child);
    await drain.onApplicationShutdown(undefined, 100);
    expect(exited(child)).toBe(true);
  });

  it('AC-4: resolves at once without a child or after the child is gone', async () => {
    const drain = new RustDrain();
    await drain.onApplicationShutdown();
    const child = start('process.exit(0)');
    await new Promise((resolve) => child.once('exit', resolve));
    drain.watch(child);
    await drain.onApplicationShutdown();
  });
});
