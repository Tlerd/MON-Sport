import 'reflect-metadata';
import { NestFactory } from '@nestjs/core';
import type { NestExpressApplication } from '@nestjs/platform-express';
import { AppModule } from './app.module.js';
import { migrateIfNeeded } from './migrate-if-needed.js';
import { assertSessionSecret } from './modules/auth/session.js';
import { assertGoogleConfig } from './modules/auth/google.config.js';
import { assertOtpConfig } from './modules/otp/otp-config.js';
import { parseRustRoutes, RustDrain, rustHealthGuard, rustProxy, startRust, waitForRust } from './rust-proxy.js';
import { serveMobile, serveWeb } from './serve-web.js';
import { setupApp } from './setup-app.js';

assertSessionSecret();
assertOtpConfig();
assertGoogleConfig();
if (process.env.MIGRATE_ON_START) await migrateIfNeeded();
const app = setupApp(await NestFactory.create<NestExpressApplication>(AppModule));
const rustRoutes = parseRustRoutes(process.env.RUST_ROUTES);
if (rustRoutes.length > 0) {
  const rustTarget = process.env.RUST_URL;
  const rustChild = startRust(process.env.RUST_BIN, (code) => process.exit(code || 1));
  if (rustChild) {
    app.get(RustDrain).watch(rustChild);
    try {
      await waitForRust(rustTarget);
    } catch {
      rustChild.kill('SIGTERM');
      process.exit(1);
    }
  }
  app.use(rustHealthGuard(rustTarget));
  app.use(rustProxy(rustRoutes, rustTarget, { skipHealth: true }));
}
if (process.env.MOBILE_DIST) serveMobile(app, process.env.MOBILE_DIST);
if (process.env.WEB_DIST) serveWeb(app, process.env.WEB_DIST);
await app.listen(Number(process.env.PORT ?? 3000));
