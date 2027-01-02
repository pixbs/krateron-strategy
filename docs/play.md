# What the player sees and learns

Version 1.1 showed a planet from far away and said almost nothing. It was hard to see, and nobody told why one wins or loses. So the game comes near, and it speaks. Numbers marked "bot" were measured with the real rules.

**The story in one breath.** Half of basalt follows another leader. The player leads the rest: wins the first planet back, makes basalt one people again, then goes on through five more galaxies, with Ring and later Hood beside them. One planet is one match.

The campaign, six short stories, who says what and why a planet is fought for: [story.md](story.md).

## The loop

What the player has to understand, in this order, by playing it.

| What | Where it is seen |
|---|---|
| Land. A unit takes one tile a turn | The tile turns red, the bar of land grows |
| Ore. The base gives it, drills give more | The store, with what comes next turn |
| Units. Each costs 1 ore more than the last | The price on its key |
| Energy. Free land gives it, units eat it. Too little, and units go dark | The store, a cracked light over the unit |
| Bases. Rank 2 walks into one. The player's can fall too | The ring, "something was lost" |
| The end. Who holds the land up to the line for 3 turns has won, whoever it is | The bar around the planet, a line for each side that has enough |

**Every planet can be lost**, the first one too. Two ways: a rival holds enough land for long enough, or the last own base falls and no tile is free for a new one.

## Signals

The same everywhere. Each has motion or shape, never colour alone. **What can be done is bright**, on the planet as in the interface.

| Signal | Looks like | Means |
|---|---|---|
| Ready | The squad stands, breathes and looks around, a stone of light hops over it. Over a base that can buy, ore hops | This can do something useful now |
| Done | All three are on their knees and still, their heads are dark, only the lines of the rank burn. Only squads of the side whose turn it is: all others stand, in their colour | Nothing more this turn |
| Chosen | Lines in the side's colour run from the border of the tile inwards | This is in hand |
| Bright | The tiles stay as they are. All others are dark. The border of the own land runs on through them: inside it is a walk, beyond it is new land | Tap here: it goes there, and what is not yours becomes yours |
| Target | The sign of a target hops over a bright tile | Tap here and something of the rival is gone |
| Closed | A dark tile with a lock and the rank it needs, or a high tower where nobody gets in | A tap says why |

How they are drawn: `docs/interface.md`, "Marks on the ground". Picture: [phone](interface/match-phone.png), [desktop](interface/match-desktop.png).

- **Useful** is stricter than legal. A unit is ready when it can claim, fight or rank up. Walking inside its own land is legal but not ready. A base is ready when it can sell a unit, on own or on new land, and no unit goes dark next turn. Where no base is ready, land is: for panels or a drill that make no unit go dark, or a tower that shuts out a rival's unit of rank 1. Then nothing hops, but End turn does not beat yet. `useful` in the rules answers all three.
- A claim that joins two own realms has the sign `link` over the tile. Units do not merge.
- At most three kinds of hint at one time.

## Every moment of a turn

| Moment | On the planet | In the interface |
|---|---|---|
| The ring speaks | The planet turns to what it speaks of. Nothing hops | Keys are away. It stands at the left behind a white sheet with its words. A tap shows all letters, the next one goes on, Skip ends it, the pause opens. In the middle of a turn a tap on a tile sends it away and counts for the tile |
| Nothing chosen | Over what is ready something hops, all else is still | End turn is quiet. A key for each unit that can act and each base that can buy, with its ore where there are several, `Build` if only land can. A tap on one chooses it |
| A unit chosen | Its lines, where it can go, all else dark, the own base and own towers too | Its name and one line. One key: rank up, with the price |
| A base chosen | Its lines, where a new unit can stand, on own land and on any other beside it that rank 1 may enter, a rival's too. `target` over his panels. All else dark | Its name and one line: on own land the unit can still move, on new land it has moved. One key: unit, with the price. The tiles are bright at once. A tap on one buys it. The new unit is chosen, but not where it has moved: there it kneels and nothing is chosen. The base and the towers are never among them |
| An own empty tile chosen | Its lines. While a key is pressed, its ghost stands on the tile | Its name and one line. Up to three keys: tower, panels, drill, each with picture and price. While one is pressed the plate says what changes a turn |
| An own tower chosen | Its lines. The tiles it guards are bright, all else dark | Its name and one line. One key: high tower |
| Too dear | Nothing hops over the base | The key is night and keeps its price. A tap shakes it, and the line says what is missing |
| A purchase would starve a unit | That unit shows a cracked light | The energy of next turn is below zero in the store, its sign is the broken one, the line says how many units go dark. Still allowed |
| A tap that does nothing | | One line says why: guarded, too far, water, done for this turn. A second tap on a rival's unit gets the same answer |
| Nothing left to do | The planet is calm | The star of End turn is large and beats. It is the only thing that moves |
| The goal is met | The own land lights up from the base outwards | A key Win of its own, away from End turn, as long as the goal is met: R-VIC-05. It is the only next step. The plate says `You can win` until the first own action, one time in a match. End turn plays on |
| Nobody can go on: R-VIC-07, or nothing has changed for ten rounds: R-VIC-08 | | The plate says it at the start of the last turn: `Nobody can go on`, and that he has lost after it, however much land he holds. It comes before all other news. If a step back from the border lets a rival in, it says that too: then the match goes on. The receipt says why it is lost |
| All land is his | | The match is won with the last tile, no button is needed |
| A rival's thing tapped | Its lines and the tiles it can reach in his colour, all else dark. Own units it can take show a target | Its name, and which rank takes it. If a unit of the player has that rank but cannot do it now: that it is too far away or done |
| The rival's turn | The camera goes to each move. A line from start to end. Changed tiles flash once | The rival's colour owns the edge of the screen. The only key is Faster. 8 seconds at most |
| The match begins | | After the ring has spoken the line says the goal and how far one is, until the first tap. Where a lesson waits it takes the place after 5 s |
| Something was lost | It breaks apart. A mark stays until the player acts. The tiles a rival took have a wide border in his colour until the first tap | No key. The plate says at once what is gone, who took it and with which rank, which units were cut off with no room for a base, and which had no energy. If a rival wins soon or the land is cut, but no unit fell with it, that comes first, the losses with the next tap. They stay until the first own action. A tap on a marked tile says what stood there and who took it |
| A rival holds enough land | | A line in his colour lies across the bar, counted from his end, for as long as he holds it. The ring says each turn how many are left. In free play the line does |
| The player holds enough land | | The line: hold it for 2 more turns. The first time the ring says what to do |
| Land is cut off with no room for a base | Its units break apart, and it is nobody's in the same picture | A rival's: the line says how many units he lost, and why |
| A base founds itself | It rises from the ground, stones lie on its way | The line says why, and whether it is good or bad: his base fell, his land is cut in two, yours is |
| The base moved | It flies in an arc from the old tile to the new one. A rival's: the stones of its way lie there until the next command, also to the second base of a land that was cut | |
| Energy runs out next turn | The very units that will go dark show a cracked light | Energy shows the stock now and what the turn takes, those units counted as if they ate: `0-1`, with the broken sign. No question asked |

