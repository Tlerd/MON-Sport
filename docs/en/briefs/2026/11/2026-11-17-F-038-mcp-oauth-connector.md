---
style: ste80
lang: en
---

# F-038: OAuth for MCP (Claude connector)

Status: draft
Source: `docs/en/requirements/2026/11/2026-11-10-intake-monsport-v2.md` (section W7, UC-20, BR-29, BR-32, BR-58). ADR 0008 (option B). `docs/en/design/2026/11/2026-11-03-ke-hoach-mcp.md` (step 4, sections "Hai cách nối", "Rủi ro"). Brief F-036 (tool layer), brief F-037 (PAT, `POST /api/mcp`). User on 17/11/2026: "Viết brief OAuth".

## Goal

A Claude user pastes `https://<máy chủ>/api/mcp` into "Add custom connector", logs in to MONSPORT, and clicks "Cho phép". Claude then calls the 9 MCP tools of F-036 using that user's account, without creating or pasting a token. Verified by API test: a full authorization flow (metadata, `authorize`, "Cho phép", `token`, `tools/call`) creates a "Chờ xác nhận" booking for the right user.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Dynamic Client Registration (DCR, RFC 7591), `POST /oauth/register` | Claude uses CIMD when the server supports it. DCR creates a new client for each connection, so the client table grows without bound. A public write endpoint is also an attack surface | When a client that needs to connect does not support CIMD |
| Confidential clients (`client_secret`, `private_key_jwt`) | Claude is a public client with PKCE | Not planned |
| Redirect to `localhost` for Claude Code | Claude Code already has PAT (F-037) | When needed |
| OpenID Connect (`id_token`, `/userinfo`) | MCP only needs an access token | Not planned |
| Google login on the "Cho phép" screen via a separate flow | The screen uses the existing web login session. Google users log in on the web as usual and return | Not planned |
| Listing MONSPORT in Anthropic's connector directory | Requires submitting an application, logo, privacy policy | When needed |
| Tools for venue owners, staff, admin | `HUMAN_DECISIONS.md`, row 27 | When needed |
| Mobile app | Brief F-033 only changes web. The "Cho phép" screen opens in a browser | When needed |
| Deploying and testing on live with a real account | Step 5 of the plan. Run by the user | Step 5 |

## Research

Checked on 17/11/2026.

| Item | Finding | Source |
|---|---|---|
| Specification version | MCP 2025-11-25, section "Authorization" | https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization |
| Resource metadata | The MCP server must have Protected Resource Metadata (RFC 9728) with `authorization_servers`. It must return the metadata URL in `WWW-Authenticate` (`resource_metadata` parameter) or at the well-known path. It should add `scope` to `WWW-Authenticate` | MCP spec, section "Protected Resource Metadata Discovery Requirements". RFC 9728, sections 3 and 5.1 |
| Authorization server metadata | The client tries `/.well-known/oauth-authorization-server` first, then `/.well-known/openid-configuration`, when the issuer has no path | MCP spec, section "Authorization Server Metadata Discovery". RFC 8414 |
| Client registration | Servers and clients should support Client ID Metadata Document (CIMD). DCR is optional. Claude uses CIMD when metadata has `client_id_metadata_document_supported: true` and `none` in `token_endpoint_auth_methods_supported` | MCP spec, section "Client Registration Approaches". https://claude.com/docs/connectors/building/authentication |
| PKCE | Requires `S256`. Metadata must include `code_challenge_methods_supported`, otherwise the client stops | MCP spec, section "Authorization Code Protection". OAuth 2.1, section 4.1.1 |
| `resource` (RFC 8707) | The client sends `resource` in both `authorize` and `token`. The MCP server only accepts tokens issued for itself. Do not forward tokens | MCP spec, sections "Token Audience Binding and Validation", "Token Handling". RFC 8707 |
| Redirect URI | Only `https` or `localhost`. The authorization server matches the registered value exactly. For Claude on web, desktop, mobile: `https://claude.ai/api/mcp/auth_callback` | MCP spec, section "Open Redirection". Claude connector docs |
| Refresh token | Public client: must rotate refresh tokens. Claude refreshes on 401 and 5 minutes before expiry. An invalid token returns `invalid_grant`. Claude adds `offline_access` when `scopes_supported` in authorization server metadata includes it | MCP spec, section "Token Theft". OAuth 2.1, section 4.3.1. Claude connector docs |
| `token` endpoint | Must accept `application/x-www-form-urlencoded`. Claude waits 10 seconds for discovery and `token`, 30 seconds for refresh | RFC 6749, section 4.1.3. Claude connector docs |
| `resource` matches URL | The `resource` field in Protected Resource Metadata must equal the URL entered by the user, including the path | Claude connector docs |
| Claude only uses the first authorization server | Claude reads the first entry of `authorization_servers` | Claude connector docs |
| SDK | `@modelcontextprotocol/server` 2.4.0 only exports types (`OAuthMetadata`, `OAuthProtectedResourceMetadata`, `OAuthTokens`), no authorization router. The endpoints are written in NestJS | `node_modules/@modelcontextprotocol/server/dist/index.d.mts` |
| Session cookie | `SameSite=Lax`. A top-level navigation from `claude.ai` still carries the cookie, so the "Cho phép" screen knows the user is logged in | `apps/api/src/modules/auth/session.ts:147` |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

