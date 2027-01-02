# The letters

Drawn by hand in `crates/kit/sprites/letters.txt` and `letters-big.txt`, made for this game. Every letter, old or new, keeps the rules below, or stands under Exceptions with its reason.
Scenes: `letters` shows all of the small size and a sentence in each language, `letters-cyrillic` the same for Cyrillic, `letters-big` the big size, `letters-lines` how they stand beside each other.

## Small size

**Heights.** 13 rows. Row 0 is the top of a capital, row 8 stands on the line.

| Rows | Holds |
|---|---|
| −2 −1 | marks over capitals |
| 0 to 8 | capitals, figures, `b d f h k l t`, brackets |
| 3 to 8 | small letters. Marks over them stand in 0 and 1, row 2 stays free |
| 9 10 | tails: `g j p q y ф Д Ц Щ`, the hooks of `ç ş ą ę`, `¿ ¡`, `,` `;` one row only |

From line to line 14 rows, so a tail and a mark below it never touch.

**Strokes.** Upright ones and slants 2 px, level ones 1 px. A round corner lacks one pixel, a straight one lacks none.

**Widths.**

| Letter | Width |
|---|---|
| two uprights, or arms: `H` `O` `E` `T` `n` `o`, figures | 6, inside 2 |
| one side open: `c r s z J L` | 5 |
| one stroke with a hook or a bar: `f j t I`, brackets | 4 |
| one stroke: `i l`, `. , : ; ! '` | 2 |
| three uprights | 10, inside 2 and 2, or 8, inside 1 and 1 |
| signs | 5 or 6, a slash 4, <code>&#96;</code> 3 |
| the blank | 3 |

Cyrillic against Н, a guide and no law: Ж 1.6, Ю 1.4, Ш Щ М Ы 1.3, Д Л 1 to 1.15, Г Ґ 0.7 to 0.85.

**Space.** A letter fills its box: none has space of its own at a side. Between two letters 1 px. First this space, then pairs: a pair is moved only when all letters stand right. Two letters never touch, not by a corner either.

**Pairs.** `crates/kit/sprites/pairs.txt`: letters, what may follow them, how many pixels closer. The first line that fits counts. A pair gets in like this:

1. It leaves a hole in a real word, not only in a list: an arm over nothing (`T F r Г Ґ Т`), a foot under nothing (`L`), a tail or a mark that makes the box wider than the stroke (`j ј ï ї î í`).
2. Its whole group goes in, letters with marks too. No line for a single pair.
3. The space of all letters stays free between the ink, from corner to corner too: 1 px small, 2 px big. A test holds this for all pairs.
4. Under an arm the letter stops 2 px from the stem, in the big size 3: closer, `T` and `r` are one block.
5. Each size has its own table: big is looked at for itself.
6. Figures have none: a number that counts stands still.

**Marks.** Latin and Cyrillic share these.

- One free row between mark and letter, always.
- Capital, mark of one row (dots): row −2, the letter stays 9 high. Mark of two rows (all others): rows −2 and −1, the letter is 8 high, rows 1 to 8. The row it loses is a straight one above the middle: the bar of `É` stays on the row of `E`. `N` alone loses its last.
- Small letter: a mark of two rows on rows 0 and 1, dots on row 1.
- As heavy as the letter: 2 px where it goes up or slants, 1 px where it is level. The same drawing in every letter of its size.

| Mark | Small | Stands |
|---|---|---|
| dots | `##..##`, one dot `##` | middle |
| acute | `.##` `##.` | from the middle to the right |
| grave | `##.` `.##` | from the left to the middle |
| circumflex | `..##..` `##..##` | middle |
| breve | `##..##` `.####.` | middle |
| tilde | `.##..#` `#..##.` | middle |
| cedilla | `..##.` `###..` | touches, rows 9 and 10, to the left |
| ogonek | `##.` `.##` | touches, rows 9 and 10, under the right stroke |
| bar of `ł` | `.###` `###.` | through the stroke, rows 3 and 4 |

Under `i` the box is as wide as the mark. `I` keeps its bars, so `İ` and `I`, `i` and `ı` differ by the dot alone, with two free rows under the one of `i`.

**Figures.** All of one width, so a number that counts stands still.

**Signs.** Weight as the letters. `+ - = < >` share one axis, row 4, the middle of a figure. `-` is minus and hyphen: on row 4 it still stands between small letters.

**Twins.** No two characters are the same drawing. Only a letter that two alphabets share is drawn once: А is A. `0` has a slash and `O` has none, `I` has bars and `l` has none. `’` has a tail that turns back, `'` a straight one. `-` is 5 wide, `–` 8, `—` 10.

## Cyrillic

74 letters for Ukrainian and Russian, never the Bulgarian forms. 24 take a Latin drawing: `АВЕЁІЇКМНОРСТХ аеёіїорсух`.

| Letter | Is | Because |
|---|---|---|
| `Ж` `Ш` `Ф` | 10 wide, insides of 2 px | with 8 their insides are 1 px: a dark spot |
| `Ю` `Ы` | 9 wide, 1 px between upright and bowl | they hold together, with 2 px they are two letters |
| `Д` | 8 wide | two uprights and legs that stand out by 1 px on each side |
| `Л` | 7 wide, a foot to the left | else it is `П` |
| `Г` `Ґ` | 5 and 6 wide, `Ґ` rises into rows −2 −1 | the rise is a part of the letter, no mark, so it has no free row |
| `Д` `Ц` `Щ` | legs and tails of 2 rows | with one row `Щ` is `Ш` in a word |
| `З` | flat ends | `3` has hooks |
| `И` `и` | as dark as `N` | the slant tells it from `Н` |
| `Ъ` | the flag stands out by 2 px | else it is `Ь` |
| `Й` | 8 high under a breve of 2 rows | the breve is as heavy as the letter |