- Next turn's ore and energy, who goes dark and whether this turn wins come from one place: end the turn on a copy of the state. No second set of formulas.
- Always there: the goal, undo, or close while something is chosen, end turn. On a phone under the thumb. A tap on the goal says it in words.
- No confirm window anywhere. Undo and the star of End turn replace it.
- 8 seconds without a tap, or two wrong taps: the last thing the ring said stands in the line again. How the planet is turned is never said to who has dragged it once.
- One line, two short sentences at most. All lines: `docs/interface.md`, "Words".

## View

One camera for every planet. Fixed by pictures, not by numbers.

| | |
|---|---|
| The middle | The middle of the whole ball lies in the middle of what the interface leaves free. Coming nearer, the picture goes to a spot 30° above it, and from Near on it stays there: there all that stands is upright. What is chosen and what a rival does come to this spot |
| Height | Straight above the middle of the ball, from far to near. Nearer only makes the planet larger, nothing tilts. What a finger or the wheel holds stays under it |
| Whole | The ball and what stands on it fill 92 % of the free width or height, whichever is less |
| Near | 3 pixels of the picture to a unit of ground. A tile is about 62 wide: 93 CSS pixels on a phone, 186 on a desktop. At least 1.5 times nearer than the whole planet |
| The nearest | 9 pixels to a unit, three times nearer than Near. |
| Lens | 25°, as before |

Until 2026-12-27 a match was played at Near from 62° above the ground. The approved interface shows the whole ball in the middle, so the tilt went. The 30° are `RISES` in `crates/planet/src/camera.rs`; 0 keeps the middle of the ball in the middle.

| Moment | The camera |
|---|---|
| A match opens | On the whole planet, and it stays there. It is turned to the own base and units: 30° from the middle at most, or as near as every rival's base stays within 68° |
| The own turn | Still. It moves for a drag, for a chosen thing that is out of sight, for the ring as below, and for the count on End. Then only as far as it must, and as near as before. On the whole planet a tap on a tile under 44 points comes nearer first, once, and not if what is chosen can go there |
| The rival's turn | As near as the player was. It turns to this move and to the next one, if both fit in one picture. What this move takes is never at the rim: its tile is at least half as wide as from right above. It goes out only for a move that does not fit, and comes no nearer until the side is done |
| The ring names a place | Goes there, so that it lies beside the ring, and back when all is said |
| Two fingers, the wheel | Free between the whole planet and the nearest |
| Key M | The whole planet, and back |

- Near, white tiles have no border between them. Small ticks at their corners show where one ends.
- A picture must not take longer than in 1.1: `cargo run --release -p planet --example times`. On this camera (as of 2026-12-27, one Mac): size 4 3.0 ms, size 6 4.0 ms, as before.

## The map

Six galaxies, 21 planets. Picture: [phone](interface/map-phone.png), [desktop](interface/map-desktop.png). The names of the galaxies are placeholders, their stories stand in `docs/story.md`.

- One space, three distances: all galaxies, one sun, one planet. A tap goes nearer, one key goes out, each step is one flight. `docs/interface.md`, "Map".
- From the title the next planet is near: two taps to its match. After a match the map shows its sun, and after a win that opens a galaxy that one.
- **Tuff** first, one planet after the other. It opens Obsidian, and that opens Galena, Amber and Flint, in any order. Any two of these three open Granite.
- A galaxy: an entrance, two planets in any order, a final one. Galena and Granite have no entrance. The final planet has a ring and the outermost orbit. Who has won it has won the galaxy.
- A closed planet says what must be won first.
- A planet that gives something shows it before it is played, and that it was given after. The others show only their coins, once they are near.
- A save from the map of eight systems keeps all that was found, open or earned.

**One tree, not two.** A planet gives a skill for good. A match pays ore to learn it. The campaign fills the tree, a match climbs it.

| Chain | Tier 1 | Tier 2 | Tier 3 |
|---|---|---|---|
| Units | Rank 2, 31 | none | Rank 3, 35 |
| Energy | Panels, 32 | Crossing, no planet | Again, no planet |
| Ore | Drill, 33 | Harvest, 38 | Deep drill, 50 |
| Towers | Tower, 40 | High tower, 41 | none |

- On every planet red can learn what it has found, nothing else. Played again later, a planet has more to learn.
- What was not found does not exist yet: no key, no number. On the screen of the skills it is a dark hexagon with its name and the planet that gives it, if one does.

## The planets

A block for each galaxy, and in it all that belongs to its planets. `has`: learnt by the rival at the start. "Turns": the `par` of the score, what a player needs who plays it really well. The bots measure it, hard has its own. `card` stands on the map. The checks below decide.

- Red starts with what the planet needs: ore for one skill and one unit at least. After Tuff Rank 2 is learnt at the start, so that the new idea is the next step.
- All land is in reach on foot. Each map is the same seen from every base, and every base lies within 50° of the middle, so that the first picture shows them all. What differs is what a side starts with.
- **Hard** opens for a planet when it is won. The same map, every rival one step sharper (random, short, greedy; a greedy one gets hostility +20), and one thing that is new.
- Who has won a level of 1.1 has won the planet that took its place, `was`: 31 of 1, 32 of 2, 33 of 3, 34 of 4, 40 of 6, 35 of 9, 42 of 12, 43 of 13, 44 of 14, 45 of 17, 41 of 19, 38 of 20, 39 of 21, 36 of 22, 37 of 23. Such a win has its coin but no score, and its planet looks as it begins.
- 46 is not on the map. It waits for a later galaxy in `krateron.txt`. Who has won it keeps its coins.

### Tuff, home

Open from the start. One planet after the other. Blue is the other half of basalt. The last win ends with the message of Hood, and that opens Obsidian. `tuff.txt`.

| Planet | New idea | It gives | n, land | Rivals: how they play, hostility, has | Won by | How it is lost | Turns |
|---|---|---|---|---|---|---|---|
| 31 First steps | Land, ore, units | Rank 2 | 2, 14 | blue random 0 | 60 % for 1 turn | Blue has 60 % first | 4 |
| 32 The closed gate | Energy, upkeep, going dark, the first skill: a drill shuts the only way out. A unit of Red stands on an own drill, which gives no energy. Raising a unit eats into the store: in turn 2 the lightning shows who goes dark, unless new land feeds him | Panels | 3, 22 | blue random 20, a drill | 60 % for 2 turns | Without Rank 2 nobody gets out. Too many units: they go dark, and Blue takes the land | 5 |
| 33 The other leader (final) | Taking a base, a cut. Red has Panels and two drills, but land for two of three units: energy is ore. Blue has no ore and learns Rank 2 late, so who goes for his base at once gets in | Drill | 3, 26 | blue random 80, can learn Rank 2 | 60 % for 2 turns, or no other base left | Rank 2 takes the base | 4 |

