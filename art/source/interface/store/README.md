# The store: three ways

The look of the store, for #753. One way is chosen, then it becomes a sketch to play here and stands in `docs/interface.md`.

![three ways](look/ways.png)

| Way | Idea |
|---|---|
| 1 Fitting room | Your own planet wears what is tried on. The races stand on a wheel around it, their things below |
| 2 Journey | The galaxies are the shelves. Each race shows its things at home, in its own light |
| 3 Window | A comb of races, then one thing a page, in a window that plays |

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

Assumed: basalt is called by its galaxy, Tuff. A kind with more than one skin steps through them, dots say which. The seven names after Granite and their houses only fill the places of races to come.
