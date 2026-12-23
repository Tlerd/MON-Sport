import { mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { afterAll, describe, expect, it, vi } from 'vitest';
import { hasPendingMigrations, migrateIfNeeded } from './migrate-if-needed.js';

const realMigrationsDir = fileURLToPath(new URL('../prisma/migrations', import.meta.url));
const tempDirs: string[] = [];

function createTempMigrations(names: string[]): string {
  const dir = mkdtempSync(join(tmpdir(), 'monsport-migrations-'));
  tempDirs.push(dir);
  for (const name of names) {
    const sub = join(dir, name);
    mkdirSync(sub, { recursive: true });
    writeFileSync(join(sub, 'migration.sql'), '-- test\n');
  }
  return dir;
}

function realMigrationNames(): string[] {
  return readdirSync(realMigrationsDir, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name);
}

describe('migrateIfNeeded', () => {
  afterAll(() => {
    for (const dir of tempDirs) rmSync(dir, { recursive: true, force: true });
  });

  it('MIG-1: returns false and skips the runner when all local migrations are applied (including fewer local than applied)', async () => {
    const connectionString = process.env.DATABASE_URL ?? '';
    expect(connectionString).not.toBe('');

    await expect(hasPendingMigrations(connectionString, realMigrationsDir)).resolves.toBe(false);

    const runner = vi.fn();
    await expect(migrateIfNeeded({ connectionString, migrationsDir: realMigrationsDir, runMigrate: runner })).resolves.toBe(
      false,
    );
    expect(runner).not.toHaveBeenCalled();

    const subsetDir = createTempMigrations(realMigrationNames().slice(0, 1));
    await expect(hasPendingMigrations(connectionString, subsetDir)).resolves.toBe(false);
  });

  it('MIG-2: returns true and calls the runner when an unapplied local migration folder exists', async () => {
    const connectionString = process.env.DATABASE_URL ?? '';
    const withPendingDir = createTempMigrations([...realMigrationNames(), '20990101000000_pending_test']);

    await expect(hasPendingMigrations(connectionString, withPendingDir)).resolves.toBe(true);

    const runner = vi.fn();
    await expect(migrateIfNeeded({ connectionString, migrationsDir: withPendingDir, runMigrate: runner })).resolves.toBe(
      true,
    );
    expect(runner).toHaveBeenCalledTimes(1);
  });

  it('MIG-3: returns true when the database is unreachable', async () => {
    const unreachableUrl = 'postgresql://monsport:monsport@127.0.0.1:59999/monsport_unreachable';
    await expect(hasPendingMigrations(unreachableUrl, realMigrationsDir)).resolves.toBe(true);

    const runner = vi.fn();
    await expect(migrateIfNeeded({ connectionString: unreachableUrl, migrationsDir: realMigrationsDir, runMigrate: runner })).resolves.toBe(
      true,
    );
    expect(runner).toHaveBeenCalledTimes(1);
  });

  it('MIG-4: rejects when the migration runner fails', async () => {
    const connectionString = process.env.DATABASE_URL ?? '';
    const withPendingDir = createTempMigrations([...realMigrationNames(), '20990101000001_failing_test']);

    await expect(
      migrateIfNeeded({
        connectionString,
        migrationsDir: withPendingDir,
        runMigrate: () => {
          throw new Error('migrate failed');
        },
      }),
    ).rejects.toThrow('migrate failed');
  });
});
