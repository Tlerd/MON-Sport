---
style: ste80
lang: en
---

# Intake: MONSPORT V2

Status: proposed

Date: 2026-11-10. Planner wrote the draft. You have not approved it yet.

All decisions in the "Assumptions" section are agent defaults, pending your changes.

Source: the "Out of scope" table of `intake-monsport-v1.md` and `docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`.

V1 remains the source of truth for everything V2 does not change (ADR 0002). When you approve this file, the status changes to `accepted`.

## Outcome

Players join matches with control: the host chooses who enters the match. Venue owners book fixed weekly recurring slots without entering each session manually. Venue owners delegate work to staff without sharing passwords. Players choose matches by skill level and by other players' reputation.

The outcome is correct when V1 rules remain intact: no two overlapping bookings on a court (BR-1), and no match exceeds its slot count (BR-15). Build in waves W1 through W5. Each wave runs independently.

## V2 Scope

| Wave | Feature | Use case |
|---|---|---|
| W1 | Waitlist and host approval for joiners | UC-7 and UC-8 updated. UC-15 new |
| W2 | Fixed weekly recurring bookings | UC-16 |
| W3 | Staff accounts for venue owners | UC-17 |
| W4 | Player skill level | No separate use case. Rules in BR-53, brief F-029 (web) and F-039 (app) |
| W5 | Reputation score | UC-19 |
| W7 | MCP for AI court booking | UC-20 |

Status on 03/12/2026: W1 through W5 and W7 are complete on web (briefs F-028 through F-032, F-036 through F-038). The mobile app has W1 (F-035), W4 (F-039), W2 (F-040), and W3 (F-041). The app does not have W5 yet.

In-app payment (W6) is not in V2 until you approve it. See "Out of scope". MCP (W7) entered scope on 16/11/2026, see the "W7: MCP for AI court booking" section.

## New Terms

| Term | Meaning |
|---|---|
| Join mode | "Instant join" (like V1) or "Host approval". The host chooses when opening the match |
| Join request | A joiner requests a slot in a "Host approval" match. The request does not hold a slot |
| Waitlist | Join requests waiting for the host, ordered by submission time |

## W1: waitlist and host approval

### How it works

1. The host opens a match (UC-7) and chooses the join mode. The default is "Instant join", like V1.
2. "Instant join" match: a joiner enters immediately, like UC-8 of V1.
3. "Host approval" match: a joiner taps "Request to join". The system creates a "Pending approval" join request. The request does not hold a slot.
4. The host sees the match waitlist. The host taps "Approve" or "Reject" for each request (UC-15).
5. "Approve": if the match has an open slot, that person gets a slot and the request becomes "Approved". If the match is full, the system rejects it and shows "Match is full". The request stays "Pending approval".
6. "Reject": the request becomes "Rejected". That person cannot request to join this match again.
7. The requester can cancel their own "Pending approval" request, and request again later.
8. A person who already has a slot leaves the match like V1 (BR-18). When a slot opens, the host can approve another request.
9. A "Pending approval" request expires when the match is cancelled or starts (BR-52). Once expired, the host does not see the request and the requester does not see "Pending approval".
10. A "Host approval" match that is "Full" still accepts new requests. That is the waitlist.

### New rules (proposed)

| # | Rule |
|---|---|
| BR-49 | A match has one join mode: "Instant join" or "Host approval". The host chooses when opening the match and cannot change it afterward |
| BR-50 | A join request does not hold a slot. Only when the host approves does that person get a slot, and only if the match still has an open slot. Check and add the person under the same lock as BR-15 |
| BR-51 | A person rejected by the host cannot send another request to that match |
| BR-52 | A "Pending approval" request expires when the match is no longer "Open" or "Full", or when the start time has passed. A "Full" match does not expire requests. Every place that reads requests applies this same rule |

BR-33 through BR-48 are already in `business-rules.md` (Google login and OTP). New V2 rules start from BR-49.

BR-20 applies to requests: the host sees the requester's phone number.

### Notifications (updates UC-14)

| Event | Who receives |
|---|---|
| New join request | Host |
| Request is approved or rejected | Requester |

### Acceptance (intake level)

- Two hosts approve two people at the same time for the last slot: one person gets the slot, and the other receives "Match is full".
- V1 "Instant join" matches run as before. Existing UC-8 tests still pass.
- A rejected request cannot be sent again. A cancelled request can be sent again.
- The lobby shows the correct join mode for each match within 2 seconds after the match changes.

## W7: MCP for AI court booking

You approved starting on 16/11/2026: "Start porting the mobile app for W1, do the cleanup, if possible build MCP, run verify-flow." (`HUMAN_DECISIONS.md`, line 26; ADR 0008).

### Goal

A user's AI client calls MONSPORT features as MCP tools. The AI searches venues, views available hours, and sends booking requests on behalf of the user. The plan is in `docs/en/design/2026/11/2026-11-03-ke-hoach-mcp.md`.

### Actors

A logged-in user, through their AI client. The AI acts using that user's account and has the permissions of the user role. Venue owners, staff, and admins do not have tools yet (`HUMAN_DECISIONS.md`, line 27).

### How it works

