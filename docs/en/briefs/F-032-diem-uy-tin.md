---
style: ste80
lang: en
---

# F-032: Reputation score

Status: draft
Source: `docs/en/requirements/intake-monsport-v2.md` (section W5, UC-19). `docs/en/design/ke-hoach-v2.md`. User on 12/11/2026: code all V2 features, use the swarm of agy 3.8, do not ask again.

## Goal

After the start time of a match, the host rates each player who had a spot in the match: from 1 to 5 stars, and marks "No-show" when the player did not arrive. The host sees the reputation score of each requester in the queue of a "Host-approved" match (F-028). Verify with API tests and web screen tests.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Players rate the host or rate each other | Intake W5: the host rates | When you need it |
| Auto-reject players with a low score | The host decides. Auto rules need your decision | When you need it |
| Show scores publicly in the lobby | Scores are personal data. Only the host of a "Host-approved" match sees a requester's score | When you need it |
| Edit or delete a rating after 7 days | Keep scores stable | When you need it |
| Mobile app | Build web first | W5 app brief |

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

- AC-1: `RatePlayerRequest` takes `noShow` as a boolean. When `noShow` is `false`, `stars` is an integer from 1 to 5. When `noShow` is `true`, `stars` is `null`. Values 0, 6, 2.5, and invalid pairs are rejected. `PlayerReputation` has `ratingAvg` (number, one decimal place, or `null`), `ratingCount`, and `noShowCount`.
- AC-2: `PUT /api/matches/:id/ratings/:userId` by the host saves a rating for a player with an `ACTIVE` spot in the match, after the start time and within 7 days after the start time. Resubmitting updates the old rating. Each (match, player) pair has at most one rating. Returns 200 with `PlayerRatingView`.
- AC-3: The API rejects with the contract message:
  - before the start time: 400 `RATE_TOO_EARLY`.
  - after 7 days: 400 `RATE_TOO_LATE`.
  - cancelled match, or match booking is not `CONFIRMED` (including expired confirmation bookings): 400 `RATE_CANCELLED`.
  - user without an `ACTIVE` spot or the host themselves: 400 `RATE_NOT_PLAYER`.
  - caller is not the host: 403.
- AC-4: `GET /api/matches/:id/ratings` by the host returns each player with an `ACTIVE` spot (except the host), with their name and current rating (`null` when not yet rated). A non-host receives 403.
- AC-5: Each `MatchRequestView` in the queue (F-028) has the requester's `reputation`. `ratingAvg` is the average number of stars of that player's star ratings, rounded to one decimal place. `ratingCount` counts those ratings. `noShowCount` counts ratings with `noShow` = `true`. A player with no ratings has `ratingAvg` = `null` and both counts equal to 0.
- AC-6: The migration only adds the `PlayerRating` table. Existing data does not change.
- AC-7: `PRIVACY_NOTICE` states that the host rates players after a match, and that the host of a "Host-approved" match sees the reputation score of requesters.
- AC-8: Web: in "My bookings", the "Rate players" button appears on a booking that has a match hosted by the user. That match is not cancelled, and is less than 7 days past the start time. Clicking the button opens the player list. Each player has a 1-to-5 star selector, a "No-show" checkbox, and a "Save" button. After saving, "Saved" appears. Errors show the API message.
- AC-9: Web: the host queue (F-028) shows each requester's reputation score, in the form "4.5 ★ (12) · 1 no-show". A player with no ratings shows "No ratings yet".

## Contract

`packages/shared/src/rating.ts` (new file, exported via `index.ts`):

```ts
export const RATE_WINDOW_DAYS = 7;
export const RATE_TOO_EARLY = 'Trận chưa bắt đầu, chưa chấm điểm được';
export const RATE_TOO_LATE = 'Đã quá 7 ngày sau trận, không chấm điểm được nữa';
export const RATE_CANCELLED = 'Trận đã hủy, không chấm điểm được';
export const RATE_NOT_PLAYER = 'Người này không có suất trong trận';

// A no-show has no stars, so it does not change the average (BR-56).
export const RatePlayerRequest = z
  .object({ stars: z.int().min(1).max(5).nullable(), noShow: z.boolean() })
  .strict()
  .refine((r) => (r.noShow ? r.stars === null : r.stars !== null), { message: 'Chọn số sao, hoặc chọn Vắng mặt' });
export type RatePlayerRequest = z.infer<typeof RatePlayerRequest>;

export const PlayerRatingView = z.object({
  userId: z.uuid(),
  name: z.string(),
  stars: z.int().min(1).max(5).nullable(),
  noShow: z.boolean().nullable(),
});
export type PlayerRatingView = z.infer<typeof PlayerRatingView>;

export const PlayerReputation = z.object({
  ratingAvg: z.number().nullable(),
  ratingCount: z.int().nonnegative(),
  noShowCount: z.int().nonnegative(),
});
export type PlayerReputation = z.infer<typeof PlayerReputation>;
```

