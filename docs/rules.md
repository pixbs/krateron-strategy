# The rules

Turn-based strategy on a planet of hexagons. Up to four sides claim land, build, and take each other's bases.
These are the rules of an older game with new words. `tests/golden` holds 53 recorded games, 1,756 commands with the state after each one. An engine that replays them all plays by the same rules.
A rule changes only when an issue says so. Then new logs are written from this engine, and the pull request says why.

## Words

One word for one thing, in the code, the interface and the issues.

| Word | In the logs | What it is |
|---|---|---|
| side | `R Y G B` | red, yellow, green, blue. The player is red |
| base | `C` capital | the seat of a realm. One per realm |
| panels | `F` field | give energy |
| drill | `T` town | turns energy into ore |
| tower, high tower | none | a guard that never moves |
| spires | `O` forest | wild rock. Belongs to nobody's plan, spreads by itself |
| unit, rank 1, 2, 3 | `p w k` | what moves and claims |
| energy | wheat | feeds units and drills |
| ore | gold | pays for everything |
| realm | territory | own tiles that touch. Shares one base and one store |
| goes dark | starves | a unit without energy loses its light and is gone |
| skill | none | what a side has learnt. It holds for the whole match, in all its realms |
| learn | none | pay ore for a skill |
| chain | none | two or three skills, each learnt after the one before |
| tier | none | how dear a skill is: 1, 2, 3 |
| guarded | none | land a tower keeps closed (R-GRD-01) |
| fog | none | what hides land from a side. Only a few planets have it |
| in sight, seen before | none | what a side sees now, and what it knows of a tile from before (R-FOG-01, R-FOG-02) |
| score, coins | none | how well a match was won, and what it is worth |
| hard, second visit | none | a planet once more, sharper. The player reads "Second visit" |
| midway | none | what a level lets happen between its start and its end |
| achievement | none | a deed that Game Center and Play Games know by its name |

Nobody's land is bare snow or spires. A map never holds panels, drills or towers without an owner.

## Turn

| Id | Rule |
|---|---|
| R-TURN-01 | Order: red, yellow, green, blue. A side without a base gets no turn. Its units stay and can be taken. |
| R-TURN-02 | End of turn, for the side that ends it: each realm in the order of its lowest tile id takes income, then upkeep, then runs its drills. If the turn completes the round, spires grow. Then the win is checked, and with a complete round whether nobody can go on (R-VIC-07). Then the next side starts. A round is complete when the last side that still has a base ends its turn; the counter grows after the check. A realm without a base has no store and skips the economy. |
| R-TURN-03 | Every command of the current turn can be undone until the end of the turn. Undo replays from the start of the turn, random state included. |
| R-TURN-04 | The camera follows a rival's moves, 8 seconds a side at most. A touch stops it. It never moves by itself during the player's own commands. |
| R-TURN-05 | In free play up to four people can play on one device, each of them one side. In the own turn each is what these rules call red or the player. The order of the turns and the names of the sides stay. |

## Economy

Per realm, at the end of its side's turn.

| Id | Rule |
|---|---|
| R-ECO-01 | Own empty tile: +1 energy. |
| R-ECO-02 | Base: +1 energy, +1 ore. |
| R-ECO-03 | Panels: +2 energy. |
| R-ECO-04 | Drill: −3 energy, +2 ore. Drills run whole, lowest tile id first, while the energy lasts. A drill without energy gives nothing and stays. With 7 energy, 2 of 3 drills run: 4 ore, 6 energy used. |
| R-ECO-05 | Units take their energy before drills. |
| R-ECO-06 | Spires give nothing. Towers too. |
| R-ECO-07 | A side starts with 5 ore and 5 energy, unless the level says otherwise. |

## Build

Inside a realm that has a base, paid from its store. Prices count what stands in this realm, not what the side owns.

| Id | Rule |
|---|---|
| R-BLD-01 | Drill on an own empty tile: 2 ore, +1 for each drill there is. |
| R-BLD-02 | Panels on an own empty tile: 1 ore, +1 for each tile of panels there is. |
| R-BLD-03 | A unit that enters panels, a drill or a tower of another side, or of nobody, leaves the tile empty. Its own stay. |
| R-BLD-04 | Tower on an own empty tile without a unit: free where the realm has none, else 2 ore, +1 for each tower there is, high ones too. |
| R-BLD-05 | High tower on an own tower: 3 ore, +1 for each high tower there is. |
| R-BLD-06 | A high tower takes 3 energy a turn, together with the units (R-UNIT-02). It never goes dark, but without energy it stops nothing (R-GRD-06). If no unit is left and the energy still does not do, the store stays at 0. |

