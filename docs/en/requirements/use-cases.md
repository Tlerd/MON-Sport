---
ba_doc: use-cases
style: ste80
lang: en
req_keyword: must
---

# MONSPORT First-Version Use Cases

Source: `intake-monsport-v1.md` (approved on 16/10/2026). Rules are in `business-rules.md`. Terms are in `glossary.md`. Claude wrote UC-1 through UC-14 on 16/10/2026. UC-15 through UC-17, UC-19, and UC-20 come from `intake-monsport-v2.md` (status `proposed`, awaiting your approval). There is no UC-18: W4 (player skill level) has no separate use case. The rule is in BR-53 and briefs F-029 (web), F-039 (app). Those two briefs mistakenly wrote UC-18. Frequencies are based on pilot scale: 300 users and 50 bookings per day.

## Use Case List

| Primary Actor | Use cases |
|---|---|
| User | UC-1 Register and log in · UC-2 Select court and view available slots · UC-3 Submit booking request · UC-6 View and cancel booking · UC-20 AI books court via MCP |
| Venue owner | UC-4 Confirm or decline booking · UC-5 Enter phone-in customer booking · UC-11 Edit prices and opening hours · UC-12 View financial dashboard · UC-16 Venue owner makes weekly recurring booking · UC-17 Venue owner manages staff |
| Staff | UC-4 Confirm or decline booking · UC-5 Enter phone-in customer booking · UC-16 Venue owner makes weekly recurring booking |
| Host | UC-7 Open match · UC-9 Cancel match · UC-15 Host approves match join request · UC-19 Host rates players |
| Match joiner | UC-8 Join and leave match |
| Admin | UC-10 Manage accounts and venues · UC-13 View site-wide dashboard |
| System | UC-14 Send notification |

## UC-1 Register and log in

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | User · — |
| Trigger | The user opens the app while not logged in |
| Description | The user creates an account with a phone number and password, then logs in. After logging in, the user can use the other use cases |
| Preconditions | PRE-1: the user is not logged in |
| Postconditions | POST-1: the user is logged in and has a session |
| Normal Flow | 1.0 Register<br>1. The user enters their name, phone number, and password.<br>2. The system creates a user-role account.<br>3. The system logs the user in |
| Alternative Flows | 1.1 Log in: the user already has an account and enters their phone number and password at step 1. The system logs the user in |
| Exceptions | 1.0.E1 Phone number already has an account: the system reports that the number already has an account (BR-24).<br>1.1.E1 Wrong phone number or password: the system reports wrong credentials without saying which part is wrong.<br>1.1.E2 Account is locked: the system rejects the login (BR-28) |
| Priority | High |
| Frequency of Use | About 30 logins per day |
| Business Rules | BR-24, BR-28 |
| Other Information | Passwords are hashed with argon2 |
| Assumptions | Venue owners and admins log in on the same screen |

## UC-2 Select court and view available slots

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | User · Venue owner (receives calls) |
| Trigger | The user wants to book a court |
| Description | The user selects a venue, selects a court, and views available hours for a day. The user can call the venue owner from each available hour |
| Preconditions | PRE-2: at least one venue has a court |
| Postconditions | POST-2: the user sees the available hours of the selected court |
| Normal Flow | 2.0<br>1. The user opens the venue list.<br>2. The user selects a venue.<br>3. The system shows the venue's courts and the notice "The app just launched. Please call the venue owner and check the details carefully before booking."<br>4. The user selects a court and a date.<br>5. The system shows available hours within opening hours. Each hour has a Call venue owner button |
| Alternative Flows | 2.1 Search by court name: at step 1, the user searches for a court name. The system opens the page of the venue that contains that court, then goes to step 3 |
| Exceptions | 2.0.E1 The court has no available hours on that day: the system reports no available hours and suggests choosing another day |
| Priority | High |
| Frequency of Use | About 200 views per day |
| Business Rules | BR-1, BR-2, BR-27 |
| Other Information | Available hours are opening hours minus "Pending confirmation" and "Confirmed" bookings |
| Assumptions | Users who are not logged in can also view available hours |

