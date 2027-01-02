# Figures with files of their own

All after the first ten. No list names them: the files are enough, so several can be made side by side.

| File | Holds |
|---|---|
| `<name>.mjs` | the solid and what it does in each mood |
| `<name>.json` | Made: its poses, one entry as in `poses.json`, and `air` |
| `../look/<name>.png` | Made: the eight moods in two rows, in the order of the game, then four sides |

What `<name>.mjs` exports:

- `solid(tools)`: `yaw`, `pit`, `K`, `CX`, `CY`, `waves`, `mid(st)`, `w3(p)` and `f(x, y, z, st)`, as in `../story.mjs`.
- `calm`: the list of calm poses. `moods`: for `glad`, `low`, `think`, `surprise`, `worry`, `angry` and `alarm` one step on the way `in`, then the `loop`, as in `../moods.mjs`.
- `air`, if the wave stands in the open: `inside` the figure, or `everywhere`.

| In the folder above | Does |
|---|---|
| `node carve.mjs out.png 5 ring,<name>` | stills beside the city |
| `node bake.mjs poses <name>` | `<name>.json`: some two minutes |
| `node look.mjs <name>` | `../look/<name>.png` |
| `node ../../../crates/kit/sprites/characters.mjs <name>` | the file of the game |

`BIG=1` before a command carves half as large, in seconds: good for a first look at the shape. Each level top is dark there, which it is not at full size.

Then its entry in `FIGURES` of `crates/kit/src/character.rs`, where its wave and its movement are, its voice in `crates/x/src/voices.rs` and `VOICES`.
