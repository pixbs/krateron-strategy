# The letters

Drawn by hand in `crates/kit/sprites/letters.txt` and `letters-big.txt`, made for this game. Every letter, old or new, keeps the rules below, or stands under Exceptions with its reason.
Scenes: `letters` shows all of them, `letters-lines` how they stand beside each other.

## Small size

**Heights.** 13 rows. Row 0 is the top of a capital, row 8 stands on the line.

| Rows | Holds |
|---|---|
| −2 −1 | marks over capitals |
| 0 to 8 | capitals, figures, `b d f h k l t`, brackets |
| 3 to 8 | small letters. Marks over them stand in 0 and 1, row 2 stays free |
| 9 10 | tails: `g j p q y`, `,` `;` one row only |

From line to line 14 rows, so a tail and a mark below it never touch.

**Strokes.** Upright ones and slants 2 px, level ones 1 px. A round corner lacks one pixel, a straight one lacks none.

**Widths.**

| Letter | Width |
|---|---|
| two uprights, or arms: `H` `O` `E` `T` `n` `o`, figures | 6, inside 2 |
| one side open: `c r s z J L` | 5 |
| one stroke with a hook or a bar: `f j t`, brackets | 4 |
| one stroke: `i l`, `. , : ; ! '` | 2 |
| three uprights | 10, inside 2 and 2, or 8, inside 1 and 1 |
| signs | 5 or 6, a slash 4, <code>&#96;</code> 3 |
| the blank | 3 |

Cyrillic against Н, a guide and no law: Ж 1.6, Ю 1.4, Ш Щ М Ы 1.3, Д Л 1 to 1.15, Г Ґ 0.7 to 0.85.

**Space.** A letter fills its box: none has space of its own at a side. Between two letters 1 px. First this space, then pairs: a pair is moved only when all letters stand right. Two letters never touch, not by a corner either.

**Marks.** One free row between mark and letter, always. A mark of one row, as the dots of Ä, fits over a capital of 9. A mark of two rows, as a breve or an accent, does not: the capital under it is 8 high, rows 1 to 8.

**Figures.** All of one width, so a number that counts stands still.

**Signs.** Weight as the letters. `+ - = < >` share one axis. `-` is minus and hyphen, so it has to fit between small letters too.

**Twins.** No two characters are the same drawing. Only a letter that two alphabets share is drawn once: А is A.

## Big size

All of it twice: 26 rows, uprights 4, level strokes 2, 2 px between letters. Stairs are 1 px. `art/interface/sprites.mjs` makes it from the small size. It is looked at for itself: what doubling spoils is drawn by hand.

## Order of work

1. Find the letter it is made of: `H O n o` first, then what shares their parts.
2. Draw it small, by the rules above.
3. Look at it in `letters-lines`, between straight and round ones, then in a word.
4. Make the big one, look at it for itself.
5. An exception gets its line here.

## Exceptions

| Letter | Is | Because |
|---|---|---|
| `M` `W` | 8 wide, the middle stroke is short | three whole ones would be a black block |
| `R` `X` `k` `*` | slants meet in two full rows | a joint of 2 px slants cannot be thinner |
| `i` `j` | dot on row 0, two rows free | as high as `l` beside it |
| `é` | accent on rows 0 and 1, `ä ö ü` have their dots on row 1 | a slant needs two rows |
| `" ' , ;` | end in 1 px | a tail, else a comma is a full stop |
| `~` | ends in 1 px | a wave of three rows has no room for more |
| `$` | 1 px inside | the bar takes the middle |
| `&` `#` `@` | 7, 7 and 8 wide | more strokes than a letter has |
| <code>&#124;</code> | rows 0 to 10 | else it is `l` |
| `_` | row 9 | it is a line under the letters |
| `*` `^` <code>&#96;</code> `"` `'` | hang high | they belong to the top of what stands beside them |

## Faults

To be mended before new letters are drawn.

| Letter | Fault |
|---|---|
| `0` `O`, `I` `l` | twins, in both sizes |
| `/` `\` | slants of 1 px |
| `%` | squares of 2 px, slant of 1 |
| `1` | 4 wide, all other figures 6 |
| `+ - = < >` | three axes: `+ < >` on row 4, `-` on row 5, `=` between |
| `w` | 10 wide, but `W` is 8 |
| `N` | the darkest broad letter: 78 % of its box is ink, `H` 70 %, `O` 67 % |
| big `t` `f` | the bar is only a stump of 1 px at its ends |
| big `Q` | the bowl is open below, the tail hangs loose |

## Sources

- Space before pairs, both for one size only: https://typotheque.com/articles/size-specific_spacing_of_fonts
- Straight and round letters, widths in Cyrillic: https://info.paratype.ru/?p=6874
- Letters on a grid of pixels: https://glyphsapp.com/learn/pixelfont
