# The home planets

Each of the five races besides basalt has a planet in its own style. Rules, words and prices are the same on all of them. The game draws them by itself, there is no model: **the code is the source**.

The aim: six planets that one hand drew. Each is known at first sight, and none is louder than basalt.

| To see | Open |
|---|---|
| All six, near | `look/near.png` |
| All six, whole | `look/whole.png` |
| All six from the other side, with the large woods | `look/woods.png` |
| One in a match | `cargo x look home-shell`, `home-saucer`, `home-keep`, `home-fortress`, `home-tether` |
| All six grounds in any colours | `cargo x look colours-rust`, with the word of a set below |
| All six to turn by hand | `index.html`, see [Tools](#tools) |

![All six planets, near](look/near.png)

Where this text and the pictures disagree, the pictures win. For basalt: `art/basalt/STYLE.md`.

## One form for each planet

Basalt is one form all over, the six-sided column. So is each of these. Ground, water and wood are the same form, and the first glance must tell it.

| Race | One form | Ground | Water | Wood | Moves | File |
|---|---|---|---|---|---|---|
| White shell | a skin that winds | empty white, one fine line beside each shore | still and black, two lines beside the shore | one skin on edge, winding from the rim to the middle | nothing | `pearl` |
| Saucer monument | a lid on a foot | plain moss | still and black, five leaves in some bays | mushrooms: one or two colonies on a tile, large dark ones and slim bells between them | nothing | `caps` |
| Stealth keep | a broken plate | one black plate for each tile | lava: cold crust, rivers of heat | splinters of glass | the hottest runs along its river, now and then a plate melts | `crust` |
| Desert fortress | a level layer, a ridge | sand in long ridges | a sea of sand in winding dunes | one red rock in layers, blocks with a pale top on it | nothing | `dunes` |
| Tether | a bent blade | streaks of long grass | big waves away from a calm north | trees the storm has bent | waves, grass, trees, rain | `storm` |

The files are in `crates/planet/src/build`. What they share: `homes` (ground, shores, lines), `flow` (a round line along tiles), `contour` (height lines and steps), `wind` (lines of one wind). The tones are in `crates/planet/src/home.rs`.

## Tones

- Twelve, as on ice. The four sides never change. The other eight have colours of their own on each planet, in the same steps from dark to light.
- Ground, buildings, units and interface are painted with these eight, so all of them change together. Nothing has a colour from another planet.
- **Contrast** is that of basalt: near black to near white. `homes table` prints the steps. Ground to shade is 9.4 on ice; 10.5, 6.7, 7.4 and 4.7 on shell, saucer, fortress and tether. The ground of the keep is black, there the edges do the work.
- Hard flat tones on the same pixels as basalt. No gradient, no blend, no dither.
- **Calm** is that of basalt too. OKLCH chroma: the sky about .06, dark tones up to .12, light ones under .03. Only the ground of saucer and fortress goes to .07.
- The tone of the ground belongs to the ground. A house that has it takes the next one: `Home::house`.
- What grows takes the tones with the hue of its planet. The greys between them belong to stone and concrete: grey mushrooms on green moss looked like a mistake.
- Nothing that stands on the edge of the planet has the tone of the sky on top, or it is gone there.

## Other colours

Ground and colours are chosen apart: `ground moss` and `colours sand` in a level. Besides the six that belong to a planet there are twelve sets. Each comes from a real thing, looked at in photos first.

| Word | From | Sky | Ground |
|---|---|---|---|
| `deep` | crystals of azurite on pale rock | deep blue | blue white |
| `ash` | a volcano under its own ash, seen from a satellite | silver lilac | silver |
| `ink` | ink and wash on rice paper | blue black | paper |
| `violet` | the inside of a geode of amethyst | violet | pale lilac |
| `rust` | plates of rusting iron | orange | dusty white |
| `brass` | a polished horn | gold | cream |
| `copper` | a copper roof with verdigris | verdigris | pale copper |
| `rose` | rose quartz | rose | pale rose |
| `bone` | bones bleached by the sun, before the sea | light blue | ivory |
| `mint` | broken chrysoprase | mint | milky green |
| `ember` | embers at night | dark orange | ash white, and amber where the ground has the tone of frost |
| `garnet` | a garnet with light behind it | dark red | pale red |

- A set is eight tones in the same steps from dark to light. In `deep`, `ink`, `ember` and `garnet` the tone of the sky is darker than its step, as in that of lava: a light sky of that hue would be another thing.
- Shadows have the hue of the thing, never a grey or a brown between two hues. That is what looked like mud: in the first round `ash` and `brass`.
- No blue set near the blue side: the first `deep` swallowed it. It went towards violet.
- Refused, in all levels: `moor` on any other ground, `lava`, `bone`, `ash` and `ember` on `moor`, `ember` on `moss` and `sand`. The lists `UNREAD` and `MUDDY` in `crates/planet/src/home.rs` say why.

A new set: eight tones in `Colours::palette`, then the test in `home.rs` says on which ground it is not read, and `cargo x look colours-<word>` shows it.

## Weight

A wood is about as heavy as the spires of basalt, above all a large one. It does not grow taller with its size.

How far it stands out over the edge of the planet, in units, on average and at most. `homes weight` measures it (2026-12-29):

| | One tile | A large wood |
|---|---|---|
| Basalt | 4.2 / 9.2 | 5.1 / 11.1 |
| White shell | 3.7 / 5.9 | 5.2 / 9.2 |
| Saucer monument | 3.8 / 7.7 | 6.0 / 10.7 |
| Stealth keep | 4.6 / 11.4 | 6.3 / 17.7, still the highest: within a wood its splinters are down to .7 of those that stand alone |
| Desert fortress | 3.1 / 6.0 | 5.5 / 10.3 |
| Tether | 2.7 / 5.6 | 4.4 / 9.0 |

A new wood: 4 to 6 on average, 12 at most.

## Do and don't

| Do | Don't |
|---|---|
| Look at photos of the real thing first, then draw | Draw what a mushroom or a tree is thought to look like. It comes out as a cartoon |
| One form for the whole planet | A second idea beside it, however nice |
| Set groups by hand, then change each a little by chance | Strew single things by chance. It reads as noise |
| Give each line a job: a shore, a border, the edge of a ridge | Cracks, scratches, half circles, stray strokes |
| Light a colony, a crown or a rock as one body: one side light, one side dark | Light each small part for itself. It glitters |
| A few large shapes, a few small ones between them | Many of the same size: pillars, stripes of equal width |
| Give each part a dark edge away from the light, so that it parts from the next | A pale line around it, white rims, flecks, a dark dot in the middle of a cap (an eye) |
| Real bodies, known from right above, from the side and at the edge of the planet | Flat pictures of a thing, set upright |
| Straight cuts and hard corners, as pixels and basalt have them | Smooth, round hills. They look like clay |
| Let a wood run on over the borders of its tiles | One small wood for each tile |
| Quiet water with things far apart, in one tone | Highlights on what is not the point |
| What stands in the wind moves, all in the same wind | One thing blown over and still. It looks frozen |
| Calm where all lines would meet, at the poles | A star of lines around a pole |
| Take the middle when one try is too noisy and the next too smooth | Go back to the first one |

Tried and dropped, so nobody tries again:

- **Shell:** cracks and pools of salt, plumes, many thin sails (scratches), few large sails (fins), even rings, a pinkish grey, round corners everywhere.
- **Saucer:** flat disc trees, mushrooms with flecks and grooves, all leaning one way to show their feet, funnels (leaves), stacks of flat stones, leaves that touch, three colonies on a tile.
- **Keep:** a dark mirror with torn bars, breaks and lifted corners on the land, even plates with even seams.
- **Fortress:** ribbed columns, slabs, short ripples, many table rocks (pillars), one smooth rock (clay), tops in the tone of the sky, single low places (craters), dunes in three equal stripes (wood grain).
- **Tether:** curly lines for waves, waves up to the pole, a canopy like a wave in teal, single crowns (tents), boughs as single leaves, clumps of large faces (stones), many small trees (camouflage).

## What the owner minds

| Said | So |
|---|---|
| "these planets are all lack contrast" | The steps of basalt, near black to near white |
| "a little bit too acid in comparason to calm basalt theme" | No stronger colour than basalt has |
| "why there is cracks", "so much random things in it" | A perfect skin has no break. Nothing is strewn |
| "random lines create just random noise but don't give any value" | No job, no line |
| "just some random 2d shape-sprites" | Bodies, not pictures of them |
| "it has to be more realistic mushrooms, not this cartoon style. reference real mushrooms" | Photos first |
| "the color of the new mushrooms doesn't match the game style" | The hue of the planet, never its greys |
| "approx. the same visual weight as the original spikes" | Measured, see above |
| "right now it's many pillars, while it has to be a more uniform shape", then "too smooth", "something in between" | One body, broken in straight lines |
| "with no highlights, a single color, to better reference the basalt style" | What is not the point has one tone |
| "the planet is plant-like, not abyssal" | The idea of the race's first picture stays |
| "maybe we can make it gradually calm on northen" | No meeting of lines at a pole |
| "the trees also have to move; now they look frozen" | One wind for all that can bend |
| "glitching a little during camera movement and sometimes z-fighting" | Look at it while it turns, not only still |

The owner called the shell's mountains good and the waves of the tether very good, and wants the quality of all of it kept (2026-12-29).

## Make one, or change one

1. Say the one form in five words. No form: stop, think on.
2. Look at five photos of the real thing. Note what makes it that thing: outline, how it groups, where the dark is.
3. Set the eight tones in `home.rs`, then `homes table`. Compare with the row of ice.
4. Ground and water first, empty. They must be calm alone.
5. Then the wood: one tile, three tiles, a large one.
6. Look at it: near, whole, from the other side, beside basalt, in a match on a phone. Name the three worst faults, mend them.
7. `homes weight`.
8. Turn it by hand, slowly, at three distances. Nothing may flicker, jump or cut into something else.
9. `homes times`, and compare with the table below. Slower than the shell is too slow.

A change to one planet: the pictures of the others stay the same to the pixel.

## Speed

Milliseconds for one picture of 260 × 563, size 4, one thread, release, on an i7-12800H with other work on it (2026-12-29). `homes times`, the best of five.

| | Whole, turning | Near, turning | At rest, 12 times a second | Built anew | One more building |
|---|---|---|---|---|---|
| Ice | 7.5 | 8.9 | 3.7 | 50 | 3 |
| White shell | 11.9 | 13.2 | 4.4 | 131 | 25 |
| Saucer monument | 9.6 | 11.4 | 3.6 | 45 | 9 |
| Stealth keep | 8.5 | 9.9 | 2.9 | 82 | 5 |
| Desert fortress | 8.7 | 9.8 | 3.3 | 46 | 8 |
| Tether | 9.9 | 11.0 | 8.3 | 63 | 21 |

In a browser build about the same again: 9 on ice, 16 to 20 on the shell while it turns.

- What stands still is drawn once. What moves goes into the top layer and is drawn over it: `Part::Wave`.
- A crown of the tether is built once, then each tuft is only pushed along. Built anew each time it was too slow.
- What is the same for all planets of a kind, such as lines of the wind, asks only for the planet, never for what is built on it. So nothing on the ground jumps when something is built.

## Tools

```sh
cargo run -p planet --example homes -- all.png ice pearl moss lava sand moor size=330x340 zoom=0 scale=2 row=3
cargo run -p planet --example homes -- table     # steps of the tones, contrast
cargo run -p planet --example homes -- weight    # how heavy the woods are
cargo run --release -p planet --example homes -- times 4
```

Words: `size=`, `scale=`, `row=`, `n=` size of the planet, `lat=`, `lon=`, `zoom=` 0 whole, 1 near, 2.2 nearest, `time=` a moment of what moves, and the names `ice pearl moss lava sand moor`.

| Picture | Words |
|---|---|
| `look/near.png` | `size=330x260 lat=-34 lon=46 zoom=1.6 scale=2 row=3` and all six names |
| `look/whole.png` | `size=330x340 lat=-6 lon=4 zoom=0 scale=2 row=3` and all six names |
| `look/woods.png` | `size=330x340 lat=30 lon=190 zoom=0 scale=2 row=3` and all six names |

`homes` writes PNG without packing. Pack a picture before it goes into the repo: same pixels, a tenth of the size.

The page, to turn all six by hand. It needs `planets.wasm`, which is built from the code and never committed:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release -p planet --example viewer --target wasm32-unknown-unknown
```

Put `target/wasm32-unknown-unknown/release/examples/viewer.wasm` beside `index.html` as `planets.wasm`, in a folder outside the repo or in `.look`, and serve that folder. `#tether` in the address opens one planet.

## Sources

All shapes are drawn new, in code. Photos were looked at, none is copied, traced or kept here.

| For | Looked at | Taken from it |
|---|---|---|
| Colonies | a photo of small caps on a stump in an autumn wood, as sulphur tufts grow | round caps shoulder to shoulder, the largest in the middle, black between them |
| Single mushrooms | Wikimedia Commons: *Macrolepiota procera*, *Clitocybe nebularis*, *Armillaria* | uneven rims, a pale foot, groups of old and young |
| Trees | Wikimedia Commons: "windswept tree" | the trunk bends to the lee, boughs stream one way, low to the wind and high behind |
| Sea of sand | NASA pictures of the Rub al Khali on Wikimedia Commons | winding ridges, one light edge, one dark side |
| Rock | Wikimedia Commons: aerial views of mesas and the Grand Canyon | level layers, straight breaks, a pale top |
| The idea of each planet | the owner's first pictures of the races, from the time before this game | mood, form of the plants, tones as a start |

Licences of the photos were not needed, because nothing of them is used. Put a photo into the repo only with its licence.

## Weak, or open

- The glass of the stealth keep is one and a half times as heavy as basalt on average, twice at most.
- The white tips of the spires on ice come and go a little while the planet turns.
- No real phone has shown any of it. While it turns the shell takes one and a half times as long as ice, and at rest the tether twice as long, because its wood, grass and waves move.
- Only planets of size 4 were judged closely.
