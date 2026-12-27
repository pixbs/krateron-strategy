# Striders, the units

What they look like and why: section 13 of `../basalt/STYLE.md`.

| File | What |
|---|---|
| `build.py` | All sizes as numbers. Writes `striders.blend` |
| `striders.blend` | Twelve models: 2 sizes, 3 ranks, 2 poses. 1 unit is 1 pixel. Only the front view counts (numpad 1) |
| `export.py` | Reads the `.blend`, writes `../planet-js/units-b-striders.json`: adds the rim of snow, the rise and the walk |
| `ranks.png`, `tiles.png`, `phone.png`, `walk.png` | All ranks and poses; on every kind of tile, near and far; n = 2 and 4 on a phone; walking |
| `walk-large.png` | The large ones: six steps, ready, done. They have no model, their source is `crates/planet/shapes/striders.txt` |

```sh
blender --background --factory-startup --python-exit-code 3 --python build.py
blender --background --factory-startup striders.blend --python-exit-code 3 --python export.py
```

Change the shapes in `build.py` or by hand in the `.blend`, not both: `build.py` writes the file anew. Needles and light are curves, one point for each bend.

## The JSON

- `near`, `far`: three ranks each, with `ready` (2 pictures), `done` (1), `walk` (6, to the right; to the left play them backwards). `near_from`: px per unit of ground from which the near size is drawn.
- A picture: `rows` from top to bottom, one sign for each pixel. `~` night, `b` shade, `#` snow, `o` the side's colour, `.` nothing. `x`: the first sign of a row, in pixels right of the feet. `y`: the first row, in pixels above the feet.
- `spots`: where the feet are, units of ground to the east and south of the tile's middle, for each kind of tile (`town` is the drill, `field` the panels, `capital` the base, `forest` the spires). On a drill, east is multiplied by `yard[layout of the drill]`.

To draw one: find the pixel of the feet, round it, copy the signs. Never scale, turn or mirror. For what stands before it, a unit is as deep as an upright thing on its spot. `../planet-js/units.js` does this for WebGL; open the page with `?demo=4&family=b-striders`.
