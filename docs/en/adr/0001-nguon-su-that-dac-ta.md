# 0001: Technical specification lives in the repo

Status: Superseded by 0002
Date: 2026-10-16

## Context

The MON-Sport specification lives in the vault, in `9. ke-hoach-web-app-dat-san-ghep-nguoi-thanh-toan.md` (663 lines). A coding agent only sees what is in the repo. CI and automated runs on other machines cannot read the vault. `AGENTS.md` points to the absolute path `D:\projectMONSPORT\...`, so only this machine can read it.

File `9.` mixes two kinds of content: the technical part (architecture, design, data, API, acceptance) and the planning part (pending decisions, roadmap, effort hours, cost, risks). The agent only needs the technical part to write code.

## Options

1. **Copy the technical part into the repo.** Copy §3–§6 and §9 into `docs/en/spec/`. The repo is the source of truth for the technical part. The vault keeps the planning part. Cost: both places must be kept in sync when editing.
2. **Keep it in the vault.** `AGENTS.md` points to the absolute path. No copying effort. Risk: CI, other machines, and other people cannot read it. Specification changes do not go through review.
3. **Copy all of file `9.` into the repo.** A single source. Risk: the agent reads a lot of context not needed for code, such as effort hours and cost.

## Decision

Choose option 1. Reason for the decision: the agent, CI, and reviewers all see the same specification, and every specification change goes through a PR together with the code.

## Consequences

- `docs/en/spec/dac-ta-ky-thuat.md` is the source of truth for the technical part. Section numbers stay as in the original: `§4` design, `§5` data, `§6` API, `§9` acceptance.
- Edit the technical part in the repo first, then edit the vault.
- Any decision that changes the specification from the original is recorded in the "Decisions differing from original" table at the top of the specification file.
- Each feature has a brief in `docs/en/briefs/`. The brief excerpts the sections of the specification that the feature uses.
- References to other documents (`7.`, `8.`, `4.2`) still point to the vault. When a reference blocks coding, copy that section into `docs/en/spec/`.
