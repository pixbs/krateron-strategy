# Krateron

![The name as an organ of basalt columns under a small planet](docs/interface/title-desktop.png)

Turn-based strategy on a small planet of ice and basalt. Claim land, lay panels for energy, drill for ore, raise your units and take the other bases. For the web, iOS and Android.

It is in development. The [milestones](https://github.com/pixbs/krateron-strategy/milestones) are the plan, and each step is an issue.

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