## UC-3 Submit booking request

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | User · Venue owner |
| Trigger | The user selects an available time slot |
| Description | The user submits a request to book a time slot on a court. The system holds that time slot until the venue owner replies or the confirmation deadline passes |
| Preconditions | PRE-3: the user is logged in |
| Postconditions | POST-3: there is a "Pending confirmation" booking with a price and a confirmation deadline |
| Normal Flow | 3.0<br>1. The user selects the start time and end time.<br>2. The system shows the booking price.<br>3. The user submits the request.<br>4. The system creates a "Pending confirmation" booking, calculates the confirmation deadline, and notifies the venue owner (UC-14) |
| Alternative Flows | — |
| Exceptions | 3.0.E1 Someone just booked the time slot: the system reports "Someone just booked this time slot" (BR-1).<br>3.0.E2 Time is not on the grid or is shorter than 1 hour: the system rejects the request (BR-2, BR-3).<br>3.0.E3 Confirmation deadline has already passed: the system rejects the request and suggests calling the venue owner (BR-9) |
| Priority | High |
| Frequency of Use | 50 times per day |
| Business Rules | BR-1, BR-2, BR-3, BR-4, BR-5, BR-6, BR-7, BR-9 |
| Other Information | 50 concurrent requests for the same time slot: exactly 1 request succeeds. No half-created booking exists |
| Assumptions | — |

## UC-4 Confirm or decline booking

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Venue owner · User |
| Trigger | There is a "Pending confirmation" booking on a court of the venue owner |
| Description | The venue owner views the request list, then confirms or declines each request. The list updates automatically |
| Preconditions | PRE-4: the venue owner is logged in |
| Postconditions | POST-4: the booking is in "Confirmed" or "Declined" status, and the booker receives a notification |
| Normal Flow | 4.0<br>1. The venue owner opens the request list.<br>2. The system shows the "Pending confirmation" bookings of the venue owner's venues.<br>3. The venue owner confirms a booking.<br>4. The system moves the booking to "Confirmed" and notifies the booker (UC-14) |
| Alternative Flows | 4.1 Decline: at step 3, the venue owner declines. The system moves the booking to "Declined", cancels the match linked to it (BR-16), and notifies the booker |
| Exceptions | 4.0.E1 Confirmation deadline has passed: the booking is already "Expired", and the system does not allow confirming (BR-8)<br>4.0.E2 The booker just cancelled: the system reports that the booking was cancelled |
| Priority | High |
| Frequency of Use | 50 times per day |
| Business Rules | BR-7, BR-8, BR-16, BR-23 |
| Other Information | The list updates within 2 seconds when a new request arrives |
| Assumptions | — |

## UC-5 Enter phone-in customer booking

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Venue owner · — |
| Trigger | A customer calls the venue owner to book a court |
| Description | The venue owner enters the time slot that the customer booked by phone, so the schedule in the app matches the real schedule |
| Preconditions | PRE-5: the venue owner is logged in |
| Postconditions | POST-5: there is a "Confirmed" booking from a phone source |
| Normal Flow | 5.0<br>1. The venue owner selects the court, start time, and end time. The venue owner may enter the customer's name and phone number.<br>2. The system creates a "Confirmed" booking (BR-10) |
| Alternative Flows | — |
| Exceptions | 5.0.E1 The time slot overlaps another booking: the system reports "Someone just booked this time slot" (BR-1) |
| Priority | High |
| Frequency of Use | About 20 times per day |
| Business Rules | BR-1, BR-2, BR-3, BR-5, BR-10, BR-23 |
| Other Information | — |
| Assumptions | The customer's name and phone number are optional |

## UC-6 View and cancel booking

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | User · Venue owner |
| Trigger | The user opens their bookings page |
| Description | The user views the status and history of their bookings, and cancels a booking when the rules allow |
| Preconditions | PRE-6: the user is logged in |
| Postconditions | POST-6: the cancelled booking is in "Cancelled" status, and that time is available again |
| Normal Flow | 6.0<br>1. The user opens the booking list.<br>2. The system shows the bookings with their statuses, newest first.<br>3. The user cancels a booking.<br>4. The system moves the booking to "Cancelled" and cancels the match linked to it |
| Alternative Flows | — |
| Exceptions | 6.0.E1 "Confirmed" booking has less than 6 hours until the start time: the system rejects the cancellation and suggests calling the venue owner (BR-11) |
| Priority | High |
| Frequency of Use | About 100 views and 5 cancellations per day |
| Business Rules | BR-11, BR-12, BR-17 |
| Other Information | — |
| Assumptions | Cancelling a booking that has a match also cancels the match, just like when the host cancels the match |

