# The interface: a star and hexagons

The look the owner chose on 2026-12-28, as a page one can play. The match is real, planets can be picked and won. It takes the place of the page with rectangular keys, which is built (milestone M12) and stays in the history of this folder.

```sh
node build.mjs open
```

It makes `data.js` and opens `index.html`. Needed: Node 22, Rust with the target of `rust-toolchain.toml`, a clone with its whole history. The first time carves the large figures: six minutes with 20 cores, more with fewer. Later about one. Without `open` it only makes the file. The row at the top of the page leads to every screen.

| File | Holds |
|---|---|
| `main.js` | Which keys are there, planets and galaxies, the receipt, touches |
| `look.js` | How keys, star, plate, bar of land and sky are drawn, and their places in a match |
| `screens.js` | Guide, skills, free play, title |
| `talk.js`, `figures.js` | The dialogue, and who speaks |
| `kit.js`, `icons.js` | Letters, shapes, signs. In `icons.js` are the signs the game does not have |
| `app.js`, `music.js` | The state of the page, sounds, the bridge to the engine. The music is only a stand-in |
| `portraits.mjs` | Carves the figures of `../characters` at 208 × 256 |
| `engine.diff` | What the engine of the page changes in the game at commit `2bc2ce1` |
| `look/` | Pictures of every screen, one pixel each |

| | |
|---|---|
| ![a turn on a phone](look/match-phone.png) | ![a turn on a desktop](look/match-desktop.png) |

All numbers are pixels of the picture. `W`, `H`: its size. `top`: what the edge of a phone takes. "Lying": wider than high. Where picture and text disagree, the picture wins.

## What is chosen, in the owner's words

| Said | So |
|---|---|
| "star button is nice" | The next step is a star on every screen |
| "the gate buttons are nice" | All else that can be done is a hexagon |
| "border over border over border, let's simplify" | One border for a key. What is chosen is larger, never framed again |
| "20-30% smaller" | What stands beside the star weighs less: a small hexagon with its word below |
| "the end-turn is too close to the bottom edge" | 30 free below its word, 27 lying |
| "paddings is strange" | A plate is as wide as its words, 12 free on all four sides |
| "there should be no changes in bg" | In the own turn the sky is one plain tone. Later each planet may have its own ground |
| "Trails is a nice touch, but don't rotate the stars when it's our move" | A dark sky with trails only while a rival moves |
| "much farther from the planet and always behind the buildings and units" | The bar of land is a part of the sky |
| "I don't like the red star and the separation on segments", "no info box that you added" | A smooth bar, the goal is one line across it |
| "just has to be colored in the color if team that won" | That line is white, then the colour of the side that has enough |
| "The border still has double pixels" | A border is exactly one pixel, also on a curve |
| "there is a rule about placing triangles" | The three corners of a triangle are equally far from the middle of its key |
| "I don't like dialog backgrounds", "portraits could be a little bit bigger", "sheet works" | The sheet, below |
| "what happened to the pixilation?" | A drawing is never stretched. One pixel of a figure is one pixel of the planet |
| "You cannot use buttons just to show info" | A key does something, a plate tells |

Refused: a panel, a knob, columns, a large round or hexagonal End turn, lines of light around Win, plates with points, figures in windows, stars that turn in the own turn.

## Shapes

**Star**, the next step. Eight points, every second one at .22 of the radius. A rim of night a quarter wider. It stands on its word, 4 above it: the word never moves, the star grows upwards. Radius 14, in a match up to 17 with each unit that is done. Nothing left to do: 17, it beats by 1.4, five times in a second and a second, smaller star at 45° behind it. Lying .8 of all that. The word is big upright, small lying and where it is too long. By day the star is snow and the word night, by night the word is snow. On a white sheet the star is night.

**Hexagon**, all else. It stands on a point, as the tiles do. Face shade, sign in snow, one border: night on a bright ground, glacier on a dark one. Pressed or under the pointer: the border is snow, and it gets a tenth smaller. Off: face night, sign glacier.

