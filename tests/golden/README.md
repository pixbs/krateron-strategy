# Golden logs

Answer sheet of the old Rust engine (claimlands-fable, commit b76ce97), written anew by this one since a new unit goes onto free land and clears spires (R-UNIT-01), and once more since land that is cut off needs room for a base (R-CAP-02, R-UNIT-11). Where a game began with a unit on its own base, that unit was put on a free tile of its land, or taken away where there was none. A third time since a new unit goes onto land of a rival too, and has always moved beyond its own land (R-UNIT-01). An engine that replays all of it with no difference plays by the same rules. The logs hold rules only: no camera, no pictures.

| File | Content |
|---|---|
| `boards.json` | neighbours of every tile for n = 2, 3, 4, in engine order; `hash` for n = 2 to 12 |
| `games/*.json` | 53 games, 1756 commands, the state after each. Name: board, sides, seed |
| `refused.json` | 227 illegal commands with the reason |
| `ai.json` | 10 matches of the greedy opponent against itself, 2650 commands |

Total 0.5 MB.

## How to test with it

1. Build the boards, compare with `boards.json`.
2. For each game: read `start`, apply each step's `c`, patch the expected state with the step, compare the **whole** state. Then compare `legal`, and after `e` also `stars` and `hungry`.
3. For each line of `refused.json`: go to that step, try the command, expect the reason and an unchanged state.
4. Undo (R-TURN-03) needs no log: undo after step k inside a turn must give the state after step k-1, `rng` included.

## How to write it anew

Only for an issue that changes a rule: `cargo test -p rules --test golden -- --ignored`, then mend the numbers of commands in the test and here. It plays the same games once more. A command that is refused now gives way to a purchase on new land, or falls away.

## Words

The old names stay in the files. Sides: `R Y G B` = 0 1 2 3. Capital = base, gold and wheat = the two goods, pawn / warrior / knight = rank 1 / 2 / 3. "Realm" = connected tiles of one side.

## Tile code

`owner cover [base birth turn] [unit]`, no spaces. `REkR3!` = Red's empty tile, Red's knight born in turn 3, has acted.

| Part | Values |
|---|---|
| sea | `~`, nothing else |
| owner | `R Y G B`, `.` = nobody |
| cover | `E` empty, `F` field, `O` forest, `T` town, `C` capital |
| number after `C` | the turn the capital was founded |
| unit | `p` pawn, `w` warrior, `k` knight; its side; its birth turn; `!` if it has acted |

Pattern: `/^([.RYGB])([EFOTC])(\d*)(?:([pwk])([RYGB])(\d+)(!?))?$/`

## State

| Field | Meaning |
|---|---|
| `tiles` | in a full state: codes in id order, split by a space, `code*3` = three times. In a step: only changed tiles, id to code |
| `purse` | capital's tile id to `[gold, wheat]`. In a step: only changed ones, `null` = gone |
| `turn` | completed rounds (also the statistic "turns") |
| `side` | whose turn |
| `killed`, `lost`, `gold` | per side `[R,Y,G,B]`: units taken, units lost, all gold ever earned |
| `streak` | per side: own turn ends in a row with the majority |
| `winner` | side or `null` |
| `rng` | state of the random generator, signed 32 bit |

## Game

| Field | Meaning |
|---|---|
| `id`, `kind`, `n` | name, sort of start, board number (10n² + 2 tiles) |
| `settings` | `sides` in turn order, `forest` = growth in percent, `majority` = `[percent, turns]` |
| `start` | full state |
| `legal`, `stars` | as in a step, for the start |
| `steps` | one line per command |
| `shows` | rule events in this game and how often, counted by the old engine. Search here for an example of a rule. Missing in a game that goes another way since |

Step: a field that is missing did not change. `c`, `legal` are always there.

