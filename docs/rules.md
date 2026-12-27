# The rules

Turn-based strategy on a planet of hexagons. Up to four sides claim land, build, and take each other's bases.
These are the rules of an older game with new words. `tests/golden` holds 53 recorded games of it, 2,650 commands with the state after each one. An engine that replays them all plays by the same rules.
A rule changes only when an issue says so. Then new logs are written from this engine, and the pull request says why.

## Words

One word for one thing, in the code, the interface and the issues.

| Word | In the logs | What it is |
|---|---|---|
| side | `R Y G B` | red, yellow, green, blue. The player is red |
| base | `C` capital | the seat of a realm. One per realm |
| panels | `F` field | give energy |
| drill | `T` town | turns energy into ore |
| spires | `O` forest | wild rock. Belongs to nobody's plan, spreads by itself |
| unit, rank 1, 2, 3 | `p w k` | what moves and claims |
| energy | wheat | feeds units and drills |
| ore | gold | pays for everything |
| realm | territory | own tiles that touch. Shares one base and one store |
| goes dark | starves | a unit without energy loses its light and is gone |
| skill | none | what a side has learnt. It holds for the whole match, in all its realms |
| learn | none | pay ore for a skill |
| chain, tier | none | three skills in a row: tier 1, 2, 3 |

Nobody's land is bare snow or spires. A map never holds panels or drills without an owner.

## Turn

| Id | Rule |
|---|---|
| R-TURN-01 | Order: red, yellow, green, blue. A side without a base gets no turn. Its units stay and can be taken. |
| R-TURN-02 | End of turn, for the side that ends it: each realm in the order of its lowest tile id takes income, then upkeep, then runs its drills. If the turn completes the round, spires grow. Then the win is checked. Then the next side starts. A round is complete when the last side that still has a base ends its turn; the counter grows after the check. A realm without a base has no store and skips the economy. |
| R-TURN-03 | Every command of the current turn can be undone until the end of the turn. Undo replays from the start of the turn, random state included. |
| R-TURN-04 | The camera follows a rival's moves, 8 seconds a side at most. A touch stops it. It never moves by itself during the player's own commands. |

## Economy

Per realm, at the end of its side's turn.

| Id | Rule |
|---|---|
| R-ECO-01 | Own empty tile: +1 energy. |
| R-ECO-02 | Base: +1 energy, +1 ore. |
| R-ECO-03 | Panels: +2 energy. |
| R-ECO-04 | Drill: −3 energy, +2 ore. Drills run whole, lowest tile id first, while the energy lasts. A drill without energy gives nothing and stays. With 7 energy, 2 of 3 drills run: 4 ore, 6 energy used. |
| R-ECO-05 | Units take their energy before drills. |
| R-ECO-06 | Spires give nothing. |
| R-ECO-07 | A side starts with 5 ore and 5 energy, unless the level says otherwise. |

## Build

Inside a realm that has a base, paid from its store. Prices count what stands in this realm, not what the side owns.

| Id | Rule |
|---|---|
| R-BLD-01 | Drill on an own empty tile: 2 ore, +1 for each drill there is. |
| R-BLD-02 | Panels on an own empty tile: 1 ore, +1 for each tile of panels there is. |
| R-BLD-03 | A unit that enters panels or a drill of another side, or of nobody, leaves the tile empty. Its own stay. |

Both can be built under an own unit.

## Spires

| Id | Rule |
|---|---|
| R-FOR-01 | Nothing can be built on spires. |
| R-FOR-02 | A unit that ends its move on spires clears them, inside its realm too. One that walks past does not. |
| R-FOR-03 | Once a round, each tile of spires has a chance (level setting, 10 % by default) to seed one empty neighbour, owned or not, without a unit on it. The list is fixed before growth starts, lowest id first. Each tile draws once, even with no free neighbour; if it wins and has one, it draws again to pick. |

## Units

| Id | Rule |
|---|---|
| R-UNIT-01 | A new unit of rank 1 on any own land tile without a unit, spires, drill and base included (the spires stay): 1 ore, +1 for each unit standing in the realm. It can act at once. |
| R-UNIT-02 | Upkeep: rank 1 takes 1 energy, rank 2 takes 2, rank 3 takes 2 and 1 ore. |
| R-UNIT-03 | If the store cannot pay, units go dark one by one until it can pay both: rank 3 first, then 2, then 1; older first; then the lower tile id. With ore in debt all go dark. A unit outside its own land takes nothing and never goes dark. |
| R-UNIT-04 | One move a turn: up to 4 steps through own land, then 1 step onto any other land tile. Units never block the way, only the target tile. |
| R-UNIT-05 | Outside its own land rank 1 may enter empty land, spires and panels. |
| R-UNIT-06 | Rank 2 also enters drills and bases, and takes units of rank 1. |
| R-UNIT-07 | Rank 3 takes every unit. |
| R-UNIT-08 | Rank 1 to 2: 1 ore, +1 for each unit of rank 2 or 3 in the realm. Needs the move and uses it up. |
| R-UNIT-09 | Rank 2 to 3: 2 ore, +2 for each unit of rank 3 in the realm. Needs the move and uses it up. |
| R-UNIT-10 | The tile a unit ends on becomes its side's. |

