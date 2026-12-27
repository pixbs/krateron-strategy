# What the player sees and learns

The last game failed here: a first level of 362 tiles, the rival on the far side of the planet, five kinds of action at once, dead buttons. This page is the answer. Numbers marked "bot" were measured with the real rules.

## Four signals

The same everywhere. Each has motion or shape, never colour alone.

| Signal | Looks like | Means |
|---|---|---|
| Ready | The unit stands high on its needles, a stone of light hops over it. Over a base that can buy, ore hops | This can do something useful now |
| Done | It sits on its knees and is still, only the foot of its light burns | Nothing more this turn |
| Ring | A ring 3 px wide in the side's colour, just inside the edge of the tile | Tap here and it happens |
| Target | The sign of a target hops over it | Tap here and something of the rival is gone |

How they are drawn: `docs/interface.md`, "Parts".

- **Useful** is stricter than legal. A unit is ready when it can claim, fight or rank up. Walking inside its own land is legal but not ready: a still dot. A base is ready when a purchase it can pay makes no unit go dark next turn. `useful` in the rules answers both.
- At most three kinds of hint at one time.
- Tiles a unit cannot enter show the rank it would need, when it stands beside them.

## Every moment of a turn

| Moment | On the planet | In the interface |
|---|---|---|
| Nothing chosen | Over what is ready something hops, all else is still | End turn is quiet and counts the units that are still ready. A tap on the count goes to the next one |
| A unit chosen | It lifts. Rings where it can claim, targets where it can fight, a dot on own land | Its rank, and one button: rank up, with the price and "instead of moving" as a picture |
| A base or an own empty tile chosen | The realm gets its outline. Free tiles get a ring. A ghost of the chosen thing stands on the tile | Ore and energy of this realm. Up to three cards: unit, panels, drill, each with picture, price and what changes a turn |
| Too dear | Nothing hops over the base | The card is off and keeps its price. A tap shakes it. No message |
| A purchase would starve a unit | That unit shows a cracked light | The energy of next turn is below zero on the card. Still allowed |
| Nothing left to do | The planet is calm | End turn fills with light. It is the only thing that moves |
| The goal is met | The own land lights up from the base outwards | The same button says Win |
| A rival's unit tapped | The tiles it can reach, in its colour. Own units it can take show a target | Its rank |
| The rival's turn | The camera goes to each move. A line from start to end. Changed tiles flash once | The rival's colour owns the edge of the screen. Buttons are away. A tap makes it faster. 8 seconds at most |
| Something was lost | It breaks apart. A mark stays until the player acts | At most three chips: unit, land, base moved. A tap goes there |
| The base moved | It flies in an arc from the old tile to the new one. A rival's: the stones of its way lie there until the next command, also to the second base of a land that was cut | |
| Energy runs out next turn | The very units that will go dark show a cracked light | Energy shows the stock now and next turn. End turn shows the same sign. No question asked |

- Next turn's ore and energy, who goes dark and whether this turn wins come from one place: end the turn on a copy of the state. No second set of formulas.
- Always there: the goal, undo, end turn. On a phone under the thumb.
- No confirm window anywhere. Undo and the light of the button replace it.
- A line of help comes only after 8 seconds without a tap or two wrong taps.

## View

- A match opens with the player's base low and the rival's high, both within 50° of the middle.
- Tiles on a phone 390 px wide, planet 350 px: n = 2 about 93 px, 3: 71, 4: 51, 5: 39, 6: 32. A tap needs 44. So n = 5 opens at zoom 1.15 and n = 6 at 1.4.
- A tall base hides one or two tiles behind it. The planet turns by itself to what matters: a chosen unit that was out of sight with all its rings, the rival's move, the loss. A unit in sight is chosen without a turn.

## Campaign

- One new idea a level. What was not taught does not exist yet: no button, no number, no thing on the map. Ore appears in level 2, energy in level 5.
- One line of text, 8 words at most. The word tutorial is never used.
- Losing: again, at once, in under a second. Who has no base left has lost, though two rivals go on: nobody watches their war. From level 10 on also easier: 5 more ore.
- Levels are in `crates/rules/levels/campaign.txt`, every tile listed. Shape and size are tested, beauty is not.

