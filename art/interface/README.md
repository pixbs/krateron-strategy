# The prototype of the interface

`node art/interface/run.mjs` serves it: open the address it prints, left and right go through the screens, a finger moves the levels.

`node art/interface/run.mjs shoot` draws all pictures in `docs/interface` again, about 15 seconds. Do it after a change to `art/planet-js`, above all to the striders. With names it draws only those: `shoot turn phone`.

Needs Node 22 and Edge or Chrome. Pictures were made on Windows. A Mac draws the planet with other pixels: there, name the screens to draw.

| File | What |
|---|---|
| `kit.js` | the parts, drawn into one picture of eight tones. The model for `crates/kit` |
| `screens.js` | the measures of a screen, and every screen |
| `motion.js` | how things move: pure functions of time |
| `planet.js` | marks on the planet and made-up states, on top of `art/planet-js` |
| `sprites.mjs` | makes the sprites that follow from others |
| `levels.json` | a copy of the campaign of 2026-12-26, for the pictures only |

No game: nothing can be played, the rules in `planet.js` are only good enough for the pictures.
