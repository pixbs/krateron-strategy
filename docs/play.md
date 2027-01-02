# What the player sees and learns

Version 1.1 showed a planet from far away and said almost nothing. It was hard to see, and nobody told why one wins or loses. So the game comes near, and it speaks. Numbers marked "bot" were measured with the real rules.

**The story in one breath.** Half of basalt follows another leader. The player leads the rest: wins the first planet back, makes basalt one people again, then goes on from solar system to solar system, with Ring and later Hood beside them. One planet is one match.

The campaign, a short story for each solar system, who says what and why a planet is fought for: [story.md](story.md). Each solar system has a page: [systems](systems).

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
| A base chosen | Its lines, where a new unit can stand, on own land and on any other beside it that rank 1 may enter, a rival's too. `target` over his panels. All else dark | Its name and one line: on own land the unit can still move, on new land it has moved. One key: unit, with the price. With the skill Barter a second one. The tiles are bright at once. A tap on one buys it. The new unit is chosen, but not where it has moved: there it kneels and nothing is chosen. The base and the towers are never among them |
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
| The rival's turn | The camera goes to each move. A line from start to end. Changed tiles flash once. Through a gate the line runs from tower to tower: the unit sinks beside the first one, which lights up, and comes up beside the other | The rival's colour owns the edge of the screen. The only key is Faster. 8 seconds at most |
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
- 8 seconds without a tap, or two wrong taps: the last thing the ring said stands in the line again. Not `hold` and `poor`: they are true only when they are said. How the planet is turned is never said to who has dragged it once.
- One line, two short sentences at most. All lines: `docs/interface.md`, "Words".

## View

One camera for every planet. Fixed by pictures, not by numbers.

| | |
|---|---|
| The middle | The middle of the whole ball lies in the middle of what the interface leaves free. Coming nearer, the picture goes to a spot 30° above it, and from Near on it stays there: there all that stands is upright. What is chosen and what a rival does come to this spot |
| Height | Straight above the middle of the ball, from far to near. Nearer only makes the planet larger, nothing tilts. What a finger or the wheel holds stays under it. The planet is a ball in the hand: it turns in every direction, over the poles too, without a stop, and nothing pulls it back |
| Whole | The ball and what stands on it fill 92 % of the free width or height, whichever is less |
| Near | 3 pixels of the picture to a unit of ground. A tile is about 62 wide: 93 CSS pixels on a phone, 186 on a desktop. At least 1.5 times nearer than the whole planet |
| The nearest | 9 pixels to a unit, three times nearer than Near. |
| Lens | 25°, as before |

Until 2026-12-27 a match was played at Near from 62° above the ground. The approved interface shows the whole ball in the middle, so the tilt went. The 30° are `RISES` in `crates/planet/src/camera.rs`; 0 keeps the middle of the ball in the middle.

| Moment | The camera |
|---|---|
| A match opens | On the whole planet, and it stays there. It is turned to the own base and units: 30° from the middle at most, or as near as every rival's base stays within 68°. A level with the line `north` opens with north up instead. In a low window the goal lies over its lower part: there it opens so much farther south that the own base and units stand above the plate |
| The own turn | Still. It moves for a drag, for a chosen thing that is out of sight, for the ring as below, and for the count on End. Then only as far as it must, and as near as before. On the whole planet a tap on a tile under 44 points comes nearer too, once, and not if what is chosen can go there. The tap counts. Who misses a unit that is ready by two pixels has met it, but not where what is chosen can go |
| The rival's turn | As near as the player was. It turns to this move and to the next one, if both fit in one picture. What this move takes is never at the rim: its tile is at least half as wide as from right above. It goes out only for a move that does not fit, and comes no nearer until the side is done. With Follow rivals off in the settings it stays where the player left it, in the turn and after it; lines, flashes and the plate stay, and what was lost is told as ever |
| The ring names a place | Goes there, so that it lies beside the ring, and back when all is said |
| Two fingers, the wheel | Free between the whole planet and the nearest |
| All gestures of a phone, on every planet | A drag turns it, and it swings on. Two fingers pinch and twist. A double tap comes twice as near to that spot, and with a slide after the second tap as near or far as one wants, down is nearer. A tap of two fingers goes out. The first tap of a double tap does what a tap does, at once, the second one is none |
| The map, the weekly planet, a win, a loss | The same hand: drag, swing, two fingers, wheel, arrows. The planet turns by itself only until the first touch. Nearer, the words around it make room for it. The wheel never leaves a planet: the way to its sun is Back |
| North up, in the settings, off at first | North comes up again by itself, also under the finger, whose ground stays. Near a pole it waits until the finger has gone, so a drag goes over it without a stop. Two fingers zoom and do not twist. Off: what was turned stays so |
| Key M | The whole planet as it opens: the own base, north up. Again: back to where it was |

- Near, white tiles have no border between them. Small ticks at their corners show where one ends.
- A picture must not take longer than in 1.1: `cargo run --release -p planet --example times`. On this camera (as of 2026-12-27, one Mac): size 4 3.0 ms, size 6 4.0 ms, as before.

## A planet in fog

Where a level says `fog`: a few planets, for one story each. In free play where the player wants it, once The lamp room is won. The rules: `docs/rules.md`, "Fog".

| Moment | The player sees |
|---|---|
| It opens | The own base in the middle and two tiles around the own land. All else lies under clouds. The view does not tell where the rivals are, the map neither. One with the line `north` lies as a planet of the map that has the same land without clouds |
| A unit goes out | No cloud moves before the turn ends. Then all that is new opens at once |
| A tap on clouds | The plate: you have not been here yet, no unit goes in before it clears. What can be reached is bright only where one sees |
| A tile seen before | A step darker, as it was seen last, no units. The plate says so |
| The rival's turn | Only what happens in sight is shown, and the planet turns only there. A unit comes out of the clouds on its last steps. What he learns is told only once one has met him. Is there nothing to see, his turn takes one second |
| A base is taken | If its new place is not seen, the plate says that it is in the fog |
| The end | The clouds are gone |

A base is found after 4 turns on size 4, 3 in the best tenth, by units that only walk towards the clouds: `cargo x play fog` (as of 2027-01-02, 60 free planets).

## The map

A galaxy has up to six solar systems, each of them three to five planets. Pictures: [a galaxy](interface/map-galaxies-phone.png), [a sun](interface/map-phone.png). The stories stand in `docs/systems`.

