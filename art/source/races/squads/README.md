# Squads of the five races

Each race besides basalt has squads of its own. Basalt keeps the squad it has: `art/source/squads`. Only the clothes and the gear differ. Three figures, their places, height, head, lines for the rank and what they do are the same for all.

Approved by the owner in 2026-12: all five races, all ranks. Shown with them and not judged one by one: the smaller shoulders of rank 3 of the white shell and the desert fortress, the smaller blades, and all movements but idle.

![ranks 1 to 3 of white shell, saucer monument, stealth keep, desert fortress, tether](look/ranks.png)

| `look/` | Shows. Rows: shell, saucer, keep, fortress, tether |
|---|---|
| `ranks.png` | rank 1, 2, 3 on the camera of a match, 62° |
| `back.png` | the same from behind |
| `homes.png` | rank 3 in the colours of the six planets: ice, shell, saucer, keep, fortress, tether |
| `moves.png` | rank 3 at one moment of run, strike, bought, rank up, done, lost |

Where text and picture disagree, the picture wins.

## Who they are

| Race | Who | Rank 1 | Rank 2 | Rank 3 | The side's colour |
|---|---|---|---|---|---|
| White shell | the guard of the lady. One white skin that wraps round the body and ends in a train, dark gloves | the gown | a low wide collar, a bow | the gown split in front over dark legs, a dark breastplate, small white shoulders, the same bow | the seam of the skin, once round the body from neck to hem |
| Saucer monument | machines that keep the house, no people. A pale dish on a dark funnel, a drum, a wide foot, no legs, nothing in the hands | the column | two low curved walls beside it that nobody holds | four walls that climb round it like a stair | light behind the columns of the drum, the upper edge of each wall |
| Stealth keep | soldiers in dark plates with broad flat shoulders, bare black legs | the jacket | a pale sheet on each shoulder, a narrow blade on a pole | a pointed black shield with a slanting cut | the belt, the point of the blade, the cut |
| Desert fortress | people of the sand, slim and dark under wide cloth | a short wrap | a cloak the wind has taken, dark inside, a long gun | the cloak in strips at the belt, a breastplate in layers, two short curved blades | a scarf round the breast whose ends fly |
| Tether | officers, the closest to humans. A smooth jacket, bare hands | the short jacket | a greatcoat, a short cape, a rifle | slim armour, a heavy gun held low and level | one level line round chest and arms |

## Numbers

`figure.json` holds the faces of each race as `art/source/squads/figure.json` does: `tone`, `part`, `ranks`, `points`, `follows`. Written from `page/figure.js`, `WARDROBE`, by `guide()` in `page/look.js`.

New in it:

- the part `cloth`: only the desert fortress has it, see "Wind". `follows` is how much a point goes with the wind, 0 where the cloth is sewn on.
- the parts `held left` and `held right`: a weapon with the arm that holds it. `follows` is 0 at the shoulder. The page moves them with the chest, the game turns them ahead in a strike.
- the tones below. `coat`, `shell`, `black` and `light` are those of basalt.

| `tone` | Left wall | Right wall | Top in the shade | Top in the sun |
|---|---|---|---|---|
| `hull` | night | dusk | dusk | dusk |
| `plate` | dusk | dusk | dusk | shade |
| `jacket` | dusk | shade | shade | shade |
| `moor` | dusk | steel | dusk | steel |
| `stone` | steel | pale | pale | frost |
| `pearl` | steel | frost | steel | pale |
| `edge` | glacier | pale | glacier | pale |

| | Faces, rank 1 / 2 / 3 | Highest point, px | Reach of one figure, px | Weight, rank 1 / 2 / 3 |
|---|---|---|---|---|
| White shell | 536 / 628 / 694 | 15.8 | 5.7 / 8.4 / 8.4 | 622 / 723 / 664 |
| Saucer monument | 126 / 234 / 342 | 15.2 | 4.3 / 6.4 / 6.4 | 539 / 697 / 786 |
| Stealth keep | 92 / 170 / 218 | 25.6, the pole | 7.5 / 9 / 9 | 603 / 734 / 893 |
| Desert fortress | 301 / 371 / 479 | 15.2 | 10.1 / 10.1 / 10.9, the scarf and the blades | 612 / 720 / 771 |
| Tether | 414 / 492 / 516 | 15.2 | 6.2 / 9.1 / 10.5 | 561 / 735 / 696 |
| Basalt, to compare | 196 / 322 / 392 | 25.6, the spear | | |

