# The interface

**The idea: an organ.** Columns of basalt rise from the lower edge. What can be done stands up. What cannot be done is sunk and dark. What waits for a tap burns in the colour of the side. Up or down is seen before anything is read.

Planet and interface are one picture on one grid of pixels. The model is `art/interface`, its pictures lie in `docs/interface`, three times as large as they are. All drawings are text files: `crates/kit/sprites/README.md`. Where text and picture disagree, the picture wins.

All numbers here are pixels of the picture, unless they say otherwise. All names are functions of the model: `kit.js`, `screens.js`, `motion.js`.

## The size of a pixel

`W`, `H`: the screen in its own pixels, `dpr` of them to a CSS pixel.

- `k = max(1, min(floor(sqrt(W·H / 140000)), floor(W / 260)))`: so many screen pixels to a pixel of the picture. So there are always about as many pixels to draw, and five columns always fit.
- The picture is `ceil(W/k) × ceil(H/k)` and hangs on the lower left corner.
- **Upright**: higher than wide. **Big** letters and signs: upright, and a pixel is smaller than 2 CSS pixels. Else small.

| Screen | k | Picture | A column is |
|---|---|---|---|
| Phone 390 × 844, dpr 2 | 3 | 260 × 563 | 78 CSS pixels |
| Phone 390 × 844, dpr 3 | 4 | 293 × 633 | 69 |
| Tablet 820 × 1180, dpr 2 | 5 | 328 × 472 | 130 |
| Desktop 1440 × 900 | 3 | 480 × 300 | 156 |
| Desktop 1920 × 1080 | 3 | 640 × 360 | 156 |

The smallest column of the 15 screens that were tried is 52 CSS pixels wide.

## Zones

`top`, `bottom`: what the device covers, rounded up to pixels. Phone 390: 32 and 23. Desktop: 0.

| Zone | Upright | Lying |
|---|---|---|
| Goal, in the middle | y = top + 4, at most w − 24 or 217 wide | the same |
| Store, on the left | x = 10, y = top + 30 | x = 10, y = 7 |
| Pause, on the right | ends 10 before the edge, beside the store | the same |
| Planet | free from top + 52 to up + 36 above the lower edge | free from 26 to 6 above the lower edge |
| Undo | x = 0 | x = 0 |
| Places 1, 2, 3 | x = round((w − 156)/2), then + 52 each | x = 64, 116, 168 |
| End | x = w − 52 | the same |

- **A thing keeps its place for ever**: unit 1, panels 2, drill 3. Rank up stands in 2. What is not there leaves a gap.
- Two heights: `down = bottom + 3 + price + change + 3` and `up = down + 14`. Phone 66 and 80, desktop 33 and 47.
- Drawn in this order: planet, signs over it, goal and store, columns from left to right, the rival's edge.

## Parts

**Column**, `column`. 52 wide, a tile that stands on its pipes.
- Its height is that of the front corner of its top above the lower edge.
- A big sign lies on the ice, its middle 17 above the front corner.
- A line of sky, 1 wide, goes around what stands on it. So it never melts into the planet.

| State | Looks like |
|---|---|
| Can be done | `up`, all its tones |
| Too dear, nothing to undo | `down`, tones "dark" |
| Chosen | two rings of night on the top, 3 and 5 from its edge, as on the planet |
| Tap here | a ring 3 wide in the side's colour, 3 from the edge, as on the planet. Light 2 wide in its front, up to the top |
| Lost | `up`, the thing in the tones "out" |
| Pressed | 4 lower. Not drawn |
| Pointer over it, or the keyboard's focus | 2 higher. Not drawn |

**Tag**, `tag`: a plate 46 wide on the front, 3 below the front corner.
- Price: ice with a line of night around it, 24 high big, 15 small. Sign and number stand in the middle.
- What it changes a turn: night, right below, 13 high big, 12 small, always small letters.
- Off: ground glacier, sign shade. The number stays the price. What is missing, with a minus, was read as a discount.
- Rank up costs ore and the turn of the unit: `2` and `spent`, a unit on its knees whose stone of light is out. It is the other half of `ready` on End.

**Slim column**, `slim`: one level. White top, left night, right shade. Won: light 2 wide. Closed: top shade, side night.