- One space, three distances: one galaxy, one sun, one planet. A tap goes nearer, the key at the left goes out, each step is one flight. `docs/interface.md`, "Map".
- From the title the next planet is near: two taps to its match. Map after a match shows its sun, and after a win that opens a solar system that one.
- **After a win the star is the next planet**, `follows` in `crates/game/src/play/ending.rs`. One flight leads there and its talk begins: over the sun, or out to all suns where it has another one. Was it the last planet of a galaxy, the flight goes out to this galaxy first and then over to the new one. A touch ends the flight, and one stays at the planet.
  - Next is the next open planet of this solar system that was not won, then one before it, then the first one of the next open solar system of this galaxy, in the order of the map. Only when none of its planets is left the star leads to the next galaxy, and last of all to what was left out before.
  - After a second visit it is the next planet that was won and not visited a second time, in the order of the map, then as after a first win.
  - No planet is left: the star is Map.
- **The galaxies follow one another**: Home, Lost things, Swapped houses, Far out, and behind them one day the open sky. The next one is not to be seen before this one is complete, that is when its last solar system is won. Then the map moves over to it by itself, and from then on a swipe leads there and back. Each has one solar system that opens with it, four in any order, and a last one that opens after 3 of these 4, so nobody is stuck on one planet. Home is older and opens as said below.
- Free play and the weekly planet are in every galaxy, and the same everywhere. The weekly planet is a wanderer: each day it stands a little farther on its way through the galaxy, on Sunday a new one comes in.
- **Tuff** first, one planet after the other. It opens Obsidian, and that opens Galena, Amber and Flint, in any order. Any two of these three open Granite.
- A solar system of Home: an entrance, two planets in any order, a final one. Galena and Granite have no entrance. The final planet has a ring and the outermost orbit. Who has won it has won the solar system.
- A closed planet says what must be won first.
- A planet that gives something shows it before it is played, and that it was given after. The others show only their coins, once they are near.
- A save from the map of eight systems keeps all that was found, open or earned.

**One tree, not two.** A planet gives a skill for good. A match pays ore to learn it. The campaign fills the tree, a match climbs it.

| Chain | Tier 1 | Tier 2 | Tier 3 |
|---|---|---|---|
| Units | Rank 2, 31 | none | Rank 3, 35 |
| Energy | Panels, 32 | Crossing, 73 | Again, 106 |
| Ore | Drill, 33 | Harvest, 38 | Deep drill, 50 |
| Towers | Tower, 40 | High tower, 41 | Gate, 100 |
| Ways | Long walk, 87 | Ram, 107 | Landing, 116 |
| Care | Bright panels, 62 | Ember, 83 | Gardener, 92 |
| Trade | Salvage, 66 | Barter, 78 | Call-up, 96 |

- A skill that is found brings those before it in its chain.
- On every planet red can learn what it has found, nothing else. Played again later, a planet has more to learn.
- What was not found does not exist yet: no key, no number. On the screen of the skills it is a dark hexagon with its name and the planet that gives it, if one does.

## The planets

Each solar system has a page, `docs/systems/flint.md`, with all that belongs to its planets: what is new, how they are won, hard, every word. In its tables `has`: learnt by the rival at the start. "Turns": the `par` of the score, what a player needs who plays it really well. The bots measure it, hard has its own. `card` stands on the map. The checks below decide.

- Red starts with what the planet needs: on most ore for one skill and one unit. After Tuff Rank 2 is learnt at the start, so that the new idea is the next step.
- All land is in reach on foot, but for towers that stand apart as a wall: The joust. Every base lies within 50° of the middle, so that the first picture shows them all.
- **Hard** opens for a planet when it is won. Its key says Second visit: who lives there knows you, and tells why there is trouble again. The same map, every rival one step sharper (random, short, greedy; a greedy one gets hostility +20), and one thing that is new.
- Who has won a level of 1.1 has won the planet that took its place, `was`: 31 of 1, 32 of 2, 33 of 3, 34 of 4, 40 of 6, 35 of 9, 42 of 12, 43 of 13, 44 of 14, 45 of 17, 41 of 19, 38 of 20, 39 of 21, 36 of 22, 37 of 23. Such a win has its coin but no score, and its planet looks as it begins.
- 46, Krateron, is the last planet of the game. Who won it on the map of eight systems has won it.

## Who speaks

The ring, and in the stories of `docs/systems` two or three figures in turns. Each line has one who says it and a mood. Who begins stands at the left, who answers at the right, and his name stands on the sheet. All of them have an own drawing. Which drawing stands for whom is in one place, `crates/game/src/play/figure.rs`.

The ring is a ring of light on a stand, and its voice is the wave in it. Eight moods, by the moment: `skill` thinking, `energy` worried, `dark` angry, `base` surprised, `warn` and `count` alarm, a win glad, a loss low, all else calm. Picture: [phone](interface/talk-phone.png), [desktop](interface/talk-desktop.png).

- It is dry and short. Two sentences at a time, no exclamation mark, no praise for nothing.
- They speak at a moment, about what is on the screen just then. Each moment once, never twice in a row, never while something moves.
- What was heard is kept. On a planet that was won he is silent at the start, or says `again` once, and `hardstart` before the first second visit. A win of 1.1 does not count for that: who comes from there has not met what it teaches now, and the map puts the first such planet in hand.
- The key Talks in the settings: once, as above and at first, or at every visit. Then each new match on a planet of the campaign tells what stands in its own file again, start, middle, win, on planets that are won too, played hard too. What it takes from another planet is said once. A solar system begins again only on a planet that is open from its start. A match that is gone on with repeats nothing: the line `told` of the save. It holds from the next match on, Again is one too. The lessons below come once either way. Back to once: what was heard stays heard.
- The key Talks anew: after one question everything counts as not heard, the talks of all planets, what the ring explains, the lessons, the end of each solar system, on planets that are won too. Nothing else changes, the guide keeps its pages, and a match that runs goes on: its next moment speaks. Again tells from the first talk. The line `unheard` of the save.
- What the player did unasked, a skill learnt, a unit bought, he does not explain any more.
- A tap on what his last word speaks of ends it and chooses that thing.
- A planet without words for a moment takes those of the first planet that has them. Not for `begin`, `rival`, `falls` and `holds`: they belong to their planet.
- The last word of the guide is the help later, never that of another figure.
- Everything he taught can be read again in the guide.

