---
style: ste80
lang: en
---

# F-034: Web matches "Ra Sân" reference screen by screen

Status: accepted
Source:

- User, 16/11/2026: web UI is "too ugly and does not match the design thinking". The reference is `D:\websosanh\claude-fable-5.2-web`, matching `docs/en/design/2026/11/2026-11-14-web-ui-v3/`. Use Sonnet to recode. Edit web only.
- `docs/en/briefs/2026/11/2026-11-14-F-033-giao-dien-web-moi.md` and `docs/en/adr/2026/11/2026-11-14-0009-giao-dien-web-theo-mau-ra-san.md`: keep the layout frame and the "Coming soon" rule unchanged.

## Goal

Each web screen has the same layout, typography hierarchy, spacing, cards, buttons, and states as the reference when running with demo data. Functionality does not change.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| `apps/mobile` | User chose "Web: match reference screen by screen" | When the user requests it |
| API, schema, `packages/shared`, business rules | This brief only changes screens and demo data | Not planned |
| Reference features not yet in the intake (teams, chat, distance) | "Coming soon" rule of F-033 | When the intake has them |
| Demo data on live | Seed runs only against the local database | Not planned |

## Steps

1. `feat/<issue>-1-demo-seed`: `apps/api/prisma/seed.ts` adds demo data: bookings in the next 7 days, 8 open matches covering both sports, a few matches requiring host approval, pending venue owner requests, and a few players. Seed still runs only against `localhost`.
2. `feat/<issue>-2-web-fidelity`: the coder compares each screen pair using screenshots (see "Comparison") and edits `apps/web/src`.

## Comparison

Screenshot script: `.agents/skills/verify-flow/scripts/ui-compare.mjs <image-dir>`. It captures the reference and web at 1440 and 390 px for player, venue owner, and admin. Image name: `<d|m>-<screen>-<ref|web>.png`. Fix until each pair matches in layout, font size, spacing, colors, and cards. Different data does not count as a mismatch.

## Acceptance criteria

- AC-1: After local `pnpm db:seed`, `GET /api/matches` returns at least 8 matches covering both sports (badminton and football).
- AC-2: Running seed twice in a row succeeds without errors.
- AC-3: The web lobby uses a single filter row (All/Singles/Team switch, Skill level, Date) like the reference. Sport chips sit on their own row.
- AC-4: The match card (`mc`) has a left ticket stub with court image, large time, date, and sport label. The card body has type label, title, location, avatar row, price, and action button.
- AC-5: Match detail has the hero, `facts` row, player progress bar, and player grid like the reference.
- AC-6: The home page has all three columns like the reference when data exists: user card, match creation box, match list, "Sắp ra sân", "Đơn vị".
- AC-7: Pages `/san`, `/san/:id`, `/lich-cua-toi`, `/ho-so`, `/chu-san/*`, `/admin/*` match the corresponding reference screens at 1440 px.
- AC-8: From 360 px up, pages have no horizontal scroll and no unintended text truncation. `web-responsive` of `verify-flow` passes.
- AC-9: `pnpm check` passes. All existing tests still pass, and button labels stay unchanged.

Tests for AC-3 to AC-6: `apps/web/src/features/matches/Lobby.test.tsx`, `apps/web/src/app/HomePage.test.tsx`, `apps/web/src/components/MatchCard.test.tsx` (new). AC-1, AC-2: `apps/api/prisma/seed.test.ts` (new). AC-7, AC-8: `verify-flow`.

## Allowed paths

- `apps/web/src/**`
- `apps/api/prisma/seed.ts`
- `apps/api/prisma/seed.test.ts`
- `.agents/skills/verify-flow/scripts/ui-compare.mjs`
- `docs/en/briefs/2026/11/2026-11-16-F-034-web-khop-mau-tung-man.md`
- `PROGRESS.md`
- `@map.md`

## Review

A fresh Reviewer for each PR. Screens change, so run `verify-flow` locally before the PR.

## Assumptions

- Sport chip "Tất cả" changed to "Tất cả môn" on `/san` and `/phong-cho`, because the reference writes it that way (`app.js`). This is an intentional exception to AC-9.
- From 720 px up, the lobby auto-opens the first match so the detail pane is not empty, like the reference. Do not auto-open when the URL has `?tran=` or when the user has closed the detail pane. There is no test for this behavior yet because jsdom lacks `matchMedia`: low finding accepted and recorded in `PROGRESS.md`.
