# 0010: English documents for agents, a Vietnamese translation for the owner

Status: Accepted
Date: 2026-12-05
Amends: 0002

## Context

Until now, every document in `docs/` was in Vietnamese. Agents read these documents at the start of each step: the intake, the briefs, the business rules, and the plans. Vietnamese text takes more tokens than the same text in English, so each step spent more tokens and time on reading.

The owner reads and checks the documents in Vietnamese. The owner asked for two parts on 2026-12-05: English for the agents, and a Vietnamese copy that Hydrogen or Haiku translates.

## Options

1. **Keep Vietnamese only.** No work. Agents keep paying the token cost on every read.
2. **English source in `docs/en/`, Vietnamese translation in `docs/vi/`.** Agents read and edit only `docs/en/`. A script translates each changed file into `docs/vi/`. Cost: one translation run per changed document, and the owner reads a machine translation.
3. **Vietnamese source, English translation for agents.** The owner keeps editing the source. Risk: an agent edits a translation, or works from a stale one.

## Decision

Choose option 2. Reason for the decision: agents edit documents in almost every pull request, so the file they edit must be the source. The owner edits documents rarely, and an agent ports those edits.

## Consequences

- `docs/en/` is the source. `docs/en/requirements/intake-monsport-v1.md` is the source of truth for requirements, in place of the Vietnamese file that ADR 0002 names. ADR 0002 stays in force for everything else.
- The first English version of each document is a translation of the Vietnamese original by Hydrogen (`gemini-4-hydrogen-medium`). The Vietnamese originals became the first `docs/vi/` files.
- `docs/vi/` mirrors the Markdown files of `docs/en/` at the same paths. File names stay the same in both trees, so a link or a path changes only in its `en` or `vi` part.
- Each `docs/vi/` file starts with a stamp that holds the hash of its `docs/en/` file. `node scripts/docs-vi.mjs --check` runs in `pnpm check` and fails when a `docs/vi/` file is missing, stale, or has no `docs/en/` file.
- The `pr-gates` workflow runs the same check, because `ci.yml` skips its check job for a change to `docs/` only.
- `pnpm docs:vi` translates the stale files. It runs agy on Hydrogen through `scripts/agy-run.mjs`. When agy fails, it runs Claude Code on Haiku (`claude-haiku-5-5`). The translator writes a draft, so a failed run leaves the `docs/vi/` file as it was.
- `pnpm docs:vi` never overwrites or removes a `docs/vi/` file without a stamp, because a person may have written it.
- Files that are not Markdown (pictures, the HTML prototype) are in `docs/en/` only. The `docs/vi/` files point to them there.
- When the owner edits a `docs/vi/` file, an agent ports the change to `docs/en/`, then runs `node scripts/docs-vi.mjs --stamp <path>` to keep the owner's text.
- `docs/200lab/` is local and not in git, so it stays where it is.
