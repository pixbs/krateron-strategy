# The pictures of the achievements

55 achievements, one picture each. Both stores show it small, Apple in a circle, and grey before it is achieved.

![all of them](look/sheet.png)

`python -I badges.py` draws them: `look/badges/<id>.png`, 64 × 64, and the sheet. It needs Node for the characters. A store gets each one enlarged to 1024 or 512, pixel by pixel, never smoothed: "For the stores" below.

## The rule

Nothing is drawn for an achievement. A picture is put together from what the game has, in the game's own pixels. A new thing is drawn for the game first, then it may stand here.

| | |
|---|---|
| Grid | 64 × 64. One pixel is one pixel of the game: the same size in all of them |
| Frame | a white hexagon on its point, as the tiles: middle at 32, 34, radius 29. From the outside in: 2 of snow, 1 of night, then the face |
| Around it | night |
| Face | glacier for what is on a planet and for a character, as in a talk. Night for what is in space |
| Tones | the twelve. Red is the player, blue, yellow and green are rivals. Never a colour for its own sake |
| Light | as the part has it in the game. Nothing is lit again |
| Grey | the stores make it. Glacier, red and blue go grey, so it can be told apart at a glance |
| How near | a tile as on the plate "You have", 52 wide. A character as near as its head stays whole, from 0.5 to 0.75 of half a talk. From 0.625 on its mood can be read in the wave |

## How a thing meets the hexagon

- **Out.** Above the row of the two upper corners it may stand out, as on the plate "You have". Below that row it ends with the hexagon.
- **Over.** A hat wider than the hexagon stands out over the frame, the upright sides too, down to the middle: the rule of the plate itself. Today: the Machine and the Commander.
- **Whole.** What floats in space stays inside, all of it.
- A character is never set down into its hexagon to make it fit. It is carved smaller, or it stands out further.
- Ground may be cut by the sides. It fills the hexagon.

## What kind of picture

| The achievement is about | Shows | From |
|---|---|---|
| the last win of a galaxy, or a turn of its story | who speaks for it, in the mood of that moment | `figure.mjs`: any character of `../characters`, any mood, from any side. Where somebody has several, each shows another mood from another side |
| something built or learnt | the picture the game gives for it on "You have" | `tiles.txt`, `figures.txt`, `units.txt` |
| units, taken or met | their signs over a tile, in the colour of their side, with the sign the game uses for it | `signs-big.txt`, `signs.txt` |
| planets won | planets of the map, red where the land is the player's: one, two or three | `planet-1.png` to `planet-3.png` |
| the same in another way of playing | the same planets, and a small key of the game at the lower right: the skull for a second visit, the disc for free play, the turning arrow for the week, the keys of the map for 50 and 100, the house for the planet that is home | `signs.txt` |

## Never

`badges.py` stops and names the picture when one of the first five happens.

- A thing that stands out and is cut right below.
- A head that is cut.
- A carved picture that ends inside the hexagon: a shoulder with a straight edge.
- Something outside the circle a store cuts.
- A planet that does not fit into the hexagon.
- A letter or a digit: one picture serves fifteen languages.
- A sign alone, where the game has the thing itself.
- A part made larger or smaller by stretching. A character is carved again in its size.
- Two pictures alike.

## To add one

What an achievement is, its id, points and words stand elsewhere: `docs/play.md`, "Achievements". Here only its picture.

1. Say in one line what the player did. The picture shows that. Its kind: the table above.
2. A part the game does not have: it is drawn for the game first, in an issue of its own.
3. One line in `ALL` of `badges.py`: id, English name, face (`g` glacier, `n` night), the thing, the small key (any of `signs.txt`, or `None`), may it stand out.
4. `python -I badges.py`. It stops and names a cut: the thing is changed, never the check.
5. Look at `look/sheet.png`, large, at 60 points and in grey. Like another one: change it.
6. Its line in "All of them" below, and the number at the top of this file.

| The thing | Draws | Takes |
|---|---|---|
| `tile(rows, paint)` | a tile, a unit or a picture of "You have" on its place | rows of `TILES`, `UNITS`, `FIGURES`. `paint`: the tone of the side, red if left out |
| `over_land(signs, land=)` | signs over a tile, or alone on night | each sign: name, tone, right, down. A small sign: `-` before its name |
| `in_clouds(rows)` | a tile as above, clouds of a planet in fog before it | rows as above |
| `planets(spots)` | planets of the map, won | each spot: number of the planet, right, down |
| `person(name, mood, yaw)` | a character, as near as its head stays whole | names and moods: `../characters/moods.mjs`. `yaw` 0: from the front. Left out: as in a talk |

## For the stores

`cargo x pictures` writes all of them into `.look/stores`, with the names and sizes of `docs/achievements.md`. It reads `look/badges.txt`, which `badges.py` writes: after a change `badges.py` runs first.

| Picture | Shows | Size |
|---|---|---|
| the achievements | as above | Apple 1024: 16 screen pixels for one. Google 512: 8 for one |
| `board.score` | three planets, as Twenty-one, and the key of the leaderboards at the lower right, the sign `podium` | as the achievements at Google. Apple shows only the middle of a leaderboard, 1024 × 624: there 9 for one, night around it |
| `board.week` | one planet and the same key | as `board.score` |
| `week` | the planet of level 3, near, as the game draws it, in the white hexagon with the turning arrow of the week. Around it the space of the map with its stars | 3840 × 2160 for Apple alone, 8 for one. Hexagon, lines and key three times those of the achievements. All of it in the middle 2930 × 1534, which Apple always shows |

