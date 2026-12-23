# 0011: Move the backend to Rust (Axum + SQLx) one module at a time

Status: Amended on 2026-12-22 and 2026-12-24. The full migration runs again. See "Amendment (2026-12-24)".
Date: 2026-12-07
Amends: 0002, 0003

## Context

The owner decided on 2026-12-07 to move the backend from NestJS to Rust (`HUMAN_DECISIONS.md`, row 98). The backend in `apps/api` has 6,336 hand-written source lines in 15 modules and 12,089 test lines in 44 test files. The Prisma client adds about 30,700 generated lines.

The web app and the mobile PWA call the API through `packages/client`. They take the API contract from the Zod schemas in `packages/shared`. A change of backend must not break them.

The full plan is in `docs/en/design/2026/12/2026-12-07-rust-migration-plan.md`. Section 10 of that plan holds the Planner review.

## Options

1. **Rewrite the backend in one branch.** One cutover. Risk: weeks with no release, and one large change that no review can check.
2. **Strangler: Rust beside NestJS on one database.** NestJS forwards each migrated route prefix to Rust. Each module moves in its own pull request. Cost: two runtimes in one container while the move runs.
3. **Stay on NestJS.** No work. The owner wants Rust, so this option is out.

## Decision

Choose option 2.

- Stack: Axum 0.8, Tokio, SQLx 0.8 with `rustls`, `argon2`, `utoipa`, and `serde`.
- One Cloud Run service. NestJS stays the front process and forwards the prefixes in `RUST_ROUTES` to Rust on `127.0.0.1:3001`. An empty `RUST_ROUTES` sends all traffic back to NestJS.
- The two processes share a limit of 10 database connections for each instance (ADR 0005, `db-f1-micro`).
- Prisma keeps the migrations until step 15. From step 15, `sqlx::migrate!` takes them over.
- `packages/shared` stays the one source of the API contract. Tests in `harness/contract-parity/` compare it with the Rust types.
- The pilot moves `GET /api/health`, `GET /api/venues`, and `GET /api/courts/:id/availability`. Step 5 measures NestJS and Rust on Cloud Run with the same load script. The owner then decides to go on or to stop.

## Consequences

- ADR 0002 keeps the intake as the source of truth. Its stack line changes: the backend moves from NestJS and Prisma to Rust, module by module.
- ADR 0003 keeps Cloud Run and Cloud SQL. The container runs `prisma migrate deploy` until step 15, and then the Rust migrate command.
- `pnpm check` stays the one check command. Step 2 adds `cargo fmt`, `cargo clippy`, and `cargo test` to it, and extends the comment rule and the 300-line rule to `.rs` files.
- The agy sandbox may block `cargo`. The agy coder then edits files only, and the Planner runs `pnpm check` and sends the errors back.
- When the step 5 gate fails, the owner can stop. Then a pull request deletes `apps/api-rs` and the proxy, and NestJS stays.
- Open owner decisions: `HUMAN_DECISIONS.md`, rows 93 to 97.

## Amendment (2026-12-22)

The owner stopped the full migration (`HUMAN_DECISIONS.md`, row 101). NestJS stays the backend. An endpoint moves to Rust only when a measurement shows that it is slow because of server CPU or memory, and the owner approves it. No endpoint meets this rule today. The step 5 data shows that the database sets the time of the measured endpoint. The merged Rust code stays, with the proxy off. Prisma keeps the migrations. Details: "Scope change" in the migration plan.

The owner approved removing the Rust code from `main` on 2026-12-22 (`HUMAN_DECISIONS.md`, row 102). The code and the proxy stay on the branch `backup/rust-api-rs`. The Docker image, CI, and `pnpm check` no longer build or test Rust. Restore from that branch when a measurement shows a slow endpoint.

## Amendment (2026-12-24)

The owner resumed the full migration (`HUMAN_DECISIONS.md`, row 104). This amendment replaces the amendment of 2026-12-22. The original decision applies again, from step 9 of the migration plan.

- The Rust code and the proxy are back in the repository. The deploy sets no `RUST_ROUTES`, so NestJS serves every route.
- CI builds Rust with the pinned toolchain 1.100.0.
- The Prisma pool has 6 connections, or 3 when `RUST_ROUTES` is set. `DB_POOL_MAX` overrides both values. With routes in Rust, one instance uses 3 (Prisma) + 2 (health) + 2 (listeners) + 2 (Rust) + 1 (Rust health) = 10 connections. Recount before you raise `DB_POOL_MAX` or `RUST_POOL_MAX`.
- Before step 16 removes NestJS, keep it on a backup branch or tag.
