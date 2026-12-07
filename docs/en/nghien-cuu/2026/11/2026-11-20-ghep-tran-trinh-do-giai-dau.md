# Research: matchmaking, skill rating, tournaments, and location-based venue search

Date: 2026-11-20. This is a reference document, not a requirements specification. The intake remains the source of truth (`docs/en/adr/2026/10/2026-10-16-0002-nguon-su-that-intake.md`). Tournaments, ratings, and location-based venue search are not yet in the V1 and V2 intakes. The intake must be updated and rules finalized in `HUMAN_DECISIONS.md` before writing a brief.

## Short conclusion

- Matching players to matches: MONSPORT does not currently need the Hungarian algorithm. Players choose matches themselves in the Lobby. What is needed is a fit score function to sort suggested matches.
- Measuring skill level: use a Bayesian rating system for teams, such as OpenSkill (from the same family as TrueSkill). One algorithm works for singles, doubles, and team football.
- Tournaments: separate two numbers.
  - Rating measures strength. Used for matchmaking and seeding.
  - Ranking points reward seasonal performance, similar to BWF's approach.
- Searching venues within a 5–10 km radius: use the Haversine formula, or `earthdistance` or PostGIS in Postgres. Automatically expand the radius when few results are returned.

## 1. The Hungarian algorithm and matchmaking

The Hungarian algorithm (Kuhn–Munkres, abbreviated KM) solves the assignment problem. Given n people and n tasks, each pair has a cost. The algorithm finds a 1-to-1 matching with the minimum total cost. Its time complexity is O(n³).

How Grab uses it:

- Grab's engineering blog treats matching drivers with passengers as a minimum-cost bipartite matching problem, solved with KM.
- A PVLDB 2021 paper by Grab-NUS speeds up KM by computing costs only when needed (Incremental KM).
- Grab states that the production system considers over 40 factors. Grab has not disclosed whether the production system uses exact KM.

Why Grab needs it while MONSPORT does not yet:

| Hungarian is useful when | Grab | MONSPORT currently |
|---|---|---|
| A central system decides who goes with whom | Yes | No. Players choose matches themselves |
| Many requests arrive at once, batched together | Yes, every few seconds per batch | Few requests, spread out |
| 1-to-1 matching | Yes | No. One match has multiple slots |
| Clearly measurable cost | Yes (pickup time) | Unclear: skill level, time, area, preferences |

Instead of Hungarian: a fit score function for the Lobby. Compute the score of each open match for each player, then sort in descending order:

```
fit = w1·trình_độ + w2·khoảng_cách + w3·giờ + w4·uy_tín

trình_độ     = 1 − |2p − 1|     p = xác suất người này thắng mặt bằng của trận
khoảng_cách  = exp(−d / 5 km)
giờ          = 1 khi trận nằm trong khung giờ người đó hay chơi, giảm dần khi lệch xa
uy_tín       = điểm uy tín F-032 / 100
```

`trình_độ` equals 1 when p = 0.5, meaning an evenly matched game. TrueSkill has a similar metric called "match quality": the probability of a draw between the two sides according to the model. Initially set the weights w manually. Later tune them based on the rate of players clicking "Join".

When an actual matching algorithm is needed:

| Future feature | Problem | Algorithm |
|---|---|---|
| "Quick match": many players click at once, the system places them into open slots | Bipartite matching, multiple slots per match | Hungarian (each open slot is a column) or min-cost flow |
| Pairing doubles partners from an unattached group of players | Unipartite matching | Edmonds' blossom (maximum-weight matching) |
| Both match hosts and players have preference lists | Stable matching | Gale–Shapley (deferred acceptance) |
| Splitting 10–14 pickup football players into 2 balanced teams | Set partitioning | Try all combinations: 10 players have 126 ways. For larger groups, use a snake draft. Pick the split whose win probability is closest to 50%, not just comparing total ratings |

## 2. How Arena of Valor and MOBA games do matchmaking

Garena has not published the matchmaking algorithm of Arena of Valor (Liên Quân). Arena of Valor is the international version of Honor of Kings (Tencent). What is publicly documented:

- Honor of Kings: Wikipedia notes that the game matches players by rank tier and win rate.
- Riot (League of Legends) is the clearest public source for MOBA games.
  - The system balances 3 goals: fair matches, preferred positions, and fast queues.
  - A fair match is one where both teams have similar average MMR. Each team has roughly a 50% ±1% chance of winning.
  - The longer a player waits, the further the system searches from the player's MMR.
