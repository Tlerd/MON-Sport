---
style: ste80
lang: en
---

# Intake: MONSPORT v1

Status: accepted
Date: 2026-10-16. You approved this version and the assumptions on the same day.
Changed: 2026-10-23. You approved ADR 0006 (mobile app is a PWA) and F-004 (Google login, phone number verification by OTP, Zalo login). The assumptions marked "pending your confirmation" are not yet approved.
Source: interview using the `ba-intake` skill, 4 question rounds and 1 proposal round, on 2026-10-16. Old documents (a technical specification and brief F-001, deleted since) were used only to suggest questions.

## Outcome

Users book courts in the app, and venue owners confirm manually. The app does not collect payments yet. Hosts open matches in the lobby, and others tap confirm to join a match. Venue owners view financial and court-hour metrics. Admins view site-wide metrics. The outcome is correct when a court never has two overlapping bookings, and the metrics match real bookings.

The first version pilots at 3 venues. The pilot version will become the production version, so code, tests, and data follow production standards.

## Terms

| Term | Meaning |
|---|---|
| Venue | A court business facility. A venue has multiple courts |
| Court | A separate bookable unit within a venue |
| Booking | A time slot on a court |
| Match | A lobby room that a host opens on a booking |
| Host | A user who opens a match |
| Joiner | A user who joins another host's match |

## Users

| Group | What they do | What they decide |
|---|---|---|
| Admin | Owner of the website. Creates venue owner accounts, creates venues and courts, views site-wide metrics | Locks accounts |
| Venue owner | Confirms or rejects booking requests, enters bookings from phone-call customers, views financial metrics | Which bookings are confirmed |
| User | Books courts, opens matches, joins matches | — |

A user can be a booker, a host, and a joiner at the same time. A venue owner account manages one or more venues.

## Use cases

Ordered by value.

| # | Group | Use case |
|---|---|---|
| UC-1 | User | Registers and logs in with phone number and password, with Google, or with Zalo |
| UC-2 | User | Selects a venue, selects a court, views available hours. Searching by court name opens the page of the venue that contains that court |
| UC-3 | User | Sends a booking request |
| UC-4 | Venue owner | Confirms or rejects a booking request |
| UC-5 | Venue owner | Enters a booking from a phone-call customer |
| UC-6 | User | Views request status, cancels a booking, views booking history |
| UC-7 | Host | Opens a match in the lobby on one of their own bookings |
| UC-8 | Joiner | Views the lobby, filters by sport and date, views match details, joins a match, leaves a match, views matches they have joined |
| UC-9 | Host | Cancels a match |
| UC-10 | Admin | Creates venue owner accounts, creates and edits venues and courts, locks accounts |
| UC-11 | Venue owner | Edits prices and opening hours |
| UC-12 | Venue owner | Views financial dashboard (proposal M1) |
| UC-13 | Admin | Views site-wide dashboard (proposal M2) |
| UC-14 | All groups | Receives instant notifications (proposal M3) |

### UC-2: select a court

- The booking page shows the notice: "The app just launched. Please call the venue owner and check the details carefully before booking."
- Each available hour has a **Call venue owner** button.

### UC-7, UC-8: lobby

The lobby works like the lichess.com lobby.

1. The host sends a booking request (UC-3).
2. The host opens a match on that request, even when the venue owner has not confirmed yet. The match includes the sport, number of slots, and price per slot.
3. The match clearly shows whether the venue owner has "confirmed" or "unconfirmed".
4. A joiner taps confirm and enters the match immediately. The host does not approve.
5. The lobby updates automatically within 2 seconds when there is a new match, when a match runs out of slots, or when a match is cancelled.

### UC-12: venue owner dashboard (M1)

- Revenue by day, week, and month.
- Booked hours and occupancy rate for each court.
- Peak-hour heatmap by day of week and hour.
- Cancellation rate and rejection rate.
- Returning customers.
- Each booking has a "paid at venue" checkbox. Revenue counts only bookings with this box checked.

### UC-13: admin dashboard (M2)

- Number of accounts by role.
- New users and active users per week.
- Number of bookings and number of matches per venue.
- Average time for a venue owner to confirm a request.
- Rate of requests that expire because the venue owner did not confirm.

### UC-14: notifications (M3)

| Event | Who receives |
|---|---|
| New booking request | Venue owner |
| Request is confirmed or rejected | Booker |
| Match is cancelled | Everyone in the match |

Notifications go through Web Push. On iPhone, users must "Add to Home Screen" (iOS 16.4 or later).

## Out of scope

| Item | Reason |
|---|---|
| In-app payment | The first version only needs to work. Hosts and venue owners collect money at the venue |
| Waitlist and host approval step for joiners | Cut B1: saves about 3–4 days, fewer states |
| Reputation score | Cut B2: saves about 3 days |
| Fixed weekly recurring bookings | Cut B3: saves about 3 days. Venue owners enter each session manually |
| Player skill level | You said it is not needed at this time |
| Staff accounts for venue owners | Add later if needed |
| Native Android and iOS apps (via store) | The mobile app is a PWA in `apps/mobile` (ADR 0006). Native apps remain out of scope |

