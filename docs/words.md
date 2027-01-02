# The words

All words of the game stand in `crates/game/words`, for each language a file and a folder: `uk.txt` holds what the game says, `uk/flint.txt` the names of the solar system Flint and its planets, their cards and talks. Each solar system has such a file, the build finds it. `uk/story.txt` holds what the language has decided for all stories, and the names of the planets of 1.1. English is the source. A line that a language does not have yet is shown in English.

One exception: the test menu and the scene `speed` are English only, and their words stand in the code, `crates/game/src/test.rs` and `speed.rs`. They are for testers, no player is led there.

## A line

```
# Seen on the plate above the keys.
lost.name: You lost
lost.units units=one: {units} unit
lost.units: {units} units
```

- A name, a colon, a blank, the text. The name is never translated.
- `#` starts a comment: where the words are seen, how much room they have.
- `{units}` is a place. The game puts a number or a name there. It may stand anywhere in the sentence. It may be left out only where a case says it, `rank=2`.
- `~` is where a long word may break in a sentence or on a plate: `Vertei~digungs~turm`. It is not seen in a row, at its end it is a hyphen. **Never on a key**: `key.*`, `skill.*`, `store.units`, `store.buildings`, `store.planet`. There a row ends only at a blank, so take a shorter word or two words, `Hoher Turm`. `|` always starts a new row, but in `end.name`, where it does so only if the name is too long.
- A blank that never breaks, U+00A0, stands where French wants one before `:` and `?`.
- `units=one` is a case: this line holds only when the place has that value. The line without a case holds for all the rest, and every name needs one.

## Cases

| Case | Holds |
|---|---|
| `units=one`, `units=few` | the form of a counted word, by the rules of the language |
| `count=1`, `rank=3` | exactly this number |
| `side=blue` | this word: the end of its name, `side.blue` |
| `bought=1` | the player's buildings were bought, of any race. Only in the solar system Flint: `docs/systems/flint.md` |

- Forms: `one` and `few` in Polish, Ukrainian, Russian (1; 2 to 4; the rest). `one` in English, German, French, Spanish, Italian, Portuguese, Turkish. None in Indonesian, Japanese, Korean, Chinese. French and Portuguese count 0 like 1. Ukrainian and Russian count 21 like 1: write `{units}`, not `1`.
- Two cases in one line: both have to hold. The line with the most cases wins, of two alike the upper one.
- **A side, a rank or a building needs another ending in your language? Give it a line of its own**, English needs one line where Ukrainian may need four:

```
lost.took: {side}'s rank {rank} took them.          en.txt

lost.took side=blue: Синій {rank} рангу забрав їх.  uk.txt
lost.took side=green: Зелений {rank} рангу забрав їх.
lost.took: {side}: {rank} ранг забрав їх.
```

- A name of a planet has no case. Build the sentence so that it stands as it is: `{planet}: your planet`.
- Any place that English gives, in its text, its cases or the comment above, can be used in any line of that name.

## The story

```
planet.47: The meeting
planet.47.start.1.hood: Psst. Over here. No, do not look at me. Look normal.
planet.47.start.2.ring: Everybody can see you, Hood. You are the only one who whispers.
```

- The name tells the planet, the moment, the place in the talk and who speaks. The top of `en/story.txt` lists the moments.
- Read a talk from its first line to its last, then write it. How each figure talks: `docs/story.md`.
- 136 letters at most in a line, 30 in a row of a card.
- A level says who speaks and in which mood: `say start hood calm` in `crates/rules/levels`. A new `say` there needs its line here, a test asks for it.

## The proof

`cargo x words de` tells all of this at once, each with its file and line. `cargo x words` has one line for each language.

| Told | Means |
|---|---|
| missing | the language lacks this line, or its line for `bought=1`. Behind it stand the English line and its text |
| left over | English has no such name any more |
| does not say `{units}` | the English line has this place. Say it, or have a line with a case for it |
| has no place `{rank}` | neither the English lines nor the comment above them name it |
| has no line for `units=few` | a form of the counted word is missing |
| letters that nobody drew | not in both sizes in `crates/kit/sprites` |
| never breaks inside a word | `~` in the word of a key |
| is 70 pixels wide | more than its room: the widest row, in small letters |
| has 140 letters | something that is said has 136 at most |

- Room for a word stands in the English file, in the comment above: `Room: 62 pixels`, or `Room: 62 pixels, 2 rows` where it may break. It holds up to the next comment.
- `cargo x check` proves all of it in every language: a line that stands in English only makes it red. `cargo x check long` opens every scene in every language.
- A line that cannot be read stops the build, so does any mistake in the English files.

### A new line

All fifteen languages, in the pull request that brings the English line.

1. Read the `#` above the English line, and what the language has decided: below.
2. Write it in each from its meaning, not word for word.
3. Japanese, Korean, Chinese: a character that is new comes from `art/source/letters/characters.py`, `docs/letters.md`. It writes one file of characters for each file of words.
4. Somebody who did not write it reads each language once, without the English beside it. Does it say what the `#` says?
5. `cargo x words` says `whole` for each.

### Side by side

- Two solar systems never meet: each has its own files of words and of characters.
- Two pull requests with lines in `<language>.txt` may run side by side too. Who merges second merges `main` into his branch. Lines of both stay. Conflict in `letters-ja.txt` or its like: take the file of `main`, run `characters.py`, never mend it by hand.
- `cargo x check` after that: it names a character that is still missing.

### What a language decides first

