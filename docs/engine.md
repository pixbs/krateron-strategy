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
| `veil` | The clouds of a planet in fog. They are found on a net of 2 or 4 pixels from noise that is made once, and lie over the ground but under all that is higher than 3 units |
| `home` | What a planet is like: its ground with its sky, and its colours, chosen apart. `Home::of` finds both by the races of the rivals, `Home::told` by the words of a level |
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
- Twelve tones: `Colour` has four of basalt, the owner's, and dusk, steel, pale, frost. The last four only on buildings and units of the five races, frost on the clear ice of the land, and steel and dusk on the tiles that `Painter::darken` turns dark: all other ground, spires and all of basalt, its units too, keep theirs. On the night side dusk turns `night`, steel turns `dusk`, all others `shade`.
- On another planet than that of ice the eight tones that belong to no side have other colours, `Picture::palette`, and the sky may have another tone, `Picture::sky`. The painter knows tones only. What it must know about a planet is in `Style`, `home.rs`: ask there, never for the name of a planet.
- `Ground` says which tone lies where, `Colours` what the eight tones look like. So other colours change `Picture::palette` and nothing that is built. Eighteen sets, where each comes from: `art/source/home-planets/README.md`.
- What stands free on the sky asks the picture: `Picture::ink` for words and signs, `Picture::quiet` for the quieter tone on any dark ground. Never name glacier for it: it is wine on lava. A pixel of the sky is found by `Globe::is_sky`, for there are clouds and rain in it.
- Whoever fills a whole picture calls `Picture::clear`: it takes the colours of the last planet away.
- Dusk, steel, pale and frost stand on the ground and the woods of those planets too. `Home::house` gives a house the next tone where the ground has its own, in all colours. The black ground of lava cannot get darker: there the tiles that can be reached get lighter, `Style::reach`.
- `Part::Wave` is for what moves while the ground stands still, as figures do: it goes into the top layer and throws no shadow on the ground. `Part::Flow` is hot lava.
- A tone takes four bits in `Look::is` and in the steps, so sixteen is the most. `Look::is` has no bit left.
- A face with `Part::Figure` belongs to a figure of a squad, `mid` is the place of its feet. The painter moves the figure by whole pixels, makes it larger from far away, leaves out what looks away and asks once whether it stands in the shade. Nothing changes its pixels later, on the night side neither. In `Look::is` it is `LOOSE` and `JOINTS` together.
- The clothes of a squad are those of the race of its side: `shapes/squads.txt` for basalt, one file for each other race, all made by the `shapes.py` beside their `figure.json`, with fewer faces than on the page. Faces of the part `cloth` fly in one wind for the whole planet, `units::wind`, `Stance::cloth` and `Breeze`; light and shade run along them in tones next to each other, `units::folded`. It stands still from far away, with less motion and on one who kneels. What a figure holds is a part of its own, `held left` and `held right`: in a strike it goes ahead.
- `units::squad` says where the three figures of a tile stand: tables for each house and tower, on panels and in spires `units::settle` moves each to the nearest free place. A new house or layout needs its line there; `tests/units.rs` fails if one stands in a wall or a wall hides its head.
- A needle is drawn flat, and all of it is as near as its foot. So of two that cross one stands before the other as a whole. With the true depth thick ones cut into each other, and that flickers while the planet turns. Its width comes from the zoom, never from its own distance, and only its foot stands on a whole pixel.
- `build::acts` moves the figures: `Act::row` is the table of what they do and for how long, `Stance` says where each part is at one moment.
- What a tile carries stays within 14 units of its middle, seen from above, or it may vanish at the edge of the picture.
- Only ids of tiles cross between rules and planet, never the number of an edge: the order of neighbours differs.

## Check by picture

- `crates/planet/tests/scenes`: what stands on four planets (`n.state`), how the original built them (`n.mesh`), and ten views of them (`n-name.view`) with their pictures.
- A builder's faces, compared by material with the list in `n.mesh`: same order, 1e-3 units apart at most.
- One builder at a time in place of the file's faces: the pictures stay within .05 %, close up .15. Where a needle stands, and a pixel around it, the tests do not compare: needles are thicker than in the original, `load::differ`. Without any shadow at all only .16 to .57 % differ, so a softer limit proves nothing.
- More scenes: `node art/planet-js/dump/dump.mjs <folder>`.
- The original in a browser: serve `art/planet-js`, open `?demo=2`, 3, 4 or 6. It has no units.