- Tencent, Cupid paper (2024): after grouping 10 players, re-assign teams and positions so the match is more balanced.
- EA, EOMM paper (2017): match players to keep them playing longer, not just for match fairness. The final step uses minimum-weight pairing.

The common framework of MOBA games is a queue ticket plus an expanding search window:

```
Mỗi người hoặc nhóm vào hàng = 1 vé: {MMR, server, vị trí muốn, giờ vào hàng}
Chia hàng chờ theo server và chế độ chơi
Mỗi vài giây:
  lấy vé chờ lâu nhất
  W = W0 + a · thời_gian_chờ              cửa sổ nới dần
  gom đủ 10 người có |MMR − MMR_vé| ≤ W
  chia 2 đội: chênh MMR trung bình nhỏ nhất, đủ vị trí
  xác suất thắng dự đoán trong khoảng 50% ± x  → tạo trận, nếu không thì chờ tiếp
```

Applied to MONSPORT:

| Arena of Valor | MONSPORT |
|---|---|
| Regional servers (for low ping) | Area: district, city, or geographic grid cell |
| MMR | Rating (OpenSkill) |
| Expanding MMR window on long waits | Expanding radius 5 → 7.5 → 10 km, and expanding skill gap |
| Position (mid lane, jungle) | Team position (goalkeeper), dominant hand in doubles |
| Immediately enters match once matched | Must also have an available court at the right time |

Games match within seconds and start immediately. Sports require an available court, scheduled times, and travel time. Therefore, MONSPORT fits a "suggest and let players choose" approach better than "click Find Match and wait".

## 3. Measuring skill level: major rating systems

### 3.1 Elo (chess, FIDE)

```
E_A  = 1 / (1 + 10^((R_B − R_A) / 400))     điểm kỳ vọng của A
R_A' = R_A + K · (S_A − E_A)                S = 1 thắng, 0.5 hòa, 0 thua
```

- At a 400-point difference, the stronger side has an expected score of about 0.91.
- FIDE uses 3 K-factors:
  - K = 40 for new players, until they complete 30 games.
  - K = 20 for players below 2400.
  - K = 10 for 2400 and above.
- For players below 2650, a difference greater than 400 points is treated as 400.
- Example: A (1500) plays B (1700), K = 32. E_A = 0.24.
  - A wins: A gains 24, rising to 1524.
  - A loses: A loses 8, dropping to 1492.

Elo is simple, and the total points of both sides remain constant. However, Elo does not track how certain a player's rating is. New players and returning players change points at the same rate. Elo is only for 1-vs-1 matches.

### 3.2 Glicko and Glicko-2 (Mark Glickman)

Glicko adds rating deviation (RD). The less data there is, the larger the RD, and the faster the rating changes.

```
q     = ln(10) / 400
g(RD) = 1 / sqrt(1 + 3·q²·RD² / π²)
E     = 1 / (1 + 10^(−g(RD_j)·(r − r_j) / 400))
d²    = 1 / (q² · Σ g(RD_j)² · E · (1 − E))
r'    = r + q / (1/RD² + 1/d²) · Σ g(RD_j)·(s_j − E)
RD'   = sqrt(1 / (1/RD² + 1/d²))
Nghỉ t kỳ:  RD = min(sqrt(RD² + c²·t), 350)
```

- A new player starts with r = 1500 and RD = 350.
- RD = 50 means true strength lies within r ± 100, with 95% confidence.
- Glicko-2 adds volatility σ. Inconsistent players have more volatile ratings. A constant τ (from 0.3 to 1.2) limits how fast σ changes.

### 3.3 TrueSkill (Microsoft) and OpenSkill

TrueSkill:

- Each player's skill level is a normal distribution N(μ, σ²). Defaults are μ = 25 and σ = 25/3.
- Performance in a match equals skill level plus a noise term β. A team's performance equals the sum of its members' performances.
- After each match, μ and σ are updated via Bayesian inference. Players with larger σ change more.
- The displayed value is the conservative estimate μ − 3σ. The system is about 99% confident that true strength is above this number. New players start from 0 and increase gradually.
- TrueSkill works for singles, doubles, teams, and multi-team matches ranked 1st, 2nd, 3rd.

OpenSkill is based on the paper by Weng and Lin (JMLR 2011):

- Uses the same μ/σ idea, but with simpler update formulas that do not require factor graphs.
- The project describes itself as an open-licensed alternative to TrueSkill.
- The project's paper measured it at roughly 3 times faster than a popular Python TrueSkill library.
- Has an npm package `openskill` for TypeScript.