| Planet | Card | `start` | `win` |
|---|---|---|---|
| 31 | Half your people left. Win the first planet back. | Good, you are awake. I am Ring. I help you lead our people. / Half of them follow another leader now. Look for the blue light. / This is your unit. Tap it. It can go to every bright tile. | The first planet is back. From now on you can learn Rank 2. / Two to go. Now they know that we are coming. |
| 32 | Their drill shuts the gate. Panels sleep under the ice. | Their drill shuts your only way out. Rank 1 cannot take it. Rank 2 can. / Pay ore to learn Rank 2, then raise a unit. What you learn lasts for this planet. / Units eat energy, land gives it. Raise both, and one goes dark. | Panels slept under this ice. They feed two. Take them with you. / Some of their units came over to us. They are tired of this. |
| 33 | Their leader has a base here. Take it, or lose yours. | Their leader has the main base here. Rank 2 walks into bases. Theirs into yours too. / Learn it here too, raise a unit, and take their base first. / Your drill turns 3 energy into 2 ore. You know Panels here: each feeds two. | Basalt is one people again. The drill is yours. / Their leader asked for work. I said: count the spires. / A message. Somebody called Hood. He says it is urgent, and very sad. |

| Planet | Hard, the second time |
|---|---|
| 31 | Blue starts with a tile, a unit and 1 ore more. Red has 3 ore more |
| 32 | Red knows Rank 2, but starts with 1 ore and without a drill. Blue starts with a unit and 2 ore more |
| 33 | Blue plays greedy, has Rank 2 and 7 ore, starts with a unit of rank 2 at the neck, and 60 % has to be held for 3 turns |

The other moments, first heard here:

| Moment | Planet | The ring |
|---|---|---|
| `claim` | 31 | That land is yours now. A unit moves once a turn. / Drag the planet to turn it. There is land on the far side too. |
| `ore` | 31 | This base is yours. It gives 1 ore a turn, and ore buys units. |
| `rival` | 31 | Blue takes land too. Hold 9 of 14 tiles before they do. |
| `warn` | 31 | They have almost enough. Take land from them, now. |
| `skill` | 32 | You have ore for a skill. The key Skills opens them. |
| `energy` | 32 | Look at the lightning. Next turn it runs out, and a unit goes dark. |
| `dark` | 32 | That light is gone. Fewer units, or more land. |
| `count` | 32 | Blue wins in 2 turns. Take more land than they can take back. |
| `hold` | 32 | That is enough land. Now hold it until you can win. / Hold it for 1 more turn, then you win. |
| `founds` | 32 | Nobody built that base. Land without one founds it by itself, yours too. |
| `poor` | 33 | You have energy to spare, and little ore. A drill turns 3 energy into 2 ore each turn. |
| `base` | 33 | Your base fell. A new one stands, poorer. Guard it. |

### Obsidian, the stealth keep

Opens after Tuff. `obsidian.txt`. Blue has the buildings of the stealth keep. Red has Rank 2, Panels and Drill, no more. The words are those of `docs/story.md`; before a match the ring adds the line below.

| Planet | New idea | It gives | n, land | Rivals: how they play, hostility, has | Won by | How it is lost | Turns |
|---|---|---|---|---|---|---|---|
| 47 The meeting | Two ways around a lake: who strikes on one leaves the other open | Nothing | 3, 20 | blue random 40, Rank 2 | 60 % for 3 turns | Blue is faster around the lake | 4 |
| 34 The lookout | All ways meet in the middle, and Blue has it, with rank 1 | Nothing | 4, 31 | blue short 40, Rank 2 | 60 % for 3 turns | Blue keeps the middle and takes the arms | 8 |
| 48 The quiet planet | Energy wins. Spires grow on empty land, but not on panels. Blue has rank 1 only and grows fast | Nothing | 4, 31, 25 spires | blue greedy 0, Panels | 13 energy a turn | Blue has 60 % for 3 turns | 5 |
| 49 The stolen base (final) | Each base lies in a keep with one door. A tower guards half of Blue's keep, not the door and not the base. He has to come out: who stands in the door shuts him in | Free play | 4, 29 | blue short 40, a tower; he can learn Rank 2 | 70 % for 3 turns | Blue learns Rank 2 and walks into the open base of Red | 7 |

| Planet | Card | The line of the ring | In the match |
|---|---|---|---|
| 47 | A lake, and two ways around. One base, one rival. | Two ways lead around the lake. Strike on one, and guard the other. | `rival` |
| 34 | Who holds the middle sees every way. Blue holds it. | All ways meet in the middle. Rank 2 drives his units out. | `claim` |
| 48 | Here energy wins. 13 a turn, before Blue has the land. | Win with 13 energy a turn. Spires grow on empty land, but never on panels. | `claim` |
| 49 | Get his base back. One tower guards it, but not the door. | A tower stops rank 1 and 2 on its tile and beside it. The door and the base lie open. | `falls` |

| Planet | Hard, the second time |
|---|---|
| 47 | Blue plays greedy. One of his units has rank 2, and he starts with 4 ore more |
| 34 | A unit of rank 2 stands in the middle, and Blue starts with 1 ore more |
| 48 | Spires spread twice as fast, and Blue starts with 5 ore more |
| 49 | Blue has Rank 2 and Rank 3. He starts with 1 ore more, Red with 3 |

### Galena, the saucer

Opens after Obsidian. `galena.txt`. The machines never answer, but for the last question. Each planet has one line of the ring for its new idea, all other words stand in `docs/story.md`.

| Planet | New idea | It gives | n, land | Rivals: how they play, hostility, has | Won by | How it is lost | Turns |
|---|---|---|---|---|---|---|---|
| 38 The field | Spires are ore | Harvest | 4, 41, a third spires | blue short 0, Drill, Harvest | 60 % for 3 turns | Blue clears the spires and buys the rest | 6 |
| 39 The workshop | Ore wins, not land | Nothing | 4, 31 | blue short 0, Drill, Harvest, Deep drill | 12 ore a turn | Blue has 60 % for 3 turns | 5 |
| 50 The main building (final) | One realm in three parts: the base in the middle, three panels on one side, three drills on the other. The panels feed the drills, and rank 1 can take them | Deep drill | 4, 37, a ring around the middle and four ways in | blue short 20, Rank 2, Drill, Harvest, Deep drill | 60 % for 3 turns | Blue starts with 14 of the 23 tiles it needs, and its drills pay for the rest | 8 |

| Planet | Card | The ring says |
|---|---|---|
| 38 | The machines plant and plant. Each day it is more land. | It earns 2 ore for each spire it clears. Clear them first. |
| 39 | It breaks what it repairs. Make 12 ore a turn to win. | Here ore wins, 12 a turn. Each drill eats 3 energy, so take land first. |
| 50 | All orders come from here. Take it, and they will listen. | The panels feed its drills. Take them, and the drills stand still. |

| Planet | Hard, the second time |
|---|---|
| 38 | Spires spread twice as fast, and Blue plays greedy. Both start with less ore |
| 39 | 15 ore a turn. Blue has Rank 2, but starts with 3 ore less |
| 50 | A tower guards two of the three panels: rank 1 does not get in. Red starts with 4 ore less |

### Amber, the tether

Opens after Obsidian. `amber.txt`.

