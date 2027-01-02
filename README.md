# Krateron

![A small planet of ice between two bases, the keys below it](docs/interface/turn-desktop.png)

Turn-based strategy on a small planet of ice and basalt. Claim land, lay panels for energy, drill for ore, raise your units and take the other bases. For the web, iOS and Android. No server and no account of ours, no tracking: [privacy](https://krateron.com/privacy). Achievements, leaderboards and one progress on all devices lie with Game Center, iCloud and Play Games, in the player's own account there. The web game and the Android app from GitHub use none of them.

## How to play

A unit is a squad of three.

1. Tap what a light hops over: it can do something now.
2. Tap a bright tile: your unit goes there, and the tile is yours.
3. Tap your base to buy a unit, or an empty tile of yours to build.
4. Tap End turn: the rivals move.

- Rank 2 takes units of rank 1, drills and bases. Rank 3 takes towers too, and every unit. You learn a rank first, then pay ore and the move to raise a unit.
- Units and drills use energy, panels and land give it. Without energy a unit goes dark.
- The bar at the top shows whose the land is, and how much of it wins.
- Undo takes back everything in your turn, as often as you like.

A galaxy has solar systems, and each of them is a short story on three to five planets. Most planets are won by holding land, some by making ore or energy, some by holding out. Some lie in fog. A planet you win can give a skill for good. You lead basalt, against its other half and then five more races. Ring guides you, later Hood comes along, and whoever lives there has a say.

After The stolen base free play opens: size, rivals and how sharp they are make a new planet, and its number gives a friend the same one. Up to four people can play it on one device. The weekly planet opens with it: one planet for everybody, one try a day. Drag turns the planet. Keys: arrows, M, Tab, Enter, Space ends the turn, Backspace undoes, Esc pauses.

The Android app is on the [releases](https://github.com/pixbs/krateron-strategy/releases). For an iPhone it has to be built with Xcode for now.

## Working on it

Needs [Rust](https://rustup.rs). There is nothing else to install.

```sh
cargo x web && cargo x serve    # the game, at http://localhost:8080
cargo x look all desktop        # a picture of every scene, in .look
cargo x check                   # all that the checks run
```

[AGENTS.md](AGENTS.md) says how an issue becomes a pull request and where things go. The rules of the game are in [docs/rules.md](docs/rules.md), the look in [art/basalt/STYLE.md](art/basalt/STYLE.md).

Only collaborators can open pull requests. If you see something wrong, open an issue.

## Licence

Krateron is source-available, not open source. You may use it for any non-commercial purpose, with attribution.

- The code is under the [PolyForm Noncommercial License 1.0.0](LICENSE). Its "Required Notice" line is the attribution, and every copy keeps it.
- The design, the pictures, the sounds and the texts are under [CC BY-NC 4.0](LICENSE-DESIGN).
- The Japanese, Korean and Chinese characters come from [Fusion Pixel Font](https://github.com/TakWolf/fusion-pixel-font) and stay under the [SIL Open Font License 1.1](LICENSE-LETTERS).
- Not licensed at all: the name and the mark.