| Moment, `say` | When |
|---|---|
| `begin` | before `start`, on the planet of a solar system that is opened first, and never again. It stands at the top of the file of the solar system |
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
| `hold` | the own land is enough and has to be held. `{more}` is filled in. Where one has to hold out: half of the rounds are over, `{turns}` is how many are left, and only the words of this planet count |
| `founds` | land of a rival without a base has founded one by itself for the first time |
| `midway`, `midway2`, `midway3` | something happens on this planet: "A level as text". All that moves comes to rest, the planet turns to the place, then one sees it happen, then he speaks, in the middle of a turn too. Then it turns back, also where nobody speaks. Nothing but `holds` and `count` is said after it in the same turn |
| `poor` | 12 energy or more in the store and 3 more a turn, 5 ore or less, and a drill can be built or learnt. Not where energy wins |
| `warn` | a rival lacks two tiles or less, where the goal has not to be held, and a unit can take one of his now |
| `win` | on the screen of the end, at the first win |
| `loss` | on the screen of the end, one line of the rival, then the advice. It stands at the top of the file of the solar system |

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
- In a low window the plate lies over the lower part of the planet. Who turns the planet wants to see it: every plate that nobody asked for goes, and is back with the next tap or turn.
- A save from before the lessons knows what its won planets give or teach.
- On the planets of the map and in free play. Less motion: the scene stands at its last moment.

| Lesson | Comes when | Goes when | Scene |
|---|---|---|---|
| Land | on First steps | a tile was taken | page Land |
| Unit | a base can buy one | one was bought | a base sells a unit |
| Energy | a unit goes dark at the end of this turn, or of the next one if no land is taken: `hungry` in `lesson.rs` | at once when that is no longer so, and it is back with an undo. For good after a turn that ended so | page Energy |
| Skills | there is ore for the first one | at once when the ore is gone, and it is back when there is enough again. For good when one was learnt | page Skills |
| Rank 2, Rank 3 | learnt, and there is ore | a unit was raised | its skill |
| Bases | rank 2 reaches a rival's base | one was taken | page Bases |
| Panels, Drill, Tower, High tower | learnt, there is ore, and a tile without a unit | one was built | its skill |
| Harvest, Crossing, Again | learnt, and it can be done | it was done | its skill |
| Deep drill | learnt, and a drill works | the turn ended | its skill |

## Score and coins

Shown when a planet is won: [phone](interface/win-phone.png), [desktop](interface/win-desktop.png). The rules: `docs/rules.md`, R-STAT-03 and 04.

- **Score**: 100, less 3 for each unit lost, 10 for each base lost, and for turns over the good number a part of 50: twice as many take 50. Never below 10. Who meets the goal and plays on pays for no turn after that one, but for each unit and base he still loses. 100 is for a planet played really well, a first win is worth 60 to 90. The three rows are shown, and the ring says of the one that took most: "In 9 turns it is worth more." Or: "With no unit lost", "With no base lost". The best is kept and stands on the card of the map.
- **Coins**: 1 to 3 for a planet, `coins` in its level. **Hard** gives 1 more. A favour gives 1: "Favours". Each is given once.
- **Easier**, after a loss: the same match with 5 ore more, which its key says. A hard one stays hard. The win counts like any other.
- **Coins buy a look**, R-STAT-05: 6 for the units of a race, 10 for its buildings, 4 for its planet. The stealth keep is for sale once Obsidian is won, the saucer with Galena, the tether with Amber, the white shell with Flint, the desert fortress with Granite. The list: `WARES` in `crates/game/src/score.rs`, a line for each thing.
- **Colours**: the twelve sets that are no race's are for sale one by one, each once the solar system is won that shows it first. Those of a race come with its planet. The ground is chosen with the planet of a race, the colours apart, so they mix. Pairs that no level may have are refused here too: "Not on this ground".
- **The last look, Everybody**, costs nothing: it comes with the win of Krateron, units and buildings apart, and has a shelf of its own. The three of a squad are of three peoples, and each kind of building is that of another one: base stealth keep, panels white shell, drill saucer, tower tether, high tower desert fortress. `Race::Every` and `Dress::Every` in `crates/planet/src/build/world.rs`.
- **What can be earned and what it costs.** A planet gives 2 to 4 coins with its hard win. All of them buy about two thirds of everything, and a test counts that from the map: `the_coins_of_all_planets_buy_about_two_thirds_of_what_is_sold_with_them`.

| Solar systems | Coins | Put up for sale | Cost |
|---|---|---|---|
| Tuff to Granite, 21 planets | 46 | units 6, buildings 10 and planet 4 of five races | 100 |
| Jet, Slate, Mica, Pyrite, Pumice, Onyx | 2 or more a planet | deep blue, ash, ink, violet, rust, brass: 12 each | 72 |
| Salt, Chalk, Opal, Jasper, Gneiss, Quartz | 2 or more a planet | copper, rose, bone and mint: 18 each | 72 |
| Marble, Clay, Agate, Coral, Garnet, Krateron | 2 or more a planet | ember and dark red: 24 each | 48 |

- The map shows the coins that can be spent, the receipt all that were earned. A tap on the coins of the map leads to the store, and from there back to the map as it was: `docs/interface.md`, "The store". `Save::buy` is the only way to buy: it asks for the coins, the solar system, and whether it is there already.
- The save keeps by name what was bought, what was paid and what is chosen.

## Achievements