The API tests use a real database, a fake clock (`Clock`), `supertest`, and a fake `fetch` for the CIMD document. `ORIGIN` is `https://monsport.test`. `CLIENT` is `https://claude.ai/oauth/mcp-oauth-client-metadata`. The fake CIMD document has `client_id` = `CLIENT`, `client_name` = "Claude", `redirect_uris` = [`https://claude.ai/api/mcp/auth_callback`], `token_endpoint_auth_method` = "none". `VERIFIER` is 43 characters, `CHALLENGE` is the base64url of its SHA-256. Default fake time: 2026-12-01T03:00:00Z.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | `packages/shared/src/oauth.ts` | Test parsing the schemas | `OAuthScope` accepts "read", "book", "offline_access" and rejects "admin". `parseScope("book offline_access")` returns `{ access: "BOOK", offline: true }`. `parseScope("")` returns `{ access: "READ", offline: false }`. `OAuthConnectionView` has the exact keys `id`, `clientName`, `scope`, `createdAt`, `lastUsedAt`. `OAuthConsentView` has the exact keys `clientName`, `clientHost`, `scopes`, `dataRead`. `OAUTH_ACCESS_TOKEN_PREFIX` is "mot_", `OAUTH_REFRESH_TOKEN_PREFIX` is "mor_" |
| AC-2 | Server is running | `GET /.well-known/oauth-protected-resource/api/mcp` and `GET /.well-known/oauth-authorization-server` | First call: 200, `resource` = `ORIGIN/api/mcp`, `authorization_servers` = [`ORIGIN`], `scopes_supported` = ["read", "book", "offline_access"], `bearer_methods_supported` = ["header"]. Second call: 200, `issuer` = `ORIGIN`, `authorization_endpoint` = `ORIGIN/api/oauth/authorize`, `token_endpoint` = `ORIGIN/api/oauth/token`, `response_types_supported` = ["code"], `grant_types_supported` = ["authorization_code", "refresh_token"], `code_challenge_methods_supported` = ["S256"], `token_endpoint_auth_methods_supported` = ["none"], `client_id_metadata_document_supported` = true, `scopes_supported` = ["read", "book", "offline_access"], `authorization_response_iss_parameter_supported` = true. No `registration_endpoint`. `GET /.well-known/openid-configuration` returns 404 |
| AC-3 | Same as AC-2 | `POST /api/mcp` without `Authorization` header | 401, `WWW-Authenticate` = `Bearer resource_metadata="ORIGIN/.well-known/oauth-protected-resource/api/mcp", scope="read book"`, body `{ "message": "Mã truy cập không hợp lệ" }`. AC-6 of F-037 still passes (only change the header check to `Bearer` prefix) |
| AC-4 | Fake `fetch` returns the CIMD document | `GET /api/oauth/authorize` with `response_type=code`, `client_id=CLIENT`, `redirect_uri=https://claude.ai/api/mcp/auth_callback`, `code_challenge=CHALLENGE`, `code_challenge_method=S256`, `state=xyz`, `scope=read book offline_access`, `resource=ORIGIN/api/mcp` | 302 to `ORIGIN/ket-noi-ai/cho-phep?yeu-cau=<id>`. One `OAuthRequest` row with `clientId`, `clientName` "Claude", `redirectUri`, `codeChallenge`, `scope`, `state`, `expiresAt` = fake time + 10 minutes, `userId` null. `fetch` is called once with `CLIENT`, `redirect: "error"` |
| AC-5 | Same as AC-4 | `authorize` with each error: (1) `client_id` is `https://la.example/x`. (2) `client_id` is `http://claude.ai/x`. (3) `fetch` returns a document whose `client_id` differs from the URL. (4) `fetch` exceeds 5 seconds or returns more than 10 KB. (5) `redirect_uri` is not in the document. (6) `code_challenge_method=plain`. (7) `resource` is `https://la.example/api/mcp`. (8) `response_type=token`. (9) `client_id` appears twice in the query | (1) to (5) and (9): 400 with error page "Ứng dụng này không nối được với MONSPORT", no redirect to `redirect_uri`. `fetch` is not called in (1), (2), and (9). (6) to (8): 302 to `redirect_uri` with `state=xyz`, `iss=ORIGIN`, and `error` respectively `invalid_request`, `invalid_target`, `unsupported_response_type`. No `OAuthRequest` row is created |
| AC-6 | `OAuthRequest` from AC-4 exists. A (USER) is logged in | `GET /api/oauth/requests/<id>` then `POST /api/oauth/requests/<id>/approve` with `{ "scopes": ["read", "book"] }` | `GET`: 200 `OAuthConsentView` with `clientName` "Claude", `clientHost` "claude.ai", `scopes` ["read", "book"], `dataRead` is the 4 lines from "Contract". `POST`: 200 `{ "redirectTo": "https://claude.ai/api/mcp/auth_callback?code=<mã>&state=xyz&iss=ORIGIN" }`. `<mã>` is 43 base64url characters. `OAuthRequest` row has A's `userId`, `grantedScope` "read book offline_access", `codeHash` as SHA-256 of the code, `codeExpiresAt` = fake time + 60 seconds |
| AC-7 | Same as AC-6 | (1) A sends `POST .../deny`. (2) A approves when `OAuthRequest` is past 10 minutes. (3) No cookie. (4) Venue owner, staff, or admin approves. (5) A approves the same request a second time. (6) Request has header `Origin: https://la.example`. (7) A sends `deny` after approving | (1) 200 `{ redirectTo }` with `error=access_denied&state=xyz`, `iss=ORIGIN`, and `deniedAt` is recorded. (2) 410 "Yêu cầu đã hết hạn. Nối lại từ Claude". (3) 401. (4) 403 "Bạn không có quyền làm việc này". (5) 409 "Yêu cầu đã được xử lý". (6) 403. (7) 409 "Yêu cầu đã được xử lý", and the issued code can still be exchanged. No code is issued in (2) to (6) |
| AC-8 | Code from AC-6 | `POST /api/oauth/token` as `application/x-www-form-urlencoded` with `grant_type=authorization_code`, `code`, `redirect_uri`, `client_id=CLIENT`, `code_verifier=VERIFIER`, `resource=ORIGIN/api/mcp` | 200, `Cache-Control: no-store`, body `{ access_token: "mot_…", token_type: "Bearer", expires_in: 3600, refresh_token: "mor_…", scope: "read book offline_access" }`. One `OAuthConnection` row with A's `userId`, `clientId`, `clientName` "Claude", `scope` "BOOK", `accessTokenHash` and `refreshTokenHash` as SHA-256 of the two tokens. No column contains a token. `OAuthRequest` has `codeUsedAt`. Another flow with `scope=read book` (without `offline_access`): response has no `refresh_token`, and `refreshTokenHash` is null |
| AC-9 | Same as AC-8 | `token` with each error: (1) wrong `code_verifier`. (2) code used a second time. (3) code past 60 seconds. (4) different `redirect_uri`. (5) different `client_id`. (6) different `resource`. (7) JSON body instead of form. (8) `code` appears twice in the form | (1) to (6): 400 `{ "error": "invalid_grant" }`. (7) and (8): 400 `{ "error": "invalid_request" }`. In (2), the connection already issued from that code still works. Two concurrent requests with the same code return one 200 and one `invalid_grant`. The token from the 200 call can call `/api/mcp` |
| AC-10 | Connection from AC-8 | `POST /api/mcp` with `Authorization: Bearer <access_token>`: `tools/list`, then `tools/call` `request_booking` 2026-12-10 18:00 to 19:30 | `tools/list` returns 9 tools. `PENDING` booking for A, source `APP`. Connection's `lastUsedAt` equals fake time. Server logs contain neither "mot_" nor "mor_". BR-58 counts together with A's PAT |
| AC-11 | Connection with "read" only | `tools/list` then `tools/call` `request_booking` | 4 read tools. `request_booking` returns error "công cụ không tồn tại". `BookingsService.request` is not called |
| AC-12 | Connection from AC-8, fake time + 59 minutes | `token` with `grant_type=refresh_token`, `refresh_token`, `client_id=CLIENT`, `resource` | 200 with new access token and new refresh token. Old access token returns 401 on `/api/mcp`. Re-sending the old refresh token within 60 seconds after rotation: 400 `invalid_grant`, connection remains (new token still works). Re-sending the old refresh token after 60 seconds: 400 `invalid_grant`, and the whole connection is revoked (new token also returns 401). Refreshing after 30 days unused: `invalid_grant`. After 90 days since issuance, refresh returns `invalid_grant` even if the token is still fresh |
| AC-13 | Connection from AC-8 | (1) Access token after 3600 seconds. (2) Admin locks then unlocks A (BR-32). (3) A revokes the connection via `DELETE /api/me/oauth-connections/<id>`. (4) A well-formed `mot_` string not in the table | Each case: `/api/mcp` returns 401 with `WWW-Authenticate` as in AC-3. In (2) and (3), refresh also returns `invalid_grant` |
| AC-14 | A has 10 active connections | (1) A approves a new request. (2) A has 9 connections, approves R1 then R2, then Claude exchanges both codes. (3) A has 9 connections, two concurrent approvals | (1) 409 "Bạn đã có 10 kết nối AI. Thu hồi một kết nối trước". (2) Approving R2 returns 409, because R1 is approved without code exchange and is also counted. If R2 still has a code (seeded data), the second code exchange returns `invalid_grant`. A has 10 connections. (3) One 200 |
| AC-15 | `GET /api/oauth/authorize` 61 times and `POST /api/oauth/token` 61 times from one IP in one minute | The 61st request | 429 "Quá nhiều lệnh. Thử lại sau". CIMD `fetch` is not called on the rejected request. `AuthThrottle` table contains no readable IP |
| AC-16 | Screen `/ket-noi-ai/cho-phep?yeu-cau=<id>`, fake API returns `OAuthConsentView` from AC-6 | (1) Unauthenticated guest opens the screen. (2) A opens the screen, unchecks "Đặt sân", clicks "Cho phép". (3) A clicks "Từ chối". (4) API returns 410 | (1) Redirects to `/dang-nhap?tiep=%2Fket-noi-ai%2Fcho-phep%3Fyeu-cau%3D<id>`. After login, returns to this screen. (2) Screen displays "Claude (claude.ai) muốn dùng tài khoản MONSPORT của bạn" and the `dataRead` list. The "Xem sân, giờ trống, trận và booking của bạn" checkbox is always checked. The "Đặt sân, hủy booking, mở và vào trận" checkbox can be unchecked. Page sends `{ scopes: ["read"] }`, then navigates to `redirectTo`. (3) Sends `deny` and navigates to `redirectTo`. (4) Displays the exact API message, with no "Cho phép" button |
| AC-17 | `/dang-nhap?tiep=<x>` | Login succeeds with each `x`: `/ket-noi-ai/cho-phep?yeu-cau=1`, `https://la.example`, `//la.example`, `/\la.example` | Only the first value is used. The other three go to the role's default page |
| AC-18 | "Kết nối AI" section of `/ho-so`, fake API returns 1 "Claude" connection (BOOK, created 01/12/2026, last used 02/12/2026) and 1 PAT | A opens the page, clicks "Thu hồi" on the connection, confirms | The section has two parts: "Ứng dụng đã nối" (name, "Đặt sân", "Nối từ 01/12/2026", "Dùng lần cuối 02/12/2026") and "Mã truy cập" (as in F-037). "Thu hồi" asks for confirmation, calls `DELETE /api/me/oauth-connections/<id>`, and removes the row. The section shows "Địa chỉ connector" as the `resource` field read from `/.well-known/oauth-protected-resource/api/mcp`, with a "Chép" button. Tests AC-13, AC-14 of F-037 still pass |
| AC-19 | A has 1 active connection, 1 revoked, 1 past 90 days, 1 without refresh token and expired access token, 1 with refresh token unused for 31 days. B has 1 connection | `GET /api/me/oauth-connections`, then `DELETE` with B's id | `GET`: 1 connection of A, with `OAuthConnectionView` keys, no hashes. `DELETE`: 404 "Không tìm thấy kết nối". Venue owner calls `GET`: 403. No cookie: 401 |
| AC-20 | Web build served via `serve-web.ts` | `GET /.well-known/khong-co` and `GET /ket-noi-ai/cho-phep` | First call: 404, not `index.html`. Second call: 200 `index.html` with `Content-Security-Policy: frame-ancestors 'none'` |