### 3.4 Racket sports: factoring in score margin

| System | Sport | Key idea |
|---|---|---|
| DUPR | Pickleball | Modified Elo. Predicts the score before the match. Losing while scoring more points than predicted can still raise the rating. Also includes a "reliability" score from 1 to 100% |
| UTR | Tennis | Based on percentage of games won, not just win or loss. Takes a weighted average of up to 30 matches over 12 months. Ignores matches with a gap over 2.00 where the stronger side wins |

This idea can be applied to Elo: replace S (1 or 0) with the share of points won. For example, winning 11–7 gives S = 11/18 ≈ 0.61. The risk is players trying to run up the score, so the impact of the margin must be capped.

## 4. How FIFA and world football calculate ratings

### 4.1 FIFA: the SUM method, used since August 2018

```
P  = P_trước + I · (W − We)
We = 1 / (10^(−dr/600) + 1)      dr = điểm đội mình − điểm đối thủ
```

| I | Match type |
|---|---|
| 5 | Friendlies outside FIFA international match windows |
| 10 | Friendlies during FIFA international match windows |
| 15 | Nations League, group stage |
| 25 | Nations League play-offs and finals, continental qualifiers, World Cup qualifiers |
| 35 | Continental finals, before quarter-finals |
| 40 | Continental finals, from quarter-finals onwards |
| 50 | World Cup, before quarter-finals |
| 60 | World Cup, from quarter-finals onwards |

- W: win = 1, draw = 0.5, loss = 0. Penalty shootout win = 0.75, penalty shootout loss = 0.5.
- Losing in a knockout round of a final competition does not deduct points.
- FIFA does not factor in goal difference or home-field advantage.
- Chess Elo divides by 400, while FIFA divides by 600. The curve is flatter, so the same point difference yields less extreme expectations.

Example: team A (1500 points) plays team B (1600 points) in the World Cup group stage, I = 50. A's We = 0.405.

- A wins: +50 × 0.595 = +29.7.
- Draw: +50 × 0.095 = +4.7.
- A loses: −20.3. This is the group stage, so the rule against deducting points in knockout rounds does not apply.

### 4.2 World Football Elo (eloratings.net)

```
R'  = R + K·G · (W − We)
We  = 1 / (10^(−dr/400) + 1)      đội đá sân nhà được cộng 100 vào dr
```

- K by match type:
  - 60: World Cup finals.
  - 50: continental finals and major intercontinental tournaments.
  - 40: qualifiers and major tournaments.
  - 30: other tournaments.
  - 20: friendlies.
- G by goal difference N:
  - Win by 1 goal: G = 1.
  - Win by 2 goals: G = 1.5.
  - Win by 3 goals: G = 1.75.
  - Win by 4 or more goals: G = 1.75 + (N − 3)/8.

### 4.3 BWF ranking points

- BWF sums the points from the 10 highest-scoring tournaments in the past 52 weeks.
- Higher-tier tournaments and deeper rounds award more points.
- On a tie, the player who entered more tournaments ranks higher.
- This system does not measure strength. It rewards results and consistent participation. ATP and WTA in tennis also accumulate points this way.

Rating and ranking are two different things, and tournaments usually need both:

| | Rating | Ranking (accumulated points) |
|---|---|---|
| What it measures | Current strength | Performance over a period |
| Used for | Matchmaking, seeding, prediction | Seasonal standings, tournament entries, prizes |
| Do losses deduct points | Yes | No. Points only expire after 52 weeks |
| Examples | Elo, Glicko, TrueSkill, DUPR, FIFA SUM | BWF, ATP |

## 5. Tournament formats and associated algorithms