- The two leaderboards stand in `BOARDS` of `badges.py`, a line as one of them, with the key `podium`.
- `week` is put together in `crates/x/src/pictures.rs`, from two pictures the game draws: a planet alone, and space when Play is tapped on the map.
- A leaderboard and the wide picture follow "The rule" and "Never" as the achievements do.

## Decided by the owner

As of 2026-12-31. Not changed without the owner.

| Decided | Instead of |
|---|---|
| Only parts of the game, in the pixels of the game | three styles drawn by hand for the pictures |
| The thing itself: a unit, a planet, a character in a mood, a picture of "You have" | a sign alone, as for Twenty-one and Sharpest at first |
| The picture says what was achieved | a picture that needs its name to be understood |
| The frame: a white band and a dark line, equally thick on every side | rays around the hexagon, two white lines, a border thicker on some sides |
| A thing stands a little out of the hexagon, as on "You have" | |
| A character keeps its place. A wide hat stands out over the frame | a character set down into the hexagon to make it fit |
| A mood can be read, a character can be shown from any side | a mood that did not show, one side only |
| Nothing is cut in a way that looks like a fault | a shoulder with a straight edge, a head cut by the frame |

## All of them

| Id | Name | Shows |
|---|---|---|
| `first` | First light | one planet of the map, won |
| `skill` | Quick study | panels on their tile |
| `base` | Open door | a base in the blue of a rival |
| `whole` | All present | a squad of rank 1 on its tile, all three there |
| `tuff` | One people | Ring, glad |
| `obsidian` | A favour for Hood | Hood, glad |
| `galena` | Switched off | the Machine, low |
| `amber` | Next in line | the Officer at his counter, calm |
| `flint` | Good neighbours | the Lady, glad |
| `granite` | Walls tested | the Commander, glad |
| `jet` | Light reading | Lamp, calm, the wave on the page |
| `slate` | You were warned | Siren from the front, alarm |
| `mica` | It is not lost | the Machine, thinking |
| `pyrite` | Satisfied customers | Hood looks away, worried |
| `pumice` | On course | the Pilot from the front |
| `onyx` | Almost sure | the Knight, worried |
| `salt` | Just a little more | Kettle, glad |
| `chalk` | One too many | Level, calm |
| `opal` | No comment | the Lady, surprised |
| `jasper` | Nothing to complain about | the Commander from the front |
| `gneiss` | All in order | the Officer at his counter, from the other side |
| `quartz` | Good morning again | Needle, surprised |
| `marble` | Page two of ninety | the Commander from the side, thinking |
| `clay` | Nothing can happen | Bellows, calm |
| `agate` | Not a sound | Cage, worried |
| `coral` | Please hold the line | Plug, calm |
| `garnet` | The real one | the other Ring, angry |
| `krateron` | Promised to everybody | one planet, the house |
| `planets21` | Twenty-one | three planets |
| `planets50` | Fifty | two planets, the key of a galaxy |
| `planets100` | One hundred | three planets, the key of all galaxies |
| `hard1` | Once more | one planet, the skull |
| `hard10` | Sharper | two planets, the skull |
| `hard21` | Sharpest | three planets, the skull |
| `full1` | Nothing to add | Ring, surprised: its marks fly off |
| `full10` | To the point | Ring from the front, thinking |
| `coins30` | Small change | three coins |
| `skills8` | Well read | the picture of Crossing |
| `look` | New clothes | Hood from the front, in a plain cloth |
| `land` | Not a tile left | a tile of land |
| `cut` | Cut off | two units of a rival, over them the sign "no energy" |
| `three` | Busy turn | three units of a rival, rank 1 to 3, under the sign "a tap takes it" |
| `late` | Not today | the Officer, surprised: his cap floats |
| `moved` | Moved house | Hood, low |
| `learn5` | Fast learner | the picture of Again |
| `spires50` | Count the spires | the picture of Harvest |
| `hold` | Still here | the picture of Tower |
| `fog` | Out of the clouds | a squad of rank 1 on its tile, clouds before it |
| `favour` | Much obliged | the Machine from the front, glad: it bows |
| `free1` | New ground | one planet, the disc of free play |
| `free10` | Far from home | two planets, the disc of free play |
| `rivals3` | Three against one | four units, yellow, green, blue and red |
| `sharp3` | Sharp company | the Lady, angry |
| `week1` | This week | one planet, the turning arrow |
| `week5` | Regular | two planets, the turning arrow |

## Files

| File | Holds |
|---|---|
| `badges.py` | the frame, the things, the check, the table of all achievements and of the two leaderboards |
| `figure.mjs` | a character from its solid as rows of tones: `BIG=0.625 node figure.mjs hood mood=glad yaw=0` |
| `map.png` | the look picture of the scene `map`, phone, of 2026-12-29, at the size of the game. The map of today draws another one: those drawn from it are approved, so this one stays |
| `planet-1.png` to `planet-3.png` | planets cut out of `map.png` |
| `clouds.png` | clouds of a planet in fog, cut out of the look picture of the scene `fog-before`, phone, of 2027-01-02 |
| `planets.py` | cuts them again, the same to the pixel: `python -I planets.py`. Holds the middle of each planet |
| `look/` | made. `look/badges.txt`: all of them and the two leaderboards as letters of tones, for `cargo x pictures` |
