# 0002: The intake is the source of truth for requirements

Status: Accepted
Date: 2026-10-16
Supersedes: 0001

## Context

ADR 0001 selected `docs/en/spec/dac-ta-ky-thuat.md` as the source of truth. That specification was copied from the vault. It targeted match pairing and VietQR payments, and included many sections for v0.3 and v0.4.

On 16/10/2026, you decided to redo the requirements from scratch. The first version needs permissions for admin, venue owner, and user. Users book courts, and venue owners confirm manually. The app does not collect payments yet. The first version runs as a pilot at 3 units, and later becomes the production version.

## Options

1. **Edit the old specification.** Keep the §3–§9 structure. Risk: the payment section, quorum mode, and reputation score remain in the file and pull agents toward them.
2. **Re-interview with `ba-kit`, and use the old document for reference only.** The new intake contains only what you answered. Cost: we must rewrite the data model and API.

## Decision

Select option 2. Reason for the decision: each sentence in the intake traces back to one of your answers, so agents do not write code based on old decisions that you dropped.

## Consequences

- `docs/en/requirements/intake-monsport-v1.md` is the source of truth for requirements.
- `docs/en/spec/dac-ta-ky-thuat.md` and `docs/en/briefs/F-001-tao-tran-kem-dat-san.md` are for reference only. Do not write code based on those two files.
- Subsequent requirements documents (use cases, data model, API) are written with the `ba-docs` skill from the intake, and live in `docs/en/requirements/`.
- Each new brief in `docs/en/briefs/` traces back to the intake.
- The tech stack stays unchanged: NestJS, React + Vite, PostgreSQL on Supabase, Prisma 7, Zod.