**Pipe**, `pipes`, `tree`: one skill, a slim column with its sign on the front, 3 below the top. Nine stand in three groups of three, 8 apart: rank 2, guard, rank 3; panels, crossing, again; drill, harvest, deep drill. Where a level lists fewer, the others leave a gap.
- A slim pipe is `min(36, floor((w − 68)/8))` wide, the one in hand 52. Phone: 8 · 24 + 52 + 2 · 8 = 260.
- High: `bottom + 30 + 10·tier` upright, `bottom + 40 + 7·tier` lying. The one in hand 14 more. Phone: 63, 73, 83.
- The one in hand is a column: for the four things of 1.0 it carries the thing itself (`unit-2`, `unit-3`, `panels`, `drill`), for the five new ones its big sign. A slim one shows `rank-2`, `rank-3`, `energy`, `ore` for those four.

| State | Slim | In hand |
|---|---|---|
| Learnt | white top, the sign in the side's light, light 2 wide from the lower edge to 2 below the sign | `up` tones, light 2 wide to the top, no tag |
| Can be learnt | white top, the sign in snow | the ring, the tag with the price |
| Not now: too dear, or the skill before it is missing | top shade, side night, the sign in glacier | tones "dark", the tag off with the price |

- Signs with tones of their own (`rank-2`, `rank-3`, `energy`, `ore`): learnt, their snow is the side's light; not now, snow is glacier and glacier is shade.
- **A rival's stone**, `stones`: 7 × 9, a line of night around his colour, his cuts across, as in the bar of land. One for each rival that has the skill, 1 apart, their lower edge 3 above the top of a slim pipe, 1 above what stands on the one in hand.
- **Signs of the skills**: `skills`, `guard`, `crossing`, `twice`, `harvest`, `deep`, ink. The skill Again has the sign `twice`: `again` is the sign for playing a level again.

**Goal**, two kinds:
- **Land**, `land`: a stone for each tile, 9 high, or 13 for the side whose turn it is. Own stones on the left, nobody's white, rivals on the right. Too many tiles for stones 3 wide: a stone is 2 or 3 tiles, rounded down, never less than one stone. Where the goal lies a banner hangs from the bar, `goal`, 7 × 9, in the colour of the side. Is it all land and a rival has some, his stones have to go: no banner, but `target` 2 below the middle of them. Right of it one small sign of End for each turn the goal must be held, `turn`, 9 × 7, 11 apart: snow, or the side's light when it was held, `turn-held`.
- **Income**, `income`: as many plates as the goal asks for, 20 × 17, each with the sign. Lit by what comes in each turn, so a `+` as in the store stands before them. The banner hangs from the last one.

**Store**, `store`: ore, then energy. Stock in night, next turn in snow. If the energy will not do, its sign is the broken one. It is that of the chosen realm. Nothing chosen: of the only realm; with several realms it is not there.

**Signs over tiles**, 3 above the highest pixel of what stands there:

| Sign | Means | Moves |
|---|---|---|
| `lamp`, a stone of the side's light | this unit can do something useful | hops |
| `ore` over a base | this base can buy something useful | hops |
| `rank-1` to `rank-3` | rank of the chosen unit. Over a neighbour it cannot enter: the rank it needs | no |
| `target`, a ring with a dot and four marks | a tap takes something of the rival | hops |
| `dark` | this unit goes dark next turn | flickers |
| `rubble` | here something was lost | no |
| `energy-out` over a drill | it will stand still, for the energy does not last. Its own light is out, in a rival's turn too | flickers |
| -1 and `energy` on night, as on a card | what spires on own land take each turn. Over those that grew since the last own turn, until the first own action, and over all of the chosen realm | no |

**Marks on the ground**: ring 3 wide, a tap does something. Two thin rings of night: chosen. A stone of shade: own land to walk to. Border 3 wide instead of 1: the chosen realm.

## The four sides without colour

A side has as many cuts as it has sides before it. The same everywhere.

| Side | Border on the planet, each edge of a tile | Stone in the bar | The rival's edge of the screen |
|---|---|---|---|
| Red | whole | whole | not used, red is the player |
| Yellow | 1 cut, a quarter of the edge | 1 line of night across | groups of 2 lines |
| Green | 2 cuts, a sixth each | 2 | 4 |
| Blue | 3 cuts, an eighth each | 3 | 6 |

Tried with all four in one colour on 54 tiles, n = 4: each can be told apart ([phone](interface/sides-phone.png), [desktop](interface/sides-desktop.png)). At n = 6 on a phone too: scene `sides`, all four in red. Someone who had not seen it before named all four. Hard there: to count 2 cuts from 3. Not tried: people who do not see the colours.

