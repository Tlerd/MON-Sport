---
style: ste80
lang: en
---

# Deploy MONSPORT to Google Cloud

This document deploys the build on `main` to Google Cloud for testing. One Cloud Run service runs both the API and the website. Cloud SQL runs PostgreSQL 18. Secret Manager stores the connection string, the session key, the Web Push VAPID keys (section 7b), the Google key, and the optional eSMS keys (section 7c). The reason for this choice is in `docs/en/adr/2026/10/2026-10-17-0003-google-cloud-run-cloud-sql.md`.

Run the commands in PowerShell, at `D:\MON-Sport`, on the `main` branch. Replace `<...>` with your values.

## 1. Install gcloud and sign in

1. Install Google Cloud CLI: `winget install --id Google.CloudSDK --exact`. Another way is to run the installer `https://dl.google.com/dl/cloudsdk/channels/rapid/GoogleCloudSDKInstaller.exe`.
2. Open a new PowerShell window.
3. Run `gcloud init`. Sign in with your Google account.

## 2. Create a project and enable billing

```powershell
$Project = "monsport-<chuỗi riêng>"
$Region = "asia-southeast1"
gcloud projects create $Project
gcloud config set project $Project
```

Open `https://console.cloud.google.com/billing/linkedaccount?project=<project>` and link a billing account. The next steps require billing.

Create a budget with alerts at `Billing > Budgets & alerts`, for example 10 USD per month. Cloud SQL bills by the hour, even when nobody uses it.

## 3. Enable the APIs

```powershell
gcloud services enable run.googleapis.com cloudbuild.googleapis.com artifactregistry.googleapis.com sqladmin.googleapis.com secretmanager.googleapis.com
```

## 4. Create the database

PostgreSQL 16 and later use the Enterprise Plus edition by default, which is expensive. Specify `--edition=ENTERPRISE` and the smallest machine tier.

```powershell
gcloud sql instances create monsport-db --database-version=POSTGRES_18 --edition=ENTERPRISE --tier=db-f1-micro --region=$Region --storage-size=10 --storage-auto-increase
gcloud sql databases create monsport --instance=monsport-db
$DbPass = -join ((48..57) + (65..90) + (97..122) | Get-Random -Count 32 | ForEach-Object { [char]$_ })
gcloud sql users create monsport --instance=monsport-db --password=$DbPass
$Conn = gcloud sql instances describe monsport-db --format="value(connectionName)"
```

If `db-f1-micro` is rejected, replace `--tier=db-f1-micro` with `--cpu=1 --memory=3840MB`.

Since 18/10/2026, the `monsport-db` instance has these protections:

- 7 daily backups, starting at 02:00 (`Asia/Ho_Chi_Minh` time).
- Point-in-time recovery (PITR), retained for 7 days.
- Deletion protection. To delete the instance, turn off this flag first.

The first migration creates the `btree_gist` extension. The user created by `gcloud sql users create` has permission to do this.

## 5. Store the two secrets

```powershell
$Tmp = New-TemporaryFile
Set-Content -Path $Tmp -NoNewline -Value "postgresql://monsport:$DbPass@localhost/monsport?host=/cloudsql/$Conn"
gcloud secrets create monsport-database-url --data-file=$Tmp
$Session = -join ((48..57) + (65..90) + (97..122) | Get-Random -Count 48 | ForEach-Object { [char]$_ })
Set-Content -Path $Tmp -NoNewline -Value $Session
gcloud secrets create monsport-session-secret --data-file=$Tmp
Remove-Item $Tmp
```

Do not paste these two values into chat, issues, or commits.

## 6. Grant permissions to the service account

Cloud Run and Cloud Build use the default Compute Engine service account.

```powershell
$Sa = "$(gcloud projects describe $Project --format='value(projectNumber)')-compute@developer.gserviceaccount.com"
foreach ($Role in "roles/cloudsql.client", "roles/secretmanager.secretAccessor", "roles/run.builder") {
  gcloud projects add-iam-policy-binding $Project --member="serviceAccount:$Sa" --role=$Role
}
```

## 7. Deploy

```powershell
gcloud run deploy monsport --source . --region=$Region --allow-unauthenticated --add-cloudsql-instances=$Conn --update-secrets="DATABASE_URL=monsport-database-url:latest,SESSION_SECRET=monsport-session-secret:latest" --memory=512Mi --max-instances=2 --concurrency=60
```

`--concurrency=60` limits the number of requests one instance holds at the same time. The default is 80. Each instance has a pool of 6 database connections (`prisma.service.ts`), so extra requests wait in the pool.

Each lobby viewer holds one slot for the duration of the stream connection. The API limits 40 streams per instance (variable `LOBBY_STREAM_MAX`), so 20 slots remain for booking requests. The 41st viewer receives a stream that returns status 200, has one `ping` event with `retry: 30000`, and then ends. The browser reconnects automatically after 30 seconds. The browser keeps the last `retry` value. Therefore, the first ping for each viewer resets `retry: 3000`. That way, the next Cloud Run stream cut takes only about 3 seconds. Status 503 is not used here, because `EventSource` stops completely after any status other than 200.

