# App Store

What stands on the page of the game, what Apple's forms are told, and how a version gets there. App id `co.dimm.krateron`.

## How a version gets there

From any computer, on GitHub, where the key is. Everybody can read the log.

```bash
gh workflow run stores                                         # how all versions, builds and reviews stand
gh workflow run stores -f run="page --send" -f version=1.5.1   # or page, page --withdraw, page --review
gh workflow run stores -f run="testers --send" -f version=1.5.1   # or testers
```

It does step 2 by itself. Scripts and texts are those of `main`, also for a version that has its tag: `new.txt` there still has to tell of it.

On a computer that has the key:

```bash
export ASC_KEY_FILE=AuthKey_....p8 ASC_KEY_ID=... ASC_ISSUER_ID=...
```

1. Its tag is set, and its build stands in App Store Connect.
2. `cargo x pictures page` on the commit of the tag draws the pictures: 28 in each language, 9 for iPhone, 9 for iPad, 10 for iPhone Duo, and those of Google Play. `page.mjs 1.5.1 --check` says whether all languages are whole, without a key.
3. `node scripts/stores/page.mjs 1.5.1` says what differs. It writes nothing. Without a version it says how all versions, builds and reviews stand.
4. The version before is still with the review? `page.mjs 1.5.1 --withdraw` takes it out, and its place in the line is gone. Apple has one open version at a time.
5. `page.mjs 1.5.1 --send` writes what differs, then reads all of it again. Broken off? Start it again. All pictures anew take some 10 to 30 minutes.
6. `games.mjs apple` says that nothing differs: `docs/achievements.md`.
7. `page.mjs 1.5.1 --review` sends the version, and with it each part of Game Center that no player has yet. If anything differs, it sends nothing.

A new version goes live by itself after Apple's yes. By hand instead: App Store Connect, or `releaseType` `MANUAL`.

Tried on 1 January 2027: step 3, against 1.5.0 in the review. The steps that write did the same calls for 1.5.0 from an earlier script, this one has not written yet. Never seen so far: a second version, with its "What is new".

| What | Where |
|---|---|
| Texts, one file for each language. `{galaxies}`, `{systems}` and `{planets}` are counted from `crates/rules/levels/map.txt` when they are sent, so a sentence has to be right for any number. Without keywords it takes the English ones, without a subtitle it has none | `docs/app-store` |
| Notes for the review, in English | `docs/app-store/review.txt` |
| What is new. The first version of all has none, Apple refuses it | `scripts/stores/new.txt` |
| Which pictures, in which order | `PAGE` in `crates/x/src/pictures.rs` |
| Answers on age | `AGE` in `scripts/stores/page.mjs` |
| The contact for the review, App Privacy | App Store Connect only, by hand |

## The public group of TestFlight

- `testers` says how the build of the tag stands: whether the group `Testers` has it, and how its review for testers stands. It writes nothing, and nothing of it touches the App Store.
- `testers --send` writes "What to test" from `new.txt`, has Apple tell the testers after its yes, puts the build into the group and sends it to that review. Done already: it changes nothing. Broken off: start it again.
- "What to test" has no Polish and no Ukrainian: neither is in Apple's [list](https://developer.apple.com/documentation/appstoreconnectapi/betabuildlocalization/attributes-data.dictionary), as of 2 January 2027.

## The forms, from 1.5.0 on

| What | Answer | Why |
|---|---|---|
| App Privacy | "Data Not Collected". A judgement, not confirmed by the owner | below |
| Age | contests: frequent, so 13+. Assumed, the owner decides | Apple: contests let users ["compete with one another for rankings"](https://developer.apple.com/help/app-store-connect/reference/app-information/age-ratings-values-and-definitions). There is a weekly planet with a list each week. "Infrequent" would be 4+. Whether a leaderboard counts is not said |
| Privacy policy | https://krateron.com/privacy, online before a version is sent | it names Game Center and iCloud |

No text and no picture names another store or system: Apple [refuses it](https://developer.apple.com/app-store/review/guidelines/) (2.3.10). That holds for the notes for the review too.

### App Privacy

- Game Center gets achievements, scores and tries on the weekly planet, after a tap. iCloud gets the progress, by itself if it is on. Nothing comes to us but what a leaderboard shows to everybody.
- For it: Apple asks for data that leaves the device so that **we or our partners** can read it, and says: ["You are not responsible for disclosing data collected by Apple"](https://developer.apple.com/app-store/app-privacy-details/).
- Against it: the same page wants "Gameplay Content" declared for an app with game saves, and names CloudKit, but neither Game Center nor iCloud's key-value store.
- `shell/ios/Krateron/PrivacyInfo.xcprivacy` says the same as the form. One changes, both change.

## The pictures

Sizes from [Apple](https://developer.apple.com/help/app-store-connect/reference/app-information/screenshot-specifications/), as of 30 December 2026: PNG without alpha, ten at most for a screen. iPhone Duo has one set for both displays and is needed from April 2027. One alone: `cargo x look <scene> <size> <scale> <language>`.

| Screen | Size | Name and scale |
|---|---|---|
| iPhone, 6.9 inches | 1320 x 2868 | `store-phone 5` |
| iPad, 13 inches | 2064 x 2752 | `store-pad 7` |
| iPhone Duo open, lying | 2853 x 2007 | `duo-open 6` |
| iPhone Duo closed, upright | 1398 x 2034 | `duo-closed 5` |

The covered edges of iPhone Duo, 84 points at the right and 34 below, are from [safearea.info](https://safearea.info/iphone-duo.md), not measured.
