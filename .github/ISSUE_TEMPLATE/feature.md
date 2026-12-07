---
name: Feature
about: One feature slice, built from an accepted brief in docs/en/briefs/
title: "F-NNN: "
labels: enhancement
---

## Brief

`docs/en/briefs/<YYYY>/<MM>/<YYYY-MM-DD>-F-NNN-<slug>.md`

## Goal

<!-- One sentence from the brief: one actor, one result. -->

## Acceptance criteria

<!-- One line for each label in the brief. -->
- [ ] AC-1:

## Build order

<!-- One pull request for each step. Only the last step writes "Closes #<this issue>". -->
| Step | Pull request | Branch |
|---|---|---|
| 1 | | `feat/<issue>-1-<slug>` |

## Review

- [ ] This feature changes money, concurrency, or the schema. A fresh session reviews each such pull request.