The two numbers 60 and 40 are estimates and have not passed a load test. Increase both at the same time, and only after a load test shows spare capacity. The deploy workflow sets the same flags, so each deploy keeps these values.

Cloud Build builds the image from `Dockerfile`. The image does not build the mobile app: web first (owner OK 2026-12-22). The server serves `/app/` only when `MOBILE_DIST` is set. At start, the server runs `prisma migrate deploy` first only when a migration is missing (`docs/en/van-hanh/2026/12/2026-12-23-cold-start-and-caching.md`). The command prints a URL like `https://monsport-....run.app`.

Verify:

```powershell
curl.exe https://<url>/api/health
```

The expected result is `{"status":"ok","db":"up"}`. Open the URL on a phone to view the website.

## 7b. Enable Web Push (F-014)

Web Push needs a VAPID key pair. The private key is in Secret Manager, pinned at version 1. The public key and subject are regular environment variables. If any of the three is missing, Web Push turns off and the API still runs normally. The reason is in `docs/en/adr/2026/10/2026-10-20-0005-thong-bao-web-push.md`.

Run once, in PowerShell. The key generation command writes directly to a temporary file. Do not print the key to the screen, and do not paste it into chat, issues, or commits.

```powershell
$Keys = New-TemporaryFile
npx --yes web-push@3.6.7 generate-vapid-keys --json > $Keys
$Pair = Get-Content $Keys -Raw | ConvertFrom-Json
$Tmp = New-TemporaryFile
Set-Content -Path $Tmp -NoNewline -Value $Pair.privateKey
gcloud secrets create monsport-vapid-private-key --data-file=$Tmp
Remove-Item $Tmp
$Public = $Pair.publicKey
Remove-Item $Keys
gcloud run services update monsport --region=$Region --update-secrets="VAPID_PRIVATE_KEY=monsport-vapid-private-key:1" --update-env-vars="VAPID_PUBLIC_KEY=$Public,VAPID_SUBJECT=mailto:<email của bạn>"
Remove-Variable Pair, Public
```

Do not regenerate the key pair after users have subscribed. Each subscription binds to the public key at creation time, so a new key invalidates all old subscriptions.

Sending push notifications runs right after the API responds. By default, Cloud Run throttles an instance's CPU when there are no requests, so push delivery can take over 30 seconds. Grant always-on CPU to the service:

```powershell
gcloud run services update monsport --region asia-southeast1 --no-cpu-throttling
```

Cloud Run bills for the time an instance stays alive, not only during requests. To return to the previous billing mode, run the command above with `--cpu-throttling`.

## 7c. Enable Google login and OTP (F-004)

Google login needs only the three `GOOGLE_*` values below. `OTP_PROVIDER` is optional.

Google login variables:
- `GOOGLE_CLIENT_ID`: Cloud Run environment variable.
- `GOOGLE_REDIRECT_URI`: Cloud Run environment variable.
- `GOOGLE_CLIENT_SECRET`: Secret Manager secret `monsport-google-client-secret`.

SMS OTP verification (`OTP_PROVIDER`) is optional:
- Leave `OTP_PROVIDER` unset or blank to let users sign in and sign up with Google without SMS OTP (BR-33, BR-34).
- Set `OTP_PROVIDER=esms` on Cloud Run (or `dev` locally) to turn on SMS OTP verification.
- Any other non-blank `OTP_PROVIDER` value keeps OTP required and fails closed when sending.
- When `OTP_PROVIDER=esms`, Secret Manager stores `monsport-esms-api-key` (`ESMS_API_KEY`) and `monsport-esms-secret-key` (`ESMS_SECRET_KEY`), and Cloud Run sets `ESMS_BRANDNAME` and optional `OTP_DAILY_CAP` (default 200).

Other API environment variables:
- `PUBLIC_ORIGIN`: public origin of the service, for example `https://monsport-774323404592.asia-southeast1.run.app`. The OAuth and MCP servers use it to build metadata URLs. If this variable is missing, OAuth routes return 404. `deploy.yml` sets this variable on every deploy.
- `OAUTH_CIMD_HOSTS`: comma-separated list of hosts allowed as OAuth `client_id` (CIMD). Default is `claude.ai`. There is no dynamic client registration.
- `LOBBY_STREAM_MAX_PER_IP`: maximum number of lobby SSE streams per IP. Default is 4. `LOBBY_STREAM_MAX` limits the whole instance (default 40, section 7).

Note: each cookie type uses its own signing key. Old session cookies are no longer valid: users log in again after this deploy.

## 8. Add sample data (optional)

