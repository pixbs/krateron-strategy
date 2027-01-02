# More to play

The plan of version 1.1: skills, four new things they open, and how their prices were measured. It is built. **Where `docs/rules.md`, `docs/play.md` or `docs/interface.md` say something else, they win**: since then a skill has a name, a line and a picture, a planet gives it for good, and there are seven chains.
Taken from games where a side learns what it may do: one tree for all sides, paid with the same ore as everything else, a price that grows. Nothing else was taken.

## Where it exists

| Match | Skills |
|---|---|
| The 53 recorded games | none. No line `skills`: no rule, key or sign of this page. `tests/golden` is not touched |
| The campaign | those red has found |
| Free play | all twenty, always |
| The weekly planet | the first ten, always |

## Words

| Word | What it is |
|---|---|
| skill | what a side has learnt. It holds for the whole match, in all its realms |
| learn | pay ore for a skill |
| chain | two or three skills, each learnt after the one before |
| tier | how dear a skill is: 1, 2, 3 |
| crossing, again, harvest, deep drill | the four new things |

## The tree

| Chain | Tier 1 | Tier 2 | Tier 3 |
|---|---|---|---|
| Rank | Rank 2 | none | Rank 3 |
| Energy | Panels | **Crossing** | **Again** |
| Ore | Drill | **Harvest** | **Deep drill** |
| Towers | Tower | High tower | Gate |
| Ways | Long walk | Ram | Landing |
| Care | Bright panels | Ember | Gardener |
| Trade | Salvage | Barter | Call-up |