## Inputs and outputs

| Input | Output | Format |
|---|---|---|
| Actions of users, venue owners, and admins | Screens | Web for large screens, and still usable at 390px width. Mobile app (PWA in `apps/mobile`, ADR 0006) for phones |
| Request | JSON | REST API, `/api` prefix |
| Changes in the lobby and in the request list | Instant events | Server-Sent Events |
| Events in UC-14 | Notifications | Web Push |

## Data

| Stored item | Type | Retention |
|---|---|---|
| Account: name, phone number, role | Personal data | Until the user deletes their account |
| Password | Secret | Store argon2 hash only |
| Google or Zalo link: provider account ID, email (if any) | Personal data | Until the user deletes their account |
| OTP code for phone number verification | Secret | Store hash only. Expires after a few minutes (brief F-004 specifies the number of minutes) |
| Venue, court, opening hours, price | Business data | Long-term |
| Booking: court, time, status, source, price, "paid at venue" checkbox | Money (recorded only, app does not collect) | Long-term |
| Match and people in the match | Operational data | Long-term |
| Notifications and Web Push subscriptions | Device data | Until the user unsubscribes |

- Only the booking's venue owner and the match's host see a user's phone number. Other joiners see only the name.
- When a user deletes their account, the app replaces the name and phone number with "Deleted user", and deletes the Google account ID, Zalo account ID, and email. Bookings and matches remain for statistics.
- Money is an integer in VND.

## Rules

### Permissions

| Action | Admin | Venue owner | User |
|---|---|---|---|
| View all metrics | yes | own venues only | — |
| Create and lock accounts | yes | — | — |
| Create and edit venues and courts | yes | — | — |
| Edit prices and opening hours | yes | own venues only | — |
| Confirm, reject, enter bookings | no | own venues only | — |
| Book courts, open matches, join matches | — | — | yes |

Admins do not confirm and do not cancel bookings on behalf of venue owners.

### Time grid and pricing

- Start times are selected in 30-minute steps.
- Football courts and badminton courts have a minimum booking of 1 hour.
- Hourly prices have 2 tiers: standard hours and peak hours (17:00–22:00).
- Times are displayed in `Asia/Ho_Chi_Minh`.

### Overlap prevention

Two bookings in "pending confirmation" or "confirmed" status on the same court must not overlap in time. Two adjacent slots (19:00–20:00 and 20:00–21:00) are allowed.

### Booking statuses

| Status | Holds time slot | Transitions to |
|---|---|---|
| Pending confirmation | yes | Confirmed, Rejected, Expired, Cancelled |
| Confirmed | yes | Cancelled |
| Rejected | no | — |
| Expired | no | — |
| Cancelled | no | — |

- The venue owner must confirm within 2 hours, and at the latest 1 hour before match time. If overdue, the booking moves to "Expired".
- A booking entered by the venue owner for a phone-call customer is in "Confirmed" status immediately.
- Users can self-cancel a confirmed booking up to 6 hours before match time. Later than that, they must call the venue owner.

### Match statuses

| Status | Meaning |
|---|---|
| Open | Slots available |
| Full | No slots left. If someone leaves, returns to "Open" |
| Cancelled | Host cancelled, or booking was rejected or expired |
| Completed | Past end time |

- A match must be linked to a "pending confirmation" or "confirmed" booking of the host. The match's court and time come from the booking.
- If the booking is rejected or expires, the match is automatically cancelled. Everyone in the match receives the notification "Court was not confirmed, match cancelled".
- If the host cancels the match, the booking is also cancelled, and everyone in the match receives a notification.
- If two people tap the last slot at the same time, only one gets in. The other receives "Match is full".
- The app shows the price per slot. The host collects money at the venue. The app does not track who has paid the host.

## Volume

| | At pilot | After 6 months |
|---|---|---|
| Venues | 3 (1 football, 2 badminton) | 20 |
| Users | 300 | 5,000 |
| Bookings per day | 50 | TBD |
| Requests per day (assuming 30 requests per user) | about 9,000 | about 150,000 |
| Average requests per second | about 0.1 | about 1.7 |
| Peak requests per second (assuming 5x average) | about 0.5 | about 9 |

At both levels, one small server and one Postgres database are enough. No cache is needed yet.

## Quality

| Attribute | Target |
|---|---|
| Language | Vietnamese only |
| Page load time | Under 2 seconds on 4G |
| API response time | 95% of requests under 300 ms |
| Instant lobby | Updates within 2 seconds |
| Uptime | 99.5% per month |
| Security | HTTPS. Passwords hashed with argon2 |
| Backups | Daily |
| Devices | Web on desktop and tablet, still usable at 390px width. Mobile app (PWA) on phones, 390px width and above |

