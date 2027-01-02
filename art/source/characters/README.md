# The characters

Robots whose face is a sound wave. All approved by the owner on 2026-12-28, with their poses, moods and voices.

The first five: ring, siren, knight, pilot, hood. The ring is the guide.

![the first five, calm](look/calm.png)

The figures of the stories:

| Figure | Is | What it is | Speaks on |
|---|---|---|---|
| Ring, in blue | the other Ring | the ring of the other half of basalt: the same poses, the wave in the blue of its side, the notes one step lower. In the code `Other` | Garnet, Krateron |
| Lid | the machine | a wide pale lid on a hose, the voice in the dark gap below it | the saucer |
| Cap | the officer | a uniform with nobody in it, the cap floats over the collar | the tether: The arrival, The last gate |
| Ticket | the officer at a counter | a ticket machine in the same uniform, the voice printed on its paper | the tether: Counter 1, Counter 2 |
| Harp | the lady | a harp on a gown, the voice in its strings | the white shell |
| Hat | the commander | a head of stone under a general's hat, the voice is his moustache | the desert fortress |
| Kettle | the innkeeper | an old copper kettle on the collar of a host with apron and towel, the voice is the steam over its spout | Salt |
| Cage | the keeper of a rare bird | an old brass bird cage on a keeper's shoulders, its door open, the voice sits on the empty perch | Agate |
| Lamp | the keeper of a lighthouse | a head in a sou'wester on a seaman's jumper, his visor is the lens of a lighthouse. The voice stands in the clear belt between its rings | Jet |
| Bellows | the smith | an iron hat over a face of leather in the folds of a bellows, a riveted board for a jaw, on shoulders of heavy plate. The voice stands in the widest fold | Clay |
| Level | a surveyor | a theodolite with its handle, its telescope and its keys, on the shoulders of a vest with pale bands. The voice stands on its screen | Chalk |
| Needle | a collector of sounds | the horn of a gramophone on a neck of brass pipe, over a coat with a scarf. His records look out of the satchel on his back. The voice stands in the throat of the horn | Quartz |
| Plug | an operator | an old telephone that stands like a candlestick, on a uniform whose braid is the cords of an exchange. The voice stands in the cup one speaks into | Coral |

![the figures of the stories, calm](look/calm-story.png)

| File | Holds |
|---|---|
| `robots.mjs` | The first five as solids. `hood3` is the hood without its painted cloth, for the views from the side |
| `story.mjs` | The figures of the stories as solids. `mid` says where the wave is in a pose, `w3` where it stands seen from all sides |
| `carve.mjs` | Turns a solid into 208 × 256 pixels. The tones of each material: `RAMP` |
| `moods.mjs` | The calm poses, `CALM`, and those of each mood, `MOODS`: one step on the way in, then the loop |
| `template.html` | The page. In it the texts (`SAY`, `TEXT`), the waves (`BOTS`, `WAVE`), how fast the poses play (`PLAY`) and the voices (`say`, `story`) |
| `poses.json` | Made: every pose of every character |
| `figures/` | Every figure after the first ten, each with files of its own: `figures/README.md` |
| `look/` | Made: `calm.png`; `moods.png`, a row for each mood in the order of the table below; `sides.png`, four sides. The same with `-story` |

Node is all it needs. Run in this folder:

| Command | Does |
|---|---|
| `node all.mjs` | `poses.json`, `look/` and the pages `index.html` and `story.html` again, the same to the pixel. A quarter of an hour |
| `node bake.mjs turn ring` | The views for the tab 3D of the page, one character at a time. Not committed |
| `node carve.mjs out.png 5 ring,hood` | Stills beside the city of the game, 5 times as large |

`index.html`, the first five, and `story.html` open as files. Only their tab 3D wants `turn/` and a small web server.

## poses.json

One entry for each character: `z`, `an`, `n`, `at`.

- `z`: base64 of raw deflate. Inside `n` poses one after the other, each 208 × 256 bytes, row by row.
- A byte: the low 4 bits are the tone, 0 night, 2 shade, 4 glacier, 7 snow, 15 empty. 16 marks where the wave may stand besides the open air: glass, the paper of the ticket, the strings of the harp. 32 marks a lamp.
- `an`: for each pose the middle of the wave, x and y, and its slope, y for each x. An upright wave: x for each y.
- `at`: for each mood `[first pose, how many it plays]`. The first pose is the step on the way in and out, the loop begins one after it. All poses before the first mood are calm.