The same on every device. The game finds out what was achieved and tells its shell, which hands it to the stores. No screen of the game shows them: two keys in the pause of the map open those of the phone. The list is `crates/game/achievements.txt`: id, points, steps, in the order players see them.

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
| `jet` | Light reading | Win Jet | 10 | | save |
| `slate` | You were warned | Win Slate | 10 | | save |
| `mica` | It is not lost | Win Mica | 10 | | save |
| `pyrite` | Satisfied customers | Win Pyrite | 10 | | save |
| `pumice` | On course | Win Pumice | 10 | | save |
| `onyx` | Almost sure | Win Onyx | 20 | | save |
| `salt` | Just a little more | Win Salt | 10 | | save |
| `chalk` | One too many | Win Chalk | 10 | | save |
| `opal` | No comment | Win Opal | 10 | | save |
| `jasper` | Nothing to complain about | Win Jasper | 10 | | save |
| `gneiss` | All in order | Win Gneiss | 10 | | save |
| `quartz` | Good morning again | Win Quartz | 20 | | save |
| `marble` | Page two of ninety | Win Marble | 10 | | save |
| `clay` | Nothing can happen | Win Clay | 10 | | save |
| `agate` | Not a sound | Win Agate | 10 | | save |
| `coral` | Please hold the line | Win Coral | 10 | | save |
| `garnet` | The real one | Win Garnet | 10 | | save |
| `krateron` | Promised to everybody | Win Krateron | 30 | | save |
| `planets21` | Twenty-one | Win 21 planets | 50 | 21 | save |
| `planets50` | Fifty | Win 50 planets | 25 | 50 | save |
| `planets100` | One hundred | Win 100 planets | 35 | 100 | save |
| `hard1` | Once more | Win a planet on a second visit | 15 | | save |
| `hard10` | Sharper | Win 10 planets on a second visit | 30 | 10 | save |
| `hard21` | Sharpest | Win 21 planets on a second visit | 50 | 21 | save |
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
| `hold` | Still here | Win a planet by holding out | 10 | | match |
| `fog` | Out of the clouds | Win a planet in fog | 10 | | match |
| `favour` | Much obliged | Do somebody a favour | 10 | | save |
| `free1` | New ground | Win a planet in free play | 10 | | match |
| `free10` | Far from home | Win 10 planets in free play | 25 | 10 | match |
| `rivals3` | Three against one | Win in free play against three rivals | 20 | | match |
| `sharp3` | Sharp company | Win in free play at Sharp 3 | 25 | | match |
| `week1` | This week | Win the weekly planet | 10 | | match |
| `week5` | Regular | Win the weekly planet in 5 different weeks | 30 | 5 | match |

- **From the save**: counted each time from the wins, the skills, the coins and what was bought. So who comes from an older version has them at once. 46 counts as any other. Coins that were spent count too.
- **From the match**: noted in the save when the turn or the match ends, for Undo can take a turn back. `done` holds the ids, `count spires 12` and `count free 3` what goes on over many matches. A match that is opened again is played again from its commands, and that notes nothing.
- A unit that falls with its land counts for `cut` and for `three`. A rival held enough land when one of his turns ended with the share the planet asks for. `whole`, `land`, `late` and `moved` can be won in free play too, and Easier counts like any other win.
- `hold` and `fog` ask what the planet was at its start. Fog that went away midway counts. Both can be won in free play too. The weekly planet has neither.
- `favour` comes from the save: one favour that is done. The name of an achievement carries the joke of its solar system, never its end.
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

What the player calls a galaxy is a `cloud` in the files and in the code, and what is a `galaxy` there he calls a solar system.

`crates/rules/levels/map.txt` holds both, `crates/rules/levels/<galaxy>.txt` the levels of one solar system, in the order of the map. The last one is the final planet. No words stand there: names, cards and all that is said are in `crates/game/words/en/<galaxy>.txt`, by the number of the planet, the moment, the place in the talk and who speaks. `bought=1` behind that name: these words take the place of the line below when the player's buildings were bought, whatever they are, `docs/systems/flint.md`.

A new solar system brings files of its own and one line, so many can be made side by side:

| What | Where |
|---|---|
| its line | `crates/rules/levels/map.txt`, below its cloud |
| its planets | `crates/rules/levels/marble.txt` |
| its words in all languages | `crates/game/words/<language>/marble.txt` |
| its characters | `crates/kit/sprites/letters-{ja,ko,zh-Hans,zh-Hant}/marble.txt`, made by `art/source/letters/characters.py` |
| its page | `docs/systems/marble.md` |

All lines of 1.1 stay, these are new:

| Line | Means |
|---|---|
| `cloud lost after home` | in `map.txt`: a galaxy of the player, and the one before it, whose last solar system opens it. Its own stand below it, six at most |
| `galaxy flint after obsidian` | below it: file, the galaxy that must be won. `after 2 of galena amber flint`: any two of them. No `after`: it opens with its cloud |
| `after 42 43` | in a level: the planets of its galaxy that must be won first. Without it the planet opens with the galaxy |
| `star hole 16` | at the top of a galaxy's file: what burns in its middle, `sun`, `two` or `hole`, and its radius where there is room. No line: `sun 17` |
| `checked` | at the top of a galaxy's file: its planets are finished, the bots test them in `cargo x check` |
| `gives tower` | what the win gives, if anything: a skill, or `free`, `size6`, `rivals3`, `sharp3`, `hold`, `fog`, `end` |
| `say <moment> <who> <mood>` | who: `ring`, `hood`, `machine`, `officer`, `ticket` (the officer behind a counter), `lady`, `commander`, and who came after them: `FIGURES` in `crates/rules/src/level.rs`. Moods: `calm`, `glad`, `low`, `thinking`, `surprised`, `worried`, `angry`, `alarm`. Without both it is the ring. `ring calm drill`: he speaks of the nearest `base`, `drill`, `panels`, `tower` or `high` of a rival, and the planet shows it. Several of one moment follow each other. `say begin` and `say loss` stand at the top of a galaxy's file |
| `when round 5 spires 12 14` | something happens midway, below |
| `wave 4 blue rank1 12 14` | when round 4 begins these units of blue stand on these tiles. Nobody speaks of it, but in round 3 a mark in the colour of blue stands there, and a tap says what comes. Who stands there first keeps it out |
| `goal hold 12` | the player has to hold out: a base of his still stands after 12 rounds. No `par`, it is 13 by itself |
| `par 13` | the good number of turns, `hard par 15` where hard has another |
| `coins 1` | for the win. Hard is always 1 more |
| `was 4` | a level of 1.1. Who has won it has won this planet. The list stands under "The planets" |
| `race yellow saucer` | how the base, the drills, the panels and the units of a side look: `shell`, `saucer`, `keep`, `fortress`, `tether`. No line: `basalt`. `race yellow saucer keep`: the buildings of the first, the units of the second. `race red fortress`: the player lives in that house on this planet, whatever he has bought, his units stay as they are. Rules, prices and rivals are the same for all |
| `ground moss`, `colours sand` | what the planet is made of, and its colours: `ice`, `pearl`, `moss`, `lava`, `sand`, `moor` for both, and for colours `deep`, `ash`, `ink`, `violet`, `rust`, `brass`, `copper`, `rose`, `bone`, `mint`, `ember`, `garnet` too. Each line may stand alone. What is not said is that of the home of the first rival who is not basalt. Pairs on which words or sides are hard to see, or that look muddy, are refused: `UNREAD` and `MUDDY` in `crates/planet/src/home.rs`. To see them: `cargo x look colours-sand`, and in the scene `colours` a tap goes on to the next |
| `fog` | it lies in fog, for the player and for the rivals: `docs/rules.md`, "Fog". No word stands behind it |
| `north` | it opens with north up and its land in the middle, whoever plays where, so planets with the same land look the same. No line: the player's base lies low |
| `raid` | taking a base is what the planet is about: who runs straight at one may win. No line: the bots say so if that is the quickest way, "Three checks" |
| `like 102` | its rivals choose as they do on planet 102: who plays the same there and here sees the same. No line: as on no other planet |
| `hard <line>` | played hard, this line takes the place of the line that starts with the same word, for `stock`, `rival`, `learnt` and `skills` with the same side too. One `hard when` takes the place of all lines `when`, so does `hard wave`. `hard when never`: nothing happens |
| `skills blue rank2 rank3` | what one side can learn. Red's list in the file is the least the planet needs, and what red has `learnt` must stand in it. In the game all that was found takes its place |

