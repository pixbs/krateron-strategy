# How the planet is drawn

Rust draws the planet by itself, on the processor, into a picture of about 140,000 pixels in twelve colours. No graphics driver, no shader. So a picture is the same on every machine, and a test or a command makes one without a window.

```
rules::State -> game::stage -> planet::build -> meshes -> Painter -> kit::Picture
```

The first planet was a web page, `art/planet-js`, plain JavaScript with WebGL2. The painter equals it: in ten scenes and 48 random views about 1 pixel in 5,000 differs, on the edges of shadows. What the page still has and Rust has not are the builders.

## The painter, done

`Painter::draw(&Scene) -> Picture`, `Painter::pick(x, y) -> tile`. No `unsafe`, no dependency but `kit`.

| Module | Does |
|---|---|
| `scene` | The types a builder fills: `Planet`, `Mesh`, `Face`, `Line`, `Pane`, `Material` |
| `camera` | `View` and `Frame` to `Camera`, in whole pixels. `RISES`: how far above the middle of the planet the picture goes when it is near. `Detail`: which tiles are drawn for near, and the change between |
| `sight` | Everything about a tile in this picture |
| `raster`, `solid` | Triangles; which face each pixel shows; needles, figures of a squad |
| `shadow`, `look` | The view of the sun; the tone of each face that is seen |
| `steps`, `lines` | Tones, ink, finish, air, night; the thin grid of tiles, lines, windows, the heads of figures |
| `home` | What a planet is like: its eight tones, its ground, its sky. `Home::of` finds it by the races that meet there |
| `maths` | Own `sin`, `cos`, `power`, `hash`: those of the system differ from machine to machine |

## The builders, one issue each

`build::world` first, the others at the same time. What they owe the painter:

- Units of the tile kit, the planet around 0, north is +y. Radius `130 * sqrt((10n² + 2) / 642)`. The sea lies at height −3.
- The middle of a tile is up × radius, on the sea up × (radius − 3).
- Three meshes: ground and buildings; sea; units, marks and borders. At equal distance the later one wins.
- A face is flat and convex, counter-clockwise from outside. Its light is measured at `mid`: the mean of its points, unless a piece of a larger top names that one's middle (panels, plates of ice). `height` is counted in the frame of its tile.
- Normals: each part rounded to 1/127, or some faces change at a limit.
- `number`: tops of one height with different numbers get a joint between them. Pieces of one top on two tiles share a number. For a needle it is place in the bundle << 8 | distance to the snow behind.
- A border stands once for each pair of tiles: same level, not one zone, not spires beside open ground, not ice beside water.
- 1,024 tiles and 255 materials at most. A pixel keeps the number of its material only below 64. What comes later in the table gets 0 there, so it may have no joint, no rim, no mast and no needle. All that lies on the home planets stands there, from `OfNight` on.
- Twelve tones: `Colour` has four of basalt, the owner's, and dusk, steel, pale, frost. The last four only on buildings of the five races, and frost on the clear ice of the land: all other ground, spires, units and basalt keep theirs. On the night side dusk turns `night`, steel turns `dusk`, all others `shade`.
- On another planet than that of ice the eight tones that belong to no side have other colours, `Picture::palette`, and the sky another tone, `Picture::sky`. The painter knows tones only. What it must know about a planet is in `Style`, `home.rs`: ask there, never for the name of a planet.
- Dusk, steel, pale and frost stand on the ground and the woods of those planets too. `Home::house` gives a house the next tone where the ground has its own.
- A tone takes four bits in `Look::is` and in the steps, so sixteen is the most. `Look::is` has no bit left.
- A face with `Part::Figure` belongs to a figure of a squad, `mid` is the place of its feet. The painter moves the figure by whole pixels, makes it larger from far away, leaves out what looks away and asks once whether it stands in the shade. Nothing changes its pixels later, on the night side neither. In `Look::is` it is `LOOSE` and `JOINTS` together.
- `units::squad` says where the three figures of a tile stand: tables for each house and tower, on panels and in spires `units::settle` moves each to the nearest free place. A new house or layout needs its line there; `tests/units.rs` fails if one stands in a wall or a wall hides its head.
- Woods, waves and grass that move are `Part::Wave`: they go into the top layer and are drawn anew at each beat, 12 a second, while ground and shadows are copied. They throw no shadow. `build::storm` keeps them ready and only pushes them along.
- A needle is drawn flat, and all of it is as near as its foot. So of two that cross one stands before the other as a whole. With the true depth thick ones cut into each other, and that flickers while the planet turns. Its width comes from the zoom, never from its own distance, and only its foot stands on a whole pixel.
- `build::acts` moves the figures: `Act::row` is the table of what they do and for how long, `Stance` says where each part is at one moment.
- What a tile carries stays within 14 units of its middle, seen from above, or it may vanish at the edge of the picture.
- Only ids of tiles cross between rules and planet, never the number of an edge: the order of neighbours differs.

