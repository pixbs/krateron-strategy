# The store: three ways

The look of the store, for #753. One way is chosen, then it becomes a sketch to play here and stands in `docs/interface.md`.

![three ways](look/ways.png)

| Way | Idea |
|---|---|
| 1 Fitting room | Your own planet wears what is tried on. The races stand on a wheel around it, their things in a comb |
| 2 Journey | The galaxies first, as the skills stand. Each race shows its things at home, in its own light |
| 3 Window | A comb of races, then a window that plays what is chosen in the comb of things |

Races, things, prices and the way back stand on hexagons in every way. A thing is the hexagon of the match: sign, word, price. In use it is snow, not won yet it is night.

Each way twice filled: now, five races with units, buildings and a planet each, and full, twelve races with three units, three buildings and a planet each. The states: basalt, for sale, bought, not won yet, too dear.

```sh
git apply art/source/interface/store/dump.diff
cargo build -p x
node art/source/interface/store/sheet.mjs
git apply -R art/source/interface/store/dump.diff
```

| File | Holds |
|---|---|
| `store.js` | The three ways, drawn with `../kit.js` |
| `sheet.mjs` | Asks the game for the planets, lays out the sheet |
| `dump.diff` | A scene that writes planets as tones. Never committed to the game |

Assumed: basalt is called by its galaxy, Tuff. Each skin is a hexagon of its own. The seven names after Granite and their houses only fill the places of races to come.