A planet is a place, not a board: something can happen there between the start and the end. Each `when` happens once in a match.

| When | Means |
|---|---|
| `when round 5` | this round begins. 2 or later |
| `when land 40` | the player has 40 % of the land or more |
| `when base 31 falls` | somebody takes the base that stands there from the start |
| `when tile 12 taken` | the player takes this tile |
| `when land 40 or round 12` | two of them, whichever comes first. Units that come with `land` or a round sleep there until then: a mark in their colour lies on the tile as soon as it is in sight, and a tap says that they sleep |

Behind it stands what happens, one thing in a line. Lines with the same `when` happen at once, in whatever order they stand.

| Then | Means |
|---|---|
| `spires 12 14` | spires grow on these tiles, where they are free |
| `clear 12` | what stands there is gone. Units and bases stay |
| `tower 12` | a tower, on a free tile that belongs to somebody |
| `give blue 14 15` | land, with what stands on it. Far from blue's other land a base is founded on the first of these tiles without a unit |
| `blue rank1 14` | a unit, and its tile is blue's. Not where something stands |
| `ore red 5`, `energy red 5` | into the store of the largest realm |
| `fog off` | the fog is gone |
| `colours ash` | the whole planet changes its colours, by the words of the line `colours` |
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
| `again` | in place of `start` on a planet that was won, once. None: `start`. Who has Talks at every visit, or asked for all talks anew and has not heard the first one since, hears `start` |
| `hardstart` | in place of `start` on the second visit, which is hard: why there is trouble again. No `hard` before it. None: `start` |
| `visit` | in place of the card of a planet that was won: one line by who lives there, two rows of 30 letters. No name stands before it: a row is as long as the room on a lying phone |

- The planets have numbers from 31 on. **The 23 levels of 1.1 stay in `campaign.txt`**, so that an old save opens and an old match goes on. Nobody sees them on the map.
- A match keeps what red had found when it began. So it plays the same again.

## A race

A race is how the base, the drills, the panels, the towers and the units of a side look. Nothing else: rules, prices, what a unit can do and what a rival does are the same for all.

- Red is basalt until he buys another look. His units and his buildings are chosen apart. A new match shows what is chosen, and so does the near planet on the map. A match that runs keeps its look.
- A planet's file gives the rivals theirs, units and buildings apart where it says two, free play by its number.
- The side is told by its colour and the cuts of its border, never by its race. Two sides may have the same one.
- What is taken gets the look of its new side at once, on the same place. A unit keeps its clothes on any land.
- The store shows a drill and panels as basalt has them.

How each is told from the others: `docs/interface.md`, "The six races".

## Music

Seven songs, one at a time, without an end: `crates/game/src/music.rs`. The game makes each one itself when it is needed, from a list of notes: `crates/music`. No recording, and no net. On the web it is made in parts and sounds from the first one on, while the rest is made: `shell/web/music.js`.

| Where | Song |
|---|---|
| Title, map, the choice of free play, and the guide opened from there | Orbit |
| A match against basalt, or without a rival | Thaw |
| Against the stealth keep | Cloak |
| Against the saucer | Routine |
| Against the tether | Hold |
| Against the white shell | Even |
| Against the desert fortress | Welcome |

- The units of the first rival count, in free play too. The song stays in the pause, at the end, and in the guide and the settings opened from the match.
- Music and sound have a key each in the settings: one off leaves the other. Off: nothing of the music is loaded. A save from before the key has the music as its sound.

## The language

- The game speaks the language of the system. The first start leads straight into a match, so the settings with the key Language open from the pause of a match too, and the pause opens while somebody speaks. From any match it is Pause, Settings, Language, never farther.
- Behind it: all languages, each by its own name in its own letters. Who opened a wrong one finds the way back. First stands that of the system.
- A tap changes it at once, on this screen too. Back leads to the settings, from there to the pause, and the match goes on as it was.
- On the web another language is loaded at the tap. Without a net the list says so, and the old one stays.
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
| Favours | the one that is farther: asked, done, thanked. What is done on one is done |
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
- On the map the plate of a galaxy says once that planets came. In First steps on a new device Ring says it at the start of an own turn, and leads to the map. In any other match nothing is seen.
- For the shell, in this order: `Game::join` with what lies outside, `Game::progress`, which has something only if that lacks something, then `Game::written` once it lies there.

## The test menu

Nobody can try all planets one after the other. So a game from TestFlight has one key more in both pauses, Test: `crates/game/src/test.rs`. **There is one build.** The same file goes to TestFlight and to the App Store, and the app asks the store where it came from: `shell/ios/Krateron/Tester.swift`. Only a verified `sandbox` calls `Game::tester`. Android, the web and the app from GitHub have no such answer and no menu.

| Key | Does |
|---|---|
| Planets | a solar system, a planet: wins all up to this one. One that is won: closes it and all behind it |
| Talks | a solar system, a planet, a moment: its match begins with this talk |
| Win, Lose | ends the match that runs, or the one that was left |
| 50 ore, 50 energy | for each own realm |
| All skills, No skills | what can be learnt, in this match and in the next ones |
| All coins, No coins | as many as there can be, or 0 |
| Speed | the scene `speed`: `docs/engine.md` |
| My own save | back to the player's own, as it was |