## Contract

`packages/shared/src/oauth.ts`, exported from `packages/shared/src/index.ts`:

```ts
export const OAUTH_ACCESS_TOKEN_PREFIX = 'mot_';
export const OAUTH_REFRESH_TOKEN_PREFIX = 'mor_';
export const OAUTH_ACCESS_TTL_SECONDS = 3600;          // 1 giờ
export const OAUTH_REFRESH_IDLE_DAYS = 30;             // refresh token hết hạn sau 30 ngày không dùng
export const OAUTH_CONNECTION_MAX_DAYS = 90;           // một kết nối sống tối đa 90 ngày kể từ lúc cấp, như PAT dài nhất
export const MAX_ACTIVE_OAUTH_CONNECTIONS = 10;
export const OAuthScope = z.enum(['read', 'book', 'offline_access']);
/** "book" cho cả 9 công cụ (BOOK). Không có "book" thì chỉ 4 công cụ đọc (READ). Chuỗi rỗng là "read". */
export function parseScope(scope: string): { access: AccessTokenScope; offline: boolean };
export const OAuthConsentView = z.object({
  clientName: z.string(), clientHost: z.string(),
  scopes: z.array(z.enum(['read', 'book'])), dataRead: z.array(z.string()),
});
export const OAuthDecisionRequest = z.object({ scopes: z.array(z.enum(['read', 'book'])).min(1) }).strict();
export const OAuthDecisionResponse = z.object({ redirectTo: z.url() });
export const OAuthConnectionView = z.object({
  id: z.uuid(), clientName: z.string(), scope: AccessTokenScope,
  createdAt: z.iso.datetime(), lastUsedAt: z.iso.datetime().nullable(),
});
export const OAuthConnectionList = z.object({ connections: z.array(OAuthConnectionView) });
```