## What lies packed

In the apps the large files lie packed, and who needs one unpacks it: `crates/kit/src/packed.rs`, as gzip does it, in a form of its own. The build scripts pack them from the files in the repository, at every build. In a page nothing is packed: Brotli packs the whole game on its way.

| MB (as of 2027-01-02) | In the repository | In the app | Unpacked when |
|---|---|---|---|
| Words of 15 languages, without comments | 3.74 | 0.95 | a language is spoken, only that one |
| Poses of the figures | 1.94 | 0.96 | a figure is first drawn, only that one |
| Characters of Japanese, Korean, Chinese | 0.76 | 0.09 | a language is spoken. What the list of languages needs lies beside them, as it is |
| Shapes of the planet | 0.62 | 0.16 | the first planet, house or squad is built |

- Not packed, for it is small: other sprites 0.22, levels 0.13, music 0.05. Code is 3.2.
- One more large file: `packed::keep` in the build script, then `packed::open`, or `packed::text` for a text that is needed until the end. A file has less than 1 MB.
- Words and characters stay in memory once they are unpacked, some 0.3 MB for a language. Of poses and shapes only what is made of them stays, as before.
- The words with their comments are in `cargo x` and in the tests, for `words::proof`. No app and no page has them.

## Speed

One picture, one thread, release, on an Apple M4 with other work on it (as of 2026-12-27), in milliseconds. First the usual view, then the worst. Near is the camera of `docs/play.md`, "View".

| n | Picture | Native, whole planet | Native, near | Browser build, whole | Browser build, near |
|---|---|---|---|---|---|
| 2 | 260 × 563 | 1.7 / 1.8 | 1.7 / 1.9 | 2.2 / 2.4 | 2.1 / 2.3 |
| 3 | 260 × 563 | 2.2 / 2.4 | 2.6 / 2.8 | 2.7 / 3.2 | 3.3 / 3.7 |
| 4 | 260 × 563 | 3.0 / 3.3 | 3.6 / 3.9 | 3.7 / 4.0 | 4.6 / 5.2 |
| 6 | 260 × 563 | 2.4 / 2.6 | 5.0 / 5.2 | 2.8 / 3.4 | 5.2 / 5.5 |

- No phone was measured. Reckoned at three times an i7-12800H, on the camera of 1.1: about 20 ms native, 27 in a browser at n = 4.
- **How fast a device is, it says itself**: `?scene=speed`. Two matches of size 4, near, with 12 squads, ten seconds each, while the planet turns: a usual one on basalt, then the worst that is known, buildings of the white shell with six high towers and panels on all other land. For both the usual picture in milliseconds, the worst one, and pictures a second. The first second of each does not count: a browser runs new code in haste. A tap begins again, with less motion it begins only then. The shell measures each picture, `Game::took`, until its pixels are ready and not until they are on the glass.
- `cargo x times` measures again, here and in the browser build under Node, each step and against limits. The best of several rounds counts.
- The view of the sun keeps only the cells that the picture asks for: `ShadowMap::asked` looks where the faces that are drawn ask for their light. What is thrown beside them is left out. Who lets `look` ask at a new place, farther from a face, makes `ASKED` larger.
- What #880 brought, old against new in turn on GitHub's machines, 260 × 563 (as of 2027-01-02). The step `shadow` takes half as long nearest; near it takes 4 to 38 % less in a browser on ARM, on x86 from 3 % more to 31 % less, and native at n = 4 some 5 % more. The rest comes from solids and looks.

| Milliseconds, old → new | Browser build, ARM | Browser build, x86 | Native, ARM | Native, x86 |
|---|---|---|---|---|
| n = 4, near | 8.1 → 7.5 | 8.6 → 7.9 | 5.4 → 5.1 | 6.7 → 6.3 |
| n = 4, nearest | 10.3 → 6.9 | 11.7 → 7.1 | 6.4 → 4.4 | 7.3 → 5.3 |
| n = 6, near | 10.0 → 8.4 | 10.9 → 9.0 | 6.7 → 5.8 | 8.3 → 7.0 |
| n = 6, nearest | 12.1 → 7.8 | 13.5 → 8.0 | 7.4 → 5.0 | 8.4 → 5.9 |
| n = 4, near, white shell, 6 high towers, 12 squads | 19.1 → 18.0 | 20.2 → 19.1 | 14.1 → 13.9 | 17.0 → 16.1 |

