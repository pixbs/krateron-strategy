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
- **Texts**: `docs/google-play`, one file for each language: the short description, 80 letters at most, then the full one. Spanish stands there twice, es-ES and es-419. "Import a file" on the page of the listing takes them all at once
- **What is new**: `scripts/stores/new.txt`

## The pictures

All from `.look`, drawn by the game.

| What | Command |
|---|---|
| Eight pictures for phones, 1080 x 1920, in each language, in this order | `cargo x look <scene> play 4 de` with `turn`, `home-fortress`, `fight`, `home-shell`, `talk`, `home-saucer`, `skills`, `home-tether` |
| The same eight for tablets, 2560 x 1440, for 7 and for 10 inches | `cargo x look <scene> play-wide 5 de` |
| Banner, 1024 x 500 | `cargo x look title-done banner 2`, then `magick .look/title-done-banner.png -crop 1024x500+92+0 +repage PNG24:.look/banner.png` |
| Icon, 512 x 512 | `magick shell/ios/Krateron/Assets.xcassets/AppIcon.appiconset/icon.png -filter point -resize 512x512 PNG32:.look/icon-512.png` |

## The forms

| Form | Answer | Why |
|---|---|---|
| Privacy policy | https://krateron.com/privacy | Google wants a link to it in the app too: a key in the pause of the map |
| Ads | none | |
| App access | everything is open, no sign-in | |
| Data safety | collects nothing, shares nothing | no permission for the net in `AndroidManifest.xml`, only for the buzz |
| Purchases | none | |
| Content rating | a game. Squads take tiles and other squads vanish: mild violence, no blood, no humans. No chat, no gambling, no place, nothing bought | `docs/story.md`: no humans |
| Target audience | 13 and older. Assumed: younger ages bring the rules for families with them | |
| News, health, money, government | no | |