1. The user connects their AI client to MONSPORT. There are two ways: personal access token (PAT, brief F-037) and OAuth (brief F-038). The project owner connected claude.ai using OAuth (user account) on 19/11/2026.
2. The AI calls tools: search venues, view available hours, send booking requests, view and cancel the user's bookings, view the lobby, open a match, join and leave a match (UC-20).
3. Each tool calls the same service as the web and app. Tools have no separate rules.
4. A booking request via AI has the status "Pending confirmation". The venue owner still confirms manually (UC-4).

### Rules

All V1 and V2 rules remain intact: BR-1, BR-6, BR-7, BR-9, BR-11, BR-12, BR-15, BR-20, BR-22. New rules: BR-58 limits the number of tool calls per user. BR-59 limits personal access tokens. BR-59 is an agent assumption on 17/11/2026, pending your changes (`HUMAN_DECISIONS.md`, line 69; brief F-037). BR-60 limits OAuth connections, which is an agent assumption, pending your changes (lines 71 and 72; brief F-038).

### Acceptance (intake level)

- A booking request via a tool returns the same result as `POST /api/bookings`: the same status, price, confirmation deadline, and errors.
- User A cannot view or edit user B's bookings or matches through a tool.
- Venue owners, staff, and admins have no tools.
- Tools do not return phone numbers or personal data of other users (BR-20).

## W2 through W5

These waves are complete. Briefs F-029 (W4), F-030 (W2), F-031 (W3), and F-032 (W5) record the details and finalized decisions. The table below keeps the initial direction.

| Wave | Direction | Decide before brief |
|---|---|---|
| W2 | The venue owner selects court, time, start date, and number of weeks. The system creates one booking per week, under the same `Court` lock (BR-6) | Overlapping session: skip that session and report it, or cancel the whole series |
| W3 | The venue owner creates staff accounts for their venue. Staff confirm requests and enter bookings. They cannot view revenue or edit prices | Can staff delete a booking |
| W4 | Players choose one of three levels when registering. The lobby filters matches by level | Number of levels and name of each level |
| W5 | The host scores people they played with. The score appears in the join request | Scoring rules and absence |

## New rules for W2 through W5 and W7

The full source is `business-rules.md`. This table summarizes them.

| # | Rule |
|---|---|
| BR-53 | The match skill level is the host's skill level. The lobby filters matches by the host's skill level. Hosts who have not selected a skill level appear only when no filter is active |
| BR-54 | A fixed recurring booking creates one booking per week under a `Court` lock. A session that overlaps an active booking is skipped and reported. Other sessions are still created. The price of each session is calculated at booking time (BR-6) |
| BR-55 | Staff work for one venue. Staff view and confirm requests, and enter phone-call bookings. Staff cannot cancel bookings, mark bookings as paid, view revenue, or edit prices. Staff see customer phone numbers for that venue (extends BR-20) |
| BR-56 | The host scores each person with a slot in the match, after the start time and within 7 days. Each person gets one score per match: from 1 to 5 stars, or Absent with no stars. Re-scoring updates the old score |
| BR-57 | The reputation score is the average star rating (one decimal place), number of starred ratings, and number of absences. Only the host of a Host approval match sees the requester's reputation score |
| BR-60 | A user has at most 10 active OAuth connections. An access token lives for 1 hour. A refresh token rotates on each use and expires after 30 days of non-use. A connection lives for at most 90 days. A user can revoke each connection individually |

## Assumptions

- All V1 rules remain intact. V2 only adds rules.
- BR-53 through BR-57 and BR-60 are agent assumptions, pending your changes. BR-60: 10 connections, 1-hour access token, 30-day unused refresh, 90-day maximum (`HUMAN_DECISIONS.md`, lines 71 and 72).
- The default join mode of a match is "Instant join". Existing hosts and existing matches do not change behavior.
- The join mode cannot change after the match is opened. Reason: changing the mode while people are on the waitlist creates extra states.
- A join request does not hold a slot. Reason: holding a slot for an unapproved request makes a match look full when it is not.
- A rejected person cannot request again. Reason: avoids repeated requests.
- A "Pending approval" request expires lazily when someone reads it, like `GET /api/bookings/mine`. Do not add a background job.
- The host sees the requester's phone number, per BR-20.

## Open items

| # | Item | Who answers |
|---|---|---|
| 1 | Approve the order of W1 through W5 | You |
| 2 | Can the host change the join mode after opening the match | You. Default: no |
| 3 | Does a "Host approval" match auto-approve people who have played with the host before | You. Default: no |
| 4 | The "Decide before brief" items of W2 through W5 | You |
| 5 | Tool call limits of BR-58 (60 calls and 10 write calls per minute) | You. Default: as in BR-58 |

## Out of scope

| Item | Reason |
|---|---|
| In-app payment (W6) | Needs an ADR, provider, and legal review. You approve before starting |
| GPS location of W7 | Not built yet, no brief yet. OAuth is done (brief F-038) and PAT is done (brief F-037) |
| MCP tools for venue owners and admins | `HUMAN_DECISIONS.md`, line 27. Default: no |
| Native Android and iOS apps (via store) | Same as V1. The mobile app is a PWA |
| Mobile app for W5 (reputation score) | No brief yet. The app already has W1 (F-035), W4 (F-039), W2 (F-040), and W3 (F-041) |
