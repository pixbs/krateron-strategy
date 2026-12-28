# What the player sees and learns

Version 1.1 showed a planet from far away and said almost nothing. It was hard to see, and nobody told why one wins or loses. So the game comes near, and it speaks. Numbers marked "bot" were measured with the real rules.

**The story in one breath.** One light ran through all planets, and every column sang. It broke into four colours. The player leads the red one from planet to planet. Each planet gives one thing back.

The campaign to come, six short stories, who says what and why a planet is fought for: [story.md](story.md).

## The loop

What the player has to understand, in this order, by playing it.

| What | Where it is seen |
|---|---|
| Land. A unit takes one tile a turn | The tile turns red, the bar at the top grows |
| Ore. The base gives it, drills give more | The store, with what comes next turn |
| Units. Each costs 1 ore more than the last | The tag of the column |
| Energy. Free land gives it, units eat it. Too little, and units go dark | The store, a cracked light over the unit |
| Bases. Rank 2 walks into one. The player's can fall too | The ring, "something was lost" |
| The end. Who holds the land up to the flag for 3 turns has won, whoever it is | The bar and the count under it, one for each side |

**Every planet can be lost**, the first one too. Two ways: a rival holds enough land for long enough, or the last own base falls and no tile is free for a new one.

## Signals

The same everywhere. Each has motion or shape, never colour alone. **What can be done stands up**, on the planet as in the interface.

| Signal | Looks like | Means |
|---|---|---|
| Ready | The unit stands high on its needles, a stone of light hops over it. Over a base that can buy, ore hops | This can do something useful now |
| Done | It sits on its knees and is still, only the foot of its light burns | Nothing more this turn |
| Raised | The tile stands up on walls of basalt, with a rim in the side's colour | Tap here and it is yours |
| Sight | Raised, and six ticks run from its edges inward. The sign of a target hops over it | Tap here and something of the rival is gone |
| Frame | The six corners of the tile in shade | Own land: the unit can walk here |
| Guarded | The tile stays down, hatched in shade. Over it the rank it needs | A tower guards it. A tap says which |

How they are drawn: `docs/interface.md`, "Marks on the ground". Picture: [phone](interface/match-phone.png), [desktop](interface/match-desktop.png).

- **Useful** is stricter than legal. A unit is ready when it can claim, fight or rank up. Walking inside its own land is legal but not ready. A base is ready when it can sell a unit and no unit goes dark next turn. Where no base is ready, land is: for panels or a drill that make no unit go dark, or a tower that shuts out a rival's unit of rank 1. Then nothing hops, but End turn does not fill yet. `useful` in the rules answers all three.
- A claim that joins two own realms has the sign `link` over the tile. Units do not merge.
- At most three kinds of hint at one time.

## Every moment of a turn

