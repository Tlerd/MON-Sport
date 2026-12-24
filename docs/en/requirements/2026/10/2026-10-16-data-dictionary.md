---
ba_doc: data-dictionary
style: ste80
lang: en
req_keyword: must
---

# Data Dictionary

Source: `intake-monsport-v1.md` (Data section), `business-rules.md`, `use-cases.md`. Table names and field names are the ones used in code, per `AGENTS.md`. The ERD and state diagrams are in `models.md`.

| Data Element | Description | Composition or Data Type | Length | Values |
|---|---|---|---|---|
| AccessToken | A personal access token for an AI client to call MCP tools using the user's account. Only the hash is stored | id + userId + name + scope + prefix + tokenHash + expiresAt + (lastUsedAt) + (revokedAt) + createdAt | — | BR-59, brief F-037. At most 5 active tokens per user |
| AccessToken.expiresAt | When the token expires | timestamptz(3) | — | `createdAt` plus 30 or 90 days |
| AccessToken.lastUsedAt | Last time the token was used | timestamptz(3) | — | Written at most once every 60 seconds. Null when unused |
| AccessToken.name | Name given by the user for the token | text | 1–50 characters | — |
| AccessToken.prefix | Prefix of the token for display | text | 12 | First 12 characters of the token |
| AccessToken.revokedAt | When the user revoked the token | timestamptz(3) | — | Null when the token has not been revoked |
| AccessToken.scope | Scope of the token | enum | — | READ · BOOK |
| AccessToken.tokenHash | Hash of the token | text | 64 | SHA-256 hex, 64 characters. Unique. The token is not stored |
| AccessToken.userId | User who owns the token | id of User | 36 | — |
| AuthThrottle | A counter of login or registration attempts, or MCP calls, within a time window (BR-30, BR-58) | key + count + windowStart | — | Shared across all API instances. A row older than 1 day is deleted the next time a counter opens a new window (brief F-006) |
| AuthThrottle.count | Number of attempts in the window | integer | ≥ 1 | — |
| AuthThrottle.key | Counter name and HMAC-SHA256 of the phone number, IP, or `userId` (`mcp-call`, `mcp-write` counters, BR-58) | text | ≤ 100 | Unique. Contains no readable phone number or IP |
| AuthThrottle.windowStart | When the window starts | timestamptz(3) | — | — |
| Booking | A time slot on a court | id + courtId + startAt + endAt + status + source + createdById + (customerName) + (customerPhone) + priceTotal + paidAtVenue + (confirmDeadline) + (confirmedAt) + (cancelledAt) + (seriesId) + createdAt | — | `CHECK (endAt > startAt)`. Two `PENDING` or `CONFIRMED` bookings on the same `courtId` do not overlap in `[startAt, endAt)` (BR-1) |
| Booking.cancelledAt | When the booking was cancelled | timestamptz(3) | — | Present when `status` = `CANCELLED` |
| Booking.confirmDeadline | Confirmation deadline | timestamptz(3) | — | Per BR-7. Present when `source` = `APP` |
| Booking.confirmedAt | When the venue owner confirmed | timestamptz(3) | — | Present when `status` = `CONFIRMED` |
| Booking.courtId | Court of the booking | id of Court | 36 | — |
| Booking.createdById | Creator of the booking: the booker, or the venue owner for a phone customer | id of User | 36 | — |
| Booking.customerName | Name of the phone customer | text | 1–100 characters | Only when `source` = `PHONE` |
| Booking.customerPhone | Phone number of the phone customer | phone | 10 | Only when `source` = `PHONE` |
| Booking.endAt | End time | timestamptz(3) | — | On the 30-minute grid. At least 1 hour after `startAt` (BR-2, BR-3) |
| Booking.paidAtVenue | Venue owner collected payment at the venue | boolean | — | Default `false` (BR-21) |
| Booking.priceTotal | Booking price calculated at booking time | money | — | Per BR-5. Unchanged after creation (BR-6) |
| Booking.seriesId | Weekly recurring booking series | uuid | 36 | Nullable. Indexed (BR-54, brief F-030) |
| Booking.source | Where the booking came from | BookingSource | — | — |
| Booking.startAt | Start time | timestamptz(3) | — | On the 30-minute grid (BR-2) |
| Booking.status | Booking status | BookingStatus | — | Default `PENDING` when `source` = `APP`, `CONFIRMED` when `source` = `PHONE` (BR-10) |
| BookingSource | Source of the booking | enum | — | `APP` (submitted by user in the app) · `PHONE` (entered by venue owner for a phone customer) |
| BookingStatus | Status of the booking | enum | — | `PENDING` Pending confirmation · `CONFIRMED` Confirmed · `REJECTED` Rejected · `EXPIRED` Expired · `CANCELLED` Cancelled |
| Court | A court in a venue | id + venueId + name + sport + priceNormal + pricePeak | — | — |
| Court.name | Court name | text | 1–50 characters | Unique within a venue |
| Court.priceNormal | Hourly price, normal hours | money | — | Greater than 0, at most 10.000.000 (brief F-003) |
| Court.pricePeak | Hourly price, peak hours | money | — | Greater than 0, at most 10.000.000 (BR-4, brief F-003) |
| Court.sport | Sport of the court | Sport | — | — |
| Court.venueId | Venue containing the court | id of Venue | 36 | — |
| createdAt | When the record was created | timestamptz(3) | — | Written by the system |
| DevOtpOutbox | Outbox storing OTP codes when running in the dev environment (brief F-004) | id + phone + code + createdAt | — | Used only when `OTP_PROVIDER` = `dev`. Empty table on production (AC-34) |
| DevOtpOutbox.code | OTP code | char(6) | 6 | 6 digits |
| DevOtpOutbox.createdAt | When the code was created | timestamptz(3) | — | Written by the system |
| DevOtpOutbox.id | Key of the record | uuid | 36 | Generated by the system |
| DevOtpOutbox.phone | Phone number receiving the code | phone | 10 | — |
| id | Key of a record | uuid | 36 | Generated by the system |
| JoinMode | Match join mode (BR-49) | enum | — | `INSTANT` Instant join (default) · `APPROVAL` Host approval |
| Match | A match in the lobby | id + bookingId + hostId + sport + capacity + pricePerSlot + status + joinedCount + joinMode + createdAt | — | — |
| Match.bookingId | Booking of the match | id of Booking | 36 | Unique (BR-13) |
| Match.capacity | Number of slots, including the host | integer | — | 2–30 |
| Match.hostId | Host of the match | id of User | 36 | Equal to `Booking.createdById` (BR-13) |
| Match.joinedCount | Number of people currently in a slot | integer | — | 0 to `capacity`. Equal to the count of `ACTIVE` MatchPlayer records |
| Match.joinMode | Match join mode. Chosen by the host when opening the match and unchanged afterward (BR-49) | JoinMode | — | Default `INSTANT` |
| Match.pricePerSlot | Price per slot, for display only | money | — | 0 or more |
| Match.sport | Sport of the match | Sport | — | Equal to `Court.sport` of the court |
| Match.status | Match status | MatchStatus | — | Default `OPEN` |
| MatchPlayer | A person in a match | matchId + userId + status + joinedAt + (leftAt) | — | Unique on (`matchId`, `userId`). Rejoining updates the existing row. Cancelling a request deletes the `PENDING` row |
| MatchPlayer.joinedAt | When the player last joined the match, or last sent a request when `status` is `PENDING` | timestamptz(3) | — | Approving a request sets `status` to `ACTIVE` and `joinedAt` to the approval time. If the requester cancels the request, the `PENDING` row is deleted |
| MatchPlayer.leftAt | When the player left the match | timestamptz(3) | — | Present when `status` = `LEFT` |
| MatchPlayer.matchId | Match | id of Match | 36 | — |
| MatchPlayer.status | The person's status in the match: in a slot, left, pending approval, or rejected | MatchPlayerStatus | — | — |
| MatchPlayer.userId | Person in the match | id of User | 36 | — |
| MatchPlayerStatus | Status of a person in a match | enum | — | `ACTIVE` in a slot · `LEFT` left · `PENDING` Pending approval (no slot yet, BR-50) · `REJECTED` Rejected (BR-51) |
| MatchStatus | Status of a match | enum | — | `OPEN` Open · `FULL` Full · `CANCELLED` Cancelled · `FINISHED` Finished |
| money | Monetary amount | integer | — | Unit VND, integer (BR-25) |
| Notification | An in-app notification | id + userId + type + bookingId + (matchId) + (readAt) + (pushedAt) + createdAt | — | — |
| Notification.bookingId | Booking of the event | id of Booking | 36 | — |
| Notification.matchId | Match of the event | id of Match | 36 | Present when `type` = `MATCH_CANCELLED` |
| Notification.pushedAt | When an API instance claimed sending Web Push for this notification | timestamptz(3) | — | Null when not sent yet. Rows existing before F-014 carry the value of `createdAt` |
| Notification.readAt | When the recipient read it | timestamptz(3) | — | — |
| Notification.type | Event type | NotificationType | — | — |
| Notification.userId | Recipient | id of User | 36 | — |
| NotificationType | Notification type | enum | — | `BOOKING_REQUESTED` · `BOOKING_CONFIRMED` · `BOOKING_REJECTED` · `MATCH_CANCELLED` · `MATCH_JOIN_REQUESTED` · `MATCH_JOIN_APPROVED` · `MATCH_JOIN_REJECTED` |
| OAuthConnection | A connection between an AI client and a user account via OAuth. Only token hashes are stored | id + userId + clientId + clientName + scope + accessTokenHash + accessExpiresAt + (refreshTokenHash) + (previousRefreshTokenHash) + (refreshRotatedAt) + (refreshExpiresAt) + (lastUsedAt) + (revokedAt) + createdAt | — | BR-60, brief F-038. At most 10 active connections per user |
| OAuthConnection.accessExpiresAt | When the access token expires | timestamptz(3) | — | Issued time plus 1 hour |
| OAuthConnection.accessTokenHash | Hash of the access token | text | 64 | SHA-256 hex. Unique. The token is not stored |
| OAuthConnection.clientId | URL of the client's CIMD document | text | ≤ 500 | — |
| OAuthConnection.clientName | Name of the client for display | text | 1–100 characters | Taken from the CIMD document |
| OAuthConnection.lastUsedAt | Last time the access token was used | timestamptz(3) | — | Null when unused |
| OAuthConnection.previousRefreshTokenHash | Hash of the immediately preceding refresh token | text | 64 | SHA-256 hex. Unique. Used to detect reuse after rotation |
| OAuthConnection.refreshExpiresAt | When the refresh token expires | timestamptz(3) | — | 30 days after last use. Null when there is no refresh token |
| OAuthConnection.refreshRotatedAt | When the refresh token was last rotated | timestamptz(3) | — | Null when not yet rotated |
| OAuthConnection.refreshTokenHash | Hash of the refresh token | text | 64 | SHA-256 hex. Unique. Null when `offline_access` is absent |
| OAuthConnection.revokedAt | When the connection was revoked | timestamptz(3) | — | Null when not revoked |
| OAuthConnection.scope | Scope of the connection | enum | — | READ · BOOK |
| OAuthConnection.userId | User who owns the connection | id of User | 36 | — |
| OAuthRequest | An authorization request from an AI client, and the code it receives after the user clicks "Allow" | id + clientId + clientName + redirectUri + codeChallenge + scope + (state) + resource + expiresAt + (userId) + (grantedScope) + (codeHash) + (codeExpiresAt) + (codeUsedAt) + (deniedAt) + (connectionId) + createdAt | — | Brief F-038. Expires after 10 minutes. Rows that are expired and older than 1 day are deleted at the next `authorize` call |
| OAuthRequest.clientId | URL of the client's CIMD document | text | ≤ 500 | — |
| OAuthRequest.clientName | Name of the client | text | 1–100 characters | — |
| OAuthRequest.codeChallenge | PKCE value | text | 43 | base64url of SHA-256, 43 characters |
| OAuthRequest.codeExpiresAt | When the code expires | timestamptz(3) | — | Approval time plus 60 seconds |
| OAuthRequest.codeHash | Hash of the code | text | 64 | SHA-256 hex. Unique. The code is not stored |
| OAuthRequest.codeUsedAt | When the code was exchanged for a token | timestamptz(3) | — | Null when not exchanged |
| OAuthRequest.connectionId | Connection created from this code | id of OAuthConnection | 36 | Unique. Null when the code has not been exchanged |
| OAuthRequest.deniedAt | When the user denied | timestamptz(3) | — | Null when not denied |
| OAuthRequest.expiresAt | When the request expires | timestamptz(3) | — | `createdAt` plus 10 minutes |
| OAuthRequest.grantedScope | Scope allowed by the user | text | ≤ 100 | `read`, `book`, `offline_access`, space-separated |
| OAuthRequest.redirectUri | Redirect URI matched against the CIMD document | text | ≤ 500 | — |
| OAuthRequest.resource | Resource for which the client requests a token | text | ≤ 500 | `PUBLIC_ORIGIN/api/mcp` |
| OAuthRequest.scope | Scope requested by the client | text | ≤ 100 | `read`, `book`, `offline_access`, space-separated |
| OAuthRequest.state | `state` value of the client | text | ≤ 500 | Null when the client does not send it |
| OAuthRequest.userId | User who approved the request | id of User | 36 | Null when not yet approved |
| phone | Vietnamese phone number | text | 10 | 10 digits, starting with `0` |
| PhoneOtp | An OTP code awaiting phone number verification (brief F-004) | phoneKey + purpose + codeHash + attempts + sentAt + expiresAt | — | Primary key (`phoneKey`, `purpose`). Index on `expiresAt` for O10 |
| PhoneOtp.attempts | Number of wrong attempts | integer | — | 0–5 |
| PhoneOtp.codeHash | HMAC-SHA256 hash of the phone number and code | char(64) | 64 | The code is not stored in readable form (O2) |
| PhoneOtp.expiresAt | When the code expires | timestamptz(3) | — | 5 minutes after `sentAt` |
| PhoneOtp.phoneKey | keyedDigest(phone) like AuthThrottle, does not store the number | varchar(64) | 64 | — |
| PhoneOtp.purpose | Purpose for creating the code | varchar(30) | ≤ 30 | `google_signup` · `google_verify` |
| PhoneOtp.sentAt | When the code was sent | timestamptz(3) | — | — |
| PlayerRating | A rating by the host for a player in the match (BR-56, brief F-032) | matchId + raterId + playerId + (stars) + noShow + createdAt + updatedAt | — | Primary key (`matchId`, `playerId`). Index on `playerId`. CHECK (`stars` from 1 to 5, or `noShow` without stars) |
| PlayerRating.createdAt | When the rating was created | timestamptz(3) | — | Written by the system |
| PlayerRating.matchId | Match being rated | id of Match | 36 | Foreign key to Match |
| PlayerRating.noShow | Marks that the player was absent and did not show up at the court | boolean | — | When `true`, `stars` is null |
| PlayerRating.playerId | Player being rated | id of User | 36 | Foreign key to User. A user with an `ACTIVE` slot in the match |
| PlayerRating.raterId | Host who gives the rating | id of User | 36 | Foreign key to User. Host of the match |
| PlayerRating.stars | Number of rating stars | integer | — | 1–5 when `noShow` = `false`. Null when `noShow` = `true` |
| PlayerRating.updatedAt | When the rating was last updated | timestamptz(3) | — | Written by the system when the host edits the rating |
| PushSubscription | A device receiving Web Push | id + userId + endpoint + p256dh + auth + createdAt | — | — |
| PushSubscription.auth | Web Push authentication key | text | ≤ 100 | — |
| PushSubscription.endpoint | Browser push endpoint | text | ≤ 2048 | Unique |
| PushSubscription.p256dh | Web Push public key | text | ≤ 200 | — |
| PushSubscription.userId | Owner of the device | id of User | 36 | — |
| Role | Account role | enum | — | `ADMIN` · `OWNER` (venue owner) · `STAFF` (staff) · `USER` (user) |
| SkillLevel | Skill level of the player (brief F-029) | enum | — | `BEGINNER` Beginner · `INTERMEDIATE` Intermediate · `ADVANCED` Advanced |
| Sport | Sport | enum | — | `FOOTBALL` football · `BADMINTON` badminton |
| timestamptz(3) | Point in time | timestamp with time zone, milliseconds | — | Stored in UTC. Displayed in `Asia/Ho_Chi_Minh` (BR-27) |
| User | An account | id + name + phone + (passwordHash) + role + (googleSub) + (email) + (phoneVerifiedAt) + (lockedAt) + (deletedAt) + (consentAt) + (consentVersion) + (skillLevel) + (sessionsValidFrom) + (staffVenueId) + createdAt | — | — |
| User.consentAt | When the user agreed to the personal data protection notice, at registration or via `POST /api/auth/consent` | timestamptz(3) | — | Present when the user self-registers or re-consents. Null for accounts created by admin or venue owner. Seed writes it at seed time for all accounts except admin, so test flows on sample data do not hit the consent screen (brief F-003, F-044) |
| User.consentVersion | Version code of the document (`LEGAL_DOCS_VERSION`) that the user agreed to at `consentAt` | varchar(20) | ≤ 20 | Null when no versioned document has been agreed to. If different from `LEGAL_DOCS_VERSION`, `SessionUser.consentRequired` is true, except for admin (brief F-044) |
| User.deletedAt | When the user deleted the account | timestamptz(3) | — | When present, `name` and `phone` have been replaced (BR-26) |
| User.email | Email retrieved from Google when `email_verified` = true | varchar(254) | ≤ 254 | Nullable. Used for display only (brief F-004) |
| User.googleSub | User identifier from Google (sub) | varchar(255) | ≤ 255 | Unique, nullable. Identifies the Google account (brief F-004) |
| User.lockedAt | When admin locked the account | timestamptz(3) | — | When present, the account cannot log in (BR-28) |
| User.name | Display name | text | 1–100 characters | — |
| User.passwordHash | Argon2 hash of the password | text | ≤ 200 | Never returned via API. Nullable for Google-only accounts (brief F-004) |
| User.phone | Login phone number | phone | 10 | Unique (BR-24) |
| User.phoneVerifiedAt | When the phone number was verified by OTP | timestamptz(3) | — | Nullable. Null for legacy accounts and for Google accounts registered while `OTP_PROVIDER` is unset or blank (brief F-004, BR-34) |
| User.role | Role | Role | — | Default `USER` |
| User.sessionsValidFrom | Sessions created before this time are no longer valid | timestamptz(3) | — | When admin unlocks an account, set to the unlock time (BR-32). Null means no limit (brief F-006) |
| User.skillLevel | Player skill level chosen when registering on the web | SkillLevel | — | Nullable. Null for app, Google, admin, and seed accounts (brief F-029) |
| User.staffVenueId | Venue where the staff member works | id of Venue | 36 | Nullable. Present only when role = STAFF (brief F-031) |
| Venue | A venue | id + ownerId + name + address + phone + opensAt + closesAt | — | — |
| Venue.address | Address | text | 1–200 characters | — |
| Venue.closesAt | Closing time, in minutes from 00:00 | integer | — | 30–1440, multiple of 30. Greater than `opensAt` |
| Venue.name | Venue name | text | 1–100 characters | — |
| Venue.opensAt | Opening time, in minutes from 00:00 | integer | — | 0–1410, multiple of 30 |
| Venue.ownerId | Venue owner of the venue | id of User | 36 | `User.role` = `OWNER` |
| Venue.phone | Phone number for the Call venue owner button | phone | 10 | — |

## Assumptions

- Each venue has one opening time and one closing time for all days. Venues do not stay open past midnight.
- Prices are set per court, because football courts and badminton courts have different prices.
- The number of slots in a match is from 2 to 30.