| Planet | New idea | It gives | n, land | Rivals: how they play, hostility, has | Won by | How it is lost | Turns |
|---|---|---|---|---|---|---|---|
| 51 The arrival | A line of panels bars the way and feeds the three drills behind it | Nothing | 3, 28 | blue random 40, Panels, Drill; he can learn Rank 2 | 60 % for 2 turns | Who does not cross the line at once stands before a full one | 4 |
| 36 Counter 1 | One rival with two bases, red between them | Nothing | 4, 33 | blue short 40; he can learn Rank 2, Panels, Drill. Each base has 8 ore | 60 % for 3 turns | Red fights on both sides at once | 7 |
| 37 Counter 2 | The same turned around: red has two bases, Blue stands between | Nothing | 4, 31 | blue short 40, 12 ore; he can learn Rank 2, Panels, Drill | 60 % for 3 turns | One half falls, then the other | 7 |
| 35 The last gate (final) | What cannot be beaten can be starved | Rank 3 | 4, 35 | blue short 20, Rank 2, Rank 3 | 60 % for 3 turns | One unit of rank 3 walks through | 9 |

The two counters are one joke told from both sides, so either may come first. A base gives 1 ore a turn, and a unit costs more by the units of its own land: two halves grow faster than one whole. Where they join, one base goes.

| Planet | Card | The ring says of the new idea |
|---|---|---|
| 51 | The way on goes through here. A line of panels bars it. | The panels on the line feed his drills. Take them, and his drills stand still. |
| 36 | A stamp from counter 1. One officer at two desks. | He has two bases, and each has its own ore. Close one, then the other. |
| 37 | A stamp from counter 2. You stand in line twice. | Two bases give twice the ore. Do not join our land: then only one base stays. |
| 35 | The gate to the next planets. One rank 3 stands in the way. | Do not fight the rank 3. It eats 2 energy and 1 ore a turn. Cut the rock behind it. |

All other words: `docs/story.md`. At the counters `ticket` speaks, on 51 and 35 `officer`.

| Planet | Hard, the second time |
|---|---|
| 51 | Two more units stand on the line, and Blue plays greedy. Red starts with 5 ore more |
| 36 | Each desk has two units. Red starts with 1 ore more, Blue with 1 |
| 37 | Blue has Rank 2. Red starts with 2 ore more |
| 35 | Two units of rank 3, and Blue starts with 2 ore more |

### Flint, the white shell

Opens after Obsidian. `flint.txt`. All other words: `docs/story.md`. Every rival here is white shell, two on a planet in two colours.

| Planet | New idea | It gives | n, land | Rivals: how they play, hostility, has | Won by | How it is lost | Turns |
|---|---|---|---|---|---|---|---|
| 52 The new neighbour | Red stands in the middle, her land lies around it in one long line that can be cut | Nothing | 4, 29 | blue random 40; it can learn Rank 2 | 60 % for 3 turns | She closes the line around Red | 5 |
| 42 The garden | Two rivals, who also fight each other | Size 6 in free play | 5, 81, a ring around a sea | yellow short 40, green greedy 20, Drill each; both can learn Rank 2 | 40 % for 3 turns | One of them eats the other | 8 |
| 43 The terrace | Spires in the middle, which stop nobody. Red has a unit of rank 2 beside them | A third rival in free play | 5, 72 | yellow short 40, green short 60, Rank 2 and Panels each | 36 % for 3 turns | The other two meet behind the spires first | 7 |
| 45 The best view (final) | Three arms, one middle | The sharpest rivals in free play | 6, 85 | yellow short 50, Rank 2; green greedy 50, Panels | 55 % for 2 turns | The middle is lost | 20 |

With three sides nobody gets half of the land before another one falls: the share is lower here, so that no match drags.

| Planet | Card | The ring on the idea, last at `start` | Other moments |
|---|---|---|---|
| 52 | She was here first. You like it here too. | Her land lies around you in one long line. Cut it, and each part is poorer. | |
| 42 | Your columns shade her garden. She comes from two sides. | Two rivals. Let them meet, and take what stays open. | `rival`, the lady: Yellow and Green cannot agree where the bench should stand. Look away. |
| 43 | She liked to see nothing here. Now she sees you. | They start larger than you. The spires in the middle stop nobody. | |
| 45 | The best view of all. Take it, and she has to talk to you. | Who holds the middle holds all three. | `claim`, the lady: You are standing in the picture! |

| Planet | Hard, the second time |
|---|---|
| 52 | Blue plays greedy, has Rank 2, and starts with 1 ore more |
| 42 | Both start with Rank 2, but without ore. 55 % |
| 43 | Both start with a unit of rank 2, Red without its own. 50 % |
| 45 | A third rival in the middle, and Yellow and Green start with more. 60 % for 3 turns |

### Granite, the desert fortress

Opens after any two of Galena, Amber and Flint. `granite.txt`. The commander asks for a real attack. Rank 3 is never needed here, who left out the galaxy that gives it can win all three. Each planet has one line of the ring, all words stand in `docs/story.md`; on The heart that line is about the energy.

| Planet | New idea | It gives | n, land | Rivals: how they play, hostility, has | Won by | How it is lost | Turns |
|---|---|---|---|---|---|---|---|
| 40 The outer wall | A tower guards its tile and those beside it. Two towers close the middle and one end, the other end is open | Tower | 4, 36 | blue random 80, 16 ore, two towers | 60 % for 3 turns | Red stands before the wall while Blue comes out through the gap | 10 |
| 44 The back door | A ring around a sea. Two towers close the wide way, nobody guards the thin one, and it ends at the base | Nothing | 5, 39 | blue short 0, two towers | 60 % for 3 turns | Red holds the wide way only, 15 tiles of the 24 needed | 9 |
| 41 The heart (final) | A high tower stops every rank, but eats 3 energy. Three of them eat 9. Blue's base, three panels and seven empty tiles give 14, two units eat 2: 3 are left each turn, and he saves them. Without the panels he loses 3 a turn, with three empty tiles more nothing. So who wants the towers out takes both, and they go out when the store is empty | High tower | 4, 34, the base in the middle | blue greedy 40, Rank 2, three high towers | 72 % for 3 turns, one tile more than lies outside | Blue buys Rank 2 and takes the land outside: it feeds the towers without panels too | 16 |

| Planet | Card | The ring says |
|---|---|---|
| 40 | Walls all along, one gap. Find it, and you are inside. | A tower guards its tile and those beside it. Look for a gap. |
| 44 | Walls guard the wide way in. Nobody guards the thin one. | That is why we came. He wants a real attack, and this side is open. |
| 41 | High towers eat energy. Panels and land feed them. | A high tower stops all ranks while it has energy. Panels and land give it. Take both. |

| Planet | Hard, the second time |
|---|---|
| 40 | Blue plays greedy and can learn Rank 2. Red starts with 4 ore more, Blue with 14 less |
| 44 | Blue plays greedy, has Rank 2. Both start with less ore |
| 41 | Blue has Rank 2 from the start. Red starts with 9 ore more |

- Blue builds no towers here, only those of the map stand. So no planet can be closed for good: 40 and 44 have more open land than the 60 %, and in The heart the towers go out once Blue has too little land and no panels.
- All three tiles of panels in The heart lie on the side of Red, at 9, 16 and 17. The ring around the fortress is one tile wide on the far side: nobody has to hold it for the panels. Good bot, 500 matches, before and after they moved: wins 72 and 73 % normal, 38 and 65 % hard, land of Red cut in 414 and 388 matches normal, 440 and 401 hard. Once the panels are gone the towers go out after some ten turns, or not at all where Blue holds the land.

