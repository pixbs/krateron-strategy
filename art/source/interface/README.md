# The approved interface: keys instead of columns

The state the owner approved on 2026-12-28, before looks were tried on top of it. A page one can play: the match is real, planets can be picked and won.

```sh
node build.mjs open
```

It makes `data.js` and opens `index.html`. Needed: Node, Rust with the target of `rust-toolchain.toml`, a clone with its whole history. The first time takes about a minute. Without `open` it only makes the file.

| File | Holds |
|---|---|
| `dial.js` | The interface: every place, key and screen. **The source for places and behaviour** |
| `kit.js`, `icons.js` | What draws: letters, plates, keys, signs |
| `app.js` | The state of the page, touches, sounds, the bridge to the engine |
| `guide.js` | The ring who speaks, taken from `../characters` |
| `engine.diff` | What the engine of the page changes in the game |
| `build.mjs` | Takes the game at commit `34936c3`, puts `engine.diff` on it, builds it in `target/interface`, adds letters, signs and sounds |
| `look/` | Pictures of the match and the win |

![the match on a desktop](look/match-desktop.png)

Approved: how a match is played, the win screen with its planet, what the keys do and where they stand, the flight between galaxies. **Not final: the drawing of the keys.** A new look is being chosen. So places and behaviour are kept apart from the drawing.

All numbers are pixels of the picture. `W`, `H`: its size. `top`, `bottom`: what the edge of a phone takes. "Low": an upright picture less than 480 high, there the numbers in brackets count.

## Places

| Thing | Upright | Lying |
|---|---|---|
| Main keys | at the lower edge, 8 before each edge, 42 (34) high, 6 apart | a column of keys 110 wide, 10 before the right edge. The main key 38 high, 10 above the edge |
| Row: units and bases | 50 (40) high, above the main keys, all as wide as each other, at least four places, seven at most | from y = 128, two beside each other, 36 high, from seven on four beside each other |
| Row: what can be bought | the same row, at least two places | one below the other, 36 high, 4 apart |
| Plate with words | 6 above the highest key | y = 34, above the row |
| Win | below the bar, y = top + 58, as wide as the screen but for 8 at each side, 38 high | lower left, 10 from both edges, 110 × 38 |
| Bar of land | y = top + 32, 6 high | x = 128, y = 9, to 12 before the keys |
| Stock | upper left | upper left |
| Pause | upper right | upper right |
| Planet | its middle is the middle of what is free between bar and keys | the same, beside the keys |

- The main key stands at the right for ever. What else can be done stands at its left; lying outside a match: above it.
- A key stands there only while it can be done: Undo, Hard, Win, Skip.
- Upright, receipt and keys have the same edges at the sides.

## A key

- A sign and a word as one group in its middle, 5 apart. The group is nearer together than to any edge.
- Things and units: the sign above the word. Purchases: the sign at the left, the word above the price.
- One size of letters on all keys. Big letters only for the name of the screen and the score.
- Three states: the next step (snow, words night), can be done (shade, words snow), too dear (night, words glacier).
- Pressed: 2 lower. Too dear and tapped: shakes as the columns do.
- A key whose meaning changes flaps over in 160 ms, the next one 35 ms later.
- No panel behind the keys, they float on planet and space.

## Signs

One tone, that of the word beside them. A gap is a cut, never a second tone. Only ore, energy and coin have several tones: they are what one counts. On the receipt the coin has one tone too. Drawn in `icons.js` in a box of 20, small in 10. The signs over tiles stay as they are.

## The match

- Nothing chosen: a key for each unit that can act and each base that can buy. A tap chooses it and the planet turns there if it is out of sight.
- Unit chosen: the plate, and rank up if it can be bought. Own empty tile: tower, panels, drill. The rival's turn: Faster.
- The view opens on the whole planet, its middle in the middle of what is free.
- Zoom: from the whole planet to three times nearer than the game was. The height one looks from stays the same all the way: nearer only makes the planet larger.
- Nearer than the largest drawing of a unit, each of its pixels becomes a square of 2 or 3. It is the only place where a drawing is made larger.
- A drag turns the planet, here, on the win screen and in space.

## The goal is an offer

- The goal is met: a key Win comes, apart from End turn. End turn plays on.
- All land is red: the match is won at once.
- The score counts no turn after the one in which the goal was first met. Units and bases lost count to the end. An undo that takes the goal back also takes this turn back.
- Words: `You can win`, `Win now, or play on until the whole planet is yours.`

Seen: Tojinbo gives 93 at once, two turns later and after an undo. Fingal with all 26 tiles ends by itself.

## The end

The planet as it is now, it can be turned. Before it a receipt in one column: the name, three rows with what they took, a line, the score, the coin, what the planet gives, the galaxy that opens, one sentence. It is printed line by line. One line is 14 high, one gap parts two things, 13, or down to 7 where it does not fit. 16 to every edge, below too. Keys: Again, Hard, Map.

## Space

One space, three distances: all galaxies, one sun, one planet. A tap goes nearer, one key goes out.

| Where | What is seen | Keys |
|---|---|---|
| Galaxies | the suns on a dotted line, name, how many planets are won, or `Win 13` | Galaxy {n} |
| Sun | planets on their orbits, moving slowly, with name and score. The next one has four corners around it | Galaxies, the name of the next planet |
| Planet | large, turns, a finger turns it. Name, coins, what it gives, what waits there | Back, Hard once it is won, Play |

- A sun is a disc of snow with two flat rings around it, shade outside and glacier inside.
- The flight between two galaxies: out until all suns are seen, over, down to the next.
- A picture of a planet is made once and kept: nothing is loaded in sight of the player.
- The page has four galaxies, the gates of the old map: 0, 3, 7 and 13 planets won. In the game the six galaxies of the stories take their place, each with what opens it instead of a count.

## Sound

The sounds of the game, no new ones. Each touch answers with sound and movement. `tap`, `step` and `choose` come up to 5 % higher or lower each time, three sounds at once at most.

## Not in it

The skills, free play, the guide, the small planet. A dialogue of several characters was built and not judged. The page starts Tojinbo from the middle.

## What differs from the game in the planet and the rules

A list of the changes to a copy of commit `34936c3`: `engine.diff`.