## UC-7 Open match

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Host · Match joiner |
| Trigger | The host has a booking and wants to find more players |
| Description | The host opens a match on one of their bookings. The match appears in the lobby, even if the venue owner has not confirmed the booking yet |
| Preconditions | PRE-7: the host has a "Pending confirmation" or "Confirmed" booking without a match |
| Postconditions | POST-7: there is an "Open" match in the lobby, and the host occupies 1 slot |
| Normal Flow | 7.0<br>1. The host selects a booking.<br>2. The host enters the sport, number of slots, and price per slot.<br>3. The host selects the join mode (default Instant join).<br>4. The system creates an "Open" match and adds the host to the match (BR-14).<br>5. The system shows the match in the lobby with the label "Confirmed" or "Unconfirmed" |
| Alternative Flows | — |
| Exceptions | 7.0.E1 The booking already has a match: the system rejects the request (BR-13) |
| Priority | High |
| Frequency of Use | About 15 times per day |
| Business Rules | BR-13, BR-14, BR-25, BR-49 |
| Other Information | Every user's lobby shows the new match within 2 seconds |
| Assumptions | The number of slots is at least 2 |

## UC-8 Join and leave match

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Match joiner · Host |
| Trigger | The match joiner sees a match in the lobby |
| Description | The match joiner filters the lobby by sport and date, views the match details, and clicks confirm to join the match. In an "Instant join" match, the host does not approve. In a "Host approval" match, the match joiner submits a request and the host decides (UC-15) |
| Preconditions | PRE-8: the match joiner is logged in |
| Postconditions | POST-8: the match joiner has a slot in an "Instant join" match, or a "Pending approval" request in a "Host approval" match |
| Normal Flow | 8.0<br>1. The match joiner filters the lobby by sport and date.<br>2. The system shows the "Open" matches.<br>3. The match joiner opens the details: court, time, host, available slots, and price.<br>4. The match joiner clicks confirm.<br>5. The system adds that person to the match. When no slots remain, the match moves to "Full" (BR-15) |
| Alternative Flows | 8.1 Leave match: the match joiner leaves a match they joined. The system removes that person from the match, and a "Full" match returns to "Open" (BR-15, BR-18)<br>8.2 View joined matches: the system shows that person's matches<br>8.3 Cancel request: the match joiner cancels their "Pending approval" request. The system deletes the request, and that person can submit again |
| Exceptions | 8.0.E1 Two people click to take the last slot at the same time: one person joins, and the other receives "Match is full"<br>8.0.E2 Rejected by the host: the system rejects the resubmitted request and shows "The host rejected your request" (BR-51)<br>8.1.E1 Start time has arrived: the system does not allow leaving (BR-18) |
| Priority | High |
| Frequency of Use | About 40 match joins per day |
| Business Rules | BR-15, BR-18, BR-20, BR-49, BR-50, BR-51, BR-52 |
| Other Information | The app only shows the price per slot. The host collects payment at the court |
| Assumptions | A person who left can join again while the match is still "Open" |

## UC-9 Cancel match

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Host · Match joiner, Venue owner |
| Trigger | The host can no longer play |
| Description | The host cancels the match. The match's booking is also cancelled, and everyone in the match receives a notification |
| Preconditions | PRE-9: the host has an "Open" or "Full" match |
| Postconditions | POST-9: the match is "Cancelled", and the booking is "Cancelled" |
| Normal Flow | 9.0<br>1. The host cancels the match.<br>2. The system moves the match to "Cancelled" and the booking to "Cancelled" (BR-17).<br>3. The system notifies everyone in the match (UC-14) |
| Alternative Flows | — |
| Exceptions | 9.0.E1 "Confirmed" booking has less than 6 hours until the start time: the system rejects the cancellation and suggests calling the venue owner (BR-11) |
| Priority | Medium |
| Frequency of Use | About 2 times per day |
| Business Rules | BR-11, BR-17 |
| Other Information | The match and the booking change status in one transaction |
| Assumptions | The 6-hour mark of BR-11 also applies when the host cancels a match |