## Constraints

| Constraint | Value |
|---|---|
| Staffing | 1 person working with coding agents |
| Hosting budget | Maximum 500,000đ per month |
| Deadline | TBD |
| Tech stack | NestJS, React + Vite, PostgreSQL on Supabase, Prisma 7, Zod. Real-time uses SSE |
| Charts | Recharts (proposal M1) |

## Acceptance

Each example uses court "Sân 1" of venue "Cầu lông A", on 20/11/2026, `Asia/Ho_Chi_Minh` time. You approved these examples on 16/10/2026.

| UC | Example |
|---|---|
| UC-1 | You register with `0901234567` and a password. You log in again with that exact number and password. Registering a second time with the same number causes the app to report that the number already has an account |
| UC-2 | You search for "Sân 1" and the app opens the "Cầu lông A" page. A 19:00–20:00 booking already exists, so that hour does not show as available. The 20:00–21:00 hour shows as available and has a Call venue owner button |
| UC-3 | You send a booking request for 20:00–21:00 at 10:00. The request is in "Pending confirmation" status. The price is the peak-hour price |
| UC-3 | 50 people send a booking request for 20:00–21:00 at the same time. Exactly 1 request is accepted. 49 requests receive "This time slot was just booked" |
| UC-4 | The venue owner confirms at 11:00 and the request moves to "Confirmed". If the venue owner does nothing until 12:00, the request moves to "Expired" and the 20:00–21:00 hour becomes available again |
| UC-5 | A customer calls to book 17:00–18:00. The venue owner enters that booking, and the booking is in "Confirmed" status immediately |
| UC-6 | You cancel the 20:00–21:00 booking at 13:00 and it succeeds. You cancel at 15:00 and the app says you must call the venue owner |
| UC-7 | You open a 4-slot badminton match, priced at 50,000đ per slot, on the pending-confirmation 20:00–21:00 booking. The lobby shows the match with the "Unconfirmed" label |
| UC-8 | The 4th person taps to join the match and the match moves to "Full". One person leaves and the match returns to "Open". Two people tap the last slot at the same time and one receives "Match is full" |
| UC-8 | One person opens a match on device A. Device B with the lobby open sees the new match within 2 seconds without reloading the page |
| UC-9 | You cancel the match. The booking moves to "Cancelled", and the 3 people in the match receive a notification |
| UC-10 | Admin creates a venue owner account for "Cầu lông A" with 2 courts. The venue owner logs in and sees only their own venue |
| UC-11 | The venue owner changes the peak-hour price from 120,000đ to 150,000đ. New bookings use the new price. Old bookings keep the old price |
| UC-12 | In the week there are 10 1-hour bookings at 120,000đ, and 8 bookings are marked "paid at venue". Weekly revenue is 960,000đ |
| UC-13 | There are 3 venue owners and 40 users. The admin dashboard shows exactly 3 venue owners and 40 users |
| UC-14 | You send a booking request. The venue owner's phone receives a Web Push within 30 seconds |

## Assumptions

- A user makes about 30 requests per day. Peak hours have 5x the average request volume.
- The host takes 1 slot in the match.
- Joiners can leave a match until match time.
- Users can cancel a "Pending confirmation" request at any time.
- If a request is sent within 1 hour before match time, the app does not accept that request and suggests calling the venue owner.
- The booking price is calculated at booking time and saved. A booking crossing 17:00 or 22:00 is priced per 30-minute interval.
- The app has an in-app notification list, along with Web Push.
- Launch order: UC-1, UC-10, UC-11 → UC-2 to UC-6 → UC-7 to UC-9 → UC-14 → UC-12, UC-13.
- A booking entered by the venue owner for a phone-call customer stores the customer's name and phone number, both optional.
- A match moves to "Completed" automatically after the end time passes.
- Users log in or register with Google. Google accounts verify their phone number with an SMS OTP code only when `OTP_PROVIDER` is set (owner decision 2026-12-25; brief F-004 and `2026-12-25-google-signup-without-sms.md`).
- Users log in or register with Zalo. The Zalo account's phone number is verified through Zalo (brief F-018).
- Registration with phone number and password stays as is, without requiring OTP. This is an agent assumption on 23/10/2026, pending your confirmation (Open item 6).
- Admin counts active users by weekly activity (booking, joining a match, creating a match), not by login count (brief F-016).

## Open items

| # | Item | Who answers |
|---|---|---|
| 1 | Number of courts for each venue, football court type (5-a-side or 7-a-side), and city | You |
| 2 | Pilot launch date | You |
| 3 | Bookings per day after 6 months | You |
| 4 | Requirements of the Personal Data Protection Law (Law 91/2025) regarding obtaining consent at registration | You, with a legal advisor |
| 5 | Acceptance examples for Google and Zalo login. SMS OTP provider and cost per message | You |
| 6 | Does registration with phone number and password require OTP | You |