## Screens

Phone and desktop for each. Tablet: [turn](interface/turn-tablet.png), [build](interface/build-tablet.png), [levels](interface/levels-tablet.png).

| Screen | What is there | A tap |
|---|---|---|
| Title [phone](interface/title-phone.png) [desktop](interface/title-desktop.png) | the name as an organ, the planet that comes next | anywhere: levels. **First start**: after 1.5 s the name sinks by itself and level 1 stands there |
| Levels [phone](interface/levels-phone.png) [desktop](interface/levels-desktop.png) | 23 columns and behind them one for free play, as high as the planet is large. The one in hand is 52 wide and carries play. Three planets: won, this one, closed | drag: the level under the finger, `floor(x/w·24)`. Its column or planet: play, the last one: sets up free play. A closed one is dark and has no play |
| Free play, scene `free` | after the last level. The planet, its number on a plate, five columns: levels, size 4 to 6, rivals 1 to 3, how sharp they are as rank 1 to 3 in the colour of the first rival, play. The three in the middle rise by 7 with each step | one of the three: the next step, after the last the first again. The planet: another one. The number: type one. Play: the match |
| Number of a planet, scene `free-number` | the digits so far, a line for each that is missing. Ten slim columns, those no number can go on with are closed and 14 lower. First size, rivals, sharpness, then four digits for the planet | a digit: typed. With the seventh the planet is there. The number: the last digit is gone. The planet: back |
| Turn, nothing chosen [phone](interface/turn-phone.png) [desktop](interface/turn-desktop.png) | goal, store, pause, undo, end | a unit, a base, an own empty tile: chosen. The number on End: the next unit that can act. End itself: ends the turn. Drag: turns the planet |
| Unit chosen [phone](interface/unit-phone.png) [desktop](interface/unit-desktop.png), beside a rival [phone](interface/fight-phone.png) [desktop](interface/fight-desktop.png) | rings, targets, rank up | ring or stone: goes there. Column: rank up. Anywhere else: nothing chosen |
| Own empty tile chosen [phone](interface/build-phone.png) [desktop](interface/build-desktop.png) | up to three columns | column: bought, it stands there at once. While one is pressed or under the pointer its ghost stands on the tile, tones "out" |
| Base chosen, too dear [phone](interface/dear-phone.png) [desktop](interface/dear-desktop.png) | the same columns | column: chosen, the tiles it may stand on get rings. A ring: bought, and a unit is chosen at once. Too dear: the column shakes, nothing else |
| A purchase leaves a unit dark [phone](interface/dark-phone.png) [desktop](interface/dark-desktop.png) | broken energy on the tag, `dark` over each unit that will go | still allowed |
| Nothing left to do [phone](interface/done-phone.png) [desktop](interface/done-desktop.png) | End is `up`, with ring and light, no number | End |
| The goal is met [phone](interface/goal-phone.png) [desktop](interface/goal-desktop.png) | End 10 above `up`, tag "Win". Own land lights up | End: win |
| The rival's turn [phone](interface/rival-phone.png) [desktop](interface/rival-desktop.png) | an edge 4 wide in his colour, stones along his way, the tile he took. All columns and pause are away. His stones in the bar stand up | faster. Drag: the camera stops following |
| Something was lost [phone](interface/lost-phone.png) [desktop](interface/lost-desktop.png) | up to three columns: units, land, base moved. The tag shows `rubble`, as it lies on the planet, and how many: no minus, no sign of ore, so it is no price. Lost land is a bare top with the big `rubble` in shade. Base moved: only how many | column: the planet turns there. Away with the first own action |
| Win [phone](interface/win-phone.png) [desktop](interface/win-desktop.png) | a valley of columns with light, play in the middle | play: the next level. After 23: levels |
| Loss [phone](interface/loss-phone.png) [desktop](interface/loss-desktop.png) | again. From level 10 also again with 5 more ore | the level starts at once |
| Pause [phone](interface/pause-phone.png) [desktop](interface/pause-desktop.png) | levels, again, sound, motion, speed of the rival, play | sound and motion: on is `up`, off is 14 lower and dark, signs `sound-off`, `motion-off`. Rival: `fast-1` to `fast-3`, 0, 7 and 14 above the lowest |
| Level 1 [phone](interface/level-1-phone.png) [desktop](interface/level-1-desktop.png) | goal, undo, end, one line. No store, no other column | as above |
| Level 2 [phone](interface/level-2-phone.png) [desktop](interface/level-2-desktop.png) | also ore and the unit. Prices without the change a turn: energy is not known yet | as above |
| Level 5 [phone](interface/level-5-phone.png) [desktop](interface/level-5-desktop.png) | also energy and panels, here at its second turn | as above |
| Level 11 [phone](interface/level-11-phone.png) [desktop](interface/level-11-desktop.png) | the banner and the three signs of End from the first moment, as in the levels after it | as above |
| Goal of income [phone](interface/income-phone.png) [desktop](interface/income-desktop.png) | plates instead of the bar of land | as above |
| The way to the skills [phone](interface/skills-column-phone.png) [desktop](interface/skills-column-desktop.png), nothing to pay with [phone](interface/skills-column-low-phone.png) [desktop](interface/skills-column-low-desktop.png) | nothing chosen, in a level with skills: `skills` in place 2. `up` with the price of the cheapest skill that can be learnt. Else `down`, its tones stay, the tag is off | column: the skills, also when it is `down` |
| Skills [phone](interface/skills-phone.png) [desktop](interface/skills-desktop.png), too dear [phone](interface/skills-dear-phone.png) [desktop](interface/skills-dear-desktop.png), three learnt [phone](interface/skills-learnt-phone.png) [desktop](interface/skills-learnt-desktop.png), skill missing [phone](interface/skills-closed-phone.png) [desktop](interface/skills-closed-desktop.png) | goal, store, pause. The planet shows in the tones "out" where the skill in hand counts, the pictures do not: Guard the rank an own tile would ask for, Crossing stones on the far shores, Again the lamp over units that are done, Harvest and Deep drill `ore` over spires in reach and over drills. Nine pipes. No undo, no end | drag or tap: the pipe seen under the finger is in hand, slim or wide. The one in hand: learnt, if it can be. Too dear or skill missing: it shakes. The planet: back to the turn, where undo stands |
| A unit that is done, chosen [phone](interface/again-phone.png) [desktop](interface/again-desktop.png), too dear [phone](interface/again-dear-phone.png) [desktop](interface/again-dear-desktop.png) | with the skill Again: `twice` in place 1, the tag shows energy, the broken one if a unit goes dark for it. Rank up in 2 is dark until the unit may move | column: the unit is ready again. Too dear: `down`, dark, the tag off |