## Who speaks

The ring, and in the stories of `docs/story.md` two or three figures in turns. Each line has one who says it and a mood. Who begins stands at the left, who answers at the right, and his name stands on the sheet. All of them have an own drawing. Which drawing stands for whom is in one place, `crates/game/src/play/figure.rs`.

The ring is a ring of light on a stand, and its voice is the wave in it. Eight moods, by the moment: `skill` thinking, `energy` worried, `dark` angry, `base` surprised, `warn` and `count` alarm, a win glad, a loss low, all else calm. Picture: [phone](interface/talk-phone.png), [desktop](interface/talk-desktop.png).

- It is dry and short. Two sentences at a time, no exclamation mark, no praise for nothing.
- They speak at a moment, about what is on the screen just then. Each moment once, never twice in a row, never while something moves.
- What was heard is kept. On a planet that was won he is silent at the start. A win of 1.1 does not count for that: who comes from there has not met what it teaches now, and the map puts the first such planet in hand.
- The key Talks in the settings: once, as above and at first, or at every visit. Then each new match on a planet of the campaign tells what stands in its own file again, start, middle, win, on planets that are won too, played hard too. What it takes from another planet is said once. A galaxy begins again only on a planet that is open from its start. A match that is gone on with repeats nothing: the line `told` of the save. It holds from the next match on, Again is one too. The lessons below come once either way. Back to once: what was heard stays heard.
- The key Talks anew: after one question everything counts as not heard, the talks of all planets, what the ring explains, the lessons, the end of each galaxy, on planets that are won too. Nothing else changes, the guide keeps its pages, and a match that runs goes on: its next moment speaks. Again tells from the first talk. The line `unheard` of the save.
- What the player did unasked, a skill learnt, a unit bought, he does not explain any more.
- A tap on what his last word speaks of ends it and chooses that thing.
- A planet without words for a moment takes those of the first planet that has them. Not for `begin`, `rival`, `falls` and `holds`: they belong to their planet.
- The last word of the guide is the help later, never that of another figure.
- Everything he taught can be read again in the guide.

| Moment, `say` | When |
|---|---|
| `begin` | before `start`, on the planet of a galaxy that is opened first, and never again. It stands at the top of the galaxy's file |
| `start` | the flight down has ended. Up to three talks one after the other |
| `claim` | the first tile was taken. Said once on each planet that has words of its own for it |
| `ore` | the base can pay for something for the first time |
| `skill` | a skill can be paid for the first time |
| `energy` | together with the lesson Energy: this turn or the next one ends with too little energy |
| `dark` | a unit went dark |
| `rival` | the first turn of a rival is over |
| `base` | an own base has fallen |
| `falls` | the player has taken a base of a rival, once on each planet |
| `holds` | a rival holds enough land for the first time on this planet. `count` follows at once |
| `count` | a rival holds enough land: every turn, before all else. `{who}` and `{when}` are filled in |
| `hold` | the own land is enough and has to be held. `{more}` is filled in |
| `founds` | land of a rival without a base has founded one by itself for the first time |
| `poor` | 12 energy or more in the store and 3 more a turn, 5 ore or less, and a drill can be built or learnt. Not where energy wins |
| `warn` | a rival lacks two tiles or less, where the goal has not to be held, and a unit can take one of his now |
| `win` | on the screen of the end, at the first win |
| `loss` | on the screen of the end, one line of the rival, then the advice. It stands at the top of the galaxy's file |

`warn`, `count` and `hold` are said by the guide only.

The advice at a loss is the same everywhere. The first line that fits:

| What the match shows | The ring |
|---|---|
| Two own units or more went dark | Your units starved. Count the energy before you buy. |
| The last base fell | They came past rank 1. Keep a rank 2 beside the base, or strike first. |
| The winner bought more units | They had more units. Each one takes a tile a turn. |
| 5 ore or more were left | You kept your ore. In the store it does nothing. |
| else | They were faster. Look at the whole planet and take the empty side first. |

### The lessons

A new thing shows itself at work until the player has done it once: a small scene that plays, its name, one or two short sentences. It stands where the plate stands, lying at the lower left. `crates/game/src/play/lesson.rs`.

- It comes when the thing can be done for the first time, after the ring has spoken. It stays until it was done, over turns and matches too, then never again: `did-<name>` in `Save::heard`. What was done by oneself needs no lesson.
- One at a time, in the order below. One that cannot be done in the next turn makes room for one that can.
- The key that leads there is white, step by step: `Build`, then `Panels`. Win and End turn go first. `Build` is there for a lesson also while a base can buy.
- Something is chosen, a tap has an answer, or the match can be won: that goes first, then the lesson is back.
- A save from before the lessons knows what its won planets give or teach.
- On the planets of the map and in free play. Less motion: the scene stands at its last moment.

| Lesson | Comes when | Goes when | Scene |
|---|---|---|---|
| Land | on First steps | a tile was taken | page Land |
| Unit | a base can buy one | one was bought | a base sells a unit |
| Energy | a unit goes dark at the end of this turn, or of the next one if no land is taken: `hungry` in `lesson.rs` | at once when that is no longer so, and it is back with an undo. For good after a turn that ended so | page Energy |
| Skills | there is ore for the first one | one was learnt | page Skills |
| Rank 2, Rank 3 | learnt, and there is ore | a unit was raised | its skill |
| Bases | rank 2 reaches a rival's base | one was taken | page Bases |
| Panels, Drill, Tower, High tower | learnt, there is ore, and a tile without a unit | one was built | its skill |
| Harvest, Crossing, Again | learnt, and it can be done | it was done | its skill |
| Deep drill | learnt, and a drill works | the turn ended | its skill |

## Score and coins

Shown when a planet is won: [phone](interface/win-phone.png), [desktop](interface/win-desktop.png). The rules: `docs/rules.md`, R-STAT-03 and 04.

- **Score**: 100, less 3 for each unit lost, 10 for each base lost, and for turns over the good number a part of 50: twice as many take 50. Never below 10. Who meets the goal and plays on pays for no turn after that one, but for each unit and base he still loses. 100 is for a planet played really well, a first win is worth 60 to 90. The three rows are shown, and the ring says of the one that took most: "In 9 turns it is worth more." Or: "With no unit lost", "With no base lost". The best is kept and stands on the card of the map.
- **Coins**: 1 for a planet, 2 for 42 to 45. **Hard** gives 1 more. 46 in all. Each is given once.
- **Easier**, after a loss: the same match with 5 ore more, which its key says. A hard one stays hard. The win counts like any other.
- **Coins buy a look**, R-STAT-05: 6 for the units of a race, 10 for its buildings, 4 for its planet. The stealth keep is for sale once Obsidian is won, the saucer with Galena, the tether with Amber, the white shell with Flint, the desert fortress with Granite. The list: `WARES` in `crates/game/src/score.rs`, a line for each thing.
- The map shows the coins that can be spent, the receipt all that were earned. A tap on the coins of the map leads to the store, and from there back to the map as it was: `docs/interface.md`, "The store". `Save::buy` is the only way to buy: it asks for the coins, the galaxy, and whether it is there already.
- The save keeps by name what was bought, what was paid and what is chosen.

