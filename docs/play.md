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
| Too dear | Nothing hops over the base | The card is off, and shows how much ore is missing. A tap shakes it. No message |
| A purchase would starve a unit | That unit shows a cracked light | The energy of next turn is below zero on the card. Still allowed |
| Nothing left to do | The planet is calm | End turn fills with light. It is the only thing that moves |
| The goal is met | The own land lights up from the base outwards | The same button says Win |
| A rival's unit tapped | The tiles it can reach, in its colour. Own units it can take show a target | Its rank |
| The rival's turn | The camera goes to each move. A line from start to end. Changed tiles flash once | The rival's colour owns the edge of the screen. Buttons are away. A tap makes it faster. 8 seconds at most |
| Something was lost | It breaks apart. A mark stays until the player acts | At most three chips: unit, land, base moved. A tap goes there |
| The base moved | It flies in an arc from the old tile to the new one | |
| Energy runs out next turn | The very units that will go dark show a cracked light | Energy shows the stock now and next turn. End turn shows the same sign. No question asked |

- Next turn's ore and energy, who goes dark and whether this turn wins come from one place: end the turn on a copy of the state. No second set of formulas.
- Always there: the goal, undo, end turn. On a phone under the thumb.
- No confirm window anywhere. Undo and the light of the button replace it.
- A line of help comes only after 8 seconds without a tap or two wrong taps.

## View

- A match opens with the player's base low and the rival's high, both within 50° of the middle.
- Tiles on a phone 390 px wide, planet 350 px: n = 2 about 93 px, 3: 71, 4: 51, 5: 39, 6: 32. A tap needs 44. So n = 5 opens at zoom 1.15 and n = 6 at 1.4.
- A tall base hides one or two tiles behind it. The planet turns by itself to what matters: the chosen unit with all its rings, the rival's move, the loss.

## Campaign

- One new idea a level. What was not taught does not exist yet: no button, no number, no thing on the map. Ore appears in level 2, energy in level 5.
- One line of text, 8 words at most. The word tutorial is never used.
- Losing: again, at once, in under a second. From level 10 on also easier: 5 more ore.
- Levels are in `crates/rules/levels/campaign.txt`, every tile listed. Shape and size are tested, beauty is not.

| # | New idea | n, land | Won by | Proof that it was understood | Turns, best and usual (bot) |
|---|---|---|---|---|---|
| 1 | Move and claim, end turn | 2, 6 | All land | Only moves can do it | 4, 4 |
| 2 | A new unit costs ore | 2, 12 | All land | No unit at the start | 4, 4 |
| 3 | A rival and his base | 3, 14 | No blue tile left | His base was taken | 2, 5 |
| 4 | Rank 2 beats rank 1 | 3, 16 | No blue tile left | Cannot be won without it | 6, 6 |
| 5 | Units eat energy, panels give it | 2, 6 | +2 energy a turn, nobody dark | Out of reach without panels | 2, 2 |
| 6 | A drill turns energy into ore | 3, 12 | +5 ore a turn | Needs two running drills | 3, 4 |
| 7 | Spires spread | 3, 16 | All land | Every spire was entered | 5, 5 |
| 8 | Rank 3 beats rank 2 | 3, 18 | No blue tile left | His guard fell to rank 3 | 7, 7 |
| 9 | Cut a realm in two | 4, 24 | No blue tile left | A cut came before the win | 5, 8 |
| 10 | The rival moves | 4, 24 | No blue tile left | The win | 8, 9 |
| 11 | Hold the land | 4, 30 | 60 % for 3 turns | Three full pips in a row | 3, 7 |

Then six matches with everything open, 60 % for 3 turns:

| # | n, land | Rivals: hostility, how they play | A good bot wins (bot) |
|---|---|---|---|
| 12 | 4, 68 | 30, random | always, 12 turns |
| 13 | 5, 105 | two: 40, random | always, 15 |
| 14 | 5, 108 | two: 40, greedy | always, 19 |
| 15 | 4, 68 | 20, greedy | 90 %, 16 |
| 16 | 5, 105 | two: 40, greedy | 70 %, 22 |
| 17 | 6, 151 | two: 50, greedy | 73 %, 39 |

- The bot numbers of 12 to 17 are from maps that still had panels and drills of nobody. Those are gone now, so measure again.
- From random to greedy is a cliff: a simple player falls from 100 % to 0 to 20 % on the same map. `Logic::Short`, greedy with three commands a turn, is the step between: the simple player wins level 12 in 100 % against random, 75 % against short, 0 % against greedy (12 games each, a direction only).
- **13 to 16 cannot be won by holding land as they are.** Islands that no unit reaches count as land: only 50, 53, 59 and 50 % can be reached. The maps lose those islands before anybody tunes them.
- 13 and 16 share a map on purpose: the same place, a sharper rival.

## Three checks without a person

They cost little and find what is confusing, dead, too long or unfair. No bot proves fun.

**A. Follow the lights.** A bot does only what is ready, in random order, and ends the turn when nothing is. `cargo x play`, no pictures, seconds.

| Measure | Pass |
|---|---|
| Levels 1 to 11 | wins 95 % or more, usual turns at most twice the table |
| The same bot that stops early one time in five | wins 70 % or more |
| The new idea switched off, levels 2, 4, 5, 6 | never wins. Level 8: three times longer |
| Good bot, 12 to 17 | wins 60 to 100 %, 45 turns at most |
| Turns with nothing ready at the start | 1 in 10 at most |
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
