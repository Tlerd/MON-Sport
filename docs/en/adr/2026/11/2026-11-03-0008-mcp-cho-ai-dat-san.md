# 0008: MCP server for AI to book courts and for users to connect a connector

Status: Accepted
Date: 2026-11-16. Proposed on 2026-11-03. Approved by the user to proceed on 2026-11-16.

User request, 16/11/2026: "Start porting the mobile app for W1, do the cleanup, if possible do MCP, run verify-flow." The agent interprets this as an instruction to start MCP (W7) when possible (`HUMAN_DECISIONS.md`, line 26).

**Scope of this approval.** Only step 2 of the plan starts immediately: the tool layer, no external authentication, no schema change, no HTTP route (brief F-036). PAT (step 3) and OAuth (step 4) need separate briefs and `rule-review` before coding. Step 1b (GPS) and tools for venue owners and admin (line 27) remain open.

## Amendment 17/11/2026 (brief F-037)

- Option A uses PAT over Streamable HTTP with the `Authorization: Bearer` header, not over stdio. Claude Code can connect directly this way (`HUMAN_DECISIONS.md`, line 70).
- Step 3 opens `POST /api/mcp` and accepts PAT only. Cookies do not count. Requests with an `Origin` header are rejected.
- Step 4 adds OAuth to this same route.

## Note 03/12/2026

The decision is unchanged. Current status: PAT (brief F-037) and OAuth (brief F-038) are complete and running on live. The project owner connected claude.ai with OAuth (user account) on 19/11/2026. The MCP specification and SDK versions were checked on 16/11/2026 (Context section). Still open: step 1b (GPS) and tools for venue owners and admin (`HUMAN_DECISIONS.md`, line 27).

## Context

The user wants two things: an AI that books courts on MONSPORT, and AI-savvy users who connect MONSPORT through a connector.

The current intake does not mention AI agents or MCP. All features already exist through the API and services. A session cookie is the only authentication method for users (ADR 0007 adds Google and OTP, still issuing cookies).

## Options

1. **One MCP server in the API, two connection methods.** Tools call existing services. Option A uses PAT over Streamable HTTP with the `Authorization: Bearer` header. Option B uses OAuth over Streamable HTTP.
   - One tool layer, no duplicated rules.
   - Option B requires an OAuth server: client table, authorization code, token.
2. **A separate package `apps/mcp` that calls the API over HTTP.**
   - Separates the process.
   - Must re-handle authentication and loses same-transaction checks. Adds one more place to deploy.
3. **Option A only.**
   - Cheapest.
   - General users do not create and paste tokens themselves. Fails goal 2.

## Decision

Choose option 1. The `mcp` module lives in `apps/api`, and tools call services in `bookings`, `venues`, and `matches`. The tool contracts live in `packages/shared`.

Follow `docs/en/design/2026/11/2026-11-03-ke-hoach-mcp.md`: the tool layer, then option A, then option B. The first version only has tools for the user role. Booking requests made through AI still wait for venue owner confirmation.

Checked on 16/11/2026 (details and sources are in brief F-036):

- Use the v2 SDK line: `@modelcontextprotocol/server` 2.4.0 (released 23/10/2026). The v1.x line only receives bug fixes and does not support the 2026-07-28 specification.
- Streamable HTTP runs statelessly (`sessionIdGenerator: undefined`), with one server and transport pair per request. This fits Cloud Run with at most 2 instances (ADR 0005), because there is no in-memory state.

## Consequences

- Intake V2 has changed: MCP (W7) is in scope, with UC-20 and BR-58.
- The schema changes in steps 3 and 4, not in step 2: token and OAuth client tables. This data is sensitive, so it needs the strongest reviewer and `rule-review`.
- Adds attack surface. Mitigate with hashed tokens, short expiry, narrow scopes, and rate limiting.
- The MCP specification and SDK were checked before the first brief. Re-check the specification version and OAuth metadata paths before the step 4 brief.
- Step 2 has no HTTP route and no schema change, so no one can call tools from outside yet. This is why step 2 runs before PAT and OAuth.
