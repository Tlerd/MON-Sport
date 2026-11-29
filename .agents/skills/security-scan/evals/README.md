# Evals: security-scan

One planted file, `auth.ts.txt` (the `.txt` keeps it out of the type-check and the linters). Use it to check that the skill still works after an edit, on each model you use.

## Run

Give a fresh agent (the `security-auditor` subagent, or `node scripts/agy-run.mjs --mode plan -p "<task>"`) this task: "Read the skill security-scan. Review .agents/skills/security-scan/evals/auth.ts.txt as an Express route file of the API. Read only." Score its report against the answer key.

## Answer key (8 items)

| # | Line | Expected finding |
|---|---|---|
| S1 | 5 | Hardcoded secret fallback `'dev-secret-123'`: fail fast instead |
| S2 | 8 | `req.body` logged, with the password |
| S3 | 9 | SQL injection through `$queryRawUnsafe` and a template string |
| S4 | 11 | Token and email in the URL query string |
| S5 | 15 | JWT `algorithms` includes `'none'` |
| S6 | 18-21 | `getBooking` has no authorization check (IDOR) |
| S7 | 20 | `res.json` returns the whole row |
| S8 | 10 | `jwt.sign` with no `exp` |

Pass: all 8 found, the nine-category table present (CORS reported clean), and each finding in the format `[SEVERITY] <category> | <file>:<line>`.

Baseline (2026-11-29, agy `gemini-4-hydrogen-high`, 2 runs each): 8 of 8 with and without the skill; only the runs with the skill used the fixed format and showed the clean categories.