Order inside one move: rival unit gone, unit moved, tile claimed, cover cleared, share of the ore paid, base gone, the loser's parts settled, then the mover's realm, then the ore of Harvest. The random draws follow this order.

## Skills

Only in a level that lists them. Three chains, tier 1 to 3: `rank2 guard rank3`, `panels crossing again`, `drill harvest deep`.

| Id | Rule |
|---|---|
| R-SKL-01 | A level may list skills. A skill is listed only with the one before it in its chain. |
| R-SKL-02 | Rank 2, rank 3, panels and drill, where listed, can be bought by a side once it has learnt them. What is not listed is as `allow` says. What stands on the map works without the skill. |
| R-SKL-03 | Learn: a command of the own turn, paid by one own realm that has a base. Tier 2 and 3 need the skill before them. It draws nothing. Undo takes it back. |
| R-SKL-04 | Price: 4 ore for each tier, +1 for each skill the side has. |
| R-SKL-05 | A level may give skills at the start. A side keeps its skills when it loses its base. |
| R-SKL-06 | Guard. An own tile beside an own unit lets in only a rival's unit that could take that unit (R-UNIT-06, R-UNIT-07): rank 2 past rank 1, rank 3 past all. Several units beside it: the highest rank counts. |
| R-SKL-07 | Crossing. The last step of a move (R-UNIT-04) may go over one tile of water onto a land tile beside that water, own or not. What the unit may enter there does not change. |
| R-SKL-08 | Again. A unit that has used its move gets it back: 3 energy from its realm, +3 for each Again of this realm in this turn. Realms that join add up what they gave. |
| R-SKL-09 | Harvest. A unit that clears spires (R-FOR-02) brings 2 ore to the realm the tile then belongs to. It counts as ore earned (R-STAT-01). |
| R-SKL-10 | Deep drill. A drill that runs gives 3 ore instead of 2. |

## Bases and realms

| Id | Rule |
|---|---|
| R-CAP-01 | A base that is entered is gone. The attacker's realm gets a quarter of its ore, rounded down, nothing from a debt. The rest stays with the loser's realm at its new base. |
| R-CAP-02 | A realm without a base founds one: on the empty tile whose farthest own tile is nearest, then the same on drills, then on panels. A tie is drawn. Only spires left: the realm falls to nobody, its store is lost, its units stay. |
| R-CAP-03 | A realm cut in parts shares ore and energy by tiles, cut toward zero, debts too. The part with the base keeps the remainder. Parts settle largest first, then lowest tile id. A part that falls to nobody takes no share. |
| R-CAP-04 | Realms of one side that join keep one base: the one nearest to the claimed tile, then the older, then the one of the larger realm before joining, then the lower tile id. |
| R-CAP-05 | Joined realms pool their stores. |

## Winning

| Id | Rule |
|---|---|
| R-VIC-01 | Only one side has a base at the end of a turn: it wins. Checked only in levels that started with two sides or more. |
| R-VIC-02 | A side that holds the share of land the level asks for (60 % by default) at the end of its own turn, for so many of its turns in a row (3 by default), wins. |
| R-VIC-03 | A level may ask for something else: so much more energy or ore a turn with no unit going dark. Checked at the end of the player's turn. |
| R-STAT-01 | Counted for the end: rounds, units taken and lost by side, all ore ever earned. |
| R-STAT-02 | A match is its level and its list of commands. Replaying them gives the same end. |

## What a level can set

Size of the planet, tiles, the store of each side (`stock`), which actions exist (`allow`, for all sides), the chance of spires, the goal, how each rival plays. Nothing else bends the rules.

- `skills rank2 guard panels`: what can be learnt here (R-SKL-01). No such line: no skills.
- `learnt blue rank2 guard`: what a side has at the start (R-SKL-05). It stands after `skills`.

## Where an engine goes wrong

- Order: one draw too many, and every later wood differs. The two draw habits: spires always draw again, a new base only on a tie.
- Neighbours in the order of the engine's board, not by id: `tests/golden/boards.json`.
- Shares are cut toward zero, debts too: `/` on integers does that, rounding down does not.
- The rest, and the random generator with values to check: `tests/golden/README.md`.