Panels and drills can be built under an own unit. Towers exist only where a level lists them, in `allow` or in `skills`. The prices of towers are measured: `docs/more.md`, "Towers".

## Guard

| Id | Rule |
|---|---|
| R-GRD-01 | A guarded tile lets in only a rival's unit that its guard does not stop. The strongest guard counts. |
| R-GRD-02 | A tower stops rank 1 and 2: on its own tile and on each tile of its side beside it. Rank 3 walks past. |
| R-GRD-03 | A high tower stops all three ranks on the same tiles. Nobody walks past. |
| R-GRD-05 | Nobody's tower guards nothing. A tower takes no land, cannot be moved and is not counted as a unit. |
| R-GRD-06 | A high tower guards only while the store of its realm holds energy. At 0 it stops nothing, not even as a plain tower, until there is energy again. |

## Spires

| Id | Rule |
|---|---|
| R-FOR-01 | Nothing can be built on spires. |
| R-FOR-02 | A unit that ends its move on spires or is bought onto them clears them, inside its realm too. One that walks past does not. |
| R-FOR-03 | Once a round, each tile of spires has a chance (level setting, 10 % by default) to seed one empty neighbour, never one with a tower, owned or not, without a unit on it. The list is fixed before growth starts, lowest id first. Each tile draws once, even with no free neighbour; if it wins and has one, it draws again to pick. |

## Units

| Id | Rule |
|---|---|
| R-UNIT-01 | A new unit of rank 1: 1 ore, +1 for each unit standing in the realm that pays. On any own land tile that has room for it (R-UNIT-11), drill included, it can act at once. On any other land beside the realm, nobody's or a rival's, it counts as bought and moved: all that a move onto the tile does happens (R-UNIT-10), and it has used its move. Spires in either place are cleared. What rank 1 may not enter (R-UNIT-05, R-GRD-01) it cannot be bought onto. |
| R-UNIT-02 | Upkeep: rank 1 takes 1 energy, rank 2 takes 2, rank 3 takes 2 and 1 ore. |
| R-UNIT-03 | If the store cannot pay, units go dark one by one until it can pay both: rank 3 first, then 2, then 1; older first; then the lower tile id. With ore in debt all go dark. A unit outside its own land takes nothing and never goes dark. |
| R-UNIT-04 | One move a turn: up to 4 steps through own land, then 1 step onto any other land tile. Units, bases and towers of its own never block the way, only the target tile (R-UNIT-11). |
| R-UNIT-05 | Outside its own land rank 1 may enter empty land, spires and panels. |
| R-UNIT-06 | Rank 2 also enters drills and bases, takes units of rank 1, and enters a tower that guards nothing: nobody's, or a high one without energy. |
| R-UNIT-07 | Rank 3 also enters towers, and takes every unit. A high tower with energy lets nobody in. |
| R-UNIT-08 | Rank 1 to 2: 1 ore, +1 for each unit of rank 2 or 3 in the realm. Needs the move and uses it up. |
| R-UNIT-09 | Rank 2 to 3: 2 ore, +2 for each unit of rank 3 in the realm. Needs the move and uses it up. |
| R-UNIT-10 | The tile a unit ends on becomes its side's. |
| R-UNIT-11 | No unit stands on a base or a tower of its own side: it cannot end its move there and cannot be bought there. |

Order inside one move: rival unit gone, unit moved, tile claimed, cover cleared, share of the ore paid, base gone, the loser's parts settled, then the mover's realm, then the ore of Harvest or Salvage, then the land it left (R-SKL-07). The random draws follow this order. A new unit is paid for first, then the same steps follow from the claim on.

## Skills

Only in a level that lists them. Seven chains: `rank2 rank3`, `panels crossing again`, `drill harvest deep`, `tower high gate`, `walk ram landing`, `bright ember gardener`, `salvage barter callup`.