## Achievements

32 of them, the same on every device. The game finds out what was achieved and tells its shell, which hands it to the stores. No screen of the game shows them: two keys in the pause of the map open those of the phone. The list is `crates/game/achievements.txt`: id, points, steps, in the order players see them.

| Id | Name | What one does | Points | Steps | From |
|---|---|---|---|---|---|
| `first` | First light | Win a planet | 10 | | save |
| `skill` | Quick study | Learn a skill in a match | 5 | | match |
| `base` | Open door | Take a base | 10 | | match |
| `whole` | All present | Win a planet without losing a unit | 10 | | match |
| `tuff` | One people | Win Tuff | 15 | | save |
| `obsidian` | A favour for Hood | Win Obsidian | 20 | | save |
| `galena` | Switched off | Win Galena | 20 | | save |
| `amber` | Next in line | Win Amber | 20 | | save |
| `flint` | Good neighbours | Win Flint | 20 | | save |
| `granite` | Walls tested | Win Granite | 30 | | save |
| `planets21` | Twenty-one | Win 21 planets | 50 | 21 | save |
| `hard1` | Once more | Win a planet on hard | 15 | | save |
| `hard10` | Sharper | Win 10 planets on hard | 30 | 10 | save |
| `hard21` | Sharpest | Win 21 planets on hard | 50 | 21 | save |
| `full1` | Nothing to add | Score 100 on a planet | 15 | | save |
| `full10` | To the point | Score 100 on 10 planets | 40 | 10 | save |
| `coins30` | Small change | Earn 30 coins | 20 | 30 | save |
| `skills8` | Well read | Find 8 skills | 25 | 8 | save |
| `look` | New clothes | Buy a look | 15 | | save |
| `land` | Not a tile left | Win with all the land | 15 | | match |
| `cut` | Cut off | Take two units at once by cutting off their land | 15 | | match |
| `three` | Busy turn | Take three units in one turn | 15 | | match |
| `late` | Not today | Win after a rival held enough land | 15 | | match |
| `moved` | Moved house | Win after your base was taken | 15 | | match |
| `learn5` | Fast learner | Learn 5 skills in one match | 15 | | match |
| `spires50` | Count the spires | Clear 50 spires | 20 | 50 | match |
| `free1` | New ground | Win a planet in free play | 10 | | match |
| `free10` | Far from home | Win 10 planets in free play | 25 | 10 | match |
| `rivals3` | Three against one | Win in free play against three rivals | 20 | | match |
| `sharp3` | Sharp company | Win in free play at Sharp 3 | 25 | | match |
| `week1` | This week | Win the weekly planet | 10 | | match |
| `week5` | Regular | Win the weekly planet in 5 different weeks | 30 | 5 | match |

- **From the save**: counted each time from the wins, the skills, the coins and what was bought. So who comes from an older version has them at once. 46 is not on the map and counts for its coins only. Coins that were spent count too.
- **From the match**: noted in the save when the turn or the match ends, for Undo can take a turn back. `done` holds the ids, `count spires 12` and `count free 3` what goes on over many matches. A match that is opened again is played again from its commands, and that notes nothing.
- A unit that falls with its land counts for `cut` and for `three`. A rival held enough land when one of his turns ended with the share the planet asks for. `whole`, `land`, `late` and `moved` can be won in free play too, and Easier counts like any other win.
- `week1` and `week5` count the weeks whose best score is over 0. A win there counts for `free1` and `free10` too.
- **Told** in `Output::achieved`, once after the start, then when it has changed: all that has begun, one a line with how far it is, `first 1`, `planets21 14`. Then `score 1312`: the best scores of all planets of the map, normal and hard, added. A first start tells nothing.
- Each line says how far it is and not how much came, so a store can get it twice and counts it once. After a new start the game counts from nothing: what is told then is lower than what a store has, and changes nothing there.

### Game Center and Play Games

`Input::Service`: what the device has, and who is signed in there. `Game::asks`: what the shell has to do. On the web and in the app from GitHub there is nothing, so no key and no word of it.

- **Nothing connects before the player has tapped.** `service never` in the save. A tap on Achievements or Leaderboards in the pause of the map turns it `on`, for the plate above them says what goes to whom. Where the plate has no room, and from everywhere else, the weekly planet, its receipt, the switch, `Game::week` from outside, the question `Go::Connect` says the same first, and only Connect turns it `on`. The switch turns it `off` at once. It is kept with the settings, a new start leaves it.
- After each start the shell hears first how it stands, before the first picture. Then only what is new: `on`, `off`, `anew` after a new start, `achievements`, `leaderboards` and `leaderboard-week` to open them, and each try on the weekly planet that has ended: "The weekly planet".
- As long as the shell says that nobody is connected, the plate above the keys says so too. With somebody else signed in the keys do nothing.
- Ring tells of it once, with the first win after which Tuff is won, if nobody has tapped. `heard service`. Talks anew brings it again.
- A scene says itself what the device has, asks nothing and hands out nothing.
- `Game::time`: the seconds since 1970, before each frame.

## A level as text

`crates/rules/levels/map.txt` holds the galaxies, `crates/rules/levels/<galaxy>.txt` the levels of one. A new galaxy is a file, its name in `FILES` in `crates/rules/src/level.rs`, and a few lines in `map.txt`. No words stand there: names, cards and all that is said are in `crates/game/words/en-story.txt`, by the number of the planet, the moment, the place in the talk and who speaks. `bought=1` behind that name: these words take the place of the line below when the player's buildings were bought, whatever they are, `docs/story.md`. All lines of 1.1 stay, these are new:

| Line | Means |
|---|---|
| `galaxy flint after obsidian` | in `map.txt`: file, the galaxy that must be won. `after 2 of galena amber flint`: any two of them |
| `planet 45 after 42 43` | below it: a planet, and those of its galaxy that must be won first. The last one is the final planet |
| `checked` | at the top of a galaxy's file: its planets are finished, the bots test them in `cargo x check` |
| `gives tower` | what the win gives, if anything: a skill, or `free`, `size6`, `rivals3`, `sharp3`, `end` |
| `say <moment> <who> <mood>` | who: `ring`, `hood`, `machine`, `officer`, `ticket` (the officer behind a counter), `lady`, `commander`. Moods: `calm`, `glad`, `low`, `thinking`, `surprised`, `worried`, `angry`, `alarm`. Without both it is the ring. `ring calm drill`: he speaks of the nearest `base`, `drill`, `panels`, `tower` or `high` of a rival, and the planet shows it. Several of one moment follow each other. `say begin` and `say loss` stand at the top of a galaxy's file |
| `par 13` | the good number of turns, `hard par 15` where hard has another |
| `coins 1` | for the win. Hard is always 1 more |
| `was 4` | a level of 1.1. Who has won it has won this planet. The list stands under "The planets" |
| `race yellow saucer` | how the base, the drills, the panels and the units of a side look: `shell`, `saucer`, `keep`, `fortress`, `tether`. No line: `basalt`. Rules, prices and rivals are the same for all |
| `when round 5 spires 12 14` | something happens midway, below |
| `wave 4 blue rank1 12 14` | when round 4 begins these units of blue stand on these tiles. Nobody speaks of it |
| `hard <line>` | played hard, this line takes the place of the line that starts with the same word, for `stock`, `rival`, `learnt` and `skills` with the same side too. One `hard when` takes the place of all lines `when`, so does `hard wave` |
| `skills blue rank2 rank3` | what one side can learn. Red's list in the file is the least the planet needs, and what red has `learnt` must stand in it. In the game all that was found takes its place |

