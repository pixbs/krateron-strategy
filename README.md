# Krateron

![A small planet of ice between two bases, and the columns that end the turn](docs/interface/turn-desktop.png)

Turn-based strategy on a small planet of ice and basalt. Claim land, lay panels for energy, drill for ore, raise your units and take the other bases. For the web, iOS and Android. No server, no account, no tracking.

## How to play

1. Tap what hops: it can do something now.
2. Tap a ring: the unit goes there, and the tile is yours. A tap on your base builds.
3. Tap the column on the right: the turn ends, the rival moves.

- Rank 2 takes units of rank 1, drills and bases. Rank 3 takes every unit. A rank costs ore and the move.
- Units and drills use energy, panels and land give it. Without energy a unit goes dark.
- The bar at the top shows whose the land is, and how much of it wins.
- Undo takes back everything in your turn, as often as you like.

Twenty-three planets. Eleven bring one new idea each, then come six matches, then six planets that teach the skills. After that play free: size, rivals and how sharp they are make a new planet, and its number gives a friend the same one. Drag turns the planet. Keys: arrows, Tab, Enter, Space ends the turn, Backspace undoes, Esc pauses.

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
- Not licensed at all: the name and the mark.
