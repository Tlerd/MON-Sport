---
name: security-scan
description: Fixed nine-category security scan of a diff or a codebase, a finding format with severity and deadline, and a secret-leak runbook. Use when you review a pull request that touches auth, tokens, secrets, logging, CORS, SQL, or personal data, or when a secret leaks.
---

# Security scan

## 1. Scan

Scan every changed file for each category. Report each category, even when it is clean, so the reader sees what you checked.

| # | Category | Severity | Look for |
|---|---|---|---|
| 1 | Hardcoded secrets | Critical | Keys, passwords, tokens, connection strings with a password, private keys in code, tests, fixtures, or docs |
| 2 | Insecure fallbacks | Critical | `process.env.X \|\| "default"` for a secret; a secret that is optional at boot. Fail fast instead |
| 3 | Sensitive data in logs | High | Logging a request body, headers, tokens, passwords, OTP codes, phone numbers, emails |
| 4 | JWT weaknesses | Critical | `alg: none`, an algorithm taken from the token, missing `exp`, `aud`, or `iss` checks |
| 5 | Insecure token storage | High | Tokens in `localStorage`; cookies without `HttpOnly`, `Secure`, `SameSite` |
| 6 | Data exposure in responses | High | Returning a whole database row; password hashes, internal ids, other users' data; stack traces |
| 7 | Permissive CORS | High | `*` with credentials; reflecting the `Origin` header |
| 8 | Injection | Critical | SQL by string concatenation (`$queryRawUnsafe`, `$executeRawUnsafe`, `Prisma.raw` with input; tagged `$queryRaw` is safe); shell commands built from input |
| 9 | Personal data in URLs | High | Email, phone, tokens, or ids of a person in a query string or a path that gets logged |

Also check:

- Authorization: every route that reads or changes a record checks that the caller owns it or has the role. A missing check is Critical.
- Rate limit on login, OTP, and password reset routes.
- Input is validated at the trust boundary (a Zod schema or a DTO), and the validated value is the one used.

## 2. Finding format

```
[SEVERITY] <category> | <file>:<line>
Risk: <one sentence: who can do what>
Fix: <the exact code change>
```

Deadlines: Critical 24 h (blocks merge), High 72 h (blocks merge), Medium 1 week, Low next planned work.

Start the report with the count by severity and the nine category results. Do not report a style issue as a security finding.

## 3. Secret-leak runbook

Order matters. Do the steps in this sequence:

1. Rotate the secret at the provider first. Until then, the leak is live.
2. Put the new secret in the secret manager. Deploy, and confirm the service runs on the new one.
3. Revoke the old secret.
4. Read the provider's audit log for use of the old secret from the leak time to the revoke time.
5. Remove the secret from git history only after step 3, and tell every clone owner to clone again. History removal does not undo the leak; rotation does.

An agent does steps 4 and the write-up. A person does steps 1 to 3 and 5, because they change accounts or rewrite history.

## 4. Personal data

For a change that adds a field with personal data, state in the pull request: what the field is, why the feature needs it, who can read it, how long it is kept, and how it is deleted when the user asks. A field with no deletion path is a High finding.

## In MONSPORT

- `pnpm check` already runs gitleaks with `.gitleaks.toml`. This scan covers what a regex cannot: fallbacks, logs, authorization, and data in responses.
- Sign-in uses Google and OTP (`docs/en/adr/2026/10/2026-10-23-0007-dang-nhap-google-va-otp.md`), and the MCP server uses access tokens (`docs/en/adr/2026/11/2026-11-03-0008-mcp-cho-ai-dat-san.md`). Check OTP rate limits and expiry, and that an MCP token can reach only its own user's data.
- Personal data in v1: names, phone numbers, emails, and booking history. A log line or a `maintain` issue never holds them.
- A change that touches personal data is a heavy step in `AGENTS.md`.
- In a Reviewer round, Critical and High count as `high`, and Medium counts as `medium`. Medium or higher blocks the merge, as `REVIEW.md` says. The deadlines above apply only to findings outside a pull request.

Evals: `evals/README.md` holds a planted route file and its answer key. Run it after you edit this skill.

Adapted from agency-agents (MIT). See `.agents/skills/NOTICE-agency-agents.md`.