| | Poses | Calm ones, and what they are |
|---|---|---|
| Ring | 47 | 15: five tilts × three turns of its marks |
| Siren | 37 | 7: turned from left to right |
| Knight | 41 | 10: five turns of the head, level and nodding |
| Pilot | 40 | 10: the same |
| Hood | 69 | 24: three turns of the head × eight steps of the wind |
| Lid | 41 | 9: three tilts × three turns of the dish |
| Cap | 40 | 10: five turns, low and a little higher |
| Ticket | 40 | 10: five turns, the paper to one side and to the other |
| Harp | 40 | 10: five turns, upright and leaning a little |
| Hat | 40 | 10: five turns of the head, level and nodding |
| Kettle | 40 | 10: five turns, the lid shut and hopping |
| Cage | 39 | 9: three turns × three places of the swing |
| Lamp | 45 | 15: three steps of a nod × five turns. He looks up while he speaks |
| Bellows | 45 | 15: it breathes, three steps from narrow to wide × five turns |
| Level | 40 | 10: five turns, the telescope level and raised a little |
| Needle | 40 | 10: five turns, upright and tilted to listen |
| Plug | 40 | 10: five turns, the receiver on its hook and a hop higher |

What moves in the figures of the stories: the lid tilts, sinks and opens its gap, the dish turns without end. The cap floats off the collar, high when surprised, and its two struts follow. The paper swings while the machine turns above it. The harp leans on its foot, the gown stays. The hat jumps off the head when surprised.

A pose changes every 90 ms at most. The figure stands in the lower left corner and looks right. It rises from the lower edge in .5 s and sinks in .45 s, nothing stretches. A lamp is snow while a letter sounds, else shade; silent, it is on 1.3 s of every 2.

## The wave

Every column is one pixel wide, high in the middle, almost nothing at the ends, a flat line when silent.
For column `i` from `-half` to `half`: `e = 1 - |i|/(half + 1)`, `q = i + seed`, and it goes `amp · 1.5 · e^.7 · v(q, t) · loud` pixels up and down from the middle. `loud` is .18 + .95 · talk, silent .05. `talk` is .35 to 1 for .16 s after each letter.

| | half | amp | seed | bend | Where it may stand | Its own movement, `v(q, t)` |
|---|---|---|---|---|---|---|
| Ring | 25 | 16 | 3 | 7 | in the open | round clear humps: `abs(sin(.42q - 7t)) · (.45 + .55 abs(sin(.13q + 2.6t)))` |
| Siren | 52 | 15 | 7 | 10 | in the open and on glass | bursts that travel out of the horn: `abs(sin(.9q + 17t)) · (.14 + .86 max(0, sin(.115q - 9t)))` |
| Knight, upright | 31 | 7 | 4 | 9 | on glass | few heavy blows: `abs(sin(.33q + 1.9 floor(7t)))^.6 · (.55 + .45 abs(sin(1.6q)))` |
| Pilot | 33 | 13 | 5 | 5 | on glass | dense, cut off at the top: `min(.72, .16 + hash(3.7q + 5.3 floor(11t)))` |
| Hood | 18 | 7 | 2 | 3 | on glass | single needles: `h = hash(2.3q + 3.1 floor(8t))`, `h` above .56, else `.16h` |
| Lid | 21 | 8 | 4 | 3 | on glass | one beat in eight steps, for ever: `k = floor(7t) mod 8`, `abs(sin(.62 (q + 3k))) · [1, .5, .8, .5, 1, .25, .6, .25][k]` |
| Cap | 15 | 13 | 5 | 5 | in the open | neat, every second line: `(1 or .22) · (.55 + .45 abs(sin(2.1 floor(6t) + .18q)))` |
| Ticket, upright, night on snow | 30 | 10 | 6 | 6 | on paper | printed, it runs down with the paper: `k = q - floor(16t)`, `.25 + .75 hash(1.7k)`, every seventh line .1 of it |
| Harp | 18 | 20 | 9 | 7 | on the strings and between them | three columns are a string, the middle one full, .3 beside it: `u = 2.6t + hash(7.3k)`, `(1 - part of u after the point)^1.6 · (.45 + .55 hash(k + 3.7 floor(u)))` |
| Hat | 17 | 9 | 5 | 3 | on glass | thick, it mumbles, every second line .62: `.4 + .6 abs(sin(.45q + 1.6 sin(5t))) · abs(sin(8t + .07q))` |
| Kettle, upright | 22 | 11 | 5 | 5 | in the open, straight up from the spout however she stands | puffs that rise, large and small: `b = .5q + 8t`, `abs(sin(b))^.7 · (.35 + .65 hash(floor(b / π)))`, its last 12 lines at both ends thinner |
| Cage | 19 | 16 | 4 | 5 | on the perch of the swing, behind the bars in front and before those at the back. It leans with the swing | chimes 8 lines wide, every second line .4, each rings out for itself: `k = floor(q/4)`, `u = 2.2t + hash(5.1k)`, `(.25 + .75 (1 - part of u after the point)^1.3) · (.55 + .45 hash(k + 2.9 floor(u)))`, round from one chime to the next |
| Lamp | 21 | 10 | 3 | 4.5 | on glass, the belt of the lens | light on fine lines of glass, it swells along them: `(.06 + .94 sin(1.05q)²) · (.35 + .65 abs(sin(.11q - 3t)))` |
| Bellows | 24 | 9.5 | 4 | 4 | on glass, the widest fold | gusts that run through it, and the whole of it swells with each stroke: `abs(sin(.9q - 13t) · sin(.31q - 4t)) · (.45 + .55 abs(sin(3.2t)))` |
| Level | 16 | 9 | 0 | 4 | on glass, the screen | a rule. One column of three is a mark, each fifth mark a long one, the rest .7 as high. They rise by quarters, from the middle to both ends alike: `i = abs(2q)`, `abs(sin(.25i - 6t)) · (.65 + .35 abs(sin(.1i + 2.3t)))` |
| Needle | 20 | 13 | 3 | 5.5 | on glass, the throat of the horn | each note bites at its front and fades behind it. They run on, and every two seconds the record jumps back: `k = q + floor(15t - 9 floor(t/2))`, `(1 or .4) · (.1 + .9 (1 - part of k/9 after the point)^1.4 · (.4 + .6 hash(2.7 floor(k/9))))` |
| Plug | 19 | 13 | 3 | 5.5 | on glass, the cup one speaks into | a call that rings, then nothing, from one end to the other: part of `.07q - 2.4t` after the point under .6: `.35 + .65 abs(sin(1.7q + 23t))`, else .04 |

