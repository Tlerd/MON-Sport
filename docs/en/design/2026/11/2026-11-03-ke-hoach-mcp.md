# MCP Plan (`apps/api/src/modules/mcp`)

Status (03/12/2026): ADR 0008 was Accepted on 16/11/2026 and intake V2 includes item W7 (UC-20, BR-58 to BR-60). Steps 2 to 5 are done and running on live: tool layer (F-036), PAT (F-037), and OAuth (F-038). The project owner connected claude.ai with OAuth (user account) on 19/11/2026. Still open: step 1b (GPS), has no brief, out of scope of intake V2. Tools for venue owners and admin: none by default (`HUMAN_DECISIONS.md`, line 27).

See [ADR 0008](../../../adr/2026/11/2026-11-03-0008-mcp-cho-ai-dat-san.md).

MCP (Model Context Protocol) lets an AI call web features as tools. This plan builds an MCP server with two connection methods.

## Goals

1. **AI books on its own.** An AI agent searches venues, checks available slots, and submits a booking request on behalf of the user.
2. **AI-savvy users connect on their own.** The user adds a connector to Claude or another MCP client using a URL. They sign in to MONSPORT and grant permission. After that, the AI acts using their account.

Both goals share one tool layer. Only the authentication method differs.

## Unchanged Rules

- The AI calls the same services as the web and app. There are no separate rules for AI.
- A booking request made through AI stays in pending status. The venue owner still confirms it manually (UC-4).
- All BR rules remain unchanged: `Court` lock (BR-6), confirmation deadline, cancellation (BR-11, BR-12), rate limit (BR-30), session revocation (BR-32).
- The first version has no payment, so the AI does not pay.

## Tools (user role)

| Tool | UC | Type | Notes |
|---|---|---|---|
| `search_venues` | UC-2 | read | Filter by sport and venue name. Does not accept `lat`, `lng`, `radiusKm` yet: GPS is not built yet ("GPS Location" section) |
| `get_availability` | UC-2 | read | By court and date, like `GET /api/courts/:id/availability` |
| `request_booking` | UC-3 | write | Returns the venue owner's confirmation deadline. Includes the venue owner's phone number so the AI reminds the user to call (UC-2) |
| `list_my_bookings` | UC-6 | read | |
| `cancel_booking` | UC-6 | write | |
| `list_matches` | UC-8 | read | Lobby |
| `open_match` | UC-7 | write | |
| `join_match` and `leave_match` | UC-8 | write | |

- Each write tool has a `destructiveHint` annotation and a clear description of consequences, so the client asks the user before running it.
- Venue owners and admin have no tools in the first version. See item 27 of `HUMAN_DECISIONS.md`.
- Tool names and parameters come from Zod schemas in `packages/shared`. That is the single source for the contract.

## GPS Location and Venues Within a 20 km Radius

**Status: not built yet.** There is no brief, `Venue` has no coordinates yet, and `GET /api/venues` does not accept `lat`, `lng`, `radiusKm` yet. Intake V2 leaves GPS out of scope. The section below is the proposed design, kept for when a brief exists.

The user allows location access. The system lists venues within a 20 km radius, nearest first. This feature runs for web, app, and AI. It does not belong only to MCP.

**Current state.** `Venue` only has `address` (string). It has no coordinates yet. Coordinates must be added before searching by distance.

**Data.**
- Add `latitude` and `longitude` (floating-point type, nullable) to `Venue`. Changing the schema requires the strongest reviewer.
- The venue owner sets coordinates when creating or editing a venue. Input method: click "Use current location" or pick on the map.
- Venues without coordinates do not appear in radius results. They still appear when searching by name.

**Search.**
- `GET /api/venues` also accepts `lat`, `lng`, `radiusKm`. Default `radiusKm` is 20. Maximum value is 20.
- Results include `distanceKm` and are sorted by ascending distance.
- Calculate distance using the haversine formula in SQL. Filter first with a bounding box on the two coordinate columns, then calculate haversine. With the current number of venues, PostGIS is not needed yet.
- The MCP `search_venues` tool calls the same service. The AI passes `lat` and `lng` provided by the user.

**Interface.**
- Web uses `navigator.geolocation`. The mobile app (PWA, ADR 0006) uses the same API.
- Only ask for location permission when the user clicks "Near me". Do not ask on page load.
- If the user declines, show an area selector or search by name. Do not block the screen.

