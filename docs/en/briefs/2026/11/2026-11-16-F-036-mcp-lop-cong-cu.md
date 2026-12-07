---
style: ste80
lang: en
---

# F-036: MCP tool layer for user role

Status: draft
Source: `docs/en/requirements/2026/11/2026-11-10-intake-monsport-v2.md` (section W7, UC-20, BR-58). ADR 0008. `docs/en/design/2026/11/2026-11-03-ke-hoach-mcp.md` (step 2). User on 16/11/2026: "Start porting the mobile app for W1, do the cleanup, if possible do MCP, run verify-flow." (`HUMAN_DECISIONS.md`, row 26).

## Goal

An `mcp` module in the API exposes 9 tools for the user role. Each tool calls an existing service and does not duplicate rules. A booking request through a tool runs just like `POST /api/bookings`. This step has no external authentication, no HTTP route, and no schema change, so nobody can call a tool from outside yet. Verify with API tests through an in-process MCP client.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| HTTP route `/mcp`, OAuth, OAuth metadata | Step 4 of the plan. Needs a separate brief and `rule-review` | Step 4 brief |
| PAT, token table, stdio command | Step 3. Changes schema, needs the strongest reviewer | Step 3 brief |
| Tools for venue owner, staff, admin | `HUMAN_DECISIONS.md`, row 27. Default: no | When you need them |
| `lat`, `lng`, `radiusKm` of `search_venues` | Needs coordinates on `Venue` (step 1b, schema change) | GPS brief |
| Approve or reject join requests, rate, view waitlist | The plan lists only 9 tools. The waitlist has phone numbers (BR-20) | When you need them |
| Shared rate limit across instances | This step counts in memory. Step 3 moves to `AuthThrottle` before opening the HTTP route | Step 3 brief |
| Deploy and test connection with Claude's connector | Step 5. User runs it, because it needs their account | Step 5 |
| "Me" screen for AI connections | Needs PAT or OAuth | Step 3 and 4 briefs |

## Research

Checked on 16/11/2026. The plan requires checking the specification and SDK before the first brief.

| Item | Result | Source |
|---|---|---|
| Current specification | Version `2026-07-28`. Previous version is `2025-11-25`. Requires statelessness, each request carries its own capabilities | https://modelcontextprotocol.io/specification/latest |
| SDK package | `@modelcontextprotocol/server` **2.4.0**, released 23/10/2026 (24 days before check date). The v2 line is the current stable release. The v1.x line (`@modelcontextprotocol/sdk` 1.32.2) is bug-fix only, and does not support the `2026-07-28` specification | https://github.com/modelcontextprotocol/typescript-sdk (README of the `v1.x` branch), https://www.npmjs.com/package/@modelcontextprotocol/server |
| Pinned version | Pin exact `2.4.0`, do not use `^`. Tests also use `@modelcontextprotocol/client` **2.4.0** (devDependency, for `Client` and `InMemoryTransport`). Step 4 will add `@modelcontextprotocol/node` 2.1.2 (23/10/2026) if needed | npm registry, release dates of each package |
| Tool registration | `server.registerTool(name, { title, description, inputSchema, outputSchema, annotations }, handler)`. `inputSchema` and `outputSchema` are Zod `z.object(...)` (v1 used a plain shape). One schema produces JSON Schema, validates arguments, and types the handler. Invalid arguments return `isError: true` and the handler does not run. The handler returns `content` (one `text` block) and `structuredContent`. The SDK validates `structuredContent` against `outputSchema` before sending | https://github.com/modelcontextprotocol/typescript-sdk/blob/v2.4.0/docs/servers/tools.md |
| Annotations | `annotations: { readOnlyHint, destructiveHint, idempotentHint }`. They are only hints for the client, and do not change execution. The specification treats annotations as untrusted data, so the server does not rely on them for protection | same page above, and https://modelcontextprotocol.io/specification/latest |
| Zod | `@modelcontextprotocol/server` 2.4.0 depends on `zod ^4.2.0`, and reads schemas through Standard Schema. The repo uses `zod` 4.6.7, so two different Zod versions still work. AC-2 checks that `inputSchema` is actually present | https://github.com/modelcontextprotocol/typescript-sdk/blob/v2.4.0/docs/advanced/schema-libraries.md |
| Streamable HTTP | One `/mcp` route accepts POST (required) and GET (may return 405). The server must check `Origin` and should have authentication. Sessions (`MCP-Session-Id`) are optional. Stateless mode: `NodeStreamableHTTPServerTransport({ sessionIdGenerator: undefined })` (package `@modelcontextprotocol/node`) with one server and one transport per request. v2 also has `createMcpHandler(buildServer)` for standard web `fetch`. Choose between the two in the step 4 brief | https://modelcontextprotocol.io/specification/2025-11-25/basic/transports, https://github.com/modelcontextprotocol/typescript-sdk/blob/v2.4.0/packages/middleware/node/README.md |
| stdio | `StdioServerTransport` from `@modelcontextprotocol/server/stdio` (subpath, not at package root). The server must write nothing other than MCP messages to `stdout`. Logs go to `stderr`. v2 also has `serveStdio(buildServer)` | https://github.com/modelcontextprotocol/typescript-sdk/blob/v2.4.0/docs/migration/upgrade-to-v2.md, https://modelcontextprotocol.io/specification/2025-11-25/basic/transports |
| In-process tests | `InMemoryTransport.createLinkedPair()` connects a `Client` with an `McpServer` without opening a port. Both halves of a pair must come from the same package | https://github.com/modelcontextprotocol/typescript-sdk/blob/v2.4.0/docs/testing.md |
| Cloud Run | **Compatible.** Stateless mode keeps no state in memory. Cloud Run runs up to 2 instances and only promises best-effort "session affinity" (ADR 0005), so in-memory sessions must not be used. Tools return JSON once, need no SSE, so they do not hold long connections. Default request timeout is 5 minutes (max 60 minutes). `--no-cpu-throttling` is already enabled from ADR 0005, so CPU is always allocated. The module shares `PrismaService` and opens no new connections, so the ADR 0005 connection math (max 20 out of 25) does not change. The Cloud Run doc page the agent read only mentions WebSocket and does not confirm SSE, so the design does not rely on SSE. Step 4 must test on live | https://docs.cloud.google.com/run/docs/triggering/websockets, `docs/en/adr/2026/10/2026-10-20-0005-thong-bao-web-push.md` |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

