# The interface

**The idea: keys on the sky.** Planet and space fill the screen, no panel lies behind anything. The next step is a star on its word, all else that can be done is a hexagon. A key is there only while it can be used. Words stand on a plate above the keys, and only when there is something to say.

Every screen has keys.

Planet and interface are one picture on one grid of pixels. The pictures lie in `docs/interface`, three times as large as they are. All drawings are text files: `crates/kit/sprites/README.md`. Where text and picture disagree, the picture wins.

The game paints them itself: `cargo x look all phone`, `cargo x look all desktop`, then copy from `.look` what has a picture here, saved with its palette: 15 KB, not 650. `unit` as `match`, `space-sun` as `map`, `map` as `hole`, `space-hard` as `map-planet`, `space-galaxies` as `map-galaxies`.

All numbers here are pixels of the picture, unless they say otherwise. Names in code marks are signs, functions of `crates/kit` and scenes.

## The size of a pixel

`W`, `H`: the screen in its own pixels, `dpr` of them to a CSS pixel.

- `k`: so many screen pixels to a pixel of the picture, as many as the screens allow, at least 1.
  - Higher than wide: `min(floor(W / 260), floor(H / 370))`. So five keys fit side by side, and the skills with their plate.
  - Else: `min(floor(sqrt(W·H / 140000)), floor(W / 260))`. So there are about 140,000 pixels, and the store stands beside the goal.
- The picture is `ceil(W/k) × ceil(H/k)` and hangs on the lower left corner.
- **Upright**: higher than wide. **Big** letters and signs: upright, and a pixel is smaller than 2 CSS pixels. Else small.

| Screen | k | Picture |
|---|---|---|
| Phone 390 × 844, dpr 2 | 3 | 260 × 563 |
| Phone 390 × 844, dpr 3 | 4 | 293 × 633 |
| Window 585 × 745, dpr 2 | 4 | 293 × 373 |
| Window 768 × 1024, dpr 2 | 5 | 308 × 410 |
| Window 768 × 1024, dpr 1 | 2 | 384 × 512 |
| Tablet 820 × 1180, dpr 2 | 6 | 274 × 394 |
| Window 1100 × 800, dpr 1 | 2 | 550 × 400 |
| Desktop 1440 × 900 | 3 | 480 × 300 |
| Desktop 1920 × 1080 | 3 | 640 × 360 |

- **Low**: upright, and less than 430 pixels between what the device covers. The sky of the skills is smaller, its scene is 68 wide.

## Zones

`top`, `bottom`: what the device covers, rounded up to pixels. Phone 390: 32 and 23. Desktop: 0.

| Zone | Upright | Lying |
|---|---|---|
| Store, on the left | x = 10, y = top + 9 | x = 10, y = 7 |
| Bar of land | around the planet, below | the same |
| Pause, on the right | ends 10 before the edge, beside the store | the same |
| The star: End turn, and the main key of every screen | in the middle, 30 free below its word, which begins at h − 48 | its middle 54 from the right edge, 27 free below its word, which begins at h − 36 |
| Beside the star: Close or Undo, Back, Second visit | middle at 34, h − 62. A second one as far from the right edge | in a match middle at w − 54, h − 196. Elsewhere above the star, at h − 106, the second one 60 higher |
| Row: units, bases, Skills | middle at h − 120, 5 between two, bending down a little to both sides. Six at most | on an arc around the lower right corner. Five at most |
| Row: what can be bought | middle at h − 124, else the same. In a low window a single one stands at the right of the star, middle at w − 31, h − 62: above the star it would push the plate over the planet | the same |
| Comb: settings, figures | above the star, 56 from middle to middle, two rows 66 apart where there are more than four | in pairs above the star, 54 apart, the last one alone. Where keys stand above the star: at their left |
| Plate | in the middle, 8 above the highest of these keys, 28 narrower than the picture at most | in a match in the lower left corner, 12 from both edges, at most 128 wide. Elsewhere 8 below the upper edge, 34 from the right one, at most 142 wide |
| Win, while the goal is met | a star of eight wide points, 30 from its middle to a point, flag and word in it: in the middle, top + 64. In a low window beside the planet, middle at w − 40 | the same, 38, middle at 62, 112 |
| Lesson, in the place of the plate, [phone](interface/lesson-phone.png), [desktop](interface/lesson-desktop.png) | the form of the plate, 12 free on all sides. The scene at the left, 72 wide and as high as the words. In a low window without it. Before the first tap of a turn the planet turns so that the unit or base it begins with stands above it | in the lower left corner, 112 wide. The scene above the words, 54 high, lower on a phone. While Win is there it waits |
| Who speaks | behind a white sheet from edge to edge: as high as its words, three rows at least, 152 and 23 a row. The figure, 208 × 256, begins 226 above the sheet, but at least 30 below the upper edge, and stands 10 over the side of the screen | the sheet is 107 high, the figure stands at the very side, 30 below the upper edge |
| Planet | its middle is the middle of what is free from top + 88 to h − 190. Where that is less than the screen is wide, up to top + 54 and down to the row, so that it stays large. In a low window 24 higher: its bar stands between stock and pause, and the plate leaves the own land free | the middle of the picture, from 34 to 4 above the lower edge. On a screen nearly as high as wide smaller, for the arc of the keys |

- **Close stands where Undo does.** Close while something is chosen, a rival's unit too: it lets go of it and of the key in hand, nothing else. Undo only while nothing is chosen. So who presses there twice out of habit takes nothing back: Undo waits its 600 ms.
- **Undo moves no key.** Tower, panels and drill always come in this order.
- **The next step is the star**, on every screen. What bar covers the lower edge by more than 28 lifts all keys.
- A finger presses the shape with its word, 44 points at least. Where a pixel is a point, the keys of a row stand farther apart for it.
- While somebody speaks there is no bar, store or key, only the pause and Skip, the sign `twice`, which ends 44 before the right edge.
- Drawn in this order: planet, signs over it, goal and store, plate, keys, the ring, the rival's edge.

## Parts

**Long words.** Other languages are up to a third wider. A word gets more room first, then a second row, and a shorter word is the last way. **Under a key or in it a word is never broken inside**, in no language: a second row starts only between two words. A row holds as many keys as whole words fit, else there are two rows with half of them, and a key beside the star moves in until its word ends 4 before the edge. Letters never get smaller, and in English nothing moves. The word of a hexagon has the width up to 4 before the edge of the screen, 60 upright, or its place in a comb; its second row stands 12 below the first. The name on a plate has a second row where it is too wide, in English too, on a desktop. Names of skills break where two come nearer than 4 or reach an edge, names on the map where they would leave the screen or lie on something. In a sentence a long word breaks where its language says so: `docs/words.md`.

**Key**, `Key` in `crates/kit/src/key.rs`: the next step is a star, all else that can be done is a hexagon, as the tiles are. Scene `keys`.

**Star**: four long points, a rim of night a quarter wider. It stands on its word, 4 above it: the word never moves, the star grows upwards. From its middle to a point 14, up to 17 with all that is done in this turn. Nothing left to do: 17, it beats by 1.4, five times in four seconds, and a smaller star shines behind it. Lying .8 of all that. The word is big upright, small lying and where it would come nearer than 6 to the keys beside it, night by day and snow by night, and snow with a line of night where a dark part of the planet lies behind it. Lying, a word that would leave the screen moves in with its star, 6 before the edge.

| Hexagon | From its middle to a point | What is in it |
|---|---|---|
| Beside the star, in a comb | 23, lying 19 | the sign, the word 3 below it |
| A unit or a base in the row | 25. 21 where there are more than five, lying more than four | the sign of its rank, or the base. With several bases the ore of its base below the sign, scene `bases` |
| What can be bought | 32 | sign, word and price, one below the other. A price is ore, that of Move again is energy |

| State | Looks like |
|---|---|
| Can be used | shade, sign and word in snow, the border night, on the night glacier |
| A hexagon that is asked for, and what leads to a lesson | snow, sign and word in night |
| Too dear, or off | night, sign and word in glacier. It keeps its price. A tap shakes it, the plate says what is missing |
| Pressed, or it waits for its tile | the border is snow, a tenth smaller. Let go it swings back in .45 s |
| The pointer or the keyboard is on it | the border is snow. A star is 2 larger |

- **One border, one pixel thick**, `shape::trace`: a pixel is border if one of the four beside it lies outside. So no step of a curve is two pixels thick.
- Before, next and speed are triangles, 11 from the middle of their key to each corner, lying 7.
- A key takes no finger before it has stood there for 300 ms, End turn, Undo, Win and what costs ore for 600: who taps on through a talk, or taps twice, presses nothing unseen.
- In the row of a match a key keeps its place until the turn ends. What is done leaves its place free.
- Easier has the ore it adds: `+5`.

**Plate**: snow with a line of night around it, its corners cut by 3, never a shadow. As wide as its words, 12 free on all four sides. It carries words, never a button.

**The plate with words**: the name of what is chosen, at its right what a thing changes a turn, and below it one line. It comes and goes with the choice, at once. A tap that does nothing gets one too, for 3 s or until the next tap. Nothing to say: no plate.

**Who speaks**, [phone](interface/talk-phone.png), [desktop](interface/talk-desktop.png): the ring, or figures of the story, one message at a time.

- **A white sheet**, a line of night on top. The name small in shade, at 16, 14 below its edge. The words in big letters, night, 23 a row, up to 28 where a mark would touch the tail above it. Lying, and upright where the screen is lower than 430, more than three rows are small letters.
- **The star** goes on: Next, with the last message Play. It is night, for it stands on white, and it beats. A tap anywhere does the same: first all letters, then the next message.
- **Skip**, the sign `twice`: all that is said now counts as heard. Not with the last message.
- **Who comes first stands at the left**, who answers at the right and looks to the left. A third one takes the place of the one who spoke longer ago. A new one comes in from his side, .28 s, fast first, then the letters come, and the wave swings with them. Who does not speak is not there.
- **What one sees through a figure is sky**, never the planet: gaps in it have the tone of the sky, and a line of sky 2 wide runs around it and around its wave. At the end of a match the sky is night, and a line of shade runs along what is dark in him, or his neck would be lost.
- The planet turns with each message, by the least that brings what it speaks of whole into the free part, above the sheet and beside the figure. That is what the line names, `play.md`, else with the last words of the ring the unit or base they are about. Who only tells the story turns nothing, and after an own move nothing turns but for the tile just claimed. All is said, or a tap on the board has sent them away: it turns back.
- A figure without a drawing: the sheet alone.

**Skills**, at the [start](interface/skills-first-phone.png), in the [middle](interface/skills-phone.png), on a [desktop](interface/skills-desktop.png), [all learnt](interface/skills-all-phone.png): trails of stars. The planet of the match stands in the distance, half behind the left edge: a plain ball, its lands areas in the colours of their sides, without buildings and units. Each of the seven chains is the trail of one star around it, one outside the other, and its skills are hexagons on it: the first one the lowest.