A planet is a place, not a board: something can happen there between the start and the end. Each `when` happens once in a match.

| When | Means |
|---|---|
| `when round 5` | this round begins. 2 or later |
| `when land 40` | the player has 40 % of the land or more |
| `when base 31 falls` | somebody takes the base that stands there from the start |
| `when tile 12 taken` | the player takes this tile |

Behind it stands what happens, one thing in a line. Lines with the same `when` happen at once, in whatever order they stand.

| Then | Means |
|---|---|
| `spires 12 14` | spires grow on these tiles, where they are free |
| `clear 12` | what stands there is gone. Units and bases stay |
| `tower 12` | a tower, on a free tile |
| `give blue 14 15` | land, with what stands on it. Far from blue's other land a base is founded on the first of these tiles without a unit |
| `blue rank1 14` | a unit, and its tile is blue's. Not where something stands |
| `ore red 5`, `energy red 5` | into the store of the largest realm |
| `fog off` | the fog is gone |
| `colours ash` | the whole planet changes its colours |
| nothing | somebody only speaks |

```
when round 5 give blue 14 15
when round 5 blue rank1 14
when tile 40 taken
say midway machine alarm
say midway2 ring thinking
```

| Moment, `say` | When |
|---|---|
| `midway`, `midway2`, `midway3` | with the first, the second and the third `when` of the planet. The planet turns to the place first |
| `again` | in place of `start` on a planet that was won. None: `start` |
| `hardstart` | in place of `start` on the second visit, which is hard: why there is trouble again. No `hard` before it. None: `start` |
| `visit` | in place of the card of a planet that was won: one line by who lives there, two rows of 30 letters |

- New planets have new numbers, 31 to 52. **The 23 levels of 1.1 stay in `campaign.txt`**, so that an old save opens and an old match goes on. Nobody sees them on the map.
- A match keeps what red had found when it began. So it plays the same again.

## A race

A race is how the base, the drills, the panels, the towers and the units of a side look. Nothing else: rules, prices, what a unit can do and what a rival does are the same for all.

- Red is basalt until he buys another look. His units and his buildings are chosen apart. A new match shows what is chosen, and so does the near planet on the map. A match that runs keeps its look.
- A planet's file gives the rivals theirs, free play by its number.
- The side is told by its colour and the cuts of its border, never by its race. Two sides may have the same one.
- What is taken gets the look of its new side at once, on the same place. A unit keeps its clothes on any land.
- The store shows a drill and panels as basalt has them.

How each is told from the others: `docs/interface.md`, "The six races".

## Music

Seven songs, one at a time, without an end: `crates/game/src/music.rs`. The game makes each one itself when it is needed, from a list of notes: `crates/music`. No recording, and no net.

| Where | Song |
|---|---|
| Title, map, all galaxies, the choice of free play, and the guide opened from there | Orbit |
| A match against basalt, or without a rival | Thaw |
| Against the stealth keep | Cloak |
| Against the saucer | Routine |
| Against the tether | Hold |
| Against the white shell | Even |
| Against the desert fortress | Welcome |

- The race of the first rival counts, in free play too. The song stays in the pause, at the end, and in the guide and the settings opened from the match.
- Music and sound have a key each in the settings: one off leaves the other. Off: nothing of the music is loaded. A save from before the key has the music as its sound.

## The language

- The game speaks the language of the system. The first start leads straight into a match, so the settings with the key Language open from the pause of a match too, and the pause opens while somebody speaks. From any match it is Pause, Settings, Language, never farther.
- Behind it: all languages, each by its own name in its own letters. Who opened a wrong one finds the way back. First stands that of the system.
- A tap changes it at once, on this screen too. Back leads to the settings, from there to the pause, and the match goes on as it was.
- No talk is lost: what is said right then begins again in the new language. So does what was heard or skipped, until a command is given.

## A new start

For a second round, or for somebody else on the same device. The key Start anew in the settings.

- The first question says what goes, in the numbers of this player: planets, coins that can be spent, skills, things from the store, the match that runs. What is 0 is not named. Then whether it goes on all devices of the player or only on this one: "One progress on all devices". Does that change while it is asked, it is asked anew.
- The second one has a key that is held for 3 seconds. Let go, moved off it, turned the phone or left the game before that: it is empty again and nothing has happened. Enter is held the same way.
- A screen reader cannot hold a key: pressed there it leads to a third question, Yes or Back. In its list Back takes the place of the key that was pressed.
- Gone: all that was won, found, bought, achieved and heard, the match, free play. What the stores know as achieved stays there. The settings stay. Then it is the first start: the title, and by itself the first planet with its first talk.
- There is no copy, and no way back.

## One progress on all devices

A player with two devices has two saves. The game makes one of them that has the best of both. Nobody is asked which one to keep, and no switch turns it off. `crates/game/src/join.rs`, its tests prove each line here.

| What | The joined save has |
|---|---|
| Best score of a planet, normal and hard, best of a week | the higher one |
| A planet as it was won | the one with the better score, else with fewer turns |
| Heard, found, opened, achieved, the days of the weekly planet | both together |
| Bought | both together, each at the lower price. Were the same coins spent twice, both things stay, 0 coins are left, and new coins first pay what is missing |
| `count` | the higher number, not the sum: joined twice it is the same |
| `played`, the seconds | the higher number. They alone are no reason to write |
| Settings, the look, the matches that run, the last free planet | what this device has. They do not travel |

- **In any order and any number of times the same comes out.** So two devices never write in turns for ever.
- `round 1`: how often the game was started anew. The higher round wins as a whole, and the other devices follow. A match that runs there goes on, and its win counts in the new round.
- The round goes up only if the save was outside before, `outside`: written there or joined. If it never was, only this device is emptied.
- A save that was never outside takes the round it finds there, and both are joined: what was won before the device was connected is not lost. A new start on another device, long before, does not reach it.
- `Game::stranger`: what lies outside is somebody else's. Nothing is joined or written until the game was started anew. Then the round is 0, the save was never outside, and all that this person has elsewhere comes.
- `forgot 1`: how often all talks were wanted anew. What was heard comes from the higher number, the guide keeps the pages of both.
- **What a version does not know is kept and written back**: a line, a planet, a thing, a word of `found` or `done`, a won planet whose state it cannot read. So a later version brings lines and no new blocks, and reads a line that stands there twice as two saves to be joined.
- On the map the plate of the galaxies says once that planets came. In First steps on a new device Ring says it at the start of an own turn, and leads to the map. In any other match nothing is seen.
- For the shell, in this order: `Game::join` with what lies outside, `Game::progress`, which has something only if that lacks something, then `Game::written` once it lies there.

## The guide

