# Google Play

How the game gets to testers on Google Play, and what stands on its page there. App id `co.dimm.krateron`, free, English.

## Which test

As of 29 December 2026, for a personal account made after 13 November 2023:

| Track | Who | Open when |
|---|---|---|
| Internal | up to 100 people, invited by email address | at once, before the page and the forms are done |
| Closed | invited by email address or a Google Group | the page and the forms are done |
| Open, a public link | everybody | Google has granted production |
| Production | everybody | 12 testers stayed in the closed test for 14 days in a row, and Google said yes |

So the public link of TestFlight has no twin at first. The nearest thing is a closed test with a Google Group that anybody may join. Sources: [testing](https://support.google.com/googleplay/android-developer/answer/9845334), [new personal accounts](https://support.google.com/googleplay/android-developer/answer/14151465).

## An upload

1. `versionCode` in `shell/android/build.gradle.kts` goes up by one. Google Play never takes a number twice.
2. `gh workflow run phones`. The run keeps `krateron-release.aab` under the name `google-play`.
3. `gh run download <run> --name google-play`, then a new release on the track in the Play Console.

The run signs the bundle with the upload key when two secrets exist: `UPLOAD_KEY`, a PKCS 12 file in base64 with the alias `upload`, and `UPLOAD_PASSWORD`. Google keeps the key that signs what people install. A lost upload key can be replaced in the Play Console.

An app from the releases on GitHub has another key. Who has it removes it first, and the progress goes with it.

## The page

- **Name**: Krateron
- **Category**: game, strategy
- **Short description**: Turn-based strategy on a small planet. Claim land, drill ore, take their bases.

**Full description**

```
Every match is one small planet, and all of it is land to take.

Your squads step onto new tiles, and the tiles are yours. Land and panels give energy, bases and drills give ore. Ore buys units, energy keeps them lit. Spend too much, and a squad goes dark.

- Six galaxies with 21 planets. The first ones are small and teach one thing at a time.
- Six races, each with buildings, squads and a planet of its own.
- Ten figures with something to say, from Ring, your guide, to a machine stuck in a loop.
- Ten skills. A planet you win can give you one for good.
- Free play: a new planet every time. Its number gives a friend the same one.
- Undo takes back everything in your turn.
- A score for every planet, and a hard mode for those you know.

No ads, no purchases, no account. It never goes online.
```

**What is new**, for the first test

```
The first test on Google Play. Tell us where you got stuck, what was unclear, and how the game runs on your phone.
```

## The pictures

All from `.look`, drawn by the game.

| What | Command |
|---|---|
| Eight pictures, 1080 x 1920, in this order | `cargo x look <scene> play 4` with `turn`, `home-fortress`, `fight`, `home-shell`, `talk`, `home-saucer`, `skills`, `home-tether` |
| Banner, 1024 x 500 | `cargo x look title-done banner 2`, then `magick .look/title-done-banner.png -crop 1024x500+92+0 +repage PNG24:.look/banner.png` |
| Icon, 512 x 512 | `magick shell/ios/Krateron/Assets.xcassets/AppIcon.appiconset/icon.png -filter point -resize 512x512 PNG32:.look/icon-512.png` |

## The forms

| Form | Answer | Why |
|---|---|---|
| Privacy policy | the address of `PRIVACY.md` | Google wants a link to it in the app too, and the app has none yet |
| Ads | none | |
| App access | everything is open, no sign-in | |
| Data safety | collects nothing, shares nothing | no permission for the net in `AndroidManifest.xml`, only for the buzz |
| Purchases | none | |
| Content rating | a game. Squads take tiles and other squads vanish: mild violence, no blood, no humans. No chat, no gambling, no place, nothing bought | `docs/story.md`: no humans |
| Target audience | 13 and older. Assumed: younger ages bring the rules for families with them | |
| News, health, money, government | no | |
