# Squads, the units

A unit is always three figures. Long coats, no faces: where the head was there is a disc in the colour of the side. The armour tells the rank, and so do the lines on the head. The same squad for every race.

Approved: the figures, the three armours, the full heads. Shown to the owner and not judged one by one: the movements and their times.

![the three ranks in the four colours](look/ranks.png)

| Path | What |
|---|---|
| `page/figure.js` | The solids of the figure, the head, all movement. **The source** |
| `page/squads.js` | Where a squad is and what it does: turns, runs, waits |
| `figure.json` | The solids as numbers, written from `figure.js` |
| `look/` | Pictures, written from the page |
| `page/look.js` | Writes `look/` and `figure.json` |
| `page/` the rest | `engine.js` (draws the squads), `paint.js` (nothing leans to the viewer), `main.js` and `index.html`: changed from `art/planet-js`. All else of the planet is loaded from there |
| `serve.py` | Serves `art` and saves what `look.js` sends |

## Look at it

```sh
python -I serve.py
```

Open `http://127.0.0.1:8810/source/squads/page/`. A tap on a squad, then on a tile: it marches, fights and takes it. In the address: `?show=` idle, run, strike, rise, arrive, fall, rest; `?pitch=62` for the camera of the game; `?zoom=`, `?lon=`, `?lat=`.

Write pictures and numbers again, in the console of the page:

```js
s = document.createElement("script"); s.src = "look.js"; document.head.append(s)
await looks()
```

## Measures

**px** is a pixel of the main picture: .375 units on the ground, .459 in height. A figure is given as forward, to his left, up, from the point between his feet.

| | Rank 1 | Rank 2 | Rank 3 |
|---|---|---|---|
| Name | Slim coat | Mantle and spear | Armour |
| Has | Coat, narrow shoulders | + white mantle, spear | + second white plate, tall shield |
| Lines on the head | 1 | 2 | 3 |
| Neck ends at | 15.2 px, 7 units | the same | the same |
| Highest point without the head | 7 units | 11.8, the spear | 11.8, the spear |
| Reach of one figure | 2 units | 3.8 | 3.8 |
| Reach of the squad from its middle | 6.5 units | 8.3 | 8.3 |
| Faces of one figure | 196 | 322 | 392 |
| Triangles of one figure | 492 | 820 | 1,008 |

**Places of the three**, px forward and left, then how far each is turned to the left:

| Figure | Forward | Left | Turned |
|---|---|---|---|
| First | 9.4 | −5.2 | −16° |
| Second | −7.6 | −9.4 | −46° |
| Third | −1 | 12 | 30° |

They stand loose and look apart. On the way all look ahead. When nothing happens a squad looks to the front right of its tile.

**Main parts**, heights in px:

- Two black boots, up to 3.4, on black legs that the coat hides until he runs.
- Coat: hem 8.6 wide at 1.7, waist 5.6 at 7.6, chest 6.6 at 11.4.
- Two arms, close to the coat.
- Light: a strip .9 wide down the front and the back of the coat, from 2 to 11.6.
- Neck black, from 12.8 to 15.2, a white collar around it.
- Mantle, rank 2 and 3: 10.6 wide at 11 to 12.9, white on top, black below.
- Spear, rank 2 and 3: on his right, 25.6 high, two prongs, their tips in the colour of the side.
- Shield, rank 3: on his front left, 10.6 wide, from .4 to 14.2. Black edge, white rim, the colour of the side, a black slit in the middle.

`figure.json` has every face: `tone`, `part`, `ranks`, `points`. Points run counter-clockwise from outside. `part` says what the face follows when it moves: `left foot`, `right foot`, `hem`, `chest`, `arm`, `spear`. The points of the arm and the legs also have `follows`: 0 at the shoulder and the hip, 1 at the hand and the foot.

## Tones

Only the eight colours of the game.

| `tone` | Left wall | Right wall | Top in shadow | Top in the sun |
|---|---|---|---|---|
| coat | night | shade | shade | shade |
| shell | shade | glacier | glacier | snow |
| black | night | night | night | night |
| light | the side | the side | the side | the side |
| white | snow | snow | snow | snow |

- Left and right as for the towers. What looks down is night.
- One test for the whole figure whether it stands in the shadow of something else.
- Figures and heads throw a shadow. It is most of what holds them on the snow.
- No ink around them and no rim of snow.

## The head

A disc drawn pixel by pixel in the picture, not a solid. It always turns to the player.

- Radius 1.12 units, never under 3.2 pixels of the picture. Its lowest pixel sits on the end of the neck.
- Filled with the colour of the side. One, two or three upright lines in night, 1 pixel wide, 1 pixel apart. They follow the round and end 1 pixel inside it.
- It goes up and down by up to .7 pixels as he breathes.
- It is as deep in the scene as his neck, 3 units nearer to the viewer, so his own mantle and spear do not cut it. What stands in front of him does.