As comments at the head of `<k>.txt`, and for the figures of `<k>/story.txt`, before another word is written. Who writes later keeps to it. The world they come from: `docs/story.md`.

| What | Rule |
|---|---|
| Ring, Hood | the everyday word for what the figure looks like: a ring, a hood. Not one that first means something else |
| Machine, Officer, Lady, Commander | the everyday word for the role |
| The solar systems | kinds of rock: the everyday name of that rock, all the same way |
| galaxy, solar system | two words that nobody mixes up. A galaxy has six solar systems, each of them a sun with three to five planets |
| base, panels, drill, tower, spires, unit, rank, ore, energy, skill | one word each, in the game and in the stores |
| spires | pointed wild rock that grows. Not plain rocks, not a word from a cave |
| eat, feed, go dark | the picture, where an adult can say it. Else the plain verb. One choice for the language |
| `key.again`, `skill.again` | two words: the planet once more, a unit moves once more |
| sharp | how cleverly the rivals play, not how strong their units are |
| "you" | who says which form to whom. Japanese, Korean: the level of each figure |

### The blind reading

How one finds out that a language sounds right. For a whole language, or after many new lines. The reader has only that language: no English, no docs.

1. He gets all talks in the order of the game, each with the name of who speaks, and the pictures of six scenes: `talk`, `lost`, `skills`, `map`, `loss`, `guide`.
2. He answers in English:
   - each figure: what is it, how does it talk, how does it stand to "you"? One line each
   - each planet: why do I fight here, and what is the joke? One sentence
   - every line read twice to understand, or that nobody would say: its name
   - every name and word for a thing: what do you see?
   - who is formal with whom
3. The writer holds the answers against `docs/story.md` and the `#` of the English lines. Each difference is a fault of the language, or of those texts.
4. Good when all figures are told right, the joke of nine planets in ten is retold right and the others are named as lost, every name is seen right, and no marked line is left without a change or a reason.
5. One round of mending, then a fresh reader: the first one knows too much.
6. A reader of the same make as the writer shares his blind spots. The pull request says which languages somebody has read who grew up with them.

## In the code

`word!("lost.name")`, `word!("lost.units", units = 3)`, and `named!("side.blue")` for a word that comes into the place of another text.

- Whole sentences. A word is never glued to another one: that is a place, or a line of its own.
- Two spots share a line only if they mean the same. `Build` on a key is a command, elsewhere it is a noun.
- Give every number and every side a sentence is about, also one that the English text does not use.
- Names of planets and what is said: `crates/game/src/story.rs`.
- A blank never stands in the code between two texts, some languages have none: `words::whole` for rows that become one.
- Several things in a row: `words::list`. Several sentences: `words::sentences`.
- A name that is not there, or a place that is not given, does not build. A line that cannot be read stops the build with its file and number.

## Which language

1. `?lang=uk` on the web shows one, whatever else is chosen, until the player taps another one. `?scene=map&lang=uk` too.
2. What the player has chosen: the key Language in the settings, `crates/game/src/languages.rs`. It is kept with the settings, the line `language` of the save, and holds on web, iPhone and Android.
3. The first language of the system that the game has. So it is for a new player and an old save, `language system`, and after a tap on the first row of the list.
4. English.

| Where | The language of the system is |
|---|---|
| Web | the languages of the browser |
| iPhone | Settings, the app, Language: among those of `CFBundleLocalizations` in `shell/ios/project.yml` |
| Android | from 13 on Settings, the app, Language: among those of `shell/android/src/main/res/xml/languages.xml`. Before that the language of the phone |

The apps have all languages inside, packed and without comments, and unpack the one they speak: `docs/engine.md`, "What lies packed". The web game has only English inside and loads the one it speaks, `words/uk.txt`: `cargo x web` makes it of all files of that language and its characters, `words::pack`. If it does not come, the game speaks English at the start, and in the list it says so and the language before stays. `shell/web/sw.js` keeps what was spoken, for a start without a net.

The region does not count: `es-MX` is `es`, `pt-PT` is `pt`. But Chinese has two files: `zh-Hant` for Taiwan, Hong Kong and Macau, `zh-Hans` for all else.

When it changes, by the player or by the system, every place stays as it is and takes new words: `Place::reword`. A match keeps its state, its planet and its open pause. **A talk is never lost by it**: one that stands there begins again at its first page. One that was heard or skipped is said once more, as long as no command was given after it: the line `said` of the save holds its language and its words in `Save::heard`. A lost end begins again too, a won one leads to the map.

## A new language

1. Copy `en.txt` to its letters, `de.txt` or `zh-Hans.txt`, and the folder `en` to `de`. Translate the texts, add or take away lines with cases.
2. Counts it in another way than English? One line in `form`, `crates/game/src/words/read.rs`.
3. `language.name` is what it calls itself, in its own letters: so it stands in the list. `language.system` and `key.language` are what a player reads who looks for the list.
4. Name it on both phones, sorted: in the two files above. Portuguese is `pt-BR` there.
5. Japanese, Korean, Chinese: `python3 art/source/letters/characters.py` takes the characters that the words use, `docs/letters.md`. Another such language needs a line in it and in `crates/kit/src/script.rs`.
6. `cargo x words de` until it says `whole`. Then look: `cargo x look all phone de`, tablet and desktop too.
7. `cargo x check`.

How much room there is shows a made-up language, a third wider than English, before any translation is there: `cargo x look <scene> <screen> long`. It is made from `en.txt` by `crates/game/src/words/long.rs`, and no player ever gets it. All tests of the layout run in it too, the quick ones in every language, the long ones in every language with `cargo x check long`.