- **It has a save of its own.** The first tap that changes something puts the player's aside. From then on nothing is kept, achieved, ranked, sent or joined: no Game Center, no iCloud, and the key in the pause is called Test save. What comes from outside meanwhile is for the player's own and waits.
- It lasts until My own save, or until the app ends: then the player's own is there again.
- Without a tester no key, no scene and no control leads there. `cargo x look test` shows it on a computer.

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
| Hold out | Sometimes you only hold out: keep a base until the last turn is over. The bar counts the turns. A mark tells where a rival's unit comes next, if the tile is free. | the first planet with `goal hold` |

## The logbook

In the pause of the map, `crates/game/src/logbook.rs`. It turns its pages as the guide does. Nothing in it can be lost or has to be done.

- **Figures**: a page for each one that speaks on the map, in the order in which one meets them. Met is who speaks on a planet the player has been on. He says one line, and another one once more of the story is over: which solar system has to be won for it stands beside the line in `lines`. Who was not met is a dark shape without a name.
- **Peoples**: a page for each, in the order of the store: its base and its units on its own planet, and one sentence. It is there once the player was on a planet of its solar system.
- **Planets**: the last page. Each galaxy the map shows, with how many of its planets are won and a dot for each planet, red once it is won, apart by solar system. Ring stands behind it: it keeps the count. A new galaxy is there by itself.
- All figures have their first line already, also those whose planets are not on the map yet: a figure is there by itself as soon as a level lets it speak. A new `Figure` does not build without its line, `logbook.<figure>.1` in all languages and its place in `lines`. More lines once more of its story is over. A new people comes with its things in the store.

## Free play

A planet from a number, `crates/rules/src/make.rs`. Size, rivals and how sharp they are are its first three digits. The same number is the same land on every device. Its name is made from the last four, `tabs::name`, each of a size has its own. The stolen base opens it with Small and Middle, two places, sharp 1 and 2. The garden, The terrace and The best view give Large, the third place and sharp 3. Who had it in 1.1 keeps all of it.

- **Fair.** The ball is turned or mirrored so that one side lies on the next: every side sees the same land, spires, base and unit. What is left is who begins.
- Bases lie as far apart as all of them fit within 50° of the middle. On size 4 four sides sit close: whoever begins wins 31 % there, the other three 15 to 31 %. It is allowed all the same, as on every size.
- 36 to 44 % of the ball is land. One continent, or in 4 of 10 a strait between the sides with one bridge over the middle. All land is in reach on foot. About one tile in nine is spires, in groups.
- All twenty skills for every side, also those red has not found. The weekly planet keeps the first ten, so that all play the same one. One unit of rank 1, 5 ore and 5 energy for each side.
- Red has the look he has chosen. **Three places stand against him**, yellow, green and blue, each with a seat of its own: a rival as sharp as chosen, each for itself, a person, or nobody, at least one is somebody: `Seat`, `Table` in `crates/game/src/match_.rs`. As many as sit there is the second digit of the number; who sits where changes the names of the sides, never the land. Units and buildings of each place are chosen apart and cost nothing. 60, 80 or 40 percent of the land win, or holding out for 20 rounds: that once The last post is won, and not where a person sits, for only red can hold out. **Fog** is on or off, off at first, once The lamp room is won, on every size and for the rivals too; not where a person sits. The planet above the tabs lies in it as well. The save keeps all of it for the next planet.
- A kept match keeps its seats, its looks and its planet. One that was left goes on: free play opens on its planet, and Play leads back into it, until something of it is changed.
- Every number stands on ice, until the store has sold a planet of another race or a set of colours. Then ground and colours are chosen here too, and can be mixed, but for pairs that do not go together: `Home::is_refused`. Such a ground comes in its own colours. The number does not hold them: the same number stays the same land.
- Sharp 1: random, hostility 30. 2: short, 40. 3: greedy, 50, as good as the good bot, which then wins its share and not 60 %.

60 planets of each kind, with all twenty skills (bot, 2027-01-02). Equals: all sides are the good bot, red begins. The rest up to 100 % had no winner after 100 turns.

| Size, sides | Land | Equals win, in the order of their turns | Good bot wins against sharp 1, 2, 3 | Usual turns |
|---|---|---|---|---|
| 4, 2 | 59 to 71 | 66, 33 % | 100, 88, 58 % | 13, 22, 22 |
| 4, 3 | 60 to 72 | 41, 20, 38 % | 98, 70, 30 % | 15, 28, 26 |
| 4, 4 | 59 to 73 | 31, 21, 31, 15 % | 100, **58**, 26 % | 16, 26, 27 |
| 5, 2 | 90 to 110 | 53, 46 % | 100, 96, 58 % | 19, 24, 22 |
| 5, 3 | 90 to 111 | 25, 31, 41 % | 100, 73, 31 % | 19, 31, 30 |
| 5, 4 | 90 to 112 | 20, 28, 23, 16 % | 100, **53**, 31 % | 21, 33, 40 |
| 6, 2 | 131 to 159 | 60, 38 % | 100, 98, 58 % | 23, 26, 27 |
| 6, 3 | 130 to 160 | 41, 28, 28 % | 98, 86, 41 % | 24, 31, 30 |
| 6, 4 | 131 to 161 | 18, 20, 18, 23 % | 100, **58**, 23 % | 26, **49**, 40 |

**In bold: over the limit of 45 turns, or under the limit of 60 % against sharp 2.** With the first ten skills alone the good bot won 84 % against sharp 2 over all kinds, with all twenty 76 %. Why is not measured.

- With two sides whoever begins wins more. 1 ore more for the other turns it around, 38 to 49 % on size 5: so all start the same.

### Several people

Up to four people play on one device, with and without rivals between them. `crates/game/src/play/people.rs`, scenes `people`, `people-next`, `people-won`.