| Format | Best for | Matches or rounds | Algorithm |
|---|---|---|---|
| Round-robin | Small tournaments, 4–8 teams | n(n−1)/2 matches | Round-robin scheduling (Berger tables): fix 1 team, rotate the remaining teams each round |
| Single elimination | Many teams, short time | n − 1 matches | Seed by rating. 8-team bracket: 1–8, 4–5, 3–6, 2–7. If the team count is not a power of 2, top seeds get first-round byes |
| Double elimination | More fairness | 2n − 2 or 2n − 1 matches | Has a winners bracket and a losers bracket |
| Group stage then knockout | World Cup style | Depends on number of groups | Place teams into seeding pots, draw within each pot |
| Swiss system | Many players, few rounds | Roughly log₂(n) rounds | Each round pairs players with equal points, with no rematches. Software uses maximum-weight matching (Edmonds' blossom). FIDE endorses bbpPairings for the Dutch system |
| Americano | Social pickleball and padel | Fixed schedule | Pre-generate a partner rotation schedule so everyone plays with everyone |
| Mexicano | Social pickleball and padel | Scheduled round by round | Round 1 is drawn randomly. From round 2, sort by standings, 4 players per court. Common pairing: 1st with 3rd against 2nd with 4th, avoiding repeat partners |

On ties, common tiebreakers are: head-to-head record, goal/point difference, goals or points scored, then drawing lots. State this order clearly in the rules before the tournament starts.

## 6. Searching venues within a 5–10 km radius

### 6.1 Filtering by radius

Calculate straight-line distance using the Haversine formula:

```
a = sin²(Δφ/2) + cos φ1 · cos φ2 · sin²(Δλ/2)
d = 2R · atan2(√a, √(1 − a))        R = 6371 km, φ = vĩ độ, λ = kinh độ (radian)
```

Choose the implementation based on the number of venues:

| Number of venues | Approach |
|---|---|
| A few hundred to a few thousand | Compute Haversine for all venues. Pre-filter with a bounding box around the point: Δlatitude = r/111 km, Δlongitude = r/(111·cos φ) |
| More, Postgres only | `earthdistance` extension: filter with `earth_box(ll_to_earth(lat, lng), 10000) @> ll_to_earth(...)` using a GiST index. Re-check with `earth_distance`, since the bounding box includes points outside the circle |
| Many geospatial queries needed | PostGIS: `ST_DWithin(location, điểm, 10000)` on the `geography` type (in meters), with a GiST index. Sort nearest venues with `ORDER BY location <-> điểm` |
| Matching and grouping by area | Uber's H3 hexagonal grid: each venue belongs to 1 cell. `gridDisk(ô, k)` returns cells at most k steps from the origin cell. Re-filter by actual distance, because k is grid steps, not meters |

If using PostGIS or `earthdistance`, verify beforehand that Cloud SQL allows enabling that extension.

### 6.2 Ranking, not just by proximity

```
score = w1·exp(−d / 3 km) + w2·có_giờ_trống + w3·có_trận_mở_hợp_trình_độ + w4·đánh_giá_sân − w5·giá
```

### 6.3 Automatically expanding the radius

Start with 5 km. If fewer than N results (e.g., 5) are found, expand to 7.5 km, then 10 km. Each venue card shows the distance, e.g., "3.2 km away". This idea is similar to games expanding the MMR window when players wait too long.

### 6.4 Travel time instead of distance

During city rush hour, traveling 5 km can take 30 minutes. Filter by radius first. Then call a routing API (self-hosted OSRM, or Google Routes) only for the top ~20 venues to keep costs low.

### 6.5 Group matching by area: picking a central venue

When 6–10 people in different locations want to play together, picking a venue is a facility location problem:

- Minimum total distance (1-median): pick the venue with the smallest sum of distances to everyone.
- Fairest (1-center): pick the venue where the farthest person travels the least.
- With few venues, brute-force checking is feasible. For example, 10 people and 200 venues is 2,000 calculations.

### 6.6 Location is personal data

- Only request location permission when the user clicks "Venues near me", not immediately upon opening the app.
- Only use coordinates for that search. If storage is needed, store the area (district or H3 cell), not exact coordinates.
- Allow users to select an area manually when they deny location permission.

## 7. Proposals for MONSPORT

### Phase 1: recording results

- The match host enters the score, and a player from the opposing team confirms within 24 hours.
- Without confirmation, or if disputed, the match is not counted toward rating.
- Only count matches tied to a booking already confirmed by the venue owner. Real matches are harder to fake.
- Each sport has its own rating.

### Phase 2: rating

- Use OpenSkill. One algorithm covers singles, doubles, and 5–7 player teams.
- Initial rating comes from 3 self-declared skill levels (F-039):
  - Low level: μ = 20.
  - Medium level: μ = 25.
  - Good level: μ = 30.
  - All three levels use the same σ ≈ 8.3, large enough for the rating to self-correct quickly.
- Display: map μ − 3σ to 3 or 5 easy-to-understand tiers. Label as "provisional" until the player has about 10 matches.
- For inactive players, increase σ over time, like Glicko.
- The first version does not factor in score margin. Add it later for racket sports, with a cap.
- Anti-abuse:
  - Reduce weight when the same group of people play together repeatedly.
  - Reduce match weight for players with a low reputation score (F-032).
  - If a new player wins decisively, large σ causes the rating to rise quickly on its own. No special rule is needed.

### Phase 3: tournaments

- Use rating for seeding and group draws.
- Add separate tournament (ranking) points:
  - Points per tournament = tournament tier points × round reached.
  - Sum only the best N tournaments within 52 weeks, like BWF.
  - Losses do not deduct points.
- Preferred formats:
  - Football: group stage then knockout.
  - Social pickleball and badminton: Mexicano or Americano.

### Phase 4: matchmaking and venue suggestions

- Sort the Lobby using the fit score function in section 1.
- Suggest venues using section 6: radius filtering, ranking, and automatic radius expansion.
- Only build batched "Quick match" (Hungarian or blossom) when enough players are active at the same time. Suggested threshold: a few dozen requests per time slot in each area.

### How to tell if the rating works well

- Before each match, store the win probability predicted by the model.
- After the match, measure error using the Brier score: the average of (p − outcome)². Log loss can be used instead.
- Test multiple parameter sets (initial σ, β, τ, K) on historical data. Pick the set with the lowest error.

## Sources

Matchmaking:

- Grab: [Using real-world patterns to improve matching](https://engineering.grab.com/using-real-world-patterns-to-improve-matching) and [Grab doesn't always assign the nearest driver](https://www.grab.com/inside-grab/stories/matching-driver-partners-and-riders-allocation/)
- [Abeywickrama, Liang, Tan, PVLDB 14 (2021)](https://www.vldb.org/pvldb/vol14/p1150-abeywickrama.pdf)
- Kuhn (1955), "The Hungarian method for the assignment problem". Gale and Shapley (1962), "College Admissions and the Stability of Marriage". Edmonds (1965), "Paths, trees, and flowers".
- [Riot: Matchmaking and Autofill](https://support.riotgames.com/vi-vn/league-of-legends/gameplay/matchmaking-and-autofill)
- [Wikipedia: Honor of Kings](https://en.wikipedia.org/wiki/Honor_of_Kings)
- [Cupid, re-matchmaking for MOBA games (arXiv 2406.19720)](https://arxiv.org/abs/2406.19720)
- [EOMM: Engagement Optimized Matchmaking (arXiv 1702.06820)](https://arxiv.org/abs/1702.06820)

Rating and ranking:

- FIFA: [Men's World Ranking procedure](https://inside.fifa.com/fifa-world-ranking/procedure-men) and [Wikipedia: FIFA Men's World Ranking](https://en.wikipedia.org/wiki/FIFA_Men%27s_World_Ranking)
- [World Football Elo Ratings: About](https://www.eloratings.net/about)
- [FIDE Rating Regulations](https://handbook.fide.com/chapter/B022024)
- [Glickman, Example of the Glicko-2 system](http://www.glicko.net/glicko/glicko2.pdf) and [Wikipedia: Glicko rating system](https://en.wikipedia.org/wiki/Glicko_rating_system)
- [TrueSkill, NIPS 2006](https://papers.nips.cc/paper_files/paper/2006/file/f44ee263952e65b3610b8ba51229d1f9-Paper.pdf) and [Microsoft Research: TrueSkill](https://www.microsoft.com/en-us/research/publication/trueskilltm-a-bayesian-skill-rating-system/)
- OpenSkill: [arXiv 2401.05451](https://arxiv.org/abs/2401.05451) and [npm openskill](https://www.npmjs.com/package/openskill)
- [DUPR: How your rating is calculated](https://www.dupr.com/post/how-your-dupr-rating-is-calculated)
- [UTR: How the rating is calculated](https://support.universaltennis.com/en/support/solutions/articles/9000151894)
- [BWF: How ranking works](https://bwfbadminton.com/how-ranking-works/)

Tournaments:

- [Sauer, Cseh, Lenzner, arXiv 2112.10522](https://arxiv.org/abs/2112.10522)
- Mexicano: [Skedge](https://skedge-web.web.app/resources/mexicano-format) and [Tournated](https://tournated.gitbook.io/tournated/tournated-portals/tournated-manager/tournament-formats/pairings-and-standings-swiss-americano-and-mexicano)

Location-based venue search:

- [PostGIS ST_DWithin](https://postgis.net/docs/ST_DWithin.html), [<-> operator](https://postgis.net/docs/geometry_distance_knn.html), [GiST index for geography](https://postgis.net/docs/using_postgis_dbmanagement.html)
- [PostgreSQL earthdistance](https://www.postgresql.org/docs/current/earthdistance.html)
- [H3 grid traversal (gridDisk)](https://h3geo.org/docs/api/traversal/)