- All the pictures of `cargo x times` together take 1 % fewer instructions than on the camera of 1.1, which stood at 35.264° and 2.667 pixels.
- While only the glow moves, solids and shadows are kept: at n = 4 near 1.8 native, 2.4 in the browser build.
- While squads breathe, `Fresh::Figures` draws only them again; the ground and its shadows are copied from the picture before. 12 squads at n = 4 near in the browser build, on a Mac at half its pace: 7.3 ms and 1 to build them, the glow alone 5.9 (as of 2026-12-28). A corner that faces share moves once for all of them. With the wind the desert fortress takes 13 to 17 % longer than basalt, the limit is 20 (as of 2026-12-29): `squads breathe` in `cargo x times`.
- What turns on a tower goes the same way, in the last layer, 12 pictures a second and near only. It is built once, `tower::Turning`; for a picture its points are only turned. The tops of the frame take their light without it, or a thin shadow would make them blink. Six high towers with 12 squads at n = 4 near, all land built on: a picture of what moves takes 12 to 21 % less than one of the whole planet, in the browser build too (as of 2026-12-29).
- The wind of the tether goes the same way: waves, grass and crowns are `Part::Wave` in the last layer, `Storm` moves them. A crown is built once and then only pushed along, two triangles of a blade are filled as one. At rest on the whole planet, n = 4, 260 × 563, native on an Apple M4 with other work on it: 3.5 ms, ice 1.4, a picture of ice drawn anew 3.3 (as of 2026-12-29). `homes times` in `art/source/home-planets`, and the row `storm of the tether` in `cargo x times`.
- After 30 seconds without an input nothing moves by itself and no picture is drawn, until the next input: `Shared::quiet`.
- A device that misses two steps of the screen for a picture, more than 34 ms, leaves out every second one while the planet turns: `Stage::step`.
- A rival chooses one command between two pictures. That takes half a millisecond at most on an Apple M4, level 15 and 16.
- **Fog** costs nothing over all: the clouds take 0.9 to 1.5, but what lies wholly under them, two tiles and more from their edge, is one flat lid without ground, water and shadows. n = 4, three tiles of four under clouds, 260 × 563, native on a runner of GitHub, x86: ice whole 4.2, without fog 4.9, near 5.1 and 5.9, lava near 5.2 and 7.4, moor near 8.7 and 8.7. The limit is the same view without fog plus 1 (as of 2027-01-02).
- **Old against new while the machine is busy**: both versions of the crate in one program that draws each view with both, in turn, on a runner of GitHub, ARM and x86. What did not change then agrees within one percent, and the same program compares the pictures pixel by pixel. Times of one version alone say nothing there: each run gets another processor.
- Tried in #880 without gain: the ends of a row in floating point (slower on ARM), asking each pixel of triangles up to eight wide instead of four, no search for the sky in the middle of the planet. Vector instructions in the browser build, `simd128`: 6 % less for a picture near, and Safari only from 16.4 on. Not done.
- Tried in #142 without gain: sharing the points between faces (finding a corner is cheap, short rows of pixels are not), fewer tiles in the view of the sun. Leaving out all faces that look away changes pictures: the houses of the races have open walls. The pieces of fields are whole bodies, `Face::shut`: there it is done, and a picture changes by a few single pixels.

## Still hard

1. **Wires.** The original finds no way around the houses for some borders: 0, 4, 4, 13, 12 lost pieces at n = 2 to 6. Way out: when a drill is built, try all eleven layouts against its borders and keep the best.
2. **Tall things hide tiles.** A tile right behind a base is hidden from the south. The planet turns by itself to what matters.
3. **Small tiles.** On the whole planet they are under 44 points on a phone from n = 5 on. A tap there comes nearer first.
4. **Two drawings.** The near one starts at 1.3 pixels a unit, so a match shows the far one only on size 6, on the smallest pictures. Every new thing needs both.
5. **Marks on a rival's land** are lines: a face knows only the side of its own tile.
6. **A tile filled with ice** as a mark was tried and refused: it has the colour of the sky, so the planet was full of holes.
