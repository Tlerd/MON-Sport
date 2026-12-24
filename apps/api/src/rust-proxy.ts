import { type ChildProcess, spawn } from 'node:child_process';
import { request as httpRequest } from 'node:http';
import { Injectable, type OnApplicationShutdown } from '@nestjs/common';
import type { NextFunction, Request, RequestHandler, Response } from 'express';

const DEFAULT_TARGET = 'http://127.0.0.1:3001';
const DRAIN_MS = 8_000;

export type SignalSource = Pick<NodeJS.EventEmitter, 'once' | 'off'>;

export type StartRustOptions = {
  args?: string[];
  signals?: SignalSource;
};

export type WaitForRustOptions = {
  timeoutMs?: number;
  intervalMs?: number;
  probeTimeoutMs?: number;
};

function resolveTarget(target?: string): URL {
  return new URL(target && target.trim() !== '' ? target : DEFAULT_TARGET);
}

export function parseRustRoutes(value: string | undefined): string[] {
  return (value ?? '')
    .split(',')
    .map((route) => route.trim())
    .filter((route) => route.startsWith('/'));
}

export function matchesRoute(routes: readonly string[], path: string): boolean {
  return routes.some((route) => path === route || path.startsWith(`${route}/`));
}

export type RustProxyOptions = { skipHealth?: boolean };

function isHealthRead(req: Request): boolean {
  return (req.method === 'GET' || req.method === 'HEAD') && (req.path === '/api/health' || req.path === '/api/health/');
}

export function rustProxy(routes: readonly string[], target = DEFAULT_TARGET, options: RustProxyOptions = {}): RequestHandler {
  const upstream = resolveTarget(target);
  return (req: Request, res: Response, next: NextFunction) => {
    if (!matchesRoute(routes, req.path)) return next();
    if (options.skipHealth && isHealthRead(req)) return next();
    const forwarded = httpRequest(
      {
        host: upstream.hostname,
        port: upstream.port,
        method: req.method,
        path: req.originalUrl,
        headers: { ...req.headers, 'x-forwarded-for': req.ip ?? '' },
      },
      (answer) => {
        res.writeHead(answer.statusCode ?? 502, answer.headers);
        answer.on('error', () => res.destroy());
        answer.on('aborted', () => res.destroy());
        answer.on('close', () => {
          if (!answer.complete && !res.destroyed) res.destroy();
        });
        answer.pipe(res);
      },
    );
    forwarded.on('error', () => {
      if (res.destroyed || res.writableEnded) return;
      if (res.headersSent) return res.destroy();
      res.status(502).json({ message: 'Bad Gateway' });
    });
    res.on('close', () => {
      if (!res.writableFinished) forwarded.destroy();
    });
    req.on('error', () => forwarded.destroy());
    req.pipe(forwarded);
  };
}

function probeHealthOnce(
  url: URL,
  timeoutMs: number,
  onDone: (statusCode: number | null) => void,
) {
  let settled = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const finish = (statusCode: number | null) => {
    if (settled) return;
    settled = true;
    if (timer) clearTimeout(timer);
    onDone(statusCode);
  };
  const probe = httpRequest(url, { method: 'GET' }, (answer) => {
    answer.resume();
    finish(answer.statusCode ?? null);
  });
  timer = setTimeout(() => {
    probe.destroy();
    finish(null);
  }, timeoutMs);
  probe.on('error', () => finish(null));
  probe.end();
  return () => {
    if (settled) return;
    settled = true;
    if (timer) clearTimeout(timer);
    probe.destroy();
  };
}

export function rustHealthGuard(target = DEFAULT_TARGET, timeoutMs = 3_000): RequestHandler {
  const url = new URL('/api/health', resolveTarget(target));
  return (req: Request, res: Response, next: NextFunction) => {
    if (!isHealthRead(req)) return next();
    const cancel = probeHealthOnce(url, timeoutMs, (statusCode) => {
      if (res.destroyed || res.writableEnded) return;
      if (statusCode === 200) return next();
      res.status(503).json({ status: 'error', db: 'down' });
    });
    res.on('close', () => {
      if (!res.writableFinished) cancel();
    });
  };
}

export async function waitForRust(target = DEFAULT_TARGET, options: WaitForRustOptions = {}): Promise<void> {
  const url = new URL('/api/health', resolveTarget(target));
  const timeoutMs = options.timeoutMs ?? 10_000;
  const intervalMs = options.intervalMs ?? 50;
  const probeTimeoutMs = options.probeTimeoutMs ?? 1_000;
  const deadline = Date.now() + timeoutMs;

  while (true) {
    const remaining = deadline - Date.now();
    const status = await new Promise<number | null>((resolve) =>
      probeHealthOnce(url, Math.max(1, Math.min(probeTimeoutMs, remaining)), resolve),
    );
    if (status !== null) return;
    const waitMs = Math.min(intervalMs, deadline - Date.now());
    if (waitMs <= 0) throw new Error('Rust backend did not start listening in time');
    await new Promise((resolve) => setTimeout(resolve, waitMs));
  }
}

export function startRust(
  bin: string | undefined,
  onExit: (code: number) => void,
  options: StartRustOptions = {},
): ChildProcess | undefined {
  if (!bin) return undefined;
  const signals = options.signals ?? process;
  const child = spawn(bin, options.args ?? [], { stdio: 'inherit', env: process.env });
  let stopping = false;
  let settled = false;
  const stop = () => {
    stopping = true;
    child.kill('SIGTERM');
  };
  const cleanup = () => {
    signals.off('SIGTERM', stop);
    signals.off('SIGINT', stop);
  };
  signals.once('SIGTERM', stop);
  signals.once('SIGINT', stop);
  child.on('exit', (code) => {
    cleanup();
    if (stopping || settled) return;
    settled = true;
    onExit(code || 1);
  });
  child.on('error', () => {
    cleanup();
    if (stopping || settled) return;
    settled = true;
    onExit(1);
  });
  return child;
}

@Injectable()
export class RustDrain implements OnApplicationShutdown {
  private child: ChildProcess | undefined;

  watch(child: ChildProcess): void {
    this.child = child;
  }

  onApplicationShutdown(_signal?: string, timeoutMs = DRAIN_MS): Promise<void> {
    const child = this.child;
    if (!child?.pid || child.exitCode !== null || child.signalCode !== null) return Promise.resolve();
    return new Promise((resolve) => {
      const timer = setTimeout(() => child.kill('SIGKILL'), timeoutMs);
      child.once('exit', () => {
        clearTimeout(timer);
        resolve();
      });
    });
  }
}