## UC-10 Manage accounts and venues

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Admin · Venue owner |
| Trigger | A new venue joins, or an account needs to be locked |
| Description | Admin creates venue owner accounts, creates and edits venues and their courts, and locks accounts |
| Preconditions | PRE-10: admin is logged in |
| Postconditions | POST-10: the venue and its courts are in the system, linked to the venue owner account |
| Normal Flow | 10.0<br>1. Admin creates a venue owner account with a name, phone number, and initial password.<br>2. Admin creates a venue: name, address, phone number, opening hours, and venue owner.<br>3. Admin adds the courts: name, sport, off-peak price, and peak price |
| Alternative Flows | 10.1 Lock account: admin locks an account. That account can no longer log in (BR-28) |
| Exceptions | 10.0.E1 Phone number already has an account: the system rejects the request (BR-24) |
| Priority | High |
| Frequency of Use | About 3 venues during the pilot |
| Business Rules | BR-22, BR-24, BR-28 |
| Other Information | — |
| Assumptions | Each venue has one opening time and one closing time for all days |

## UC-11 Edit prices and opening hours

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Venue owner · — |
| Trigger | The venue owner changes prices or opening hours |
| Description | The venue owner edits the off-peak price and peak price of each court, and the opening hours of the venue |
| Preconditions | PRE-11: the venue owner is logged in |
| Postconditions | POST-11: new bookings use the new prices. Old bookings keep the old prices |
| Normal Flow | 11.0<br>1. The venue owner opens one of their venues.<br>2. The venue owner edits the prices or opening hours.<br>3. The system saves the new values |
| Alternative Flows | — |
| Exceptions | 11.0.E1 Closing time is not after opening time: the system rejects the change |
| Priority | Medium |
| Frequency of Use | About 1 time per month per venue |
| Business Rules | BR-6, BR-23, BR-25 |
| Other Information | — |
| Assumptions | New opening hours do not cancel existing bookings outside those hours |

## UC-12 View financial dashboard

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Venue owner · — |
| Trigger | The venue owner wants to view revenue and court hours |
| Description | The venue owner views revenue, booked hours, occupancy rate, peak hours, cancellation and decline rate, and repeat customers of their venues |
| Preconditions | PRE-12: the venue owner is logged in |
| Postconditions | POST-12: no data changes |
| Normal Flow | 12.0<br>1. The venue owner selects a venue and a time range: day, week, or month.<br>2. The system shows the metrics and charts |
| Alternative Flows | 12.1 Mark as paid: the venue owner marks a booking "paid at court". The system counts that booking in revenue (BR-21) |
| Exceptions | 12.0.E1 No bookings in the time range: the system shows 0 |
| Priority | Medium |
| Frequency of Use | About 3 times per day per venue owner |
| Business Rules | BR-21, BR-23, BR-27 |
| Other Information | Occupancy rate is confirmed hours divided by opening hours |
| Assumptions | A repeat customer is a phone number with 2 or more bookings in the time range |

## UC-13 View site-wide dashboard

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Admin · — |
| Trigger | Admin wants to know how the app is being used |
| Description | Admin views account counts by role, weekly new and active users, bookings and matches by venue, average confirmation time, and expiration rate |
| Preconditions | PRE-13: admin is logged in |
| Postconditions | POST-13: no data changes |
| Normal Flow | 13.0<br>1. Admin opens the dashboard.<br>2. The system shows the metrics and charts |
| Alternative Flows | — |
| Exceptions | — |
| Priority | Medium |
| Frequency of Use | About 1 time per day |
| Business Rules | BR-22 |
| Other Information | — |
| Assumptions | An active user is someone who created at least one `APP` booking, joined, or created at least one match in the week (brief F-016). Only count people with `role` USER, once per person. The user finalized this counting rule on 2026-10-23 |

## UC-14 Send notification

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | System · Venue owner, User |
| Trigger | There is a new booking request, a booking is confirmed or declined, a match is cancelled, there is a new match join request, or a request is approved or rejected |
| Description | The system sends a Web Push and adds a row to the in-app notification list |
| Preconditions | PRE-14: the recipient subscribed to Web Push, if they want to receive push notifications |
| Postconditions | POST-14: the recipient has a notification in the app |
| Normal Flow | 14.0<br>1. An event occurs.<br>2. The system records a notification for each recipient.<br>3. The system sends a Web Push to subscribed devices |
| Alternative Flows | — |
| Exceptions | 14.0.E1 Device unsubscribed: the system deletes that subscription |
| Priority | Medium |
| Frequency of Use | About 150 notifications per day |
| Business Rules | — |
| Other Information | Push arrives within 30 seconds. The in-app notification remains when push fails |
| Assumptions | — |