| Field | Meaning |
|---|---|
| `c` | the command |
| `legal` | `[count, hash]` of all legal commands **after** the step |
| `stars` | after `e`: `[tiles of units that can act, capitals that can buy]` for the new side, ids ascending |
| `hungry` | after `e`: towns left unfed, in the order met. Missing = none |

Commands: `m from to` move, `p at` recruit, `p at capital` recruit on nobody's or a rival's land, paid by that capital, `u at` upgrade, `t at` town, `f at` field, `e` end turn.

Legal list for the hash: tiles in ascending id; per tile first `m` by ascending target, then `u`, `p`, `f`, `t`, on a tile that is not its own `p at capital` by ascending capital; `e` last. Joined with `,`. Empty after a win. Hash: FNV-1a 32 bit, 8 hex digits (`"e"` = `e00c22e0`, `""` = `811c9dc5`). `boards.json` uses the same hash on all neighbour rows joined with `,`.

## Refused commands

`[game, steps done before, command, reason]`. `CannotAfford 4 2` = 4 needed, 2 there. Checked in this order, first hit wins:

- Always first: `GameOver`.
- Move: `NoSuchTile` (from), `NoUnit` (none, or not of the side to move), `AlreadyActed`, `NoSuchTile` (to), `NotLand` (to), `OutOfRange` (also to = from), `Occupied` (own unit), `NoRoom` (own capital), `Forbidden` (unit too strong, or a pawn at a foreign or unowned town or capital).
- Purchase: `NoSuchTile`, `NotLand`, `NotOwned`, `NoCapital`; then town and field `NotEmpty`; pawn `Occupied`, `NoRoom` (on the capital), on land that is not its own `NoCapital`, `OutOfRange`, `Occupied`, `Forbidden`; upgrade `NoUnit`, `AlreadyActed`, `MaxRank`; `CannotAfford` last.

## AI matches

| Field | Meaning |
|---|---|
| `n`, `settings`, `start` | as in a game |
| `bots` | per side: `seed`, `hostility` |
| `first` | score of every command in the first position, in legal order |
| `commands` | all commands joined with `,` |
| `end` | full state at the end: a win or 30 rounds |

Greedy opponent, points a port gets wrong first (code: `crates/cl-ai/src/{greedy,eval,weights}.rs`):

- All scores are integers. Score = value after the command minus value now. Best score at or below 0: end turn.
- Hostility 0 never attacks. Hostility 100 looks only at attacks while one is legal, and plays the best even at a loss. Attack = move onto a rival's unit or capital, not onto a town.
- Own generator per turn: seed = `botSeed ^ (turn * 0x9E3779B9) ^ (side * 0x85EBCA6B)`, 32 bit (`Math.imul`). The match generator is not touched by choosing.
- Tie: pick `floor(r * count)` among the best, in legal order. One draw only when two or more tie.
- At most 64 commands a turn, then end turn.
- The score classes and the model shared per target only save time. A direct "apply and value" gives the same numbers.

## Random generator

mulberry32. State = seed as signed 32 bit. One draw:

```js
a = (a + 0x6D2B79F5) | 0;
let t = Math.imul(a ^ (a >>> 15), 1 | a);
t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
```

| Seed | First five values | State after |
|---|---|---|
| 1 | 0.6270739405881613, 0.002735721180215478, 0.5274470399599522, 0.9810509674716741, 0.9683778982143849 | 567894474 |
| 4294967295 (= -1) | 0.8964226141106337, 0.189478256739676, 0.7156526781618595, 0.9440599093213677, 0.8452364315744489 | 567894472 |

Checked in Node. Pick from a list: `floor(r * length)`. The rules draw in two places only: forest growth and a tied place for a new capital.

## What the code decides and rules.md does not say, or says less clearly

Buying
- A recruit may stand on any own free land tile: forest and town too, the capital not. It clears a forest, like a unit that enters one.
- A recruit can act at once on own land, never on nobody's or a rival's. An upgrade keeps the birth turn.
- Town and field can be built under a unit, a tower not.
- Prices count per realm, not per side. Unit price counts every unit standing in the realm.
- A unit outside its own land cannot be upgraded (`NotOwned`).