`dataRead` (BR-29, question 4 of `HUMAN_DECISIONS.md` remains open), 4 lines:

1. "Tên của bạn"
2. "Booking của bạn: sân, giờ, giá, trạng thái"
3. "Trận bạn mở hoặc đã vào, và phòng chờ ghép trận"
4. "AI không thấy số điện thoại, mật khẩu hay email của bạn"

One rule for an "active connection", used for listing, counting 10 connections, `/api/mcp`, and refresh. A connection is active when all five conditions hold:

- `revokedAt` is null.
- `createdAt` plus `OAUTH_CONNECTION_MAX_DAYS` is after `clock.now()`.
- The user is not locked and not deleted.
- `User.sessionsValidFrom` is null, or `createdAt` is not before `User.sessionsValidFrom` (BR-32).
- The connection still has a usable token: `accessExpiresAt` is after `clock.now()`, or `refreshTokenHash` is set and `refreshExpiresAt` is after `clock.now()`.

An access token is usable when the connection is active and `accessExpiresAt` is after `clock.now()`.

Routes, all API routes under the `/api` prefix except the two well-known routes:

| Method | Path | Who | Returns |
|---|---|---|---|
| GET | `/.well-known/oauth-protected-resource/api/mcp` | Anyone | 200 metadata (AC-2). `Cache-Control: public, max-age=3600` |
| GET | `/.well-known/oauth-authorization-server` | Anyone | 200 metadata (AC-2). `Cache-Control: public, max-age=3600` |
| GET | `/oauth/authorize` | Anyone (browser) | 302 to the "Cho phép" screen, 302 to `redirect_uri` with error, or 400 error page (AC-4, AC-5) |
| GET | `/oauth/requests/:id` | USER, session cookie | 200 `OAuthConsentView`. 404, 410 |
| POST | `/oauth/requests/:id/approve` | USER, session cookie, no foreign `Origin` | 200 `OAuthDecisionResponse`. 403, 404, 409, 410 |
| POST | `/oauth/requests/:id/deny` | USER, session cookie, no foreign `Origin` | 200 `OAuthDecisionResponse`. 403, 404, 409, 410 as `approve` |
| POST | `/oauth/token` | Anyone, form body | 200 `OAuthTokens` or 400 OAuth error (RFC 6749, section 5.2) |
| GET | `/me/oauth-connections` | USER, session cookie | 200 `OAuthConnectionList`, newest first |
| DELETE | `/me/oauth-connections/:id` | USER, session cookie | 204. 404 "Không tìm thấy kết nối" |
| POST | `/mcp` | `Authorization: Bearer mst_…` (PAT) or `Bearer mot_…` (OAuth) | Same as F-037. 401 with `WWW-Authenticate` from AC-3 |