## UC-15 Host approves match join request

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Host · Match joiner |
| Trigger | A match joiner requests to join a "Host approval" match |
| Description | The host views the match queue, views the requester's reputation score, and approves or rejects each request. A request does not hold a slot |
| Preconditions | PRE-15: the match has "Host approval" mode and has a "Pending approval" request |
| Postconditions | POST-15: the approved person gets a slot. The rejected person does not get a slot |
| Normal Flow | 15.0<br>1. The host opens the match queue.<br>2. The system shows non-expired "Pending approval" requests (BR-52), along with the requester's reputation score (BR-57), ordered by submission time.<br>3. The host approves a request.<br>4. The system adds that person to the match if slots remain. When no slots remain, the match moves to "Full" (BR-15, BR-50).<br>5. The system notifies the requester (UC-14) |
| Alternative Flows | 15.1 Reject: the host rejects a request. The system marks it "Rejected" and notifies the requester (BR-51, UC-14) |
| Exceptions | 15.0.E1 Match is full: the system rejects the approval and reports "Match is full"<br>15.0.E2 Request has expired: the system reports that the request expired and does not add the person (BR-52) |
| Priority | High |
| Frequency of Use | About 20 times per day |
| Business Rules | BR-15, BR-20, BR-50, BR-51, BR-52, BR-57 |
| Other Information | Only the host sees the requester's phone number (BR-20) and reputation score (BR-57). Two concurrent approve commands for the last slot: one command succeeds |
| Assumptions | The host cannot change the join mode after opening the match (BR-49) |

## UC-16 Venue owner makes weekly recurring booking

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Venue owner · — |
| Trigger | A customer calls the venue owner to make a weekly recurring booking |
| Description | The venue owner enters a weekly recurring booking once for a phone-in customer. The system creates bookings for each week, skips overlapping sessions, and reports them (BR-54) |
| Preconditions | PRE-16: the venue owner is logged in |
| Postconditions | POST-16: the bookings in the series are created in "Confirmed" status with the same seriesId |
| Normal Flow | 16.0<br>1. The venue owner selects the court, start time, end time, and number of weeks (from 2 to 12). The venue owner may enter the customer's name and phone number.<br>2. The system checks each week and creates "Confirmed" bookings for non-overlapping weeks (BR-10, BR-54).<br>3. The system shows the number of created sessions and the list of skipped sessions |
| Alternative Flows | — |
| Exceptions | 16.0.E1 All sessions overlap: the system reports "All sessions are already booked" and creates no booking.<br>16.0.E2 Number of weeks is not between 2 and 12: the system rejects the request |
| Priority | High |
| Frequency of Use | About 10 times per day |
| Business Rules | BR-1, BR-2, BR-3, BR-5, BR-6, BR-8, BR-10, BR-23, BR-54 |
| Other Information | Bookings in the series share the same seriesId. The system locks Court once in a transaction |
| Assumptions | Overlapping sessions are skipped and reported, without cancelling the whole series (BR-54) |

## UC-17 Venue owner manages staff

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Venue owner · Staff |
| Trigger | The venue owner wants to delegate receiving requests and entering bookings to staff of a venue |
| Description | The venue owner creates a staff account for one of their venues. The venue owner views the staff list and locks a staff account when needed |
| Preconditions | PRE-17: the venue owner is logged in and owns at least one venue |
| Postconditions | POST-17: the staff account is created or locked |
| Normal Flow | 17.0 Create staff<br>1. The venue owner opens the "Staff" section of a venue.<br>2. The venue owner enters the staff member's name, phone number, and password.<br>3. The venue owner checks the box confirming that the staff member agreed to personal data terms.<br>4. The system creates a STAFF-role account linked to that venue.<br>5. The system shows the new staff member in the list |
| Alternative Flows | 17.1 Lock staff: the venue owner selects to lock a staff member and confirms. The system locks the account and revokes all old sessions (BR-28, BR-32) |
| Exceptions | 17.0.E1 Phone number already has an account: the system reports that this number already has an account (BR-24).<br>17.0.E2 Weak password or password contains the phone number: the system rejects the request (BR-31).<br>17.0.E3 Personal data consent is not checked: the system rejects the request (BR-29) |
| Priority | Medium |
| Frequency of Use | About 2 times per month per venue |
| Business Rules | BR-23, BR-24, BR-28, BR-29, BR-31, BR-32, BR-55 |
| Other Information | Staff logs in with a phone number and password. Staff only views and acts on their own venue. When admin changes a venue's owner or locks a venue owner, all staff of that venue are locked |
| Assumptions | Each staff member works for exactly one venue. The system locks the account instead of deleting staff data |