| Hexagon | Radius | What is in it |
|---|---|---|
| Beside the star | 19, lying 15 | the sign. The word below it, 7 under the hexagon |
| A unit or a base in the row | 21. 17 when more than five are there, lying more than four | the sign of its rank, or the base |
| What can be bought | 31 | sign, word and price, one below the other |

**Triangle** in a hexagon: before, next, speed. Radius 11, small 7, measured from the middle to each corner.

**Plate**: snow, a line of night, corners cut by 3. The name in night, 14 lower the words in shade. 12 free on all four sides, at most `W` − 28 wide, lying 128, in space 142.

**A border of one pixel**: a pixel of the shape is border if one of the four beside it lies outside. `trace` in `look.js`. So no step of a curve is two pixels thick.

## The match

| Thing | Upright | Lying |
|---|---|---|
| End turn | in the middle, its word at `H` − 48 | its middle 54 from the right edge, its word at `H` − 36 |
| Undo, and Close in the same place | middle at 34, `H` − 62 | middle at `W` − 54, `H` − 196 |
| Row: units, bases, Skills | in the middle, `H` − 120, 2 × radius + 5 apart, bending down a little to both sides. Six at most | on an arc around the lower right corner. Five at most |
| Row: what can be bought | the same, `H` − 124 | the same |
| Plate | in the middle, 8 above the row | lower left corner, 12 from both edges |
| Win | in the middle, 64 below `top` | middle at 62, 112 |
| Ore and energy | upper left, x = 10 | the same |
| Pause | upper right, 10 from the edge, a sign without a border | the same |
| Planet | its middle is the middle of what is free from `top` + 88 to `H` − 190 | the middle of the picture, from 34 to 4 above the lower edge |

- The middle of the planet is the middle of the view at every zoom.
- **Win** is a star of its own: eight wide points, .8 deep, snow, with the sign of the flag and the word in it. It floats 2 up and down. Nothing shines around it.
- **Close** stands where Undo stands while something is chosen. It lets go, it takes nothing back.
- The plate is there only while there is something to say.
- A unit that is done leaves its key as a small star and flies into the star of End turn, .4 s.

## The bar of land

- A part of a true circle around the planet, 21 outside the white edge of its air, 6 thick, 2.2 of the 6.28 of a whole circle long. Always as thick, at every zoom. Near, it may leave the screen.
- The air is higher towards the sun, so the middle of the circle lies a little beside that of the planet. `edgeOf` gets it from the engine, `circle` in `stage.rs`.
- It is a part of the sky: planet, buildings, units and signs stand before it.
- Own land from the left in the own colour, that of the rivals from the right, what is free lies between them in snow. No segments, straight ends. The border: night by day, shade by night.
- **The goal** is one line across the bar, 5 thick, 9 out of its middle to both sides, with a border of night. Snow until a side has enough land, then in the colour of that side. A rival who has a goal of his own has a line of his own, counted from his end.
- A goal of income: the bar fills up from the left, the line stands at its end.
- No number, no lamps, no plate at it. A tap on the bar says the goal in words.

## The sky

- Own turn: glacier, plain, nothing moves in it.
- The turn ends: night grows out from behind the planet, .6 s, a circle around its middle. Bar, words and signs change their tones when it is half over.
- A rival moves: 84 stars on circles around the planet, each with a trail in the colour of his side, snow in front, shade at its end, turning slowly. His star is the key Faster, in his colour, beating.
- His turn is over: the night shrinks back the same way.
- Less motion: day and night change at once, nothing turns.

![a rival moves](look/rival-phone.png)

## The dialogue

![somebody speaks, on a phone](look/talk-phone.png)

