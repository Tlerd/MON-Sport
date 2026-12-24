# 0007: Sign in and register with Google, verify phone number with OTP

Status: Accepted. Amended on 2026-12-25. See "Amendment (2026-12-25)".
Date: 2026-10-23. Approved by the user on the same day: "accept F-004 (Add proposal to send an OTP code to verify the phone number; whether signing in or registering with Gmail, verify the phone number, or if signing in with Zalo, verify with Zalo)".

## Context

Intake UC-1 records that users sign in with a password, Google, or Zalo.
Adding an identity provider and allowing a null password is a hard-to-reverse decision.
Google does not return the phone number of users in Vietnam.
Venue owners need the phone number of the booker to contact them when an issue occurs.
The user requires phone number verification with OTP for Google or Zalo accounts.
Zalo sign-in requires a separate Zalo App and Zalo Official Account, so it moves to brief F-018.

## Options

1. **Identify only by phone number and password.**
   - Does not support third-party sign-in.
   - Conflicts with use case UC-1 in the intake.

2. **Automatically link accounts by the email or phone number returned by Google.**
   - Users do not need extra steps.
   - An email on Google can change and is not unique.
   - Risk of account takeover when a phone number changes owner.

3. **Google as an identity provider by `sub`, nullable password, verify phone number via OTP.**
   - Identify accounts uniquely via `googleSub`.
   - `passwordHash` allows a null value for accounts created with Google.
   - Require phone number verification via SMS OTP with the `OtpSender` interface.
   - Brief F-018 reuses this OTP service for Zalo.

## Decision

Choose option 3.

- The system authenticates Google via the Authorization Code and PKCE flow on the server.
- The system uses only Google `sub` to identify an account.
- The server does not use email to identify or automatically link accounts.
- `User.passwordHash` allows null when a user creates an account via Google.
- Password sign-in when `passwordHash` is null returns a 401 error.
- Every Google account must verify its phone number with OTP before receiving a session.
- The OTP service is separated into its own module through the `OtpSender` interface.
- Brief F-018 reuses this OTP service to send codes via Zalo ZNS.

## Consequences

- The `User` table gets new nullable columns: `googleSub`, `email`, and `phoneVerifiedAt`.
- The `User.passwordHash` column becomes nullable.
- Two new tables are created: `PhoneOtp` and `DevOtpOutbox`.
- The system adds environment variables and secrets for Google OAuth and the OTP service.
- When a user deletes their account (BR-26, R8), the server clears `googleSub`, `email`, `phoneVerifiedAt`, and `PhoneOtp`.

## Amendment (2026-12-25)

The owner decided on 2026-12-25 to allow Google sign-in and sign-up without SMS OTP until an SMS provider is chosen.
This amends the OTP requirement above (`docs/en/briefs/2026/12/2026-12-25-google-signup-without-sms.md`, BR-33, BR-34, BR-41).

- SMS OTP verification turns off only when `OTP_PROVIDER` is unset or blank after trim.
- `GET /api/auth/google/pending` returns `otpRequired: false`. `GoogleComplete` hides OTP controls and submit until `/api/auth/google/pending` answers.
- `POST /api/auth/google/complete` creates a `USER` account without an OTP code and leaves `User.phoneVerifiedAt` null.
- `GET /api/auth/google/callback` signs in a linked account even when `phoneVerifiedAt` is null.
- `POST /api/auth/google/otp` and `POST /api/auth/google/verify` return 404.
- Any non-blank `OTP_PROVIDER` value, including an unknown value, keeps OTP required and fails closed when sending.

## Open

- None. The user approved the decision on 2026-10-23.