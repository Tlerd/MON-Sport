import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import pg from 'pg';

const CHECK_TIMEOUT_MS = 3_000;
const API_DIR = fileURLToPath(new URL('..', import.meta.url));

export type MigrateOptions = {
  connectionString?: string;
  migrationsDir?: string;
  runMigrate?: () => void;
};

function readLocalMigrations(migrationsDir: string): string[] {
  return readdirSync(migrationsDir, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && existsSync(join(migrationsDir, entry.name, 'migration.sql')))
    .map((entry) => entry.name);
}

export async function hasPendingMigrations(connectionString: string, migrationsDir: string): Promise<boolean> {
  let client: pg.Client | undefined;
  try {
    const localMigrations = readLocalMigrations(migrationsDir);
    if (!connectionString) return true;
    client = new pg.Client({
      connectionString,
      connectionTimeoutMillis: CHECK_TIMEOUT_MS,
      query_timeout: CHECK_TIMEOUT_MS,
    });
    client.on('error', () => undefined);
    await client.connect();
    const result = await client.query<{ migration_name: string }>(
      'SELECT migration_name FROM _prisma_migrations WHERE finished_at IS NOT NULL AND rolled_back_at IS NULL',
    );
    const applied = new Set(result.rows.map((row) => row.migration_name));
    return localMigrations.some((name) => !applied.has(name));
  } catch {
    return true;
  } finally {
    await client?.end().catch(() => undefined);
  }
}

function runPrismaMigrateDeploy(apiDir: string): void {
  const isWindows = process.platform === 'win32';
  const bin = isWindows ? 'node_modules\\.bin\\prisma.cmd' : join(apiDir, 'node_modules', '.bin', 'prisma');
  const result = spawnSync(bin, ['migrate', 'deploy'], {
    cwd: apiDir,
    stdio: 'inherit',
    shell: isWindows,
  });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(`prisma migrate deploy exited with code ${String(result.status ?? 'null')}`);
  }
}

export async function migrateIfNeeded(options: MigrateOptions = {}): Promise<boolean> {
  const connectionString = options.connectionString ?? process.env.DATABASE_URL ?? '';
  const migrationsDir = options.migrationsDir ?? join(API_DIR, 'prisma', 'migrations');
  const pending = await hasPendingMigrations(connectionString, migrationsDir);
  if (!pending) {
    console.log('No pending migrations; skipping prisma migrate deploy.');
    return false;
  }
  const runner = options.runMigrate ?? (() => runPrismaMigrateDeploy(API_DIR));
  runner();
  return true;
}