"Foreign `Origin`": `Origin` header is present and differs from `PUBLIC_ORIGIN`. Missing `Origin` header is accepted, like existing cookie routes.

`apps/api/src/modules/oauth/` (new):

```ts
@Injectable()
export class OAuthService {
  metadata(): { resource: OAuthProtectedResourceMetadata; server: OAuthMetadata };
  // Kiểm client, redirect_uri, PKCE, resource. Lưu OAuthRequest. Trả URL màn "Cho phép" hoặc lỗi (AC-4, AC-5).
  startAuthorization(query: Record<string, string>): Promise<{ redirect: string } | { page: 'client-error' }>;
  consent(userId: string, id: string): Promise<OAuthConsentView>;
  approve(userId: string, id: string, input: OAuthDecisionRequest): Promise<OAuthDecisionResponse>;
  deny(userId: string, id: string): Promise<OAuthDecisionResponse>;
  token(form: Record<string, string>): Promise<OAuthTokens>;   // ném OAuthGrantError → 400 { error }
  // Trả McpContext khi access token hợp lệ, null khi không. Không bao giờ ném lỗi chứa token.
  authenticate(accessToken: string): Promise<McpContext | null>;
  listConnections(userId: string): Promise<OAuthConnectionView[]>;
  revokeConnection(userId: string, id: string): Promise<void>;
}

/** Đọc một Client ID Metadata Document. Chỉ host trong OAUTH_CIMD_HOSTS, chỉ https, không theo chuyển hướng, 5 giây, 10 KB. */
@Injectable()
export class ClientMetadataFetcher {
  fetch(clientId: string): Promise<{ clientId: string; clientName: string; redirectUris: string[] } | null>;
}
```

- `PUBLIC_ORIGIN` (new environment variable, for example `https://monsport-774323404592.asia-southeast1.run.app`) is the `issuer` and base of all URLs in metadata. If this variable is missing, `OAuthModule` exposes no routes other than 404, and `/api/mcp` keeps `WWW-Authenticate: Bearer` as in F-037.
- `OAUTH_CIMD_HOSTS` (new environment variable, default `claude.ai`): comma-separated list of hosts allowed as `client_id`.
- `setupApp` excludes the two well-known routes from the `api` prefix. `serve-web.ts` already skips any route containing `.`, so it does not return `index.html` for `/.well-known/`. Step 2 does not change `serve-web.ts`.
- `deny` locks the `OAuthRequest` row (FOR UPDATE) and checks 404, 409, 410 like `approve`. It only writes `deniedAt` when `codeHash` is null.
- `authorize` checks two groups, in order:
  1. Non-redirect errors: required parameters, `client_id` (host, `https`), CIMD document (`client_id` matches, `redirect_uris` contains `redirect_uri`, `token_endpoint_auth_method` is null or "none").
  2. Errors that redirect to `redirect_uri`: `response_type`, `code_challenge_method`, `code_challenge` (43 base64url characters), `resource` (equals `PUBLIC_ORIGIN/api/mcp`), `scope`.