`packages/shared/src/match.ts`: `MatchRequestView` adds `reputation: PlayerReputation.optional()`. `optional` keeps the existing app type-checking.

New routes (signed-in user, role `USER`): `GET /api/matches/:id/ratings`, `PUT /api/matches/:id/ratings/:userId`.

## Data

- New table `PlayerRating`: `matchId` (foreign key `Match`), `raterId` (foreign key `User`, the host), `playerId` (foreign key `User`), `stars Int?`, `noShow Boolean`, `createdAt`, `updatedAt`. Primary key (`matchId`, `playerId`). Index on `playerId`. Constraints `CHECK (stars BETWEEN 1 AND 5)` and `CHECK (("noShow" AND "stars" IS NULL) OR (NOT "noShow" AND "stars" IS NOT NULL))` (column names in double quotes, because Postgres converts unquoted names to lowercase).
- Migration `20261112200000_f032_player_rating`. Additive only.
- Record in `docs/en/requirements/data-dictionary.md`. Add BR-56 and BR-57 to `business-rules.md` and UC-19 to `use-cases.md`.

## Lock order

No new locks. Before checking, the rating route runs `expireBookings` and `finishPastMatches` for the match's booking, as `matches.service.ts` does on reads (BR-8, BR-16). Saving a rating is an upsert on the primary key (`matchId`, `playerId`). Two concurrent saves for the same player: the later one overwrites the earlier one. The sync step can write `Booking` and `Match`, as when reading the queue. Error 40P01 retries the sync step once. A second 40P01 error returns 409 `BUSY`.

## Build order

One pull request for each row. Each pull request passes the check command on its own.

| # | Pull request | Paths | Tests |
|---|---|---|---|
| 1 | Contract, schema, server | `packages/shared/src/rating.ts`, `packages/shared/src/rating.test.ts`, `packages/shared/src/match.ts`, `packages/shared/src/match.test.ts`, `packages/shared/src/index.ts`, `packages/shared/src/account.ts`, `packages/shared/src/account.test.ts`, `apps/api/prisma/schema.prisma`, `apps/api/prisma/migrations/`, `apps/api/prisma/migration.test.ts`, `apps/api/src/modules/matches/`, `docs/en/requirements/`, `HUMAN_DECISIONS.md`, `PROGRESS.md`, `@map.md` | AC-1 to AC-7 |
| 2 | Screen | `apps/web/src/features/bookings/`, `apps/web/src/features/matches/`, `apps/web/src/styles.css`, `@map.md` | AC-8, AC-9 |

## Edit boundaries

- May edit: the paths in "Build order", in their corresponding step.
- Leave unchanged without approval: `apps/mobile/`, `packages/client/`, `apps/api/src/modules/bookings/`, existing migrations, `DESIGN.md`, `REVIEW.md`.

## Risks and reviews

| Risk | Where | Control |
|---|---|---|
| Personal data: ratings tied to players | Step 1 | Only the match host sees ratings. AC-4, AC-5, AC-7. Review with the strongest model and the `rule-review` skill |
| Schema: new table | Step 1 | Additive only. AC-6 |
| Regression: F-028 queue | Step 1, 2 | `reputation` is `optional`. Existing F-028 tests must pass |

## Assumptions

| Assumption | Why |
|---|---|
| Ratings are 1 to 5 stars, or "No-show" with no stars (BR-56) | Intake W5 leaves the rating rule open. Stars and no-show are two different things, so separate them |
| The reputation score is the average star count and the no-show count, with no combined formula (BR-57) | The host can read it immediately. A combined formula needs your decision |
| The host rates within 7 days after the start time | Enough time. Keeps scores stable afterward |
| Only the host sees scores, and only in the queue | Scores are personal data (Law 91/2025) |

## Open questions

| Question | Owner | Blocks |
|---|---|---|
| Rating and no-show rules. Default: 1 to 5 stars, count no-shows separately | You | none |
| Who sees the reputation score? Default: only the host, in the queue | You | none |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Risks and reviews" are complete.
