---
style: ste80
lang: en
---

# F-037: Personal Access Token (PAT) for MCP

Status: draft
Source: `docs/en/requirements/2026/11/2026-11-10-intake-monsport-v2.md` (section W7, UC-20, BR-32, BR-58, BR-59). ADR 0008. `docs/en/design/2026/11/2026-11-03-ke-hoach-mcp.md` (step 3, section "Two ways to connect"). Brief F-036 (tool layer). User on 17/11/2026: "Do step 3 PAT".

## Goal

The user creates a personal access token on the "Profile" page and pastes it into an AI client. Then the AI calls the 9 MCP tools of F-036 via `POST /api/mcp` using that user's account. Verify with an API test: a `tools/call` request with the header `Authorization: Bearer <mã>` creates a "Pending" booking for the right user.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| OAuth 2.1, OAuth metadata, "Authorize" screen, Claude web connector | Step 4 of the plan. Needs a separate brief and `rule-review` | Step 4 brief |
| stdio command (local bridge) | Developer clients (Claude Code) connect directly to HTTP with the `Authorization` header. A stdio package adds code to maintain without adding capability. `HUMAN_DECISIONS.md`, row 70 | When a client needs it |
| Access tokens on the mobile app | The app does not have a "Profile" page for this yet. Brief F-033 only changes web | When you need it |
| Tools for venue owners, staff, admin | `HUMAN_DECISIONS.md`, row 27. Default: no | When you need it |
| MCP sessions (`MCP-Session-Id`), SSE, `GET /api/mcp` | Stateless mode fits Cloud Run (brief F-036, section "Research") | Not planned |
| Rename or extend a token | Revoking and creating a new token is enough | Not planned |
| Deploy and test on live with a real account | Step 5. Run by the user | Step 5 |

## Research

Checked on 17/11/2026. The spec and SDK points from brief F-036 still hold.

| Point | Result | Source |
|---|---|---|
| Connect Claude Code via HTTP and header | `claude mcp add --transport http <tên> <url> --header "Authorization: Bearer <mã>"` | https://code.claude.com/docs/en/mcp |
| Stateless HTTP transport | `NodeStreamableHTTPServerTransport({ sessionIdGenerator: undefined, enableJsonResponse: true })` from `@modelcontextprotocol/node` 2.1.2. One server and one transport per request | Brief F-036, section "Research", and the package README |
| `Origin` check | The spec requires the server to check `Origin` to block DNS rebinding. Non-browser MCP clients do not send `Origin`. The MONSPORT web app does not call `/api/mcp` | https://modelcontextprotocol.io/specification/2025-11-25/basic/transports |
| Response when authentication is missing | 401 with header `WWW-Authenticate: Bearer` | RFC 6750, section 3 |
| Token hashing | A token has 256 random bits, so a single SHA-256 is enough. No argon2 needed: nobody can dictionary-guess the token | RFC 6750, section 5.2 (sufficiently random tokens), and how GitHub stores PATs |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

