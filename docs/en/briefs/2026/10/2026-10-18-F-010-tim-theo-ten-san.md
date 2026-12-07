---
style: ste80
lang: en
---

# F-010: Search by court name

Status: draft
Source: intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`: UC-2 (use case table: "Search by court name to open the page of the venue that has that court", UC-2 example: you search "Sân 1" and the app opens the "Cầu lông A" page). `docs/en/requirements/2026/10/2026-10-16-use-cases.md` UC-2 (2.1). The rest of UC-2 is already done in F-008.

## Goal

Users, including unauthenticated users, type a court name into the search box and open the venue that has that court. Verify with the intake example: type "Sân 1", click "Cầu lông A", and see the courts of "Cầu lông A".

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Search by venue name, address, or sport | The intake only allows searching by court name (2.1) | When the venue list is longer than 10 |
| Search API | `GET /api/venues` already returns every court. At 200 views per day and a few venues, server-side search is not needed | When the venue list is slower than the 300 ms target |
| Pre-select the matching court after opening the venue | Use case 2.1 says "open the venue page", then the user picks a court in step 4 | When the user requests it |

## Assumptions

| Assumption | Reason |
|---|---|
| The search box is case-insensitive and accent-insensitive. The letter `đ` matches `d` | Users typing on phones often omit accents. The intake states no rule. Choose the rule least likely to miss matches |
| The search box trims leading and trailing whitespace. An empty string shows no results | An empty box searches for nothing |
| A court name matches when it contains the search string | "san 1" matches "Sân 1" and "Sân 10" |
| "Open the venue page" means setting the "Chọn đơn vị" field of the "Giờ trống" section | The app does not have a separate page per venue yet. That field is where users view the courts of a venue |
| The user always clicks a result, even when only one venue matches | Auto-opening a venue changes the screen while the user is still typing |
| After clicking a result, the search box and result list stay unchanged | Users trying another venue do not have to type again |

## Acceptance criteria

Common data: `GET /api/venues` returns three venues. "Cầu lông A" has "Sân 1" and "Sân 2". "Cầu lông B" has "Sân 1". "Bóng đá C" has "Sân Đông". The screen is the "Giờ trống" section from F-008.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | An unauthenticated user opens the app | Type "Sân 1" into the "Tìm theo tên sân" box | The result list has "Cầu lông A" and "Cầu lông B", each item with the matching court names ("Sân 1"). "Bóng đá C" is not present |
| AC-2 | Same as AC-1 | Type "san 1", then "SÂN 1", then "san dong" | "san 1" and "SÂN 1" give the same results as AC-1. "san dong" gives exactly one item: "Bóng đá C" with "Sân Đông" |
| AC-3 | The results of AC-1 are showing | Click "Cầu lông A" | The "Chọn đơn vị" field has value "Cầu lông A". The "Chọn sân" field shows "Sân 1" and "Sân 2" with no court selected. Focus moves to the "Chọn sân" field (`document.activeElement` is that field). The search box still has "Sân 1" and the result list still shows |
| AC-4 | Same as AC-1 | Type "xyz" | The `role="status"` region shows "Không có sân nào tên như vậy". There are no result items |
| AC-5 | The results of AC-1 are showing | Clear the search box, then type only whitespace | There are no result items. The text "Không có sân nào tên như vậy" is not present |
| AC-6 | The user has selected "Cầu lông A", "Sân 1", and a date, and the available slots list is showing | Type "Sân Đông" and click "Bóng đá C" | The "Chọn đơn vị" field is "Bóng đá C". The "Chọn sân" field has no court selected. The old available slots list is cleared. The "Chọn ngày" field keeps the selected date. There is no `role="alert"` |
| AC-8 | The user has selected "Cầu lông A", "Sân 1", and a date. The search box has "Sân 1" | Click "Cầu lông A" in the results, then click it again | On each click: the "Chọn sân" field has no court selected, the available slots list is cleared, the date stays unchanged, and `document.activeElement` is the "Chọn sân" field. The focus request changes on each click (for example a counter), so the second click also sets focus |
| AC-7 | A logged-in user with role `USER` | Open the app | The "Tìm theo tên sân" box appears exactly once, in the "Giờ trống" section. The "Đặt sân" section does not have that box |

## Contract

No API change and no schema change. The pure function `normalizeName(text)` is in `apps/web/src/features/venues/search.ts`. It runs these steps in this exact order:

1. Lowercase.
2. Decompose accents (NFD).
3. Remove combining marks (`\p{M}`).
4. Replace `đ` with `d`.
5. Collapse every whitespace sequence into a single space.
6. Trim leading and trailing whitespace.

NFD does not decompose `đ` and `Đ`, so lowercase must come first. The function `findVenues(venues, query)` returns the venues that have at least one matching court, with the matching courts, ordered by venue name.

Clicking a result runs the same reset steps as the "Chọn đơn vị" field: set the venue, reset the court, clear the available slots list, clear the alert, keep the date. Then the web app sets focus on the "Chọn sân" field after that field renders, using a ref and a `useEffect` that runs on the focus request set by the click. The "Chọn sân" field only exists when a venue is selected, so the click does not call `focus()` directly.

## Data

No change.

## Build order

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Search by court name (AC-1 to AC-8) | `apps/web/src/features/venues/search.ts`, `apps/web/src/features/venues/search.test.ts`, `apps/web/src/features/venues/VenueBrowser.tsx`, `apps/web/src/features/venues/VenueBrowser.test.tsx`, `apps/web/src/app/App.test.tsx`, `apps/web/src/app/styles.css`, `PROGRESS.md` | AC-1 to AC-6 and AC-8 in `VenueBrowser.test.tsx`. AC-7 in `App.test.tsx`. `search.test.ts` adds the pure cases of AC-2: uppercase `Đ`, `đ`, two spaces, `ơ ư ă â ê ô` |

## Edit boundaries

- May edit: the paths in "Build order".
- Leave unchanged without approval: `apps/api/`, `packages/shared/`, `apps/web/src/features/bookings/`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Matching rule misses court names with special accents | `normalizeName` | AC-2 and pure function tests with `Đ`, `đ`, combining marks |
| Focus lost when opening a venue | `VenueBrowser.tsx` | AC-3 checks focus |

This slice does not change money, locks, schema, or personal data. It needs one Reviewer in a fresh session. It does not need `rule-review`.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Should a court be pre-selected when only one court matches? This slice does not pre-select | User | No |

## Done when

- Every AC has a passing test with its label in the name.
- `pnpm check` passes.
- A Reviewer in a fresh session reviewed the pull request.