- `approve` runs in one transaction: `SELECT ... FOR UPDATE` on the `OAuthRequest` row, then `FOR NO KEY UPDATE` on the `User` row, counts active connections, then writes `codeHash`. The code is generated from `randomBytes(32)`.
- `token` (code), in one transaction: atomic `UPDATE "OAuthRequest" SET "codeUsedAt" = now WHERE id = … AND "codeUsedAt" IS NULL`, then `FOR NO KEY UPDATE` on the `User` row, counts active connections, then `INSERT`. 0 rows in `UPDATE`, or already at 10 connections: `invalid_grant`. Reusing a code does not revoke the connection, because codes live 60 seconds and are bound to PKCE. Compare PKCE with `timingSafeEqual`.
- `approve` counts active connections plus that user's `OAuthRequest` rows that already have `codeHash`, do not have `codeUsedAt`, and have an unexpired `codeExpiresAt`.
- `token` (refresh): looks up by `refreshTokenHash`. Rotates in an atomic `UPDATE ... WHERE "refreshTokenHash" = <cũ>`, recording `refreshRotatedAt`. If not found, but matches `previousRefreshTokenHash`: within 60 seconds after `refreshRotatedAt`, only return `invalid_grant` (concurrent refresh or retry). After 60 seconds, revoke the whole connection (reuse detection).
- Every query and form parameter must be a single string. Arrays or objects (`a[]=1`, `a[b]=1`, duplicate parameters) return `invalid_request`, or the 400 error page in `authorize`.
- Every redirect from `authorize`, `approve`, and `deny` to `redirect_uri` includes `iss=PUBLIC_ORIGIN` (RFC 9207).
- Every token and code: 32 random bytes, base64url, only SHA-256 hex stored. The `token` response has `Cache-Control: no-store` and `Pragma: no-cache`.
- `/api/mcp` `authenticate` dispatches by prefix: `mst_` to `AccessTokensService`, `mot_` to `OAuthService`, everything else 401. Update `lastUsedAt` at most once every 60 seconds, as in F-037.
- BR-58: calls via OAuth count toward the same `mcp-call` and `mcp-write` counters per `userId`.
- New counters in `ThrottleService.LIMITS`: `oauth-authorize-ip` (60 in 60 seconds) and `oauth-token-ip` (60 in 60 seconds), by `ipBucket`. Count before calling `fetch` or reading tables.
- Do not log tokens, codes, `code_verifier`, the `Authorization` header, or the form body.
- The `authorize` error screen (400) is a minimal static HTML page, in Vietnamese, inserting no request parameters into the page.

`packages/client/src/oauth.ts` (new): `getConsent`, `approveConsent`, `denyConsent`, `listOAuthConnections`, `revokeOAuthConnection`.

## Data

Two new tables. Names follow `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md` (step 2 adds this section):

```prisma
/// Brief F-038: one authorization request of an OAuth client, and the code it gets after "Cho phép".
model OAuthRequest {
  id            String    @id @default(uuid(7)) @db.Uuid
  clientId      String    @db.VarChar(500)
  clientName    String    @db.VarChar(100)
  redirectUri   String    @db.VarChar(500)
  codeChallenge String    @db.Char(43)
  scope         String    @db.VarChar(100)
  state         String?   @db.VarChar(500)
  resource      String    @db.VarChar(500)
  expiresAt     DateTime  @db.Timestamptz(3)
  userId        String?   @db.Uuid
  grantedScope  String?   @db.VarChar(100)
  /// SHA-256 of the code, lowercase hex.
  codeHash      String?   @unique @db.Char(64)
  codeExpiresAt DateTime? @db.Timestamptz(3)
  codeUsedAt    DateTime? @db.Timestamptz(3)
  deniedAt      DateTime? @db.Timestamptz(3)
  connectionId  String?   @unique @db.Uuid
  createdAt     DateTime  @default(now()) @db.Timestamptz(3)
  user          User?     @relation(fields: [userId], references: [id])

  @@index([expiresAt])
}

/// Brief F-038: one connection of an OAuth client to a user. Only SHA-256 hashes of tokens are stored.
model OAuthConnection {
  id                       String           @id @default(uuid(7)) @db.Uuid
  userId                   String           @db.Uuid
  clientId                 String           @db.VarChar(500)
  clientName               String           @db.VarChar(100)
  scope                    AccessTokenScope
  accessTokenHash          String           @unique @db.Char(64)
  accessExpiresAt          DateTime         @db.Timestamptz(3)
  refreshTokenHash         String?          @unique @db.Char(64)
  previousRefreshTokenHash String?          @unique @db.Char(64)
  refreshRotatedAt         DateTime?        @db.Timestamptz(3)
  refreshExpiresAt         DateTime?        @db.Timestamptz(3)
  lastUsedAt               DateTime?        @db.Timestamptz(3)
  revokedAt                DateTime?        @db.Timestamptz(3)
  createdAt                DateTime         @default(now()) @db.Timestamptz(3)
  user                     User             @relation(fields: [userId], references: [id])

  @@index([userId])
}
```