- **Nothing stands between two turns**: no question, no tap. The turn of the next person begins at once, the land of that side comes into the middle of what the plate leaves of the planet, and the plate says `Green's turn`, below it what the plate would say anyway: what was lost, who wins soon, in the first round the goal. It stays until the first tap. For 0.6 seconds End turn does nothing: a second tap is still one of the person before.
- Each person sees the game as one alone does: the own side first in the bar, the own skills, the own stores. Each side keeps its name and its colour. In the code whoever has the turn is red: R-TURN-05, `Match::pass`, and `called` and `colour` know name and colour.
- What was lost since the own turn is told to the one who lost it.
- No lessons: nobody knows who has done them already.
- The end is one receipt for all. Nothing of it is kept or sent: no score, no achievement. Again starts the same land with the same seats.
- The match is kept with its seats and opens at the turn it was in, at the land of whose turn it is.
- A person without a base has no more turns. Once no person has one, the match is over.

## Favours

Small things to do on the way, each asked by a figure the player has met. `crates/game/favours.txt` has the list, `crates/game/src/favours.rs` the rest. No clock, no day, no row of days, and nothing is lost by waiting.

- **Three stand open at a time.** Who asks has spoken on a planet that is won. So the first one comes with The other leader, all three with The meeting, and a figure of a later galaxy asks as soon as its planets are there: nothing has to be added for it. Some wait for what they need: a tower, free play, three rivals.
- **One line in the voice of the figure**, and it alone tells what to do: `Win without a tower. I want to see if it can be done.` What says win counts at the win. All else counts once the turn in which it was done is over, and a loss takes nothing away.
- All of it in one match: on any planet, on a second visit, in free play, on the weekly planet. Not where several people play: nobody knows whose deed it is.
- **Done**: the receipt says it, a coin is paid. The figure says thanks in one line, then the next one takes its place.
- **Another**: this one goes, another one comes. It comes again when all others were asked. The key is there only if there is another one.
- What was asked stays, whoever is met meanwhile. Two that follow each other in the list are played in another way.
- Nothing that fills a number, nothing that takes more than one match, nothing that is done by the way in most matches.
- A new one: a line in `favours.txt`, its two lines of words in all languages, a case in `each_has_been_done_once`.

| Who | Asks for |
|---|---|
| Ring | two units cut off by one move. Never more than two units |
| Hood | a base before any unit. A lost base and still a win. No tower |
| Machine | six drills. One unit that takes three. Two turns more after the goal |
| Officer | three bases |
| Lady | no spires on the own land |
| Commander | a win with nothing built. Three units or buildings in one turn |
| Lamp | a unit of rank 3. A high tower |
| Siren | a unit that never leaves its tile. All spires stay |
| Pilot | a second base over water. Three quarters of the land |
| Knight | the land of one of two rivals is never entered. Nor are panels and drills |
| Kettle | ten units, all fed. A win against three rivals |
| Level | as many panels as drills. Exactly the tiles the goal asks for |
| Needle | Move again twice in a turn. A turn of nothing |
| Bellows | no unit taken. No unit of rank 1 at the end |
| Cage | no land of a rival before turn 8 |
| Plug | units of two rivals in one turn |

## The weekly planet

One planet for everybody, from Sunday to Sunday, 07:00 UTC. Then the weekly leaderboards of Google begin anew too. How it looks: `docs/interface.md`, "The week, achievements, leaderboards".

- `crates/rules/levels/weeks.txt` holds 156 planets of free play, one for each week of three years, then from the start again. Size 4 and 5, one or two rivals, Sharp 2: all that The stolen base opens.
- **One try a day**, a day begins at 07:00 UTC too. The same commands bring the same end, so without a limit the list would go to whoever repeats most.
- The number is shown nowhere, and what the rivals do and where spires grow is not as in free play: else one could practise there.
- A try begins with its match and ends with it. It has a place of its own beside the other match, neither costs the other. No Again, no Easier, no Hard.
- **It calls.** The first way to the map after The stolen base shows its galaxy with all suns, once. There its name is brighter as long as a try is ready.
- An open try goes first, and it takes nothing from today's: that one waits. Given up, it is lost. With its week it ends by itself.
- Its score: `docs/rules.md`, R-STAT-06. A try that ends after its week does not count.
- **In the save**: `days 20884 20885`, the days on which a try began, only these are closed. `week 2983 114`, the best of each week, 0 if all its tries were lost. The match that has the screen stands under `match`, the one that waits beside it under `left`. The level of a try is 9000000 and the number of its week.
- **Handed out** by `Game::asks` when it ends, once, won or lost, whatever the switch says: `week 114 1804402800`, the score and the second in which it stops counting.
- `Game::week` shows it, for a shell that somebody opened from outside for it. A match waits as it is, none begins.

## The open sky

Galaxies behind the last one, one after the other without an end, until more are made by hand. Everybody lives on Krateron now and has small wishes: `crates/game/words/en/sky.txt`.

- It is there once all planets made by hand are won, a second visit is not asked for. Each galaxy has four solar systems: a first one, two in any order, a last one. Each of these has three planets: two in any order, a last one. The next galaxy is not to be seen before all twelve planets of this one are won.
- **A solar system belongs to one figure**, and each of its planets is one wish: a name, a card, a line before, a line after. 48 wishes, three for each of sixteen figures, each with a ground, with people who live there, and with what it takes: land, ore, energy, holding out, or all that the others have.
- **A galaxy has a theme**: who lives there and which colours it has. Eight of them, `crates/rules/levels/sky.txt`. In four galaxies everybody is met once. After eight the themes come again with other maps, other names of suns and the second name of each planet.
- The units of the rivals are of the people who live there. Every second rival has moved into the houses that belong to the ground.
- **The maps** are those of free play, one for each planet of the first 13 galaxies, `crates/rules/levels/sky-maps.txt`: its number, its `par`, and how much ore or energy it asks for. Where one holds out, 12 to 16 rounds, it is the ore the others begin with: so much that who does nothing loses. Bots have found them, `cargo x play sky find`, so nobody waits and nothing is reckoned on the device. After them the maps of the last eight galaxies come again.
- It gets harder slowly: size, rivals and how sharp they are go up a step every second galaxy, from the ninth on they stay. Inside a galaxy the later systems and the last planet of each are harder. Five planets of 48 lie in fog.
- One coin for each solar system. Each planet counts for the achievements that ask for a number of planets, such as One hundred, and for no leaderboard.
- **In the save** only numbers: `sky 3`, so many galaxies are complete, and the scores of the planets of the galaxy that is open. The level of a planet is 100000, twelve for each galaxy before, and its place.
- The list of wishes changes: the planets are other ones, so look for the maps anew. A galaxy that is open then keeps its scores.

