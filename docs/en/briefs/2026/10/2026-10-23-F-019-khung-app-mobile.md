---
style: ste80
lang: en
---

# F-019: Mobile app shell (PWA at `/app/`)

Status: draft, awaiting review
Source: ADR 0006 (Accepted on 23/10/2026: "ADR 0006 as proposed"). Intake changed on 23/10/2026: Out of scope, Inputs and outputs, Quality "Device". `DESIGN.md` section "Mobile app shell". `docs/en/design/2026/10/2026-10-23-ke-hoach-app-mobile.md` steps 2, 3, and 7. Prototype on branch `exp/ui-d-mobile` (commit `e2120b3`).

## Goal

The user opens `https://<service>/app/` on a phone and sees the mobile app shell: top bar, role-based tab bar, and bars that hide or show on scroll as in the `DESIGN.md` table. Verify with `verify-flow --app mobile` at 390px.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Tab contents: Book court, Lobby, My schedule, Notifications, venue owner screens | Each screen group is one brief, per steps 4 to 6 of the plan | Brief F-020 onward |
| Web Push in the app | Needs the app service worker and the Notifications screen | Notifications tab brief |
| Native app, store release | Intake: out of scope | Not planned |
| Admin in the app | `DESIGN.md`: admin uses web | Not planned |
| Change the web UI | F-017 is done. This brief only moves shared code | Not planned |
| Run offline | Intake does not require it | Not planned |
| Sign up, Google login, Zalo login, and OTP step in the app | Intake UC-1 has these methods. This brief only needs phone and password login to know the role, because the role decides the tab bar | Me tab brief, after F-004 and F-018 |
| App service worker | No Notifications screen yet. Plan step 3 has the service worker; this brief defers it | Notifications tab brief |

## Acceptance criteria

Each AC has one test. The test name starts with the label, for example `AC-1`. The hook tests use mocked `window.scrollY` and mocked `requestAnimationFrame`. The hook has this contract, in `apps/mobile/src/hooks/useHideOnScroll.ts`:

```ts
useHideOnScroll({ locked }: { locked: boolean }): { topHidden: boolean; tabHidden: boolean }
```

