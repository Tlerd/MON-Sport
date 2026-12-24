---
style: ste80
lang: en
---

# Google sign-in and sign-up without SMS OTP

Status: accepted
Date: 2026-12-25
Source: Owner decision on 2026-12-25 (sign in with Google first, verify by SMS later). Updates brief F-004 (`docs/en/briefs/2026/10/2026-10-17-F-004-dang-nhap-google.md`) and BR-33, BR-34, BR-41 in `docs/en/requirements/2026/10/2026-10-16-business-rules.md`.

## Goal

Users can sign in and register with Google when `OTP_PROVIDER` is unset or blank after trim. When `OTP_PROVIDER` has any non-blank value, SMS OTP verification stays required and fails closed on unknown values.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Change NestJS reference code (`apps/api`) | Production runs the Rust backend (`apps/api-rs`, ADR 0011) | Never |
| Remove OTP code verification permanently | SMS verification turns back on automatically when `OTP_PROVIDER` is set | When owner sets `OTP_PROVIDER` |
| Auto-link existing phone accounts | Phone numbers can change owners; keeps BR-35 and BR-37 | Never |

## Behavior when `OTP_PROVIDER` is unset or blank

1. Google sign-in is enabled when `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, and `GOOGLE_REDIRECT_URI` are all set, even without `OTP_PROVIDER`.
2. `GET /api/auth/google/pending` returns `otpRequired: false` alongside `name` and `email`. When `OTP_PROVIDER` is any non-blank value, it returns `otpRequired: true`.
3. The web completion screen (`GoogleComplete`) shows no OTP controls and no submit button until `GET /api/auth/google/pending` answers. When `otpRequired` is `false`, it hides OTP controls and submits `{ name, phone, consent }` directly to `POST /api/auth/google/complete`.
4. `POST /api/auth/google/complete` creates a `USER` account with `phoneVerifiedAt` set to `NULL` and no password. It still validates `google_pending` cookie, name, phone, consent, `complete-ip` and `complete-sub` throttles, and 409 on an existing phone number.
5. `GET /api/auth/google/callback` signs in linked accounts with `phoneVerifiedAt` `NULL` directly instead of redirecting to `/?google=verify`. Locked and deleted accounts are still refused with `/?google_error=locked`.
6. `POST /api/auth/google/otp` and `POST /api/auth/google/verify` return `404 Not Found` with no cookies, the same as when Google is off.

## Acceptance criteria

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | `GOOGLE_*` are all set and `OTP_PROVIDER` is empty | Server reads config | `google.enabled` is `true` and `otp.provider` is `Unset` |
| AC-2 | Google is enabled without `OTP_PROVIDER` | Call `GET /api/auth/providers` and `GET /api/auth/google/pending` | `providers` returns `{ google: true }` and `pending` returns `{ name, email, otpRequired: false }` |
| AC-3 | `OTP_PROVIDER` is empty and user has `google_pending` | Post `{ name, phone, consent: true }` without `code` to `/api/auth/google/complete` | 201, `User` created with `phoneVerifiedAt = NULL`, `google_pending` cleared, `session` set, `AuthEvent` logged |
| AC-4 | `OTP_PROVIDER` is empty | Post invalid cookie, invalid fields, taken phone, or exceed 25 attempts on `/api/auth/google/complete` | 400 for missing cookie or bad fields, 409 without auto-link for taken phone, 429 when throttled |
| AC-5 | `OTP_PROVIDER` is empty; linked account has `phoneVerifiedAt = NULL` | Google callback succeeds for that `googleSub` | 302 to `/` with `session` cookie; locked or deleted account redirects to `/?google_error=locked` |
| AC-6 | `OTP_PROVIDER` is empty | Call `POST /api/auth/google/otp` or `POST /api/auth/google/verify` | 404 `{ message: "Not Found" }` with no cookies |
| AC-7 | Zod contract in `packages/shared` | Parse `GooglePendingView` with `otpRequired` boolean or omitted | Valid booleans pass; non-boolean values fail |
| AC-8 | Web `GoogleComplete` receives `otpRequired: false` | User enters phone, checks consent, and clicks "Hoàn tất" | OTP controls stay hidden; POST `/api/auth/google/complete` sends `{ name, phone, consent }` and logs in |
| AC-8a | Web `GoogleComplete` is waiting for `GET /api/auth/google/pending` | Page renders before `/pending` answers | No OTP controls and no submit button appear until `/pending` answers |

## Contract

`packages/shared`:

- `GooglePendingView` adds `otpRequired: z.boolean().optional()`.