`User` adds `oauthRequests OAuthRequest[]` and `oauthConnections OAuthConnection[]`. One new migration, only adding the two tables, indexes, and foreign keys. Do not modify existing tables. Expired `OAuthRequest` rows older than 1 day are deleted on the next `authorize` call, like `AuthThrottle`.

BR-60 (added to `docs/en/requirements/2026/10/2026-10-16-business-rules.md` in a PR of this brief): a user has at most 10 active OAuth connections. Access tokens live 1 hour. Refresh tokens rotate on every use and expire after 30 days unused. Reusing the immediately preceding refresh token more than 60 seconds after rotation revokes the entire connection. A connection lives at most 90 days, then the user reconnects. Users can revoke individual connections. Connections created before `User.sessionsValidFrom` are no longer active (BR-32).

## Lock order

- `approve`: `OAuthRequest` (FOR UPDATE) then `User` (FOR NO KEY UPDATE), then count and write. No other path locks `User` and then locks `OAuthRequest`.
- `token` (code): conditional `UPDATE` on `OAuthRequest`, then `User` (FOR NO KEY UPDATE), then count and `INSERT` into `OAuthConnection`, in one transaction. Same order as `approve`.
- `token` (refresh) and `revokeConnection`: one conditional `UPDATE` on one `OAuthConnection` row.
- Admin lock or unlock only updates `User`. PAT `create` (F-037) only locks `User`. No lock cycle.
- Tools still lock as in F-036: `Venue` (FOR SHARE) then `Court` (FOR UPDATE). `authenticate` runs before the tool, outside the tool's transaction.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract | `packages/shared/src/oauth.ts`, `packages/shared/src/oauth.test.ts`, `packages/shared/src/index.ts`, `packages/client/src/oauth.ts`, `packages/client/src/index.ts`, `PROGRESS.md`, `@map.md` | AC-1 |
| 2 | Tables, metadata, and `authorize` | `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/<mới>/`, `apps/api/src/modules/oauth/`, `apps/api/src/app.module.ts`, `apps/api/src/setup-app.ts`, `apps/api/src/modules/auth/throttle.service.ts`, `apps/api/.env.example`, `docs/en/requirements/2026/10/2026-10-16-data-dictionary.md`, `PROGRESS.md`, `@map.md` | AC-2, AC-4, AC-5, AC-6, AC-7, AC-14, AC-15 (`authorize` part) |
| 3 | `token`, refresh, and `/api/mcp` | `apps/api/src/modules/oauth/`, `apps/api/src/modules/mcp/`, `apps/api/src/modules/auth/throttle.service.ts`, `.dependency-cruiser.cjs`, `PROGRESS.md`, `@map.md` | AC-3, AC-8 to AC-13, AC-15 (`token` part), AC-19 |
| 4 | "Cho phép" screen, `?tiep=`, and "Kết nối AI" section | `apps/web/src/features/oauth/`, `apps/web/src/features/access-tokens/`, `apps/web/src/features/auth/`, `apps/web/src/app/router.tsx`, `apps/web/src/app/pages.tsx`, `apps/web/src/app/ProfilePage.test.tsx`, `apps/api/src/serve-web.ts`, `docs/en/huong-dan/2026/11/2026-11-17-noi-ai-voi-monsport.md`, `.github/workflows/deploy.yml`, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-16, AC-17, AC-18, AC-20 |

Notes:

- Steps 2 and 3 change schema, authentication, and personal data: strongest model and `rule-review`.
- Step 2: the `approve` test calls the API route directly. The web screen is in step 4.
- Step 3: update AC-6 of F-037 (`mcp-http.e2e.test.ts`) only at the header check: `WWW-Authenticate` starts with `Bearer`. Note this change in the PR description.
- Step 3: `pnpm check` must allow `mcp` to import `oauth`. If the import rules block it, add the rule in the same PR and state it clearly in the PR description.
- Step 4: `deploy.yml` adds `PUBLIC_ORIGIN` to Cloud Run's environment variables. Change nothing else in that file.
- Step 4: run `verify-flow` at 390px and 1280px for the "Cho phép" screen and `/ho-so` before opening the PR.
- Step 4: the guide adds the section "Nối Claude trên web": "Settings", "Connectors", "Add custom connector", paste `https://<máy chủ>/api/mcp`, "Connect", log in, "Cho phép". Keep the safety sentence from F-037 unchanged.
- Do not add new dependencies. Use Node's `node:crypto` and `fetch`.

