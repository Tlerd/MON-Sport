---
ba_doc: models
style: ste80
lang: en
req_keyword: must
---

# System models

This document collects the visual models for the first version of the MONSPORT system. The data comes from `intake-monsport-v1.md`, `use-cases.md`, `business-rules.md`, and `data-dictionary.md`.

## Context diagram

The context diagram shows the boundary of the MONSPORT system and the information flows with external actors (see Figure 1).

```mermaid
flowchart LR
    NguoiDung[User / Host]
    ChuSan[Venue owner]
    Admin[Admin]
    PushService[Web Push browser]
    MS((MONSPORT))
    NguoiDung -- booking request, open match, join match --> MS
    MS -- available hours, lobby --> NguoiDung
    ChuSan -- confirm booking, edit prices --> MS
    MS -- request list, revenue --> ChuSan
    Admin -- accounts, venues, courts --> MS
    MS -- site-wide metrics --> Admin
    MS -- events to notify --> PushService
    PushService -- instant notifications --> NguoiDung
    PushService -- instant notifications --> ChuSan
```

Figure 1. Context diagram of the first version of MONSPORT

Legend: circle = system. Rectangle = external actor. Arrow = data flow.

## Use case diagram

The system serves users, venue owners, and admins, and has a group of automated tasks. The diagram is split into two parts for clarity (see Figure 2 and Figure 3).

```mermaid
flowchart LR
    Khach([Unauthenticated user])
    NguoiDung([User])
    ChuSan([Venue owner])
    Admin([Admin])
    subgraph MS1[MONSPORT: Booking and administration]
        UC1(UC-1 Register and log in)
        UC2(UC-2 Select court and view available hours)
        UC3(UC-3 Send booking request)
        UC4(UC-4 Confirm or reject booking)
        UC5(UC-5 Enter booking from phone-call customer)
        UC6(UC-6 View and cancel booking)
        UC10(UC-10 Manage accounts and venues)
        UC11(UC-11 Edit prices and opening hours)
    end
    NguoiDung --- UC1
    Khach --- UC2
    NguoiDung --- UC2
    NguoiDung --- UC3
    NguoiDung --- UC6
    ChuSan --- UC1
    ChuSan --- UC4
    ChuSan --- UC5
    ChuSan --- UC11
    Admin --- UC1
    Admin --- UC10
    Admin --- UC11
```

Figure 2. Use case diagram: booking and administration

Legend: ellipse = user role. Rounded box = use case. Rectangle = system boundary.

```mermaid
flowchart LR
    NguoiDung([User])
    Host([Host])
    NguoiGhep([Joiner])
    ChuSan([Venue owner])
    Admin([Admin])
    HeThong([System])
    subgraph MS2[MONSPORT: Matchmaking and reporting]
        UC7(UC-7 Open match)
        UC8(UC-8 Join and leave match)
        UC9(UC-9 Cancel match)
        UC12(UC-12 View financial dashboard)
        UC13(UC-13 View site-wide dashboard)
        UC14(UC-14 Send notifications)
    end
    Host --- UC7
    Host --- UC9
    NguoiGhep --- UC8
    ChuSan --- UC12
    Admin --- UC13
    HeThong --- UC14
    UC14 --- ChuSan
    UC14 --- NguoiDung
    UC14 --- Host
    UC14 --- NguoiGhep
```

Figure 3. Use case diagram: matchmaking and reporting

Legend: Host and Joiner are roles of User. Ellipse = user role. Rounded box = use case. Rectangle = system boundary.

## Business processes

### Court booking and booking confirmation process

The court booking process runs between the user, the system, and the venue owner (see Figure 4). The system locks the court immediately to prevent two people from booking the same hour (BR-1).

```mermaid
flowchart TB
    subgraph P[User]
        p1[Select court and time slot] --> p2[Send booking request]
        p3[Receive confirmation notification]
        p4[Receive rejection notification]
    end
    subgraph S[MONSPORT System]
        s0{Valid hour and confirmation deadline not passed?}
        s0x[Reject request: BR-2, BR-3, BR-9]
        s1{Time slot available?}
        s2[Create Pending booking]
        s3[Report overlapping hour error]
        s4{Confirmation deadline passed?}
        s5[Transition to Expired]
        s8[Cancel booking's match, if any: BR-16]
        s6a{Confirmation deadline not passed?}
        s6[Transition to Confirmed]
        s7[Transition to Rejected]
    end
    subgraph O[Venue owner]
        o1[View pending list]
        o2{Confirm or reject?}
    end
    p2 --> s0
    s0 -- Yes --> s1
    s0 -- No --> s0x
    s1 -- Yes --> s2 --> o1
    s1 -- No --> s3
    o1 --> o2
    o2 -- Confirm --> s6a
    s6a -- Within deadline --> s6 --> p3
    s6a -- Expired --> s5
    o2 -- Reject --> s7 --> p4
    s7 --> s8
    s2 --> s4
    s4 -- Past deadline --> s5
    s5 --> s8
```

