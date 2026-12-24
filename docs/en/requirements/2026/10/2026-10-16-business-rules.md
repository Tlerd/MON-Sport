---
ba_doc: business-rules
style: ste80
lang: en
req_keyword: must
---

# Business Rules

Source: `intake-monsport-v1.md`, sections Rules, Data, and Assumptions (approved on 16/10/2026).

| ID | Rule Definition | Type of Rule | Static or Dynamic | Source |
|---|---|---|---|---|
| BR-1 | Two "Pending confirmation" or "Confirmed" bookings on the same court must not overlap. Two adjacent slots (19:00–20:00 and 20:00–21:00) are allowed | constraint | static | Intake, Overlap blocking |
| BR-2 | The start time and end time of a booking lie on a 30-minute grid | constraint | static | Intake, Time grid and pricing |
| BR-3 | A booking is at least 1 hour long | constraint | static | Intake, Time grid and pricing |
| BR-4 | Peak hours start at 17:00 and end at 22:00. The 30-minute interval starting at 22:00 is off-peak hours | fact | dynamic | Intake, Time grid and pricing |
| BR-5 | The booking price equals the sum of the prices of the 30-minute intervals in the booking. Each interval takes half the hourly price of the time slot containing it | computation | static | Intake, Assumptions |
| BR-6 | The booking price is calculated at booking time. Changing the price afterward does not change the price of an existing booking | constraint | static | Intake, Acceptance UC-11 |
| BR-7 | The confirmation deadline is the earlier of two times: submission time plus 2 hours, and start time minus 1 hour | computation | dynamic | Intake, Booking status |
| BR-8 | When the confirmation deadline passes without the venue owner confirming, the booking transitions to "Expired" | action enabler | static | Intake, Booking status |
| BR-9 | Do not accept a booking request when its confirmation deadline has already passed at submission time | constraint | static | Intake, Assumptions |
| BR-10 | A booking entered by a venue owner for a phone-in customer is in "Confirmed" status immediately | fact | static | Intake, Booking status |
| BR-11 | The booker can self-cancel a "Confirmed" booking when 6 hours or more remain until the start time | constraint | dynamic | Intake, Booking status |
| BR-12 | The booker can self-cancel a "Pending confirmation" booking at any time before the start time | constraint | static | Intake, Assumptions |
| BR-13 | A match is linked to exactly one "Pending confirmation" or "Confirmed" booking of the host. A booking has at most one match | constraint | static | Intake, Match status |
| BR-14 | The host occupies 1 slot in their own match | fact | static | Intake, Assumptions |
| BR-15 | A match is "Full" when the number of players in the match equals the number of slots. The match returns to "Open" when someone leaves | computation | static | Intake, Match status |
| BR-16 | When the match's booking is rejected or expires, the match transitions to "Cancelled" | action enabler | static | Intake, Match status |
| BR-17 | When the host cancels the match, the match's booking transitions to "Cancelled" | action enabler | static | Intake, Match status |
| BR-18 | A match joiner can leave the match until the start time | constraint | static | Intake, Assumptions |
| BR-19 | A match transitions to "Completed" after the booking's end time passes | action enabler | static | Intake, Assumptions |
| BR-20 | Only the booking's venue owner and the match's host see the user's phone number. BR-55 extends this to the venue's staff | constraint | static | Intake, Data |
| BR-21 | Revenue only counts "Confirmed" bookings marked as "paid at court" | computation | static | Intake, UC-12 |
| BR-22 | Admin does not confirm and does not cancel bookings | constraint | static | Intake, Permissions |
| BR-23 | A venue owner only views and edits data of the venues they manage | constraint | static | Intake, Permissions |
| BR-24 | One phone number belongs to only one account | constraint | static | Intake, Acceptance UC-1 |
| BR-25 | Money is an integer in VND | fact | static | Intake, Data |
| BR-26 | When a user deletes their account, the name and phone number are replaced with "Deleted user". Bookings and matches remain | action enabler | static | Intake, Data |
| BR-27 | Times are displayed in the `Asia/Ho_Chi_Minh` timezone | fact | static | Intake, Time grid and pricing |
| BR-28 | An account locked by admin cannot log in | constraint | static | Intake, Permissions |
| BR-29 | Self-registering users must agree to the personal data protection notice. The system stores the time the user agreed | constraint | static | Assumption for open item 4 of intake (Law 91/2025), brief F-003 |
| BR-30 | The system limits the number of attempts: 10 logins per phone number and 30 logins per IP in 15 minutes, 20 registrations per IP in 1 hour. A successful login clears the counter for that number | constraint | dynamic | Assumption for Quality section "Security" of intake, brief F-006 |
| BR-31 | A new password must not be in the common passwords list, contain the account's phone number, or consist of only one repeated character | constraint | static | Assumption for Quality section "Security" of intake, brief F-006 |
| BR-32 | When admin unlocks an account, sessions created before the unlock time are no longer valid | constraint | static | Assumption for Permissions section of intake (account lock), brief F-006 |
| BR-33 | Google login (`mode` = `login`): when `googleSub` matches an account, a locked or deleted account is rejected. If `phoneVerifiedAt` is not null or `OTP_PROVIDER` is unset or blank, log in. If `phoneVerifiedAt` is null and `OTP_PROVIDER` is set to any non-blank value, an OTP sent to the account's phone number must be verified before creating a session | action enabler | dynamic | Brief F-004 R1, owner decision 2026-12-25 |
| BR-34 | Completing Google registration creates a `USER` role account with `googleSub`, `email`, `consentAt`, without a password, for a phone number that does not have an account yet. When `OTP_PROVIDER` is set to any non-blank value, it requires a valid OTP code and sets `phoneVerifiedAt`. When `OTP_PROVIDER` is unset or blank, it requires no OTP code and leaves `phoneVerifiedAt` null | action enabler | dynamic | Brief F-004 R3, owner decision 2026-12-25 |
| BR-35 | Completing Google registration rejects a phone number that already has an account (409) and does not send an OTP to that number. The system does not auto-link to the old account | constraint | static | Brief F-004, R4 |
| BR-36 | Starting Google linking (`mode` = `link`) requires re-entering the correct password. One Google account links to only one MONSPORT account and vice versa. Linking does not change `phoneVerifiedAt`. When `phoneVerifiedAt` = null and `OTP_PROVIDER` is set to a non-blank value, the next Google login must verify OTP (BR-33) | constraint | dynamic | Brief F-004, R5, owner decision 2026-12-25 |
| BR-37 | The system does not use email to identify accounts and does not auto-link accounts by email. Only `googleSub` identifies a Google account | constraint | static | Brief F-004, R7 |
| BR-38 | When a user deletes their account (BR-26), the system sets `googleSub`, `email`, and `phoneVerifiedAt` to null, and deletes the `PhoneOtp` rows for that number | action enabler | static | Brief F-004, R8 |
| BR-39 | Each phone number has at most one valid OTP code per `purpose`. Resending a code replaces the old code and can only be done after at least 60 seconds | constraint | dynamic | Brief F-004, O3 |
| BR-40 | Each OTP code allows at most 5 wrong entries within the 5-minute validity period. The 5th wrong entry invalidates the code and requires requesting a new code | constraint | dynamic | Brief F-004, O4 |
| BR-41 | Rate limit for requesting OTP codes when `OTP_PROVIDER` is set to any non-blank value: at most 10 times per IP per hour, 5 times per Google sub per hour, and 5 times per phone number per hour. Completing Google registration is limited to 30 times per IP in 15 minutes and 25 times per Google sub per hour. Exceeding either limit returns 429 | constraint | dynamic | Brief F-004 O5, owner decision 2026-12-25 |
| BR-42 | The system limits the total number of OTP messages sent to at most `OTP_DAILY_CAP` messages (default 200) per day in the `Asia/Ho_Chi_Minh` timezone. Exceeding the cap returns 503 | constraint | dynamic | Brief F-004, O5b |
| BR-43 | Each valid OTP code can only be used once. The server deletes the code by the `codeHash` condition in the same transaction that creates or updates the account | constraint | static | Brief F-004, O6 |
| BR-44 | An OTP code request with purpose `google_signup` must have `consent` = `true` before sending the phone number to a third party | constraint | static | Brief F-004, O9 |
| BR-45 | For purpose `google_verify`, the system checks that the account is not locked, not deleted, and still has `googleSub` matching the `google_verify` cookie before sending OTP and before updating `phoneVerifiedAt`. Failing the check returns 403 'Account is locked' | constraint | static | Brief F-004, O11 |
| BR-46 | Unlinking Google is only allowed when the account has a password. A Google-only account receives 400 "Please set a password before unlinking Google" | constraint | static | Brief F-004, R6 |
| BR-47 | Each OTP code is tied to one purpose (`purpose`). A code for one purpose must not be used for another purpose | constraint | static | Brief F-004, O7 |
| BR-48 | When the messaging provider fails, the system returns 503 "Unable to send code. Try again later". The server deletes the new code by `codeHash`, and decrements the two incremented counters `otp-phone` and `otp-day` by 1, not going below 0 | action enabler | dynamic | Brief F-004, O8 |
| BR-49 | A match has one join mode: "Instant join" or "Host approval". The host chooses when opening the match and cannot change it afterward | constraint | static | Intake V2, W1, brief F-028 |
| BR-50 | A join request does not hold a slot. Only when the host approves does that person get a slot, and only when the match still has slots. Check and add the player under the same lock as BR-15 | constraint | dynamic | Intake V2, W1, brief F-028 |
| BR-51 | A player rejected by the host cannot resend a join request to that match | constraint | dynamic | Intake V2, W1, brief F-028 |
| BR-52 | A "Pending approval" request expires when the match is no longer "Open" or "Full", or when the start time has passed. A "Full" match does not expire the request. Every place reading requests applies this same rule | computation | dynamic | Intake V2, W1, brief F-028 |
| BR-53 | The skill level of a match is the host's skill level. The lobby filters matches by the host's skill level. A host who has not selected a skill level only appears when not filtering | constraint | static | Intake V2, W4, brief F-029 |
| BR-54 | Recurring booking creates one booking per week under a `Court` lock. A session overlapping with an active booking is skipped and reported. Other sessions are still created. Each session's price is calculated at booking time (BR-6). | action enabler | dynamic | Intake V2, W2, brief F-030 |
| BR-55 | Staff works for one venue. Staff views and confirms requests, and enters phone-in bookings for that venue. Staff does not cancel bookings, does not mark as paid, does not view revenue, and does not edit prices. Staff of a venue sees the phone numbers of customers booking courts at that venue (extends BR-20) | constraint | static | Intake V2, W3, brief F-031 |
| BR-56 | The host rates each player who has a slot in the match, after the start time and within 7 days. Each player gets one rating per match: from 1 to 5 stars, or Absent with no stars. Re-rating updates the old rating. | action enabler | dynamic | Intake V2, W5, brief F-032 |
| BR-57 | A player's reputation score is the average star rating (one decimal place), the count of star ratings, and the number of absences. Only the host of a Host approval match sees the requester's reputation score. | computation | dynamic | Intake V2, W5, brief F-032 |
| BR-58 | Each user calls at most 60 MCP tool commands per minute, including at most 10 write commands. Commands exceeding the limit are rejected with the error "Too many commands. Try again later" and do not touch the service | constraint | dynamic | Intake V2, W7, brief F-036 |
| BR-59 | A user has at most 5 active access tokens. A token has a 30-day or 90-day expiry, is shown only once at creation, and is stored only in hashed form. The user can revoke individual tokens. Tokens created before an admin unlocks the account are no longer valid (BR-32) | constraint | static | Intake V2, W7 (agent assumption, `HUMAN_DECISIONS.md` row 69), brief F-037 |
| BR-60 | A user has at most 10 active OAuth connections. An access token lives for 1 hour. A refresh token rotates on each use and expires after 30 days of non-use. Reusing the immediately preceding refresh token after 60 seconds from rotation revokes the entire connection. A connection with no usable tokens is not counted and not shown. A connection lives for at most 90 days. The user can revoke individual connections. Connections created before an admin unlocks the account are no longer valid (BR-32). The server stores only the hash of the token | constraint | static | Intake V2, W7 (agent assumption, `HUMAN_DECISIONS.md` rows 71 and 72), brief F-038 |

