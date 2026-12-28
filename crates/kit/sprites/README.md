# Sprites

Everything the interface draws, as text. One character is one pixel of the picture.

| Character | Tone |
|---|---|
| `.` | nothing, what lies below stays |
| `n` `s` `g` `w` | night, shade, glacier, snow |
| `o` | the colour of the side |

A file is a list of sprites with one empty line between them. The head line is `name width height`, then come the rows from above.

```
turn 7 5
.nnnnn.
nwwwwwn
nwwwwwn
nwwwwwn
.nnnnn.
```

| File | What | Made by |
|---|---|---|
| `letters.txt` | ASCII, Ä Ö Ü ä ö ü ß é. The name is the letter itself, the blank is `space`. All 13 high: 2 rows for the dots of capitals, 9 for a capital, 2 below the line. 1 pixel between letters | hand |
| `signs.txt` | signs of the interface | hand |
| `letters-big.txt`, `signs-big.txt` | the same twice as large, stairs of 1 pixel. 26 high, 2 pixels between letters | `sprites.mjs` |
| `tiles.txt` | tops of columns, 52 wide, from the approved tiles | `sprites.mjs` |
| `figures.txt` | what stands on a column besides: the towers, the tops of the skills. 52 wide, the last two rows as in `tiles.txt` | hand |
| `units.txt` | the three striders, each on a plain tile | `sprites.mjs`, from `art/planet-js/units-b-striders.json` |
| `title.txt` | K R A T E O N, 24 wide | `sprites.mjs` |
| `characters/*.bin` | the poses of a figure that speaks, 104 × 128. Not text: see below | `characters.mjs`, from `art/source/characters/poses.json` |

Never change a made file by hand: `node art/interface/sprites.mjs` writes it again.

But `coin`, `coin-none`, `guide`, `rank-1` to `rank-3`, `ready`, `spent` and the signs of keys in `signs-big.txt` are drawn by hand. `sprites.mjs` makes them rounder: put them back after a run.

Signs of keys, all in the scene `signs`: a flat shape of only `n` in a box of 10, big in one of 20. It takes the tone of the word beside it, a gap is a cut.

- `key-rank-1` to `key-rank-3` stand on keys, `rank-1` to `rank-3` over tiles: the head of a squad with its lines, as `disc` in `crates/planet/src/lines.rs` draws it.
- `twice` is the skill Again and the key Faster.
- `coin-flat` is the coin on the receipt. Only `ore`, `energy` and `coin` keep several tones: they are what one counts.

- **One tone.** Letters and signs of only `n` are ink: whoever draws names the tone.
- **Tops of columns.** The front corner of the top lies in the row before the last. The last row is the side: repeat it down to the lower edge. The same for `title`.
- **Minus** is `-`.

Other tones for the same sprite, no second drawing:

| Look | `n` | `s` | `g` | `w` | `o` | For |
|---|---|---|---|---|---|---|
| dark | n | n | n | s | n | the top of a column that is off. Its side is the row `side-dark` |
| out | s | s | g | w | s | what is not there yet, or no more. Only the top, the side stays |
| off | s | s | g | g | s | a sign on a plate that is off |
| off on night | n | n | s | s | s | a sign below that plate |
| learnt | n | s | g | o | o | a sign on a slim pipe, the skill is learnt |
| closed | n | s | s | g | s | the same, it cannot be learnt now |

## Poses of a character

`node crates/kit/sprites/characters.mjs ring` writes `characters/ring.bin`. `crates/kit/src/character.rs` reads it. Bytes, one part after the other:

1. How many poses.
2. For glad, low, thinking, surprised, worried, angry, alarm: the pose on the way in, and how many the loop after it has. All before the first are calm.
3. For each pose the middle of the wave, x and y, and its slope in thousandths, two bytes, the low one first.
4. The pixels of all poses as runs, row by row. A byte is number × 16 + length. Length 0: the next byte + 16 is the length.

| Number | Pixel |
|---|---|
| 0 1 2 3 | night, shade, glacier, snow |
| 4 | nothing |
| 5 | nothing, the wave may stand here: inside the ring and the harp, all around the siren and the cap |
| 6 7 | glass and strings, night and shade: the wave may stand here |
| 8 | a lamp: snow, or shade while it is off |
| 9 | as in the pose before |
| 10 | paper, snow: the wave may stand here |
