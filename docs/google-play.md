# Google Play

How the game gets to testers on Google Play, and what stands on its page there. App id `co.dimm.krateron`, free, in all languages of the game.

## Which test

As of 29 December 2026, for a personal account made after 13 November 2023:

| Track | Who | Open when |
|---|---|---|
| Internal | up to 100 people, invited by email address | at once, before the page and the forms are done |
| Closed | invited by email address or a Google Group | the page and the forms are done |
| Open, a public link | everybody | Google has granted production |
| Production | everybody | at least 12 testers stayed in the closed test for 14 days in a row, and Google said yes |

So the public link of TestFlight has no twin at first. The nearest thing is a closed test with a Google Group that anybody may join. Sources: [testing](https://support.google.com/googleplay/android-developer/answer/9845334), [new personal accounts](https://support.google.com/googleplay/android-developer/answer/14151465).

## An upload

A tag brings its version here by itself, `release.yml`: the signed bundle goes into the closed test, under the name of the milestone, with what is new from `scripts/stores/new.txt` in all languages. A run by hand on `main` asks Google whether it would take the bundle, and changes nothing there. By hand with `-f testers=true` the bundle goes into the closed test, under the number of the version. A tag on the same commit later finds the bundle there, and only gives it the name of the milestone.

- **The first file of an app** goes in by hand, Google [wants it so](https://developers.google.com/android-publisher/edits). Done on 30 December 2026: 1.3.0, build 342.
- **Before Google has reviewed the app once** it takes a draft only. The run says so, and a person sends it in the Play Console.
- **No key is stored.** Google trusts `release.yml` of this repository, on `main` and on a tag that begins with `v`, for ten minutes at a time. The two variables `PLAY_PROVIDER` and `PLAY_ACCOUNT` say whom to ask. The account may bring versions to testers, not to everybody.

The bundle is signed with the upload key when two secrets exist: `UPLOAD_KEY`, a PKCS 12 file in base64 with the alias `upload`, and `UPLOAD_PASSWORD`. Google keeps the key that signs what people install. A lost upload key can be replaced in the Play Console.

An app from the releases on GitHub has another key. Who has it removes it first, and the progress goes with it.

## The page

- **Name**: Krateron, in all languages
- **Category**: game, strategy. Tags: strategy, tactics
- **Texts**: `docs/google-play`, one file for each language: the short description, 80 letters at most, then the full one. `node scripts/stores/play.mjs page` counts galaxies, solar systems and planets from the map into them and writes `.look/stores/google-play.json`, Spanish twice, es-ES and es-419. "Import a file" on the page of the listing takes it, all languages at once
- **What is new**: `scripts/stores/new.txt`

## The pictures

All from `.look`, drawn by the game. Which ones, in which order: `PAGE` in `crates/x/src/pictures.rs`.

| What | Command |
|---|---|
| Eight pictures for phones, 1080 x 1920, in each language | `cargo x pictures page`, then `.look/stores/google-play/<language>/phone` |
| The same eight for tablets, 2560 x 1440, for 7 and for 10 inches | the same, `tablet` beside it |
| Banner, 1024 x 500 | `cargo x look title-done banner 2`, then `magick .look/title-done-banner.png -crop 1024x500+92+0 +repage PNG24:.look/banner.png` |
| Icon, 512 x 512 | `magick shell/ios/Krateron/Assets.xcassets/AppIcon.appiconset/icon.png -filter point -resize 512x512 PNG32:.look/icon-512.png` |

`cargo x pictures page` does not make the banner. The one on the page is of 30 December 2026.

## How they get onto the page

By hand in the Play Console, as learnt with 2.0.0 on 2 January 2027.

1. **The texts**: "Import a file", then compare each language with `.look/stores/google-play.json`. The import can change letters: it made "partida" out of the Italian "partita".
2. **Pack the pictures**, the pixels stay the same, 1.8 MB become 44 KB: `magick in.png -strip -define png:compression-level=9 -define png:compression-filter=0 PNG24:out.png`
3. **Name them** so that they can be searched: `v2-<language>-phone-1.png`.
4. **Upload** 8 files at most at once: of 16 only 8 arrive. They attach themselves to the section that is open, in any order.
5. **Put them in order**: remove all in that section, tick 1 to 8 in order, "Attach to listing", "Save as draft".
6. **At the end** "Next", "Save", then the publishing overview.

## The forms

| Form | Answer | Why |
|---|---|---|
| Privacy policy | https://krateron.com/privacy | Google wants a link to it in the app too: a key in the settings |
| Ads | none | |
| App access | everything is open, no sign-in | |
| Data safety | up to 1.4.0: collects nothing, shares nothing. From 1.5.0 on: "Data safety" below | Google counts what a library sends as collected by the app |
| Purchases | none | |
| Content rating | from 1.5.0 on to be answered anew: players see each other's name, picture and scores in the leaderboards. So far: a game. Squads take tiles and other squads vanish: mild violence, no blood, no humans. No chat, no gambling, no place, nothing bought | `docs/story.md`: no humans |
| Target audience | 13 and older. Assumed: younger ages bring the rules for families with them | |
| News, health, money, government | no | |

## Data safety

For the first bundle with Play Games, 1.5.0. Not filled in yet: the owner says yes first. The policy at https://krateron.com/privacy says the same and is online before it.

Nothing goes to Google before the player has tapped Achievements, Leaderboards or Connect, beside words that say what goes there. The app has no permission for the net, Google's services on the phone do the sending. Its library adds no permission. The one provider that would start with the app is taken out of the manifest.

| What goes to Google | Kind in the form | From where we know |
|---|---|---|
| Name, picture and id of the player in Play Games | Personal info: Name, User IDs | [Google's list](https://developer.android.com/games/pgs/data-collection) says "Gamer Identity", and no word of an id. The app reads the id and keeps it on the phone |
| Achievements, scores, the weekly planet | App activity: Other actions | `Games.kt` |
| The progress as a saved game: a line on how far it is, the time played, a picture of the screen of the game | App activity: Other actions | `Games.kt`. No photo: the picture is drawn by the game |
| How the library is used | App activity: App interactions | Google's list, "Analytics" |
| Errors of the library | App info and performance: Diagnostics | Google's list, "Diagnostics" |

| Question | Answer | Why |
|---|---|---|
| Collected | yes, all five | [Google's help](https://support.google.com/googleplay/android-developer/answer/10787469): what leaves the device, by a library too |
| Shared | no. Assumed | the player starts it by a tap and knows where it goes. Google's help makes an exception for that |
| Must it be given | optional, all five | the game is whole without it, for everybody everywhere |
| What for | how the app works. For "Analytics" and "Diagnostics" also analytics | Google: for more stable libraries and better products |
| Encrypted on the way | yes | Google's list: HTTPS |
| Can it be deleted | yes, by the player: one game or the whole profile, [as Google explains](https://support.google.com/googleplay/answer/9130646) | |
| An account made in the app | no. The profile of Play Games is Google's | |

The app on the releases of GitHub has none of it.

## What the page may say

- "No account" and "It never goes online" are true up to 1.4.0 only. The texts in `docs/google-play` tell of 2.0.0: they are imported with that version, not before.
- No word of the App Store or of what the game uses there.