| Moment | On the planet | In the interface |
|---|---|---|
| The ring speaks | The planet turns to what it speaks of. Nothing hops | Columns are away. It stands at the left, its words beside it. A tap shows all letters, the next one goes on |
| Nothing chosen | Over what is ready something hops, all else is still | End turn is quiet and counts what is still ready. A tap on the count goes to the next one |
| A unit chosen | Two rings of night around it. Raised, sight, frame, guarded | Its name and one line. One column: rank up, with the price and "instead of moving" as a picture |
| A base chosen | The realm gets its outline | Its name and one line. One column: unit, with the price. The tiles it may stand on are raised at once. A tap on one buys it. The base is one of them only after a tap on the column, so that two quick taps buy nothing |
| An own empty tile chosen | Two rings of night. While a column is pressed, its ghost stands on the tile | Its name and one line. Up to three columns: tower, panels, drill, each with picture, price and what changes a turn |
| An own tower chosen | Two rings of night, the tiles it guards are hatched | Its name and one line. One column: high tower |
| Too dear | Nothing hops over the base | The column is down and keeps its price. A tap shakes it, and the line says what is missing |
| A purchase would starve a unit | That unit shows a cracked light | The energy of next turn is below zero on the tag, the line says how many units go dark. Still allowed |
| A tap that does nothing | | One line says why: guarded, too far, water, done for this turn |
| Nothing left to do | The planet is calm | End turn fills with light. It is the only thing that moves |
| The goal is met | The own land lights up from the base outwards | The same button says Win, and wins. The rules let him play on (R-VIC-05), a key for each of the two is still to come |
| All land is his | | The match is won with the last tile, no button is needed |
| A rival's thing tapped | The tiles his unit can reach, framed in his colour. Own units it can take show a target | Its name, and what takes it |
| The rival's turn | The camera goes to each move. A line from start to end. Changed tiles flash once | The rival's colour owns the edge of the screen. Columns are away. A tap makes it faster. 8 seconds at most |
| Something was lost | It breaks apart. A mark stays until the player acts | At most three columns: units, land, base moved. A tap goes there and the line says what it was |
| A rival holds enough land | | A flag in his colour hangs from the bar, counted from his end, with his turns beside it, for as long as he holds it. The ring says each turn how many are left. In free play the line does |
| The player holds enough land | | The line: hold it for 2 more turns. The first time the ring explains the signs behind the flag |
| A base founds itself | It rises from the ground, stones lie on its way | The line says why, and whether it is good or bad: his base fell, his land is cut in two, yours is |
| The base moved | It flies in an arc from the old tile to the new one. A rival's: the stones of its way lie there until the next command, also to the second base of a land that was cut | |
| Energy runs out next turn | The very units that will go dark show a cracked light | Energy shows the stock now and next turn. End turn shows the same sign. No question asked |

- Next turn's ore and energy, who goes dark and whether this turn wins come from one place: end the turn on a copy of the state. No second set of formulas.
- Always there: the goal, undo, end turn. On a phone under the thumb. A tap on the goal says it in words.
- No confirm window anywhere. Undo and the light of the button replace it.
- 8 seconds without a tap, or two wrong taps: the last thing the ring said stands in the line again.
- One line, two short sentences at most. All lines: `docs/interface.md`, "Words".

## View

One camera for every planet. Fixed by pictures, not by numbers.

| | |
|---|---|
| Near | 3 pixels of the picture to a unit of ground. A tile is about 62 wide: 93 CSS pixels on a phone, 186 on a desktop. Nearer where it has to be: a tile on sizes 4 to 6 is never less than 93 CSS pixels wide, and sizes 2 and 3 fill two thirds of the free width or height, whichever is less |
| Tilt | 62° above the ground at the tile in the middle. 90° would be straight from above |
| Lens | 25°, as before |
| The tile in the middle | lies 4 % of the height above the middle of the picture. On sizes 2 and 3 in the middle itself: they fit whole |

| Tried | Why not |
|---|---|
| 35°, the camera of 1.1 | A base hides two rows, a third of the picture is sky |
| 45° and 52° | The row behind the chosen unit is too thin for a finger |
| 70° | Flat again: towers and units are dots seen from above |
| 2.5 pixels to a unit | Units are as small as before |
| 4 pixels to a unit | Fewer than two rings of tiles around the unit are seen |
| Lens 40° and 55° | Tiles at the edge are stretched, no more land is seen |

| Moment | The camera |
|---|---|
| A match opens | The whole planet for 0.8 s, then down to the own base in 1.2 s. A tap ends the flight |
| The own turn | Still. It moves for a drag, for a chosen thing that is out of sight, and for the count on End. Then only as far as it must |
| The rival's turn | Each side begins at Near. It goes out, half the way, when this move and the next one do not fit in one picture, farther only for a move that needs it, and comes no nearer until the side is done |
| The ring names a place | Goes there |
| Two fingers, the wheel | Free between Near and the whole planet |
| The small planet is tapped | The whole planet, and back |

- **The small planet** stands under the pause sign: the same side of the ball, every tile a spot in the colour of its side, bases dark. So the player knows where the rest is.
- Near, white tiles have no border between them. Small ticks at their corners show where one ends.
- A picture must not take longer than in 1.1: `cargo run --release -p planet --example times`. On this camera (as of 2026-12-27, one Mac): size 4 3.0 ms, size 6 4.0 ms, as before.

## The map

Eight systems, 16 planets. Picture: [phone](interface/map-phone.png), [desktop](interface/map-desktop.png).