**Privacy (BR-29, Law 91/2025).**
- User location is personal data. The server only uses `lat` and `lng` in a single request to calculate distance. Do not store them, and do not write them to logs.
- Do not include the user's exact coordinates in the results or in the data returned to the AI.
- The connector's "Allow" screen clearly states: the AI may send the user's location when searching for venues.

**Assumptions, pending project owner approval.**
- The 20 km radius is a hard limit on the server. Users cannot increase it.
- Distance is calculated as straight-line distance, not driving distance.
- There is no map in the first version. A list with `distanceKm` is enough.

## Two Connection Methods

| | Method A: personal access token (PAT) | Method B: remote connector |
|---|---|---|
| Intended for | Users who paste a token into an MCP client, such as Claude Code | Claude and other MCP client users |
| Protocol | Streamable HTTP at `/api/mcp`, `Authorization: Bearer` header (brief F-037) | Streamable HTTP at `/api/mcp` |
| Authentication | Personal access token (PAT) | OAuth 2.1, authorization code with PKCE. Client identified by CIMD, only host `claude.ai` (`OAUTH_CIMD_HOSTS`). No dynamic client registration (`HUMAN_DECISIONS.md`, line 72) |
| User action | Create a PAT in the "AI Connections" section of the "Profile" page (`/ho-so`), run the command `claude mcp add` | Paste the URL, sign in, click "Allow" |

- Method B is for non-technical users. Method A is a low-cost stepping stone to test the tools.
- Both methods map to one `userId`. From there, guards and services run like a normal request.
- Tokens are stored only as hashes. Tokens have an expiration, have scopes (`read`, `book`), and can be revoked.
- An admin unlock revokes all old tokens of the user, via `User.sessionsValidFrom` (BR-32).
- Users view and revoke each connection in the "AI Connections" section of the "Profile" page.

## Risks and Safeguards

| Risk | Safeguard |
|---|---|
| AI books many times at once | Per-user rate limit in `AuthThrottle`, counted across all tokens (BR-58, brief F-037). Each user has the same maximum number of pending requests as in the existing BR |
| Unexpected data in a venue name becomes an instruction for the AI | Tools return structured data. Do not return free-form strings from other users without marking them as data |
| Token leaked | Store hashes only, short expiration, per-token revocation, least-privilege scopes |
| Personal data consent (BR-29, Law 91/2025) | The "Allow" screen clearly states which data the AI reads. Question 4 of `HUMAN_DECISIONS.md` is open |
| Two interfaces for one rule | Tools call services. Do not duplicate rules |

## Build Order

1. **Approve ADR 0008 and update intake.** Done: ADR 0008 Accepted on 16/11/2026. Intake V2 has W7, UC-20, and BR-58 to BR-60.
1b. **GPS location and search within 20 km.** Not built yet, no brief yet. A separate brief, which can be built before MCP. Add coordinates to `Venue`, venue owner input fields, `lat`, `lng`, `radiusKm` parameters for `GET /api/venues`, and a "Near me" button. Touches schema and personal data, so also run `rule-review`. Intake needs one more UC and one more BR for the 20 km radius.
2. **Tool layer.** Done (brief F-036). `mcp` module in the API, schemas in `packages/shared`, `AC-n` tests for each tool. No external auth yet, only tested with a mock `userId`.
3. **PAT and Method A.** Token table (schema change, needs the strongest reviewer), "AI Connections" section at `/ho-so`, `POST /api/mcp`. Done (brief F-037). No stdio command (`HUMAN_DECISIONS.md`, line 70).
4. **OAuth and Method B.** Done (brief F-038). OAuth endpoints (metadata, authorization, token), "Allow" screen, reuses `POST /api/mcp`. Client identified by CIMD, no dynamic client registration.
5. **Deploy and live test.** Done. The project owner connected with Claude's connector (user account) on live on 19/11/2026. The guide "Connect MONSPORT with AI" is at `docs/en/huong-dan/2026/11/2026-11-17-noi-ai-voi-monsport.md`.

Each step is one brief and one pull request, per `AGENTS.md`. Steps 3 and 4 touch money, personal data, and schema, so also run `rule-review`.

## Pre-Code Checks

- Checked the MCP specification and SDK versions on 16/11/2026 (ADR 0008, brief F-036). Re-check before changing the specification.
- Check whether Cloud Run can keep Streamable HTTP and SSE connections with the current setup (ADR 0005). If not, use stateless mode.