| State | Face | Sign | Border |
|---|---|---|---|
| Learnt | snow | night | snow |
| Can be learnt | shade | snow | snow |
| Too dear | night, `ore` at its lower right | glacier | glacier |
| The one before is missing | night | shade | shade |
| Not found | night | `guide`, the question mark, shade | shade |

- **Nothing large moves and nothing turns**: it makes people sick. Only the star that falls and the light on its trail move.
- The one in hand is 2 larger, with a line of snow around it. Its name stands on the plate, the others have none.
- A trail is dots of shade, that of the one in hand a whole line of glacier. Learnt: a line of snow, 3 wide, from below up to it. The night behind has the short trails of 170 other stars, shade.
- Hexagons have radius 10 to 15, small signs. The middle skills stand near the height of the planet, the first and the last ones as far below and above it as there is room. The three rows open like a fan, each in the same zigzag: one trail 0.7 of a radius down, the next as much up. The planet has radius 24 to 40, and from it to the hexagons of the first trail 20 are free.
- **Opening**: the planet of the match grows smaller and flies to its place, 650 ms, and night spreads from it. From one and a half times its last size on it is the plain ball, turned as it was. From 400 ms on the trails run out from it, each next one 60 ms later, in 440 ms each, and each skill is there as its trail comes to it. Head, plate and keys stand there when the planet has arrived. All stands after 1.2 s. Only the planet flies, no trail moves from its place. Back: the same way round, 700 ms. A tap skips it. Less motion: at once.
- **What the rivals have learnt**: beside the own trail, 4 outside it, theirs runs in their colour, 2 wide, as far as they got, and 3 farther out that of the next one. Where it ends stands their stone, `stones`: 7 × 9, a line of night around the colour, the cuts of the side across. The last row of the plate has the stones of those that have the skill in hand, and words: `Blue has it.`, of several `They have it.`
- One plate: a small real scene that plays what the skill does in three steps and begins again, upright at the left of the words, lying above them. Its name, one line in shade, in night the price and why it cannot be learnt now: `You have 7.` `Learn Harvest first.` `Win {name} to get it.` Or `Learnt.` The price stands there only when ore is all it asks for, and the reason behind it where there is room. Last the rivals that have it. The sky never moves with it.
- **Learnt**: a star falls onto the planet from the upper right, 520 ms. A small ring, then light runs along the trail to the skill. It turns white at 880 ms, and at 1120 ms what it opens turns too, each with a small ring. The ore is paid when the star hits. A tap ends it and does nothing else. Less motion: at once.
- Keys: the star is Learn, only while the one in hand can be learnt. Back is the hexagon beside it. Learn stands where End turn did: it takes no tap for the first 300 ms.
- **Signs of the skills**, small and big: `skills`, the key that leads here, branches, 2 pixels of nothing at its right so that it looks centred, `crossing`, `twice`, `harvest`, `deep`, `tower`, `high-tower`, `key-rank-2`, `key-rank-3`, ink, and for those of 2.0 `gate`, `walk`, `ram`, `landing`, `bright`, `ember`, `gardener`, `salvage`, `barter`, `callup`; `panels`, `drill` for the other two things of 1.0. The skill Again has the sign `twice`: `again` is the sign for playing a level again.
- **Signs of the settings**, small and big: `language`, 文 and A as everybody knows them; `settings`, a wheel with eight teeth; `talk`, a speech bubble; `talk-once`, the bubble with a 1 cut out; `anew`, two triangles that point left.

**Map**: one space, seen from three distances. Pictures: [galaxy](interface/map-galaxies-phone.png), [sun](interface/map-phone.png), [planet](interface/map-planet-phone.png), on a desktop [galaxy](interface/map-galaxies-desktop.png), [sun](interface/map-desktop.png), [planet](interface/map-planet-desktop.png). `crates/game/src/space.rs` holds the places, `map.rs` the rest.

| Where | What is seen | Keys: the hexagons, then the star |
|---|---|---|
| Galaxy | its suns, those opened later farther on, upright from below to above, lying from left to right. Name, `2 of 4`, or `Win Tuff` while it is closed. Free play, a sun of its own, and Weekly planet, alone on its way. Once there is another galaxy: dots, and arrows where the way leads off the screen | The solar system that was seen last, if it is open. From a complete galaxy the next one. None back: one swipes |
| Sun | its planets on their orbits, each with name and best score. Four corners around the one that comes next | Galaxy. The name of that planet, none once all are won |
| Planet | large, it turns, a finger turns it. No other planet is drawn there: in a low window they would lie behind the words. Name, coins, best score, what waits there or, once it is won, a line of who lives there, the plate of what it gives | Back, Second visit at the right once it is won: a planet with a flag, `visit`. Play once it is open |

- **An open solar system has the twelve colours of its first planet**, and all that stands over it: names, plate, keys, coins, pause. Where its planets differ, one that is near has its own, `Space::approached`. A galaxy, Free play and the weekly planet have those of ice, or of the planet that is near. A galaxy of the open sky has those of its first solar system, so two of them differ at a glance. They change at once, in the middle of the flight between galaxy and sun, `Space::opened`.
- The ground is night with 150 stars. Some blink, they move a twentieth of what is near.
- **The galaxies follow one another** on one way, upright from below to above, lying from left to right, each a whole screen behind the one before. There is no screen with all of them. The next one does not exist for the player before the last solar system of this one is won: no key, no name, no arrow. Then one smooth way runs from the last sun of this one to the first sun of the next, off the one screen and onto the other, glacier.
- **Each galaxy has a form of its own**, `FORMS` in `space.rs`: Home lies as its solar systems open. Lost things is a ring around nothing. Swapped houses has two arms, each the other one turned round. Far out is a way that winds from side to side. Behind them the three forms come again, every other three mirrored, and between the suns stand stars without a map. Lying all of it lies on its side. A galaxy of fewer suns leaves out places between the first and the last. The lines in a galaxy are straight and make its form, they do not say what opens what: the words below a closed sun do.
- **A swipe leads from one galaxy to the next**, and back: all goes with the finger, from 24 pixels on the other one comes, else it goes back, 450 ms, quick first and slow at the end. Where nothing comes it gives way a quarter. What goes out of sight goes behind the plate. The wheel, a trackpad and the arrows behind the last thing do the same. A key leads only on, the star of a complete galaxy: there is none back, but a screen reader has that way by name. Free play and Weekly planet stand in each galaxy and are the same, and Back leads to the galaxy they were opened from. After the win that opens a galaxy the map shows this one and then moves over by itself, once, 1.5 s.
- **One sees that it can be swiped.** A dot for each galaxy there is, nine at most, upright at the right edge with the first one lowest, lying below the plate: where one is snow, 3, the others glacier, 2. Where the way leaves the screen an arrow of snow steps towards the edge, 4 steps, 10 in 4 seconds. The plate says `Swipe to other galaxies.` Until somebody has swiped once, on any of his devices, all goes 22 pixels towards the next galaxy and back after a second at rest, 0.9 s, every 3.5 s. `heard swiped`. Less motion: all stands still.
- In the middle of a solar system, `draw_star` in `space.rs`, all in flat tones. Smaller where the inner orbit leaves less room: no orbit lies in its rings.
  - A sun: bands of snow, glacier and shade that flow slowly around its middle, two flat rings, 1.2 and 1.5 of its radius. Tuff 15, Amber 17, Granite 21. Galena has two, 10 and 7.5, that circle each other in 25 s.
  - A black hole: Obsidian 16, Flint 15. Night in the middle, a line of snow, waves of light up to twice its radius, five thin rings of dashes that turn at different speeds up to 2.6. Below a radius of 5 a ring of snow. Its inner orbit lies farther out.
  - Less motion: all of it stands still.
- An orbit for each step of a solar system: the entrance inside, planets in any order on one orbit, the final one outside. Once around in 150 s, all together, so nobody meets. Closed: dots.
- A planet beside its sun: the ball, every tile a spot in the colour of its side, water and bases night, as it stood at the win with the best score, else as it begins. Radius 10 and its size, lying 8. It turns and lingers where its land is. Closed: a ball of shade. The final one has a ring, 6 outside the ball.
- Names stand above a planet in the upper half and below it in the lower half, upright in two rows where they are wider than 60. No name lies over another one, a planet or a sun: a test goes once around.
- A line leads from a solar system to each one it helps to open: dashes of glacier once it is won, else dots of shade.
- A planet that is near has a radius of about a third of the width, less where the height has no room. Its name in big letters below, then its coins: `coin` or `coin-none`, the last one is that of hard, then its card. A card stands in its two rows. Where one of them has no room all of it runs on as one text, in rows as even as its words allow, and no word stands alone in the last one. Japanese and Chinese rows end with a part of a sentence, if that takes no more rows.
- The name of a solar system or a galaxy, and how much of it is won stand on a plate above the keys, lying at the upper right, never over an orbit.
- **Favours**, [phone](interface/map-favours-phone.png): a hexagon of 14 with the sign `talk` and no word hangs on a corner of that plate, upright the upper left, lying the lower right: there stands no word of the plate, no name and no dot. It is there as long as somebody asks for something, on the screen of a galaxy and of a sun. A dot of snow at its outer upper side: one is done. Scenes `map-favours`, `galaxy-favours`.
- What waits on a planet stands in words of glacier straight on the night, below its coins. On a low upright screen name, coins and words stand at the right of the planet.
- **What one gets lies on a plate**, 12 before the edges above the star, lying 156 wide at the left of the keys. The thing looks out of a hexagon, radius 30: shade and `The prize`, once it is won glacier and `You have`. A skill without a drawing of its own shows its sign in the middle, snow, once it is won night. Its name, one line. It grows upwards, and upright name, coins and card stand so much higher. A skill has a hexagon with `guide` in the corner: a tap on the plate opens its page in the guide, Back comes back to the planet.
- A closed solar system shakes when it is tapped, and says what opens it. A closed planet comes near too: a plate says `Closed` and what opens it, in place of its words and coins.

