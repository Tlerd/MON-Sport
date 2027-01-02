---
style: ste80
lang: en
---

# F-033: New web interface based on the "Ra Sân" template

Status: accepted
Source:

- User, 14/11/2026: "remove all of the old interface, use this new interface (web only), for features not yet built show coming soon when clicking a button, if any process in the project is missing then add it yourself". <!-- lint-ok -->
- Template: `docs/en/design/2026/11/2026-11-14-web-ui-v3/` (`index.html`, `styles.css`, `app.js`, `data.js`).
- `docs/en/adr/2026/11/2026-11-14-0009-giao-dien-web-theo-mau-ra-san.md`: the template is the source of the web interface, and the "Coming soon" rule.
- Intake `docs/en/requirements/2026/10/2026-10-16-intake-monsport-v1.md`: the "Terms" table, UC-2 (the sentence "App coming soon..."), "Quality" (web remains usable at 390px screen width).

## Goal

Users, venue owners, staff, and admins use the web with the frame, colors, typography, and layout of the template. All existing features continue to work as before. Each button in the template that has no real feature yet shows "Coming soon".

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| `apps/mobile` | The user said "web only". The app keeps `DESIGN.md` | When the user requests it |
| Changing API, schema, `packages/shared`, business rules | This brief only changes screens | No plan |
| Building new features from the template. Players: teams, team vs team matches, chat, invite to play, share, edit profile, global search. Venue owners: lock time slots, toggle courts, register new venue. Admin: violation reports, toggle sports. Venues: ratings and distance | Not in intake yet | When intake and each feature's brief are approved |
| Switching roles in the account menu | The template uses it for preview. Real roles come from the account | No plan |

## General rules

1. Layout, classes, and tokens come from `docs/en/design/2026/11/2026-11-14-web-ui-v3/styles.css` and `app.js`. The old `apps/web/src/app/styles.css` is deleted completely and rewritten from the template's `styles.css`. No classes from the old interface remain in `apps/web/src`, except the classes listed in "Retained classes".
2. Tokens live in `apps/web/src/app/theme.css` (copied from `:root` of the template). Components do not write raw color codes.
3. The product name is MONSPORT. The logo is the `--lime` ball and the text "MONSPORT" in the display font family.
4. Use the terms from the intake: "match" (not "kèo"), "venue" (not "cụm sân"), "court", "host", "lobby". Keep the exact text of all existing buttons, headings, and messages, unless the "Screens" table specifies otherwise.
5. Do not show mock data from the template. A block without real data shows the "Coming soon" empty state. A button without a real feature calls `comingSoon()`: floating toast "Coming soon", no route change, no API call.
6. No "Sample interface, mock data" line and no model name in the product.
7. Responsive layout by width follows `docs/en/design/2026/11/2026-11-14-web-responsive.md`, not the template's `@media` rules and not `DESIGN.md`. Pages do not scroll horizontally from 360px upward. Remove `min-width: 720px` from the template.
8. UI icons use `lucide-react` as currently. Sport icons and court art (`courtArt`) are copied from `app.js` into React components.
9. Keep visible keyboard focus, `prefers-reduced-motion`, and existing `aria` labels.

## Screens

Existing routes remain unchanged. New routes are marked "(new)".