### Eight more languages

40 letters for Belarusian, Bulgarian, Serbian, Bosnian, Kazakh, Tajik, Turkmen, Uzbek. No language of the game uses them yet.

- `Ј Ү ј һ` take `J Y j h`.
- `Җ Қ Ң Ҳ Ҷ` are the plain letter, 1 px wider, with the tail of `Щ`.
- `Љ Њ` are `Л Н` that share an upright with `Ь`.
- The bar of `Ғ` stands out by 2 px, that of `Ұ` runs over both sides, that of `ұ` lies under the line: else they are `Г` and `Ү`.
- `Ђ` has a hook, `Ћ` a straight leg.
- `Ӣ Ӯ` have a mark of one row, so they stay 9 high.

The forms are the Russian ones. A reader expects others in two languages, none of them is drawn:

| Language | Expects other forms of |
|---|---|
| Bulgarian | `Д Л Ф` and small `в г д ж з и й к л п т ц ш щ ю` |
| Serbian, Bosnian | small `б` |

## Big size

All of it twice: 26 rows, uprights 4, level strokes 2, 2 px between letters. Stairs are 1 px. `art/interface/sprites.mjs` makes it from the small size. It is looked at for itself: what doubling spoils is drawn by hand and stands in `BY_HAND` there, so a run leaves it alone: `0 Q f t *`, `ï î`, all with a circumflex or a tilde, `ł Ł`, quotes with a tail, `И Й Д Ц Щ` in both cases, `Ф ї є э`. A chain of single pixels, corner to corner, always needs the hand.

Big text stands in rows 23 apart in the game: enough for English. A mark under a tail needs 28.

## Japanese, Korean and Chinese

Not drawn here. `art/source/letters/characters.py` takes the characters that our words use from Fusion Pixel Font, 12 px, and writes a file for each file of words: `crates/kit/sprites/letters-ja.txt` for `ja.txt`, `letters-ja/flint.txt` for `ja/flint.txt`, the same for `ko`, `zh-Hans`, `zh-Hant`. `crates/kit/build.rs` makes one list of them, each character once. A new character in a line: `cargo x words ja` names it, run the script again. Its first lines say which file of the font it needs. Licence: `LICENSE-LETTERS`.

- **One file for each language.** `直 骨 角 今` are one character with another form in each. The kit takes that of the language that is spoken, `text::speak`, in the list of languages that of each name: its characters come with `language.name` of its own file, and what is not in its file is one of our letters: figures, Latin words, all signs of ASCII. Signs of full width, and `… “ ”` in Japanese and Chinese, come from the font.
- **Place.** A box of 11 in rows −1 to 9, one row over our capitals and one under the line. 1 px to the next one, no pairs.
- **Strokes.** The font has 1 px. An upright one of 3 rows or more gets 2, whole or not at all. It stays thin where not 1 px would stay free beside it, where a tick would be swallowed (`하` became `히`), and where a counter would close.
- **Big size.** The small one twice as large, the step inside a stair filled. Made when the language is first spoken, it stands in no file.
- Slants stay thin. Heavier ones make `까 꺄 끼` one drawing.

## Where a row ends

At a blank, and at `~` in a long word. These have more:

- **Japanese** and **Chinese** have no blanks: a row may end behind any character. None starts with a sign that closes (`、 ， 。 」 》 ！ ？ …`), a small kana or `ー`, none ends with one that opens (`「 《 （`). A Latin word or a number stays whole, and a number stays with the character behind it. A last row never holds a single character: it takes one more from the row above.
- **Korean** breaks at its blanks. Only a word wider than the whole row breaks between two syllables.
- A `~` in these is taken before any other place, and there is no hyphen: `ハイ~タワー`.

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
| `w` | 10 wide as `m`, but `W` is 8 | at 8 its insides are 1 px: a dark spot in a word. `W` with three whole strokes is as heavy as a block |
| `N` | the darkest broad letter, 78 % of its box is ink, `H` 70 % | lighter ones lose the slant or are 7 wide, and it stands in the name on the title |
| `i` `j` | dot on row 0, two rows free | as high as `l` beside it |
| `ï` `î` | 4 wide, marks `#..#` and `.##.` `#..#` | 6 wide they leave a hole in the word |
| tilde | ends in 1 px, as `~` | with 2 px it is a bar |
| `¿` `¡` | rows 2 to 10 | on the line `¡` is an `i` |
| `æ` `œ` `Æ` `Œ` | 10 wide | two letters share one stroke |
| `‘ ’ ‚ “ ” „` | tail of 1 px | as the comma |
| `" ' , ;` | end in 1 px | a tail, else a comma is a full stop |
| `~` | ends in 1 px | a wave of three rows has no room for more |
| `$` | 1 px inside | the bar takes the middle |
| `&` `#` `@` | 7, 7 and 8 wide | more strokes than a letter has |
| <code>&#124;</code> | rows 0 to 10 | else it is `l` |
| `_` | row 9 | it is a line under the letters |
| `*` `^` <code>&#96;</code> `"` `'` | hang high | they belong to the top of what stands beside them |

## Sources

- Space before pairs, both for one size only: https://typotheque.com/articles/size-specific_spacing_of_fonts
- Straight and round letters, widths in Cyrillic: https://info.paratype.ru/?p=6874
- Letters on a grid of pixels: https://glyphsapp.com/learn/pixelfont
