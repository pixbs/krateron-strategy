# Five more races

White shell, saucer monument, stealth keep, desert fortress, tether. Each has a base (here `capital`), a drill (`town`) and panels (`field`), as models of the tile kit. Pixel size, ground, spires and wire are those of basalt. Only the buildings differ.

| To see | Open |
|---|---|
| Base, drill and panels of a race from the front, the right, behind, the left | `look/<race>.png` |
| Seven joined fields of two sides, with a base and its wire | `look/<race>-joined.png`, basalt: `look/base-joined.png` |
| The same patch from far away, nothing left out | `look/far.png` |
| Without snow on grass, black rock and sand | `look/ground.png` |
| All of it to turn and tilt | `page/index.html` over a local server |
| The planet of each race | `../home-planets/README.md` |
| A tower and a high tower of each of the six races | `towers/README.md` |
| Squads of the five races besides basalt | `squads/README.md` |

Where this text and the pictures disagree, the pictures win.

## Tones

Four steps between those of basalt, in the same tint: dusk `#211f50`, steel `#4a6896`, pale `#8fbac4`, frost `#c3dcdf`. Nothing else is new.

| Race | Its part of the scale |
|---|---|
| Stealth keep | the darkest: night, dusk, shade, edges in glacier |
| Tether | dusk, steel, pale |
| Desert fortress | dusk, steel, pale |
| Saucer monument | frost and pale, sides steel and night |
| White shell | frost and pale, sides steel, deep slits night |

Light in a building is the side's colour, never white or warm. One main line of it reaches the wire.

## Snow is a layer of its own

A race may stand on grass, rock or sand later. So snow is never what makes a shape readable.

- Snow is every top whose tone in the light is `snow`, and every face of the plain tone `snow`. Lines and windows in that tone are paint and stay.
- Without snow such a top has the tone of the race: `BARE` in `patch.py`. Frost for shell and saucer, pale for fortress and tether, shade for keep.
- A planet can put its own cover there instead: one tone in the light, one in the shade.

## How fields join

One plan for the whole land, not one drawing for each tile. `joined.py` holds what all five share.

- The plan is a pattern on a flat ground, in rows from left to right. It is the same for all tiles, also for turned ones, so rows run on over every border.
- Every fifth part of a tile, about 5 px, may hold a row. The row of the light repeats every 26 px, the distance between two rows of tiles.
- A piece belongs to the tile that holds its middle. It is built if it lies wholly inside the field, with a little snow to the edge. So a field ends in whole pieces before other land and before another side's field.
- Touching fields of one side are one field. The light runs on from one into the next, and in steps to a wire from any other border.
- What stands high keeps clear of these steps: `clear()`.
- A bit of a row that is too short to be read goes.
- Each tile has one of two variants.

On the planet a zone already has such a flat ground around its middle, `crates/planet/src/build/panels.rs`. The pattern is laid there, its rows from west to east. Lengths are px here, 1 px is .375 units; down the picture 1 px is .65 units.

| Race | Rows between two lights | Piece | Variant 0 | Variant 1 |
|---|---|---|---|---|
| White shell | none: ribs run from light to light in one curve, 3 to half a tile | a fourteenth of a rib, 1.5 px high | a pod behind the light, no rib beside it | ribs only |
| Saucer monument | 4 beds, 5.2 px apart | 3.3 px of a bed, 1.3 px high; a path across every 26 px, in turns | a roof on columns with an arm | a round basin before the light |
| Stealth keep | 3 rows of fins, 6.5 px apart, every second one moved by half | a fin, 8.7 px long, 5 px high, slope to the right | a hut behind the light | a flat hatch before it |
| Desert fortress | 4 rows of blocks, each 5.2 px further left than the one behind it | a slab of the bed with a block, 2 px high | every block | a long tank for two blocks |
| Tether | 3 rows in even waves and a path for the cable | 2.2 px of a row, 2 px high | a slim pylon | a low post, a gap in a row |

Two run along the light as well: the channel of the fortress, with a gate house where it ends on the right, and the cable of the tether, which hangs from post to post over the borders and is tied to a block where the field ends.

## The models as numbers

`page/capitals.json`, `towns.json` and `fields.json` hold one model for each race, `patches.json` the joined fields. `base` is basalt. Nobody needs Blender to read them. Lengths are units, in the frame of the tile, z is up.

| Key | Holds |
|---|---|
| `colours` | hex of each number of a tone; 13 is the side's colour, 14 that of the second side in a patch |
| `v`, `t` | points, x y z each; triangles, three points each |
| `m`, `mats` | the material of each triangle. `ramp`: wall that looks left, wall that looks right, top in the shade, top in the light. `emit`: one tone for all sides, or null. `loose`: no joints, no lines around it |
| `f`, `g`, `c`, `cells`, `red` | which top a triangle belongs to and how its joints show, read in `page/draw.js` |
| `lines` | one pixel wide: points, tone, tone one pixel below or -1, walls it belongs to, how far something may stand before it |
| `windows` | middle and the way it looks |

`page/draw.js` draws a picture from these. It is the shortest text of the rules for faces and lines.

## Drawing them again

Needs Blender 5.3, and Bash. In this folder:

    bash run.sh white-shell capital 0 fast     # capital, town or field; picture in white-shell/out
    bash patch.sh white-shell                  # the joined fields from four sides
    bash patch.sh white-shell ground           # on grass, rock and sand
    bash page/export.sh && bash page/export.sh patch && node page/pictures.mjs

`run.sh`, `lab.py` and `style.py` are those of `../13` with the four tones, turning and export added.

## Still weak

- Keep: from the right a row of fins closes to a dark strip.
- Shell: from the left the slits of the drill are small black bits.
- The lone fields of shell and tether hold less than that of basalt.
- Each race has one drill, basalt has eleven layouts.
- Nothing is made simpler for far away yet.