API tests use a real database, a fake clock (`Clock`), and `supertest`, like the existing e2e tests. "Secret" is the secret string returned on creation. Default fake time: 2026-12-01T03:00:00Z.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | `packages/shared/src/access-token.ts` | Test parses the schemas | `CreateAccessTokenRequest` accepts `{ name: "Claude Code", scope: "BOOK", expiresInDays: 30 }`. It rejects `expiresInDays` 365, `name` empty after trimming whitespace, `name` of 51 characters, `scope` "ADMIN", and extra key `userId`. `AccessTokenView` has the exact keys `id`, `name`, `scope`, `prefix`, `createdAt`, `expiresAt`, `lastUsedAt`. `ACCESS_TOKEN_PREFIX` is "mst_" |
| AC-2 | User A (role USER) is logged in | `POST /api/me/access-tokens` with `{ name: "Claude Code", scope: "BOOK", expiresInDays: 30 }` | 201. `secret` matches `^mst_[A-Za-z0-9_-]{43}$`. `token.createdAt` is 2026-12-01T03:00:00.000Z and `token.expiresAt` is 2026-12-31T03:00:00.000Z. `token.prefix` equals the first 12 characters of `secret`. The `AccessToken` row has `tokenHash` equal to the SHA-256 (hex) of `secret`. No column contains `secret`. `GET /api/me/access-tokens` returns that token without `secret` or `tokenHash` |
| AC-3 | A has 5 active tokens, 1 revoked token, 1 expired token, and 1 token created before the admin unlocked A | A creates a 6th token | 409 "You already have 5 tokens. Revoke one first". No new row. `GET` returns the exact 5 active tokens. With 4 active tokens, two concurrent `POST` calls return exactly one 201 and one 409, and A has exactly 5 active tokens. Venue owners, staff, and admin calling `POST /api/me/access-tokens` receive 403 "You do not have permission to do this". Without a cookie, returns 401 |
| AC-4 | A has token M1. B has token M2 | A calls `DELETE /api/me/access-tokens/<id của M1>`, then `DELETE` with the id of M2 | First call: 204, M1 has `revokedAt`, `GET` no longer returns M1, and `POST /api/mcp` with M1 returns 401. Second call: 404 "Token not found". M2 still works |
| AC-5 | A has an active BOOK token. Court as in AC-6 of F-036 | `POST /api/mcp` with `Authorization: Bearer <mã>`: `initialize`, `tools/list`, then `tools/call` `request_booking` for 2026-12-10 18:00 to 19:30 | `tools/list` returns 9 tools. `request_booking` creates a `PENDING` booking for A, source `APP`. `lastUsedAt` of the token equals the fake time. Server logs in the test do not contain "mst_" |
| AC-6 | As AC-5 | Send `POST /api/mcp` six times: (1) no header. (2) "Bearer mst_sai". (3) A's token after `expiresAt`. (4) Token of a locked user. (5) Token of a deleted user. (6) Valid session cookie of A only | Each time: 401, header `WWW-Authenticate: Bearer`, body `{ "message": "Invalid access token" }`. No tool service is called |
| AC-7 | A creates a token at 03:00 | Admin locks A then unlocks A at 04:00 (BR-32). A creates a new token at 05:00 | The old token returns 401. The new token works |
| AC-8 | A has a READ token | `tools/list`, then `tools/call` `request_booking` | `tools/list` returns the exact 4 read tools. `request_booking` returns a "tool not found" error as in AC-3 of F-036. `BookingsService.request` is not called |
| AC-9 | Two `INestApplication` instances running on the same database. A has a BOOK token | A calls 6 write tools via app 1 then 5 write tools via app 2 within the same minute | The 11th write call returns "Too many commands. Try again later" and the service is not called (BR-58). After advancing the fake clock by 61 seconds, A can call again. The 61st call (read) in one minute is also rejected. Table `AuthThrottle` has no key containing A's id in readable form |
| AC-10 | A has a BOOK token | `POST /api/mcp` has header `Origin: https://la.example` | 403. No service is called |
| AC-11 | A has a BOOK token | `GET /api/mcp`, `DELETE /api/mcp` | 405, header `Allow: POST` |
| AC-12 | A uses the token at 03:00:00 | A uses the token again at 03:00:30 and at 03:01:05 | `lastUsedAt` is 03:00:00 after the second call and 03:01:05 after the third call: the token writes at most once every 60 seconds |
| AC-13 | A's "Profile" page (`/ho-so`), mock API returns 1 token "Claude Code" (BOOK, expires 31/12/2026, unused) | A opens the page | The "AI Connections" section lists the token: name, "Book courts", "mst_abcd1234…", "Expires 31/12/2026", "Unused". The "Revoke" button asks for confirmation, then calls `DELETE` and removes the row. The existing "Coming soon" card remains unchanged |
| AC-14 | As AC-13 | A enters "Computer", selects "Read only" and "90 days", then clicks "Create token" | The page sends `{ name: "Computer", scope: "READ", expiresInDays: 90 }`. The page shows the token once, the text "The token is shown only once. Save it now", a "Copy" button, and the command `claude mcp add --transport http monsport <origin>/api/mcp --header "Authorization: Bearer <mã>"`. After clicking "Done" or reloading the page, the token is no longer shown. If the API returns 409, the page shows the exact API message |

## Contract

`packages/shared/src/access-token.ts`, exported via `packages/shared/src/index.ts`:

