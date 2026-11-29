# Section "Chạy thử local" of a pull request body

Part of the skill `agent-workflow`. Paths such as `scripts/agy-run.mjs` are from the repo root.

The section "Chạy thử local" of a pull request body. Do not start a line there with `AC-n:`: `pr-gates` reads every such line as an AC claim.

```
gh pr checkout <n>
pnpm install
pnpm db:start
pnpm --filter @monsport/api exec prisma migrate deploy
pnpm --filter @monsport/api exec prisma generate
pnpm dev:api
pnpm dev:web
```

- First time on a machine: copy `apps/api/.env.example` to `apps/api/.env`.
- Optional: `pnpm --filter @monsport/api db:seed` loads the demo data. It empties the local tables first.
- Run `pnpm dev:api` and `pnpm dev:web` in two terminals, then open http://localhost:5173.
- Add the screens and flows to check, one per line.
