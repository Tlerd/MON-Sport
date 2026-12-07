---
style: ste80
lang: en
---

# F-044: Store consent evidence by version

Status: accepted
Source: `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, criteria C3 and V2, and the section "Việc agent làm được trong code", row 2.

## Goal

MONSPORT can prove who consented, when they consented, and which document they consented to. Each consent stores `consentAt` together with the document version code (`LEGAL_DOCS_VERSION`). Users who have not consented to the current version must consent on the web before continuing. This user can be a staff member, a venue owner created by admin, an old account, or a user who consented to an old version. Venue owners no longer consent on behalf of staff.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Consent screen on the app (`apps/mobile`) | Build web first. Build the app after web runs stably (`docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`) | Step 3 of this brief |
| API rejects actions from users who have not consented | Requires changing every guard. Web blocks at the screen first | When the app consent is done (step 3) |
| Withdraw consent, delete account | Brief F-045 | F-045 |
| Store full document text in the DB | Versioned documents are already in git (`packages/shared/src/legal/`, `packages/shared/src/account.ts`). The version code points to the exact document | When a lawyer requires it |
| Customer consent entered manually by the venue owner during a phone call | Customers have no account. Needs a decision from the project owner | Later brief |
| Admin consent | Admin is an operator, not a data subject of the service | Never |

## Research

The agent opened these texts on 03/12/2026. Recheck after 03/03/2027. URLs are in `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, source items [4] and [5].

| Requirement | Legal basis |
|---|---|
| Consent is valid only when the data subject knows the data controller and purpose | Law 91/2025 Art. 9 Cl. 2(b) |
| The controller stores consent evidence: who, when, and what content | Decree 356/2025 Art. 6 Cl. 1, 2 |
| No one consents on behalf of an adult data subject | Law 91/2025 Art. 9 |

## Acceptance criteria

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | User registers with a phone number on web or app | API creates the account | `consentAt` is the creation time, `consentVersion` equals `LEGAL_DOCS_VERSION` |
| AC-2 | User completes registration with Google | API creates the account | `consentAt` and `consentVersion` are the same as AC-1 |
| AC-3 | Venue owner creates a staff member | API creates the staff account | `consentAt` and `consentVersion` are null |
| AC-4 | Logged-in user, not admin, has `consentVersion` different from `LEGAL_DOCS_VERSION` or null | Call `GET /api/auth/me` | Result has `consentRequired: true`. Users with the current version and admin receive `consentRequired: false` |
| AC-5 | Logged-in user | Call `POST /api/auth/consent` with `{ consent: true }` | API writes `consentAt` as the call time and `consentVersion` as `LEGAL_DOCS_VERSION`, returns `SessionUser` with `consentRequired: false` |
| AC-6 | Body does not have `consent: true` | Call `POST /api/auth/consent` | 400 with `Messages.consent`. DB is unchanged |
| AC-7 | Not logged in | Call `POST /api/auth/consent` | 401 |
| AC-8 | Admin | Call `POST /api/auth/consent` | 403. DB is unchanged |
| AC-9 | Web user with `consentRequired: true` | Open any page that requires login | Web shows the screen "Thông báo bảo vệ dữ liệu cá nhân" instead of the page content. The screen has all 5 paragraphs of `PRIVACY_NOTICE` and links to "Quy chế hoạt động", "Chính sách bảo mật". The screen has an unchecked consent checkbox, a "Đồng ý và tiếp tục" button, and a "Đăng xuất" button |
| AC-10 | Screen from AC-9 | Click "Đồng ý và tiếp tục" when the checkbox is unchecked | Button is disabled or shows `Messages.consent`. Does not call the API |
| AC-11 | Screen from AC-9 | Check the checkbox then click "Đồng ý và tiếp tục" | Web calls AC-5, then shows the page the user opened. API errors are shown with `errorMessage` |
| AC-12 | Screen from AC-9 | At 390px screen width | No horizontal scroll. Buttons are at least 44px tall |
| AC-13 | Public page (`/`, `/quy-che`, `/chinh-sach-bao-mat`, `/lien-he`, login, register) | User with `consentRequired: true` opens the page | Page displays normally, not blocked |

## Contract

`packages/shared`:

- `SessionUser` adds `consentRequired: z.boolean()`.
- `ConsentInput = z.object({ consent: z.literal(true, { error: Messages.consent }) })`.

API:

- `GET /api/auth/me` returns `SessionUser` with `consentRequired`.
- `POST /api/auth/consent`, body `ConsentInput`, requires a login session, returns `SessionUser`.
- Login and registration return `SessionUser` with `consentRequired`.

## Data

- `User.consentVersion String? @db.VarChar(20)`: document version code that the user consented to. Null when the user has not consented to any versioned document.
- Migration only adds a nullable column. No backfill: old accounts consented to the version before F-043, so they must consent again.
- Update `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, rows `User` and `User.consentAt`, and add `User.consentVersion`.

## Steps

| Step | Branch | Paths | Criteria |
|---|---|---|---|
| 1 | `feat/f044-1-consent-api` | `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/<new>_f044_consent_version/`, `apps/api/src/generated/prisma/**`, `apps/api/src/modules/auth/`, `apps/api/src/modules/staff/`, `packages/shared/src/booking.ts`, `packages/shared/src/account.ts`, tests next to them, tests and fixtures building `SessionUser` in `apps/web/src/` and `apps/mobile/src/` (only add field), `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `PROGRESS.md`, `@map.md` | AC-1 to AC-8 |
| 2 | `feat/f044-2-web-consent-gate` | `apps/web/src/features/auth/`, `apps/web/src/app/router.tsx`, `apps/web/src/app/styles.css`, tests next to them, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-9 to AC-13 |
| 3 | `feat/f044-3-mobile-consent-gate`. Wait for web to be stable: start when step 2 runs stably on live | `apps/mobile/src/features/auth/`, `apps/mobile/src/app/`, tests next to them, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | Same as AC-9 to AC-12, on the app |

Each step is one pull request that passes the check command on its own. Step 1 changes the schema and personal data: use the strongest model, Reviewer, a Carbon pass, and skill `rule-review`.

## Assumptions

- The consent version is `LEGAL_DOCS_VERSION`, because the consent checkbox points to both `PRIVACY_NOTICE` and the legal pages. Changing any document bumps this version code, and everyone consents again.
- Old accounts must consent again. This is the safer option: the version they consented to did not state the data controller.
- Admin does not need to consent (`consentRequired: false`).