- Where the map goes on beyond its window a point of snow stands at that edge.
- **Tuff** first, one planet after the other. Then **four systems are open at once**, in any order. 7 planets won open Obsidian and Gabbro, 13 open Krateron. So four of the eight planets in the middle are enough to go on.
- Inside a system one planet opens the next.
- Every planet but Hirtstein, which gives nothing for now, shows what it gives before it is played, and that it was given after.

**One tree, not two.** A planet gives a skill for good. A match pays ore to learn it. The campaign fills the tree, a match climbs it. The rival on a planet already has what the planet gives: the player meets it, beats it, takes it home. Each of the four systems in the middle is one chain of the tree.

| Chain | System | Tier 1 | Tier 2 | Tier 3 |
|---|---|---|---|---|
| Units | Flint | Rank 2, from Stolpen | none | Rank 3, from Causeway |
| Energy | Amber | Panels, from Garni | Crossing, from Alcantara | Again, from Reynisfjara |
| Ore | Galena | Drill, from Fingal | Harvest, from Studlagil | Deep drill, from Takachiho |
| Towers | Granite | Tower, from Detunata | High tower, from Tojinbo | none |

- On every planet red can learn what it has found, nothing else. Played again later, a planet has more to learn.
- What was not found does not exist yet: no column, no number. On the screen of the skills it is a dark tile with its name and the planet that gives it.

## The planets

`has`: learnt by the rival at the start. Rivals and land are a start for the builder, the checks below decide. "Turns": the `par` of the score, what a player needs who plays it really well. The bots measure it, hard has its own.

| System | Planet | New idea | It gives | n, land | Rivals: how they play, hostility, has | Won by | How it is lost | Turns |
|---|---|---|---|---|---|---|---|---|
| Tuff | Stolpen | Land, ore, units | Rank 2 | 2, 14 | blue random 0 | 60 % for 1 turn | Blue has 60 % first | 8 |
| Tuff | Garni | Energy, upkeep, going dark, the first skill: a drill shuts the only way out. Raising a unit eats into the store: in turn 2 the lightning shows who goes dark, unless new land feeds him | Panels | 3, 22 | blue random 20, a drill | 60 % for 2 turns | Without Rank 2 nobody gets out. Too many units: they go dark, and Blue takes the land | 7 |
| Tuff | Fingal | Taking a base, a cut. Red has Panels and a drill, but land for two of three units: energy is ore | Drill | 3, 26 | blue short 80, Rank 2 | 60 % for 2 turns, or no other base left | Rank 2 takes the base | 6 |
| Flint | Hirtstein | None for now: a plain fight for the middle | Nothing | 4, 31 | blue short 20, Rank 2 | 60 % for 3 turns | Blue closes the middle first | 9 |
| Flint | Causeway | What cannot be beaten can be starved | Rank 3 | 4, 35 | blue short 60, Rank 2, Rank 3 | the same | One unit of rank 3 walks through | 7 |
| Amber | Alcantara | Water is no wall for him | Crossing | 4, 33 | blue short 40, Panels, Crossing; he can learn Rank 2 | the same | He lands behind the front | 9 |
| Amber | Reynisfjara | Energy buys speed | Again | 4, 35 | blue greedy 40, Panels, Crossing, Again; he can learn Rank 2 | the same | He takes two tiles for one | 12 |
| Galena | Studlagil | Spires are ore | Harvest | 4, 41, a third spires | blue short 50, Drill, Harvest | the same | He clears the wood and buys the rest | 10 |
| Galena | Takachiho | Ore wins, not land | Deep drill | 4, 31 | blue greedy 30, Drill, Harvest, Deep drill; he can learn Rank 2 | 12 ore a turn | Blue has 60 % for 3 turns | 15 |
| Granite | Detunata | A tower guards | Tower | 4, 30 | blue short 40, Tower | 60 % for 3 turns | Rank 1 stands before the tower while Blue grows | 7 |
| Granite | Tojinbo | A high tower stops rank 2 | High tower | 4, 37 | blue greedy 40, Tower, High tower | the same | The same, one rank higher | 12 |
| Obsidian | Svartifoss | Two rivals, who also fight each other | Free play | 5, 81, a ring around a sea | yellow short 40, green greedy 20, Drill each; both can learn Rank 2 | 50 % for 3 turns | One of them eats the other | 16 |
| Obsidian | Postpile | A mountain in the middle | Size 6 in free play | 5, 72 | yellow short 40, green short 60, Rank 2 and Panels each | 50 % for 3 turns | The other two meet behind the mountain first | 23 |
| Gabbro | Aldeyjar | One wide way, one thin | A third rival in free play | 5, 65 | blue greedy 40, Rank 2, Tower; a tower shuts his end of the thin way | the same | The thin way was left open | 19 |
| Gabbro | Jusangjeolli | Three arms, one middle | The sharpest rivals in free play | 6, 85 | two: greedy 50, yellow Rank 2, green Panels | the same | The middle is lost | 20 |
| Krateron | Krateron | All four colours, one organ | The end of the story, the title in full light | 6, 109 | yellow and green greedy 20, blue greedy 50 with far more ore, one whole chain each | the same | Blue grows too large | 29 |