```ts
export const ACCESS_TOKEN_PREFIX = 'mst_';
export const MAX_ACTIVE_ACCESS_TOKENS = 5;
export const AccessTokenScope = z.enum(['READ', 'BOOK']);   // READ: 4 công cụ đọc. BOOK: cả 9 công cụ
export const CreateAccessTokenRequest = z.object({
  name: z.string().trim().min(1).max(50),
  scope: AccessTokenScope,
  expiresInDays: z.union([z.literal(30), z.literal(90)]),
}).strict();
export const AccessTokenView = z.object({
  id: z.uuid(), name: z.string(), scope: AccessTokenScope, prefix: z.string(),
  createdAt: z.iso.datetime(), expiresAt: z.iso.datetime(), lastUsedAt: z.iso.datetime().nullable(),
});
export const CreateAccessTokenResponse = z.object({ token: AccessTokenView, secret: z.string() });
export const AccessTokenList = z.object({ tokens: z.array(AccessTokenView) });
```

One rule for "active", used for listing, for counting 5 tokens, and for `authenticate`. A token is active when all three conditions hold:

- `revokedAt` is null.
- `expiresAt` is after `clock.now()`.
- `User.sessionsValidFrom` is null, or `createdAt` is not before `User.sessionsValidFrom` (BR-32).

`packages/shared/src/mcp.ts`: add `MCP_READ_TOOLS` (the remaining 4 names besides `MCP_WRITE_TOOLS`).

API routes, all routes under the `/api` prefix:

| Method | Path | Who | Returns |
|---|---|---|---|
| GET | `/me/access-tokens` | USER, session cookie | 200 `AccessTokenList`: active tokens, newest first |
| POST | `/me/access-tokens` | USER, session cookie | 201 `CreateAccessTokenResponse`. 409 when 5 active tokens already exist |
| DELETE | `/me/access-tokens/:id` | USER, session cookie | 204. 404 "Token not found" when the token does not belong to the caller, does not exist, or is already revoked |
| POST | `/mcp` | Header `Authorization: Bearer <mã>`. Cookies are ignored | MCP JSON-RPC body. 401, 403 (`Origin`), or the transport result |
| GET, DELETE | `/mcp` | Any | 405, `Allow: POST` |

`apps/api/src/modules/access-tokens/` (new):

```ts
@Injectable()
export class AccessTokensService {
  list(userId: string): Promise<AccessTokenView[]>;
  create(userId: string, input: CreateAccessTokenRequest): Promise<CreateAccessTokenResponse>;
  revoke(userId: string, id: string): Promise<void>;
  // Trả McpContext khi mã hợp lệ, null khi không. Không bao giờ ném lỗi chứa mã.
  authenticate(secret: string): Promise<McpContext | null>;
}
```

- `create` generates `randomBytes(32)`, the token is `mst_` + base64url. It takes `now = clock.now()` once. It writes `createdAt: now` and `expiresAt` equal to `now` plus the number of days. Do not use the database `now()`.
- `create` counts active tokens and inserts the new row in one transaction, after `SELECT ... FOR NO KEY UPDATE` on the caller's `User` row. Two concurrent calls cannot create a 6th token.
- The 201 response has header `Cache-Control: no-store`.
- `authenticate` looks up by `tokenHash` and compares against `clock.now()`. It returns null when the token is no longer active, or when the user is locked or deleted. It updates `lastUsedAt` when the old value is null or older than 60 seconds.
- `McpContext` adds `scope: AccessTokenScope`. `McpService.createServer` only registers read tools when `scope` is READ.
- `McpController` (`apps/api/src/modules/mcp/mcp.controller.ts`) only has `POST /mcp`. It rejects any request with an `Origin` header with 403 before reading the token. It creates one server and one stateless transport per request, then closes both when the response ends.
- Nest's JSON parser has already read the request body. The controller passes `req.body` into `transport.handleRequest(req, res, req.body)`.
- The client sends `Accept: application/json, text/event-stream`, otherwise the SDK returns 406. The `supertest` tests for AC-5 through AC-12 set this header.
- BR-58 moves to `ThrottleService`: two new counters `mcp-call` (60 in 60 seconds) and `mcp-write` (10 in 60 seconds), keyed by `userId`. Every call increments `mcp-call`. A write call also increments `mcp-write`. Rejected calls are still counted. Delete `apps/api/src/modules/mcp/rate-limiter.ts`.
- Do not log the `Authorization` header or the token, even on error. Other errors return "Something went wrong. Try again later", as in F-036.

`packages/client/src/access-tokens.ts` (new): `listAccessTokens`, `createAccessToken`, `revokeAccessToken`, following the pattern of the other files in `packages/client/src/`.

