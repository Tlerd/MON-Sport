import { relative, resolve, sep } from 'node:path';
import type { NestExpressApplication } from '@nestjs/platform-express';
import type { NextFunction, Request, Response } from 'express';
import { denyFraming } from './security-headers.js';

const IMMUTABLE_CACHE = 'public, max-age=31536000, immutable';
const REVALIDATE_CACHE = 'no-cache';
const IMMUTABLE_DIRS = ['assets/', '_expo/static/'];

function cacheControlFor(rootDir: string, filePath: string): string {
  const rel = relative(rootDir, filePath).split(sep).join('/');
  return IMMUTABLE_DIRS.some((prefix) => rel.startsWith(prefix)) ? IMMUTABLE_CACHE : REVALIDATE_CACHE;
}

function staticOptions(dir: string, extra?: { prefix?: string; index?: boolean }) {
  const rootDir = resolve(dir);
  return {
    ...extra,
    setHeaders: (res: Response, filePath: string) => {
      res.setHeader('Cache-Control', cacheControlFor(rootDir, filePath));
    },
  };
}

function sendIndex(res: Response, indexPath: string): void {
  res.sendFile(indexPath, { headers: { 'Cache-Control': REVALIDATE_CACHE } });
}

export function serveMobile(app: NestExpressApplication, dir: string): void {
  app.use((req: Request, res: Response, next: NextFunction) => {
    if (req.path === '/app') {
      const q = req.url.includes('?') ? req.url.slice(req.url.indexOf('?')) : '';
      res.redirect(301, `/app/${q}`);
      return;
    }
    next();
  });
  app.useStaticAssets(dir, staticOptions(dir, { prefix: '/app', index: false }));
  const index = resolve(dir, 'index.html');
  app.use((req: Request, res: Response, next: NextFunction) => {
    const p = req.path.toLowerCase();
    const isApp = p === '/app/' || p.startsWith('/app/');
    const page = (req.method === 'GET' || req.method === 'HEAD') && isApp;
    if (page && !req.path.includes('.') && req.accepts(['html', 'json']) === 'html') {
      sendIndex(res, index);
    } else {
      next();
    }
  });
}

export function serveWeb(app: NestExpressApplication, dir: string): void {
  app.useStaticAssets(dir, staticOptions(dir));
  const index = resolve(dir, 'index.html');
  app.use((req: Request, res: Response, next: NextFunction) => {
    const p = req.path.toLowerCase();
    const page = (req.method === 'GET' || req.method === 'HEAD') && !p.startsWith('/api/') && p !== '/api';
    if (page && !req.path.includes('.') && req.accepts(['html', 'json']) === 'html') {
      if (p === '/ket-noi-ai' || p.startsWith('/ket-noi-ai/')) denyFraming(res);
      sendIndex(res, index);
    } else next();
  });
}