Figure 4. Swimlane diagram: court booking and booking confirmation process

Legend: large frame = participating role. Rectangle = action step. Diamond = branching decision.

### Opening a match and matchmaking process

A host with a valid booking can open a match to find joiners in the lobby (see Figure 5). A joiner enters directly without host approval.

```mermaid
flowchart TB
    subgraph H[Host]
        h1[Select own booking] --> h2[Enter slot count and price]
        h3[Cancel match when unavailable]
        h3a{Confirmed booking under 6 hours left?}
        h3x[Reject: host calls venue owner, BR-11]
    end
    subgraph S[MONSPORT System]
        s1[Create Open match with 1 slot for host]
        s2[Push lobby update via SSE]
        s3{Enough slots filled?}
        s4[Transition to Full]
        s5[Transition back to Open if match is Full]
        s3a{Slots remaining?}
        s6[Transition to Cancelled and cancel booking]
    end
    subgraph G[Joiner]
        g1[Filter lobby] --> g2[Tap confirm to join match]
        g3[Leave match]
        g3a{Before start time?}
        g3x[Reject: BR-18]
        g2x[Report match is full]
    end
    h2 --> s1 --> s2
    s2 --> g1
    g2 --> s3a
    s3a -- No slots left --> g2x
    s3a -- Available --> s3
    s3 -- Enough --> s4
    g3 --> g3a
    g3a -- True --> s5
    g3a -- False --> g3x
    h3 --> h3a
    h3a -- No --> s6
    h3a -- Yes --> h3x
```

Figure 5. Swimlane diagram: opening a match and matchmaking process

Legend: large frame = participating role. Rectangle = action step. Diamond = branching decision.

## Entity relationship diagram

The database consists of eight main entities for court booking, matchmaking, and notifications (see Figure 6). The `AuthThrottle` table stands alone and has no relation to any table.

```mermaid
erDiagram
    User ||--o{ Venue : "manages"
    Venue ||--o{ Court : "has"
    Court ||--o{ Booking : "has"
    User ||--o{ Booking : "creates"
    Booking ||--o| Match : "has at most one"
    User ||--o{ Match : "is host of"
    Match ||--|{ MatchPlayer : "includes"
    User ||--o{ MatchPlayer : "joins"
    User ||--o{ Notification : "receives"
    Booking ||--o{ Notification : "triggers"
    Match |o--o{ Notification : "relates to"
    User ||--o{ PushSubscription : "subscribes"
```

Figure 6. Relationships between data tables

Legend: shows 1-1 and 1-n relationships between tables. Column details are in the Data Dictionary.

## State lifecycles

### Booking states

A booking transitions between five states during its lifecycle (see Figure 7). Only `PENDING` and `CONFIRMED` states hold the time slot on the court (BR-1).

```mermaid
stateDiagram-v2
    [*] --> PENDING : user sends request (UC-3)
    [*] --> CONFIRMED : venue owner enters booking (UC-5)
    PENDING --> CONFIRMED : venue owner confirms (UC-4)
    PENDING --> REJECTED : venue owner rejects (UC-4)
    PENDING --> EXPIRED : confirmation deadline passed (BR-8)
    PENDING --> CANCELLED : booker cancels before start time (BR-12)
    CONFIRMED --> CANCELLED : booker cancels with 6 hours or more left (BR-11)
    REJECTED --> [*]
    EXPIRED --> [*]
    CANCELLED --> [*]
```

Figure 7. Booking state lifecycle

Legend: rounded box = state. Labeled arrow = action or condition that causes state transition.

Booking state transition table:

| Current state | PENDING | CONFIRMED | REJECTED | EXPIRED | CANCELLED |
|---|---|---|---|---|---|
| **Pending (PENDING)** | — | Venue owner confirms (UC-4) | Venue owner rejects (UC-4) | Confirmation deadline passed (BR-8) | Booker cancels (BR-12) |
| **Confirmed (CONFIRMED)** | — | — | — | — | Cancelled with 6 hours or more left (BR-11) |
| **Rejected (REJECTED)** | — | — | — | — | — |
| **Expired (EXPIRED)** | — | — | — | — | — |
| **Cancelled (CANCELLED)** | — | — | — | — | — |

### Match states

A match in the lobby transitions between four states based on slot count and time (see Figure 8).

```mermaid
stateDiagram-v2
    [*] --> OPEN : host opens match (UC-7)
    OPEN --> FULL : slots filled (BR-15)
    FULL --> OPEN : player leaves match (BR-15)
    OPEN --> CANCELLED : host cancels match (BR-17), booking rejected or expired (BR-16), booker cancels booking (UC-6)
    FULL --> CANCELLED : host cancels match (BR-17), booking rejected or expired (BR-16), booker cancels booking (UC-6)
    OPEN --> FINISHED : past end time (BR-19)
    FULL --> FINISHED : past end time (BR-19)
    CANCELLED --> [*]
    FINISHED --> [*]
```

Figure 8. Match state lifecycle

Legend: rounded box = state. Labeled arrow = cause of state transition.

Match state transition table:

| Current state | OPEN | FULL | CANCELLED | FINISHED |
|---|---|---|---|---|
| **Open (OPEN)** | — | Players fill all slots (BR-15) | Host cancels match (BR-17), booking rejected or expired (BR-16), booker cancels booking (UC-6) | Past end time (BR-19) |
| **Full (FULL)** | Player leaves match (BR-15) | — | Host cancels match (BR-17), booking rejected or expired (BR-16), booker cancels booking (UC-6) | Past end time (BR-19) |
| **Cancelled (CANCELLED)** | — | — | — | — |
| **Finished (FINISHED)** | — | — | — | — |

## Decision tree for booking cancellation

When a user wants to cancel a booking, the system checks the state and remaining time (see Figure 9). Rules BR-11 and BR-12 determine whether the booking can be self-cancelled or requires calling the venue owner.

```mermaid
flowchart TD
    A{Booking state?}
    A -- PENDING --> P{Before start time?}
    P -- True --> B[Cancel immediately in app, BR-12]
    P -- False --> D
    A -- CONFIRMED --> C{At least 6 hours before start time?}
    A -- Other state --> D[Cannot cancel]
    C -- True --> E[Cancel immediately in app, BR-11]
    C -- False --> F[Report error: user must call venue owner]
```

Figure 9. Decision tree: handling booking cancellation request

Legend: diamond = branching condition. Rectangle = system processing result.

## CRUD matrix

The CRUD matrix links use cases to database entities. The `PushSubscription` column is only read and deleted by UC-14. No use case creates this table yet. Transitioning a booking to "Expired" (BR-8) does not belong to any use case. That process writes to `Booking` and `Match` the same way as UC-4 rejection.

| Use case | User | Venue | Court | Booking | Match | MatchPlayer | Notification | PushSubscription |
|---|---|---|---|---|---|---|---|---|
| **UC-1 Register and log in** | C, R | — | — | — | — | — | — | — |
| **UC-2 Select court and view available hours** | — | R | R | R | — | — | — | — |
| **UC-3 Send booking request** | R | R | R | C | — | — | C | — |
| **UC-4 Confirm or reject booking** | R | R | R | R, U | U | R | C | — |
| **UC-5 Enter booking from phone-call customer** | R | R | R | C, R | — | — | — | — |
| **UC-6 View and cancel booking** | R | R | R | R, U | U | R | C | — |
| **UC-7 Open match** | R | — | — | R | C | C | — | — |
| **UC-8 Join and leave match** | R | — | — | R | R, U | C, U | — | — |
| **UC-9 Cancel match** | R | — | — | R, U | U | R | C | — |
| **UC-10 Manage accounts and venues** | C, R, U | C, R, U | C, R, U | — | — | — | — | — |
| **UC-11 Edit prices and opening hours** | R | R, U | R, U | — | — | — | — | — |
| **UC-12 View financial dashboard** | R | R | R | R, U | — | — | — | — |
| **UC-13 View site-wide dashboard** | R | R | R | R | R | — | — | — |
| **UC-14 Send notifications** | R | — | — | R | R | R | C, R | R, D |