**The end**, [won](interface/win-phone.png), [lost](interface/loss-phone.png): space with stars, the planet as it is now, before it a receipt. Lines of the story are said first, then the receipt is printed and the keys stand there.
- Planet: it goes out to the whole one with north up and turns by itself, 3 degrees a second where its land is, 25 on the other side. From the first touch on it is in the hand of the player, as in a match: what was turned stays so. Lying it stands at the right as long as somebody speaks, then it goes to the left.
- Receipt: snow, its upper edge torn, 3 of 6 pixels. Upright 12 from both edges, 12 above the keys, a line of shade under it. It reaches up to the planet, 14 below its air: planet and gaps grow with the room. Little to print: the paper stays short and the planet comes down to it. Much: the gaps get smaller, then the planet, to a radius of 58 at least. Only in a very low window the paper goes over the foot of the planet. Lying 216 wide, more only for a longer name or where it would be higher than the screen, 10 left of the keys, down to the edge of the screen. 16 from every edge to what is printed.
- One column, from above: the name in big letters. Won: turns, units, bases with what they took from 100. A line. The score in big figures. Each thing with its sign, in night: the coin with how many there are, what the planet gives, the solar system that opens, `galaxy`, one sentence what is worth more. Lost: why, and what to do better.
- The row with a skill the planet gives has a small hexagon with `guide`: a tap on the row opens its page in the guide, Back comes back to the printed receipt.
- Rows of one thing are 14 apart, two things 8 to 24, lying 8 to 13. Never smaller letters.
- **After the last planet of the game**, [the last picture](interface/last-phone.png): with the line that says it all lights go on, from the base of the player outwards, a ring of tiles every 0.16 s, each with a note. All land is his, a drill, a tower, panels and a high tower stand around each base, and a squad on every tile that is left, all in the last look. All said, the planet goes to its place on the title, the trails run as there, the name falls down. Nothing else stands there but a star, `Next`. A tap anywhere leads to the receipt, a drag turns the planet. `crates/game/src/play/everybody.rs`, scenes `win-lights` and `win-everybody`.

**Goal**, two kinds:
- **Land**: a piece of a true circle around the planet, 21 outside the edge of its air, 6 thick, 126 degrees long, at every zoom. Near, it may leave the screen. `Bar` in `crates/kit/src/bar.rs`.
  - It is a part of the sky: planet, buildings, units and signs stand before it. A line of one pixel around it, night by day, shade by night.
  - Own land from the left, that of the rivals from the right, what is free in snow between them. More than two sides: each has its cuts, lines along the bar. In fog only what the player knows of the rivals. Land he never saw is an open part between the free land and theirs: the border runs on, the sky is seen through it.
  - The goal is one line across it, 5 wide, 9 out of its middle to both sides, with a border of night: snow until the player has enough, then in his colour. A rival who has enough has a line of his own in his colour, counted from the end of his land. Is it all land, the line stands at the end.
  - A tap on the bar says the goal in words, and how many turns it has to be held: no number, no lamp, no flag at it.
- **Income**, `income`: the same bar. It fills up from the left with what comes in each turn, the line stands at its end.

**Store**, `store`: ore, then energy. Small letters: stock in night, next turn in shade, nothing if it brings nothing. If the energy will not do, its sign is the broken one. It is that of the chosen realm. Nothing chosen: of the only realm; with several realms it is not there.

**Signs over tiles**, 3 above the highest pixel of what stands there:

| Sign | Means | Moves |
|---|---|---|
| `lamp`, a stone of the side's light | this unit can do something useful | hops |
| `ore` over a base | this base can buy something useful | hops |
| `rank-1` to `rank-3` | in the small scenes a rank: the head of a squad, a disc in the side's colour with one, two or three lines. On keys, `key-rank-1` to `key-rank-3`, it is of one tone and the lines are cut out. Two lines never stand without the disc: that is the pause. | no |
| `need-2`, `need-3` | over a tile the chosen unit gets to and cannot enter: a lock of night with an edge of snow, and on it the two or three lines of the rank it needs. No head and no side's colour: that would be a unit | no |
| `target`, a ring with a dot and four marks | a tap takes something of the rival | hops |
| `link` | this claim joins two own realms | no |
| `dark` | this unit goes dark next turn | flickers |
| `rubble` | here something was lost | no |
| `energy-out` over a drill | it will stand still, for the energy does not last. Its own light is out, in a rival's turn too | flickers |
| `energy-out` over a high tower | it stops nothing: the player's own once the turn has ended, a rival's now | flickers |
| -1 and `energy` on night, as on a card | what spires on own land take each turn. Over those that grew since the last own turn, until the first own action, and over all of the realm of a chosen tile. Not while a base is chosen | no |

**Marks on the ground**, near and on the whole planet:

| Mark | Drawn as |
|---|---|
| Chosen: a unit, a base, an own tile, a tower | hexagon lines in the colour of the side leave the border and go inwards, thinner and thinner, a gap of a pixel or little more between them, none after about a quarter of the way to the middle. 2 pixels of the border always have the colour. One pixel beside a figure stays free |
| Where it can go | the tiles stay as they are, flat, edge to edge, with no line around them. The border of every realm is 2 wide instead of 1 and runs on over bright and dark tiles: inside the own one it is a walk, beyond it is new land. One line of glacier where two of them meet, their border where two sides meet. `target` over what a tap takes |
| Everywhere else | the whole tile one step darker, with all that stands on it: snow and frost turn steel, pale, glacier and steel turn shade, shade turns dusk, dusk night. The colours of the sides stay. Over a closed tile `need-2` or `need-3`. Can it go nowhere, nothing is dark |
| Under the pointer or a finger that is down, where it can go | a line within the border, a fifth of the way to the middle, and the stones of a rival's move along the way, tile by tile |
| Where a rival's chosen unit can go, what an own tower guards | the same as for an own unit, for the rival in his colour |
| The key that chooses it is under the finger or the pointer, the keyboard is on it | two thin rings of night |
| Tiles that a rival has just taken | their border 3 wide |
| Corners of white tiles | three ticks of glacier, 2.6 units long, where three tiles meet. Only near |

Tried and left out: tiles that stand up, each with its rim, for they did not hang together. Light around the squad. The whole tile in the side's colour. It hides what stands there and reads as own land already. A bold outline around all that can be reached: it lay on the border of the own land, and nobody saw which tiles were new. Borders of 1, too little to find the own land, and of 3, as bold as the chosen tile.

**Towers**: a strange thing and the frame in which its race holds it, "The six races". A tower has one light in the side's colour, a high tower two: around the thing or across it, seen from right above too. Nobody's has none, nor has the ghost of one that is not bought yet. From far away each is a few simple bodies at the same places, its light one line or spot: Basalt one black ring or two, the shell one round wall or two, the saucer one cut or two that cross, the keep and the fortress a spot or a spot in a line, the tether a ring of light around the ball or a line across it.

**Units** are squads of three figures, solids like the houses: `art/basalt/STYLE.md`, "Units". Their heads are discs of whole pixels, 12 wide or more, in the side's colour with a line for each rank. A line is a sixth to an eighth of the head wide, as much lies between two: a rank looks the same from far as from near. Who is done has a dark head with lines of light.

## The four sides without colour

A side has as many cuts as it has sides before it. The same everywhere.

| Side | Border on the planet, each edge of a tile | In the bar of land | The rival's edge of the screen |
|---|---|---|---|
| Red | whole | whole | not used, red is the player |
| Yellow | 1 cut, a quarter of the edge | 1 line of night along it | groups of 2 lines |
| Green | 2 cuts, a sixth each | 2 | 4 |
| Blue | 3 cuts, an eighth each | 3 | 6 |

Tried with all four in one colour on 54 tiles, n = 4: each can be told apart ([phone](interface/sides-phone.png), [desktop](interface/sides-desktop.png)). At n = 6 on a phone too: scene `sides`, all four in red. Someone who had not seen it before named all four. Hard there: to count 2 cuts from 3. Not tried: people who do not see the colours.

## The six races

Shape and tone say which race it is, colour only whose. A side can have the buildings of one race and the units of another: `Look` in `crates/planet/src/build/world.rs`. What a race means in the game: `docs/play.md`, "A race".

| Race | Base | Drill | Panels |
|---|---|---|---|
| Basalt | a heap of columns under snow | two or three small heaps | round discs in rows |
| White shell | a fan with dark slits | three low fins | curved ribs |
| Saucer | a large disc with a ring of light, a thin tower beside it | a small one | straight beds, a round basin |
| Stealth keep | a black folded body, light falls out of its gate | a low black one, three blocks beside it | rows of dark fins |
| Desert fortress | two pale steps with a cut of light between them | one low square around a dark court, a pool of light in it, a slim tower at a corner | a paved bed with channels |
| Tether | a ring with a line straight up | a small ring, a wall bends around it | waves and a cable |

| Race | Tower | High tower |
|---|---|---|
| Basalt | the Eye: two leaning rings around a lens, over a well of columns | a third ring |
| White shell | the Swirl: a wall that runs round once and ends in a blade, a ring of light in the ground | a second, higher wall in it |
| Saucer | the Block: a cube on one corner with a cut of light, in a round of low walls | two cuts that cross |
| Stealth keep | the Blade: pale, its point down, over a black plate with light in its well | longer, a second plate |
| Desert fortress | the Mirror: a black mesa upside down over a pale one, fire in its base | cut in two, a line of light round the fire |
| Tether | the Moon: a ball with light on its belt, held by three cables | half of a black shell with two edges of light round it, five blocks |

The models: `art/source/races/towers`.

Its squads, rank 1, 2, 3:

| Race | Who | 1 | 2 | 3 |
|---|---|---|---|---|
| Basalt | people in long coats | the coat | a white mantle, a spear | a tall shield |
| White shell | guards in one white skin | the gown | a wide collar, a bow | the gown split over dark legs, a dark breastplate |
| Saucer | machines without legs | a column | two low walls beside it | four walls that climb round it |
| Stealth keep | soldiers in dark plates | the jacket | pale shoulders, a blade on a pole | a pointed black shield |
| Desert fortress | slim people under wide cloth, a scarf in the wind | a short wrap | a cloak, a long gun | strips of it, two short blades |
| Tether | officers | the short jacket | a long coat, a cape, a rifle | slim armour, a heavy gun |

Each has a home planet in its own style. A match of the campaign stands on that of the first race in it that is not basalt, and so does its solar system on the map once it is open. Free play stands on ice, or on the one that is chosen in the store. Words, keys and plates take its tones too.

| Race | Its planet |
|---|---|
| White shell | one white skin around still, black water. A fine line runs beside each shore. A wood is a skin on edge that winds to its middle; a squad stands between its turns, or on them where they are close |
| Saucer monument | plain moss around still, black water, with five leaves in some bays. A wood is mushrooms: round caps close together, large dark ones and slim bells between them; a squad stands beside the caps |
| Stealth keep | each tile is one black plate, and what is between two of them glows darkly. The water is lava: large cold plates with black seams, rivers of heat between them, where the hottest runs and now and then a small plate melts. A wood is splinters of glass, half black, half lit; a squad stands between them. Frost is the hottest tone there, so houses take snow |
| Desert fortress | sand in long ridges that one wind has drawn, bright on one side. A dry sea: dark sand in winding dunes. A wood is one red rock in level layers, broken in straight lines; a squad stands on top of it |
| Tether | a green moor in a storm with rain. Streaks of long grass, big waves with foam, calm in the far north and south. A wood is trees that the wind has bent; a squad stands between the trunks. Waves, grass and crowns move in the same gusts, and stand still with less motion and after 30 seconds without an input |