## Assumptions

- Peak hours rule: the 22:00 mark belongs to off-peak hours. The intake only states "17:00–22:00".
- Time grid rule: the end time also lies on the 30-minute grid. The intake only specifies the 30-minute step for the start time.
- Account lock rule: a locked account cannot log in. The intake only states admin "locks account".
- Registration consent rule: the intake has not answered whether Law 91/2025 requires consent at registration (open item 4). A required consent checkbox is the safer choice. You update this rule when legal counsel advises.
- Rating rule (BR-56): rating from 1 to 5 stars or absent with no stars.
- Reputation score rule (BR-57): reputation score is the average star rating and the number of absences, not combined into one formula (brief F-032).
- MCP tool command limit (BR-58): 60 commands and 10 write commands per minute is an agent assumption, awaiting your update. The counter lives in the shared table `AuthThrottle` (brief F-037, step 3), so all instances share one count.
- Access token limit (BR-59): 5 tokens, 30-day or 90-day expiry is an agent assumption, awaiting your update (`HUMAN_DECISIONS.md`, row 69).
- OAuth connection limit (BR-60): 10 connections, 1-hour access token, 30-day unused refresh, 90-day maximum is an agent assumption, awaiting your update (`HUMAN_DECISIONS.md`, rows 71 and 72).