- One message at a time. They answer each other: who comes first stands at the left, who answers at the right and looks to the left.
- **A white sheet** from edge to edge, at the lower edge. A line of night on top. Upright it is as high as its words, at least three rows, and the star stands on it. Lying 107 high, the star at its right.
- On it the name in shade, small, at 16, 14 below its edge. The words in big letters, night, 23 a row. Lying more than three rows: small letters.
- **Who speaks** stands behind the sheet, large, 208 × 256, cut by its edge. Upright its head begins 226 above the sheet and it stands 10 over the side of the screen. Lying at the very left or right, 30 below the upper edge. Who does not speak is not there.
- A new speaker comes in from his side, .28 s, fast first. The same one goes on: he stays.
- What one sees through a figure is sky, never the planet: gaps in it get the tone of the sky, and a line of sky 2 wide runs around it.
- Letters come one after the other, with the voice and the wave of the figure. A tap shows all, the next one goes on. The star says Next, at the end Play.
- Skip: the sign `twice`, left of the pause, without a border. Not with the last message.
- Bar of land, ore and energy are away while they speak. The planet stays.

**The large figures** are carved from the same solids as the small ones, twice as fine: `BIG=2` for `../characters/carve.mjs`. Lines are one pixel. The wave has twice as many columns, each still one pixel wide, `large.rs` in `engine.diff`.

## Pause

The keys as a comb above the star, 56 apart, two rows 66 apart, the first at `H` − 206; lying in pairs above the star. Sound, Music, Motion, Speed, Guide, Again, Map. Off: the hexagon is dark and its sign crossed out. The star says Play. The planet and its bar stay, the plate says the goal and how far one is.

## Space

![a sun](look/map-phone.png) ![a planet](look/planet-phone.png) ![all galaxies](look/galaxies-phone.png)

- The star leads on: from the galaxies to the one seen last, from a sun to its next planet, from a planet into the match. Back or Galaxies is the hexagon at its left, Hard at its right.
- A sun is not a flat disc: bands of snow, glacier and shade that flow slowly, `banded`. Obsidian and Flint have a **black hole** instead: night in the middle, waves of light around it and five thin rings of dashes that turn at different speeds, `hole`. Galena has two suns that circle each other.
- What waits on a planet stands in words straight on the night. What one gets lies on a plate: the thing itself looks out of a hexagon, beside it `You get`, once it is won `You have`, its name, one line. A small `guide` hexagon in its corner: a tap opens its page in the guide, Back comes back here.
- The plate of a place stands above the keys, lying at the upper right.

## The end

![won](look/win-phone.png)

- The receipt is printed as before. New: it reaches up to the planet, 14 below its air. Little to print: the paper stays short and the planet comes down. Much: the planet gets smaller, .3 of `W` at least, and the gaps go from 24 down to 8.
- Star: Map. Hexagons: Again at its left, Hard at its right.
- The row with what the planet gives leads to its page in the guide.

## Guide, skills, free play, title

![guide](look/guide-phone.png) ![skills](look/skills-phone.png) ![free play](look/free-phone.png) ![title](look/title-phone.png)

- **Guide**: Before at the left, Back is the star in the middle, Next at the right. One plate with a scene that plays, below it name, `2 of 8` and words. Pages of things one has not got yet are not there.
- **Skills**: a constellation on the night. Ten hexagons of radius 17 in four chains, joined by dots; light climbs to what is learnt. Learnt: snow, sign night. Can be learnt: shade, sign snow. Not now: night, sign glacier. Not found: `guide` in shade. The chosen one is 4 larger and its one border is snow, no second one. Below it a plate with the scene, one line, the price and why not. Star: Learn, only while it can be learnt.
- **Free play**: Size, Rivals, Sharp with their figure in a hexagon, New, Find. The number of a planet: ten hexagons in two rows, 46 apart. Star: Play.
- **Title**: the name in big letters that fall in one after the other, the next planet below it, trails around it. Star: Play. Guide and Free play beside it.

## New signs

In `icons.js`, the game does not have them: `music`, `music-off`, `galaxy`, `face`, and `close`, which comes with #474. One tone each, drawn in a box of 20 and one of 10.

## What the page does not have

- What came into the game after `2bc2ce1`: the flat display of what a unit can reach (#473), the plate of a lesson (#476). There the issues win.
- The Skip of a whole dialogue does not mark it as heard.
- What a device covers is guessed.
- Focus of the keyboard on keys. In the game it looks as the pointer over a key.

Never judged on a real phone.