## Check by picture

- `crates/planet/tests/scenes`: what stands on four planets (`n.state`), how the original built them (`n.mesh`), and ten views of them (`n-name.view`) with their pictures.
- A builder's faces, compared by material with the list in `n.mesh`: same order, 1e-3 units apart at most.
- One builder at a time in place of the file's faces: the pictures stay within .05 %. Where a needle stands, and a pixel around it, the tests do not compare: needles are thicker now than in the original, `load::differ`. Without any shadow at all only .16 to .57 % differ, so a softer limit proves nothing.
- The home planets of the five races have no original. They are looked at: `art/source/home-planets/README.md`, with the tools for it.
- More scenes: `node art/planet-js/dump/dump.mjs <folder>`.
- The original in a browser: serve `art/planet-js`, open `?demo=2`, 3, 4 or 6. It has no units.

## Speed

One picture, one thread, release, on an Apple M4 with other work on it (as of 2026-12-27), in milliseconds. First the usual view, then the worst. Near is the camera of `docs/play.md`, "View".

| n | Picture | Native, whole planet | Native, near | Browser build, whole | Browser build, near |
|---|---|---|---|---|---|
| 2 | 260 × 563 | 1.7 / 1.8 | 1.7 / 1.9 | 2.2 / 2.4 | 2.1 / 2.3 |
| 3 | 260 × 563 | 2.2 / 2.4 | 2.6 / 2.8 | 2.7 / 3.2 | 3.3 / 3.7 |
| 4 | 260 × 563 | 3.0 / 3.3 | 3.6 / 3.9 | 3.7 / 4.0 | 4.6 / 5.2 |
| 6 | 260 × 563 | 2.4 / 2.6 | 5.0 / 5.2 | 2.8 / 3.4 | 5.2 / 5.5 |

- No phone was measured. Reckoned at three times an i7-12800H, on the camera of 1.1: about 20 ms native, 27 in a browser at n = 4.
- `cargo x times` measures again, here and in the browser build under Node, each step and against limits. The best of several rounds counts.
- All the pictures of `cargo x times` together take 1 % fewer instructions than on the camera of 1.1, which stood at 35.264° and 2.667 pixels.
- While only the glow moves, solids and shadows are kept: at n = 4 near 1.8 native, 2.4 in the browser build.
- While squads breathe, `Fresh::Figures` draws only them again; the ground and its shadows are copied from the picture before. 12 squads at n = 4 near in the browser build, on a Mac at half its pace: 7.3 ms and 1 to build them, the glow alone 5.9 (as of 2026-12-28).
- After 30 seconds without an input nothing moves by itself and no picture is drawn, until the next input: `Shared::quiet`.
- A device that misses two steps of the screen for a picture, more than 34 ms, leaves out every second one while the planet turns: `Stage::step`.
- A rival chooses one command between two pictures. That takes half a millisecond at most on an Apple M4, level 15 and 16.
- Tried in #142 without gain: sharing the points between faces (finding a corner is cheap, short rows of pixels are not), fewer tiles in the view of the sun. Leaving out all faces that look away changes pictures: the houses of the races have open walls. The pieces of fields are whole bodies, `Face::shut`: there it is done, and a picture changes by a few single pixels.

## Still hard

1. **Wires.** The original finds no way around the houses for some borders: 0, 4, 4, 13, 12 lost pieces at n = 2 to 6. Way out: when a drill is built, try all eleven layouts against its borders and keep the best.
2. **Tall things hide tiles.** A tile right behind a base is hidden from the south. The planet turns by itself to what matters.
3. **Small tiles.** On the whole planet they are under 44 points on a phone from n = 5 on. A tap there comes nearer first.
4. **Two drawings.** The near one starts at 1.3 pixels a unit, so a match shows the far one only on size 6, on the smallest pictures. Every new thing needs both.
5. **Marks on a rival's land** are lines: a face knows only the side of its own tile.
6. **A tile filled with ice** as a mark was tried and refused: it has the colour of the sky, so the planet was full of holes.