| Id | Rule |
|---|---|
| R-SKL-01 | A level may list skills, for all sides or for one. A skill is listed only with the one before it in its chain. |
| R-SKL-02 | Rank 2, rank 3, panels, drill, tower and high tower, where listed, can be bought by a side once it has learnt them. What is not listed is as `allow` says. What stands on the map works without the skill. |
| R-SKL-03 | Learn: a command of the own turn, paid by one own realm that has a base. It needs the skill before it in its chain. It draws nothing. Undo takes it back. |
| R-SKL-04 | Price: 4 ore for each tier, +1 for each skill the side has. Tier: the place in the chain. Rank 3 is tier 3. |
| R-SKL-05 | A level may give skills at the start. A side keeps its skills when it loses its base. |
| R-SKL-07 | Crossing. The last step of a move (R-UNIT-04) may go over one tile of water onto a land tile beside that water, own or not. What the unit may enter there does not change. A new unit goes onto land of nobody or a rival over one tile of water too (R-UNIT-01). A unit alone over there was not cut off: it lives without a base, and one is founded as soon as a tile of its land has room (R-CAP-02). |
| R-SKL-08 | Again. A unit that has used its move gets it back: 3 energy from its realm, +3 for each Again of this realm in this turn. Realms that join add up what they gave. |
| R-SKL-09 | Harvest. A unit that clears spires (R-FOR-02) brings 2 ore to the realm the tile then belongs to. It counts as ore earned (R-STAT-01). A realm without a base gets nothing. |
| R-SKL-10 | Deep drill. A drill that runs gives 3 ore instead of 2. |
| R-SKL-11 | Gate. A unit that stands beside a tower of its realm, a high one too, may end its move on any tile of this realm beside one of its towers, however far. It walks there only if the tile has room for it (R-UNIT-11). |
| R-SKL-12 | Long walk. 6 steps through own land, not 4 (R-UNIT-04). |
| R-SKL-13 | Ram. A tower stops only rank 1 (R-GRD-02): rank 2 enters it and walks past it, as rank 3 does. A high tower with energy lets nobody in, as before. |
| R-SKL-14 | Landing. A new unit bought onto land that is not its own (R-UNIT-01) has not used its move. |
| R-SKL-15 | Bright panels. Panels give 3 energy, not 2 (R-ECO-03). |
| R-SKL-16 | Ember. A unit that would go dark (R-UNIT-03) stays and takes nothing. Can the store not pay for it at the end of the next own turn either, it goes dark. Once it was paid for it can glow again. |
| R-SKL-17 | Gardener. No spires seed a tile of this side (R-FOR-03). Those that stand there stay. |
| R-SKL-18 | Salvage. A unit that enters panels, a drill or a tower of another side, a high one too, brings 2 ore to the realm the tile then belongs to. Otherwise as R-SKL-09. |
| R-SKL-19 | Barter. A command of the own turn, for a base: 4 energy of its store become 1 ore, as often as there is energy. It counts as ore earned (R-STAT-01). Undo takes it back. |
| R-SKL-20 | Call-up. A new unit costs 4 ore at most (R-UNIT-01). |

## Bases and realms

| Id | Rule |
|---|---|
| R-CAP-01 | A base that is entered is gone. The attacker's realm gets a quarter of its ore, rounded down, nothing from a debt. The rest stays with the loser's realm at its new base. |
| R-CAP-02 | A realm without a base founds one on a tile without a unit: on the empty one whose farthest own tile is nearest, then the same on drills, then on panels, then on towers, high ones alike. A tie is drawn. No such tile, spires are none: the realm falls to nobody, its store is lost, every unit in it is gone, and what they stood on too. So a lone unit that is cut off is always lost, and who leaves one tile free keeps the land. |
| R-CAP-03 | A realm cut in parts shares ore and energy by tiles, cut toward zero, debts too. The part with the base keeps the remainder. Parts settle largest first, then lowest tile id. A part that falls to nobody takes no share. |
| R-CAP-04 | Realms of one side that join keep one base: the one nearest to the claimed tile, then the older, then the one of the larger realm before joining, then the lower tile id. |
| R-CAP-05 | Joined realms pool their stores. |

## Fog

Only in a level that has it. Each side has its own.