The app already has the registration screen (UC-1) and venue management (UC-10) from F-003. To test the app with existing data, load the sample data: sample accounts, venues, matches, and bookings.

The seed command deletes all data in the tables. Run it only before real data exists.

1. Open PowerShell at `D:\MON-Sport`. Retrieve the connection name and password again, because a new window does not have the variables from step 4:

```powershell
$Conn = gcloud sql instances describe monsport-db --format="value(connectionName)"
$DbPass = ((gcloud secrets versions access latest --secret=monsport-database-url) -split "[:@]")[2]
```

2. Download Cloud SQL Auth Proxy: `https://storage.googleapis.com/cloud-sql-connectors/cloud-sql-proxy/v2.26.2/cloud-sql-proxy.x64.exe`. Rename the file to `cloud-sql-proxy.exe`.
3. Run `gcloud auth application-default login`.
4. In another window, run `.\cloud-sql-proxy.exe --port 5433 <connection name>`. Get `<connection name>` from the `$Conn` variable.
5. In the window with `$DbPass`, set a separate password for the sample accounts, then run seed:

```powershell
$env:DATABASE_URL = "postgresql://monsport:$DbPass@localhost:5433/monsport"
$env:SEED_PASSWORD = "<mật khẩu riêng, không dùng monsport123>"
pnpm --filter @monsport/api db:seed
Remove-Item Env:DATABASE_URL, Env:SEED_PASSWORD
```

The sample phone numbers are in `apps/api/prisma/seed.ts`. Anyone with the URL and sample password can log in. Therefore, do not use `monsport123` on the cloud build.

## 9. Auto-deploy from main

Every time a pull request merges into `main` and `ci` for that commit passes, the `.github/workflows/deploy.yml` job deploys the new build to Cloud Run. Then the job calls `/api/health`. GitHub holds no keys. Google Cloud trusts the `main` branch of the repo via Workload Identity Federation.

The workflow has three rules:

- Only the latest commit on `main` is deployed. When two merges happen close together, the older commit is skipped.
- Deploy is skipped when only files outside the image changed since the commit of the running revision (`scripts/ci-changes.mjs` decides). Manual runs always deploy.
- If `/api/health` fails after deploy, the workflow routes traffic back to the previous revision.

CI runs on `ubuntu-latest` since 19/11/2026, because the repo is public. A pull request runs `check` and `image` only when `scripts/ci-changes.mjs` reports that changed files can change their results. Every push to `main` runs all jobs.

Setup completed on 17/10/2026:

- The `monsport-deployer` service account has 3 roles: `roles/run.sourceDeveloper`, `roles/serviceusage.serviceUsageConsumer`, `roles/logging.viewer`. It has `roles/iam.serviceAccountUser` on the default Compute account.
- Pool `github`, provider `monsport-repo`. The provider only accepts tokens from `Tlerd/MON-Sport` on `refs/heads/main`.
- Two repo variables: `GCP_WIF_PROVIDER` and `GCP_DEPLOY_SA`.

To deploy again manually, open the Actions tab, select `deploy`, and click `Run workflow`.

### Routes that Rust serves

The deploy workflow sets `RUST_ROUTES`. This variable lists the path prefixes that NestJS forwards to the Rust server in the same container. Every NestJS route under a listed prefix must exist in `apps/api-rs`.

To send all traffic back to NestJS, set `RUST_ROUTES=off` in `.github/workflows/deploy.yml`. A deploy merges variables, so removing the line alone keeps the old value.

On `SIGTERM`, NestJS closes its server and then waits for the Rust process to exit. After 8 seconds it stops the Rust process.

## 10. View logs, stop

- View logs: `gcloud run services logs read monsport --region=$Region --limit=50`.
- Cloud Run does not bill when there are no requests. Cloud SQL bills by the hour. To stop paying when not in use, run `gcloud sql instances patch monsport-db --activation-policy=NEVER`. Run it again with `ALWAYS` to turn it back on. Storage and backups still bill while the instance is stopped.

The `gcloud sql instances delete monsport-db` command deletes the database permanently, including backups. Run this command only when you discard the cloud build completely.

## Sources

- Cloud SQL, PostgreSQL versions: https://docs.cloud.google.com/sql/docs/postgres/db-versions
- Cloud SQL, create an instance: https://docs.cloud.google.com/sql/docs/postgres/create-instance
- Cloud Run connect to Cloud SQL: https://docs.cloud.google.com/sql/docs/postgres/connect-run
- Cloud Run, secrets: https://docs.cloud.google.com/run/docs/configuring/services/secrets
- Cloud Run, deploy from source code: https://docs.cloud.google.com/run/docs/deploying-source-code
- Cloud SQL Auth Proxy: https://docs.cloud.google.com/sql/docs/postgres/connect-auth-proxy
- Pricing: https://cloud.google.com/sql/pricing and https://cloud.google.com/run/pricing
