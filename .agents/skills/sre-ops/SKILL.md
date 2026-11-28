---
name: sre-ops
description: SLOs, burn-rate alerts, incident response, and postmortems for a web service. Use when you define or check an SLO, triage a production alert or a 5xx spike, decide between rollback and hotfix, or write a postmortem.
---

# SRE operations

## 1. SLO

An SLI is good events divided by valid events, measured where the user meets the service (the load balancer or the API edge).

- Define "good" and "valid" in words first. A 429 from your own rate limit, or a 5xx from a health probe, is a choice: write down whether it counts.
- Latency SLI: the share of valid requests faster than a threshold (for example p95 < 800 ms on `/api`), not an average.
- A 30-day window. Error budget = (1 - target) x window. 99.5% over 30 days = 3.6 hours.
- Start with a target the service meets today. Raise it later.

Burn-rate alerts (multi-window; an alert needs both windows over the rate):

| Severity | Long window | Short window | Burn rate | Budget gone in |
|---|---|---|---|---|
| Page | 1h | 5m | 14.4x | about 2 days |
| Ticket | 6h | 30m | 6x | about 5 days |

Error budget policy: when the budget is gone, feature work stops and reliability work comes first until the window recovers.

## 2. Severity

| Level | Meaning | Response |
|---|---|---|
| P0 | Service down, data loss, or a security breach | Now. Stop other work |
| P1 | A core flow broken, or error rate over 50%, or latency 10x | Within 1 hour |
| P2 | A minor flow broken, a workaround exists | Within 4 hours |
| P3 | Cosmetic | Next planned work |

## 3. Incident steps

1. Detect and triage (0 to 5 min): state the symptom, the start time, the severity, and the last deploy time.
2. Investigate (5 to 30 min): read logs and metrics from the start time. Compare with the last deploy diff.
3. Mitigate first, find the root cause later:
   - Caused by a recent deploy: roll back to the last good revision.
   - Caused by infrastructure (quota, instance, database connections): scale, restart, or fail over.
   - Caused by a code bug that rollback cannot fix (for example, after a migration): hotfix through the normal pull request path, smallest diff.
   - Caused by an external dependency: turn on the fallback, tell users, wait.
4. Verify: the SLI is back to baseline, the failing request now passes, and no new error appears. Watch 30 minutes.
5. Postmortem within 48 hours (template below).

An agent never runs a destructive or state-changing cloud command (delete, rollback, scale, secret change) on its own. It proposes the command and the person on call runs it.

## 4. Postmortem template

```markdown
# Postmortem: <title> (<P-level>, <date>)
## Summary
<2 sentences: what users saw, for how long.>
## Timeline (UTC)
- <time> introduced: <commit or change>
- <time> detected: <how>
- <time> mitigated: <action>
- <time> resolved
## Root cause
<What failed. Why. Why tests, review, or alerts did not catch it.>
## Impact
<Users or requests affected, data affected, duration.>
## Actions
| Action | Type (detect / prevent / mitigate) | Owner | Due |
|---|---|---|---|
```

Blameless: name the system and the gap, not a person.

## In MONSPORT

- The API runs on Cloud Run. `.github/workflows/deploy.yml` deploys on each merge to `main` and rolls back a failed deploy by itself. The `deployer` agent checks each deploy. This skill covers what comes after: alerts, incidents, and SLOs.
- Signals: `pnpm maintain --dry-run --once` reads the 4 signals of `scripts/maintain-bands.json` and the open `maintain` issues. `/api/health` must answer `{"status":"ok","db":"up"}`. The SLO gaps are listed in `docs/design/ke-hoach-maintain.md`, section "Khoảng trống để tính SLO".
- Read with `gh run view`, `gcloud run services describe`, `gcloud run revisions list`, and `gcloud run services logs read monsport --region asia-southeast1 --limit 50` (`docs/deploy-gcp.md`). On Windows, `gcloud` is `gcloud.cmd`: a `gcloud logging read` filter with `>` goes through `cmd.exe` and becomes a redirect. Avoid `>` in that filter, or let `scripts/maintain.mjs` read the logs. Never run a `gcloud` command that deploys, deletes, updates, or rolls back, and never change a secret. Write the exact command for the owner.
- A rollback of the service does not undo a migration. When a migration ran, check that the old revision works with the new schema before you propose the rollback.
- The `sre` subagent writes no file. It returns the postmortem draft. The session model saves it as `docs/postmortems/<yyyy-mm-dd>-<slug>.md` and adds each action to `PROGRESS.md` or a GitHub issue.

Adapted from agency-agents (MIT). See `.agents/skills/NOTICE-agency-agents.md`.
