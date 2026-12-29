# Towers of the six races

A tower and a high tower for each race, approved 2026-12-28. Each is a strange artifact and the frame in which its race holds it. The artifact moves, the frame stands.

![the six towers over their high towers, on the camera of a match](look/near.png)

| Race | Folder | Artifact | Frame | High tower |
|---|---|---|---|---|
| Basalt | `eye-pillars` | Eye: leaning six-sided rings that turn round a lens of light | seven raised columns round a well, a beam of light up to the lens | a third ring outside, the inmost tumbles, columns 2 px higher |
| White shell | `flow-swirl` | Swirl: a wall that begins flat, runs round once and ends in a tall blade | a ring of light in the ground, ribs with lit slits | a second wall inside, higher, turns the other way |
| Saucer monument | `block-walls` | Block: a cube on one corner, split, its halves drift apart and close | three equal curved walls round a paved court | larger, split twice, four pieces |
| Stealth keep | `blade-platform` | Blade: a pale blade, point down, cut through | a flat black six-sided plate on a slit of light, a wide well | longer, two cuts, a second plate with light under it |
| Desert fortress | `held-mirror` | Mirror: the mesa below it once more, black and upside down, fire in its base | a pale stepped mesa with a well, nothing else | the upper part is cut free, turns the other way, a line of light round its base |
| Tether | `line-moon` | Moon: a heavy ball that pulls at one line of light, light on its belt | three blocks, three cables, a well | a net and five blocks, half a black shell goes round the ball, its two edges burn |

Light: a tower has one light in its artifact, a high tower two. All of it is the side's colour. Nobody's tower has none.

Where this text and the pictures disagree, the pictures win.

## Pictures

| `look/` | Shows, from the left: basalt, keep, fortress, tether, shell, saucer |
|---|---|
| `near.png` | the camera of a match: 3 px a unit, 60° above the ground, two moments, tower over high tower |
| `above.png` | the same from right above |
| `far.png` | the whole planet of size 6, nothing left out |
| `bare.png` | without snow on grass, black rock, sand |
| `squad.png` | three of rank 3 on the tile |
| `turn.png` | eight moments of the loop. Rows: basalt, shell, saucer, keep, fortress, tether, tower and high tower of each |

To turn, tilt and see them move: serve `art/source/races` (`python3 -m http.server 8000`), then open `http://127.0.0.1:8000/towers/page/`. Beside each pair stands the base of its race for size, for basalt a drill.

## Numbers

`page/towers.json` holds each as `<folder>` and `<folder>-high`, in the form of the other models (`../README.md`, "The models as numbers"), with two keys more:

- `part`: the group of each triangle, 0 stands still. In `lines` the seventh value is the group, or a list with a group for each point: a cable stays taut.
- `motion`: `centre`, and for each group the moves, the inmost first. One loop is 24 s, `a` = (share of the loop × rounds × 360 + start) degrees.

| A move | Does |
|---|---|
| `[axis, rounds, start]` | turns by `a` about an axis through the centre. Rounds 0: leans by `start` and stays |
| `[axis, rounds, start, swing]` | turns to and fro: `swing` × sin `a` degrees |
| a fifth value | the axis goes through this point |
| `["lift", rounds, start, way]` | goes up by `way`, or along it, and back: `way` × (1 − cos `a`) / 2 |

In `lines` the sixth value is the way a line looks, or null: it is drawn only while that way looks at the viewer. The eighth is 1 for a line that is night where it looks right and shade where it looks left. `pose()` in `page/draw.js` is the shortest text of all this.

The line of light on the ground from the foot to the border is the net of the tile, not the tower.

| | Height, units | Reach from the middle | Weight |
|---|---|---|---|
| Eye | 12.7 / 15.1 | 5.2 / 5.2 | 229 / 288 |
| Swirl | 13.9 / 18.5 | 7.1 / 7.9 | 223 / 287 |
| Block | 11.0 / 12.6 | 5.9 / 5.9 | 223 / 279 |
| Blade | 12.7 / 17.4 | 4.9 / 5.3 | 223 / 275 |
| Mirror | 9.3 / 11.2 | 5.2 / 5.8 | 243 / 300 |
| Moon | 13.1 / 15.1 | 9.4 / 9.0, the blocks | 222 / 298 |

Weight: pixels, each by how far its tone lies from the empty tile behind it, over eight moments and six sides. All towers look equally heavy: a change keeps it.

## Room for a squad

Right, away, degrees, as `TOWER` in `crates/planet/src/build/units.rs`. Also in `places.json`. Found by `places.mjs`: no figure in or under anything at any moment, every head seen from right above and from 62°.

| | Tower | High tower |
|---|---|---|
| Eye, Blade, Mirror | (−5.5, −6, 0) (−0.5, −9, 0) (4.5, −6.5, 0) | the same |
| Swirl | (−6.5, −5.5, −16) (0.5, −9, 0) (5.5, −6, −16) | (−8, −4.5, −46) (0, −9, 0) (8, −4.5, 0) |
| Block | (−5.5, −6, 0) (−0.5, −9, 0) (4.5, −6.5, 0) | (−5.5, −6, −46) (0, −9, 0) (5.5, −6, −16) |
| Moon | (−6.5, −5, 46) (0.5, −9, 0) (5.5, −6, 0) | (−5.5, −6, −16) (−0.5, −9, 0) (4.5, −6.5, 0) |

The high Swirl is the tightest: 6 places of a half unit's grid are free on the whole tile.

## Tones

Basalt keeps to night, shade, glacier and snow. The others use the part of the scale of their race. Snow is what it is for the bases: every top whose tone in the light is snow. Without it such a top takes the tone `BARE` in `pictures.mjs`; seen in `look/bare.png`, all six stay readable.

## Files

| Path | Holds |
|---|---|
| `<folder>/tower.py` | the model, tower and high tower |
| `style.py` | what the models need besides `../style.py` |
| `lab.py`, `run.sh` | `../lab.py` with two kinds more and what moves |
| `page/draw.js` | `../page/draw.js` with parts that move, without patches of many tiles |
| `page/towers.json`, `places.json` | the numbers, the places of a squad |

In this folder. The first needs Blender 5.3 and Bash, the pictures ImageMagick, all but the first Node. Without a name the last three take all six.

    bash run.sh export eye-pillars      # builds, writes page/towers.json, a picture from six sides in out
    node pictures.mjs near              # near, above, far, bare, squad, turn into look, without a word all
    node weight.mjs eye-pillars
    node places.mjs eye-pillars         # writes places.json

`BLENDER=<path of the program>` before the first, if `blender` is not on the path.

## Still weak

- Eye: when its rings stand edge on it is a thin cross for a moment.
- Moon: from above the tower and the high tower differ by the black shell and the cables, not by a second ring.
- Block, high: at a few moments of the loop a small dark dash shows on its dark side.
- From far away the thin parts break into dots, `look/far.png`. Nothing is made simpler for it yet.