`hash(k)` is the part after the point of `sin(12.9898k) · 43758.5453`.

## The moods

`d` is `i/half`, `h` the height from above. Upright waves cannot bend: there the weight moves along the wave.

| Mood | Moment | Wave |
|---|---|---|
| Calm | start | as above |
| Glad | win | ends rise by `bend · d²`, 1.1 as high, 1.15 as fast |
| Low | loss | ends hang by the same, .62 as high, .55 as fast. Pilot and hood: 5 and 3 pixels higher |
| Thinking | a plan | three humps at `d` = -.5, 0, .5, one after the other |
| Surprised | the base fell | opens into an O, `d` from -.46 to .46 |
| Worried | energy runs out | half as high, trembles as a whole, ends hang a little |
| Angry | a unit went dark | a V, its teeth 5 columns wide. Cap and hat: the V upside down, for there it sits low like a mouth |
| Alarm | the rival has almost enough | full swing, on and off 6.5 times a second |

The exact lines are in `WAVE` of `template.html`.

The picture shows the poses of the moods. Its waves are those of calm; the page shows them moving.

![the poses of all moods](look/moods.png)

![the poses of all moods, stories](look/moods-story.png)

## The voices

Made of tones and noise while they speak, one short sound for each letter: `say` in `template.html`. Vowels are louder. `SAY` has for each mood the pace, the height, whether a sentence rises or falls, and how loud. Measured: nothing clips. The owner approved them.

In the game a voice is notes in `shell/sounds`, at most 100 KB: a block in `crates/x/src/voices.rs`, a line in `VOICES` of `crates/game/src/sound.rs`, then `cargo x sounds`. The shells know no names.

| | Sound |
|---|---|
| Ring | glassy tones of one scale, with an echo |
| Siren | a horn that glides |
| Knight | iron blows, low |
| Pilot | a crackling radio, a click at the start and the end |
| Hood | a whisper with an echo |
| Lid | two flat tones, one for vowels, one for the rest. No rise and no fall |
| Cap | dry, through the nose. A stamp falls at each full stop |
| Ticket | needles on paper, the feed below them. A bell at the end |
| Harp | plucked strings of one scale, a run up or down with the mood |
| Hat | an old, low chest, a little unsteady |
| Kettle | water that boils, higher to the end of each sentence, and there a small whistle |
| Cage | chimes of thin wire, a breath in front of each, an echo |
| Lamp | the low hum of a mantle lamp. At each full stop the lens clicks on |
| Bellows | a stroke of air, and under it iron that rings low. At the end the hammer on the anvil |
| Level | taps, dry and at once over: glass for a vowel, wood for the rest |
| Needle | a short string out of a small horn, dust in the groove. Every 14 letters the same few notes again. After four words it skids |
| Plug | a call that rings in the receiver, two tones close together. A click at the start and the end: it is in, it is out |

## A new character

1. Where does the wave live? It is a part of the body, never stuck on. The best ones have no usual head.
2. Look at a real thing: a helm, a mask, a horn. Nothing made up.
3. Give it a file, `figures/<name>.mjs`: `yaw`, `pit`, `K` pixels to a unit, `CX`, `CY` the middle, `waves`, and `f(x, y, z, st)`, the solid. One unit is about half a head. Materials: 1 white shell, 2 glass, 3 dark cloth, 4 grey plate, 7 black, 8 lamp.
4. Look at it at the size of a phone, beside the city. In a window of 585 × 745 the sheet leaves only its upper 145 rows of 256 in sight: the wave stands there, all of it. No movement before the look is approved.
5. Then its poses in the same file, its wave in `crates/kit/src/character.rs`, its voice in `crates/x/src/voices.rs`. The scene `character-<name>` shows and plays all eight moods.

Night, shade, glacier and snow only. No colour of a side, no human face, no eyes. One wave is blue: that of the other Ring, for its light is all that tells it from ours.
