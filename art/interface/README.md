# The prototype of the interface

The model of 1.0 and 1.1. `next` holds the drawings for the version after it, in the format of `crates/kit/sprites`: `sprites.txt` (the figure Whin, towers, the tops of the skills, coins, small signs), `striders.txt` (the units of the near planet, in the format of `crates/planet/src/shapes/striders.txt`), `preview.png` (all of `sprites.txt` side by side). They were made for the pictures `map`, `match`, `build`, `talk`, `skills`, `win`, `loss` and `guide`, which come from the game's own painter and not from here.

`node art/interface/run.mjs` serves it: open the address it prints, left and right go through the screens, a finger moves the levels.

`node art/interface/run.mjs shoot` draws all pictures in `docs/interface` again, about 15 seconds. With names it draws only those: `shoot turn phone`. **Always give names now**: without them it writes old pictures over the new ones.

Needs Node 22 and Edge or Chrome. All pictures were last drawn on a Mac (as of 2026-12-27).

| File | What |
|---|---|
| `kit.js` | the parts, drawn into one picture of eight tones. The model for `crates/kit` |
| `screens.js` | the measures of a screen, and every screen |
| `motion.js` | how things move: pure functions of time |
| `planet.js` | marks on the planet and made-up states, on top of `art/planet-js` |
| `sprites.mjs` | makes the sprites that follow from others |
| `levels.json` | a copy of the campaign of 2026-12-26, for the pictures only |

No game: nothing can be played, the rules in `planet.js` are only good enough for the pictures.