`locked` = `true` when a sheet, menu, or keyboard is open. The hook measures scroll distance from the most recent direction change, not per event. Page bottom is `scrollY + innerHeight >= scrollHeight - 1`. When `locked` changes from `true` to `false`, the hook resets the scroll-distance anchor to the current `scrollY`. `ContextBar` reads `topHidden`. `ActionBar` reads `tabHidden`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | `packages/client` has `api.ts`, `format.ts`, `push.ts` moved from `apps/web/src/lib/` | Test imports `formatVnd` from `@monsport/client` | `formatVnd(240000)` = `240.000đ`. `apps/web/src/lib/` no longer has those three files. All `apps/web` tests still pass |
| AC-2 | Fixture `harness/fixtures/bad/apps/mobile/src/x.ts` imports `apps/web/src/y.ts`, and `harness/fixtures/bad/packages/client/src/x.ts` imports `apps/mobile/src/y.ts` | `harness/boundaries.test.mjs` runs `depcruise` | The fixture has both target files. The test checks `violation.from` of each new file, not only the rule name. Existing rule `app-imports-app` reports the first file. Existing rule `package-imports-app` reports the second file. The "Fix:" message of `app-imports-app` mentions `packages/client` |
| AC-3 | `scrollY` = 300, both bars shown | Scroll down to 309 in one event | `topHidden` = `true`, `tabHidden` = `true` |
| AC-4 | `scrollY` = 300, both bars shown | 9 events, each down 1px, to 309 | `topHidden` = `true`, `tabHidden` = `true` |
| AC-5 | Both bars hidden at `scrollY` = 600 | Scroll up to 591 | `topHidden` = `false`, `tabHidden` = `false` |
| AC-6 | Both bars hidden at `scrollY` = 56 | Scroll up to 50 (6px, below the 8px threshold) | `topHidden` = `false`, `tabHidden` = `false`, because 50 < 52 |
| AC-7 | Both bars hidden at `scrollY` = 1100, page height 2000px, viewport height 812px | Scroll down to the page bottom (`scrollY` = 1187.5) | `tabHidden` = `false`. `topHidden` = `true` |
| AC-8 | Both bars hidden at `scrollY` = 300, then `locked` = `true` | Scroll up to 100 | `topHidden` = `true` (stays still). `tabHidden` = `true`. `ActionBar` stays shown. Then `locked` = `false`: both bars keep their state until the next scroll over 8px |
| AC-8b | Both bars shown at `scrollY` = 300 | Set `locked` = `true`, do not scroll | `tabHidden` = `true`. `topHidden` = `false` |
| AC-9 | `prefers-reduced-motion: reduce`, `scrollY` = 0 | Scroll down to 200 | `topHidden` = `false`, `tabHidden` = `false` |
| AC-10 | Screen has `ContextBar` and `ActionBar`, `scrollY` = 300 | Scroll down to 400 | `ContextBar` has class `at-top` (sticks to `top: 0`). `ActionBar` has class `at-bottom` (flush with the bottom safe area). Scroll up 9px and both classes are removed |
| AC-11 | Guest not logged in | Open `/app/` | Tab bar has 5 tabs in order: Book court, Lobby, My schedule, Notifications, Me |
| AC-12 | Venue owner Bình logged in, with 2 `PENDING` bookings | Open `/app/` | Tab bar has: Requests, Court schedule, Revenue, Notifications, Me. Requests tab shows `2`. With 0 `PENDING` bookings, no number is shown |
| AC-13 | Admin logged in | Open `/app/` | App shows "Use web for admin" and a link to `/admin`. No tab bar |
| AC-14 | Guest on the Me tab | Log in with `0901234567` and the correct password in the login sheet | Sheet closes. App calls `GET /api/auth/me` and shows the user's tabs |
| AC-15 | Guest on the Me tab | Log in with `0901234567` and the wrong password | Sheet stays open and shows "Wrong phone number or password". Messages for 403 and 429 are the ones returned by the API |
| AC-16 | A sheet is open | User presses Escape, or taps the backdrop | Sheet closes. Focus returns to the button that opened the sheet |
| AC-17 | Container running with `WEB_DIST` and `MOBILE_DIST` (e2e like `serve-web.e2e.test.ts`) | Send requests: `GET /app/lich-cua-toi` and `GET /app/` with `Accept: text/html`, `GET /app`, `GET /app/assets/<file>.js`, `GET /app/missing.js`, `GET /lich-cua-toi`, `GET /api/health`, then `POST /api/auth/login` and `GET /api/auth/me` with the received cookie | Both `/app/...` pages return 200 with `apps/mobile` `index.html`, without a long `max-age`. `GET /app` returns 301 to `/app/`. JS file returns 200. `/app/missing.js` returns 404. `/lich-cua-toi` returns web `index.html`. Health is unchanged. The `session` cookie works for `/api/auth/me` |
| AC-18 | Build of `apps/mobile` | Read `manifest.webmanifest` | `id` = `/app/`, `name` = "MONSPORT", `start_url` = `/app/`, `scope` = `/app/`, `display` = `standalone`, with 192px and 512px icons |
| AC-19 | Without `MOBILE_DIST` | API starts, then browser opens `GET /app/` | API runs as before. `GET /app/` returns web `index.html`, as before this brief |

`verify-flow --app mobile` is not an AC, because `ac-check` only reads tests. It is in "Done when" and in the Tests column of PR 3.

## Contract

This brief adds no endpoints. The app calls existing endpoints: `GET /api/auth/me`, `POST /api/auth/login`, `POST /api/auth/logout`, `GET /api/owner/bookings?status=PENDING` (count for the Requests tab).

| Item | Change | Details |
|---|---|---|
| `@monsport/client` | new package | `api.ts` (fetch with cookies, errors into `ApiError`), `format.ts`, `push.ts`. Imports only from `@monsport/shared` and browser APIs |
| `MOBILE_DIST` | new environment variable | Build directory of `apps/mobile`. `Dockerfile` sets `/app/apps/mobile/dist` |

