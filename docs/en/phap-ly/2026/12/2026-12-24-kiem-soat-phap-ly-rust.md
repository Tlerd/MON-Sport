# Legal Controls Implemented in Rust Backend

Updated on 2026-12-24 for the `apps/api-rs` migration branch (`feat/rust-migration-full`). This note records the three backend controls requested by the security owner and the items that remain open.

## Controls Implemented

- **Append-only authentication event log (Decree 333/2026, Article 16(6))**: Migration `20261224100000_auth_event_data_request` adds the `AuthEvent` table (`id`, `userId`, `kind`, `at`, `ip`, `sourcePort`, `sessionIssuedAt`). The Rust auth handlers insert one row on every successful password, Google, and OTP login and on authenticated logout (deduplicated per `(userId, sessionIssuedAt)`). Client IP uses the existing throttle extractor, and `sourcePort` stays empty because Cloud Run does not pass the client port and a client header is not evidence. A PostgreSQL trigger blocks all `UPDATE` statements and blocks `DELETE` of rows younger than 12 months. Tokens and passwords are never logged.
- **Automated retention purge**: Function `purge_expired` runs in the background at server startup and every 24 hours. It deletes expired `PhoneOtp` rows, `DevOtpOutbox` rows older than 24 hours, expired `AuthThrottle` rows, expired `OAuthRequest` rows, `AuthEvent` rows older than 24 months, `DataRequest` rows older than 36 months, and expired or revoked `OAuthConnection` rows (cascading `OAuthRefreshToken`). It leaves all other tables untouched.
- **Operator user data export**: CLI subcommand `monsport-api export-user --id <uuid> --requester <text> --basis <text>` prints one JSON document with the user's profile, bookings, matches, ratings, notifications, and auth events. It excludes password hashes and token hashes. It rejects an empty requester or basis and records every export in `DataRequest` (whose trigger blocks `UPDATE` and blocks `DELETE` of rows younger than 36 months). Operators run it locally over Cloud SQL Auth Proxy following `docs/en/van-hanh/2026/12/2026-12-25-export-user-runbook.md`.

## What Remains

- **Source port in the login log**: The platform does not pass the client port. A lawyer must say whether the address and the time are enough.
- **Account verification gating**: Phone and password registration and owner-created or staff accounts do not yet enforce mandatory OTP phone verification before posting or interacting.
- **User self-service deletion**: Users still have no self-service account deletion or data download endpoint in the web or mobile apps (brief F-045).
- **Data location**: Production data still sits in Google Cloud Singapore rather than Vietnam, and the ADR on Vietnam hosting remains open.
- **Filings and legal entity**: Company formation, Ministry of Industry and Trade platform registration, Ministry of Public Security impact assessment dossiers, and trademark filing remain pending with the project owner.
