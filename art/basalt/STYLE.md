# Basalt organ: the style guide

For anyone who makes a new asset for this game. The aim: it looks as if the same hand drew it on the same day as the rest.

State: 2026-12-26. Paths start in the folder above this one, `art`: `source/13` is the kit, `source/` the drawing tool, `sets/13-basalt-organ` the finished tiles, `planet-js` the first planet, a web page.

The guide is older than the words of the game. Capital is the base, town the drill, field the panels, forest the spires, empty land the snow between them. The owner of a tile is its side.

**px** is one pixel of the picture, never of the screen. **X, Y** are px from the middle of the tile, right and down. A **unit** is a length in the 3D model. **Main view**: turn 0, drawn alone. **Near** a tile is 52 px wide, **far** 29 px or less.

| You draw | Read | Skip |
|---|---|---|
| A building | 1 to 9, 11, 13 to 17 | In 6: what is wild |
| Something nobody built | 1 to 8, forest and land in 10, 11, 13 to 17 | In 6: what is built and dug. In 8: windows |
| A unit | 1 to 5, 7, 13 | |
| A button | 2, 4, 12 | |

[1 What it is](#1-what-it-is) · [2 What is decided](#2-what-is-decided) · [3 The idea of the world](#3-the-idea-of-the-world) · [4 Colours](#4-colours) · [5 Measures](#5-measures) · [6 Shapes](#6-shapes) · [7 Light and shadow](#7-light-and-shadow) · [8 Lines and detail](#8-lines-and-detail) · [9 The owner's light, and the net of wires](#9-the-owners-light-and-the-net-of-wires) · [10 The tiles](#10-the-tiles) · [11 Far away and on the planet](#11-far-away-and-on-the-planet) · [12 Interface parts](#12-interface-parts) · [13 Units](#13-units) · [14 Make a new asset](#14-make-a-new-asset) · [15 Checklist](#15-checklist) · [16 What breaks the style](#16-what-breaks-the-style) · [17 The tool](#17-the-tool) · [18 The files](#18-the-files)

## 1. What it is

An ice planet in hard, big pixels. Its rock is basalt, which breaks into six-sided columns like the pipes of an organ. People here do not build. They raise, level and split the columns of the ground. So a city is a cliff of black and blue pipes under white snow, and one thin line of light in its owner's colour climbs through the cracks. Four flat tones, no outline, no gradient. Much empty snow, one idea per tile, tiny windows.

![The approved capital](look/capital.png)

This picture is the contract. It is `source/13/approved/hero.png`. Where this text and the picture disagree, the picture wins.

### The signature

**What people build** shows seven signs. A ruin shows 1, 2, 6 and 7.

![The second town, its seven signs numbered](look/signature.png)

1. **One sheer front.** Pipes drop from the roof to the snow in one go. A stair of low walls is the decks of a ship.
2. **One honeycomb roof:** 4 columns or more, two rows deep or more, with its joints. A single column that stands free is a chimney.
3. **White steps before the dark.** One or two low columns, 5 to 9 px high, stand at the foot of the front or at its end. Their white tops break the dark wall. Without them a house is a box.
4. **One sweep of light:** mast, roof, upright, wire. In pieces it is a flash of lightning, in one line with the mast a candle, on two legs a walking man.
5. **One owner's roof** before something dark. Without it the house looks unfinished.
6. **One cast shadow** to the upper left.
7. **Empty snow** on more than half of the tile. Of all tiles with houses only the capital has less.

**What grows wild,** a wood or a rock, shows four others:

1. **Points,** never a level top.
2. **Bundles:** each a crowd of pipes that close around one root.
3. **One highest point,** off the middle.
4. **One cast shadow on snow.** Only a wood stands on bare rock.

It has no light, no window, no mast.

### Rank

Rank is judged in the picture, not in the model. Rows count from 0 at the top of the picture of 80 × 80 px. The back corner of the tile lies in row 32.

| Rank | | Roof, px high | Tip of the mast, px high | Highest px | Highest white px | Patches of one colour |
|---|---|---|---|---|---|---|
| 1 | Capital | 36 | 45 | row 1 | row 5 | 123 |
| 2 | Town | 13 or 14 | 21 or 22 | row 17 | row 22 or 24 | 40 to 48 |
| 3 | All else that is built: harbour, wall, station | 9 to 11 | up to 19 | row 20 or lower | row 26 or lower | up to 40 |
| | A ruin, of a capital too | up to 14 | – | row 22 or lower | row 22 or lower | up to 45 |
| | What nobody built | tip up to 22 | – | row 18 or lower | row 18 or lower | up to 52 |

- **Nothing new reaches a number of the capital, and rank 3 reaches none of a town.** A second tall or busy tile takes the rank of its neighbour.
- **The same goes for light.** A town with its wire drawn to the border has 4 % of its owner's colour. What has more outshines it.
- **What nobody built stays under the mast of a town.** Nobody owns it, so it is never the first thing one sees. The largest black area of a single rock is below 100 px; the capital has 108.

## 2. What is decided

| Decided | What follows |
|---|---|
| Serious architecture, not a toy | Lights and antennas stay. No flags, ships, vehicles, gadgets |
| Basalt organ is the style | The picture of the capital is the contract. Refused before: a grey-blue citadel, leaning slabs, strips of lit windows, a dish |
| The planet as a whole | Town, forest, land and sea were drawn to match the capital |
| From far away the borders of the tiles show as a thin grid | It goes as one comes near ([section 11](#11-far-away-and-on-the-planet)) |
| The lines of light form one net in each realm | [Section 9](#9-the-owners-light-and-the-net-of-wires) |
| A field is rows of hexagonal pans, close up and far away, never lines | [Section 10](#field) |
| Among other tiles the light of the capital leaves through the middle of a border | Drawn alone it stays as in the picture |
| A wire crosses own empty land | Never a wood, the sea or the land of others |
| A light without an owner is closed | [Section 4](#4-colours) |
| Own land shows | A line of 1 px in the owner's colour, .9 units inside the edge of the realm. Each side has its own pattern in that line, so nobody needs the colour: `docs/interface.md` |
| Units are squads in the clothes of their race, and no part of the basalt | [Section 13](#13-units) |
| Letters, signs, numbers, columns, marks | `docs/interface.md` |
| Tiles that the rules do not know: harbour, wall, ruin, mine, mountain | None is drawn |

![Refused: left the first building, right the second](look/refused.png)

Refused. Left: flag, shuttle, six lamps, tanks and a dish, all about the same size, and big windows. Right: grey steps, slanted slabs, strips of windows.

Yellow and green are weak on snow: contrast 1.5 and 1.9 to 1, and wires run mostly over snow. Who sees no red takes yellow and green for one colour, who sees no green takes red and green for one ([picture](look/colour-blind.png)). So colour is never the only sign of a side.

## 3. The idea of the world

The whole planet is one rock. Everything on it is this rock, ice, water or light. Two hands shape it:

| | What people tend | What nobody tends |
|---|---|---|
| Tops | level | pointed |
| Heights | in blocks: several columns of one height | each one different |
| Place | wall to wall on the honeycomb | in bundles, each from one root |
| Ground | snow, paving, pans of melt water, the floor of a hollow | snow. Bare blue rock only under a wood |
| Light, windows, masts | yes | never |
| Seen in | capital, town, field | forest, land, sea |

**The two never mix in one rock:** no level top on a wild pipe, no point on a house. Snow belongs to both. A house on bare rock loses its feet: blue wall, blue floor. A single rock on bare rock stands in a puddle.

People can do few things to a column:

| Do | Gives | Seen in |
|---|---|---|
| raise | tower, house, the steps of a field | capital, town, field |
| level | roof, terrace, yard | the calm block of the capital, every town |
| split | a joint that lets the light out | everything that has an owner |
| warm | pans of melt water in the snow | field |
| lower | a flat hollow that shows its floor | nothing yet |
| let a corner drop | 2 or 3 columns at one end, 4 px lower or more | nothing yet, meant for a ruin |
| join | a thin bridge | capital only |
| let it break | a crack, a fallen pillar | capital only, once each |

Left alone, the world does other things. Rock grows in bundles, crowds together, breaks off in steps, leans by 2 px. Water freezes into plates. Ice cracks, and the wind blows it free of snow.

**Say every new thing with the words of people or with the words of rock and ice.** What neither can say does not belong here: domes, tents, wheels, dishes, trees with leaves.

Examples of the thinking. None of them is in the rules of the game, drawn or approved:

| New thing | Said in this world |
|---|---|
| Wall | Two rows of columns of one height, one lit joint as its gate |
| Harbour | One sheer block at the shore, its foot in the water, one low pier before it. No stair |
| Mine | A low house, and beside it a hollow that shows its floor. No light leads into it |
| Ruin | A house of the town whose corner has dropped: 2 or 3 columns at one end stand 4 px lower or more, each at another height. The rest keeps its level honeycomb roof and its sheer front, wall to wall. 14 px at most, also where a capital stood. No light, mast, window or owner's roof, no line in the snow |
| Mountain | One bundle of 10 to 12 pipes, wall to wall, each with its own point |

## 4. Colours

### The four tones

| Name | Hex | Lightness, 0 to 100 | What it does |
|---|---|---|---|
| `night` | `#0c0a1e` | 3.5 | Walls that look left. Deep water. Masts. Windows on blue walls |
| `shade` | `#363a82` | 27.9 | Walls that look right. Cast shadows on the ground. Bare rock. Sunken ice |
| `glacier` | `#5f98a8` | 59.6 | The sky. Roofs in shadow. Joints between roofs. Ice on the water |
| `snow` | `#eff9f7` | 97.2 | All tops in light. Windows on black walls. The rim of an owner's roof |

### Four tones for the five races

| Name | Hex | Lightness, 0 to 100 | On the night side |
|---|---|---|---|
| `dusk` | `#211f50` | 14.9 | `night` |
| `steel` | `#4a6896` | 43.6 | `dusk` |
| `pale` | `#8fbac4` | 72.9 | `shade` |
| `frost` | `#c3dcdf` | 86.1 | `shade` |

Only on buildings and units of the five races, `source/races`, and `frost` on clear ice too: so a filled hexagon of `glacier` on land is always a panel. While something is chosen the tiles it cannot reach go one step darker, there `steel` and `dusk` stand for `snow` and `shade`. The planets of those races use all eight, in colours of their own: `source/home-planets/README.md`. Interface, all other ground, spires and all of basalt, its units too, keep theirs.

### The four owners

| Name | Hex | Contrast on `night` | on `shade` | on `glacier` | on `snow` |
|---|---|---|---|---|---|
| `red` | `#ff3b3b` | 5.5 | 2.9 | 1.1 | 3.3 |
| `yellow` | `#ffc22e` | 12.1 | 6.2 | 2.0 | 1.5 |
| `green` | `#35cf6e` | 9.6 | 4.9 | 1.6 | 1.9 |
| `blue` | `#1f7dff` | 5.0 | 2.6 | 1.2 | 3.6 |

![The capital for each of the four owners: only the light changes](look/owners.png)

### Rules

- **Twelve colours, nothing between them.** Basalt has eight: no fifth tone there. No gradient, dither, blend, transparency or soft edge. A tone in between makes the hard faces soft. One blended pixel shows another hand.
- **An owner's colour means owner, and it is light.** A lit joint, a wire, the tip of a mast, a roof in a white rim. Never a wall, a floor, a crop, an ornament. Else the map lies about who owns what.
- **Put light on `night` or `shade`, or inside white. Never on `glacier`.** Red and blue are as light as `glacier`: there the light goes out.
- **All owners share one dark tone, `shade`.** No dark red, no dark green.
- **`glacier` is the sky.** So a pale shape before the sky looks like a hole. Keep it to joints and shadowed roofs.
- **What belongs to nobody has no light.** The joint is closed, `night` like any groove. An owner's roof is plain snow. Never `glacier`: a pale joint in a wall is a cut one can look through.
- **Keep the hex values.** Tried and refused for `shade`: grey-blue `#2b4170`, the look of the refused building, and purple `#4a3f92`.

![Six trials of the capital](look/tones-refused.png)

Trials. Above: roofs painted whole, refused; roofs with a rim; almost the final tones. Below, refused: too grey, purple, grey-blue.

### Materials

A material is four flat tones. Whoever draws by hand takes the tones from here.

![Each material as one column, in light and in shadow](look/recipes.png)

| Material | Left wall | Right wall | Top in shadow | Top in light | Use |
|---|---|---|---|---|---|
| `rock` | night | shade | glacier | snow | All that is built |
| wild rock | night | shade | shade | shade, only the tip snow | Needles, big rocks |
| `berg`, thick ice | shade | glacier | glacier | snow | Icebergs. No black side: that is how ice differs from rock |
| `cap`, owner's roof | night | shade | owner, white rim | owner, white rim | On buildings |
| `ice`, the snow plain | | | shade | snow | Open ground |
| `bare` | | | shade | shade | Ground without snow |
| `clear` | | | shade | glacier | Plates of ice on land |
| `deep` | | | night | night | Water |
| `sunk` | | | night | shade | Ice under water |
| `thin` | | | shade | glacier | Ice on the water, at the shore |

### Share of a tile

Per cent of the tile without the sky and without the pipes of its sides, drawn alone:

| | `night` | `shade` | `glacier` | `snow` | owner |
|---|---|---|---|---|---|
| Capital | 23 | 29 | 7 | 33 | 7 |
| Town | 14 to 17 | 13 to 16 | 3 | 61 to 67 | 3 |
| Field | 4 to 5 | 25 | 15 to 19 | 48 to 53 | 3 |
| Forest | 29 | 46 to 47 | 0 to 1 | 23 to 24 | 0 |
| Land | 0 | 0 to 2 | 15 to 31 | 69 to 82 | 0 |
| Sea | 63 to 66 | 18 to 32 | 4 to 6 | 0 to 10 | 0 |

The mix tells the kinds apart from far away. Sea is black, a wood blue, land white with pale blue. A field is white with rows of blue and pale blue, a town white with black and blue. The capital has all four, and the most light. A single rock has the mix of a town: there only the outline helps.

## 5. Measures

### Pixels

- **One tile alone is a picture of 80 × 80 px.** The coarse pixel is part of the style. A finer one makes the thin lights and tiny windows vanish.
- **Enlarge by whole numbers only** (× 6, × 12), without smoothing.
- One px of this picture is .375 units sideways, .459 units up, .650 units on the ground towards the viewer.
- No perspective. The camera is turned 30° and looks down 35.264°. A corner of the tile points at the viewer. Two sides of everything show, left and right, equally wide.
- **Think in px.** A size between two px gives ragged edges.

### The tile

![A bare tile with the numbers of its walls](look/borders.png)

Pink: the number of each wall and the middle of its border. Black: the corners.

| | px | Units |
|---|---|---|
| Top of the tile | 52 × 35 | 9.77 from the middle to a border, 11.28 to a corner |
| From tile to tile | 52.1 | 19.54 |
| Side of a tile, drawn alone | 9 | 4.0 |
| Side at a shore | 6.5 | 3.0 |
| Strip that stays free around all that stands | 1 | Nothing new stands further out than 9.2. The kit allows 9.44, which leaves .6 px on a slanted border: there the strip breaks into dots |

The comments of the kit call the same walls by other names. This guide uses those of the picture:

| Wall | In the picture | In the comments of the kit | On which turns it is black | blue |
|---|---|---|---|---|
| 0 | front left | front | 0 | 1 |
| 1 | front right | front-right | 5 | 0 |
| 2 | right | back-right | 4 | 5 |
| 3 | back right | back | 3 | 4 |
| 4 | back left | back-left | 2 | 3 |
| 5 | left | front-left | 1 | 2 |

A tile turns by sixths, 0 to 5. On every turn two walls are in sight, the left one black, the right one blue.

### Honeycombs

| Name | Cell, px | Rows apart, px | Units across | Use |
|---|---|---|---|---|
| `COMB` | 5 wide | 3 | 1.88, over the other two pairs of walls 2.16 | Columns, paving |
| `FLOOR` | 8 × 5.3 | 4 | 3.0 | Floor of a wood |
| `PAN` in `field.py` | 10.4 × 6.9 | 5.2 | 3.91 | Pans of a field, five to a tile |
| `PLATES` | 12 × 8 | 6 | 4.5 | Ice on land and sea |

What is built uses `COMB` of its own tile. What runs over a border uses a honeycomb fixed to the world, or the border shows.

![Every place for a column, by X and Y, and the free place in the middle](look/places.png)

Every place where a whole column fits, with its X; its Y stands at the left. In the rows 0, ±6 and ±12 X is a multiple of 5: up to ±20, ±20 and ±5. In the rows ±3 and ±9 it lies between: ±2.5, ±7.5 …, up to ±17.5 and ±12.5. Pink: [the place of a unit](#the-place-of-a-unit) stays free. Pale: flat things only, a column there hides the unit.

### Heights

A top that stands *n* px high in the picture is (*n* + .58) × .459 units high.

| | px | Units |
|---|---|---|
| Capital, tip of the mast | 45 | 20.8 |
| Capital, summit | 36 | 16.8 |
| Town, tip of the mast | 21 to 22 | 9.9 to 10.2 |
| Capital, calm block | 20 | 9.5 |
| Forest, tallest needle | 19 | 8.8 |
| Forest, other needles | 7 to 15 | 3.3 to 7.0 |
| Town, main house | 13 to 14 | 6.2 to 6.7 |
| Town, second house | 7 to 9 | 3.5 to 4.4 |
| Town, lowest house | 5 | 2.6 |
| Field, second step | 4 | 1.8 |
| Iceberg | 2 | .95 |
| Land | 0 | 0 |
| Sea | −6.5 | −3.0 |

**The capital is the only tower among the houses.** A guard tower stands alone on its tile, see [Tower](#tower). A town's roof reaches 39 % of its summit, the tallest needle 53 %.

### By hand, in a pixel editor

80 × 80 px, background `#5f98a8`. The middle of the tile lies at column 40, row 49.6. One column, 12 px high, alone on snow, px for px (`#` snow, `~` night, `b` shade):

```
  bb
 b##b        the blue edge is there only because the ground behind is white
b#####b
b#####b
 ~###~
 ~~bb~       and so on down to the ground: black side, blue side, black end
```

## 6. Shapes

![Eight elements of the style](look/elements.png)

1 one column. 2 a block, its front along one row. 3 wrong: a front on the slant is one slab. 4 the light: mast, roof, upright, wire. 5 an owner's roof before a dark wall, and windows. 6 wild rock. 7 the pans of a field and its light. 8 clear ice.

![Above a house, a hole and a rock that went wrong, below them the same three, right](look/shapes.png)

Above wrong, below right. 1 a long low house is a ferry, 4 has an upright block and a low column before it. 2 a hole filled by its walls is a drum, 5 shows its floor. 3 one needle drawn larger is a sharpened pencil, 6 is a bundle of pipes. All six are trials, none is in the set.

### What is built

For all that people build, not only for a town.

- **The column is the only brick.** 5 px wide: 2 to 3 px of black wall, 2 to 3 px of blue wall, a white top of 5 × 4 px. A thinner thing cannot show all three.
- **Six wall directions, flat tops.** All walls run parallel to the borders of the tile. One curve, pitched roof or free angle, and the rock is no longer basalt.
- **Edges are upright, or a stair of 3 px across and 1 px down.** Every other angle comes out ragged.
- **Build in blocks** of 4 to 9 columns of one height, two rows deep or more, with three heights to a block at most. One row alone is a white band. Many single heights are white noise from far away.
- **The highest block is upright:** three columns wide, 17 or 18 px, at a height of 11 to 14 px. A front of 28 × 11 px with one step and a mast at its end is a ferry, also without a stair.
- **The main front is sheer and lies along one row,** all its columns at one Y. Then each shows its black and its blue side. Columns that step 2.5 px aside and 3 px down hide a side of each other: one black or one blue slab. The front ends at the snow; one that runs on into a hollow is a leg. Heights fall towards the viewer from block to block, not from row to row.
- **Outline.** The main block stands in the back rows, Y = −12 to −6. Its roof clears the back corner of the tile by 8 to 10 px in a town, by 4 to 6 in any other building. The clearance is height − Y − 15, with the Y of the back row: 11 px high in row −9 gives 5, in row −12 it gives 8 and takes the rank of a town. In the middle of the tile a low house has no outline: white roof, white ground and pale sky run together.
- **Two neighbouring columns have one height or differ by 4 px or more,** up or down. A step of 1 to 3 px crumbles the edge of a calm roof. A front row that is 4 px higher hides the roof behind it.
- **Every roof shows its columns,** on every turn. No white piece of it has more than 26 px. Without joints it is icing on a cake.
- **Something dark stands behind a low white roof,** one of 9 px or less: a higher wall, a shadow, black water. Before bare snow it keeps only a thin blue edge and turns into a bubble. Before a neighbour's snow the thin edge has to do.
- **A black line of 1 px closes the right end of a house.** Else its blue wall melts into a blue shadow. The capital has none: only sky and snow lie behind its right ends.
- **3 px of snow or more lie between two houses.** A mere scrap of snow looks like a broken roof.
- **Pipes.** A wall is upright stripes of black and blue, most of them 1 to 3 px wide. No blue area is wider than 6 px without a black groove or a row of windows; on a turned tile 9 px. A wide flat wall loses the organ.
- **Breath.** By chance a column is a little wider or narrower than the next: pipes are 3.5 to 6.5 px wide. Without it a wall is a fence. No breath for ground, for what crosses a border, and for columns that carry a light, a wire or a window.
- **On the capital only, once each:** bridge, crack, paving and fallen pillar, which leans at 69° against the cliff. A pillar that lies on snow is a boat, a bench or a plank.

### What is dug

Nothing dug is in the set. These rules come from trials on all six turns.

- **A hollow shows its floor.** Its two far walls are pipes, blue on the left, black on the right: the mirror of a house. Before them lies the floor in one flat tone, twice as high in the picture as the wall or more. Walls that fill the hollow make a drum that lies on the snow, from far away a cannon ball.
- **It is a regular hexagon,** 3 wide to 2 high like the tile itself: 15 × 10 px with walls of 3 px, 20 × 13 with walls of 4. A flatter one is a barrel on turns 1 and 4.
- **Dry ground is `shade`.** `night` at ground level is deep water.
- **Its near edge is the snow itself:** one clean line, no rim, no pipes.
- **Keep it out of every shadow,** also that of a capital on the next tile, which falls on the upper right of this one. There its blue wall is gone and black bars stay: a grate.
- No light leads into it ([the net](#the-net), rule 5).

### What is wild

- **A needle** is 5 to 6 px wide and 7 to 19 px high. Black left, blue right. The game draws it thicker, 1.35 times on the whole planet and 1.65 times close up (`THICK` in `crates/planet/src/solid.rs`).
- **Needles grow in bundles,** like crystals from one root, with bare ground between the bundles. One needle is clearly the tallest, and it stands off the middle.
- **A big rock is a bundle, never a big needle.** What is wider than 7 px is made of pipes 5 to 7 px wide, wall to wall: each black left and blue right, each with its own point at its own height. The tallest stands off the middle, the others close round it. So the outline falls in upright steps: 1 to 3 px across, then 2 px down or more.
  - A small thing drawn larger makes the tile a close-up and the capital beside it a toy.
  - A slope of 1 px across for 1 px down over more than 3 px is a pitched roof or a sharpened pencil.
  - One hair line in a wide face is the seam of a crate.
- **White is rare on wild rock,** also on a thick point: only the sunny side of its last 4 to 6 px. In a wood most needles have it. On a single rock one point has it, two at most, or it is a wood. Never three white spots in a triangle, on any turn: that is a face.
- **A point before white ground stays blue:** there white is a bite out of the outline. So a rock must be known without its white.
- No light, no window, no owner's colour.

### The sides of a tile

- Pipes 1.3, 1.7 or 2.1 units wide (3 to 5 px), parted by grooves of .9 or 1.3 units. Mostly four pipes to a side. Left side black with blue grooves, right side blue with black grooves.
- The lower edge is ragged: a pipe ends up to 2 px below or 1 px above the depth of the tile. An even edge looks like a slice of cake.

## 7. Light and shadow

- **The sun stands with the viewer, not with the world.** It shines from the right front: 42° to the right of the viewer, 50° high. Tiles turn under it. So black is always left, blue always right.
- **Shadows fall to the upper left:** .69 px left and .44 px up for each px of height. The capital, 36 px high, darkens a third of the tile to its left. Judge new tiles there too.
- **Leave room for the shadow.** A high thing at the left back edge throws it off the tile and looks cut out and set down. The capital shows 83 px of shadow on its own snow, the towns 115 and 59. With 15 px a test tile looked glued on.
- **There is no sky on the map.** Behind a tile lies the next one, so most tops stand before snow. A white roof needs its blue edge there, a white point stays blue, and an outline that lives on the pale sky is gone. Judge every tile with snow behind it. The picture of a tile alone flatters it.
- **One flat tone for each face:**

| Face | Tone |
|---|---|
| Wall that looks left, or straight at the viewer | `night`, in light and in shadow |
| Wall that looks right | `shade`, in light and in shadow |
| Roof | `snow`, or `glacier` if half of it or more lies in shadow. Never both: an edge of shadow across a roof looks like dirt |
| Open ground | `snow`. A cast shadow keeps its shape, in `shade`, with a hard edge |
| Slanted side of a needle | Wholly light or wholly dark |
| Shadowed roof before the sky | `shade`, the whole roof. In `glacier` it would be a hole |

- **No other light.** No soft corners, no glow, no reflection, no shine on ice or water. One exception: beside the great fault of the capital 1 px of black wall turns blue, 2 px below a height of 9 px.
- **Shadows have no crumbs.** A px of ground whose neighbours are all of the other kind changes sides. The shadow of a mast is thinner than a px and leaves crumbs on snow: take them out.

## 8. Lines and detail

### Every line is 1 px wide

| Line | Colour | Where |
|---|---|---|
| Joint between two roofs of one height | `glacier`, in shadow `shade` | Every roof |
| Edge of a white roof before white | `shade`. `glacier` if the roof stands only 1 or 2 px above the ground, or 1 to 3 px above another roof | Everywhere. Without it white melts into white |
| Outer right corner of a house | `night` | All that is built, but not the capital |
| Paving | `glacier` | One cell deep, before the straight front of the capital only. Around small blocks it turns into bubbles |
| Joint between plates of ice | `snow` on land, `night` on water | Land, sea |
| Mast | `night`, tip in the owner's colour | Capital 3 (10, 5 and 4 px long, one tip), town 1 (8 px) |
| Bridge | `snow` over `night` | Capital |
| Light | owner | Capital, town, field |

There is no outline around things. The lines above are joints and edges.

### Windows

For what people build.

- **1 × 1 px.** Two pairs only: white on black walls, black on blue walls. Blue on black is dirt from further away. Tiny windows make the building huge. At 2 px it is a toy house.
- One upright row to a column, on every second px. 3 to 5 windows in a row, 2 only on a house of 9 px or less. Spread windows are noise.
- **The pipe that carries a new row is 3 px wide or more.** On 2 px a window touches the groove and looks like a notch. Each wall is seen on two turns, once black, once blue: look at both.
- Capital: 27 on 7 of its 41 columns. Town: 2 to 7 in sight from any side.
- Put rows on several of the six wall directions. The tile turns, and a side without windows looks dead.
- Where nobody lives there is no window, lit or dark.
- Never two white windows right above an owner's roof: that is a face.

### Calm

- Detail sits in two or three small clusters. The rest is plain. How calm each kind is: [section 15](#numbers).
- **A single px is a window or a mistake.** All other lone px together stay below .4 % of a tile.
- Leave more than half of a tile with houses empty. A town: 58 to 63 % is plain snow in the picture, 78 % from above.

## 9. The owner's light, and the net of wires

For what people build. What grows wild has no light.

### The light

- **It comes out of the rock.** A joint between two columns opens by .4 units and fills with light: an upright line on the front, a line over the roof behind it. Never a lamp, never a painted stripe.
- **1 px wide everywhere,** at corners too. Two px look like paint.
- **One sweep.** Read downwards: tip of the mast, its foot, a knee over the roof, one straight upright, the wire. In the main view it goes down or to the right, never back to the left. Only a branch of the wire may go left. The upright is one piece, as high as the front: plan the sheer front first.
- **One mast,** 8 px long, its last 1 or 2 px lit. It stands on the back row of the main roof, 3 to 5 px beside the upright. Behind it lies the sky or the ground, never its own roof.
- **The upright stands near X = −2.5.** A wire costs 1 px of light for each px across and each px down. To the front right border that is 33 px from a foot at X = −2.5 and 43 px from X = −12.5: a third more light, and the house is too red.

![Six lights side by side](look/lights.png)

1, 2 and 6 are right: both towns, and one that is joined to two borders. 3 is a flash of lightning: it climbs a stair in three short uprights. 4 is a candle: mast and upright in one line, before the roof. Its wire hugs the wall like a red hem. 5 is a walking man: two arms from one foot.

- **The great fault belongs to the capital.** It is wider than 1 px and has a white heart. It marks the seat of a realm. With a second one it marks nothing.

| Height above the ground | Width | White heart |
|---|---|---|
| 0 to 9 px | 4 px | 2 px |
| 9 to 17 px | 3 px | 1 px |
| above 17 px | 2 px | none |
| over the summit and through the ice | 1 px | none |

- **The owner's roof** is 4 × 2 px of colour in a white roof of 6 × 4 px. The rim stays white in shadow. A roof painted whole looks like a bucket of paint. If a small block has no room for it, a low house of its own carries it.
- It keeps more than one column away from any light and from the mast. Else both melt into one blot when the tile turns.
- Never on the middle axis of a house: that is a face.
- **On every turn it shows as a box or not at all.** For that it takes one of these columns, on the others it becomes a T: X = 0, ±10, ±20 in the rows 0 and ±6; X = 0 in the rows ±12; X = −17.5, −7.5, 2.5, 12.5 in the rows ±3 and ±9. And all columns around it have its height or less. Beside a higher one it is a slit on two turns.
- **How much:** capital 7 % of the tile, town and field 3 %. Forest, land and sea none. More is a toy. Less, and nobody sees who owns it.
- **From every side.** Each owned tile shows at least 1.7 % of its owner's colour on each of the six turns. For that a house may have a second lit joint on its far side, as both towns do, if no turn shows both.
- **One piece** from the ground to the mast. On a turned tile only a house in front of it may cut it.

### The net

![Refused: loose ends of the wires, in pink frames](look/wires-refused.png)

Refused. Above: the first planet. Below: a map of the kit from the same night.

![Right: capital, town, field and house joined by one line](look/net.png)

Right. One piece of light joins the capital, a town, a field and a single house. Drawn with `wire` from [section 17](#17-the-tool).

1. **One net for each realm.** A realm is a group of own tiles that touch, with one capital. The test: count the pieces of light on the ground. There must be 1.
2. **It joins the capital with every town, every field and every other house,** on the shortest way.
3. **It crosses a border only at its middle** ([the six points](#the-tile)). Only a fixed point lets any two tiles meet, whatever their turn. The front corner (0, 17) belongs to three tiles, so nobody can take the light over there. On a tile drawn alone the wire goes to the front right border.
4. **It has one drawing for each border,** see the table. No free diagonal, no battlement of 1 px steps. The test: count the places that hold only by a corner. A whole house has 3 at most. Only the light of a field runs 2 or 3 px across for 1 px down, from pan to pan.
5. **Light on the ground leads from a lit joint to a border, to a field or to another wire. Nowhere else.** No arm into a hole, to a pier or a machine, no end in the snow, no dashes. All these are loose ends: an older version let the light "sink into the ice" on purpose. The test: count them. There must be 0. Where no light is near, the wire ends at the closest wall and climbs it.
6. **One wire leaves the foot of a light,** and it touches the house nowhere else. Its first level piece may lie right under the wall, 3 px at most, on one side of the upright only. Everywhere else 1 px of snow or more lies between wire and wall: light along an edge means a field.
7. **A second border gets a branch, not a second arm.** The first wire runs on to its border, and the branch leaves it sideways, like a river: 6 px or more below the foot, or on the level row to the left or right border. Two arms that part at one point are a walking man, also below a straight trunk; the lit tip of the mast is his head. On a turned tile they are a cross or two rails. Light also forks in the light of a field and in the middle of an empty tile.
8. 1 px wide, near and far. It is drawn last, over everything on the ground.
9. Over snow and dark rock, not across pale ice, where the light goes out. Empty land with a wire on it gets no ice.
10. Never through a wood, the sea or the land of another owner.

| To | Drawing |
|---|---|
| A slanted border, as the picture shows it | A stair, 3 px down and 2 or 3 px across in each step. Its px share sides |
| The left or the right border | One level row, Y = 0, without a step. If the foot of the light lies higher or lower: first straight down or up |
| What does not come out even | One straight piece near the foot. If it is longer than 3 px, 2 px of snow or more lie between it and the wall |

**State on 2026-12-26.** The planet lays this net (`net.js`), with straight lines in the six directions of a tile. The tiles of the kit do not yet: in `town.py` the light ends in the yard, in `capital.py` it fades on a map, fields join only to the left and the right. This guide shows the towns with their wire drawn on. **Only the maps in sections 10 and 11 still show the loose ends. Do not copy them.**

![The same realm on the planet](look/planet-close.png)

The planet: one green net joins the capital, its towns and its fields.

## 10. The tiles

![All tiles of the set, drawn alone](look/set.png)

The wires of the towns are drawn on to the border. In the kit they still end in the yard.

![A map of the kit: two realms, 24 tiles](look/map.png)

The red realm lies on the left, the blue one on the right. The loose ends of the wires are an old mistake. Do not copy them.

### Capital

![The capital from above, from behind and at the far size](look/capital-views.png)

From above, from behind, at the far size.

- **Idea:** a city grown as columns. A sheer cliff, split by one line of light from the bedrock to the summit.
- **It is finished.** Approved to the px. A second capital is a new decision.
- 41 columns in 17 heights on 45 % of the tile. Left at the back the cliff: 20 columns, 21 to 36 px high. Right of it the calm block: 9 columns, all 20 px high. In front and at the rim 12 low ones of 3 to 17 px, one of them the lone stack at the right end.
- Light: the great fault, 3 short lit joints in front, 1 at the back, 3 owner's roofs at 30, 17 and 9 px.
- **Hard corners in the skyline.** Heights by chance slid into an even staircase, then into an egg. They are set by hand.
- **Apart from the rest:** the only tower, the only broken crown, the only wide light, the busiest tile.

![The capital, its parts numbered](look/parts.png)

The pink lines are notes, not part of the style.

| No. | Part | No. | Part |
|---|---|---|---|
| 1 | Mast: black, 1 px wide, its tip lit by the owner | 10 | Side of the tile: basalt pipes of uneven width |
| 2 | The light crosses the summit, 1 px wide | 11 | Windows: 1 px, black on a blue wall |
| 3 | Wall that looks left: black | 12 | Owner's roof: 4 × 2 px of colour in a white rim |
| 4 | A short lit joint | 13 | The calm block: 9 columns of one height |
| 5 | The one crack | 14 | The one bridge: white px over black px |
| 6 | Cast shadow on snow: blue, hard edge | 15 | Windows: white on a black wall |
| 7 | The one fallen pillar | 16 | Paving at the foot of the city |
| 8 | The great fault: light with a white heart | 17 | Wire: the light in the snow |
| 9 | Empty snow | 18 | The light runs down into the bedrock |

### Town

![Two towns](look/towns.png)

Each from the front, turned by two sixths, from above.

- **Idea:** low houses of basalt around a white yard, and one line of light: the capital's fault in small.
- 18 columns in two or three houses. Main house: 6 to 8 columns, 13 or 14 px high. Second house: 6 columns, 7 or 9 px. Then a low house or a terrace, 5 to 9 px.
- Low columns: two of 9 and 5 px at the left corner of the first main house, one of 5 px before the right end of the second. They tie the town to the capital.
- The mast stands on the main house, the owner's roof on the second. Two rows of windows in sight.
- **Apart from the capital:** 39 % of its height, calm roofs, more than half of the tile empty. **Apart from the field:** black walls with height, and a skyline.

### Field

![Two fields](look/fields.png)

Each from the front, from behind, from above.

- **Idea:** panels of melt water in the snow. Hexagonal pans lie in rows on both sides of the owner's heater line.
- **Hexagons, near and far:** the panels of the first planet. A folded wall with beds before it, and lines for the far size, were tried and turned down.
- **The pans:** five to the width of a tile, 10 px each. All are the same hexagon in a rim of snow: 5, 9, 9, 9, 5 px wide in its five rows of px.
- **The rows,** from the front to the back. Then they begin again on the next tile:

| Row | In it | In the light | In a shadow | Height, px |
|---|---|---|---|---|
| 1 | pale growth | `glacier` | `shade` | 0 |
| 2 | melt water | `shade` | `night` | 0 |
| 3 | melt water | `shade` | `night` | 2 |
| 4 | pale growth | `glacier` | `shade` | 4 |
| 5 | nothing | `snow` | `shade` | 0 |

- **The light** runs along the front edge of row 3, 1 px wide, from pan to pan. Below it the step is black and blue.
- **Fields join.** Rows, steps and light cross the left and the right border, the light in the middle. All fields share one honeycomb, and none turns with its tile. So several fields are one farmland.
- **A wire runs between the pans, never over one.** From the side it comes on the middle row of the tile. From behind it goes down beside the last pan, from the front between two pans.
- A field ends in whole pans. No pan has its middle within 2.4 units of anything that is no field.
- Second variant: one pan is missing at the back and one at the front.
- **Far away** it has the same pans, 5 px wide and 4 px high, with 1 px of snow between two. No steps, and the light is one straight row. Never one band for a row.
- On the planet six rows go with one light: a second pale row lies on the first step. From far away its pans are twice as large, because a tile is smaller there.
- No window, roof, mast, basin or slab. One window makes it a building.
- **Apart from the rest:** the only regular rows on the map, flat, one coloured line.

### Forest

![Two forests](look/forests.png)

Each from the front, turned by two sixths, from above.

- **Idea:** what nobody tends. A dark crowd of bare needles.
- 20 needles from 9 roots, or 26 from 12: bundles of 2 to 4, and a few single ones. In a bundle the tallest stands in the middle, the lower ones close around it. One giant of 19 px, off the middle of the tile.
- They stand on a lattice of 3 px sideways and 1 px down. It looks the same from all six sides, so a needle hides half of the one behind it, or all of it, never a thin slice. Two bundles in one column make a pole: look at all six turns.
- One or two tall needles lean, by 2 px. A low one that leans is a hook.
- **White only on the tips.** Else the wood is scribble. A tip before white ground stays blue, or the needle loses its outline.
- **The floor is bare blue rock.** It runs on into the next forest, so that several tiles are one wood, and leaves a rim of snow towards everything else. Above a cliff at least a line of 1 px stays white, or the dark floor melts into the dark wall.
- Second variant: the wood falls away from the giant on the left to low needles on the right, and one bay stays bare.
- **Near a capital the wood is low.** A needle has .4 of its height at the border of the capital, and .05 more for each unit of distance. Within 3.5 units none stands. The outline of the city comes first.
- No light, no pale pool, no stones, no fallen trunk.
- **Apart from the rest:** the darkest land tile, upright and ragged where a town is flat.

### Land

![Land beside the capital](look/land.png)

In the middle a field of blown ice over two tiles, on the left the shore, on the right the shadow of the capital. The picture is older: ice is `frost` now, and there is no crevasse.

- **Idea:** empty snow. It is the stage for everything else.
- Flat, at height 0, up to the border. Neither line nor gap marks a border.
- **Ice:** the wind blows plates of ice free. They belong to the world, not to the tile: a field of ice runs on over the borders. About 16 % of open land is ice. One land tile in three is pure snow.
- Never one or two plates alone: they look like a stamp. A plate shows only if a neighbour is ice too, and at least 5 of the 19 cells within two steps.
- No ice within 2.6 units of a building, a field, a wood, the shore or the end of the map. Buildings stand on clean snow, and pale ice never opens a hole at the edge.
- **Ice is `frost`,** its joints `snow`. No line runs on beside it and none lies elsewhere on the floor: a player took dark plates for panels.
- No raised slabs, no outline around single plates, no Y of three joints, no branch.
- **Apart from the rest:** the lightest and calmest tile, without any black.

### Sea

![Sea with an iceberg](look/sea.png)

- **Idea:** black, still water under the same plates of ice as the land.
- It lies 3 units below the land. So every shore shows 6.5 px of basalt pipes.
- **Ice hangs on the shore.** Near the land it is pale, further out it sinks and shows blue. Per cent of the water:

| Distance from land | Pale plates | Sunken, blue | Black water |
|---|---|---|---|
| 0 to 2 units | 85 | 15 | 0 |
| 2 to 4 | 47 | 34 | 19 |
| 4 to 6 | 9 | 38 | 53 |
| further | 0 | 28 | 72 |

- **Black wall and black water never touch,** or nobody sees where the wall ends. A wall that stands in water has pale ice at its foot, or a line of `glacier`, 1 px. In a harbour the ice comes in as on any shore. Only the way to its pier stays open.
- Joints between plates are black. No waves, no foam, no shine.
- **Second variant:** one iceberg, a flat uneven table of 16 × 10 px, 2 px high, with blue and pale sides and no black. One small piece lies 6.6 units away on a diagonal.
- Where the map ends, the water ends in a pale line of 1 px. No plate has its middle within 1.2 units of it. Else black water and black pipes are one blot.
- **Apart from the rest:** the darkest tile, and the only one below the ground.

### Tower

It guards its tile and those beside it. Not a building but one column that was raised, with the light of its side around it.

| | Tower | High tower |
|---|---|---|
| Rings of light | 1, 2.4 units high | 2, the upper one at 13.8 |
| Height | 12.6 units | 17.2 |
| Shaft | 2.5 units to each side, between two collars of 3.3 below and 3 above each ring | the same |

- **A tower stops rank 1 and 2, a high one all three while there is energy.** So a player counts rings, not height.
- It stands a little behind the middle: the place before it stays free for a unit, 11 px to the side, as beside a drill.
- Five low columns around the foot, 1.3 to 3.4 units. From far away they go and the shaft gets wider.
- The roof tells it from above, near and far, from the rim inwards: light, snow and, on a high tower, light again in the middle.
- A ring is 2 px or more on every size. A tower of nobody has rings and roof of `shade`: `glacier` looks like a fifth side.
- Rings only on towers: the light of a base, a drill and a unit is a line.

### A tile at the shore

For a harbour. None is approved yet, one was tried ([section 16](#16-what-breaks-the-style)).

- **A tile keeps its whole hexagon:** the border is what players count. One exception: beside a sea tile it may give up a quarter, not more. The middle of a border to land stays land, for a wire.
- The banks are pipes, like any shore. A bank that runs towards the viewer shows only an edge: keep it short and off the middle axis of the tile.
- The sides end at one depth all round: 5.6 units below the snow, drawn alone.
- The light climbs on the land side.

## 11. Far away and on the planet

### Two drawings

**Everything is drawn twice, for near and for far.** The far picture is not the near one made smaller. Small shapes made smaller turn into noise.

| | Near | Far |
|---|---|---|
| Scale | From 2 px per unit. On the planet from 1.8 going in, down to 1.62 going out, so that it does not flicker | Below |
| Width of a tile | 52 px | 29 px in the kit, 16 to 23 px on the whole planet |
| Smallest shape | A column, 5 px | 2 units wide. What is thinner becomes a line of 1 px, or goes |
| Stays | Everything | Blocks, cliffs, cast shadows, masts, the pans of a field as hexagons, owner's roofs (colour fills the whole roof), light, still 1 px |
| Edge of a white roof on snow | `shade` | `shade` too. In `glacier` the roof is a bubble |
| Goes | | Windows, white rims, most joints, steps below 1.3 units. On the whole planet also masts, bridge, paving, icebergs |

The change comes at once, without a fade.

![The map at the far size](look/map-far.png)

**Test at the far size:** all six kinds apart in half a second. Per cent of the tile, 29 px wide:

| | `night` | `shade` | `glacier` | `snow` | owner |
|---|---|---|---|---|---|
| Capital | 15 | 27 | 3 | 43 | 12 |
| Town | 12 to 15 | 9 to 15 | 3 to 4 | 62 to 70 | 5 to 6 |
| Field | 0 | 20 | 14 to 20 | 56 to 62 | 4 |
| Forest | 22 to 25 | 51 to 53 | 0 | 24 to 25 | 0 |
| Land | 0 | 0 to 4 | 16 to 33 | 67 to 80 | 0 |
| Sea | 52 to 61 | 24 to 43 | 5 | 0 to 10 | 0 |

### The grid

![The whole planet: the grid of tiles and one net of light in each realm](look/planet.png)

- From far away a line of 1 px marks every border between two tiles on open ground.
- **Its tone is one step beside the ground:** `glacier` on snow, `shade` on black water, `night` between two frozen tiles. A louder line turns the planet into a net and hides the coasts.
- **No line where the ground itself changes or runs on:** on a coast, around a wood, between ice and open water, inside a field or a wood, on buildings, on the night side, and at the rim where the ground is seen flatter than 8°.
- **It fades by leaving out px, never by a paler tone.** It is whole up to 1.3 px per unit. Coming nearer, every other px goes, then every other one of the rest, from the middle of a border to its corners. When the near drawing begins, at 1.8, the last quarter goes too.
- The dots are counted from the middle of the border. Else they crawl while the planet turns.
- **Nothing competes with it.** From far away the ice of the sea is one plate for each frozen tile. With smaller plates two honeycombs crossed, and the sea was noise.
- Near, nothing marks a border. The far grid is the only exception.

Solid on land and on water. Only the planet draws it (`paint.js`), the kit does not.

### The planet

`planet-js` is the first planet as a web page. Open `index.html` over a web server.

| Part | Rule |
|---|---|
| Size of a px | Shorter side of the window / 300, at least 1.5 and at most 6 CSS px, rounded to whole screen pixels |
| Sky | Flat `glacier`. No stars, clouds, haze, sun |
| Air | One white line of 1 px, 5 px above the land towards the sun, 3 px at its ends. It is open: it spans 230° and never closes over the night side |
| Night side | Only from far away: one flat `shade`, hard edge, a sickle of 7 to 8 px at the lower left. Nothing shines in it. The owners' light was tried there: only bits of it showed |
| Sun | With the viewer, from the upper right. From far away 18° beside the line of sight, close up as in the kit |
| Camera | North is up. From far away it looks straight down. Near: 62° above the ground, lens 25°, 3 px per unit, `docs/play.md`, "View". The kit is drawn at 35.264°: on the planet a tile is wider and what stands on it shorter |
| Horizon | In sight on every size, so that the ball is seen as a ball. No haze: cliffs and masts keep full contrast against the sky |
| Heights | Straight out of the ground, near and far, needles too. Nothing tilts to the viewer: in the middle, seen from above, a tower shows only its roof. Lamps and signs are drawings, and the figures of a unit stay upright on the screen |
| Buildings | Face south, to the viewer. A town just north of a capital gets low houses, or the capital has a second crown |
| Cities on small tiles | Shrink to fit: a capital to .85, a town to .8 at least |
| Motion | 12 pictures a second. A white glow climbs the long lights on walls once in 4.5 s. Here and there a blue plate sinks for a moment. The planet turns once in 150 s. A touch stops it, and after 30 s of rest it turns again. If the system asks for less motion, nothing moves by itself |
| Balance of the whole globe | `night` 30, `shade` 43, `glacier` 3, `snow` 23, owners .7 per cent |

![The night side](look/night-side.png)

The night side, eight times enlarged: one flat blue. Only `dusk` and `steel` stay darker, section 4. The grid ends before it.

Towns, fields and woods of the planet are those of section 10.

## 12. Interface parts

![The states of a button](look/buttons.png)

Plus at rest, under the pointer, pressed, off. On the far right minus has the focus.

- **A control is a square plate of ice** with a black line of 1 px around it. It lies on the px grid of the picture, and all its measures are whole px of the picture.
- **States are swaps of flat tones:**

| State | Plate | Sign | Extra |
|---|---|---|---|
| At rest | `snow` | `night` | |
| Under the pointer | `shade` | `snow` | |
| Pressed | `night` | `snow` | White line inside the black one |
| Off | `glacier` | `shade` | Stays in its place |
| Focus | as before | as before | Two lines outside: `snow`, then `night`. One of them shows on every ground |

- At least 44 CSS px wide. Two buttons share one line.
- The sign is a bar, 1 px thick and 5 px long on a desktop, 2 and 12 px on a phone. Side of the button and thickness of the bar are both odd or both even, or the sign is off the middle.
- No round corners, soft shadows, transparency, gradients, transitions.
- **No owner's colour on a control.** It would mean a player.
- Signs, no words. The names are there for screen readers.
- While it loads: first the sky, then the bare planet, then cities and woods. No spinner, bar or logo.

**Not drawn yet:** type, numbers, icons for wheat and gold, panels, selection, range of a move, the star that shows what can act. The only text so far is one error line in the system font. That is no choice of a typeface.

## 13. Units

**Squads:** three figures without faces, no part of the basalt: they walk on it. Number, places, height, head, lines and what they do are the same for every race, clothes and gear are its own. A unit wears those of its side's race on any land.

- Basalt, long coats, below: `source/squads/README.md`.
- The five others, who they are and their tones: `source/races/squads/README.md`.

- **A figure is a solid that turns with the planet**, but it always stands upright on the screen and is moved by whole px, so it keeps its shape. From far away it is drawn larger.
- **The head is a disc in the side's colour** that always faces the viewer, 12 px wide or more. A line on it is a sixth to an eighth of it, 2 px at least. The two others never cover the head of the first. It says whose unit it is and what it does.
- A head before another one of its colour has an edge of `night`.
- **Rank is the armour, and the lines on the head.** So it is read near by the shape and far away by the head. The armour of basalt:

| Rank | Armour | Lines on the head | Height with the head |
|---|---|---|---|
| 1 | A slim coat | 1 | 9.2 units |
| 2 | A white mantle and a spear | 2 | 9.2, the spear 11.8 |
| 3 | A second white plate and a tall shield | 3 | the same |

- **The light is a line down the coat** of basalt, front and back, and the tips of the spear. The shield of rank 3 has the side's colour. Each other race has its light in one place, the same in all ranks.
- White on the mantle and the shield keeps the figure apart from panels, spires and black walls. No ink around it, no rim of snow.
- **It throws a shadow**, and the shadow holds it on the snow.

| Pose | Shape | Head |
|---|---|---|
| Ready | Stands loose, breathes, looks around. Now and then the first one lifts his spear | The side's colour, its lines `night` |
| Done | All three on their knees, still | `night`, its lines in the side's colour and two pixels shorter than on a bright head |
| On the way | They run, 6 to 8 pictures at 12 a second, and leap over water | as ready |
| Lost | The coat falls empty, the head drops and goes out, all sinks into the snow | `shade`, no lines |

### The place of a unit

Where the feet of the three are, in px of the near tile from the middle. Whatever stands on a tile leaves these places free: 9 px around each, 9.5 px from one to the next, 4.5 px from the border. No wall in front may hide a head. A scarf or a cloak may touch a wall, a body may not.

| Tile | First | Second | Third |
|---|---|---|---|
| Snow | 6 down | 12 left, 1 up | 10 right, 4 up |
| Panels, spires | as on snow, each moved to the nearest free place, 16 px at most. On a low pan he stands | | |
| Tower | 9 right, 10 down | 17 right, 1 up | 12 left, 8 down |
| Base of basalt | 11 right, 11 down | 4 left, 12 down | 16 left, 10 down |
| Drill | Three places before and beside the main house, others for each layout | | |

All numbers, also those of the other five races, stand in units in `crates/planet/src/build/units.rs`: `OPEN`, `TOWER`, `BASES`, `DRILLS`, `RACES`. `crates/planet/tests/units.rs` says who stands in a wall or behind one.

So a new drill has its main house at the back, a low house on one side, and nothing on the other and in front.

## 14. Make a new asset

1. **What is it in the game?** One sentence: who owns it, what it does, what stands beside it, whether a unit enters it. **Is it in the rules?** They are `docs/rules.md`. If it is not there, it is not drawn.
2. **Built or wild?** That decides almost everything: level or pointed, wall to wall or in bundles, light or none.
3. **Say it with the words of people or with the words of rock and ice** ([section 3](#3-the-idea-of-the-world)). If neither works, it belongs to another world.
4. **One idea.** "A sheer block at the shore, one low pier before it. The rest is snow." If the sentence has two ideas, drop one.
5. **Its rank.** Take height, darkness and calm from the [ranks](#rank) and from its column in [section 15](#numbers): "New building", "Ruin" or "Single rock". It must not take the place of a kind that exists.
6. **Three different layouts in plain blocks,** without light and windows: heights on the honeycomb, the main block at the back, one sheer front along one row, [the place of a unit](#the-place-of-a-unit) free. A rock: one bundle, its tallest pipe off the middle.
7. **The first five rounds decide.** Look at the blocks on the map, near and far, and on all six turns. Ask somebody who does not know the task what it is. If the answer is something else, change the idea, not the px. Twenty more rounds did not turn a drum into a hole.
8. **Only then light and detail.** One sweep: foot, upright, knee, mast. Then the wire, from the foot to the middle of a border. Then the owner's roof, low, before a dark wall. Last the windows, in two or three clusters. A thing without an owner gets none of this.
9. **Look where the player looks,** in every round and in this order:
   1. The tile among its neighbours, near and far, at 2 and at 3 screen px for each px (`measure.py player`).
   2. All six turns on one sheet. Below them the light alone and all that is dark, alone (`measure.py six`). The light must look like one crack, the dark like one house or one rock.
   3. Only then alone and enlarged: there every mistake looks like a detail. Also from above, from behind, beside the capital and in the four owners' colours.
10. **Ask in every turn: what else could this be?** An animal, a tool, a letter, a vehicle? Look for a walking man, a face, two lines side by side, a white tip that runs into white ground, an owner's roof that is a slit. More than forty shapes failed here ([section 16](#16-what-breaks-the-style)). What you take out at the far size because it reads as something else reads the same near: take it out in both.
11. **After each picture name its three worst mistakes** and mend them. If the first idea is weak, start again. Polishing does not save it.
12. **Read the light px by px,** printed as letters. A gap or a crumb of 1 px does not show in an enlarged picture.
13. **Measure** with the checklist below. The numbers find mistakes, not beauty.
14. **Show it** beside the capital, on the map and on the planet. If the look is open, show several different versions.

![The second town and a test tile on all six turns, below each the light alone](look/turns.png)

Above the second town: one crack, cut only by its own houses. Below it a test tile, a mine: on turn 0 a walking man, on turn 1 a cross, on turns 2 and 5 two rails, on turns 1 and 3 the owner's roof as a slit.

## 15. Checklist

### Yes or no

Shape

- [ ] All its [signs](#the-signature): seven for a building, four for a ruin, four for a wild thing.
- [ ] Its [rank](#rank).
- [ ] Neighbouring columns have one height or differ by 4 px or more. In a wild rock every height is different.
- [ ] Roofs are two rows deep or more and show their joints, on every turn.
- [ ] The highest block is upright. A low column stands before the dark wall.
- [ ] Edges are upright or run 3 px across for 1 px down. A rock falls in upright steps.
- [ ] Something dark lies behind every low white roof. A black line closes the right end of every house.
- [ ] 3 px of snow or more lie between two houses.
- [ ] A hollow shows its floor and lies in no shadow.
- [ ] Nothing stands further out than 9.2 units, and the ground at the border is flat. Only the steps of a field run on into the next field, only a tile at the sea gives up a piece.
- [ ] The place of a unit is free, if a unit may enter.

Tone and line

- [ ] Eight colours, no other px. A building of the five races: twelve.
- [ ] Walls are black left and blue right, on every turn.
- [ ] Every roof is one tone. Every cast shadow falls to the upper left, on the tile's own snow.
- [ ] Every line is 1 px wide. Only the capital's fault is wider.
- [ ] Windows: 1 px, white on black or black on blue, one upright row to a column.
- [ ] No pale shape before the sky, no white point before snow, no black wall against black water.

Light, on all six turns

- [ ] One mast and one owner's roof. The capital has three of each, a ruin and a wild thing none.
- [ ] One sweep: down or to the right, one upright, the mast 3 to 5 px beside it.
- [ ] One piece from the ground to the mast, cut only by a house in front of it. Never two uprights in sight.
- [ ] One arm leaves the foot, and no two part like legs. The wire ends in the middle of a border. No loose end, nothing along a wall.
- [ ] The owner's roof is 3 px wide or more, or not in sight.
- [ ] The owner has 1.7 % of the tile or more.

The whole

- [ ] At the player's size, near and far, the kind is clear in half a second.
- [ ] It looks like nothing else.
- [ ] `compare` says 0.0.

### Numbers

One tile, drawn alone in the main view, 80 × 80 px. Per cent of the tile without the sky and without its sides. The ranges are the finished tiles, widened by about a fifth. **New building** is for anything new that somebody built. In height, light, detail and largest black area it stays below the town. **Single rock** is for a rock that stands alone in the snow. No tile of these two kinds is in the set: their ranges come from trials.

| | Capital | Town | New building | Ruin | Field | Forest | Single rock | Land | Sea |
|---|---|---|---|---|---|---|---|---|---|
| `night` % | 20 to 28 | 11 to 20 | 8 to 20 | 6 to 20 | 3 to 6 | 23 to 35 | 9 to 20 | 0 | 45 to 85 |
| `shade` % | 26 to 34 | 10 to 20 | 8 to 20 | 8 to 20 | 19 to 30 | 37 to 57 | 10 to 22 | 0 to 5 | 10 to 50 |
| `glacier` % | 4 to 10 | 1 to 5 | 1 to 5 | 1 to 5 | 12 to 23 | 0 to 2 | 0 to 2 | 0 to 35 | 2 to 25 |
| `snow` % | 28 to 38 | 50 to 76 | 50 to 80 | 50 to 84 | 38 to 64 | 18 to 29 | 56 to 80 | 60 to 100 | 0 to 15 |
| Owner % | 5 to 9 | 2.5 to 5 | 2.5 to 4.2 | 0 | 2 to 4 | 0 | 0 | 0 | 0 |
| Lightness of the four tones blended, 0 to 100 | 60 to 72 | 78 to 88 | 78 to 90 | 78 to 92 | 72 to 86 | 46 to 68 | 78 to 92 | 85 to 98 | 14 to 52 |
| Inside plain squares of 5 × 5 px, % | 4 to 12 | 38 to 62 | 38 to 70 | 38 to 78 | 30 to 52 | 17 to 28 | 50 to 84 | 80 to 100 | 55 to 85 |
| Neighbouring px that differ, % | 28 to 36 | 14 to 23 | 11 to 23 | 8 to 20 | 19 to 31 | 18 to 28 | 5 to 14 | 0 to 10 | 8 to 18 |
| Largest white area, %. A wire across it does not count | 13 to 20 | 42 to 70 | 40 to 78 | 40 to 84 | 29 to 53 | 4 to 9 | 45 to 80 | 60 to 100 | 0 to 12 |
| Separate patches of one colour | 100 to 150 | 31 to 50 | 20 to 40 | 16 to 45 | 27 to 45 | 33 to 52 | 8 to 30 | 1 to 8 | 4 to 18 |
| Windows in sight | 18 to 30 | 4 to 10 | 3 to 10 | 0 | 0 | 0 | 0 | 0 | 0 |
| Highest px, above the back corner of the tile | 26 to 32 | 12 to 15 | 8 to 12 | 5 to 10 | 0 to 2 | 6 to 10 | 4 to 14 | 0 to 2 | −8 to −4 |
| Highest white px, above the back corner | 24 to 30 | 7 to 10 | 4 to 6 | 5 to 10 | – | – | – | – | – |
| Largest black area, px | 80 to 125 | 45 to 70 | 25 to 55 | 25 to 70 | – | – | 20 to 100 | – | – |
| Px of joint in white roofs | 80 to 120 | 24 to 40 | 18 to 40 | 12 to 40 | – | – | – | – | – |
| Places where the light holds only by a corner | 0 to 4 | 0 to 3 | 0 to 3 | – | – | – | – | – | – |
| Light wider than 1 px, % of its px | 0 to 20 | 0 | 0 | – | 0 | – | – | – | – |
| Lone px that are no windows, % | 0 to .4 | 0 to .4 | 0 to .4 | 0 to .4 | 0 to .4 | 0 to .4 | 0 to .4 | 0 to .4 | 0 to .4 |

In the folder of this file. It needs Python with numpy:

| Command | Does |
|---|---|
| `python measure.py player <out.png> <picture.png> …` | Puts pictures on one sheet at 3 and at 2 screen px for each px. Give it `near-<kind>.png` and `near-<kind>-small.png` |
| `python measure.py six <map.png> <out.png>` | For a sheet with all six turns ([section 17](#17-the-tool)). Prints for each turn the owner's share, windows, arms and loose ends of the light, the owner's roof. Draws the turns, the light alone and all that is dark, alone |
| `python measure.py check building <picture.png>` | Holds one tile against the table, in its own size or enlarged by a whole number. It follows the wire: arms at the foot, loose ends, the border it reaches. Kinds: `capital town field forest land sea building ruin rock` |
| `python measure.py letters <picture.png>` | Prints the px as letters. For a gap in a wire or a window that touches a groove |
| `python measure.py table` | Prints the table above, from the same limits |

**"No number is broken" is not a yes.** An older check said "fits" to a mine with a walking man and a drum in it. Of the set all tiles pass but the towns: they fail two lines, the loose end and the border, until their wires are mended. The five test tiles of [section 16](#16-what-breaks-the-style) fail.

## 16. What breaks the style

Everything here was drawn once and thrown away.

![Shapes that read as something else](look/wrong.png)

| No. | It read as | It was | Rule |
|---|---|---|---|
| 1 | Eyeballs, buckets of paint | Dark holes in white rings. Roofs painted whole | No open pipes in a roof. Colour only inside a white rim |
| 2 | Soap bubbles | Single plates with a closed outline | Joints end open. No outline around one cell |
| 3 | Popcorn, a rune | Raised slabs. Three joints that meet in a Y | Ice on land is flat. One crack, no branch |
| 4 | Cotton clouds | White floes on blue water | The sea is black, its ice blue, pale only at the shore |
| 5 | A snowman | A small piece of ice straight above the iceberg | The piece lies on a diagonal, 6.6 units away |
| 6 | Scribble | Thin needles with many plates of snow | Few large shapes. White only at the tip |
| 7 | A castle with doors | Tips that rise and fall like a bell. Low stones with a dark post and a pale panel | The tallest stands off the middle. No pale stones |
| 8 | A hole in the tile | A pale frozen pool | No large pale area: it has the colour of the sky |
| 9 | A cube | The same pool with a Y of joints | As 3 and 8 |
| 10 | A cake with a candle | A round white roof without joints, a mast in its middle, before the roof | Every roof shows its columns. The mast stands on the back row, the sky or the ground behind it |
| 11 | A harbour with a line chart | Pale zigzags on blue. Light with upright jumps | Pans are hexagons, one beside the other. The light follows their edge |
| 12 | A face | Two white windows above an owner's roof | Rows of three or more, away from the roof. No roof on the middle axis of a house |

Five test tiles. Their designers knew only an older state of this guide:

![Five test tiles: harbour, relay, ruin, mine, horn, and the horn turned](look/tests.png)

| No. | It read as | It was | Rule |
|---|---|---|---|
| 13 | The decks of a ship | Harbour: four white bands, one above the other | One sheer block, its roof two rows deep |
| | A flash of lightning | The light climbs the stair in three short uprights | One upright, as high as the front |
| | A truck | An owner's roof over two windows, a white pier behind it, black ground with a pale line | No owner's roof on a single column before water |
| | One black blot | Black wall, black water | Pale ice or a pale line between them |
| 14 | A candle, a thermometer | Relay, a station on a wire: upright and mast in one line, before the roof | The mast 3 to 5 px beside the upright, on the back row |
| | A red hem | The wire along the foot of the wall | It touches a house in one point |
| | A box on a plate | A roof 2 px above the back corner of the tile. No owner's roof | Main block in the back rows, 4 px clear at least |
| 15 | Chimneys, a bar chart | Ruin: single pipes with flat tops and gaps between them | A house whose corner has dropped, wall to wall |
| | A second capital | One pipe 24 px high. Alone it looked strong | 14 px at most. Look at it beside the capital |
| | A saw cut to the sky, a waterfall | A dead light in `glacier` | The joint of nobody is closed |
| | Dirt | Dark blue windows on black | No windows where nobody lives |
| | A broken wire | A blue crack that ends in the snow | No line in the snow |
| 16 | A walking man; turned a cross, two rails | Mine: two arms of light from one foot | One wire, further down a branch |
| | A loose wire | An arm of light that ends in the hole | Light leads to a border, a field or another wire |
| | A drum, a beetle, a cannon ball | A hole filled by its walls | The floor shows |
| | A grate, a row of teeth | The same hole in the shadow of a capital | Never in a shadow |
| | A ferry | A front of 28 × 11 px, one step, the mast at its end | An upright block, a low column before it |
| | A slit of light | The owner's roof beside higher columns | All columns around it have its height or less |
| | A town | 13 px above the back corner, 42 patches, 5 % red | The numbers of rank 3 |
| 17 | A sharpened pencil, a church | Horn: one column 14 px thick with a slanted point | A bundle that breaks off in steps |
| | A crate | One hair line in a wide face | Pipes of 5 to 7 px |
| | A second tower | 25 px high, a black face of 152 px | 22 px, a black area below 100 px |
| | A face | Three white tips in a triangle, on turn 5 only | White on one point. Look at all six turns |
| | Two ears, a hole | White tips before white ground or inside the blue | A point before white ground stays blue |
| Earlier rounds | An eye | A round dark spot with white all round | A hollow has straight edges and shows its floor. A bay opens to the sea |
| | A cigarette, a caterpillar | A low white row, the owner's roof at its end | A block, two rows deep |
| | A flag on a pole | One column with the owner's roof. A red stub beside a mast | A roof of 4 columns. One sweep |
| | Boats, benches, a plank | Pillars that lie on snow | A pillar leans on a cliff |

| It looked | What was wrong | Rule |
|---|---|---|
| Like a toy (first building) | Flag, shuttle, six lamps of one size, big windows | One idea, small detail, no gadgets |
| Not like this world (second building) | Grey steps, slanted slabs, strips of windows | Flat tops, six wall directions, the tones of section 4 |
| Like natural rock | Roofs without joints, a skyline like an egg | Joints of 1 px, hard corners, one sheer cliff |
| Like a hole in the building | A pale roof in shadow before the sky. A blue outline did not save it | The whole roof turns `shade` |
| Like a tank, a barge, a fortress | A field: beds closed in by walls, a white slab in them, a wall that steps back at full height | Steps of 2 and 4 px, no more. A field is open to the front |
| Not what was wanted | A field: a folded wall with beds, and from far away lines instead of hexagons | Rows of hexagonal pans, close up and far away |
| Dirty | Lone px, steps of 1 to 3 px, edges of shadow across roofs | Lone px below .4 %, clear steps, one tone for a roof |

![Low white roofs: 1 is right, 2 and 3 are wrong](look/low-roofs.png)

1 is right: something dark stands behind each low roof. In 2 and 3 the framed roofs stand before bare snow and turn into bubbles.

## 17. The tool

### Where

`source/lab.py` models a tile in Blender and draws it in the eight colours. `source/13/style.py` holds the style: colours, honeycombs, materials, drawing steps. Each tile is one file beside it. The kit does tones, cast shadows and most lines by itself. Never paint shading.

It needs Blender 5.3 (the path is in `source/run.sh`) and a bash shell. On Windows that is Git Bash.

### Mend the kit first

Do this before the next asset. Two designers in a row wrote code again that already exists.

- `house`, `tops`, `edges`, `fault` and the far edge stand in `town.py`; `wire`, `pipe` and `hollow` only in this guide. All belong in `style.py`. Until then **begin a building with a copy of `town.py`.** Without its `house` and `paint` three things are missing: the joints of roofs on turned tiles, the black right end of a house, the blue edge of a roof at the far size.
- The wires of `town.py`, `capital.py` and `field.py`: to the middle of a border, with `wire`.
- Wild rock: `growth` turns its points black in shadow. `forest.py` and the rock below mend it in their `paint`.
- The light of nobody: `last` in `style.py` paints it `glacier`, it should be closed ([section 4](#4-colours)).
- The comments: the names of the walls, and steps of 4 px instead of 3.

### Commands

In the folder `source`:

| Command | Draws |
|---|---|
| `bash run.sh 13 town` | All variants: main view, beside the capital, from above, from behind, far size, four owners |
| `bash run.sh 13 town fast` | All variants, main view only. To compare layouts raise `VARIANTS` and run this |
| `bash run.sh 13 town 0 fast` | One variant, main view only |
| `bash run.sh 13 near-town` | The tile among neighbours, near and far (`-small`): right a capital, left a wood, front left the sea, front right and back left land, back right its second variant, turned by one. With one variant that is the same tile again: two alike in one line are no mistake |
| `bash run.sh 13 map` | 24 tiles, two realms, near and far |
| `bash run.sh 13 set` | All tiles on one sheet |
| `bash run.sh 13 compare` | The capital against the approved picture. Must say `0.0` |
| `bash run.sh 13 blend` | Blender files of all tiles and of the map |

The pictures land in `source/13/out/`, in their own size in `out/native/`. A line `REPORT` gives triangles, height, share of the owner's colour, stray px and warnings. Its shares leave out the ground, so they are higher than those in section 15. A line `FAILED` gives the error. One drawing takes 2 to 10 seconds.

**Run `compare` after every change of `style.py` or `lab.py`.** If it is not 0, the style has changed.

To try something without touching the set, copy the folder `source/13` to `source/13-try` and use `13-try` in the commands.

**All six turns on one sheet:** put these two lines at the end of `style.py` in the copy and run `bash run.sh 13-try map`. Then, here, `python measure.py six ../source/13-try/out/map.png turns.png`. The same sheet at the far size is `map-small.png`.

```python
_turn = lambda r: L_("town", 0, "a", r)
MAP = [[_turn(0), None, _turn(1), None, _turn(2)], [None], [None], [_turn(3), None, _turn(4), None, _turn(5)]]
```

### A building, complete

The second town of the set, its wire drawn on to the border: the model for a new building, only higher in rank. In `town.py` of the copy this code takes the place of everything from `def stairs` up to `def paint`. It is drawn in [section 14](#14-make-a-new-asset).

```python
VARIANTS = 1
def wire(t, foot, wall, first=None):
    """The owner's light on the ground: from the foot of a light to the middle of a border, on every turn of the tile.
    A second border: wire(t, foot, 0, wire(t, foot, 1)). It branches off the first wire, which runs on."""
    a = radians(60*t.rot); turn = lambda p, a: (p[0]*cos(a) - p[1]*sin(a), p[0]*sin(a) + p[1]*cos(a))
    seen = lambda p: ((p[0]*C30 + p[1]*S30)/PX, (p[0]*S30 - p[1]*C30)*.57735/PX)     # the ground -> px of the picture
    (X, Y), (U, V) = (seen(turn(p, a)) for p in (plan(*foot), DIRS[wall]*(APOTHEM - .2)))     # the foot, the border
    if first:                                              # where it leaves the first wire: at its own level row,
        low = [q for q in first[1:-1] if abs(q[1] - Y) >= 6]               # or 6 px or more below the foot
        X, Y = min(first[1:-1], key=lambda q: abs(q[1] - V)) if abs(V) < 1 else (low or first[-2:])[0]
    dx, dy, way = 1 if U > X else -1, 1 if V > Y else -1, [(U, V)]
    if abs(V) > 1:                                         # a slanted border: a stair, from there back to the foot
        V -= 1.5*dy; way.append((U, V))
        while abs(U - X) > 2.5 and abs(V - Y) > (3 if abs(U - X) < 6 else 5):
            U -= 2.5*dx; V -= 3*dy; way += [(U, V + 3*dy), (U, V)]
    way = [(X, Y), (X, V), *way[::-1]]                     # what is left over: one upright, one level piece
    line(t, [(*turn(plan(*q), -a), .03) for q in way], hide=1.2); return way

def build(t):
    base(t); foot = (-2.5, -5)                             # snow and sides; where the light meets the ground
    house(t, {-12: {-5: 13, 0: 13, 5: 13},                 # the main house: heights in px, back row first
              -9: {-7.5: 13, -2.5: 13, 2.5: 13, 7.5: 9},
              -6: {-5: 13, 0: 13, 5: 9, 10: 9},
              -3: {7.5: 5}}, 6,                            # the low column before the dark; 6: the seed of its breath
          wide={(-5, -12): 0, (0, -12): 0, (5, -12): 0, (7.5, -9): 0, (10, -6): 0, (5, -6): .5},
          panes=[(-5, -6, 0, (6, 8, 10)), (7.5, -9, 2, (3, 5)), (0, -12, 3, (4, 6, 8))],
          light=dict(front=(foot, (-2.5, -7), (-5, -8), (-5, -10)),        # up the front, over the roof ...
                     roof=((-5, -10), (-7.5, -11)), top=13,                # ... to the mast, on a roof of 13 px
                     back=(180, (4,)), yard=(foot, foot)))                 # down the far side; no old wire
    house(t, {-6: {-15: 7}, -3: {-17.5: 7, -12.5: 7},      # the low house, in the shadow of the first
              0: {-15: 7, -10: 7}, 3: {-12.5: 7}}, None, cap=(-17.5, -3), wide={(-10, 0): .5},
          panes=[(-12.5, 3, 0, (2, 4)), (-10, 0, 2, (2, 4)), (-15, -6, 3, (2, 4)), (-15, 0, 5, (2, 4))])
    wire(t, foot, 1)                                       # to the front right border
```

`wire` goes straight and knows no houses: choose the turn of a tile so that the borders with a wire lie in front of its house or beside it, not behind. If a branch runs back beside the first wire, swap the two borders.

### A rock, complete

One bundle of eleven pipes in the middle of its tile: a trial that holds on all six turns, near and far. It takes the place of the whole `town.py` in the copy. `REPORT` then misses the owner's colour, which is right.

```python
VARIANTS = 1
ROCK = {-7: {-3: 10, 3: 16, 9: 10},                        # heights in px, back row first
        -4: {-6: 7, 0: 14, 6: 22, 12: 11},
        -1: {-3: 6, 3: 13, 9: 16, 15: 6}}
def materials():
    for m in ("town_wild", "town_tip"): mat(m, "night shade night shade"); top(m, loose=True)
def pipe(p, X, Y, n, tip=5, m="town_wild", wide=6):
    """One pipe of wild rock, n px high; tip: the height of its point.
    Pipes 6 px wide stand wall to wall 6 px apart, or 3 px aside and 3 px down."""
    x, y = plan(X, Y); r = wide*PX/1.732; z = (n + .25 - tip)*PZ; at = lambda q, z: ring(ngon(6, q, x, y), z)
    p.loft([at(r, -.3), at(r, z)], "town_wild", False); p.loft([at(r, z), at(.02, z + tip*PZ)], m)
def build(t):
    t.owned = False; base(t); p = Part("Rock")
    for Y, row in ROCK.items():
        for X, n in row.items(): pipe(p, X, Y, n, 6 if n > 15 else 5, "town_tip" if n == 22 else "town_wild")
    p.done()
def paint(idx, G, t, m):
    """What the kit does not know about wild rock: black looks left and blue looks right in shadow too.
    The highest point is white on its sunny side, unless white ground lies behind it."""
    f = lambda a: a.reshape(G.h, G.w); of = lambda n: m & f(G.mat == S.mats[n].id); right = f(G.N @ G.r > .1)
    rock, tip, snow = of("town_wild") | of("town_tip"), of("town_tip") & right, colour("snow")
    idx[rock] = np.where(right, colour("shade"), colour("night"))[rock]
    c = np.pad(idx, 1, mode="edge"); lost = tip & ((c[1:-1, 2:] == snow) | (c[:-2, 1:-1] == snow))
    if lost.sum() < .3*tip.any(1).sum(): idx[tip] = snow
```

### A hollow

It holds on all six turns. It lays the ground of the tile itself, so it takes the place of `base(t)`.

```python
def hollow(t, X, Y, half=2.8, deep=3):
    """A hollow around X, Y. half: units from its middle to its walls, 2.8 is 15 px across, 3.75 is 20.
    deep: px, 3 or 4."""
    hx, o, z, g = ngon(6, TILE_R + .004), hexplan(half, *plan(X, Y)), -deep*PZ, Part("Ground")
    g.face(ring(inset(o, -1), z), "bare")                  # the floor
    for k in range(6):                                     # wall k runs from corner k to corner k + 1
        g.face(ring([hx[(k+5) % 6], hx[k], o[(k+1) % 6], o[k]], 0), "ice")
        a, b, n = Vector(o[k]), Vector(o[(k+1) % 6]), Vector(DIRS[k]); L = (b - a).length; d = (b - a)/L
        u, i, way = 0, k, [(0, 0)]
        while u + 3 < L:                                   # pipes and the grooves between them
            w, c = ((1.2, .5), (1.6, .5), (1.2, .9))[i % 3]; i += 1; u += w
            way += [(u, 0), (u + c/2, c*C30), (u + c, 0)]; u += c
        way = [a + d*q + n*v for q, v in way + [(L, 0)]]
        for A, B in zip(way, way[1:]): g.face([(*B, z), (*A, z), (*A, 0), (*B, 0)], "cliff")
    g.done(); sides(t)
```

### The calls

| Call | Use |
|---|---|
| `plan(X, Y)`, `level(n)`, `cell(X, Y)` | From px to a point on the ground, a height, a column |
| `city({Y: {X: n}})` | Heights in px, laid out as the picture shows them. It takes only the places of [section 5](#honeycombs) |
| `house(t, rows, seed, panes, cap, wide, light)` | In `town.py`. One house: heights as for `city`, the seed of its breath, windows as (X, Y, wall, heights), the column with the owner's roof, breath by hand in px, the light |
| `light=dict(front, roof, top, back, yard)` | The light of a `house`. `front`: corners from the foot up the wall and over the roof. `roof`: on to the mast. `top`: height of that roof. `back`: the way out in degrees and the walls on which the light goes down behind the mast, for turned tiles. `yard`: the old wire, `(foot, foot)` leaves it out |
| `wire(t, foot, wall, first)`, `pipe(…)`, `hollow(…)` | In the code above |
| `Stand(t, heights, comb, fill, breathe, ring, reach, seed, stone, joints, breath)` | Any group of columns, plates or beds. `fill={cell: "cap"}` sets the owner's roof. `breath={cell: n*PX}` sets widths by hand. `reach=9.2` keeps the strip at the border |
| `.light(points, z0)`, `.vein(points)` | Light in the joints of a stand, up the front and over the roof. Light in the joints of the ground |
| `.slots(cell, wall, rows, at)` | Windows, at these heights in px. `at`: place along the wall, 0 to 1 |
| `.path(*points, z=.03)` | The same way along the joints, as points for `line` |
| `.build()` | Comes last, after `light`, `vein` and `slots` |
| `Comb(w, row).of(t)`, `.cells(t, also)`, `.centre(c)`, `.cell(x, y)`, `around(c, steps)` | A honeycomb fixed to the world, for all that runs over a border; its cells on this tile; the middle of a cell; the cell under a point; a cell and its neighbours |
| `patch(t, cells, material)` | Ground without joints in one material |
| `mast(part, t, x, y, z0, z1, tip=True)`, `bridge(part, t, a, b)`, `leaner(part, a, b, r, m)`, `spire(part, x, y, h, r, lean)` | Mast, bridge, fallen pillar, needle. A needle 5 px wide has r = 1.1, one of 6 px 1.3 |
| `line(t, points, colour, only=, wall=, hide=)` | Any line of 1 px in space. `only`: `"near"` or `"far"`. `wall`: only on turns that show this wall. `hide`: so many units behind a face it still shows, .4. Take 1.2 where px get lost at the foot of a wall |
| `mat(name, "left right shadow light")`, `top(name, …)` | A new material: four tones, and how its tops meet |
| `dice(t, x, y, salt)`, `place(t, x, y)`, `apart(t, x, y, kinds)`, `t.rnd(salt)` | Chance that belongs to a place in the world. That place. The distance to the next tile of a kind. Chance that belongs to the variant |
| `paint(idx, G, t, m)` | A function of your tile: last touches in px, after the tones, before the lines. `idx`: the number of the colour of each px, as `colour("snow")` gives it. `m`: the px of this tile. `G.N`, `G.L`: where a px looks, where it lies on the tile. `G.mat == S.mats[name].id`: what it shows. `G.face`, `G.sunny`: the number of the top under it, whether it lies in light. `G.ppu` below 2: the far size |
| `t.owned = False` | At the start of `build`: a tile of nobody |

The comments in `style.py` say the rest.

### Add a variant of a tile

Raise `VARIANTS` in its file and branch on `t.variant` in `build(t)`. Another layout of the same idea, not a mirror image.

### Add a kind of tile

1. `source/lab.py`: add the name at the **end** of `KINDS`, because the place in this list seeds the chance of the others. Give it a height and a number of triangles in `LIMITS`. If players own it, add it beside `"field"` in `_report`, `_cmd_tile` and `_around`.
2. `source/13/style.py`: add it to `BUSY`, or ice grows under its walls. `source/13/sea.py`: add it to `LANDS`, or its shore gets no ice.
3. Write `source/13/<kind>.py` with `VARIANTS` and `build(t)`. The first call in `build` is `base(t)`: snow and sides.
4. To see it on the map, put `L_("<kind>", 0, "a")` into `LAYOUT` in `lab.py`, or give `style.py` a `MAP` of its own.
5. `bash run.sh 13 <kind>`, `near-<kind>`, `map`, `compare`.

### Traps

- **Set by hand, never by chance:** heights, windows, light, owner's roofs, masts, needles, and the breath of columns that carry a light or a window. By chance: the rest of the breath, sides of a tile, ice, iceberg. Do not hunt for a lucky seed: `wide` in `house`, `breath` in `Stand`.
- `wide` and `breath` count for each side: .5 makes a column 1 px wider and moves its back wall too. A front row made narrower loses most of its white roof.
- **Do not draw a wire with `vein`.** Along the foot of a wall and over a step of 2.4 units or more it draws nothing, without a warning. Over a lower step it jumps onto the edge of the roof and leaves a red spur. On a turned tile it wobbles, over water it lays snow. Take `wire`. Never draw the owner's colour with `stroke` or `dot` of `lab.py`: over another tile it shows the wrong owner.
- On turns 1 and 5 a column stands right before a lit joint, and the light comes and goes by rounding. `fault` in `town.py` moves it .5 px out of the wall. A light of your own needs the same.
- What is thinner than .4 units breaks into dots, also a strip of `glow` on the snow. Use `line`, `wire`, `mast`, `bridge`.
- **A point higher than 1.3 times the width of its column counts as a wall** and gets no snow, without a warning.
- Needles stand at X = 3a, Y = b with a + b even, and their widths are even numbers of px. Else edges fall between two px.
- A material marked `loose=True` gets no edge on snow.
- **`base(t)` lays the whole hexagon and cannot be cut.** For a hollow leave it out, call `sides(t)` and lay your own snow around the hollow. A tile with a shore in it needs its own sides, too: copy `sides()`.
- **Two ways to count sides.** Of `hexplan` and `outline` wall k runs from corner k to corner k + 1. Side s of `ngon(6, TILE_R)` is wall s + 2.
- `level` and `city` give 0 for all that lies below the snow. To stand columns in water: `s.z = SEA_Z` after `Stand(…)`, heights `(n + .58)*PZ - SEA_Z`, `n` counted from the snow.
- **A tile that needs a neighbour is built for one turn.** Build a harbour towards the front left: there `near-*` has the sea. On the map choose its turn by hand. The twin at the back has no sea: ignore it.
- `t.near` names the kinds of the six neighbours, not their owners. A net of wires needs the owners too.
- What touches a border is flat and depends only on its place in the world. Else the border shows. Only the steps of a field cross it, into the next field.
- `REPORT` says that a tile reaches 9.77 as soon as a `vein` goes to the border. That is no mistake.
- New materials start with the name of their tile: `forest_rock`. All tiles share one list. `gloss`, `bias` and `spill` of `mat` do nothing here.
- What a tile does in `paint` is not part of its model. Whoever takes the model elsewhere has to build it again.
- `near-*` and `map` load the other tiles as they are at that moment. Look at the time of a picture before you judge it.

## 18. The files

| Path | Holds |
|---|---|
| `source/13/approved/hero.png` | The contract. `design.py` beside it is the first script, kept for the record. The roles for forest and fields in `meta.json` are dropped: green and yellow are owners |
| `source/13/style.py` | Colours, honeycombs, materials, drawing steps, calls |
| `source/13/capital.py`, `town.py`, `field.py`, `forest.py`, `land.py`, `sea.py` | One tile each |
| `source/lab.py`, `run.sh` | The drawing tool, its command |
| `sets/13-basalt-organ/` | The finished tiles |
| `planet-js/` | The first planet. `paint.js` draws tones and grid, `net.js` lays the wires, `city.js`, `fields.js`, `woods.js`, `land.js`, `sea.js` build the tiles, `air.js` the sky, `controls.js` the buttons |
| `source/squads/` | The squads |
| `look/`, beside this file | The pictures of this guide |
| `measure.py`, beside this file | Look at a picture as a player does, check a tile against section 15 |