Highest without the head. The neck ends at 15.2 as in basalt.

Weight is all pixels of a squad on the camera of a match without its shadow, the mean of six sides: `weigh()`. **No rank looks heavier than the same rank of the stealth keep,** by more than a few pixels. A change keeps it.

## Wind

One wind blows over the whole planet, from the west and a little from the north, whatever way a figure looks. Cloth of the part `cloth` is modelled as if the wind blew to the left of the figure, and is turned to where it does. When he runs it trails behind him.

- A point moves by `flutter`: a wave runs along the cloth, larger with `follows`. Gusts make it stronger and weaker.
- Light and shade run along the folds: `fold` at the middle of a face says which of three tones it has, steel, pale, frost in the sun. The tones `black` and `light` stay.
- `downwind`, `flutter`, `fold` in `page/figure.js` have the numbers.
- Less motion: the cloth stands still in one moment.

## Other planets

The squads stand on the six grounds in `look/homes.png`. A tone that the ground has would be lost there, so a figure takes another one: `unit` in `page/homes.js`. On black lava night and dusk become shade, shade becomes steel, glacier becomes pale, frost becomes snow. On moss and sand frost becomes snow, on the moor pale becomes frost too. The lines on the head stay night.

The colours of the planets were copied from a draft. Where the game has its own, those count.

## Weak

- **Movements** are those of basalt. In `look/moves.png` nothing breaks, but: only the stealth keep and the gun of the desert fortress thrust, the others lunge with body and head and hold theirs still. The gown of the shell stands out far behind in a run. The saucer has no legs and glides, leaning. The game differs, `crates/planet/src/build/acts.rs`: bow, blades and guns go ahead in the strike, the gown stays closer, the saucer does not bound, and cloth keeps to the wind when a figure looks around.
- The poles of the stealth keep are higher than the heads beside them, as the spears of basalt are.
- Rank 3 of the desert fortress: seen from the front its dark blades blend a little with the dark legs.
- Many faces: white shell and tether have more than basalt. The game needs fewer.
- Never tried on a real phone.

## Rules for a change

1. Nothing above the head, nothing in front of it from any side.
2. The side's colour has one place, the same in all three ranks.
3. A rank differs from the one below in its outline, by something new, not by size.
4. They are soldiers: what they hold is a weapon. The saucer holds nothing.
5. No head or line changes with the race.

## Files

The same as elsewhere and loaded from there: from `art/planet-js` `air`, `city`, `controls`, `demo`, `fields`, `geo`, `land`, `marks`, `net`, `sea`, `woods`, `world` and `kit.json`, from `art/source/squads/page` `squads`.

| Own | Holds |
|---|---|
| `page/figure.js` | the clothes of each race in `WARDROBE`, the tones, the wind. All else as in `art/source/squads/page` |
| `page/homes.js` | the colours of the six planets |
| `page/engine.js`, `page/paint.js` | changed from `art/source/squads/page`: models of a race's houses, a table of colours for ground, houses, units, water |
| `page/main.js`, `page/index.html` | the small planet, a button for each race and each planet, the portraits |
| `page/bases.json`, `page/npc-*.png` | houses and portraits of the races, to judge the squads beside them. The houses are those of `../page/capitals.json`, `towns.json` and `fields.json` without their ground; no script writes them |
| `page/look.js` | `guide()` writes `look/` and `figure.json`, `weigh()` the weight, `looks()` three ranks from the front and behind, `film()` six moments, `dyed()` the six planets |
| `serve.py` | serves `art` and saves what `look.js` sends. `python -I serve.py`, then `http://127.0.0.1:8812/source/races/squads/page/`. In the address: `?outfit=` shell, saucer, keep, sand, tether, basalt; `?home=` ice, shell, saucer, keep, fortress, tether; `?zoom=`, `?lon=`, `?lat=`, `?pitch=` |

Write pictures and numbers again, in the console of the page. A window of another size moves a figure by a pixel, and in a run the feet differ from time to time: such differences are no fault.

```js
s = document.createElement("script"); s.src = "look.js"; document.head.append(s)
await guide()
weigh()
```
