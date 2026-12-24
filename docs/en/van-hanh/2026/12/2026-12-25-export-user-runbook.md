---
style: ste80
lang: en
---

# Export user data with export-user

This runbook exports one user's personal data for a Data Subject Access Request (DSAR) or a legal audit.

The `export-user` subcommand prints the full JSON document to standard output and records one row in the `DataRequest` table.

## Security rules

- Run `export-user` only on an operator's machine over Cloud SQL Auth Proxy.
- Never run `export-user` as a Cloud Run job or write its output to Cloud Logging.
- Never save the output file inside the Git repository (`D:\MON-Sport`).
- Write the output directly to a directory outside the repository, such as `C:\monsport-exports\`.
- Delete the exported file after you deliver it through the approved channel.

## Prerequisites

- Google Cloud CLI (`gcloud`) with access to the project and Secret Manager.
- Cloud SQL Auth Proxy (`cloud-sql-proxy.exe`) from `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`.
- Rust toolchain (`cargo`) in `D:\MON-Sport`.

## Steps

1. Open a PowerShell window outside the repository or in `D:\MON-Sport`.
2. Sign in to Google Cloud Application Default Credentials if your session expired:

```powershell
gcloud auth application-default login
```

3. Read the Cloud SQL connection name and database password into variables:

```powershell
$Project = "<project-id>"
$Conn = gcloud sql instances describe monsport-db --project=$Project --format="value(connectionName)"
$DbPass = ((gcloud secrets versions access latest --project=$Project --secret=monsport-database-url) -split "[:@]")[2]
```

4. Open a second PowerShell window and start Cloud SQL Auth Proxy on port 5433:

```powershell
.\cloud-sql-proxy.exe --port 5433 $Conn
```

5. In the first window, create an output directory outside the repository and run `export-user`:

```powershell
$ExportDir = "C:\monsport-exports"
New-Item -ItemType Directory -Force -Path $ExportDir | Out-Null
$UserId = "<user-uuid>"
$Requester = "<operator-name>"
$Basis = "<dsar-or-legal-basis>"
$env:DATABASE_URL = "postgresql://monsport:$DbPass@localhost:5433/monsport"
cargo run --manifest-path apps/api-rs/Cargo.toml --bin monsport-api -- export-user --id $UserId --requester $Requester --basis $Basis | Out-File -FilePath "$ExportDir\$UserId.json" -Encoding utf8
```

6. Clear the connection string and password variables from memory:

```powershell
Remove-Item Env:DATABASE_URL
Remove-Variable DbPass
```

7. Stop the Cloud SQL Auth Proxy window with `Ctrl+C`.
8. Check that `$ExportDir\$UserId.json` is valid JSON and holds no password or token hashes.
9. Deliver the file to the requester through the approved channel, then delete `$ExportDir\$UserId.json`.