## UC-19 Host rates players

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | Host · Match joiner |
| Trigger | The match start time has passed and is within 7 days. The host wants to rate players |
| Description | The host rates each player who has a slot in their match. The host selects from 1 to 5 stars, or marks as absent |
| Preconditions | PRE-19: the match is not cancelled, the start time passed less than 7 days ago, and there are players with an ACTIVE slot |
| Postconditions | POST-19: the player's rating is saved or updated. The player's reputation score is recalculated |
| Normal Flow | 19.0<br>1. The host opens the match's player list in "My bookings".<br>2. The system shows the list of players with a slot in the match along with existing ratings if any.<br>3. The host selects from 1 to 5 stars for the player.<br>4. The host clicks save.<br>5. The system saves the rating and updates the player's reputation score (BR-56, BR-57) |
| Alternative Flows | 19.1 Mark as absent: at step 3, the host selects "Absent". The system saves the absent status with no stars (BR-56).<br>19.2 Re-rate: the host edits the star rating or switches between stars and absent, then clicks save. The system overwrites the old rating (BR-56) |
| Exceptions | 19.0.E1 Start time has not arrived: the system rejects and reports that the match has not started.<br>19.0.E2 More than 7 days after start time: the system rejects and reports that the rating deadline has passed.<br>19.0.E3 Match is cancelled or booking is not CONFIRMED: the system rejects rating.<br>19.0.E4 Player does not have an ACTIVE slot or is the host: the system rejects rating |
| Priority | Medium |
| Frequency of Use | About 20 times per day |
| Business Rules | BR-56, BR-57 |
| Other Information | The host does not rate themselves. Each player in a match has at most one rating. Re-rating overwrites the old rating |
| Assumptions | Only the host rates players after a match. Players do not rate the host and do not rate each other |

## UC-20 AI books court via MCP

| Row | Content |
|---|---|
| Primary Actor, Secondary Actors | User, via their AI client · Venue owner (receives requests) |
| Trigger | The user asks AI to find a court, book a court, or join a match |
| Description | The AI client calls MCP tools using the user's account. The tools call the same service as the web and app. Booking requests via AI are in "Pending confirmation" status and the venue owner confirms manually (UC-4) |
| Preconditions | PRE-20: the user has a user-role account and has connected their AI client to MONSPORT |
| Postconditions | POST-20: the result is identical to the user doing it themselves on the web or app. The new booking is in "Pending confirmation" status |
| Normal Flow | 20.0 Book court<br>1. AI searches venues (`search_venues`) and checks available hours (`get_availability`) as in UC-2.<br>2. AI submits a booking request (`request_booking`) as in UC-3.<br>3. The system creates a "Pending confirmation" booking and returns the confirmation deadline along with the venue owner's phone number.<br>4. AI tells the user the confirmation deadline and reminds them to call the venue owner when needed |
| Alternative Flows | 20.1 View and cancel booking: AI calls `list_my_bookings` and `cancel_booking` as in UC-6.<br>20.2 Matchmaking: AI calls `list_matches`, `open_match`, `join_match`, and `leave_match` as in UC-7 and UC-8 |
| Exceptions | 20.0.E1 Someone just booked the time slot: the tool returns the error "Someone just booked this time slot" (BR-1).<br>20.0.E2 Confirmation deadline has passed: the tool returns an error and suggests calling the venue owner (BR-9).<br>20.0.E3 Another user owns the booking or match: the tool returns the same error as the service, without exposing that user's data (BR-20).<br>20.0.E4 Venue owner, staff, or admin role: no tools exist (`HUMAN_DECISIONS.md` row 27; BR-22 for admin not confirming or cancelling bookings).<br>20.0.E5 Command limit exceeded: the tool returns the error "Too many commands. Try again later" (BR-58) |
| Priority | Medium |
| Frequency of Use | About 10 times per day at pilot scale |
| Business Rules | BR-1, BR-6, BR-7, BR-9, BR-11, BR-12, BR-15, BR-20, BR-22, BR-58 |
| Other Information | Tools return structured data. Write tools have the `destructiveHint` annotation so the AI client asks the user before running. Authentication methods (PAT, OAuth) are in later briefs |
| Assumptions | Each tool command has the same permissions and rules as a normal request from that user. Venue owners and admins do not have tools yet (`HUMAN_DECISIONS.md`, row 27) |
