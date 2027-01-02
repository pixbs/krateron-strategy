# Achievements in the stores

How the achievements, the two leaderboards, the challenge and the activity get to Apple and Google. What brings an achievement in the game: `docs/play.md`.

| What | Where |
|---|---|
| Id, points, steps, in the order players see them | `crates/game/achievements.txt` |
| Names and texts, one file for each language | `scripts/stores/words` |
| Leaderboards, their limits, the names of the languages in the stores | `scripts/stores/games.mjs`, at its top |
| Pictures for Apple | `.look/stores/apple`: `first.png` for an achievement, `board.score.png` and `board.week.png`, all 1024 x 1024. `week.png` for the challenge and the activity, 3840 x 2160. No transparency |
| Pictures for Google | `.look/stores/google`: the same names without `week.png`, 512 x 512, each under 1 MB |

A picture that is not there yet is left out and named.

## Apple

From any computer, on GitHub, where the key is. It draws the pictures by itself, and everybody can read the log.

```bash
gh workflow run stores -f run=games            # says what differs
gh workflow run stores -f run="games --send"   # writes it
```

On a computer that has the key:

```bash
export ASC_KEY_FILE=AuthKey_....p8 ASC_KEY_ID=... ASC_ISSUER_ID=...
cargo x pictures
```

- `node scripts/stores/games.mjs apple` says what differs. It writes nothing.
- `node scripts/stores/games.mjs apple --send` writes that and nothing else, then reads all of it again. Broken off? Start it again, it goes on where it stopped.
- The first time it sends about 1,700 calls. Apple counts them by the hour, its example says 3,500.
- A change to a name, a text or a picture that is live becomes a new version. Players see it after a review.
- It sends nothing to the review. `page.mjs --review` does, together with the version: `docs/app-store.md`.
- Seen at the first sending on 31 December 2026, which took about 70 minutes:
  - A week is `PT168H`, for `P7D` is refused, and comes back with `FREQ=DAILY;INTERVAL=7`: Apple knows no `WEEKLY`.
  - A challenge gets its leaderboard only by a call to `relationships/leaderboardV2`. Named when the challenge is made, it is dropped without an error.

## Google

- `node scripts/stores/games.mjs google` writes `.look/stores/google.zip`, for "Import achievements" in the Play Console. With ids behind it, `google marble`, only these.
- The import makes new achievements only. A change to one that is there is typed in by hand.
- The leaderboards are typed in by hand, from `.look/stores/google-leaderboards.txt`.
- Google gives each achievement and leaderboard an id of its own.

## The order in which it goes live

1. Pictures and all fifteen languages are there.
2. Apple: `apple`, read it, `apple --send`, look at it in App Store Connect.
3. Google: the languages stand in the Play Games project first, Spanish twice, `es-ES` and `es-419`, or the import does not know them. Then the import, saved as a draft, and the leaderboards.
4. Apple: Game Center is ticked on the version of the app. The first time all of it goes into the same submission as the app, later it can go alone. Scores of testers are deleted before.
5. Google: the Play Games project is published, two hours before the app at least.
6. The app.

## A new solar system

1. A line in `achievements.txt`, where players shall see it, and what brings it in the game.
2. Its name and its text in all fifteen files of `scripts/stores/words`: 30 and 80 letters at most, no comma, no quote. No name twice.
3. Its picture, as `art/source/achievements/README.md` says, then both sizes of it.
4. The limit of `score` is 100,000, room for 500 planets with 200 each. Apple deletes a score above it, Google does not show it. Should it ever be too small: larger in `games.mjs` and sent before the version ships. At Google it is fixed once the leaderboard is published.
5. `apple --send`, then the review. `google <id>`, then the import. At Google the numbers of the list behind it are moved by hand.

No achievement says "all planets": the next solar system would move the goal.

A line may stand in the list before its solar system is in the game: `games.mjs` names it and leaves it out as long as `map.txt` has no `galaxy` of that name, `favour` as long as there is no `favours.txt`, and `planets100` as long as there is no open sky: the galaxies made by hand have fewer planets.

**Points**: 960 of 1,000 are given, 40 are left for the open sky (2.0.0). Apple allows 100 for one and 100 achievements, Google wants steps of 5.

## What can never be changed

| What | Apple, once it is live | Google, once it is published |
|---|---|---|
| Id | stays, from the first moment on | Google's own, stays |
| Points | stay | can be changed. Do not: both stores say the same |
| The achievement itself | cannot be deleted, only archived | cannot be deleted |
| With steps or without, hidden or not | not said in its documents | stays |
| Limit of a leaderboard | a smaller one deletes the scores outside of it, for good | stays |
| Larger is better | | stays |

`games.mjs` stops before that, says why and writes nothing:

- another id or other points for what is live at Apple, a smaller limit of a live leaderboard
- more than 1,000 points or 100 achievements
- a text over its limit, a comma or a quote in an achievement, a language that lacks a line
- something that differs while it is with Apple's review

What is live at Google it cannot see.

From the documents of [Apple](https://developer.apple.com/help/app-store-connect/configure-game-center/manage-achievements) and [Google](https://developer.android.com/games/pgs/integrate-achievements), as of 30 December 2026. That the limit stays at Google is in none of its documents: [one](https://developer.android.com/games/pgs/leaderboards) even lets you "edit any of the fields". The form of a leaderboard in the Play Console says it under the limits: "This can't be changed after the leaderboard is published", seen on 2 January 2027. Both leaderboards were drafts then, and `score` got its 100,000.
