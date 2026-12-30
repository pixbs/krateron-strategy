# The store

The look of the store, as a page one can play: open `index.html`. A comb of races, then a window that plays what is chosen in the comb of things. Its sizes, places and words stand in `docs/interface.md`, "The store".

| | | |
|---|---|---|
| ![the races](look/races-many-phone.png) | ![a thing for sale](look/buy-phone.png) | ![twelve races, seven things](look/many-phone.png) |

The row at the top of the page is no part of the game: now (five races, one of each) or full (twelve races with three units, three buildings and a planet), four sizes, three languages, ten coins more.

| File | Holds |
|---|---|
| `store.js` | What is for sale, what a tap changes, how both screens are drawn |
| `index.html` | The page around it: sizes, languages, taps, keys |
| `data.js` | Made by `build.mjs`: ground, houses and units as the game draws them, its letters and signs |
| `look.mjs` | Draws `look/` and the pictures in `docs/interface` |
| `dump.diff` | A scene that writes planets as tones, for the game at commit `1b6a0a4`. Never committed to the game |
| `look/` | Every screen, one pixel each. `ways.png`: the three ways that were shown, this is the third |

```sh
git apply art/source/interface/store/dump.diff
cargo build -p x
node art/source/interface/store/build.mjs
git apply -R art/source/interface/store/dump.diff
node art/source/interface/store/look.mjs
```

The window lays three pictures on each other: the ground of a planet, the houses of one race as what they change in it, the units of another the same way. So every mix of 6 planets, 6 kinds of houses and 6 of units is there from 150 pictures.

Assumed: basalt is called by its galaxy, Tuff. The seven names after Granite, and what their things look like, only fill the places of races to come. German, Russian and Japanese words are for the widths only: the game's own come with the store.