## Data

No table changes.

## Build order

Each row is one PR. Each PR passes `pnpm check`. The coder may only copy files in `apps/mobile/` from branch `exp/ui-d-mobile`, then edit them to match the ACs and `DESIGN.md`. Do not copy or merge any other file from that branch: that branch is older than `main`, and it drops `serveWeb` from `main.ts` and AC-24 of F-013.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | `packages/client`, update web imports, import-rule fixture | `packages/client/`, `apps/web/src/` (only update imports and delete `lib/api.ts`, `lib/format.ts`, `lib/push.ts`), `apps/web/package.json`, `pnpm-lock.yaml`, `.dependency-cruiser.cjs` (only the "Fix:" message), `harness/` | AC-1, AC-2 |
| 2 | Shell for `apps/mobile`: Vite with `base: '/app/'`, router, `TopBar`, `ContextBar`, `ActionBar`, `TabBar`, `Sheet`, `useHideOnScroll`, login sheet, empty screen for each tab, manifest and icons | `apps/mobile/`, `package.json` (script `dev:mobile`), `pnpm-lock.yaml`, `DESIGN.md` (remove "Valid only after ADR 0006") | AC-3 to AC-16, AC-18 |
| 3 | Serve at `/app/`, deploy, verify-flow | `apps/api/src/serve-web.ts`, `apps/api/src/serve-web.e2e.test.ts`, `apps/api/src/main.ts`, `Dockerfile`, `.github/workflows/`, `.agents/skills/verify-flow/`, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`, `PROGRESS.md` | AC-17, AC-19. `verify-flow --app mobile` passes in the `image` check |

## Edit boundaries

- Allowed to edit: paths in Build order.
- Do not edit: `apps/api/src/modules/`, `apps/api/prisma/`, `packages/shared/src/`, `apps/web` UI (only update import lines).

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Web service worker and manifest have scope `/`, so they cover `/app/` too | PR 1, PR 2 | Web `sw.js` has no fetch handler, so it does not intercept `GET /app/`. App manifest has its own `id` and `scope` (AC-18). `push.ts` in `packages/client` currently hardcodes `register('/sw.js')`. Before the app uses push, the Notifications brief adds `swUrl` and `scope` parameters |
| Updating imports breaks web | PR 1 | All `apps/web` tests pass. `verify-flow --target local` passes before opening the PR |
| Path `/app/` collides with web routes | PR 3 | Web has no route starting with `/app`. AC-17 checks both |
| Session cookie | AC-14, AC-17 | Same origin, same `session` cookie. Do not change `SameSite` |

This brief does not touch money, concurrency, schema, or new personal data. One Reviewer per PR is enough.

## Assumptions

- App route names use accent-free Vietnamese, like web: `/app/`, `/app/phong-cho`, `/app/lich-cua-toi`, `/app/thong-bao`, `/app/toi`, `/app/chu-san/yeu-cau`, `/app/chu-san/lich`, `/app/chu-san/doanh-thu`.
- Tabs open an empty screen with "Coming soon" until their own brief is done. The Me tab has login and logout in this brief, because the role decides the tab bar.
- Web does not auto-redirect phones to `/app/`. The Book court tab brief decides this.
- This brief has no service worker for the app, unlike step 3 of `docs/en/design/2026/10/2026-10-23-ke-hoach-app-mobile.md`. Reason: no push yet and no offline need yet.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Should web auto-redirect phones to `/app/`, and when | You | No. Book court brief |

## Done when

- All ACs have passing tests, with test names containing the label.
- `pnpm check` passes on the last PR.
- `verify-flow --app mobile --target local` passes at 390px and 360px: no horizontal scroll, tab bar hides then shows again. Report has screenshots.
- Deploy runs, and `verify-flow --app mobile --target live` passes (you run it with `VERIFY_*` accounts).