| State | Disc | Lines |
|---|---|---|
| Ready | The side | Night |
| Done | Night | The side |
| New rank, for a moment | Snow | None |
| Fallen | Shade | None |

## Movements

All at 12 pictures a second. Seconds are those of the page.

| What | Seconds | How |
|---|---|---|
| Idle | goes on | He breathes, shifts his weight, looks around, the coat follows. Every 7 s the first one lifts his spear and sets it down, the three heads answer one after the other |
| Run | .5 a tile, 6 pictures | Turns, 720° a second, and is off at once. Two steps are 19.5 units of ground. A foot is down for a quarter of that and stays where it stands, then it swings; between the steps both are in the air. The body leans forward by .3 for each unit of height and bounds by 1.1 units, the hem flies behind, the spear is carried low with its points ahead. The three are not in step: each is .3 of two steps after the one before. At the end they straighten up in one or two pictures |
| Strike | 1.2 | Back until .3, out at .42, held until .68, home at 1.15. Each figure .09 later than the one before. Rank 1 has no spear: the head shoots forward |
| Bought | 1.5 | The heads fall from above and stop at their height at .42, then the coat grows up to them until .95. Each figure .2 later. Until .62 he is all in the colour of the side |
| Rank up | 1.1 | Crouch until .3, leap. From .33 to .62 all in the colour of the side, the head snow. The new armour is there from .46 |
| Done | .55 | Down on the knees, .8 of his height. From .6 of the way on the head is dark. Each figure .12 later |
| Ready again | .6 | Up again, each figure .08 later |
| Lost | 2.9 | The coat falls empty until .74, the spear tips over until .9, the head drops from .42 on, bounces once and goes out at .95. From 1.7 all sinks into the snow. Each figure .22 later |

A tap on a rival's tile, on the page: run up to the border, strike, the rival falls, run in, the tile changes its side. Over two tiles 4.3 s in all, 1 s of it running.

![idle](look/idle.png)
![run](look/run.png)
![strike](look/strike.png)
![rank up](look/rank-up.png)
![bought](look/bought.png)
![lost](look/lost.png)
![done and ready again](look/done.png)

From above: `idle`, `run`, `strike`, `rank-up`, `bought`, `lost`, `done`. From six sides: `look/sides.png`. On the camera of the game, 62°, front and back of each rank: `look/steep.png`. On the planet: `look/planet-near.png`, `look/planet-far.png`.

## How the page draws it

- All figures in one call on the graphics card. The shader moves them, so `figure.js` has the movement as shader code: `pose` for the body, `headPoint` for the head, `foot` for a step.
- 17 numbers for each figure: place, two directions, phase, rank, side, number in the squad, what he does, since when, steps he has gone, how much he runs.
- A squad moves with the ground by whole pixels, so it does not crawl while the planet turns.
- From far away a squad is drawn a little larger, `uBig`: 1.75 through the pixels to a unit, never under 1, never over 1.5.

## Not solved

- **Time.** The run has the pace of the game for one tile. But the game gives half a second for the whole way, also for three tiles. Strike, bought and lost take longer than the one second the game allows.
- **Other tiles.** A squad was only drawn in the middle of open land. Not tried: beside a base, a drill, a tower, on panels, in spires. It needs far more room than a strider: 8.3 units around its middle.
- **Processor.** The page uses the graphics card. The painter of the game does not. Its time for the squads is not measured.
- **Far away on a phone** two and three lines are hard to tell apart. The armour and the size of the shield help more than the lines.
- **From behind** rank 3 loses its shield from sight. The second plate, the edge of the shield and the lines are left.
- **Not drawn:** crossing water, going dark for want of energy as something else than lost, the small pictures for the columns.
- Not tried on a real phone. Less motion is written, not tested.

## Tried and dropped

| What | Why |
|---|---|
| A walk, 1.9 s a tile, the spear as a staff | Too slow for the game. They run |
| Soldiers like cut stone | Too blocky, too much basalt. A squad belongs to every race |
| Grey and bone bodies in ten colours of their own | Far from the look of the game |
| Signs of the sides on the head: circle, triangle, square, rhomb | Dropped. The same head for all, the colour tells the side |
| Rank 1 as a mantle without a body, rank 3 as one huge body | Looked weird. All ranks take about the same room |
| Rank by more or higher masts, more rings, a rising body | The armour was liked best |
| Rings over the collar with white bars for the rank, large, then small | The full heads won |
| One larger circle over the squad, no heads | The full heads won |
