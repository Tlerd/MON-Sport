---
style: ste80
lang: en
---

# F-029: Player skill level

Status: draft
Source: `docs/en/requirements/2026/11/2026-11-10-intake-monsport-v2.md` (section W4, UC-18). `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`. User on 10/11/2026: build a real V2 feature to test the fix-escalation ladder (PR 218), two builds, not yet merged.

## Goal

Players select their skill level when registering on the web, and the lobby filters matches by the host's skill level. Verify with API tests and web screen tests.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Edit skill level after registration | Needs a new profile screen | A later brief, when you need it |
| Skill level for Google accounts and app accounts | Build web first. These two flows do not send skill level, so the value is `null` | App brief for W4 |
| Separate skill level for each match | Intake W4 filters by player skill level. A match takes the host's skill level | When you need it |
| Update `verify-flow` | Trial build not yet merged. Run `verify-flow` on the kept build | Before merge |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

- AC-1: `RegisterRequest` accepts `skillLevel` as `BEGINNER`, `INTERMEDIATE`, or `ADVANCED`, and accepts when this field is omitted. Other values are rejected. `MatchLobbyQuery` accepts `level` with the same three values.
- AC-2: `POST /api/auth/register` with `skillLevel` saves that value to `User.skillLevel`. When `skillLevel` is omitted, the value is `null`.
- AC-3: `GET /api/matches?level=<mức>` returns only matches whose host is at that level. When `level` is omitted, the result includes all matches, including matches whose host has not selected a level.
- AC-4: Each `MatchView` of the lobby and of match details has `hostSkillLevel`. The value is `null` when the host has not selected a level.
- AC-5: `GET /api/matches?level=EXPERT` returns 400 with `Messages.invalid`.
- AC-6: The migration is additive only. Existing users keep `skillLevel` as `null`, and login still works.
- AC-10: `PRIVACY_NOTICE` states "trình độ" in the collected data, and says that everyone, including users who are not logged in, sees the host's name and skill level in the lobby (Law 91/2025).
- AC-7: The web registration form has a "Trình độ" select field with three levels "Mới chơi", "Trung bình", "Khá". Submitting the form without a selection shows "Chọn trình độ" and sends no request. When selected, the request includes `skillLevel`.
- AC-8: The web lobby has a "Trình độ" filter with "Tất cả" and the three levels. "Tất cả" is the default and does not send `level`. Selecting a level sends `level` for that level. When the lobby reloads due to an SSE event, the request keeps `level`.
- AC-9: Each match card in the web lobby shows the host's skill level label. The card shows no label when `hostSkillLevel` is `null`.

## Contract

`packages/shared/src/account.ts`:

```ts
export const SkillLevel = z.enum(['BEGINNER', 'INTERMEDIATE', 'ADVANCED']);
export const SKILL_LEVEL_LABELS = { BEGINNER: 'Mới chơi', INTERMEDIATE: 'Trung bình', ADVANCED: 'Khá' } as const;
export const SKILL_LEVEL_REQUIRED_MESSAGE = 'Chọn trình độ';
// RegisterRequest: thêm skillLevel: SkillLevel.optional(). App gửi request không có trường này.
```

`packages/shared/src/match.ts`:

- `MatchLobbyQuery`: add `level: SkillLevel.optional()`.
- `MatchView`: add `hostSkillLevel: SkillLevel.nullable().optional()`. `optional` keeps the existing app type-checking.

No new route. `GET /api/matches` accepts an additional `level` query.

## Data

- New enum `SkillLevel` (`BEGINNER`, `INTERMEDIATE`, `ADVANCED`).
- New column `User.skillLevel SkillLevel?`. No default. No index: the lobby filters via a join with `User`, and the number of open matches is small.
- Record `SkillLevel` and `User.skillLevel` in `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`.

## Lock order

No new locks. Registration and the lobby do not touch `Venue`, `Court`, or `Booking`.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract, schema, server | `packages/shared/src/account.ts`, `packages/shared/src/account.test.ts`, `packages/shared/src/match.ts`, `packages/shared/src/match.test.ts`, `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/`, `apps/api/prisma/migration.test.ts`, `apps/api/prisma/seed.ts`, `apps/api/src/modules/auth/`, `apps/api/src/modules/matches/`, `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, `HUMAN_DECISIONS.md`, `PROGRESS.md` | AC-1 to AC-6, AC-10 |
| 2 | Screen | `apps/web/src/features/auth/RegisterForm.tsx`, `apps/web/src/features/auth/RegisterForm.test.tsx`, `apps/web/src/app/App.test.tsx`, `apps/web/src/features/matches/` | AC-7 to AC-9 |

## Edit boundaries

- May edit: the paths in "Build order", in their respective steps.
- Leave unchanged without approval: `apps/mobile/`, `packages/client/`, `apps/api/src/modules/bookings/`, `apps/api/src/modules/finance/`, existing migrations, `DESIGN.md`, `REVIEW.md`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Schema: add enum and column | Step 1 | Additive only, column allows `null`. Test AC-6. Review in a fresh session |
| Personal data: skill level is tied to the host's name and shown publicly | Step 1, `MatchView`, `PRIVACY_NOTICE` | AC-10: registration notice states skill level and public display. Do not include phone number in view (BR-20) |
| Regression: app and Google registration | Step 1 | `skillLevel` is `optional`. Existing registration tests must pass |

## Assumptions

| Assumption | Why |
|---|---|
| Three levels: "Mới chơi", "Trung bình", "Khá" | Intake W4 lists three levels. Level names are an open question for you |
| A match takes the host's skill level. Record as BR-53 in `business-rules.md` | Intake W4 filters by player skill level, and does not add a column to match |
| Seed assigns skill levels to sample hosts | Without seed, every filter on demo data gives an empty lobby |
| Web requires selection, API does not require it | App and Google do not have a select field yet |

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Names of the three levels. Default: "Mới chơi", "Trung bình", "Khá". Step 1 adds this row to `HUMAN_DECISIONS.md` | You | none |
| Does the Google flow require selecting a skill level during registration? Default: no (non-goal) | You | none |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