- Red starts with what the planet needs: ore for one skill and one unit at least. From Flint on Rank 2 is learnt at the start, so that the new idea is the next step.
- All land is in reach on foot. Each map is the same seen from every base, and every base lies within 50° of the middle, so that the first picture shows them all. What differs is what a side starts with.
- The maps of 1.1 may be used again: Hirtstein that of level 11, Causeway 9, Svartifoss 13, Postpile 14, Aldeyjar 15, Jusangjeolli 17.
- Who has won a level of 1.1 has won the planet that took its name, `was`: Stolpen 1, Garni 2, Fingal 3, Hirtstein 4, Detunata 6, Causeway 9, Svartifoss 12, Postpile 13, Aldeyjar 14, Jusangjeolli 17, Tojinbo 19, Studlagil 20, Takachiho 21, Alcantara 22, Reynisfjara 23. Krateron is new for all. Such a win has its coin but no score, and its planet looks as it begins.

## Who speaks

The ring, and in the stories of `docs/story.md` two or three figures in turns. Each line has one who says it and a mood. They stand in the same place: one sinks, the next rises, and his name stands on the plate. Who has no own drawing yet has the closest one. Which drawing stands for whom is in one place, `crates/game/src/play/figure.rs`.

The ring is a ring of light on a stand, and its voice is the wave in it. What it is: `docs/story.md`. Eight moods, by the moment: `skill` thinking, `energy` worried, `dark` angry, `base` surprised, `warn` and `count` alarm, a win glad, a loss low, all else calm. Picture: [phone](interface/talk-phone.png), [desktop](interface/talk-desktop.png).

- It is dry and short. Two sentences at a time, no exclamation mark, no praise for nothing.
- They speak at a moment, about what is on the screen just then. Each moment once, never twice in a row, never while something moves.
- What was heard is kept. On a planet that was won he is silent at the start. A win of 1.1 does not count for that: who comes from there has not met what it teaches now, and the map puts the first such planet in hand.
- What the player did unasked, a skill learnt, a unit bought, he does not explain any more.
- A tap on what his last word speaks of ends it and chooses that thing.
- A planet without words for a moment takes those of the first planet that has them. Not for `begin`, `rival`, `falls` and `holds`: they belong to their planet.
- The last word of the guide is the help later, never that of another figure.
- Everything he taught can be read again in the guide.

| Moment, `say` | When |
|---|---|
| `begin` | before `start`, on the planet of a system that is opened first, and never again. It stands at the top of the system's file |
| `start` | the flight down has ended. Up to three talks one after the other |
| `claim` | the first tile was taken. Said once on each planet that has words of its own for it |
| `ore` | the base can pay for something for the first time |
| `skill` | a skill can be paid for the first time |
| `energy` | next turn there is too little energy |
| `dark` | a unit went dark |
| `rival` | the first turn of a rival is over |
| `base` | an own base has fallen |
| `falls` | the player has taken a base of a rival, once on each planet |
| `holds` | a rival holds enough land for the first time on this planet. `count` follows at once |
| `count` | a rival holds enough land: every turn, before all else. `{who}` and `{when}` are filled in |
| `hold` | the own land is enough and has to be held |
| `warn` | a rival lacks two tiles or less, where the goal has not to be held |
| `win` | on the screen of the end, at the first win |
| `loss` | on the screen of the end, one line of the rival, then the advice. It stands at the top of the system's file |