| # | New idea | n, land | Won by | Proof that it was understood | Turns, best and usual (bot) |
|---|---|---|---|---|---|
| 1 | Move and claim, end turn | 2, 6 | All land | Only moves can do it | 4, 4 |
| 2 | A new unit costs ore | 2, 6 | All land | No unit at the start | 2, 2 |
| 3 | A rival and his base | 3, 8 | No blue tile left | His base was taken | 2, 3 |
| 4 | Rank 2 beats rank 1 | 3, 9 | No blue tile left | Cannot be won without it | 3, 4 |
| 5 | Units eat energy, panels give it | 2, 7 | +4 energy a turn, nobody dark | Out of reach without panels. Room for them is only over the neck | 2, 2 |
| 6 | A drill turns energy into ore | 3, 13 | +5 ore a turn | Needs two running drills | 2, 4 |
| 7 | Spires spread | 3, 12 | All land | Every spire was entered | 4, 4 |
| 8 | Rank 3 beats rank 2 | 3, 10 | No blue tile left | His guard fell to rank 3 | 3, 5 |
| 9 | Cut a realm in two | 4, 16 | No blue tile left | A cut came before the win | 4, 6 |
| 10 | The rival moves | 4, 12 | No blue tile left | The win | 3, 6 |
| 11 | Hold the land | 4, 30 | 60 % for 3 turns | Three full pips in a row | 5, 6 |

Then six matches with everything open, 60 % for 3 turns:

| # | n, land | The place | Rivals: hostility, how they play | A good bot wins (bot) |
|---|---|---|---|---|
| 12 | 4, 29 | Two lands, one neck, spires on the far coasts | 30, random | 100 %, 10 turns |
| 13 | 5, 81 | A ring around a sea, spires in all three ways | 40, random and short | 100 %, 16 |
| 14 | 5, 72 | A mountain of spires in the middle, two large rivals | two: 80, short | 93 %, 23 |
| 15 | 5, 70 | A ring around a sea, a wide way and a thin one | 25, greedy | 82 %, 16 |
| 16 | 5, 81 | As 13 | two: 50, greedy | 71 %, 24 |
| 17 | 6, 100 | Three arms that meet in one middle | two: 50, greedy | 68 %, 21 |

- Each map is the same seen from every base, all land can be reached, every base lies within 50° of the middle. What differs is what a side starts with: ore, energy, land, units.
- From random to greedy is a cliff. Short, greedy with three commands a turn, is the step between. The bot that follows the lights wins 12 in 93 %, 14 in 16 %, 17 never.
- The ore a greedy rival starts with decides more than his hostility. Tune that first.
- The warning before a rival wins: two pips, or twice the player's land, two turns before. So it was in every game the bots lost.
- Taps a turn grow with the ore of the start and the size of the land. 12 is small and starts with 2 ore: a newcomer needed 8 taps a turn, 12 before.
- 13 and 16 share a map on purpose: the same place, a sharper rival.

Then six short levels that teach the skills, `docs/more.md`. Each begins with a pipe: until it is learnt nothing calls on the planet, and the way to the skills stands up alone. The line comes only as help, on a free planet too.

| # | New idea | n, land | Skills listed, learnt at the start | Won by | Proof that it was understood | Turns, best and usual (bot) |
|---|---|---|---|---|---|---|
| 18 | Learn | 2, 4 | Rank 2, Panels, Drill. None | No blue tile left | His base needs rank 2 | 2, 2 |
| 19 | Guard | 3, 13 | Rank 2, Guard. Rank 2 | 60 % for 2 turns | Two units leave the front to claim the last two tiles. The front tile beside neither falls, the two beside them stand. Without Guard all three fall | 2, 2 |
| 20 | Harvest | 3, 19 | Drill, Harvest. Drill | All land | Spires everywhere, 1 ore, one unit that eats the base's ore | 4, 5 |
| 21 | Deep drill | 2, 10 | Drill, Harvest, Deep drill. All but Deep drill | +10 ore a turn | Spires cleared make room and ore for a third drill, energy feeds no fourth: 9 at most without, 10 with | 2, 2 |
| 22 | Crossing | 3, 7 | Rank 2, Panels, Crossing. All but Crossing | No blue tile left | Blue sits behind one tile of water | 4, 5 |
| 23 | Again | 3, 13 | all nine. All but Again | No blue tile left | One unit, no ore for a second | 3, 3 |