| Id | Rule |
|---|---|
| R-FOG-01 | A side has in sight all that lies 2 tiles or nearer to its land, its units and its towers, water counted. That is brought up to date only when its own turn ends, and before the first turn; land that becomes its own is in sight at once. So nobody walks out, looks and takes the move back. |
| R-FOG-02 | A tile was never seen, or seen before, or is in sight. In sight: the side sees all that happens there, in the turns of others too. Seen before: it knows the ground, whose it was and what was built there when it was last in sight, and no units. |
| R-FOG-03 | No unit goes to a tile that its side does not have in sight, and none is bought there. |
| R-FOG-04 | A rival's tower that guards a tile in sight is known, also where it stands out of sight. So a side always knows why it cannot enter. |
| R-FOG-05 | Rivals plan by what they know, as the player does. Land that was never seen counts as free. What another side has learnt is known once one has seen land or a unit of it, what it has in store only from a base in sight. A high tower in sight shows whether it has energy, one out of sight is taken to have it. |
| R-FOG-06 | Who wins is checked with all land, seen or not. The bar shows what the player knows of each side, and how much land was never seen. |
| R-FOG-07 | The match over, the fog is gone. |

## Midway

| Id | Rule |
|---|---|
| R-MID-01 | A level may let something happen between its start and its end: `docs/play.md`, "A level as text". Each once in a match. It is looked at after every command, the end of a turn too, in the order of the level's file, and once more after each thing that happened. Not once somebody has won. It is part of the match: undo takes it back, replaying brings it again. Nobody is told before, no rival either, but for R-MID-09 and R-MID-10. |
| R-MID-02 | When: a round begins, after all of R-TURN-02 and before its first turn. Red has so many percent of the land. The base that stands on a tile from the start is taken (R-CAP-01), by whomever; one that gives way to another (R-CAP-04) has not fallen. A tile is red's. |
| R-MID-03 | What happens at one moment comes in this order: what is cleared, units, land, spires, towers, then ore and energy. |
| R-MID-04 | Cleared: panels, drills, towers and spires are gone, units and bases stay. Spires and towers come only onto an empty tile without a unit, a tower only onto land of a side. |
| R-MID-05 | A unit comes as if it was bought there, without a price: its tile is its side's, with all that follows (R-UNIT-10). Not where a unit or anything built stands, nor where a tower keeps its rank out. Spires are no hindrance. It has its move. |
| R-MID-06 | Land changes its side with what stands on it, tile by tile in the order of the level, as if it was claimed: realms are cut, join, or found a base (R-CAP-02 to R-CAP-05), a base falls. A tile with a unit stays. |
| R-MID-07 | Ore and energy go to the base of the side's largest realm, of two alike that with the lowest tile. They are not earned (R-STAT-01). |
| R-MID-08 | A rival may have no land at the start, if he gets some midway. Until then he has no turn and counts as one who has a base: nobody wins because he is not there (R-VIC-01). |
| R-MID-09 | A wave, units that come with a round, is known a round before: where a unit would stand if the next round began now. What stands on the tile first keeps it out (R-MID-05). |
| R-MID-10 | Units that come with so much land or a round, whichever is first, sleep there until then: they are known from the start, in fog where the tile is in sight. What stands on the tile first keeps them out too. |

## Winning