- Tag of End: units that can act and `ready`, a unit under its stone of light. No unit left but a base can buy: the sign of ore. A unit goes dark next turn: the broken energy instead of either.
- End rises by up to 10 while units are done, to `up` when none is left.
- The line of a level stands in the places 1 to 3 until the first tap that does something. It comes back after 8 s without a tap or two wrong taps, if the places are free. Pause shows it always, below the name.
- Pause on a picture narrower than 312: two rows. Sound, motion and rival stand behind, 84 higher; levels at x = 0, again at 78.
- A tap counts on a column from 8 above its top down to the lower edge. On pause: 44 × 44 CSS pixels.
- Keys: Esc pause, Space end, Backspace undo, arrows turn the planet, Tab goes through tiles with a sign, a ring or a stone, then through columns, Enter taps. Level 3 is won so in a test. On the skills: Tab goes through the pipes, Enter learns, Esc goes back.

## Motion

Only whole pixels, no blur, no fade. 12 pictures a second for what lives, up to 60 for what answers a finger. Three were tried in a browser at 60: [rise](interface/motion-rise.png), 16, 50, 83, 116, 150 and 220 ms; [levels](interface/motion-levels.png), every third picture; [win](interface/motion-win.png), every 120 ms.

| What | How | Function |
|---|---|---|
| A column comes | from below the edge in 160 ms, fast first: `1 − (1 − t)³`. The next one 30 ms later, from the left | `rise` |
| A column goes | 120 ms, slow first: `1 − t²`, all together | `sink` |
| Between `down` and `up` | the same two | |
| Pressed | 4 lower with the next picture, back in 60 ms | |
| Too dear and tapped | to the side by 2, −2, 2, −2, 1, −1, 40 ms each | `shake` |
| Lamp, ore, target | 1, 2, 2, 1 pixels up, then 7 pictures still: once a second. Tile × 5 pictures apart, so they do not hop together. The unit under a lamp shows its second pose while the lamp is up | `hop` |
| `dark` | away in pictures 3 and 5 of 12 | |
| Levels under a finger | a column wants `bottom + 22 + 13·n + 40·bell` upright, `bottom + 12 + 7·n + 18·bell` lying; n is the size of the planet, `bell = exp(−((i − level)/1.4)²)`. Each picture takes a third of the way that is left: there after about 10 | `heights`, `follow` |
| Skills | the columns sink, then the pipes rise, 30 ms apart from the left. Back: the other way | `sink`, `rise` |
| A pipe comes into hand | it is 52 wide and 14 higher with the next picture, the others move aside at once | |
| Learnt | light climbs in the pipe, 400 ms. When it is at the top the ring goes and the tag sinks, 120 ms. Left alone, its sign takes the side's light | `climb`, `sink` |
| Nothing left to do | End rises, then light climbs in it, 400 ms, then the ring. Nothing else on the screen moves | `climb` |
| The goal is met | the realm flashes ring by ring from the base, 83 ms each: its snow takes the side's colour. Again every 2 s | |
| Win | columns rise from both ends to the middle. Light climbs in each, 400 ms, the next 80 ms later. A tap skips it | `climb` |
| Harvest | after the walk `ore` hops once over the cleared tile, and the store counts up with it | `hop` |
| Crossing | the unit goes over the water in an arc, as a base that moves | |
| The rival moves | his edge grows 1 a picture. Stones of the way 25 ms each, the walk 500 ms, the tile flashes 166 ms. A move takes 900 ms, less if his turn would take more than 8 s. Faster: a third | |
| Title | the letters rise 160 ms, 50 ms apart | `rise` |
| Screens | one sinks, the other rises. The planet stays | |

