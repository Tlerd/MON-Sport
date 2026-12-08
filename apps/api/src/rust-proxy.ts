import { type ChildProcess, spawn } from 'node:child_process';
import { request as httpRequest } from 'node:http';
import type { NextFunction, Request, RequestHandler, Response } from 'express';

const DEFAULT_TARGET = 'http://127.0.0.1:3001';

export function parseRustRoutes(value: string | undefined): string[] {
  return (value ?? '')
    .split(',')
    .map((route) => route.trim())
    .filter((route) => route.startsWith('/'));
}

export function matchesRoute(routes: readonly string[], path: string): boolean {
  return routes.some((route) => path === route || path.startsWith(`${route}/`));
}

export function rustProxy(routes: readonly string[], target = DEFAULT_TARGET): RequestHandler {
  const upstream = new URL(target);
  return (req: Request, res: Response, next: NextFunction) => {
    if (!matchesRoute(routes, req.path)) return next();
    const forwarded = httpRequest(
      {
        host: upstream.hostname,
        port: upstream.port,
        method: req.method,
        path: req.originalUrl,
        headers: { ...req.headers, host: req.headers.host, 'x-forwarded-for': req.ip ?? '' },
      },
      (answer) => {
        res.writeHead(answer.statusCode ?? 502, answer.headers);
        answer.pipe(res);
      },
    );
    forwarded.on('error', () => {
      if (res.headersSent) return res.destroy();
      res.status(502).json({ message: 'Bad Gateway' });
    });
    req.pipe(forwarded);
  };
}

export function startRust(bin: string | undefined, onExit: (code: number) => void): ChildProcess | undefined {
  if (!bin) return undefined;
  const child = spawn(bin, [], { stdio: 'inherit', env: process.env });
  child.on('exit', (code) => onExit(code ?? 1));
  child.on('error', () => onExit(1));
  return child;
}