`warn`, `count` and `hold` are said by the guide only.

The advice at a loss is the same everywhere. The first line that fits:

| What the match shows | The ring |
|---|---|
| Two own units or more went dark | Your units starved. Count the energy before you buy. |
| The last base fell | He came past rank 1. Keep a rank 2 beside the base, or strike first. |
| The winner bought more units | He had more units. Each one takes a tile a turn. |
| 5 ore or more were left | You kept your ore. In the store it does nothing. |
| else | He was faster. Look at the small planet and take the empty side first. |

### His words

`card` stands on the map. Numbers of tiles are those of the finished map.

| Planet | Card | `start` | `win` |
|---|---|---|---|
| Stolpen | One base, one rival. Learn to walk here. | All planets once shared one light. / It broke into four colours. You are the red one. / Tap your unit. The tiles that rise are those it can take. | The first light is back. From now on you can learn Rank 2. |
| Garni | One gate, little energy. Somebody will go dark. | His drill shuts your only way out. Rank 1 cannot take it. Rank 2 can. / Pay ore to learn Rank 2, then raise a unit. What you learn lasts for this planet. / Units eat energy, land gives it. Raise both, and one goes dark. | Panels slept under this ice. They feed two. Take them with you. |
| Fingal | Blue has rank 2. Watch your base. | Rank 2 walks into bases. His can take yours. / Learn it here too, raise a unit, and take his base first. / Your drill turns 3 energy into 2 ore. You know Panels here: each feeds two. | Three planets sing. The drill is yours, and four ways are open. |
| Hirtstein | Blue holds the middle. Go around him. | He holds the middle with rank 2. Take the land around it. | The middle is yours. On to Causeway, where rank 3 stands. |
| Causeway | One rank 3 stands there. Nothing you have beats it. | Do not fight it. It eats 2 energy and 1 ore a turn. Cut the rock behind it. | Rank 3 is yours. Feed it well. |
| Alcantara | Water between the lands. Blue steps over it. | He crosses one tile of water, you do not yet. A unit on your shore keeps him out. | Crossing. One tile of water is no wall any more. |
| Reynisfjara | Blue moves twice when he has the energy. | Each second move costs him more. Take his panels and he slows down. | Again. Spend energy, move twice. |
| Studlagil | Spires all over. Blue lives on them. | He earns 2 ore for each spire he clears. Leave him few. | Harvest. Wild rock pays you now. |
| Takachiho | Here ore wins. 12 a turn, before Blue has the land. | Ore wins here, not land. Look at the bar: 12 a turn. / A drill gives you 2 and him 3. Six drills do it. / They need energy, so take land from him. | Deep drill. One more ore from each. |
| Detunata | Blue sits behind a tower. Rank 2 walks past it. | A tower guards its tile and those beside it. Rank 1 stays out. | Now you can hide too. Each tower costs more than the last. |
| Tojinbo | High towers stop rank 2. Go around them. | A high tower stops all but rank 3. But a tower takes no land. You do. | High tower. Put it where he always comes. |
| Svartifoss | Yellow and Green. They fight each other too. | Two rivals. Let them meet, and take what stays open. | Planets without a name are open to you. Pick a number. |
| Postpile | A mountain in the middle, two large rivals. | They start larger than you. The mountain is your wall. | Larger free planets are yours. |
| Aldeyjar | A ring around a sea. One wide way, one thin. | He comes over the wide way. The thin one is yours to close. | A third rival can join a free planet now. |
| Jusangjeolli | Three arms meet in one middle. | Who holds the middle holds all three. | The sharpest rivals will play with you now. |
| Krateron | The great organ. All three wait there. | Here the light broke. Each of them holds a part. / Bring it together, red one, before Blue does. | Listen. / All columns, one light. |

The other moments, first heard on the planet named:

| Moment | Planet | The ring |
|---|---|---|
| `claim` | Stolpen | That land is yours now. A unit moves once a turn. |
| `ore` | Stolpen | This base is yours. It gives 1 ore a turn, and ore buys units. |
| `rival` | Stolpen | Blue takes land too. Hold 9 of 14 tiles before he does. |
| `warn` | Stolpen | He has almost enough. Take land from him, now. |
| `skill` | Garni | You have ore for a skill. The column in the middle opens them. |
| `energy` | Garni | Look at the lightning. Next turn it runs out, and a unit goes dark. |
| `dark` | Garni | That light is gone. Fewer units, or more land. |
| `count` | Garni | Blue wins in 2 turns. Take more land than he can take back. |
| `hold` | Garni | That is enough land. Now hold it until every sign behind the flag is lit. |
| `base` | Fingal | Your base fell. A new one stands, poorer. Guard it. |

## Score and coins

Shown when a planet is won: [phone](interface/win-phone.png), [desktop](interface/win-desktop.png). The rules: `docs/rules.md`, R-STAT-03 and 04.

- **Score**: 100, less 3 for each unit lost, 10 for each base lost, and for turns over the good number a part of 50: twice as many take 50. Never below 10. Who meets the goal and plays on pays for no turn after that one, but for each unit and base he still loses. 100 is for a planet played really well, a first win is worth 60 to 90. The three rows are shown, and the ring says of the one that took most: "In 9 turns it is worth more." Or: "With no unit lost", "With no base lost". The best is kept and stands on the card of the map.
- **Coins**: 1 for a planet in Tuff, Flint, Amber, Galena and Granite, 2 from Obsidian on. **Hard** gives 1 more. 37 in all. Each is given once.
- **Easier**, after a loss: the same match with 5 ore more. A hard one stays hard. The win counts like any other.
- Coins are counted and shown. Nothing can be bought with them yet.

## Hard

Opens for a planet when it is won. The same map, every rival one step sharper (random, short, greedy; a greedy one gets hostility +20), and one thing that is new:

| Planet | The second time |
|---|---|
| Stolpen | Blue starts with two units more |
| Garni | Red knows Rank 2, but starts with 1 ore. Blue starts with a unit and 2 ore more |
| Fingal | Blue starts with a unit of rank 2 at the neck |
| Hirtstein | Blue has Rank 3 too, and starts with 2 ore |
| Causeway | Two units of rank 3, and Blue starts with 2 ore |
| Alcantara | The way around is under water |
| Reynisfjara | Blue starts with 20 energy |
| Studlagil | Spires spread twice as fast |
| Takachiho | 15 ore a turn. Blue has Rank 2, Red starts with 5 ore |
| Detunata | Three towers |
| Tojinbo | The base has a high tower too. Blue starts with 16 ore |
| Svartifoss | Both start with Rank 2 |
| Postpile | Red starts with 1 ore |
| Aldeyjar | Blue has Crossing: water closes nothing |
| Jusangjeolli | A third rival in the middle, and Yellow starts with more |
| Krateron | 60 % for 5 turns, and Blue starts with more ore, the other two with less |

## A level as text

`crates/rules/levels/map.txt` holds the systems, `crates/rules/levels/<system>.txt` the levels of one. All lines of 1.1 stay, these are new:

| Line | Means |
|---|---|
| `system flint Flint needs 3` | in `map.txt`: file, name, how many planets must be won. Then `planets 34 35`, in the order they open |
| `checked` | at the top of a system's file: its planets are finished, the bots test them in `cargo x check` |
| `gives tower` | what the win gives, if anything: a skill, or `free`, `size6`, `rivals3`, `sharp3`, `end` |
| `card <text>` | what the map says. `\|` breaks the line |
| `say <moment> <who> <mood>: <text>` | who: `ring`, `hood`, `machine`, `officer`, `lady`, `commander`. Moods: `calm`, `glad`, `low`, `thinking`, `surprised`, `worried`, `angry`, `alarm`. Without both it is the ring. Several of one moment follow each other. `say begin` and `say loss` stand at the top of a system's file |
| `par 13` | the good number of turns, `hard par 15` where hard has another |
| `coins 1` | for the win. Hard is always 1 more |
| `was 4` | a level of 1.1. Who has won it has won this planet. The list stands under "The planets" |
| `race yellow saucer` | how the base, the drills and the panels of a side look: `shell`, `saucer`, `keep`, `fortress`, `tether`. No line: `basalt`. Rules, prices and rivals are the same for all |
| `hard <line>` | played hard, this line takes the place of the line that starts with the same word, for `stock`, `rival`, `learnt` and `skills` with the same side too |
| `skills blue rank2 rank3` | what one side can learn. Red's list in the file is the least the planet needs, and what red has `learnt` must stand in it. In the game all that was found takes its place |

