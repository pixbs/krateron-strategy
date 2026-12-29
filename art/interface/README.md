# The prototype of the interface

The model of 1.0 and 1.1. The drawings for the version after it: towers, the tops of the skills, coins and small signs stand in `crates/kit/sprites`. Its planet has no units any more: they are squads, `art/source/squads`. The drawings were made for the pictures `map`, `match`, `build`, `talk`, `skills`, `win`, `loss` and `guide`, which come from the game's own painter and not from here.

`node art/interface/run.mjs` serves it: open the address it prints, left and right go through the screens, a finger moves the levels.

`shoot motion` draws the three strips `docs/interface/motion-*.png` again. All other pictures there are painted by the game: without a name `shoot` writes old ones over them.

Needs Node 22 and Edge or Chrome. All pictures were last drawn on a Mac (as of 2026-12-27).

| File | What |
|---|---|
| `kit.js` | the parts, drawn into one picture of eight tones. The model for `crates/kit` |
| `screens.js` | the measures of a screen, and every screen |
| `motion.js` | how things move: pure functions of time |
| `planet.js` | marks on the planet and made-up states, on top of `art/planet-js` |
| `sprites.mjs` | makes the sprites that follow from others |
| `title.txt` | the name as an organ, until 1.1 |
| `levels.json` | a copy of the campaign of 2026-12-26, for the pictures only |

No game: nothing can be played, the rules in `planet.js` are only good enough for the pictures.