- A level lists the chain of its idea and what its map runs on, as levels 5 to 7 allow only what they teach. Rank 3 is listed only in 23: one pipe is open, the new one.
- The store holds the price of the pipe, and 1 ore more in 20. 18 holds 16: all three pipes and one rank up, in any order.
- 22 is the one level with land out of reach on foot.

## Free play

A planet from a number, `crates/rules/src/make.rs`. Size, rivals and how sharp they are are its first three digits. The same number is the same planet on every device.

- **Fair.** The ball is turned or mirrored so that one side lies on the next: every side sees the same land, spires, base and unit. What is left is who begins.
- Bases lie as far apart as all of them fit within 50° of the middle. On size 4 that is too near for four sides: whoever began won 58 %, the one beside it 2 %. So size 4 has two rivals at most.
- 36 to 44 % of the ball is land. One continent, or in 4 of 10 a strait between the sides with one bridge over the middle. All land is in reach on foot. About one tile in nine is spires, in groups.
- All nine skills, one unit of rank 1, 5 ore and 5 energy for each side.
- Sharp 1: random, hostility 30. 2: short, 40. 3: greedy, 50, as good as the good bot, which then wins its share and not 60 %.

200 planets of each kind (bot). Equals: all sides are the good bot, red begins. The rest up to 100 % had no winner after 100 turns.

| Size, sides | Land | Equals win, in the order of their turns | Good bot wins against sharp 1, 2, 3 | Usual turns |
|---|---|---|---|---|
| 4, 2 | 59 to 71 | 50, 47 % | 100, 97, 54 % | 14, 17, 19 |
| 4, 3 | 60 to 72 | 32, 39, 27 % | 100, 68, 34 % | 15, 28, 26 |
| 5, 2 | 90 to 110 | 52, 34 % | 100, 99, 53 % | 18, 21, 23 |
| 5, 3 | 90 to 111 | 48, 25, 25 % | 100, 91, 40 % | 19, 33, 30 |
| 5, 4 | 90 to 112 | 21, 17, 12, 14 % | 99, 70, 18 % | 22, 40, 36 |
| 6, 2 | 131 to 159 | 51, 38 % | 100, 97, 52 % | 21, 24, 25 |
| 6, 3 | 130 to 160 | 27, 26, 19 % | 99, 81, 30 % | 24, 30, 32 |
| 6, 4 | 131 to 161 | 16, 20, 14, 12 % | 98, 68, 14 % | 28, 39, 45 |

- With two sides whoever begins wins more. 1 ore more for the other turns it around, 38 to 49 % on size 5: so all start the same.

## Three checks without a person

They cost little and find what is confusing, dead, too long or unfair. No bot proves fun.

**A. Follow the lights.** A bot does only what is ready, in random order, and ends the turn when nothing is. `cargo x play`, no pictures, seconds.

| Measure | Pass |
|---|---|
| Levels 1 to 11 and 18 to 23 | wins 95 % or more, usual turns at most twice the table. In 18 to 23 it learns a pipe as soon as it can pay, and moves a unit again when nothing else is ready |
| The same bot that stops early one time in five | wins 70 % or more |
| The new idea switched off, levels 2, 4, 5, 6 | never wins. Level 8: three times longer |
| The new skill not listed and its price gone from the store, levels 18, 19, 21, 22 | never wins. Levels 20 and 23: three times longer |
| Good bot, 12 to 17 | wins 60 to 100 %, 45 turns at most |
| Good bot, free play: `cargo x play free`, 200 planets of each kind | wins 60 % or more against sharp 1 and 2, 45 turns at most. First picture as below |
| Turns with nothing ready at the start, no pipe to pay for either | 1 in 10 at most |
| First picture | every base within 50° of the middle, tiles of 44 px or more |

**B. Cold eyes.** Somebody who knows neither rules nor code gets one picture of 390 × 844 and answers: which is my base, where is the rival, what can act, where may the chosen unit go, how do I win, what would you tap next. Pass: 5 of 6, the first two always. A miss goes to the signal, never to a longer text.

**C. Blind play with a diary.** The same kind of player plays levels 1 to 5 and 12 by picture and tap, and writes one line a turn: I want … because …

| Measure | Pass |
|---|---|
| Level 1 | won in 20 taps |
| Refused taps | 1 in 10 at most |
| The new idea | used by turn 2 |
| Something worth seeing | in every second turn |
| The diary | names a goal on the map in 8 of 10 turns |

A runs in `ci` once it exists. B and C run once at the end of a milestone, never on a pull request.
