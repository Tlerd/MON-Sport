---
style: ste80
lang: en
---

# Slow first open: cause, fixes, and open gaps

## Cause

Cloud Run stops all instances when nobody uses MONSPORT. The next visitor waits while a new instance starts. This wait is the cold start.

On 2026-12-23, the Cloud Run log showed 5 to 11 seconds from "Starting new instance" to a ready server. The largest part was `prisma migrate deploy`. It ran on each start, also with no new migration.

The browser also downloads the web files on the first visit.

## Fix 1: faster start (done)

The server compares the migration folders with the table `_prisma_migrations`. It runs `prisma migrate deploy` only when a migration is missing, or when the comparison fails. The order stays the same: migrations finish before the server takes traffic. The code is `apps/api/src/migrate-if-needed.ts`. The `Dockerfile` turns it on with `MIGRATE_ON_START`.

## Fix 2: browser caching (done)

| Files | `Cache-Control` |
|---|---|
| Build files with a hash in the name (`/assets/`) | `public, max-age=31536000, immutable` |
| `index.html`, `sw.js`, the manifest, the icons | `no-cache` (the browser asks again each time) |
| API answers | Not changed. Court availability and personal data stay live |

Caching makes later visits faster. It does not shorten the cold start.

## Fix 3: one instance always on (later)

Do this when the owner's courts open to real customers. It removes the cold start when traffic is low. It costs money, so it is not done now.

```powershell
gcloud run services update monsport --region asia-southeast1 --min-instances=1
```

The estimate is from 45 USD each month with the current settings (1 vCPU, 512 MiB, instance-based billing). With request-based billing (`--cpu-throttling`), it is from 10 USD, but push notifications can arrive late. Singapore has higher prices than the default on the price page. Check the price before you turn this on: https://cloud.google.com/run/pricing

## Open gap: rate limiting

Only sign-in, registration, OTP, and the AI connection have a request limit. Venue search and booking have no general limit. The owner has not yet decided on this work.

## Why there is no Nginx

Cloud Run already does the reverse proxy, the load balancing, and the TLS offloading. Nginx in front would do the same work again. Look at this again if MONSPORT moves to its own server (VPS).