Rank 2, Rank 3, Panels and Drill open what 1.0 has. Those in bold were new in 1.1, Gate and the last three rows in 2.0.0: "The new ten". A fifth, with which units closed the land beside them, was too strong and went out again (#322): now only towers do. Rank 3 follows Rank 2 and keeps the price of tier 3. Without a skill a side buys units of rank 1, moves and claims: level 2.

| Id | Rule |
|---|---|
| R-SKL-01 | A level may list skills: `skills rank2 rank3 panels crossing again drill harvest deep`. A skill is listed only with the one before it in its chain. |
| R-SKL-02 | What a listed skill opens exists for a side once it has learnt it. What is not listed is as `allow` says. What stands on the map works without the skill. |
| R-SKL-03 | Learn: a command of the own turn, paid by one own realm that has a base. It needs the skill before it in its chain. It draws nothing. Undo takes it back. |
| R-SKL-04 | Price: 4 ore for each tier, +1 for each skill the side has. Rank 3 is tier 3. |
| R-SKL-05 | A level may give skills at the start: `learnt blue rank2 rank3`. A side keeps its skills when it loses its base. |
| R-SKL-07 | **Crossing.** The last step of a move (R-UNIT-04) may go over one tile of water onto a land tile beside that water, own or not. What the unit may enter there does not change. |
| R-SKL-08 | **Again.** A unit that has used its move gets it back: 3 energy from its realm, +3 for each Again of this realm in this turn. |
| R-SKL-09 | **Harvest.** A unit that clears spires (R-FOR-02) brings 2 ore to the realm the tile then belongs to. In the order of a move it comes after "cover cleared". |
| R-SKL-10 | **Deep drill.** A drill that runs gives 3 ore instead of 2. |

## The numbers

Measured with `cargo x play skills`: 100 free planets of size 4 and 5, 40 of size 6, three greedy sides (2026-12-28).

| Measure | Limit | n = 4 | n = 5 | n = 6 |
|---|---|---|---|---|
| Skills the winner learns, usual | 3 to 7 on n = 5 | 5 | 6 | 8 |
| First skill, the most frequent | 60 % of sides at most | Rank 2, 56 % | Rank 2, 55 % | Drill, 60 % |
| The rarest skill, Again | in 10 % of matches or more | 12 % | 34 % | 52 % |
| Ore the winner earns, usual | none | 196 | 407 | 654 |
| Turns, usual | none | 26 | 29 | 30 |
| Matches won within 100 turns | none | 99 % | 98 % | 90 % |
| A side that learns against two that may not | 33 % is even | 81 % | 80 % | 77 % |

- **Rank 3 is learnt in every match**: with Rank 2 it costs 17 ore, before it was 27 with the skill between them.
- **The price was right, the rival's reckoning was not.** He counted ore above 10 at a fifth, so a rich side learnt all nine and lost to one that bought units. Now a skill's price counts in full.
- **The first skill** was Rank 2 in up to 89 %: one side that begins with it makes its neighbours answer. Now three rivals of eight at hostility 50 like rank, the others ore.
- **Cold eyes** on the screen of the skills: 5 of 5. What was not seen: the way back out.
- **Blind play**, levels 18 to 20 and planet 4110007: won in 2, 2, 4 and 12 turns, a skill learnt in turn 1 of each level and in turn 2 of the planet. Taps without an answer: 9 of 89 in the levels, 40 of 165 on the planet, where they were sent several at once while it turned. Limit: 1 in 10.
- **Two greedy rivals are the good bot's equals.** It wins its share against them, not 60 %: `docs/play.md`, check A.

### The new ten

Gate, Ways, Care and Trade of 2.0.0: what they do stands in `docs/rules.md`, R-SKL-11 to R-SKL-20. Measured with `cargo x play each`: 100 free planets of each size, three greedy sides, sharp 3 (2027-01-02). One side can learn the skill, the two others cannot. All can learn the first ten and what stands before it in its chain. The same planets once more where nobody can learn it: "without".

| Skill | Its number | Learnt in matches, n = 4, 5, 6 | The side wins with it, all three sizes | Without it | As a gift from the start, n = 4, 5 |
|---|---|---|---|---|---|
| Gate | any tower of the realm | 0, 0, 0 % | 34, 34, 27: **32 %** | 34, 34, 27: 32 % | 34, 34 % |
| Long walk | 6 steps | 37, 59, 82 % | 35, 42, 34: **37 %** | 34, 34, 27: 32 % | 35, 37 % |
| Ram | rank 2 | 1, 2, 8 % | 35, 32, 35: **34 %** | 34, 32, 34: 33 % | 38, 34 % |
| Landing | its move at once | 0, 0, 3 % | 37, 33, 34: **35 %** | 37, 33, 35: 35 % | 35, 45 % |
| Bright panels | 3 energy | 5, 2, 12 % | 36, 34, 27: **32 %** | 34, 34, 27: 32 % | 35, 35 % |
| Ember | 1 turn | 0, 0, 0 % | 35, 34, 27: **32 %** | 35, 34, 27: 32 % | 34, 34 % |
| Gardener | own land | 0, 0, 0 % | 35, 34, 27: **32 %** | 35, 34, 27: 32 % | 33, 37 % |
| Salvage | 2 ore | 4, 5, 35 % | 35, 35, 24: **31 %** | 34, 34, 27: 32 % | 39, 44 % |
| Barter | 4 energy for 1 ore | 36, 47, 63 % | 34, 42, 39: **38 %** | 37, 33, 25: 32 % | **93, 93** % |
| Call-up | 4 ore at most | 10, 33, 47 % | 27, 35, 32: **31 %** | 26, 37, 35: 33 % | 31, 41 % |

- **The limit is 30 to 55 %** over the three sizes. All ten hold it, so each keeps the number it was planned with.
- **The last column is a warning for who makes a level.** There the side has the skill in turn 1, for nothing, and nothing gets dearer by it; 34 % is a gift without any effect. It was measured with a change to the code that was not kept. With Barter the side wins nearly always: a young realm has energy it cannot use, and little ore. It is no better at 8 energy (85, 86 %), 12 (75, 76 %), 20 (61, 67 %) or 30 (50, 53 %). Learnt it costs 4 ore for Salvage and 8 more, +1 for each skill, and comes in turn 17 to 20: then it is fair. **No level gives Barter with `learnt`.**
- **Gate, Ember and Gardener are hardly ever learnt by a rival.** Gate needs two towers far apart. Ember and Gardener save what a greedy side never risks or does not miss. They do no harm to who learns them, and they are for people.
- **How much a rival counts decides more than the number.** Who counted Barter in full saved for it too early and won 8 % on n = 4, without it 36 %. Counted at a third it pays. With Call-up a rival bought units without end: 28 % and 32 % as a gift. Now he buys as many as before, only for less.
- **With all twenty in free play**, 60 planets of each size: Salvage and Barter are learnt in most matches, Long walk in 61 to 86 %. Crossing and Again go down to 8 % at most, from 5 to 16 % with the first ten alone.

### Towers

Measured with `cargo test --release -p rivals --test towers -- --ignored --nocapture`: 100 free planets of each size, three greedy sides (2026-12-27, when units still closed land too and a tower stopped only rank 1, a high one rank 1 and 2). What holds since #282 stands below.

| Measure | Limit | n = 4 | n = 5 | n = 6 |
|---|---|---|---|---|
| Towers the winner has built, usual (a tenth from each end) | 1 to 6 on n = 5 | 0 (0 to 0) | **0 (0 to 3)** | 0 (0 to 6) |
| Matches with a high tower | 10 % or more | 11 % | 33 % | 39 % |
| A side with towers against two without | 30 to 55 % | **26 %** | **24 %** | **21 %** |
| Turns, usual | a quarter more than before at most | 25, before 26 | 29, before 29 | 32, before 32 |
| Matches without a winner after 100 turns | 10 % at most on n = 4 and 5 | 6 % | 8 % | 22 % |
| First skill, the most frequent | 60 % of sides at most | Rank 2, 56 % | Rank 2, 52 % | Drill, 52 % |

**In bold: the limit does not hold.** Towers cost a rival more than they bring: their two skills are 13 ore and more, and most units have rank 2 from turn 8, whom only a high tower stopped then.

**Since #282** a tower stops rank 1 and 2, a high one all three while there is energy (R-GRD-02, R-GRD-03, R-GRD-06). Greedy sides alone, 100 free planets of each kind, one and two rivals, sharp 3 (2026-12-28). The limit: 10 % open after 100 turns at most, on n = 4 and on n = 5.

| A high tower takes | Open, n = 4 | Open, n = 5 | Matches with a high tower |
|---|---|---|---|
| 1 energy a turn | 6 % | **15.5 %** | 43 % |
| 2 | 4 % | **12 %** | 41 % |
| **3, as a drill** | 5 % | 9.5 % | 37 % |

- **To stop nothing without energy is not enough by itself**: at 1 energy a turn as many matches stayed open with that rule as without it, 14 of 100. Units go dark before a high tower does, so its realm seldom runs dry. Only the price in energy breaks the wall.
- **Towers are worth their price now**: the good bot learns them in 8 of 10 matches and wins as often with them as without. The last row of the next table. Of those 160 matches 11 stayed open with towers and 11 without.
- `cargo x play towers` prints the open matches too, and those of greedy sides alone.
- **The first tower of a realm is free** (R-BLD-04), so trying the skill costs its own price only. By itself it did not make towers pay. `cargo x play towers`: the good bot with their skills and without, 100 free planets of each kind, n = 4 and 5, one and two rivals, sharp 3:

| Price | Learnt in | Won only with towers | Won only without | All, with and without |
|---|---|---|---|---|
| as before | 49 of 400 | 2 | 13 | 44.0 %, 46.8 % |
| the skill Tower at 2 ore | 64 | 2 | 12 | 46.8 %, 49.2 % |
| **the first tower free** | 86 | 5 | 12 | 45.8 %, 47.5 % |
| the same, and only towers close land (2026-12-28, 40 planets of each kind) | 42 of 160 | 1 | 6 | 49 %, 52 % |
| **what holds: #282, a high tower takes 3 energy** (2026-12-28, 40 planets of each kind) | 129 of 160 | 13 | 14 | 45 %, 45 % |

- **The skill is not what is too dear.** With both skills for nothing the bot still won less with towers, in each of twelve ways to choose the place: by 1 to 21 points (60 to 200 pairs each). Only skills and towers all for nothing won more: 55 % against 43 % (120 pairs). A tower that guards two tiles far, at the prices of before: 45 to 51 % against 52 % (120 to 200 pairs), no better.
- **The prices in ore stay at 2 and 3.** Before #282, at 1 and 2 ore a side with towers won no more (31 % and 31 % on n = 4 and 5, against 33 % and 30 %), and the usual winner still built none (30 to 40 planets).
- **Open land in the worth of every position** made a side win 21 % in place of 33 % (n = 4, 30 planets): units stood guard and took no land. So only a tower counts it.
- **Who saved ore for the skill Tower** won 26 % on n = 4 and 18 % on n = 5 (40 and 20 planets). Now it waits.

The reckoning behind the prices, from `docs/rules.md` and the rival's own bar in `crates/rivals/src/value.rs`: a purchase may take 8 turns to pay back. Energy in ore: a drill makes 2 ore of 4 energy, 3 and the 1 of its tile. So 1 energy is 0.5 ore.

- **Tier 1 costs 4.** A side starts with 5 ore (R-ECO-07). So the first turn is a choice: one skill and one unit (4 + 1), or two units (1 + 2) and 2 ore kept.
- **+1 for each skill.** The game's own habit, as for drills and units. The same pipe costs 4, 5 or 6: the order is the choice. One chain of three alone: 4 + 9 + 14 = 27, Rank 2 and 3: 4 + 13 = 17. Three first tiers: 4 + 5 + 6 = 15. These eight: 24 + 24 + 16 + (0 + … + 7) = 92.
- **Tier 2 comes near turn 6, tier 3 near turn 11.** Drill on turn 1 (4), a drill on turn 2 (2): 3 ore a turn from then, 9 on turn 5. That is a tier 2, one turn later with a unit bought. A tier 3 costs 13 to 15: two turns of income at 7 ore a turn.
- **Rank 2 first is a rush, and it can be answered.** Rank 2 and one rank up: 4 + 1, the whole first store. Bases lie at most 100° apart: 6 tiles on n = 4 (21 tiles go around), 7 on n = 5 (26). Outside its land a unit gains 1 tile a turn: at a base 4 tiles away on turn 5. No unit stands on its own base (R-UNIT-11), so the answer is a step behind him: he comes along a thread of land, and whoever takes the tile at his back leaves him alone and lost (R-CAP-02). A unit of rank 1 does it, near enough to the base.
- **Harvest gives 2, not 1.** Level 12 has 10 spires on 68 land, and 10 spires seed 1 a round (R-FOR-03). A side reaches about half: 5 tiles. At 2 ore that is 10, more than the price of 9. At 1 ore it is 5: never paid back. One cleared a turn is a drill's ore without its energy.
- **No farm of spires.** A tile of spires kept on purpose seeds 0.1 a round: 0.2 ore. It costs the tile's 1 energy: 0.5 ore.
- **Deep drill, 14 or more.** +1 ore for each drill that runs. Two drills: back in 7 turns, inside the bar. One: 14 turns, not worth it. Four: 3.5.
- **Again costs energy, and more each time.** 3, 6, 9 energy are 1.5, 3, 4.5 ore. A fifth unit in a realm costs 5 ore and 1 energy a turn. So up to three second moves a turn are cheaper than one more unit, the fourth (12 energy, 6 ore) is not. The same 18 energy would run 4 drills: 8 ore. Speed or ore, not both.
- **Crossing has no price in ore.** Around a bay of one tile the way is 3 tiles or more: it saves a unit 2 turns each time. Its 9 ore are the price of its tier. The measure decides, see "The rival".

## On the screen, in the campaign

`docs/interface.md`, "Skills", and `docs/play.md`, "The map". The nine pipes and the six levels of 1.1 are gone.

## The rival

- Learn is a command, `legal` lists it. `Random` takes it like any other.
- `Short` and `Greedy` look one command ahead, and a state just after learning looks no better. So a skill is scored by what it opens, less its price:

| Skill | Scored as |
|---|---|
| Rank 2, Rank 3, Panels, Drill | all purchases it opens that are worth their price, for 10 ore. Ranks count only with a rival's land within n − 3 tiles |
| Crossing, Ram, Long walk, Gate | the best move it opens. For Long walk only onto new land |
| Again | each Again the energy pays for, together with the move it buys |
| Harvest, Salvage | 2 ore for each tile of spires, or of what a rival has built, that its units reach in two turns. Salvage: and what Barter is worth after it |
| Deep drill, Bright panels | one ore a turn for each drill that runs, one energy for each tile of panels. Bright panels: and what more panels bring |
| Landing | the best move of the next new unit |
| Ember | the units that go dark at the end of this turn or the next |
| Gardener | the own tiles that spires take in eight turns, by chance |
| Barter | the energy that is left next turn, and what comes in eight turns: a third of it, in ore |
| Call-up | what the next four units cost less |
| Tower, High tower | what the best three towers would close, less their price. Tower: the price of the skill High tower too, where only high ones help |

- A need comes first: a rival's unit of rank 2 or 3 that no own unit can take, 6 tiles or nearer to own land, asks for the next skill of the chain of rank. From 3 tiles the answer came too late: the base fell in 41 of 47 rushes, now in 1 of 20 at most.
- **A base that a rival can come beside** needs an answer (#607): own land that touches the tile he would come from, and a unit near it or the ore for one. Without this the base fell in 19 of 49 rushes, with it in none.
- **A unit that one step of a rival would cut off** with no room for a base counts for less, by two fifths of its worth: less than a step to new land brings, so that a front does not freeze. With a half of its worth such a rival won 78 % against one that does not see it, 120 matches on size 4, and stood still before who did nothing.
- A rival likes one chain for the whole match: rank as often as three quarters of its hostility say, else ore. The first skill counts twice in that chain. So matches begin in more than one way.
- It buys nothing worth less than a skill that the next turn can pay for. It never learns when the next upkeep would lack.
- **A tower** counts the own tiles beside it that a rival's unit could enter next turn, one he buys there too (R-UNIT-01), and not past it: a tile's points each, and more for a base, a drill, panels or a neck. None of these four among them: no tower. A high one the same against rank 3, and only while there is energy. Never where a unit would go dark for it.
- The skill Tower waits until nothing else is worth its price, and no ore is saved for it.
- **A guarded tile counts as closed.** A unit goes to the nearest land its rank gets into. Is there none, a higher rank is worth more.
- **Before a tower** a unit with nothing in reach walks to where its rank gets in. If no unit has a move worth it, those before the tower take what is worth as much as it risks: the last open tile, or one that cuts the land behind a tower.
- It sees a rank 2 or 3 that can come over one tile of water, if that side has Crossing.
- Measured when it is built: `Greedy` with skills beats `Greedy` that may not learn in 7 of 10 matches. Every skill is learnt in at least 1 match of 10. None is the first skill in more than 6 of 10: else its price is wrong.

## Left out

| What | Why |
|---|---|
| A price that grows with land or bases, a skill that makes skills cheaper | One habit for all prices: +1 for each there is |
| Forks | A chain is read from below to above |
| A new kind of unit | A phone has room for few keys |
| Units or bases that guard land | Only towers do (#322) |
| Islands only Crossing reaches | The goal counts land. All land stays in reach on foot (#37) |
| Sides with trees or first skills of their own | A side is a colour |
| Treaties, fights at a distance, strength in points | Another game |
| The rival that looks ahead (#38), the second campaign (#42) | They stay in "Later". #38 then plans a whole chain |

## Assumed

- The chains, and these four new things. The owner asked for a tree and more to do, not for these.
- The tree has its own screen, reached by the key Skills.
- Free play starts with units of rank 1 only, as the tree asks.
- All work of this milestone starts after 1.0 (#36): it changes files the first four milestones still write.
