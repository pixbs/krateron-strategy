# App Store

What stands on the page of the game, what Apple's forms are told, and the pictures for iPhone Duo. App id `co.dimm.krateron`. Nothing here is sent by itself: a person does it in App Store Connect, after the owner's yes.

## From 1.5.0 on

What changes there, not done yet.

| Where | What | Why |
|---|---|---|
| Description | no "no account", no "never goes online". New: the weekly planet, 32 achievements, two leaderboards, challenges from iOS 26 on, one progress on iPhone and iPad | it has to be true on the day of the release |
| What is new | `scripts/stores/new.txt`. Was 1.4.0 never sent to Apple, its text goes in too: `git show v1.4.0:scripts/stores/new.txt` | who updates comes from the version before |
| App Privacy | stays "Data Not Collected". Assumed, the owner decides | below |
| Age | contests: frequent, so 13+ instead of 9+. Assumed, the owner decides | Apple: contests let users ["compete with one another for rankings"](https://developer.apple.com/help/app-store-connect/reference/app-information/age-ratings-values-and-definitions). There is a weekly planet with a list each week. "Infrequent" would be 4+. Whether a leaderboard counts is not said |
| Privacy policy | https://krateron.com/privacy, online before the version is sent | it names Game Center and iCloud |
| Game Center | ticked on the version, the achievements go into the same submission: `docs/achievements.md` | |

No text and no picture names another store or system: Apple [refuses it](https://developer.apple.com/app-store/review/guidelines/) (2.3.10). That holds for the notes for the review too.

### App Privacy

- Game Center gets achievements, scores and tries on the weekly planet, after a tap. iCloud gets the progress, by itself if it is on. Nothing comes to us but what a leaderboard shows to everybody.
- For it: Apple asks for data that leaves the device so that **we or our partners** can read it, and says: ["You are not responsible for disclosing data collected by Apple"](https://developer.apple.com/app-store/app-privacy-details/).
- Against it: the same page wants "Gameplay Content" declared for an app with game saves, and names CloudKit, but neither Game Center nor iCloud's key-value store.
- `shell/ios/Krateron/PrivacyInfo.xcprivacy` says the same as the form. One changes, both change.

### Notes for the review

In English, for the field in App Store Connect:

> Krateron has no account of its own and needs no sign-in. The campaign, free play and the weekly planet work without a connection.
>
> Game Center is optional. The game does not sign in at its start. It connects when the player taps Achievements or Leaderboards in the pause of the map, where the plate above them says what goes to Apple. From everywhere else, such as the switch in the settings or the Games app, it asks first and connects on Connect. From then on it connects at each start. The switch in the settings turns it off.
>
> The weekly planet is one planet for all players, new every Sunday at 07:00 UTC, with one try a day. There are no prizes and nothing to buy. It opens once the planet "The stolen base" is won, the last one of the second galaxy. Challenges use the leaderboard of the weekly planet, from iOS 26 on.
>
> The progress is kept in the player's own iCloud key-value store, if iCloud is on.

## The pictures for iPhone Duo

Drawn by the game into `.look`. Sizes from [Apple](https://developer.apple.com/help/app-store-connect/reference/app-information/screenshot-specifications/), as of 30 December 2026: PNG without alpha, needed from April 2027. Both displays share one set of ten at most.

| Display | Size | Command |
|---|---|---|
| Open, lying | 2853 x 2007 | `cargo x look <scene> duo-open 6` |
| Closed, upright | 1398 x 2034 | `cargo x look <scene> duo-closed 5` |

In this order:

1. Open: `title`, `turn`, `home-fortress`, `home-shell`, `unit`, `home-keep`, `talk`
2. Closed: `home-saucer`, `home-tether`, `skills`

The covered edges, 84 points at the right and 34 below, are from [safearea.info](https://safearea.info/iphone-duo.md), not measured.