How they look, and why: `art/source/home-planets/README.md`. Scenes: `home-shell`, `home-saucer`, `home-keep`, `home-fortress`, `home-tether`, and at four moments of the wind `home-tether-wind`.

- Every base, every drill and every tower shows the colour of its side from above, near and far.
- A field ends before the border of its land. The border stays in sight.
- A base is higher than the drill of its race.

Scenes: `races`, `races-far`, `races-sides`, `races-bare`, `races-mixed`, `races-mixed-far`, `fields`, `fields-far`, `towers-races`, `squads-races`, `squads-races-far`, and as strips of moments `squads-races-run`, `squads-races-strike`, `squads-races-wind`.

## Screens

Phone and desktop for each. Tablet: [turn](interface/turn-tablet.png).

| Screen | What is there | A tap |
|---|---|---|
| Title [phone](interface/title-phone.png) [desktop](interface/title-desktop.png) | night. The name in big letters, snow with a rim of night. Below it the planet that comes next, turning, and trails around it, slow, in snow, glacier and shade. After the last galaxy they are twice as many | star Play: that planet on the map. A tap anywhere else does the same. Guide at its left. **First start**: no keys. After 1.5 s, or a tap, the name goes, day comes from the planet and First steps stands there |
| Map [phone](interface/map-phone.png) [desktop](interface/map-desktop.png), [black hole](interface/hole-phone.png), scenes `map`, `map-first`, `map-galena`, `space-sun`, `map-flint`, `map-all`: one for each solar system, `space-planet`, `space-won`, `space-close`, `space-hard`, `map-closed`, `space-galaxies`, `galaxy-new`, `galaxy-done`, `galaxy-next`, `galaxy-third`, `galaxy-last`, the open sky: `sky`, `sky-second`, `sky-third`, `sky-sun-first`, `sky-sun`, `sky-planet`, `sky-won`, `space-gate`, `space-free-closed`, `week-map`, `week-map-used`, `week-closed`, `week` | coins, pause, and one of the three distances. From the title the next planet is near, after a match one flies out from its planet to the sun | a galaxy, a sun, a planet: one distance nearer. Galaxy, Back: one out. A swipe: another galaxy. Play: the match, and one that was left there goes on. Hard: the hard match. Free play: a flight to its planet, there its screen begins. Weekly planet: a flight to it, Leaderboards and Give up beside its star. The plate of a thing: its page in the guide. Drag on a planet that is near: it turns. During a flight: it is over |
| The ring speaks [phone](interface/talk-phone.png) [desktop](interface/talk-desktop.png) | Skip, pause, the planet where it looks. No key but the star, nothing hops | anywhere: first all letters, then the next message, after the last one the turn is there. Skip: the turn is there at once |
| Free play [phone](interface/free-phone.png) [desktop](interface/free-desktop.png), [three rivals](interface/free-three-phone.png), [the planet](interface/free-planet-phone.png), scenes `free`, `free-two`, `free-three`, `free-planet`, `free-fog`, `free-bought`, `free-closed`, `free-peoples` | open since The stolen base. The planet turns in space, its name in big letters above it, in a low window and lying beside it. Below it, or at its right, four tabs: Planet, and the three places against the player, yellow, green, blue. At a place sits its figure, 78 × 96 or 52 × 64, on a seat in the colour of its side, and talks: calm, thinking or angry, by how sharp it is. Behind a person stands a hexagon of that colour, nobody is an empty seat. A line runs around the open tab and the sheet below it, with two rows of four hexagons. A place: None, Person, AI, Units, Sharp 1 to 3, Buildings. The planet: Small, Middle, Large, New, Land 60%, once The lamp room is won Fog, white while it is on, and once the store has sold something for them Ground and Colours. White: chosen. Night: it does nothing now, or has to be won first. Units and Buildings are seen from very near: one unit without its head, and a base. The star is Play, Back at its left, Find at its right, lying above it | a tab: what belongs to it. A hexagon: chosen, or the next one. One that has to be won first shakes, and below the name stands which planet gives it. Drag, two fingers, wheel: turn the planet, nearer and farther, as in a match. A tap on it does nothing. Play: the match, day comes from the planet, and it turns to how the match opens. One that was left goes on, if nothing of it was changed: it is there again, as it stands. Back: the planet flies away, out to the galaxy |
| Number of a planet [phone](interface/free-number-phone.png) [desktop](interface/free-number-desktop.png), scene `free-number` | in place of the name the number of this planet, to tell it to somebody, and with the first digit those typed so far, a line for each that is missing. Below it what the next one is. Ten hexagons, 1 to 9 and 0, in two rows of five, 46 apart (lying 40), set off by half a one. Night: no number can go on with it, or a planet has to be won first. Back stays, Undo where Find was, once a digit stands there. No star until the number is whole | a digit: typed. With the seventh the planet comes, as many sit there as it says and as sharp. One that is not there yet: it shakes, and the line says which planet gives it. Undo: the last digit is gone. Back: to the planet that was there |
| Turn, nothing chosen [phone](interface/turn-phone.png) [desktop](interface/turn-desktop.png) | goal, store, pause. A key for each unit that can act, each base that can buy, and `Build` if only land can. End turn, and Undo if there is something to undo | a key: that is chosen, and the planet turns there if it is out of sight. A unit, a base, an own empty tile: chosen. The goal: said in words. Drag: turns the planet |
| Unit chosen [phone](interface/match-phone.png) [desktop](interface/match-desktop.png) | the chosen tile, where it can go, all else dark, locks, the plate, rank up with its price | a bright tile: goes there. Key: rank up. Guarded or too far: the plate says why. Anywhere else: nothing chosen |
| Own empty tile chosen [phone](interface/build-phone.png) [desktop](interface/build-desktop.png) | the plate, up to three keys: tower, panels, drill | key: bought, it stands there at once. While one is held or under the pointer its ghost stands on the tile, tones "out", and the plate says what it does |
| Own tower chosen | the plate, the tiles it guards bright, the key High tower | key: bought |
| Base chosen, too dear [phone](interface/dear-phone.png) [desktop](interface/dear-desktop.png) | the plate, bright tiles if there is ore, a rival's too where rank 1 gets in, `target` over his panels, scene `base-rival`, the key Unit | a bright tile: a unit is bought there, and it is chosen at once if it can still move. Key: it stays pressed. The base again: nothing chosen. Too dear: the key shakes, the plate says what is missing |
| A purchase leaves a unit dark [phone](interface/dark-phone.png) [desktop](interface/dark-desktop.png) | `dark` over each unit that will go, the plate says how many. Nothing chosen: the same | still allowed |
| Nothing left to do [phone](interface/done-phone.png) [desktop](interface/done-desktop.png) | End turn is white, the row is empty | End turn |
| The goal is met [phone](interface/goal-phone.png) [desktop](interface/goal-desktop.png) | the star of Win. It floats 2 up and down and is all that asks for a tap: the star of End turn stays where it is and does not beat. Own land lights up. The plate says so until the first own action, not again in this match: [two turns later](interface/goal-on-phone.png), [desktop](interface/goal-on-desktop.png) | Win: the match is won. End turn: plays on |
| The rival's turn [phone](interface/rival-phone.png) [desktop](interface/rival-desktop.png) | night with trails in his colour, scenes `rival-dusk`, `rival-two`. An edge 4 wide in his colour, stones along his way, the tile he took. The plate says that they move, the star is Faster, in his colour, and beats | Faster or the planet: faster. Drag: the camera stops following |
| Something was lost [phone](interface/lost-phone.png) [desktop](interface/lost-desktop.png) | the plate says all of it in one, `rubble` over each tile. Until the first tap a border 3 wide in the colour of who has it now, around each tile that was taken | a tile with `rubble`: the plate says what stood there and who took it. A choice has its own words, after Close the losses are back. Away with the first own action |
| Win [phone](interface/win-phone.png) [desktop](interface/win-desktop.png) | planet, receipt | the star is the next planet with its name, Map at its left, Second visit at its right, or Again once both coins are won. No planet is left: the star Map, Again at its left, Second visit at its right. In free play too, but there Next is at its right: another planet. The row with `guide`: its page. Anywhere while it is printed: all of it. The planet: turns |
| Loss [phone](interface/loss-phone.png) [desktop](interface/loss-desktop.png) | planet, receipt | the star Again, Map at its left, Easier with 5 more ore at its right. The match starts at once |
| The turn of the next person [phone](interface/people-next-phone.png) [desktop](interface/people-next-desktop.png), scene `people-next` | as every turn, in the colour of that side. The planet has turned to its land, the plate says whose turn it is until the first tap | as a turn |
| The end for several people [phone](interface/people-won-phone.png) [desktop](interface/people-won-desktop.png), scene `people-won` | planet, receipt: who has won, then each side with a hexagon of its colour, the winner first, then by land: its tiles, the units it lost | the star Again, Map at its left |
| Pause [phone](interface/pause-phone.png) [desktop](interface/pause-desktop.png) | the planet with its bar, in a low window smaller, so that no word of a key lies on it, and keys: Settings, sign `settings`, a wheel, Guide, Again, Map, and the star Play. The plate: name of the planet, what the goal is, how much of it there is | Settings: the settings. Play: the match goes on |
| Pause on the map [phone](interface/pause-map-phone.png) [desktop](interface/pause-map-desktop.png) | Settings, Guide and Logbook, on a phone with Game Center or Play Games above them Achievements and Leaderboards, [below](#the-week-achievements-leaderboards). No plate. The main key is Map | Map: back to the map |
| Test menu, scenes `test`, `test-systems`, `test-planets`, `test-talks` | only for a tester, `docs/play.md`, "The test menu". Its key in both pauses has the sign `lamp`. Night with its stars, the name of the page in big letters, rows of small letters in two columns, in one where there are seven or fewer. At the right end of a row in glacier what is there now. A planet that is won is a row of snow. The star is Back. English only | a row: does it, or opens its page. Back: one page out, then the pause |
| Settings [phone](interface/settings-phone.png) [lying](interface/settings-lying.png) [tablet](interface/settings-tablet.png) [desktop](interface/settings-desktop.png), German [phone](interface/settings-phone-de.png) [lying](interface/settings-lying-de.png) [tablet](interface/settings-tablet-de.png) [desktop](interface/settings-desktop-de.png), Japanese [phone](interface/settings-phone-ja.png) [lying](interface/settings-lying-ja.png) [tablet](interface/settings-tablet-ja.png) [desktop](interface/settings-desktop-ja.png), scene `settings` | night with its stars, in big letters `Settings`. Every setting is a hexagon with its word, in four groups, each under its head in glacier. Sound and picture: Sound, Music, Motion. Words: Language, Talks once, Talks anew. Game: Speed 2, Follow rivals, North up, and Start anew, sign `again`. About: Privacy. Below all keys the name of the game and its version in glacier, which is no key. The star is Back. A phone with Game Center or Play Games has a key for it, [so](interface/switch-phone.png) | Sound, Music, Motion, Speed: as they did in the pause, off the key is dark and its sign crossed out, `sound-off`, `music-off`, `motion-off`, the rival 1 to 3, `fast-1` to `fast-3`. Follow: the planet turns to each move of a rival, or stays as the player left it, an eye and a closed one, `follow`, `follow-off`. North up: north comes up again after a turn of the planet, off at first, an arrow, `north`, dark when it is off. The key flaps over. Language: the list. Talks: the word below says how it is set, Talks once, `talk-once`, or Talks each visit, `talk`. Talks anew, `anew`: all talks come again; after it, and while nothing was heard, the key is dark. Start anew: the first question. Privacy: https://krateron.com/privacy in the browser of the system, on the web in a new tab, the game stays as it is. Back: to the pause it was opened from, as it was left |
| Start anew [first](interface/anew-phone.png) [desktop](interface/anew-desktop.png), [second](interface/anew-hold-phone.png), [held](interface/anew-held-phone.png) [desktop](interface/anew-held-desktop.png), scenes `anew`, with the longest list `anew-bought`, `anew-hold`, `anew-held`, for a screen reader `anew-sure` | night with its stars. A plate, upright 8 above the keys, lying in the middle: the question, and below it what goes for good, in the numbers of this player, and whether on all devices or only on this one. Back is the star on both. First: Yes beside the star, at the left. Second: Hold beside the star, at the right. Both have the sign `again`. Lying both stand above the star, Hold 60 higher than Yes. So no key lies where the finger was before | Yes: the second question. Hold: while it is held it fills from below in 3 seconds, row by row: what is full is snow, its sign night there. Full: the game starts anew. Let go before: empty at once, nothing has happened. Pressed by a screen reader it leads to the third question, as the first one, `Are you sure?`. Back: the settings |
| Talks anew, scene `talks-anew` | as the first question of Start anew, Yes with the sign `anew`. The plate says that all else stays | Yes: the settings, and the key is dark. Back: the settings |
| Languages [phone](interface/languages-phone.png) [desktop](interface/languages-desktop.png), scenes `languages`, `languages-chosen`, `languages-no-net` | night with its stars, in big letters `Language`. Rows of small letters, no plate and no border. The first goes over the whole width: System language, at its right in glacier which one that is. Below it all languages, each by its own name in its own letters, sorted by it: Latin, Cyrillic, Japanese, Korean, Chinese. What is chosen is a row of snow, its words night. The star is Back | a row: the game speaks it at once, here too. Back: to the settings, as they were left |
| Guide [phone](interface/guide-phone.png) [desktop](interface/guide-desktop.png), scenes `guide`, `guide-tower` | night with its stars. One plate: a scene that plays, its name, which of how many, the words. As high on every page as the longest one needs. Upright the head above it. A page for each skill that was found stands behind the others | Before, the hexagon at the left, lying the lower one: the page before. Next, the other hexagon: the next page. Back, the star: to where it was opened, as it was left. A finger to the side turns the page too. Opened by a skill it begins at the page of it |
| Favours [phone](interface/favours-phone.png) [desktop](interface/favours-desktop.png), done [phone](interface/favours-done-phone.png), scenes `favours`, `favours-hood`, `favours-done`, on the receipt `win-favour` | `docs/play.md`, "Favours". Night with its stars, upright the head above. Who asks stands whole behind the upper edge of a plate, as in a talk, lying at the left with the plate beside him. On the plate his name, which of how many, his line. Done: he is glad, the coin in place of the number, his thanks | opened by the hexagon on the plate of the map. Another, the hexagon at the left, sign `again`: this one goes, the next one comes. Next: the next of the three, the thanks were read. Back, the star: the map, as it was left |
| Logbook, [who was met](interface/logbook-phone.png) [desktop](interface/logbook-desktop.png), [who was not](interface/logbook-dark-phone.png), [a people](interface/logbook-people-phone.png), [the planets](interface/logbook-planets-phone.png) [desktop](interface/logbook-planets-desktop.png), scenes `logbook`, `logbook-hood`, `logbook-lady`, `logbook-dark`, `logbook-people`, `logbook-people-dark`, `logbook-planets`, `logbook-planets-1`, `logbook-planets-all` | night with its stars, upright the head above. A page for each figure: behind the upper edge of a plate with the name, which of how many, and a line, upright from edge to edge; always at the left edge as in a talk, lying with the plate beside it. Who was not met is a shape of shade, `?` in place of the name. A page for each people: its base and its units on its own planet, the name and a sentence; before one was there night and a question mark. The last page is Ring's, without its number: each galaxy with its name, `7 of 21`, and a dot for each planet, red or glacier, 4 pixels more between two solar systems | as the guide: Before, Next, Back, a finger to the side, the arrows |
| Goal of income, Takachiho [phone](interface/income-phone.png) [desktop](interface/income-desktop.png) | the bar fills up from the left | as a turn |
| Fog [phone](interface/fog-phone.png) [window](interface/fog-window.png), on moor [desktop](interface/fog-moor-desktop.png), near on lava [phone](interface/fog-lava-near-phone.png), land seen before [phone](interface/fog-before-phone.png), a tap on clouds [phone](interface/fog-tap-phone.png), scenes `fog`, `fog-lava`, `fog-lava-near`, `fog-moor`, `fog-before`, `fog-unit`, `fog-tap` | clouds over what was never seen, in three tones of the planet, none that of the sky or the ground. They drift, their edge spills over the last tiles in sight and never covers the middle of one. What is higher looks out of them. What was seen before is a step darker, without units; on black ground a thin haze drifts there. No raised rim, no shadow line, no soft edge | as a turn. A tap on clouds says that nobody of ours was there |
| First steps | as every match, but without energy: what was not taught is not there | as a turn |
| The way to the skills [phone](interface/skills-key-phone.png) [desktop](interface/skills-key-desktop.png), nothing to pay with [phone](interface/skills-key-low-phone.png) [desktop](interface/skills-key-low-desktop.png) | nothing chosen, in a level with skills: the key Skills, last in the row, also with nothing to pay with | key: the skills |
| Skills [phone](interface/skills-phone.png) [desktop](interface/skills-desktop.png) | ore, head, the trails around the planet, the plate of the one in hand, back, learn if it can be | a hexagon: in hand. Learn: learnt. Enter on one that cannot be learnt: it shakes, the plate says why. Back: the turn |
| A unit that is done, chosen [phone](interface/again-phone.png) [desktop](interface/again-desktop.png), too dear [phone](interface/again-dear-phone.png) [desktop](interface/again-dear-desktop.png) | with the skill Again: the key Move again with its price in energy. No rank up: it cannot be done now | key: the unit is ready again. Too dear: it shakes, the plate says what is missing |

- Six keys in the row upright, five lying: more units than that are chosen on the planet, or when the first ones are done.
- After 8 s without a tap or two wrong taps the last word of the ring stands on the plate, until the next tap.
- Pause: Settings, Guide, Again, Map. Upright one row of four, lying two pairs. On the map Settings, Guide and Logbook: one row, lying a pair and one alone. A row has room for four. Lying, the star stands below the middle of the keys, and planet and map get smaller where a key or its word would touch the bar or an orbit.
- Between two words of the pause 18 are free, where a long language has no room for it 12 at least, and lying in a match too: beside the keys is the planet. Lying 10 to the edge, in a match 4. Where that does not fit four in a row there are two rows of two.
- Settings: all keys stand on one grid of hexagons, as the tiles do. From key to key it is as far in every row: what the widest two words side by side need with 18 between them, at most what four in a row leave, 66 on a phone, an even number. Upright there are three rows: Sound and picture with Privacy under About at their right, then Words, half a key beside the row above, then Game. A service stands at the right of Words, below Privacy, and then the words stand straight below the sounds. Lying there are two rows: Game, a free place, About, and above them, half a key to the right, Sound and picture, a free place, Words. Words that are too long get the free places. Hexagons are 46 high upright and 38 lying. A head stands 7 above the hexagons of its group, over their middle. Between rows 8 to 16 are free, as much as there is room for, and as much above the version. Title, keys and version stand in the middle of what is free above the star, lying left of it.
- Long words in the settings: of two words that come nearer than 12 the wider one gets a second row, if it has a blank, and what is below that row stands 12 lower. In English no word has one. Where the rows have no room the title goes first, then the hexagons are 38 high.
- Languages: two columns, three where two do not fit, read from above to below. A row is 24 to 34 high and never less than 44 points. All of them are seen, nothing scrolls. The title goes where there is no room for it.
- A key is never smaller than a finger, 44 × 44 CSS pixels. Everywhere no key is, drag, wheel, two fingers and a double tap move the planet, and so do two fingers on a trackpad: they turn it as they slide and zoom as they pinch, in a match, on the map, on the weekly planet and after the end. On pause: 44 × 44 CSS pixels.
- Keys: Esc pause, Space end, Backspace Close, then undo, arrows turn the planet, M the whole planet with north up and back, Tab goes through tiles that are bright or have a sign, then through keys, Enter taps. First steps is won so in a test. The ring: Enter or Space goes on. On the skills: up and down go along the trail, left and right to the one beside it, Enter learns, Esc goes back. On the languages: up, down and Tab go through the rows from the chosen one on, Enter takes one, Esc goes back. Before a new start: Tab goes to Back first, then to the other key, Enter held fills it. On the map: arrows go to the next galaxy or planet, on a planet that is near they turn it. Enter does what the main key does, H plays hard, Esc and Backspace go out, from the galaxies to the title.

## The store

Coins buy looks: the units, the buildings and the planet of a race, and colours for the own planet. Two screens on the night of the map, reached from the coins there: `crates/game/src/store.rs`. The sketch to play is `art/source/interface/store`, with pictures of every size in its `look`. Where it and this text disagree, the picture wins.

| | |
|---|---|
| ![the races](interface/store-races-phone.png) | ![the things of a race](interface/store-phone.png) |

Colours: [all on a phone](interface/store-colours-phone.png), [at the start](interface/store-colours-new-phone.png), [585 × 745](interface/store-colours-window.png), [desktop](interface/store-colours-desktop.png).

Twelve races, seven things each: [phone](interface/store-many-phone.png), [desktop](interface/store-many-desktop.png), [tablet](interface/store-tablet.png). Too dear: [phone](interface/store-dear-phone.png). [Races](interface/store-races-desktop.png) and [things](interface/store-desktop.png) on a desktop.

**All that can be pressed is a hexagon or the star**: races, things with their prices, the way back. Nothing is a row, a card or a tab.

| Screen | What is there | A tap |
|---|---|---|
| Races | the coins that are left, pause, `Store` in big letters, a hexagon for each race, Map beside the star. The star says the solar system of the chosen race. Not won yet: no star, `Win Granite` stands in its place | a race: chosen. The same again, or the star: its things. Map: the map |
| Colours | the last hexagon of the races. The window with the whole own planet, below it a small planet for each set, Back, the star | a set: chosen, and the planet has it at once. Buy, Use: as with the things of a race |
| Things of a race | coins, pause, the window, the comb of things, Back, the star | a thing: chosen, and the window shows it. Buy: bought, the coins go down, the star says Use. Use: in use, its key turns snow. Back: the races |

- **A race** is the base of that race, looking out of a hexagon of 21, its solar system 6 below. Chosen: 25, the border snow. Not won yet: night, `guide` in glacier, the name in glacier. A dot of snow, 3 wide, 6 above it: something of this race is in use.
- **A thing** is a hexagon of 34: its sign 15 above the middle, its word in the middle, 11 below it the price with `coin-flat`. At 32 `Buildings` touches the border, at 34 it has 4 free on both sides. Chosen: 4 larger, the border snow, drawn last. In use: snow, sign and word night. Bought: no price. Too dear: the price in glacier.
- **A word wider than 53** gets two rows 12 apart, only at a blank: one word that is wider needs another one, French `Édifices`. With two rows sign and price stand 6 farther out and the rows of the comb 12 farther apart. Tried in English, German, Russian and Japanese: `look/many-phone-de.png` and beside it.
- **Each skin is a thing of its own**: units first, then buildings, then planets. A race with one skin of a kind has one key for it, no empty place and no key for none. Basalt is the first race, all of it is there for nothing.
- **The window** shows the own side on its planet: what is in use, and in the place of its kind what is chosen. Units are seen from near (zoom 2.2), buildings from 1.5, a planet whole, so that ground and woods are seen. The window has the sky and the tones of the planet it shows, the keys keep those of ice.
- **Colours** is the seventh hexagon: one small planet in three colours. There once another set than that of ice can be had.
- **A set of colours** is a hexagon of 19 with a small planet of 32 in it, on the ground that is chosen, in the sky and the tones of the set: `Picture::open` lets one picture hold many planets. No word and no price on it: the row below the window has both. Chosen: 4 larger, the border snow. In use: the border snow, a dot above. Not bought yet: `coin-flat` in snow with an edge of night below the planet.
- Sets that cannot be had yet are not there, but for the next one: a question mark at the end, `Win Jet` in the place of the star.
- A set that does not suit the chosen ground, `Home::is_refused`, can be looked at. In the place of the star stands `Not on this ground`.
- The colours of a race are its planet's: who buys them has its ground too, for the same 4 coins.
- Below the picture one row: the solar system in night, at its right in shade `In use`, `Yours`, or what is missing: `2 coins short`.

| Thing | Upright | Lying |
|---|---|---|
| `Store` | in the middle, top + 40, on a low screen top + 12 | in the middle, 10 |
| Races | in the middle. Rows of four and three in turn, 58 from middle to middle, the rows 68 apart, the first at top + 96. Farther to the side where a name needs it: 6 free between two. On a low screen 60 apart, from top + 62. Up to six: two rows of three, set off by half a one | in the middle of the picture. Rows of five and four, 54 from middle to middle, 64 apart |
| Window | a plate from 14 to 14 before the right edge, from top + 40. 12 free around the picture, 45 more below it for the row. As high as the comb leaves: 220 at most, 60 at least | at the left, 14 from the edge, from 28 to 12 above the lower edge, as wide as the comb leaves |
| Comb of colours | in the middle, 12 below the window, 41 from middle to middle, the rows 37 apart. As few rows as the width allows, and these as even as they can be: five and four on a phone, seven and six at 585 × 745 | at the right edge. Four in a row, then three, from a width of 520 on five, then four |
| Comb of things | in the middle, 12 below the window. Four in a row, then three, 63 from middle to middle, the rows 56 apart | at the right edge, 14 before it, 16 below the upper one. Three in a row, then two. From a width of 520 on four, then three |
| Back | as everywhere, with its word 3 below it | at the left of the star, 56 from its middle: the comb has the height |

- Keys: arrows go through the hexagons, Enter is the star, Tab goes to Back, the star and the pause sign, Esc goes back.
- What is too dear or not won yet shakes when it is tapped, for 240 ms, and sounds `no`. To buy sounds `claim-5`, to use `rank`.
- More rows than there is room for: those around the chosen one are seen, a tap on the lowest goes on.
- The window lives, 12 pictures a second: figures, towers, water. A whole planet is never drawn smaller than for a height of 130: a lower window cuts it above and below. Its colours: `Picture::open`.
- Scenes: `store`, `store-first`, `store-races`, `store-closed`, `store-dear`, `store-all`, `store-many`, `store-many-races`, `store-colours`, `store-colours-new`, `store-colours-races`, `store-colours-all`.
- No sign of its own for each skin yet: the signs of ranks and towers stand in for them. The names of the sketch after Granite are made up.
- Weak: on a tablet of 274 × 394 the window is only 89 high.

## The week, achievements, leaderboards

For 1.5.0. All of it is in the game. The names are Weekly planet, Achievements, Leaderboards. The signs stand in `crates/kit/sprites`: `podium`; `trophy`, a cup; `controller`, and `controller-off` with a line across. `week`, a calendar page with seven days.

**The weekly planet and Free play in a galaxy**, [phone](interface/week-map-phone.png), [lying](interface/week-map-lying.png), [tablet](interface/week-map-tablet.png), [desktop](interface/week-map-desktop.png), iPhone Duo [closed](interface/week-map-duo-closed.png) and [open](interface/week-map-duo-open.png), [German](interface/week-map-phone-de.png), [Japanese](interface/week-map-phone-ja.png):

- Free play is a sun of its own there, as large as the others are, with no line to it. Weekly planet has no sun and no orbit: one planet alone, radius 4, its night below at the left. They have no key anywhere, not on the title either.
- **It is a wanderer**: a straight way leads through each galaxy from one edge of the screen to another, `WAYS` in `space.rs`, one for each form, upright, in a low window and lying. Each day it stands a little farther: [on the first](interface/week-map-first-phone.png) it has just come in, [on the last](interface/week-map-last-phone.png) it has almost left, in a low window [first](interface/week-map-first-window.png) and [last](interface/week-map-last-window.png), lying [first](interface/week-map-first-desktop.png) and [last](interface/week-map-last-desktop.png). A new week: a new one comes in where the last one did. Where a sun or its name would lie on it, it stands up to two fifths of a day farther or back. The way is shade: dashes behind it, dots before it, also when it is near. Scenes `week-map-first`, `week-map-last`.
- A try that is ready calls: its name and planet in snow, `Today's try is ready` below it, or `A try is open`. The try of the day is [used](interface/week-map-used-phone.png): both in glacier, `5 days left`. No figure, no badge. Free play: no orbit, 26 spots around it, every third snow, the others glacier. They turn as slowly as the planets do.
- The name of the weekly planet stands close to it: below, above, or beside it on the same line. Where there is no room for more, only the name, and without any room none: a tap shows it. No other name moves for it as long as one of these fits.
- In Home Free play stands on a free place of the grid the solar systems stand on, in the other galaxies at a place of their form, `FREE` in `space.rs`. In Home upright above Tuff in the row of Obsidian. Lying below Obsidian in the row of Flint. In a low window below Galena in the row of Tuff, and `Free play` has a row for each word. Closed it has one row there, and what has to be won has two. A name too long for that has two as well.
- [Closed](interface/week-map-closed-phone.png) until The stolen base is won: the planet and the spots in shade, the whole way in dots, `Win Obsidian` below the name, as below a solar system.
- Once, on the first way to the map with The stolen base won, the galaxy is shown and not a sun: there one sees what is new. Kept as `heard week`.
- A tap flies there. For Free play one of its spots grows to the planet of its screen, and the screen begins when the planet has its place. Closed it shakes, and the plate says `Win The stolen base first.` The star never leads there: it leads through the solar systems. The arrows do, after the last of them. The weekly planet comes near as a planet of the map does, and `Game::week` shows it to who comes from outside.
- Free play, [phone](interface/free-phone.png), [desktop](interface/free-desktop.png): Back, sign `back`, stands where Map stood.

**The weekly planet**, [phone](interface/week-phone.png), [lying](interface/week-lying.png), [tablet](interface/week-tablet.png), [desktop](interface/week-desktop.png), iPhone Duo [closed](interface/week-duo-closed.png) and [open](interface/week-duo-open.png), [German](interface/week-phone-de.png), [Japanese](interface/week-phone-ja.png): a planet that is near, as every planet of the map. Back at the left, the star Play, Leaderboards, sign `podium`, at the right, where the device has them. No coins, no plate of a thing. Below the name first the row in snow, then those in glacier. Lying these two stand in one row. Scenes `week`, `week-new`, `week-used`, `week-last`, `week-open`, `week-android`, on the map `week-map`, `week-map-used`, `week-closed`.

| When | In snow | In glacier | Keys |
|---|---|---|---|
| [New](interface/week-new-phone.png) | A wanderer, the same for everybody | One try a day. The best score counts. / Gone in 7 days. | Back, Play, Leaderboards |
| A new week, [the last one had a score](interface/week-last-phone.png). Until the first try | Your best score last week: 118 | One try a day. The best score counts. / Gone in 7 days. | the same |
| Played before. Never a 0: then it is as new | Your best score this week: 118 | One try a day. The best score counts. / Gone in 5 days. | the same |
| [The try of the day is used](interface/week-used-phone.png) | Your best score this week: 118 | Next try in 9 hours. / Gone in 5 days. | no star, as on a closed planet |
| [A try is open](interface/week-open-phone.png) | Your best score this week: 118 | Yesterday's try is still open. / Finishing costs nothing. Today's waits. Begun today: Today's try is still open. / Gone in 5 days. Earlier: Your last try is still open. | Give up, sign `close`, in the place of Leaderboards. Play goes on with it |

- What it is stands once on [the receipt](interface/week-opens-phone.png) of The stolen base, below Free play, sign `week`: New every Sunday, for all. Three solar systems open there too, so this receipt has no line that says what gives more.
- [Its pause](interface/week-try-phone.png): as every pause of a match, Give up in the place of Again. The plate has the name Weekly planet, and in a try of [yesterday](interface/week-try-old-phone.png) above the goal: Yesterday's try. Today's waits. Scenes `week-try`, `week-try-old`.
- Give up is asked once, for it costs the day: [phone](interface/week-give-up-phone.png), [desktop](interface/week-give-up-desktop.png). The screen of Start anew, but the planet stands behind it, where it stands on the map, and lying the plate below it: `Give up this try?`, `It counts as lost. The next one is in 9 hours.` If it began yesterday or before: `The next one can begin at once.`, and so on its receipt. The star is Back, Give up stands at its left, so not where the finger was.
- Receipt, [won](interface/week-won-phone.png), [desktop](interface/week-won-desktop.png), [lost](interface/week-lost-phone.png), [ended after its week](interface/week-over-phone.png): as every other. Scenes `week-won`, `week-lost`, `week-over`. A turn less than good adds, `+14`, so the score can be over 100. Then `Best of the week`, sign `week`, and `The next try is in 9 hours.` The next try is always said in hours, never as tomorrow: a day begins at 07:00 UTC, and that is not midnight. Lost: `Weekly planet is lost`, why, and the score 0. The star is Map, it leads back to the weekly planet, Leaderboards at its right. No Again, no Hard. After its week: `Its week was over before the end. This try does not count.`, and no Leaderboards.

**Achievements and Leaderboards** stand in the pause of the map, [phone](interface/feats-phone.png), [lying](interface/feats-lying.png), [tablet](interface/feats-tablet.png), [desktop](interface/feats-desktop.png), iPhone Duo [closed](interface/feats-duo-closed.png) and [open](interface/feats-duo-open.png), [Russian](interface/feats-phone-ru.png). Where nothing is behind them, on the web and in the app from GitHub, neither they nor their head nor the switch is there.

- They stand above Settings, Guide and Logbook, which stay where they are, upright in a row of their own. Signs `trophy` and `podium`. Above both a head in glacier, on the planet of the stealth keep pale, says where they lead: `Game Center`, on Android the sign `controller` and `Play Games`. It begins 16 above the hexagons. Scenes `feats`, `feats-android`.
- A tap on one opens the screen of Apple or Google. The pause stays as it is. In the pause of the store they are not.
- [Before the first tap](interface/feats-first-phone.png), [tablet](interface/feats-first-tablet.png), [desktop](interface/feats-first-desktop.png), [German](interface/feats-first-phone-de.png), [Japanese](interface/feats-first-phone-ja.png), scene `feats-first`: a plate 8 above the head: `Not connected yet`, and below it, each in a row of its own, what connects, what then goes to whom, who else sees it, how it ends: `A tap on Achievements or Leaderboards connects you.`, `Apple then learns when you play, your achievements and scores.`, `Others see your name, picture and scores.`, `You can end it in the settings.` On [Android](interface/feats-android-first-phone.png) Google, and it `keeps a copy of your progress`. The words follow the [privacy policy](https://krateron.com/privacy): one changes, both change. Privacy, sign `privacy`, opens it: upright at the left of the star, lying beside Logbook. It stands there as long as nobody is connected, also when the switch is off: a tap turns it on again. Lying it is up to 196 wide, in a low window more. The galaxy stands so much higher, and gets lower where it has to. In a low window the plate stands in the night, without the galaxy, [lying](interface/feats-first-lying.png) at the left of the keys. Where it has no room at all, as on many tablets with Play Games, neither it nor Privacy is there, and the two keys lead to the question.
- The question, [phone](interface/connect-phone.png), [desktop](interface/connect-desktop.png), [German](interface/connect-phone-de.png), scenes `connect`, `connect-android`: whoever is not connected gets the same words from everywhere else before anything connects: from a challenge or Apple's app for games, by the two keys where the plate has no room, by Leaderboards at the week and on its receipt, by the switch. The screen of Start anew: `Connect to Game Center?`, the star is Back, Connect, sign `controller`, at its left, Privacy at its right. After it stands what was there before, from outside the weekly planet, whatever the answer was.
- [Somebody else is signed in](interface/feats-other-phone.png): `Somebody else is signed in`, `This progress is not theirs.` Both keys are dark. Scene `feats-other`.
- Ring tells of them [once](interface/feats-told-phone.png), at the end of the first win with Tuff won, if nobody has tapped yet: Game Center can keep your achievements. The key is in the pause of the map. Scene `feats-told`.
- Android, [phone](interface/feats-android-phone.png), [desktop](interface/feats-android-desktop.png): Google wants its controller on every screen with a key that leads to Play Games, one for a group, and no other sign replaces it ([rules](https://developer.android.com/games/pgs/branding)). Leaderboards alone, at [the week](interface/week-android-phone.png) and [lying](interface/week-android-desktop.png) and on its receipt, has `controller` for its sign.
- The switch, [on](interface/switch-phone.png), [off](interface/switch-off-phone.png), [lying](interface/switch-lying.png), [tablet](interface/switch-tablet.png), [desktop](interface/switch-desktop.png), iPhone Duo [closed](interface/switch-duo-closed.png) and [open](interface/switch-duo-open.png), [German](interface/switch-phone-de.png), [Japanese](interface/switch-phone-ja.png): a key of the settings, under About beside Privacy, `Game Center` or `Play Games`, sign `controller` on both. Upright it stands at the right of Words, below Privacy, lying between Start anew and Privacy. Lying, words that are too long get the free places, as in [Russian](interface/switch-desktop-ru.png). Before the first tap it is off. Scenes `switch`, `switch-off`, `switch-android`.

**Progress from another device.** In a match nobody sees it, but for First steps on a new device.

- In First steps Ring says it when the next own turn begins: [phone](interface/progress-phone.png), [desktop](interface/progress-desktop.png). `Your progress from another device is here: 9 of 21 planets are yours.` The star is Map, to the player's own map. Skip plays on. Scene `progress`.
- On the map the plate of a galaxy says it once, until the next tap: [phone](interface/progress-map-phone.png), [desktop](interface/progress-map-desktop.png). `Your progress from another device is here. 9 of 21 planets are yours.`: those of the galaxy it names. The map opens at a galaxy then, and where nothing is won there yet at the one before. Who stands nearer reads it when he comes out. Scene `progress-map`.

**Words stay whole**, in every language. In this order:

1. As many keys in a row as their words have room, else two rows. Four keys of the pause upright stand two and two then, 66 below each other, 18 between the two widest words, at least 66 from key to key.
2. A second row of a word begins only at a blank.
3. A hexagon beside the star moves in until its word ends 4 before the edge, and the one on the other side moves as far.

## Motion

Only whole pixels, no blur, no fade. 12 pictures a second for what lives, up to 60 for what answers a finger.

| What | How | Function |
|---|---|---|
| A key means something new | a hexagon flaps over from its middle in 160 ms, a star grows out of its word, the main key first, the next ones 35 ms apart. Gone: at once | `flap` |
| A figure or a letter comes | from below the edge in 160 ms, fast first: `1 − (1 − t)³` | `rise` |
| It goes | 120 ms, slow first: `1 − t²` | `sink` |
| A unit, a base or land is done | a small star leaves its key and flies into that of End turn, 400 ms, which then has grown a little. Undo takes both back. Less motion: at once | |
| Too dear and tapped | to the side by 2, −2, 2, −2, 1, −1, 40 ms each | `shake` |
| Lamp, ore, target | 1, 2, 2, 1 pixels up, then 7 pictures still: once a second. Tile × 5 pictures apart, so they do not hop together. | `hop` |
| `dark` | away in pictures 3 and 5 of 12 | |
| Chosen | after 0.8 s a line lies where the one before it lay. Less motion: they stand still | |
| A match opens | on the whole planet, and the keys flap in | |
| Somebody speaks | the sheet stands there at once, a new figure comes in from his side, then the letters come. Gone at once. The keys are away | 280 ms |
| The map | a flight to a planet, that of free play too, 700 ms, to a sun or a galaxy 800 ms, slow at both ends. A match opens and closes with the light of day, a disc of glacier that grows from the planet or shrinks to it, 600 and 400 ms | `flap` for the keys |
| A solar system opens | after the win: out to the sun, then out until all suns are seen, over, and down to the new one, 1.5 s. The first one of the next galaxy: out to this galaxy, then over to the next, 1.5 s | |
| Skills | the planet flies to its place, 650 ms, and the trails run out from it, 1.2 s in all. Back: the same way round, 700 ms | `flap` |
| A real scene in a plate | three steps of 0.8 s, 1.6 s still, again | |
| Learnt | a star falls onto the planet, the skill turns white, what it opens turns, 1.7 s: "Skills" above. Heard: `claim-5`, `build` when it hits, `rank` when it turns white. The star Learn goes at once | `flap` |
| Nothing left to do | End turn turns white with the next picture | |
| The goal is met | the realm flashes ring by ring from the base, 83 ms each: its snow takes the side's colour. Again every 2 s | |
| Win, loss | after 700 ms the receipt comes up from its lower edge, 400 ms for a line, 520 for one of three rows, 80 for the rule. Heard: the paper `step`, the score `claim-3`, the coin `claim-5`, what is new `rank`. A tap shows all at once | it stands there |
| Harvest | after the walk `ore` hops once over the cleared tile, and the store counts up with it | `hop` |
| Crossing | the squad leaps over the water, one after the other | |
| The rival's turn | night grows out from behind the planet as a circle, 600 ms, slow at both ends, and shrinks back the same way when the own turn comes. A line of shade runs around what is as black as the night: lava, the heads of units that have moved. 84 stars run around the planet, each with a trail: snow in front, the colour of who moves, shade at its end. They rush while night falls. Words, store, pause and the border of the bar of land have the tones of the night from its middle on. On the own turn nothing in the sky moves or changes. Less motion: day and night change at once, nothing turns | `play/sky.rs`, `trails.rs` |
| The rival moves | his edge grows 1 a picture. Stones of the way 25 ms each, the walk 500 ms, the tile flashes 166 ms. A move takes 900 ms, less if his turn would take more than 8 s. Faster: a third | |
| Title | the letters fall 160 ms, 70 ms apart, and go up again in 120 ms. The planet turns, the trails run 24 times a second. It takes 400 ms to its place on the map, 600 ms to the first match | `rise`, `sink`, `trails.rs` |

**Less motion**, by the setting or the system: nothing hops, flickers or climbs, keys stand at once in their place, the camera jumps, the way of the rival lies there whole for 600 ms. On the map every flight is over at once, and nothing goes around.

## Words

Everything the game writes. Short, small words, two short sentences at most. One word for one thing: `docs/rules.md`.

| Where | Words |
|---|---|
| Title | KRATERON. Play, Guide |
| Galaxies | Home, Lost things, Swapped houses, Far out. Behind the last one Open sky |
| Solar systems | Tuff, Obsidian, Galena, Amber …: kinds of rock, `docs/story.md` |
| Planets | what one finds there, `docs/systems`. Their cards and all that is said stand there and in `crates/game/words` |
| The store | Store. Units, Buildings, Planet, Colours. Deep blue, Ash, Ink … Not on this ground. Buy, Use, Back, Map. In use, Yours. 2 coins short. Win Granite |
| Keys outside a match | Play, Second visit, Galaxy, Back, Map, Again, Easier, Give up. Free play: Planet, None, Person, AI, Sharp 1, Units, Buildings, Small, Middle, Large, New, Land 60%, Fog, Ground, Colours, Find, Undo |
| Free play, below the name or the number | First its size. / Then how many rivals. / Then how sharp they are. / Then any four digits. / Win The best view first. |
| Keys of a match | End turn, Close, Undo, Faster, Rank 1 to 3, Base, Build, Skills, Unit, Tower, High tower, Panels, Drill, Move again, Barter. Skills: Back, Learn. Guide: Back, Before, Next |
| The goal is met | Win. The plate: You can win. Win now, or play on for the whole planet. Turns from here on cost no points. |
| The turn of a rival | Blue. They move now. |
| Several people | Blue's turn. 1 unit and 2 tiles. Red's rank 2 took them. / Blue has won. 24 tiles. Units lost 3 |
| Win, loss | {name} is yours, {name} is yellow, {name} is green, {name} is blue. Wider than w − 20: the name in a line of its own |
| Score | Turns 11, good is 9. Units lost 2. Bases lost 0. Score. Coin / In 9 turns it is worth more. / With no unit lost it is worth more. / With no base lost it is worth more. Who had to hold out for 8 turns reads 8 and not 9: the turn in which one takes the win is not counted |
| The weekly planet | Weekly planet. Today's try is ready. A try is open. 5 days left. Your best score this week: 118. Your best score last week: 104. A wanderer, the same for everybody. One try a day. The best score counts. Gone in 5 days. Next try in 9 hours. Yesterday's try is still open. Finishing costs nothing. Today's waits. / Give up this try? It counts as lost. The next one is in 9 hours. / Weekly planet is lost. Best of the week. The next try is in 9 hours. Its week was over before the end. This try does not count. |
| Loss | Blue held 49 of 81 tiles for 3 turns. / Turn 8: rank 2 took your last base. No free tile was left for a new one. |
| Goal, tapped, in the pause, and by itself in the first turn until the first tap, 5 s where a lesson waits, scene `aim` | Hold 49 of 81 tiles for 3 turns. You hold 27. / Make 12 ore a turn. You make 7. In the pause what you have is a row of its own |
| The turn begins, or a command brought it | Blue wins in 2 turns. Take more land than they can take back. / You lost. 1 unit, 2 tiles and 1 base. Blue's rank 2 took them. / 1 unit. It had no energy. / 3 units and 2 tiles. Blue's rank 2 took them. 1 had no energy. / 1 unit and 2 tiles. Blue's rank 1 cut them off, with no free tile for a base. / 3 units and 4 tiles. Blue's rank 2 took them. 1 unit was cut off, with no free tile for a base. / Enough land. Hold it for 2 more turns, then you win. / Blue lost a base. Some of their ore is yours. They build a new one as long as one of their tiles is free. / Blue is cut in two. Each part has its own base now. Where energy is short, units go dark. / Blue lost 2 units. Cut off, with no free tile for a base. / Your land is cut. Each part has its own base and store. Join them. / Your drill works again. Each turn it makes 2 ore out of 3 energy. / Your land is one again. One base is enough: the other is gone. Their stores are one too. |
| A tile where something was lost, tapped | Blue, rank 2. It took your rank 1. Rank 2 takes it. / Blue's rank 2 took your rank 1 and panels. / Your unit had no energy. / Your unit had no ore. / Your unit was cut off, with no free tile for a base. / Your base fell. A new one stands here. / It was yours a turn ago. |
| Pause | Settings, Guide, Again, Map, Play. On the map Settings, Guide, Logbook, Map |
| Settings | Sound on, Sound off, Music on, Music off, Motion on, Motion off, Speed 1 to Speed 3, Language, Talks once, Talks each visit, Talks anew, All talks come anew when that was done, Start anew, Back. The key Privacy is called Privacy policy, a link. The title and the version are said when it opens |
| Start anew | the question with what goes, Yes, Hold for 3 seconds, Back. Where nobody can hold a key, a third question in words stands for it |
| Languages | System language, English. Then each by its own name, read in its own language. The title and the chosen one are said when the list opens. Without a net, in the place of the title: No net. The language stays. |
| Map | 2 of 4 planets are yours. Tap a planet. / 9 of 21 planets are yours. Tap a solar system. / 21 of 21 planets are yours. Swipe to other galaxies. / The prize / You have |
| Map, closed | Closed / Win {name} first. / Win 2 of Galena, Amber, Flint. You have 1. Below a sun: Win Tuff, Win 2 of 3 |
| Favours | Favours. Another, Next, Back. On the receipt: A favour for Hood, 2 favours. The lines: `docs/play.md`, "Favours" |
| Guide | `docs/play.md`, "The guide" |
| Lesson | Land. A unit takes one tile a turn. Tap it, then a bright tile. / Unit. Your base sells units for ore. Each one takes a tile a turn. / Energy. Units eat it, land gives it. Take land, or a unit goes dark and is gone. / Skills. Pay ore to learn one. It lasts for this planet. / Bases. Rank 2 walks into a base. A quarter of its ore is yours. |
| Lesson of a skill | Rank 2. Raise a unit. It takes rank 1, drills and bases. / Rank 3. Raise a rank 2. It takes everything, and eats 1 ore a turn. / Panels. They give 2 energy a turn. Build one on empty land. / Drill. It turns 3 energy into 2 ore a turn. Build one on empty land. / Tower. It keeps rank 1 and 2 out, here and beside it. / High tower. Raise a tower. It stops all, for 3 energy a turn. / Harvest. Spires pay 2 ore. Send a unit there. / Crossing. Units step over one tile of water. Try the far side. / Again. A unit that is done moves once more for 3 energy. / Deep drill. Your drills give 3 ore instead of 2. End the turn. |

**The plate**: name, then what it is good for.

| Chosen or tapped | Name | Line |
|---|---|---|
| Own unit | Rank 1 | Takes land, spires and panels. With towers known also: A tower stops it. If it can be raised now, in place of that: Raising is its move. |
| | Rank 2 | Takes rank 1, drills and bases. With towers known also: A tower stops it. |
| | Rank 3 | Takes everything, with high towers known: Takes all but a high tower. Eats 2 energy and 1 ore. |
| Own unit that is done | Rank 2 | Done for this turn. |
| Own base that can pay for a unit | Base | A new unit on your land can still move. On new land it has moved. With Landing learnt: On your land and on new land it can still move. |
| Own base that cannot | Base | Gives 1 ore and 1 energy a turn. Units come from here. |
| Own empty tile | Empty land | Gives 1 energy a turn. Your units walk here. With towers known in place of that: A tower guards land beside it. |
| Own panels, drill | Panels, Drill | Give 2 energy a turn. With Bright panels: 3. / Turns 3 energy into 2 ore a turn. |
| Own tower | Tower, High tower | Stops rank 1 and 2, here and beside it. / Stops all, here and beside it. Needs 3 energy a turn. |
| Spires | Spires | Give nothing and spread. Walk in to clear them. |
| A rival's unit | Blue, rank 2 | Only rank 3 takes it. Where the player cannot have that rank also: You have none here. An own unit has the rank but cannot now: Yours is too far away. / Yours is done for this turn. / Yours are too far away. Scenes `equal`, `reach` |
| A rival's base, drill, panels, tower | Blue base | Rank 2 takes it, and a quarter of its ore. |
| A key that is held | the thing | what the skill of the same name says below. A rank up: It takes rank 1, drills and bases. Raising is its move. |
| Barter is held | Barter | 4 energy become 1 ore. |
| Too dear | Too dear | Costs 4 ore, you have 2. |
| It would starve somebody | Too little energy, or Too little ore | 2 units go dark after this turn, and are gone. |
| Guarded | Guarded | A tower stands beside it. Needs rank 3. / A high tower stands beside it. Nobody gets in while it has energy. |
| Out of reach | Too far | A unit walks through your land, then one step out. |
| Water | Water | Nobody walks here. With Crossing found: Crossing steps over one tile. |

**The skills**: Rank 2: Raise a unit. It takes rank 1, drills and bases. Rank 3: It takes everything, and eats 1 ore a turn. Panels: Build panels. They give 2 energy a turn. Crossing: Units step over one tile of water. Again: A unit moves once more for 3 energy. Drill: Build drills. They turn 3 energy into 2 ore. Harvest: Clearing spires pays 2 ore. Deep drill: Each drill gives 3 ore instead of 2. Tower: Stops rank 1 and 2, on its tile and beside it. High tower: Raise a tower. It stops all, while you have energy. Gate: A unit beside a tower walks to any other tower of yours. Long walk: Units walk 6 tiles through your land, not 4. Ram: Rank 2 walks into towers. Landing: A unit you buy on new land can still move. Bright panels: Panels give 3 energy instead of 2. Ember: A unit without energy lasts one turn more. Gardener: No spires grow on your land. Salvage: Each drill, tower or panels you take pay 2 ore. Barter: At your base 4 energy become 1 ore. Call-up: A new unit never costs more than 4 ore. The same line stands on the plate of a planet that gives the skill, and in place of a skill for free play: Planets without a name. / Size 6 in free play. / A third rival in free play. / The sharpest rivals in free play. / A new goal in free play. / Fog in free play. / Units and buildings of all peoples, in the store.

| Spoken for people who do not see, never drawn | |
|---|---|
| Things | Close, Undo, End turn, Win, Faster, Pause, Move again, Unit, Rank up, Ore, Energy, Skills, Size, Rivals, Sharp, Number, Another planet, Back, Coins, 7 |
| Tiles | land, base, panels, drill, tower, high tower, spires, unit, rank 1 to 3; free, yours, yellow, green, blue; can move, can build, can be taken, guarded, needs rank 2, nobody gets in, goes dark, lost, without energy, takes 1 energy, chosen |
| Skills | learnt, can be learnt, too dear, needs the skill before, not found; yellow has it, green has it, blue has it |
| Planets | open, won, won on the second visit, closed; gives {what} |
| News | Turn 3; Turn of blue; blue: 7 land, 2 units; lost 1 unit; Goal: 5 of 12 land; You can win. All that the ring says |

Heads: big. Numbers of the store, keys and plates: small. Lines: always small. Contrast: night on glacier 6 to 1, snow on glacier 3 to 1, so no words in snow there.

## Not allowed

- A thirteenth colour, a tone between two, a half pixel, a sprite blown up to double size. Two sizes are drawn, no third.
- The side's colour on anything that is not this side's: no red warning, no green "ok". A coin is snow.
- A button that is no key, but for pause, the planets of the map, the bar of land, the rows of the languages and of the test menu. A window with a cross, a scroll bar, a spinner.
- A question before an action. Undo is there. But for the two before the game starts anew and the one before a try is given up: nothing takes that back.
- A wall of text: more than two short sentences on the plate, three rows of big letters lying in the words of whoever speaks, five on a phone. Two plates of words at once in a match.
- The ring while something moves, or twice about the same.
- A number nobody can act on.
- A sign, a word or a key for something no planet has given yet. Two places may name it: the dark hexagons of the skills, and what a planet of the map gives.
- Two things that call at once: when Win or End turn is the next step or the ring speaks, all else is still.