In the pause, and from the map. One page for each thing: a small real scene that moves, a name, two or three lines. Picture: [phone](interface/guide-phone.png), [desktop](interface/guide-desktop.png). A page is there from the moment its thing was met. Behind them stands one for each skill that was found: its scene, its name and the line of the planet that gives it.

| Page | Text | From |
|---|---|---|
| Land | A unit takes one tile a turn, beside your land. On the way it walks up to 4 tiles through your own. | First steps |
| Ore | Your base gives 1 ore a turn, a drill 2. Everything costs more, the more of it you have. | First steps |
| Units | Rank 1, one line, takes empty land, a rival's too. Rank 2, two lines, takes rank 1, drills and bases. Rank 3 takes towers too, and every unit. | First steps |
| Energy | A free tile gives 1, panels give 2. Units eat 1 or 2, a drill 3. Too little, and units go dark. | The closed gate |
| Skills | A planet you win gives a skill for good. In a match you pay ore to learn it. Each one makes the next dearer. | The closed gate |
| Bases | Rank 2 can take a base. Land that lost its base or was cut off founds a new one where no unit stands. Else all of it is lost, units too. | The other leader |
| Towers | A tower guards its tile and your tiles beside it: rank 1 and 2 stay out. A high tower stops all, for 3 energy a turn. With no energy left it stops nobody. | 40 or 44, or free play |
| Win and lose | Hold land up to the line, mostly for 3 turns, or leave no rival a base: then win or play on. A rival wins the same way. If nobody can go on, you lose. | First steps |

## Free play

A planet from a number, `crates/rules/src/make.rs`. Size, rivals and how sharp they are are its first three digits. The same number is the same planet on every device. The stolen base opens it with size 4 and 5, one or two rivals, sharp 1 and 2. The garden, The terrace and The best view give the rest. Who had it in 1.1 keeps all of it.

- **Fair.** The ball is turned or mirrored so that one side lies on the next: every side sees the same land, spires, base and unit. What is left is who begins.
- Bases lie as far apart as all of them fit within 50° of the middle. On size 4 that is too near for four sides: whoever began won 58 %, the one beside it 2 %. So size 4 has two rivals at most.
- 36 to 44 % of the ball is land. One continent, or in 4 of 10 a strait between the sides with one bridge over the middle. All land is in reach on foot. About one tile in nine is spires, in groups.
- All ten skills for every side, also those red has not found. One unit of rank 1, 5 ore and 5 energy for each side.
- Red has the look he has chosen. Each rival gets one of the other five races from the number of the planet, no two the same: `scenery` in `crates/game/src/free.rs`. A kept match keeps its races and its planet. One that was left goes on: free play opens on its planet, and Play leads back into it.
- Every number stands on ice, until a planet of another race is bought and chosen in the store: then every new match stands on that one. Free play has no key for it. The number does not hold it: the same number stays the same match.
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

## The weekly planet

One planet for everybody, from Sunday to Sunday, 07:00 UTC. Then the weekly leaderboards of Google begin anew too. How it looks: `docs/interface.md`, "The week, achievements, leaderboards".

- `crates/rules/levels/weeks.txt` holds 156 planets of free play, one for each week of three years, then from the start again. Size 4 and 5, one or two rivals, Sharp 2: all that The stolen base opens.
- **One try a day**, a day begins at 07:00 UTC too. The same commands bring the same end, so without a limit the list would go to whoever repeats most.
- The number is shown nowhere, and what the rivals do and where spires grow is not as in free play: else one could practise there.
- A try begins with its match and ends with it. It has a place of its own beside the other match, neither costs the other. No Again, no Easier, no Hard.
- **It calls.** The first way to the map after The stolen base shows all galaxies, once. There its name is brighter as long as a try is ready.
- An open try goes first, and it takes nothing from today's: that one waits. Given up, it is lost. With its week it ends by itself.
- Its score: `docs/rules.md`, R-STAT-06. A try that ends after its week does not count.
- **In the save**: `days 20884 20885`, the days on which a try began, only these are closed. `week 2983 114`, the best of each week, 0 if all its tries were lost. The match that has the screen stands under `match`, the one that waits beside it under `left`. The level of a try is 9000000 and the number of its week.
- **Handed out** by `Game::asks` when it ends, once, won or lost, whatever the switch says: `week 114 1804402800`, the score and the second in which it stops counting.
- `Game::week` shows it, for a shell that somebody opened from outside for it. A match waits as it is, none begins.

## Three checks without a person

They cost little and find what is confusing, dead, too long or unfair. No bot proves fun.

**A. Bots.** `cargo x play`, no pictures, seconds.

| Who plays | Where | Pass |
|---|---|---|
| Nobody: red only ends its turns | every planet | loses, in 40 turns at most. So each can be lost |
| Follows the lights: only what is ready, in random order, learns as soon as it can pay | Tuff | wins 95 % or more, on First steps 90 % also after two turns in which it did nothing |
| The same, with the three skills of Tuff | every planet that opens with its galaxy, after Tuff | wins 30 to 95 %, The meeting 80 % or more |
| The good bot with the three skills of Tuff | every planet after Tuff: of the galaxies that give more one can be left out | wins 60 to 95 %, 60 % or more on those that open with their galaxy |
| The good bot with the eight skills of the campaign | every planet, hard | wins 35 to 75 % |
| The good bot | everywhere | 45 turns at most. `par` is the turn in which the fastest quarter of its wins ends, normal and hard. On The closed gate it never learns Rank 2: there `par` is a turn less than the lights need |
| The good bot, `cargo x play weeks`, each planet of `weeks.txt`, 40 matches | the weekly planet | wins 60 % or more, 45 turns at most, and `par` as on the map |
| The good bot, `cargo x play free`, 200 planets of each kind | free play | wins 60 % or more against sharp 1 and 2, 45 turns at most |
| First picture | every planet | the own base and unit in it, tiles of 44 CSS pixels or more |

- From random to greedy is a cliff. Short, greedy with three commands a turn, is the step between.
- The ore a greedy rival starts with decides more than his hostility. Tune that first.

**B. Cold eyes.** Somebody who knows neither rules nor code gets one picture of 390 × 844 and answers: which is my base, where is the rival, what can act, where may the chosen unit go, where may it not go and why, how do I win, how could I lose, what would you tap next. Pass: 7 of 8, the first two always. On the map: what is open, what does this planet give, where are my coins.

**C. Blind play with a diary.** The same kind of player starts the game for the first time, plays the three planets of Tuff and one more of their own choice by picture and tap, and writes one line a turn: I want … because …

| Measure | Pass |
|---|---|
| First steps | won or lost in 40 taps, and the diary says why |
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
| The planet of their choice | Counter 1, lost in turn 4, "out of nowhere" | The field, 23 of the 25 tiles in turn 6, when the 60 taps were over |
| Refused taps, taps that did nothing | 6 of 378 | 3 of 189 |
| The count | "I had to guess what the signs are" | "Hold it for 1 more turn. Clear" |
| Would play on | yes, but not after one more loss without a warning | yes, a few more |

- Limits not held: Tuff needs up to 54 taps, not 40. The three did not see how one loses before it happened to them.
- By hand, on the same rules: The field won in turn 8, The garden in turn 12.

A runs in `ci`. B and C run once at the end of a milestone, never on a pull request.