API tests use a real database like existing e2e tests, a fake clock (`Clock`), and an MCP `Client` connected to the server via `InMemoryTransport`. "The tool calls the service" means the test puts a spy on the service method and sees exactly one call with the right arguments.

- AC-1: `packages/shared/src/mcp.ts` has `MCP_TOOL_NAMES` with exactly 9 names: `search_venues`, `get_availability`, `request_booking`, `list_my_bookings`, `cancel_booking`, `list_matches`, `open_match`, `join_match`, `leave_match`. Every input schema is `.strict()`. `RequestBookingInput` rejects an extra key `userId`. `GetAvailabilityInput` rejects `date` as "2026-13-40". `SearchVenuesInput` rejects `sport` as "TENNIS" and `name` of 101 characters. `JoinMatchInput` rejects `matchId` as "abc".
- AC-2: With `McpContext` role `USER`, `tools/list` returns exactly 9 tools. Each tool has `inputSchema` (JSON Schema) and `outputSchema`. Write tools (`request_booking`, `cancel_booking`, `open_match`, `join_match`, `leave_match`) have `destructiveHint: true` and `readOnlyHint: false`. Read tools have `readOnlyHint: true`. Each result has `structuredContent` valid against `outputSchema`, and `content` has exactly one `text` block equal to `JSON.stringify(structuredContent)`. No tool returns a free-form string outside the contract fields.
- AC-3: With `McpContext` role `OWNER`, `STAFF`, or `ADMIN`, `tools/list` returns an empty array. Calling `request_booking` with that context returns a "tool not found" error, and `BookingsService.request` is not called (`HUMAN_DECISIONS.md` row 27; BR-22 for the ADMIN part).
- AC-4: `search_venues` with `{ sport: "FOOTBALL", name: "an" }` calls the venue search service of the `venues` module. The result contains venues that have at least one FOOTBALL court. The venue name or court name must contain "an", case-insensitive. Sorted by name ascending. Each venue includes all of its courts. Each item has the exact keys of `VenueView`. The result JSON string contains no name or phone number of the venue owner (the test sets the venue owner name to "Chu San Rieng" and phone to "0900000001"), and no `ownerId`. Without arguments, the result equals `GET /api/venues`.
- AC-5: `get_availability` with `{ courtId, date: "2026-12-01" }` returns the exact content of `GET /api/courts/:id/availability?date=2026-12-01` for the same court. A court not in the DB returns the tool error "Court not found". A past date returns an empty `free`.
- AC-6: `request_booking` calls `BookingsService.request` exactly once with `(userId, input)`. The court has `priceNormal` 100000 and `pricePeak` 150000, opening hours 06:00 to 23:00, fake clock 2026-11-20 10:00 (Vietnam time). A request for 2026-12-01 18:00 to 19:30 creates a `PENDING` booking, source `APP`, `priceTotal` 225000 (BR-5, BR-6), and `confirmDeadline` 2026-11-20T05:00:00Z (BR-7). The result has `booking`, `venueName`, `courtName`, `venuePhone` (the venue's public phone number, e.g. "0281234567"), and `message` in the form "Request is waiting for venue owner confirmation. Confirmation deadline: 12:00 20/11 (Vietnam time). Call venue owner: 0281234567" (UC-2, UC-3). After that, `get_availability` no longer lists that time slot as free (PENDING hold).
- AC-7: Three invalid requests return the same message as `POST /api/bookings` with the same input: start time 17:15 returns "Time must be in 30-minute steps" (BR-2). Slot 18:00 to 18:30 returns "Each booking must be at least 1 hour long" (BR-3). Start time 2026-11-20 10:30 when the fake clock is 2026-11-20 10:00 returns "Past in-app booking deadline. Please call the venue owner" (BR-9). No booking is created.
- AC-8: 5 different users call `request_booking` at the same time for the same court and the same time slot. Exactly one call succeeds. The other four calls return the tool error "This time slot was just booked". The `Booking` table has exactly one active row for that slot (BR-1, BR-6). This test goes through `BookingsService.request`, with the same lock order `Venue` then `Court` as `POST /api/bookings`.
- AC-9: `list_my_bookings` of user A (who has 2 bookings) returns those exact 2 bookings, matching the content of `GET /api/bookings/mine`, and does not return the booking of user B (who has 1 booking). The result has no `customerPhone` or `customer` key. `cancel_booking` on A's `PENDING` booking returns a `CANCELLED` booking with non-empty `cancelledAt` (BR-12). A `CONFIRMED` booking with 5 hours left until start time returns the error "Less than 6 hours until start time. Please call the venue owner" and stays `CONFIRMED` (BR-11).
- AC-10: User A calls `cancel_booking` with B's `bookingId` and receives the error "Booking not found", just like with a non-existent UUID. B's booking remains unchanged. A calls `open_match` with B's `bookingId` and receives the error "Booking not found", and the `Match` table has no new row. A calls `join_match` or `leave_match` with a match not in the DB and receives the error "Match not found". No call returns B's name or phone number (BR-20).
- AC-11: `list_matches` with `{ sport: "FOOTBALL" }` returns the same list as `GET /api/matches?sport=FOOTBALL`. Each item has `hostName` and no phone number. `open_match` on A's own `CONFIRMED` booking with `{ capacity: 10, pricePerSlot: 50000, joinMode: "APPROVAL" }` creates an `OPEN` match with `joinedCount` 1 (host, BR-14) and `joinMode` "APPROVAL". Calling a second time on the same booking returns the same error as `POST /api/matches`. `capacity` 1 is rejected with "Capacity must be from 2 to 30".
- AC-12: User C calls `join_match` on A's `INSTANT` match (capacity 10, 1 person already in): the result has `joinedCount` 2, `viewerRole` "PLAYER", and all `players[].phone` are `null` (BR-20). Calling a second time returns "You are already in this match". `leave_match` brings `joinedCount` back to 1. Host A calling `leave_match` returns "Host cannot leave the match. Please cancel the match". Match with capacity 2 already has host: two users call `join_match` at the same time, one gets a slot and the other receives "Match is full" (BR-15).
- AC-13: Fake clock stays fixed. User A calls 10 write tools in a row. The 11th write tool in the same minute returns the error "Too many commands. Try again later" and the service is not called (BR-58). User B can still call. After the fake clock advances 61 seconds, A can call again. For read tools, the 61st call in one minute returns the same error. Rejected commands still count.
- AC-14: The full Nest app (`AppModule` with `McpModule`) has no routes from the `mcp` module. `POST /api/mcp`, `GET /api/mcp`, `POST /mcp`, and `GET /mcp` return 404 with a valid session cookie. The `apps/api/prisma/` and `apps/api/prisma/migrations/` directories have no changes compared to `main`. The test checks the first part. The reviewer checks the second part with `git diff --stat main -- apps/api/prisma`.

## Contract

`packages/shared/src/mcp.ts`, exported via `packages/shared/src/index.ts`:

```ts
export const MCP_TOOL_NAMES = [
  'search_venues', 'get_availability', 'request_booking', 'list_my_bookings', 'cancel_booking',
  'list_matches', 'open_match', 'join_match', 'leave_match',
] as const;
export type McpToolName = (typeof MCP_TOOL_NAMES)[number];
export const MCP_WRITE_TOOLS = ['request_booking', 'cancel_booking', 'open_match', 'join_match', 'leave_match'] as const;

// Input. Reuse existing schemas when available. Every schema is .strict().
export const SearchVenuesInput = z.object({ sport: Sport.optional(), name: z.string().trim().min(1).max(100).optional() }).strict();
export const GetAvailabilityInput = AvailabilityQuery.extend({ courtId: z.uuid() }).strict();
export const RequestBookingInput = CreateBookingRequest.strict();
export const ListMyBookingsInput = z.object({}).strict();
export const CancelBookingInput = z.object({ bookingId: z.uuid() }).strict();
export const ListMatchesInput = MatchLobbyQuery;
export const OpenMatchInput = CreateMatchRequest;
export const JoinMatchInput = z.object({ matchId: z.uuid() }).strict();
export const LeaveMatchInput = JoinMatchInput;

// Output. structuredContent is always an object, so lists sit under a key.
export const SearchVenuesOutput = z.object({ venues: z.array(VenueView) });
export const GetAvailabilityOutput = Availability;
export const RequestBookingOutput = z.object({
  booking: BookingView,
  venueName: z.string(),
  courtName: z.string(),
  venuePhone: Phone,
  message: z.string(),
});
export const ListMyBookingsOutput = z.object({ bookings: z.array(MyBookingView) });
export const CancelBookingOutput = z.object({ booking: MyBookingView });
export const ListMatchesOutput = z.object({ matches: z.array(MatchView) });
export const OpenMatchOutput = z.object({ match: MatchView });
export const JoinMatchOutput = z.object({ match: MatchDetailView });
export const LeaveMatchOutput = JoinMatchOutput;
```

Note: `GetAvailabilityInput` uses `AvailabilityQuery.extend`, and `AvailabilityQuery` is already `.strict()`. If `.extend` on a strict schema does not preserve `strict`, add `.strict()` again. `message` of `RequestBookingOutput` is server-generated data, and does not contain free-form strings from other users.

`apps/api/src/modules/mcp/`:

```ts
export interface McpContext { userId: string; role: Role }   // next step: PAT or OAuth creates McpContext

@Injectable()
export class McpService {
  // Returns a new McpServer for this context. Roles other than USER receive a server with no tools.
  createServer(ctx: McpContext): McpServer;
}
```

- Tools call `BookingsService.request`, `.mine`, `.cancelOwn`, `MatchesService.list`, `.create`, `.join`, `.leave`. For `search_venues` and `get_availability`, step 2 of the build order extracts the read logic of `VenuesController` and `AvailabilityController` into `VenuesService.search` and `AvailabilityService.get`. Both controllers call those two services back. The behavior of both routes does not change.
- `request_booking` reads `court.name`, `venue.name`, and `venue.phone` with a read-only `select` after `request` returns. This is public venue data, like `GET /api/venues`.
- Service errors (`HttpException`) become an `isError: true` result with `text` equal to the exact exception message. Other errors return "An error occurred. Try again later" and log on the server side, without details.
- The BR-58 counter lives in `McpService`: a fixed 60-second window per `userId` and `Clock`, 60 total commands and 10 write commands. Rejected commands still count. The counter lives in instance memory. The step 3 brief moves it to `AuthThrottle` before opening the HTTP route.
- `McpModule` has no controller. It exports `McpService`. `AppModule` imports it.
- Write tool descriptions state the consequences clearly in Vietnamese, for example `request_booking`: "Gửi yêu cầu đặt sân. Chủ sân phải xác nhận trước hạn, nếu không yêu cầu hết hạn. Không thu tiền". The plan requires this description so the client asks the user before running. `destructiveHint: true` is set for all five write tools per the plan, even though the specification only uses it for destructive operations.

`packages/client/src/mcp.ts`: re-exports the input and output types (`z.infer`) and `MCP_TOOL_NAMES`, for the "Me" screen in a later step.

## Data

No schema change. No migration. No change to `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`. Note that `BR-58` and `UC-20` are already in `business-rules.md` and `use-cases.md` (same PR as this brief).

## Lock order

Tools add no locks. `request_booking` goes through `BookingsService.request`: `Venue` (FOR SHARE), then `Court` (FOR UPDATE). `join_match` and `leave_match` go through `MatchesService` with their locks (BR-15). The `mcp` module opens no transactions and writes to no tables via Prisma.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract | `packages/shared/src/mcp.ts`, `packages/shared/src/mcp.test.ts`, `packages/shared/src/index.ts`, `packages/client/src/mcp.ts`, `packages/client/src/index.ts`, `PROGRESS.md`, `@map.md` | AC-1 |
| 2 | Tool layer | `apps/api/src/modules/mcp/`, `apps/api/src/modules/venues/venues.service.ts`, `apps/api/src/modules/venues/availability.service.ts`, `apps/api/src/modules/venues/venues.controller.ts`, `apps/api/src/modules/venues/availability.controller.ts`, `apps/api/src/modules/venues/venues.module.ts`, `apps/api/src/modules/bookings/bookings.module.ts`, `apps/api/src/modules/matches/matches.module.ts`, `apps/api/src/app.module.ts`, `apps/api/package.json`, `pnpm-lock.yaml`, `PROGRESS.md`, `HUMAN_DECISIONS.md`, `@map.md` | AC-2 to AC-14 |

Notes for step 2:

- Add `@modelcontextprotocol/server` exact `2.4.0` to `dependencies` and `@modelcontextprotocol/client` exact `2.4.0` to `devDependencies` of `apps/api`. Do not use `^`.
- Edit `bookings.module.ts` and `matches.module.ts` only to add `exports`. Edit `venues.module.ts` to register the two new services and export them. Do not change logic in the `bookings` and `matches` services.
- Extracting the `venues` services does not change behavior. Existing e2e tests for `GET /api/venues` and `GET /api/courts/:id/availability` must pass without modification.
- Check with `pnpm check`: import rules (`.dependency-cruiser.cjs`) must allow `mcp` to import services of `bookings`, `venues`, and `matches`. If not, add the rule for `mcp` in the same PR and state it clearly in the PR description.

## Edit boundaries

- May edit: the paths in "Build order", in their right step.
- Leave unchanged without approval: `apps/api/prisma/` (schema and migrations), `apps/web/`, `apps/mobile/`, `apps/api/src/modules/bookings/bookings.service.ts`, `apps/api/src/modules/matches/matches.service.ts`, `apps/api/src/modules/auth/`, `apps/api/src/modules/finance/`, existing migrations, `DESIGN.md`, `REVIEW.md`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Concurrency: booking and joining matches through tools | Step 2 | Tools open no transactions, only call services. AC-8 and AC-12. Review with the strongest model and the `rule-review` skill |
| Permissions: user A touches B's data | Step 2 | `userId` comes from `McpContext`, not from input. `.strict()` input rejects `userId`. AC-1, AC-10 |
| Personal data: phone numbers, names | Step 2 | `search_venues` returns only `VenueView`. Match tools do not return phone numbers to players. AC-4, AC-9, AC-12 |
| Prompt injection through court name or host name | Step 2 | Structured output, no concatenation of other users' strings into `message`. AC-2 |
| Too many commands from one AI | Step 2 | BR-58, AC-13. Step 3 moves the counter to `AuthThrottle` before opening the HTTP route |
| Unintended external entry point | Step 2 | `McpModule` has no controller. AC-14 |
| New dependencies | Step 2 | Pin exact versions. Reviewer checks `pnpm-lock.yaml` adds only `@modelcontextprotocol` packages and their dependencies |
| Schema: no change | Step 2 | AC-14, `git diff --stat main -- apps/api/prisma` is empty |

## Assumptions

| Assumption | Why |
|---|---|
| Use SDK v2 (`@modelcontextprotocol/server` 2.4.0), not v1.x | v2 is the current stable release and supports the `2026-07-28` specification. v1.x is bug-fix only |
| `destructiveHint: true` for all five write tools | The plan requires it so the client asks the user before running |
| BR-58 counter lives in memory in this step (60 commands, 10 write commands per minute) | No HTTP route yet, so no cross-instance risk yet. Values are assumptions, waiting for your edit (V2 intake, "Open items" section, row 5) |
| `search_venues` filters by venue name or court name, substring match, case-insensitive | UC-2 step 2.1 allows searching by court name |
| Extract `VenuesService` and `AvailabilityService` from the two controllers | Only way for tools to call the same code without duplicating rules. Behavior does not change |
| Read venue phone number with a read-only `select` in the `mcp` module | `BookingView` has no phone number. Editing `BookingsService.request` is outside allowed paths |
| Calls rejected by the SDK for invalid schema do not count toward BR-58 | The SDK rejects before the handler runs, so the counter does not see the call. Step 3 can move counting earlier |
| Tools work on all `APP`-source bookings of the user. `PHONE`-source bookings return as not found | Same as existing `cancelOwn` |

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| BR-58 limits: 60 commands and 10 write commands per minute. Default: as stated | You | none |
| Tools for venue owners and admins (row 27). Default: no | You | none |
| The connector's "Allow" screen states which personal data the AI reads (BR-29, question 4) | You | Step 4 |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
- `git diff --stat main -- apps/api/prisma` is empty.