## Data

New table `AccessToken`. Name follows `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md` (step 2 adds this entry):

```prisma
enum AccessTokenScope {
  READ
  BOOK
}

/// Brief F-037: a personal access token for MCP. Only the SHA-256 hash is stored.
model AccessToken {
  id         String           @id @default(uuid(7)) @db.Uuid
  userId     String           @db.Uuid
  name       String           @db.VarChar(50)
  scope      AccessTokenScope
  /// The first 12 characters of the token, for display ("mst_" and 8 more).
  prefix     String           @db.VarChar(12)
  /// SHA-256 of the whole token, lowercase hex.
  tokenHash  String           @unique @db.Char(64)
  expiresAt  DateTime         @db.Timestamptz(3)
  lastUsedAt DateTime?        @db.Timestamptz(3)
  revokedAt  DateTime?        @db.Timestamptz(3)
  createdAt  DateTime         @default(now()) @db.Timestamptz(3)
  user       User             @relation(fields: [userId], references: [id])

  @@index([userId])
}
```

`User` adds `accessTokens AccessToken[]`. One new migration, adding only the table and enum. Do not modify existing tables.

BR-59 (add to `docs/en/requirements/2026/10/2026-10-16-business-rules.md` in this brief's PR): a user has at most 5 active access tokens. A token expires in 30 or 90 days, is shown only once, and is stored only as a hash. The user can revoke each token individually. Tokens created before `User.sessionsValidFrom` are no longer active (BR-32).

## Lock order

`create`: `User` (FOR NO KEY UPDATE, caller's row) then insert `AccessToken`. This lock does not block the foreign key of a new booking. No other path locks `User` then locks `Venue` or `Court`. Admin lock or unlock only updates `User`, so there is no lock cycle. Tools still lock as in F-036: `Venue` (FOR SHARE) then `Court` (FOR UPDATE). `authenticate` runs before the tool. The UPDATE `lastUsedAt` statement holds the `AccessToken` row lock briefly, outside the tool transaction.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract | `packages/shared/src/access-token.ts`, `packages/shared/src/access-token.test.ts`, `packages/shared/src/mcp.ts`, `packages/shared/src/mcp.test.ts`, `packages/shared/src/index.ts`, `packages/client/src/access-tokens.ts`, `packages/client/src/index.ts`, `PROGRESS.md`, `@map.md` | AC-1 |
| 2 | Table and token management routes | `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/<mới>/`, `apps/api/src/modules/access-tokens/`, `apps/api/src/app.module.ts`, `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `PROGRESS.md`, `@map.md` | AC-2, AC-3, AC-4 (management part), AC-7 (`authenticate` part, service test) |
| 3 | `/api/mcp` route | `apps/api/src/modules/mcp/`, `apps/api/src/modules/access-tokens/`, `apps/api/src/modules/auth/throttle.service.ts`, `apps/api/src/modules/auth/auth.module.ts`, `apps/api/package.json`, `pnpm-lock.yaml`, `.dependency-cruiser.cjs`, `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `docs/en/requirements/2026/10/2026-10-16-business-rules.md`, `PROGRESS.md`, `@map.md` | AC-4 (401 part), AC-5 to AC-12 |
| 4 | "AI Connections" section and guide | `apps/web/src/features/access-tokens/`, `apps/web/src/app/pages.tsx`, `docs/en/huong-dan/2026/11/2026-11-17-noi-ai-voi-monsport.md`, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-13, AC-14 |

Notes:

- Step 2: the `authenticate` test calls the service directly, because `/api/mcp` is in step 3.
- Step 3: AC-14 of F-036 (`mcp.e2e.test.ts`) says `McpModule` has no routes. Update that test: `POST /api/mcp` without a token returns 401, and unprefixed `/mcp` still returns 404. Note this change in the PR description.
- Step 3: add `@modelcontextprotocol/node` exact `2.1.2` to `dependencies` of `apps/api`. Do not use `^`. The Reviewer checks that `pnpm-lock.yaml` only adds this package and its dependencies.
- `pnpm-lock.yaml` must have only one version of `@modelcontextprotocol/server` (2.4.0). If the `node` package pulls in another version, do not add the `node` package. Use `createMcpHandler` from `@modelcontextprotocol/server` 2.4.0 (brief F-036, section "Research").
- Step 3: note in `data-dictionary.md` that the `AuthThrottle` key also stores the hash of `userId` (counters `mcp-call`, `mcp-write`). Update the sentence "Step 2 counts in memory" in `business-rules.md`.
- Step 3: `pnpm check` must allow `mcp` to import `access-tokens` and `auth`. If the import rules block it, add the rule in the same PR and state it clearly in the PR description.
- Step 4: use existing classes and components of the "Profile" page (templates `docs/en/design/2026/11/2026-11-14-web-ui-v3/`, `docs/en/design/2026/11/2026-11-14-web-responsive.md`). Check at 390px and 1280px using skill `verify-flow` before opening the PR.
- Step 4: the Vietnamese guide describes how to create a token, the `claude mcp add` command, and how to revoke a token.
- The guide includes the sentence: "Anyone with this token can book courts using your account. Do not share the token with others".

## Edit boundaries

- May edit: the paths in "Build order", in their corresponding step.
- Leave unchanged without approval: existing migrations, existing tables in `schema.prisma` (except the `accessTokens` relation on `User`), `apps/api/src/modules/bookings/`, `apps/api/src/modules/matches/`, `apps/api/src/modules/venues/`, `apps/api/src/modules/auth/` except `throttle.service.ts` and `auth.module.ts`, `apps/api/src/modules/finance/`, `apps/mobile/`, `DESIGN.md`, `REVIEW.md`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Token leak: storage, logging, returning | Step 2, 3 | Store SHA-256 only. `secret` is only in the 201 response. AC-2, AC-5 (logs). Review with the strongest model and `rule-review` |
| Schema: new table | Step 2 | Additive-only migration. Reviewer checks the migration SQL. Strongest model and `rule-review` |
| Concurrency: two calls creating a 6th token | Step 2 | Lock the `User` row in `create`. One test sends 2 concurrent `POST` calls when 4 tokens already exist: exactly 5 active tokens (part of AC-3) |
| CSRF and DNS rebinding on `/api/mcp` | Step 3 | Cookies are ignored. Requests with `Origin` are rejected. AC-6, AC-10 |
| Old tokens still working after lock or unlock | Step 3 | `authenticate` checks `lockedAt`, `deletedAt`, `sessionsValidFrom`. AC-6, AC-7 |
| Too many commands across multiple instances | Step 3 | BR-58 in `AuthThrottle`. AC-9 |
| Personal data in tool results | Step 3 | Do not change F-036 tools. F-036 ACs still pass |
| New dependency | Step 3 | Pin exact version |

## Assumptions

| Assumption | Why |
|---|---|
| No stdio command. Clients connect directly to `/api/mcp` over HTTP with a header | Claude Code supports this. Less code. `HUMAN_DECISIONS.md`, row 70 |
| Open `POST /api/mcp` in this step, for access tokens only | The plan puts HTTP `/mcp` in step 4, but personal tokens need an endpoint to use. OAuth in step 4 reuses this endpoint |
| Maximum 5 active tokens. Expiry 30 or 90 days | Enough for a few machines and clients. Long-lived tokens are easy to forget. `HUMAN_DECISIONS.md`, row 69 |
| Two scopes: READ (4 read tools) and BOOK (9 tools) | The plan mentions `read` and `book`. BOOK includes open, join, and leave match, because they share the "write" category of BR-58 |
| All requests with `Origin` are rejected | MCP clients do not send `Origin`. The MONSPORT web app does not call `/api/mcp`. This blocks all websites without needing an origin allowlist |
| SHA-256, not argon2 | A token has 256 random bits. Argon2 only slows down every command |
| `lastUsedAt` is written at most once every 60 seconds | Reduces one write per command |
| Only role USER can create tokens | Only USER has tools (row 27) |
| Deleted user: `authenticate` returns null, token rows remain | No data deletion. Admin deletes manually on request (row 6) |

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Limit of 5 tokens, 30 or 90 day expiry. Default: as stated (row 69) | You | none |
| Drop stdio command, connect via HTTP and header. Default: drop (row 70) | You | none |
| BR-58 limits: 60 commands and 10 write commands per minute | You | none |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete, with `rule-review` on steps 2 and 3.
- `docs/en/huong-dan/2026/11/2026-11-17-noi-ai-voi-monsport.md` exists.
- `PROGRESS.md` names the owner step: create a token on live and connect Claude Code with a real account.