- New planets have new numbers, 31 to 46. **The 23 levels of 1.1 stay in `campaign.txt`**, so that an old save opens and an old match goes on. Nobody sees them on the map.
- A match keeps what red had found when it began. So it plays the same again.

## The guide

In the pause, and from the map. One page for each thing: a small real scene that moves, a name, two or three lines. Picture: [phone](interface/guide-phone.png), [desktop](interface/guide-desktop.png). A page is there from the moment its thing was met.

| Page | Text | From |
|---|---|---|
| Land | A unit takes one tile a turn, beside your land. On the way it walks up to 4 tiles through your own. | Stolpen |
| Ore | Your base gives 1 ore a turn, a drill 2. Everything costs more, the more of it you have. | Stolpen |
| Units | Rank 1, one pipe, takes empty land, a rival's too. Rank 2, two pipes, takes rank 1, drills, towers and bases. Rank 3 takes all. | Stolpen |
| Energy | A free tile gives 1, panels give 2. Units eat 1 or 2, a drill 3. Too little, and units go dark. | Garni |
| Skills | A planet you win gives a skill for good. In a match you pay ore to learn it. Each one makes the next dearer. | Garni |
| Bases | Rank 2 can take a base. A new one is founded where a tile is free. Land that is cut off founds its own. | Fingal |
| Towers | A tower guards its tile and your tiles beside it, like a unit of rank 1. Rank 2 walks past it. A high tower stops rank 2 as well. | Detunata, or Svartifoss or Aldeyjar if that comes first |
| Win and lose | Hold land up to the flag, on most planets for 3 turns. Or leave no rival a base. You lose when a rival does it, or when no land is left for your base. | Stolpen |

## Free play

A planet from a number, `crates/rules/src/make.rs`. Size, rivals and how sharp they are are its first three digits. The same number is the same planet on every device. Svartifoss opens it with size 4 and 5, one or two rivals, sharp 1 and 2. Postpile, Aldeyjar and Jusangjeolli give the rest. Who had it in 1.1 keeps all of it.

- **Fair.** The ball is turned or mirrored so that one side lies on the next: every side sees the same land, spires, base and unit. What is left is who begins.
- Bases lie as far apart as all of them fit within 50° of the middle. On size 4 that is too near for four sides: whoever began won 58 %, the one beside it 2 %. So size 4 has two rivals at most.
- 36 to 44 % of the ball is land. One continent, or in 4 of 10 a strait between the sides with one bridge over the middle. All land is in reach on foot. About one tile in nine is spires, in groups.
- All ten skills for every side, also those red has not found. One unit of rank 1, 5 ore and 5 energy for each side.
- Red is basalt. Each rival gets one of the other five races from the number of the planet, no two the same: `races` in `crates/game/src/free.rs`. A race is a look. What is taken gets the look of its new side, a kept match keeps its races.
- Sharp 1: random, hostility 30. 2: short, 40. 3: greedy, 50, as good as the good bot, which then wins its share and not 60 %.

60 planets of each kind (bot, 2026-12-28). Equals: all sides are the good bot, red begins. The rest up to 100 % had no winner after 100 turns.