## Three checks without a person

They cost little and find what is confusing, dead, too long or unfair. No bot proves fun.

**A. Bots.** `cargo x play`, no pictures, seconds.

| Who plays | Where | Pass |
|---|---|---|
| Nobody: red only ends its turns | every planet | loses, in 40 turns at most. So each can be lost |
| Follows the lights: only what is ready, in random order, learns as soon as it can pay | Tuff | wins 95 % or more, on First steps 90 % also after two turns in which it did nothing |
| The same, with the three skills of Tuff | every planet that opens with its solar system, after Tuff | wins 30 to 95 %, The meeting 80 % or more |
| The good bot with the three skills of Tuff | every planet after Tuff: of the solar systems that give more one can be left out | wins 60 to 95 %, 60 % or more on those that open with their solar system |
| The good bot with the eight skills of Home | every planet, hard | wins 35 to 75 % |
| The good bot | everywhere | 45 turns at most. `par` is the turn in which the fastest quarter of its wins ends, normal and hard. On The closed gate it never learns Rank 2: there `par` is a turn less than the lights need |
| Runs at the base: each unit becomes rank 2 as soon as it can be paid, all go straight at the nearest base, nothing else | every planet, normal and hard. The 21 of the first galaxy are only told, they stay | wins no more often than the good bot, and its usual win takes two thirds of `par` or more. Where the goal is ore, energy or to hold out: `par` or more, so that the goal is the quickest way. Under 10 % of wins the turns do not count. A planet whose idea is to take a base has the line `raid` |
| The good bot, `cargo x play weeks`, each planet of `weeks.txt`, 40 matches | the weekly planet | wins 60 % or more, 45 turns at most, and `par` as on the map |
| The good bot, `cargo x play sky`, each planet of `sky-maps.txt`, 24 matches | the open sky | wins 50 % or more, in 12 to 45 turns, `par` as on the map, and who does nothing loses in 50 turns where land, ore, energy or time wins |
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

2027-01-02, three more, before the second galaxy was finished. Two began with First steps, on a phone and at 585 × 745, one in the middle of the game with seven planets won and 14 coins.

| | From zero | In the middle |
|---|---|---|
| Won | 5 of 6, the sixth was open and ahead. 33 to 53 taps a planet, 4 or 5 turns | The field and The workshop, 5 turns each |
| Lost | no match, no base | no match, no base, no unit |
| Would play on | yes, "if the next group is as easy, I stop" | yes, "not for long if the rush at the base always wins" |

What two of them met was mended at once: the plate over the own land (#1054), zeros on the receipt and closed colours in the store (#1055), nine lines and a word for land that joins (#1056).

The same day, fourteen more in the second galaxy, each with a save in which all before was won, so what the first galaxy teaches they did not know. About 160 taps each. Planets in the order of the map.

| Planets | Who | How it went | Hard, 1 to 5 | Fun, 1 to 5 |
|---|---|---|---|---|
| Jet 53, 54 | phone, and 585 × 745 | 53 won twice; 54 won, and left open | 2, 4 | 4, 4 |
| Slate 58, 59 | phone, and 585 × 745 | both won by both | 2, 2 to 3 | 4, 3 to 4 |
| Mica 62, 63 | 585 × 745 | won; open and ahead | 4, 3 | 4, 4 |
| Pumice 71, 72 | 585 × 745 | won; open and behind | 3, 4 | 4, 3 |
| Onyx 75, 76 | phone | won on the second try; open and even | 4, 3 | 5, 4 |
| Salt 80, 81 | phone | won; given up, then open and ahead | 3, 4 | 4, 4 |
| Chalk 84 | phone | open and ahead | 3 | 4 |
| Opal 90, 91 | phone | lost; open | | |
| Quartz 104 | phone | not won in two tries | 4 | 4 |
| Marble 107, 110 | two on a phone | won on the second try; as good as lost | 4, 5 | 4, 3 |
| Clay 113 | 585 × 745 | won | 3 | 4 |
| Coral 121, 122, 123 | two on a phone | won; won; open and behind | 2, 3, 4 | 4, 4, 3 |

One won by running at the bases first: planet 75, in 4 turns where 7 are good. All who were asked would play on, one of them not on planet 123: the idea of it, the goals, had not come up in six turns.

Mended: the lesson that turned the land away in a low window (#1100), the win told after the losses, the turns of a planet that is held, a tap on a sign (#1107), the lesson Skills while nobody can pay (#1110), the sign of who lands, two lines, the empty coin (#1120), the plate over the land in a low window (#1123), two taps that seemed lost (#1127), ore told as energy (#1132).

The last one came after all of that, as new as the others, on a phone with 280 taps: 53 won in 6 turns, 54 won at the first try in 18 turns, where 8 are good, 55 open after 6 turns with 23 of 26 tiles. She would play on.

**What holds for every planet**

- **A rival has to be able to hurt.** His base is not left alone: a unit of rank 2 beside it, or a second base far away. Else the quickest way is always to run at it with Rank 2, and nothing else on the planet is met.
- **The goal of a planet is its quickest way to win.** At The workshop one made 3 ore of the 12 and took all bases.
- **A name is said where the thing is first seen**, in what it looks like there: spires are dark rock on ice and trees on moss.
- **What is said names what to do and what comes of it.** "Raise both, and one goes dark": nobody knew that it is gone then.
- **What changes by itself gets a word**: ore, energy, a base that comes back.
- **Why one is there** can be told back after the planet, or the card and the first talk are not clear yet.
- **Who stands to lose something by what is said midway sees it the turn before**, and the plate says why it is gone. On planet 122 a talk gave land away with a unit on it.
- **A rule that was told is the whole rule.** "They wake when you hold two fifths", and they woke in round 12 too, without a word: the worst point of the last player.
- **A number is a number.** "Two fifths of the planet" was counted by hand by both who read it.
- **The card names what one does**, not only the story: "Find its pier in the dark", and no pier is to be seen.
- **A hint that one needs is there in the second try too.**
- **Energy has a use.** Four of the first five had up to 117 of it and one ore a turn. Who does not know the drill does not find it: Ring or the first talk names the skill.
- **The end is played, not waited for.** Where one has to hold out, a rival comes in the last turns too.

A runs in `ci`. B and C run once at the end of a milestone, never on a pull request.