## Edit boundaries

- May edit: the paths in "Build order", in their respective steps.
- Leave unchanged without approval: existing migrations, existing tables in `schema.prisma` (except the two new relations on `User`), `apps/api/src/modules/bookings/`, `apps/api/src/modules/matches/`, `apps/api/src/modules/venues/`, `apps/api/src/modules/access-tokens/` (except `mcp` calling it as in F-037), `apps/api/src/modules/auth/` except `throttle.service.ts`, `apps/api/src/modules/finance/`, `apps/mobile/`, `DESIGN.md`, `REVIEW.md`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Open redirect | Step 2 | `redirect_uri` matches the CIMD document exactly. Client errors never redirect. AC-5 |
| SSRF via `client_id` | Step 2 | Only hosts in `OAUTH_CIMD_HOSTS`, `https` only, no redirects followed, 5 seconds, 10 KB. AC-5 |
| Code theft or reuse | Step 3 | PKCE S256, 60-second code lifetime, single-use, bound to `client_id`, `redirect_uri`, `resource`. AC-9 |
| Refresh token leak | Step 3 | Rotation, reuse detection after 60 seconds revokes the whole connection, 30-day idle expiry and 90-day max lifetime. AC-12 |
| Token for another server | Step 3 | `resource` must equal `PUBLIC_ORIGIN/api/mcp`. AC-9, AC-13 |
| CSRF on "Cho phép" | Steps 2, 4 | `POST` with `SameSite=Lax` cookie, reject foreign `Origin`. Request bound to single-use `id`. AC-7 |
| Clickjacking on "Cho phép" screen | Step 4 | `serve-web.ts` sends `Content-Security-Policy: frame-ancestors 'none'` for `/ket-noi-ai/` routes. Step 4 adds `apps/api/src/serve-web.ts` to editable paths and a test |
| Token leak in logs | Steps 2, 3 | Do not log tokens, codes, or form bodies. AC-10 |
| Concurrency: two approvals, two code exchanges, two refreshes | Steps 2, 3 | Row locks and conditional `UPDATE`. AC-9, AC-12, AC-14 |
| Personal data (BR-29) | Steps 2, 4 | "Cho phép" screen lists `dataRead`. Question 4 of `HUMAN_DECISIONS.md` remains open |
| Schema: two new tables | Step 2 | Additive-only migration. Reviewer checks SQL. Strongest model and `rule-review` |
| Too many requests | Steps 2, 3 | IP counters in `AuthThrottle`. AC-15 |

## Assumptions

| Assumption | Why |
|---|---|
| CIMD only, no DCR | Claude supports CIMD. DCR makes the client table grow without bound. MCP spec ranks CIMD ahead of DCR |
| `OAUTH_CIMD_HOSTS` defaults to `claude.ai` only | Reduces SSRF and unknown clients. Add hosts via environment variable, no code needed |
| Authorization server lives in the API, same origin | Single deployment. Login reuses the session cookie |
| 1-hour access token, 30-day idle refresh, 90-day max connection | Short lifetimes per the plan ("Token bị lộ"). 90 days matches the longest PAT (BR-59) |
| Maximum 10 active connections | Each reconnect from Claude creates a connection. 10 is enough for a few devices and reconnects |
| "read" scope is always included. Users can uncheck "book" on the "Cho phép" screen | Minimum scope. Screen lets the user decide |
| `WWW-Authenticate` suggests `scope="read book"` | Claude requests scopes based on this header. Users can still uncheck "book" |
| Random string tokens stored as hashes, not JWT | Revocation takes effect immediately. No signing key management needed |
| Reusing an exchanged code only returns `invalid_grant`, does not revoke the connection | Codes live 60 seconds and are bound to PKCE, so a code thief cannot exchange it. Revoking would break the connection when Claude retries after a timeout |
| Reusing an old refresh token within 60 seconds after rotation does not revoke the connection | Claude may refresh concurrently or retry after a 30-second timeout |
| No `revocation_endpoint` route (RFC 7009) | Users revoke at `/ho-so`. Claude does not need it |

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| 10-connection limit, 1-hour access, 30-day refresh, 90-day max. Default: as stated (row 71) | You | none |
| Only accept `client_id` from `claude.ai`. Default: as stated (row 72) | You | none |
| Is the "Cho phép" screen sufficient for Law 91/2025 (question 4)? Default: 4 lines of `dataRead` | You, legal advisor | none |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete, with `rule-review` on steps 2 and 3.
- `docs/en/huong-dan/2026/11/2026-11-17-noi-ai-voi-monsport.md` has the section "Nối Claude trên web".
- `PROGRESS.md` names the owner step: add the connector on claude.ai with the live deployment and a real account.
- `PUBLIC_ORIGIN` in `deploy.yml` equals the address in the guide. The `resource` field in metadata on the live deployment equals `PUBLIC_ORIGIN/api/mcp`.