| Size, sides | Land | Equals win, in the order of their turns | Good bot wins against sharp 1, 2, 3 | Usual turns |
|---|---|---|---|---|
| 4, 2 | 59 to 71 | 56, 43 % | 100, 100, 66 % | 14, 17, 20 |
| 4, 3 | 60 to 72 | 30, 40, 28 % | 100, 71, 31 % | 16, 26, 24 |
| 5, 2 | 90 to 110 | 51, 40 % | 100, 100, 50 % | 18, 21, 21 |
| 5, 3 | 90 to 111 | 51, 23, 21 % | 100, 98, 41 % | 19, 32, 30 |
| 5, 4 | 90 to 112 | 26, 11, 15, 15 % | 100, 76, 20 % | 21, 38, 38 |
| 6, 2 | 131 to 159 | 51, 36 % | 100, 96, 63 % | 22, 23, 25 |
| 6, 3 | 130 to 160 | 40, 25, 25 % | 98, 88, 31 % | 24, 27, 38 |
| 6, 4 | 131 to 161 | 13, 20, 20, 20 % | 98, 85, 23 % | 27, 39, **48** |

**In bold: 3 turns over the limit of 45.**

- With two sides whoever begins wins more. 1 ore more for the other turns it around, 38 to 49 % on size 5: so all start the same.

## Three checks without a person

They cost little and find what is confusing, dead, too long or unfair. No bot proves fun.

**A. Bots.** `cargo x play`, no pictures, seconds.

| Who plays | Where | Pass |
|---|---|---|
| Nobody: red only ends its turns | every planet | loses, in 40 turns at most. So each can be lost |
| Follows the lights: only what is ready, in random order, learns as soon as it can pay | Stolpen, Garni, Fingal | wins 80 to 97 % |
| The same, with the three skills of Tuff | the first planet of Flint, Amber, Galena, Granite: a newcomer may choose any | wins 30 to 95 % |
| The good bot with the three skills of Tuff | Flint, Amber, Galena, Granite | wins 60 to 95 %, on the first planet of each 60 % or more |
| The good bot with all ten | Obsidian, Gabbro, Krateron | wins 50 to 90 % |
| The good bot with all ten | every planet, hard | wins 35 to 75 % |
| The good bot | everywhere | 45 turns at most. `par` is the turn in which the fastest quarter of its wins ends, normal and hard. On Garni it never learns Rank 2: there `par` is a turn less than the lights need |
| The good bot, `cargo x play free`, 200 planets of each kind | free play | wins 60 % or more against sharp 1 and 2, 45 turns at most |
| First picture | every planet | the own base and unit in it, tiles of 44 CSS pixels or more |

- From random to greedy is a cliff. Short, greedy with three commands a turn, is the step between.
- The ore a greedy rival starts with decides more than his hostility. Tune that first.

**B. Cold eyes.** Somebody who knows neither rules nor code gets one picture of 390 × 844 and answers: which is my base, where is the rival, what can act, where may the chosen unit go, where may it not go and why, how do I win, how could I lose, what would you tap next. Pass: 7 of 8, the first two always. On the map: what is open, what does this planet give, where are my coins.

**C. Blind play with a diary.** The same kind of player starts the game for the first time, plays the three planets of Tuff and one more of their own choice by picture and tap, and writes one line a turn: I want … because …

| Measure | Pass |
|---|---|
| Stolpen | won or lost in 40 taps, and the diary says why |
| Refused taps | 1 in 10 at most |
| The new idea of a planet | used by turn 3 |
| After Tuff | says in own words: how one wins, how one loses, what ore and energy are for |
| Something worth seeing | in every second turn |
| The diary | names a goal on the map in 8 of 10 turns |

### What they found

2026-12-27, three players who saw only pictures. The third played after the mending.

| | First two | Third |
|---|---|---|
| Tuff | won, 34 to 54 taps a planet | won, 37 to 54 |
| The planet of their choice | Alcantara, lost in turn 4, "out of nowhere" | Studlagil, 23 of the 25 tiles in turn 6, when the 60 taps were over |
| Refused taps, taps that did nothing | 6 of 378 | 3 of 189 |
| The count | "I had to guess what the signs are" | "Hold it for 1 more turn. Clear" |
| Would play on | yes, but not after one more loss without a warning | yes, a few more |

- Limits not held: Tuff needs up to 54 taps, not 40. The three did not see how one loses before it happened to them.
- By hand, on the same rules: Studlagil won in turn 8, Svartifoss in turn 12.

A runs in `ci`. B and C run once at the end of a milestone, never on a pull request.
