---
style: ste80
lang: en
---

# F-039: Player skill level on the mobile app

Status: accepted
Source: `docs/en/briefs/2026/11/2026-11-10-F-029-trinh-do-nguoi-choi.md` (web and API are done, W4, UC-18, BR-53). `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md` ("port to app"). `PROGRESS.md`, step 1. Issue #307.

## Goal

On the `/app/` app, players select their skill level when registering. The lobby filters matches by the host's skill level. Match cards and the detail sheet show the host's skill level.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| API, schema, `packages/shared` | F-029 is done. The contract is sufficient | Unchanged |
| Edit skill level after registration | Web does not have it yet either | A later brief, when users need it |
| Skill level for Google accounts | Non-goal of F-029 | When users need it |
| F-030, F-031, F-032 on the app | Each feature has its own brief | A later brief |

## Rules

1. Use `SKILL_LEVEL_LABELS` and `SKILL_LEVEL_REQUIRED_MESSAGE` from `packages/shared`. Text matches web: "Trình độ", "Mọi trình độ", "Trình độ: <level>".
2. Call `api()` with `json:` when there is a body.
3. Tap targets are at least 44px tall. Pages do not scroll horizontally at 360px and 390px. Use `tokens.css` and existing components (`Chip`, `ContextBar`).

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | The "Tạo tài khoản" sheet is open | View the sheet | The sheet has a "Trình độ" select field with three levels "Mới chơi", "Trung bình", "Khá", with no level selected |
| AC-2 | The user fills in all fields, agrees, and has not selected a skill level | Tap "Tạo tài khoản" | The sheet shows "Chọn trình độ" and sends no request |
| AC-3 | The user selects "Khá" | Tap "Tạo tài khoản" | The app sends `POST /api/auth/register` with `skillLevel: "ADVANCED"` |
| AC-4 | The lobby is open | View the filter | The filter has a "Mọi trình độ" chip (selected by default) and the three levels. The initial request has no `level` |
| AC-5 | The lobby is open | Select the "Khá" chip. Select "Khá" again | Sends `GET /api/matches?level=ADVANCED`. Matches the user has joined also filter by skill level, like sport and date. Selecting it again returns to "Mọi trình độ" and the request has no `level` |
| AC-6 | The "Khá" filter is selected | The SSE stream sends an event, and the lobby reloads | The reload request still has `level=ADVANCED` |
| AC-7 | A match with `hostSkillLevel: "INTERMEDIATE"` and a match with `hostSkillLevel: null` | Open the lobby | The first card shows "Trình độ: Trung bình". The second card has no skill level label |
| AC-8 | The detail sheet of a match with `hostSkillLevel: "BEGINNER"` | Open the sheet | The sheet shows "Trình độ: Mới chơi". When `null`, the sheet does not have this line |
| AC-9 | 390x812 and 360x800 screens | Open the lobby and the registration sheet | The pages do not scroll horizontally. `verify-flow` `mobile-lobby` checks the skill level filter at both screen sizes |

## Allowed paths

- `apps/mobile/src/features/auth/RegisterSheet.tsx` and its tests
- `apps/mobile/src/features/lobby/**`
- `packages/client/src/lobby.ts` and its tests
- `.agents/skills/verify-flow/scripts/mobile-lobby.mjs`, `scripts/mobile-account.mjs` and `references/flows/mobile-lobby.md`
- `docs/en/briefs/2026/11/2026-11-20-F-039-app-mobile-trinh-do.md`, `PROGRESS.md`, `COMPLETED.md`, `@map.md`

## Steps

1. `feat/307-1-mobile-skill-level`: AC-1 to AC-9. One PR: small feature, screen changes only.

## Review

A new Reviewer for the PR. There are screen changes, so run `verify-flow` locally before the PR. The app starts sending `skillLevel`, a personal data field shown publicly. `PRIVACY_NOTICE` already states this (F-029 AC-10), and the app's registration sheet already shows that notice. The Reviewer checks BR-20 and BR-53.

## Assumptions

| Assumption | Why |
|---|---|
| The app requires selecting a skill level, like web | F-029 left it optional on the app only because the app did not have the select field yet |
| The skill level filter is a chip group in the same `ContextBar` | The app lobby filters sport and date using chips. One control style for all filters |
