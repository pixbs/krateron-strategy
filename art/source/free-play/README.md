# Free play: a planet and three places

Approved by the owner on 2027-01-02. The code is a sketch on the branch `concept/free`, to read and take from, not to merge.

| Picture | Shows |
|---|---|
| `rival-phone.png`, `rival-desktop.png`, `rival-window.png` | A place is open: a person sits there |
| `planet-phone.png` | The planet is open |
| `three-rivals-small-phone.png` | Three rivals on a small planet |
| `turn-phone.png` | The start of a turn with several people |
| `units.png` | The units of the six peoples in their hexagons |

## What it is

- Four tabs: the planet, then three places. One is always open, a line runs around it and what belongs to it.
- Three places, always. Each is None, Person or AI, and keeps its colour: yellow, green, blue. Red is the player.
- None: units, buildings and Sharp stay in their places, dimmed. Nobody against you: no Play, a line says so.
- AI: its figure, and its mood is how sharp it is: 1 calm, 2 thinks, 3 angry. Person: the figure before a hexagon in the colour of the side.
- Units and buildings are chosen apart, a tap takes the next. A hexagon shows one unit without its head, upright and from the front, for from above all peoples look the same.
- Three rivals on every size of planet.
- The planet: size, New, Find, goal, ground, fog. A finger turns it, a tap on it changes nothing. It has a name, made from its number; the number stands under Find.
- Another planet comes in one even slide, without an arc or a bounce.
- Several people: a plate says "Red's turn", without a tap. The planet opens at the base of that side.

## Turned down

- Places around a planet that are changed by a tap on the figure: nobody knows what to press.
- "Leaves" for taking a rival out, a key of its own for one more rival.
- A page between two turns: one tap more each time.
- Planets around a sun, a machine with a lever, arrows at each choice, a ladder for each place.

## Where to read

| What | Where |
|---|---|
| The screen | `crates/game/src/table.rs`, `Version::Tabs`. Scenes `tabs`, `tabs-friend`, `tabs-planet`, `tabs-small`, `friends` |
| Who plays which side, turns of several people | `crates/game/src/match_.rs`: `Chairs`, `waits`, `sit` |
| One unit from near | `crates/game/src/store.rs`, `near`; `crates/planet/src/build/units.rs`, `alone` |
| Figures at 78 x 96 and 52 x 64 | `crates/kit/sprites/characters/middle`, `small`, made by `art/source/interface/seated.mjs` |

## Open

- Fog does nothing. The signs for Person, AI, Sharp and Fog are borrowed.
- A match of several people is not kept in the save.
- Nothing hides the planet between two people: with fog that matters.
- How fair three rivals on a small planet are was not measured.
- One more rival is another land: the number of a planet holds how many play.