Moving
- Walk: at most 4 steps over own tiles, then at most 1 onto any other land tile. Units never block the way, only the target.
- A unit may start outside its own land (after its realm dissolved).
- A unit that enters an own forest clears it; one that walks past does not.
- Order in one move: enemy unit removed, unit moved, tile claimed, cover cleared, 25 % gold paid, capital removed, loser's parts settled, then the mover's realm (merge or new capital), then the land it left, if that has no capital and has room for one now. Draws follow this order.

End of turn
- Realms go in the order of their lowest tile id. Per realm: income, upkeep, towns. So this turn's town gold cannot pay this turn's knights, the capital's 1 gold can.
- Hunger removes one unit at a time in a fixed order (knight, warrior, pawn; older; lower id) until gold **and** wheat fit. It takes knights even when a pawn less would do.
- Gold in debt after income: every unit dies, pawns too, because even a bill of 0 gold does not fit.
- Units outside their own land eat nothing and never starve.
- Unfed towns stay, they only earn nothing.
- `acted` is cleared only for the side whose turn starts. Other sides keep their marks. After a win nothing is cleared, `side` stays the side that ended the turn.
- A round is complete when the last side **that still has a capital** ends its turn. Order comes from `settings.sides`.
- `turn` grows after the victory check, also on a win that completes the round.

Forest
- The list of forests is fixed before growth. Each draws once, even with no free neighbour. Grows when `r * 100 < percent`.
- Free neighbours are looked up at that moment, in board neighbour order (not by id). A tile seeded a moment ago is no longer free. A tile freed by hunger this turn is.
- The second draw also happens with only one free neighbour. A new capital is different: one place, no draw.

Capitals
- Gold share = `floor(gold / 4)`, 0 for a debt. Wheat is never taken. If the captured tile joins several own realms, the capital with the lowest id gets it, then the merge pools all.
- Place: only the best cover present counts (empty, then town, then field). Among those the least largest distance to any tile of the part. Never under a unit. No place: the part is nobody's, its units are lost, and what stood under them is gone.
- Loser's parts: largest first, then lowest tile id. That order also fixes the draws.
- Shares are cut toward zero, for debts too (`Math.trunc`, not `Math.floor`). All shares come from the purse as it was before the first transfer. The part that keeps the capital keeps the remainder, whatever its size.
- After a capture the first part in that order that can hold a capital inherits. Parts without a place dissolve and do not count in the total.
- Merge: distance from the claimed tile through the merged realm; then lower birth turn; then size of each realm **before** the merge, claimed tile not counted; then lower id.
- A realm without a capital founds one as soon as a claim touches it and it has a place, for the loser too, with an empty purse. Without a place it stays as it is: it never had a capital that was cut off.

Victory
- R-VIC-01 is looked at only at a turn end. The streak is updated even when R-VIC-01 decides.
- A side without a capital gets no turn. Its units stay and can be taken.

Not in the logs, read from the code only: the side to move has no capital at its own turn end (it counts as first in the order), and a board where nobody has a capital (no winner).

## What happened

Counted per command, for economy lines per realm and turn end. Not listed because they are no engine rule or a test of their own: R-TURN-03 undo (see above), R-TURN-04 camera, R-STAT-02 replay (all games), R-FOR-01 no building on forest (`NotEmpty` in `refused.json`; no yield is R-ECO-06).