| Id | Rule |
|---|---|
| R-VIC-01 | Only one side has a base at the end of a turn: it wins. Checked only in levels that started with two sides or more. |
| R-VIC-02 | A side that holds the share of land the level asks for (60 % by default) at the end of its own turn, for so many of its turns in a row (3 by default), wins. |
| R-VIC-03 | A level may ask for something else: so much more energy or ore a turn with no unit going dark. Checked at the end of the player's turn. A rival wins there as in R-VIC-02, with 60 % for 3 turns. |
| R-VIC-04 | A planet of the campaign can be lost: a rival wins, nobody can go on (R-VIC-07, R-VIC-08), or the last own base falls and none can be founded (R-CAP-02). |
| R-VIC-05 | For the player R-VIC-01 to R-VIC-03 are an offer. While the end of the turn would meet the goal, he may win: that ends the turn and the match. Or he ends the turn without it and plays on, also when no rival is left. A goal that is lost again takes the offer with it. A rival wins at once, and so do bots that play red. |
| R-VIC-06 | All land is the player's: he has won at once, in the middle of his turn. Only in levels that started with two sides or more. |
| R-VIC-07 | Nobody can go on: no side with a base can ever take a tile that is not its own, an empty one, spires or a rival's. Looked at when a round is complete, after the other wins. Is it so for the second time in a row, the match ends and red has lost, however many tiles each side holds: a level can be won, and who gets stuck has not won it. The winner is the rival with the most tiles, of several with as many the first in turn order. Reckoned with all the ore there is, each rank and skill the side has or can learn, at every tile beside its land. A unit that will go dark and a high tower that will be without energy, be it for one turn, do not stand in the way, and spires count as grown wherever they can. All other units count as staying. Not while a round is to come in which the planet changes by itself (R-MID-01). Not where ore, energy or time wins (R-VIC-03, R-VIC-09), and not while another side than this winner holds the share of land that wins (R-VIC-02). Where several people play nobody has lost by being stuck: it is over once none of them can take a tile, and the side with the most tiles wins, whoever plays it. |
| R-VIC-08 | Red can take nothing, now or ever, as R-VIC-07 reckons it, but a rival still could: after ten rounds in a row in which no tile has changed its side red has lost as in R-VIC-07, and it is known a round before. A tile that changes its side, or a round after which red could take one, starts the count anew. Where several people play, red stands for all of them. |
| R-VIC-09 | A level may ask the player to hold out: a base of his still stands when so many rounds are complete. From the turn after them on he may win, as R-VIC-05 says. A rival wins there as in R-VIC-02, with 60 % for 3 turns, or when the last own base falls (R-VIC-04). Its `par` is a turn more than its rounds, so who holds out has the full score, less what he has lost. |
| R-STAT-01 | Counted for the end: rounds, units taken and lost by side, all ore ever earned. A unit that falls with its land (R-CAP-02) is lost, and nobody has taken it. |
| R-STAT-02 | A match is its level and its list of commands. Replaying them gives the same end. |
| R-STAT-03 | Score of a match that was won: 100, less a part of 50 for the turns over the level's `par`: as large a part as they are of `par`, cut toward zero. So twice as many turns take 50. −3 for each own unit lost, those gone dark and those cut off (R-CAP-02) too, −10 for each own base lost. 10 at least. Turns after the one that ended with the goal met for the first time do not count, units and bases lost count to the end. The turn in which R-VIC-06 wins counts. |
| R-STAT-04 | Coins: a planet gives its `coins` when it is won for the first time, and 1 more when it is won hard for the first time. A favour that was done gives 1. They are counted from the wins and the favours, never stored. |
| R-STAT-05 | Coins buy a look: the units, the buildings or the planet of another race, or a set of colours for the own planet, each once its solar system is won. What can be spent is counted too: the coins less what was paid. A price that changes later changes nothing that was bought. The last look costs nothing, it comes with the win of Krateron. No look changes a rule, a price in a match or what a rival does. |
| R-STAT-06 | Score of a try on the weekly planet that was won: as R-STAT-03, but turns under `par` add as large a part of 50 as they are of `par`, cut toward zero. So it can be over 100. A lost try has 0. |
| R-STAT-07 | The save counts two more things for each planet of the campaign: that it was won in `par` turns at most, and that it was won with no own unit lost. Each can come from another win, a hard one too, and none is lost again. No screen shows them. |

## What a level can set

Size of the planet, tiles, the store of each side (`stock`), which actions exist (`allow`, for all sides), the chance of spires, the goal, how each rival plays, what happens midway (R-MID-01). Nothing else bends the rules.

- `skills rank2 rank3 panels`: what can be learnt here (R-SKL-01). No such line: no skills.
- `skills blue rank2 rank3`: the same for one side, in place of the line for all. `skills blue` alone: it can learn nothing. In the campaign red can learn what it has found: the game writes that line when a match begins.
- `learnt blue rank2 rank3`: what a side has at the start (R-SKL-05). It stands after `skills`.
- `fog`: it lies in fog (R-FOG-01).
- `tower 12 14`, `high 15`: towers on the map, as `panels` and `drill`.
- `gives`, `coins`, `par`, `say`, `was`, `hard`: `docs/play.md`, "A level as text". They change nothing in the rules but which level is played.

## Where an engine goes wrong

- Order: one draw too many, and every later wood differs. The two draw habits: spires always draw again, a new base only on a tie.
- Neighbours in the order of the engine's board, not by id: `tests/golden/boards.json`.
- Shares are cut toward zero, debts too: `/` on integers does that, rounding down does not.
- The rest, and the random generator with values to check: `tests/golden/README.md`.