| Role | Route | Template screen | Real content | "Coming soon" |
|---|---|---|---|---|
| All roles | shell | `topbar` | Logo goes to the role's home route. Bell is `Notifications` (absent for staff). Account menu (`pop`): name, role, `GoogleAccountActions` (user), "Profile" (user), "Sign out". Guests see the "Sign in" link (`a` tag). The user's name is always visible on the top bar at all screen sizes, inside `.who .name` | — |
| Guest, user | shell | `topbar` tabs | "Home" `/`, "Join match" `/phong-cho`, "Courts" `/san`, "Teams" `/doi`, "Schedule" `/lich-cua-toi`. "Create match" button: user goes to `/lich-cua-toi`, guest goes to `/dang-nhap` (a match opens on a booking). Search box: Enter opens `/san?q=<text>`, and `/san` fills the venue name search box (F-010) from `q` | "Messages" button |
| Guest, user | `/` | `home` (3 columns) | Left column: name card to `/ho-so` (guests see "Sign in" link), links "My schedule", "Join match", "Find courts". Center: create match box, sport chips, open match list from `GET /api/matches` as ticket-stub cards. Clicking a card goes to `/phong-cho?tran=<id>`. Right column: "Upcoming courts" (user's upcoming bookings, max 2), "Venues" (first 3 venues from `GET /api/venues`, to `/san/<id>`). Handling `?google=` and `?google_error=` stays on `/` | "Create team match", "Team match" filter, "My teams", "Achievements", "Regular players" block |
| Guest, user | `/phong-cho` | `matchesPage` (list and detail) | `Lobby` with `mc compact` cards, `detail` pane (hero, `facts`, players, queue F-028, reputation score F-032, skill level F-029). `?tran=<id>` opens the detail of that match | "Team match" filter, "Match chat" block, "Share match" |
| Guest, user | `/san` (new) | `venuesPage` | Grid of venue cards from `GET /api/venues`: court art, sport icon, name, address, court count, lowest price. The venue name search (F-010) and "Available slots" (F-008) of `VenueBrowser` live here, with the full UC-2 sentence. Every screen showing available slots shows the full UC-2 sentence, once | — |
| Guest, user | `/san/:id` | `venuePage` | Venue header, date strip, `CourtPicker` (since 2026-12-22: duration and period chips, one card per court, start-time buttons with the price; `SlotGrid` stays on the owner schedule), right summary block with price, "Call owner", full UC-2 sentence, and submit request button | — |
| Guest, user | `/doi` (new) | `teamsPage` | Heading "Teams" | Whole page: "Coming soon" empty state. "Create new team" button |
| User | `/lich-cua-toi` | `schedulePage` | Two tabs "Upcoming" and "Joined matches" as `seg`. `MyBookings` (open match, cancel, rate) and `JoinedMatches` | — |
| User | `/ho-so` (new) | `profilePage` | User's own name and phone number, skill level if present in session | "Edit profile", metric tiles, "Recent matches" |
| Guest | `/dang-nhap` | centered `card` | `AuthPanel` and Google screens | — |
| Owner, staff | shell | `dash` | Sidebar: "Overview" (owner only), "Requests" (with count), "Court schedule", "Revenue" (owner only), "Venues and pricing" (owner only). Top bar has label "Owner portal" | — |
| Owner | `/chu-san/tong-quan` (new) | `ownerOverview` | Two calls: `GET /api/owner/bookings?status=PENDING` and `GET /api/owner/bookings?status=CONFIRMED` (without `status`, the API returns only `PENDING`). "Pending requests" tile counts the first call. "Today's bookings" tile counts bookings from the second call with `vnDateString(startAt) === vnDateString(now)`, 3 pending requests with earliest start time with links to `/chu-san/yeu-cau`. No money amounts on this screen | "7-day revenue" chart, "Peak hour occupancy" tile, "Today's schedule" |
| Owner, staff | `/chu-san/yeu-cau` | `ownerRequests` | `OwnerRequests` and `PhoneBookings` as `req` rows | — |
| Owner, staff | `/chu-san/lich` | `ownerCalendar` | `SchedulePage` (calendar, enter phone booking, recurring booking) | Do not add time-slot locking |
| Owner | `/chu-san/don-vi` | `ownerCourts` | `MyVenues` as `ov` and `tbl`, `StaffSection` | "Register new venue" |
| Owner | `/chu-san/doanh-thu` | `ownerRevenue` | `FinancialDashboard` as `tiles` | — |
| Admin | shell | `dash` | Sidebar: "Overview" `/admin`, "Accounts and venues" `/admin/tai-khoan` (new), "Violation reports" `/admin/bao-cao` (new), "Sports" `/admin/mon` (new). Top bar has label "Admin portal" | — |
| Admin | `/admin` | `adminOverview` | `AdminStats` ("Site-wide metrics") as `tiles` and `tbl` | — |
| Admin | `/admin/tai-khoan` | `adminUsers`, `adminVenues` | Owner section, account and venue locking of `AdminPanel` | — |
| Admin | `/admin/bao-cao`, `/admin/mon` | `adminReports`, `adminSports` | Page heading | Whole page: "Coming soon" empty state |

Home route after sign in: user `/`, owner `/chu-san/tong-quan` (row 66, finalized on 14/11/2026), staff `/chu-san/lich`, admin `/admin`.

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | A screen inside `ToastProvider` | Code calls `comingSoon()` | The `role="status"` region shows the exact text "Coming soon". After 3400 ms, the text disappears. Test: `apps/web/src/components/Toast.test.tsx` (new) |
| AC-2 | Guest opens `/` | Top bar renders | Has links "Home" (`/`), "Join match" (`/phong-cho`), "Courts" (`/san`), "Teams" (`/doi`), "Schedule" (`/lich-cua-toi`), and text "MONSPORT". Test: `apps/web/src/app/App.test.tsx` |
| AC-3 | User opens `/` | User clicks "Messages", then clicks "Create team match" | Each click shows "Coming soon". Route remains `/`. No new `fetch` call. Test: `apps/web/src/app/App.test.tsx` |
| AC-4 | `GET /api/matches` returns 2 open matches | Guest opens `/` | Page shows 2 match cards, each card is a link to `/phong-cho?tran=<id>`. Page has no slot grid. Test: `apps/web/src/app/HomePage.test.tsx` (new) |
| AC-5 | Guest on `/`, then user on `/` | Each clicks "Create match" | Guest goes to `/dang-nhap`. User goes to `/lich-cua-toi`. Test: `apps/web/src/app/HomePage.test.tsx` |
| AC-6 | `GET /api/matches` returns match A and B | User opens `/phong-cho?tran=<id of B>` | Detail pane shows match B. Test: `apps/web/src/features/matches/Lobby.test.tsx` |
| AC-7 | `GET /api/venues` returns 2 venues | Guest opens `/san` | Page shows 2 venue cards, each card is a link to `/san/<id>`. Clicking a card opens that venue's `CourtPicker` and the full UC-2 sentence. Test: `apps/web/src/app/VenuesPage.test.tsx` (new) |
| AC-8 | User opens `/doi` | Page renders | Has heading "Teams" and text "Coming soon". Clicking "Create new team" shows "Coming soon" toast. Test: `apps/web/src/app/App.test.tsx` |
| AC-9 | Owner has 2 `PENDING` bookings and 1 `CONFIRMED` booking today. `now` is fixed | Owner opens `/chu-san/tong-quan` | Web calls exactly two routes `?status=PENDING` and `?status=CONFIRMED`. "Pending requests" tile shows 2. "Today's bookings" tile shows 1. Page shows no money amounts. Test: `apps/web/src/app/OwnerOverview.test.tsx` (new) |
| AC-10 | Staff is signed in | Staff opens `/chu-san/tong-quan` | Web redirects to `/chu-san/lich`. Sidebar does not have "Overview". Test: `apps/web/src/app/App.test.tsx` |
| AC-11 | Admin is signed in | Admin opens `/admin`, then clicks "Accounts and venues", "Violation reports", "Sports" | `/admin` shows "Site-wide metrics". `/admin/tai-khoan` shows heading "Owners". The other two pages show "Coming soon". Test: `apps/web/src/app/App.test.tsx` |
| AC-12 | User "Lan" is signed in | User opens `/ho-so` and clicks "Edit profile" | Page shows name "Lan". "Coming soon" toast appears. Test: `apps/web/src/app/App.test.tsx` |
| AC-13 | Owner | Owner signs in, or opens `/`, or opens `/admin` | Web redirects to `/chu-san/tong-quan` and shows heading "Overview". Top bar logo links to `/chu-san/tong-quan`. Test: `apps/web/src/app/App.test.tsx` |

Verify with skill `verify-flow` at 390px, 768px, 1024px, and 1440px: no screen is wider than the viewport (`document.documentElement.scrollWidth <= innerWidth`). Screens: `/`, `/phong-cho`, `/san`, `/san/:id`, `/doi`, `/lich-cua-toi`, `/ho-so`, `/dang-nhap`, `/chu-san/tong-quan`, `/chu-san/yeu-cau`, `/chu-san/lich`, `/chu-san/doanh-thu`, `/chu-san/don-vi`, `/admin`, `/admin/tai-khoan`, `/admin/bao-cao`, `/admin/mon`.

## Contract

Unchanged. `packages/shared` and `apps/api` remain unchanged.

## Data

Unchanged.

## Build order

The user wants one pull request for one big change (13/11/2026, PR #244). This brief has one step, with three commits in order: foundation and shell, guest and user screens, owner and admin screens.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | New web interface | `apps/web/`, `.agents/skills/verify-flow/`, `docs/en/design/2026/11/2026-11-14-web-ui-v3/`, `docs/en/design/2026/11/2026-11-14-web-responsive.md`, `docs/en/adr/2026/11/2026-11-14-0009-giao-dien-web-theo-mau-ra-san.md`, `docs/en/briefs/2026/11/2026-11-14-F-033-giao-dien-web-moi.md`, `DESIGN.md`, `scripts/design-tokens.mjs`, `PROGRESS.md`, `COMPLETED.md`, `HUMAN_DECISIONS.md`, `@map.md` | AC-1 to AC-12, all existing tests of `apps/web`, and `verify-flow` passes in the `image` check |

## Edit boundaries

- May edit: the paths in "Build order".
- Leave unchanged without approval: `apps/api/`, `packages/`, `apps/mobile/`, `docs/en/requirements/`, the files of `docs/en/design/2026/11/2026-11-14-web-ui-v3/` (the pull request adds them and never edits them).

## Retained classes

The `verify-flow` flows and tests read the following classes. The coder keeps them on elements with the same meaning, or changes the selector and adds a row to "Tests and flows with changed selectors".

- Test: `.slot-grid`, `.slot-grid-scroll`, `.slot-grid-h`, `.status`, `.filter-chips-row`, `.lobby-split`, `.lobby-list-pane`, `.lobby-detail-pane`, `.icon-button`, `.count-badge`, `active` on the selected button.
- Flow: `.who .name`, `.venue-card`, `.slot-cell[data-court-id]`, `.slot-windows`, `.slot-grid-court-label`, `.date-chips`, `.total strong`, `.ticket`, `.ticket.result[data-status]`, `.stub strong`, `section.panel`, `.match-detail`, `.queue-section`, `.players-section`, `li.match-ticket`, `.lobby-page`.
- `lib.mjs` masks personal data in `verify-flow` screenshots (line with `.customer, .who, .hero h1, .call`). Add to the mask list every new element showing a person's name, phone number, or message.
- Added personal data masking: `data-field="phone"` on `span.phone` in admin owner table (`AdminPanel.tsx`), `data-field="customer"` on `"Owner: ..."` (`VenueAdmin.tsx`), `.composer-in` (`HomePage.tsx`), host in `dl.facts` (`Lobby.tsx`), `"Host: ..."` (`MatchCard.tsx`), `.cell-text` (`SlotGrid.tsx`), `.rating-player-name` (`RatingPanel.tsx`), lock message (`AccountLock.tsx`), `GoogleComplete.tsx`, and `.cell-text`, `.rating-player-name`, `input[inputmode="tel"]` in `lib.mjs`.

## Tests and flows with changed selectors

The new shell changes text, roles, and routes of several elements. The coder adds one row for each changed selector, in the same pull request. Each test still checks the same feature. No test is deleted, skipped, or weakened.

| Test or flow | Old selector | New selector | Reason |
|---|---|---|---|
| `apps/web/src/app/App.test.tsx` (booking screen at `/`) | screen shown at `/` | open `/san` or `/san/<id>` first | `/` is the home page. Booking lives at `/san` |
| `apps/web/src/app/App.test.tsx` (admin) | `findByRole('heading', { name: 'Chủ sân' })` after sign in | `'Site-wide metrics'`, or open `/admin/tai-khoan` first | `/admin` is "Overview" |
| `apps/web/src/features/admin/AdminPanel.test.tsx` | tab buttons "Accounts and venues", "Metrics" | sidebar links, or `view` prop | Tabs became navigation items with routes |
| `.agents/skills/verify-flow/scripts/player-request.mjs` | start at `/`, click `.venue-card` | start at `/san` | Booking lives at `/san` |
| `.agents/skills/verify-flow/scripts/player-request.mjs` | link "My schedule" | link "Schedule" | Top bar tab renamed |
| `apps/web/src/app/App.test.tsx` (AC-16, AC-13, top bar) | links "Lobby", "Book court", "My schedule" | links "Join match", "Courts", "Schedule" | Top bar tabs renamed. The screen heading "Lobby" stays the same |
| `apps/web/src/app/App.test.tsx` (AC-20, AC-22) | find button `"Sign out"` directly | open account menu (`/An/`) before finding button `"Sign out"` | Button `"Sign out"` is inside the account popup on the top bar |
| `apps/web/src/app/App.test.tsx` (AC-25, AC-14) | heading "Book court" at `/` | heading "Book court" at `/san/<id>` | Booking lives at `/san/<id>` |
| `apps/web/src/pwa.test.ts` | `<meta name="theme-color" content="#082f26">` | `<meta name="theme-color" content="#101915">` | Top bar background color changed to `--ink` (`#101915`) |
| `apps/web/src/app/BookPage.test.tsx` | open `/` directly then find both "Available slots" and select time slot | open `/san` for court search test, open `/san/<id>` for booking test | Venue list is at `/san`, detailed booking screen is at `/san/<id>` |
| `apps/web/src/app/App.test.tsx` (AC-25, AC-14, AC-7) | open `/` then find "Available slots" and "Book court" on the same page | AC-25 checks "Open matches" at `/` then goes to `/san/<id>` to check "Book court"; AC-14 and AC-7 open `/san` then click through to `/san/<id>` | Split `/san` ("Available slots" + find court) and `/san/<id>` ("Book court") |
| `apps/web/src/app/App.test.tsx` (F-004 review) | `findByRole('heading', { name: 'Đặt sân' })` at `/?google_error=taken` | `findByRole('heading', { name: 'Trận đang mở' })` at `/?google_error=taken` | Page `/` is the home page (`HomePage`) |
| `apps/web/src/app/App.test.tsx` (AC-20, AC-22) | `findByRole('button', { name: /An/ })` on the whole page | `within(screen.getByRole('banner')).findByRole('button', { name: /An/ })` | Home page adds composer button "What sport today, An?" |
| `apps/web/src/features/matches/Lobby.test.tsx` (AC-11) | `screen.getByText('An')` on the whole page | `within(playersSection).getByText('An')` inside `.players-section` | Match detail shows host name in the general info section (`facts`) and in the players list |
| `apps/web/src/features/venues/MyVenues.test.tsx` (AC-13, AC-14, AC-15) | `.closest('li')` on court name | `.closest('tr')` | Owner's court table changed from `<ul>` list to `.tbl.courts-tbl` table per `ownerCourts` template |
| `apps/web/src/features/admin/AdminStats.test.tsx` (AC-28) | `.metric-label` / `.metric-card` | `.k` / `.tile` | Site-wide metric cards changed to `.tiles` / `.tile` / `.k` per `adminOverview` template |
| `.agents/skills/verify-flow/scripts/lobby-approval.mjs` | `[390, 1024, 1440]` | `[390, 768, 1024, 1440]` | Added horizontal overflow check at 768px width per `docs/en/design/2026/11/2026-11-14-web-responsive.md` |
| `.agents/skills/verify-flow/scripts/web-responsive.mjs` (new) | Not yet present | Checks 17 web routes at 390, 768, 1024, and 1440px | Ensures no route scrolls horizontally per F-033 criterion |
| `.agents/skills/verify-flow/scripts/lib.mjs` | `.who .name` | `.top .me-btn .name` | Name is inside the account button on the top bar |
| `apps/web/src/app/App.test.tsx` ("shows the owner requests to an owner", AC-14, AC-13, AC-10, AC-11 for owner) | owner opens `/` then waits for heading "Booking requests" | waits for heading "Overview". First test becomes `AC-13` and also checks route | Owner's home route is `/chu-san/tong-quan` (row 66, finalized) |

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| An old screen loses functionality when changing the shell | `apps/web/src/app/`, `apps/web/src/features/` | Number of existing `AC-n` tests of `apps/web` does not decrease. Reviewer compares test names before and after, and reads the selector table |
| Personal data leak (BR-20) on match cards, home page, profile, or `verify-flow` screenshots | Home page, `/phong-cho`, `/ho-so`, `lib.mjs` | Match cards show only what `GET /api/matches` already returns for that role. `/ho-so` shows only the user's own data. Review round also runs skill `rule-review` |
| Staff sees owner screens (BR-55) | `router.tsx`, owner shell | AC-10 and existing `AC-12` tests of F-031 |
| Mock data from the template leaks into the product | All screens | Reviewer searches for names and numbers from `data.js` in `apps/web/src` |
| Horizontal overflow at 390px | All screens | `verify-flow` at 4 screen sizes |

No changes to money, locks, or schema.

## Assumptions

1. The product name remains MONSPORT, not "Ra Sân" (`HUMAN_DECISIONS.md`, row 63, finalized).
2. Web uses the terms from the intake instead of "kèo" and "cụm sân" (row 64, finalized).
3. Web scales according to its own rules in `docs/en/design/2026/11/2026-11-14-web-responsive.md`. The user delegated this decision to the agent (row 65, finalized).
4. "Create match" takes the user to `/lich-cua-toi`, because a match opens on a booking (intake, "Terms"). The template's create-match box is not built.
5. Changed on 14/11/2026: the user finalized the owner's home route as `/chu-san/tong-quan` (row 66). The previous assumption was `/chu-san/yeu-cau`.
6. Owner's "Overview" does not show money, so it adds no rule about revenue. Revenue remains only at `/chu-san/doanh-thu`.
7. The template's "Approve courts" does not exist in MONSPORT: admin creates venues and courts. The admin screen keeps its existing functionality under the name "Accounts and venues".
8. One step is larger than 400 lines, because most of it is CSS and JSX of existing screens. Splitting it smaller breaks screens mid-way.

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Order of building "Coming soon" features | User | none |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the pull request.
- The reviews in "Risks and reviews" are complete.
- `verify-flow` passes at 390px, 768px, 1024px and 1440px.