| Rule | Event | Times |
|---|---|---|
| R-BLD-01 | first town, base price | 41 |
| R-BLD-01 | further town, higher price | 82 |
| R-BLD-01/02 | built under an own unit | 159 |
| R-BLD-02 | first field, base price | 78 |
| R-BLD-02 | further field, higher price | 105 |
| R-BLD-03 | own field or town entered, kept | 76 |
| R-BLD-03 | rival field destroyed | 158 |
| R-BLD-03 | rival town razed | 72 |
| R-BLD-03 | unowned field or town cleared | 24 |
| R-CAP-01 | attacker gets 25 % of the gold | 90 |
| R-CAP-01 | attacker's realm has no base, no gold | 12 |
| R-CAP-01 | base captured | 235 |
| R-CAP-01 | base moves, rest of the purse stays | 99 |
| R-CAP-01 | capture splits the realm, largest part inherits | 50 |
| R-CAP-01 | last realm part gone, rest of the purse lost | 86 |
| R-CAP-01 | purse in debt, no gold | 13 |
| R-CAP-01 | share rounded down | 59 |
| R-CAP-01 | share rounds down to 0 | 120 |
| R-CAP-02 | best places tied, one draw | 112 |
| R-CAP-02 | claim without a base founds one, empty purse | 20 |
| R-CAP-02 | new base on a field | 42 |
| R-CAP-02 | new base on a town | 58 |
| R-CAP-02 | new base on empty land | 372 |
| R-CAP-02 | one best place, no draw | 360 |
| R-CAP-02 | realm of forest only dissolves | 41 |
| R-CAP-02 | realm without a base is hit and founds one | 12 |
| R-CAP-02 | units stay on the dissolved land | 15 |
| R-CAP-03 | a part of forest only takes no share | 12 |
| R-CAP-03 | debt shared | 14 |
| R-CAP-03 | parts of equal size, lowest tile first | 31 |
| R-CAP-03 | purse shared by three parts | 12 |
| R-CAP-03 | purse shared by two parts | 268 |
| R-CAP-03 | realm cut in three | 24 |
| R-CAP-03 | realm cut in two | 270 |
| R-CAP-03 | share rounded | 217 |
| R-CAP-04 | capture and merge in one move | 37 |
| R-CAP-04 | closest base stays | 129 |
| R-CAP-04 | three or more realms merge | 12 |
| R-CAP-04 | tie: base of the larger realm stays | 17 |
| R-CAP-04 | tie: lowest tile stays | 12 |
| R-CAP-04 | tie: older base stays | 24 |
| R-CAP-04 | two realms merge | 170 |
| R-CAP-05 | purses pooled | 165 |
| R-ECO-01 | empty land income | 602 |
| R-ECO-02 | base income | 756 |
| R-ECO-03 | field income | 490 |
| R-ECO-04 | all towns fed | 306 |
| R-ECO-04 | no town fed | 38 |
| R-ECO-04 | some towns fed, lowest tiles first | 71 |
| R-ECO-05 | units eat first, a town goes hungry | 100 |
| R-ECO-06 | owned forest yields nothing | 300 |
| R-FOR-02 | forest cleared inside the realm | 27 |
| R-FOR-02 | forest cleared outside the realm | 216 |
| R-FOR-03 | empty tile with a unit is no target | 405 |
| R-FOR-03 | forest rolls | 3372 |
| R-FOR-03 | grows on owned land | 263 |
| R-FOR-03 | grows on unowned land | 338 |
| R-FOR-03 | grows, drawn among several neighbours | 326 |
| R-FOR-03 | grows, one free neighbour, still a second draw | 275 |
| R-FOR-03 | roll won, no free neighbour, no second draw | 730 |
| R-STAT-01 | all-time gold grows | 756 |
| R-STAT-01 | starved unit: a loss, no kill | 61 |
| R-STAT-01 | taken unit: one kill, one loss | 233 |
| R-TURN-01 | side without a base is skipped | 14 |
| R-TURN-01 | turn passes to the next side | 483 |
| R-TURN-02 | realm without a base skips the economy | 12 |
| R-TURN-02 | round completed, turn counter grows | 186 |
| R-TURN-02 | two or more realms, each paid on its own | 165 |
| R-UI-01 | a fresh unit with nothing legal has no star | 12 |
| R-UI-01 | turn starts with units that can act | 469 |
| R-UI-02 | a base that can buy nothing has no star | 207 |
| R-UI-02 | turn starts with a base that can buy | 416 |
| R-UNIT-01 | first pawn, base price | 48 |
| R-UNIT-01 | further pawn, higher price | 183 |
| R-UNIT-01 | recruit on a forest, the forest stays | 22 |
| R-UNIT-01 | recruit on a town or field | 61 |
| R-UNIT-01 | recruit on the base | 74 |
| R-UNIT-02 | knight upkeep paid | 285 |
| R-UNIT-02 | pawn upkeep paid | 484 |
| R-UNIT-02 | warrior upkeep paid | 367 |
| R-UNIT-03 | knight starves | 39 |
| R-UNIT-03 | older of one kind starves first | 18 |
| R-UNIT-03 | pawn starves | 16 |
| R-UNIT-03 | purse in debt starves every unit | 15 |
| R-UNIT-03 | same age, lower tile starves first | 13 |
| R-UNIT-03 | some starve, the rest is fed | 30 |
| R-UNIT-03 | too little gold starves knights | 26 |
| R-UNIT-03 | two kinds starve in order | 12 |
| R-UNIT-03 | warrior starves | 21 |
| R-UNIT-04 | claim at 5 steps | 167 |
| R-UNIT-04 | move inside the realm | 215 |
| R-UNIT-04 | move that claims | 1242 |
| R-UNIT-04 | own move of 4 steps | 24 |
| R-UNIT-04 | start outside the own realm | 27 |
| R-UNIT-04 | way leads past an own unit | 504 |
| R-UNIT-05 | pawn ends on its own town or base | 50 |
| R-UNIT-05 | pawn enters empty land outside | 302 |
| R-UNIT-05 | pawn enters field outside | 103 |
| R-UNIT-05 | pawn enters forest outside | 155 |
| R-UNIT-06 | unit on a base taken, base captured too | 70 |
| R-UNIT-06 | unit on a town taken, town razed too | 21 |
| R-UNIT-06 | warrior enters a base | 109 |
| R-UNIT-06 | warrior enters a town | 44 |
| R-UNIT-06 | warrior takes a pawn | 86 |
| R-UNIT-07 | knight enters a base | 126 |
| R-UNIT-07 | knight enters a town | 41 |
| R-UNIT-07 | knight takes a knight | 34 |
| R-UNIT-07 | knight takes a pawn | 60 |
| R-UNIT-07 | knight takes a warrior | 53 |
| R-UNIT-08 | pawn to warrior, base price | 53 |
| R-UNIT-08 | pawn to warrior, higher price | 57 |
| R-UNIT-09 | warrior to knight, base price | 18 |
| R-UNIT-09 | warrior to knight, higher price | 13 |
| R-UNIT-10 | claims a rival's tile | 879 |
| R-UNIT-10 | claims unowned land | 363 |
| R-VIC | a win inside a round leaves the turn counter | 14 |
| R-VIC-01 | only one side has a base: victory | 12 |
| R-VIC-01 | side loses its last base | 25 |
| R-VIC-02 | majority held, streak grows | 65 |
| R-VIC-02 | majority long enough: victory | 20 |
| R-VIC-02 | majority lost, streak back to 0 | 12 |

Refused, by reason:

AlreadyActed 12, CannotAfford 16, Forbidden 58, GameOver 20, MaxRank 4, NoCapital 16, NoSuchTile 24, NoUnit 12, NotEmpty 32, NotLand 20, NotOwned 16, Occupied 8, OutOfRange 4.

## Proof

- Replayed in a fresh process of the old engine: all games, refusals and AI matches equal.
- 14 small faults were put into the old engine one by one (order of hunger, ties, rounding, draws, victory turn). The logs caught all 14.
- Boards for n = 2 to 12 and the generator were rebuilt in plain JavaScript: equal.
- Tool: `crates/cl-golden` in the old workspace, `cl-golden make DIR 6000`, `cl-golden check DIR`.