**Less motion**, by the setting or the system: nothing hops, flickers or climbs, columns stand at once in their place, the camera jumps, the way of the rival lies there whole for 600 ms. The levels still follow the finger, at once.

## Words

Everything the game writes. Numbers, signs and shapes do the rest.

| Where | Words |
|---|---|
| Title | KRATERON |
| Names, level 1 to 17: places with columns of rock | Stolpen, Garni, Fingal, Hirtstein, Hofsos, Detunata, Penghu, Genbudo, Causeway, Boyabat, Huasca, Svartifoss, Postpile, Aldeyjar, Sheepeater, Postpile (the map of 13 again), Jusangjeolli |
| Names, level 18 to 23 | Panska, Tojinbo, Studlagil, Takachiho, Alcantara, Reynisfjara |
| End, the goal is met | Win |
| Win, loss | {name} is yours, {name} is yellow, {name} is green, {name} is blue. Wider than w − 20: the name in a line of its own |
| Pause | Sound, Motion, Rival |
| Levels 1 to 11 | the `line` of each level in `crates/rules/levels/campaign.txt` |
| Levels 12 to 17 | Hold 60% of the land. Three turns. |
| Levels 18 to 23 | the `line` of each level, as for 1 to 11. It comes only as help: the way to the skills stands in its place. So on a free planet, with the line of 12 to 17 |
| Spoken for people who do not see, never drawn | Undo, End turn, Pause, Play, Again, Levels, Unit, Rank up, Panels, Drill, Ore, Energy, Unit lost, Land lost, Base moved, Skills, Learn, Rank 2, Rank 3, Guard, Crossing, Move again, Harvest, Deep drill, Free play, Size, Rivals, Sharp, Number, Another planet, Back |
| Spoken, tiles | land, base, panels, drill, spires, unit, rank 1 to 3; free, yours, yellow, green, blue; can move, can build, can be taken, goes dark, needs rank 2, lost, without energy, takes 1 energy, chosen |
| Spoken, pipes | learnt, can be learnt, too dear, needs the skill before; yellow has it, green has it, blue has it |
| Spoken, news | Turn 3; Turn of blue; blue: 7 land, 2 units; lost 1 unit; Goal: 5 of 12 land; End turn wins |

Numbers of the store and the prices: big on a phone, else small. Heads: always big. Lines: always small. Contrast: night on glacier 6 to 1, snow on glacier 3 to 1, so snow only for numbers of the store.

## Not allowed

- A ninth colour, a tone between two, a half pixel, a sprite blown up to double size. Two sizes are drawn, no third.
- The side's colour on anything that is not this side's: no red warning, no green "ok".
- A button that is not a column, but for pause. A window, a list, a card with a frame, a scroll bar, a spinner.
- A question before an action. Undo is there.
- A word where a sign stands, a number nobody can act on, statistics at the end.
- A sign for something the level has not taught.
- Two things that call at once: when End burns, all else is still.
- A white column before white land without the line of sky around it.
