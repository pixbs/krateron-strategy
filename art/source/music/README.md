# The music

Seven songs and the sound of a win, made by code from tones and noise. No samples, so nothing to clear. All approved by the owner on 2026-12-28.

| Song | Where | Idea | Its own instrument |
|---|---|---|---|
| `orbit` | Title and map | No beat. Each note is a planet and comes back in its own time | wind |
| `thaw` | Tuff, home | A light walk, the tune first low, then lifted | stone |
| `cloak` | Obsidian, stealth keep | Hood on tiptoe, it swings. The tune of Thaw in disguise | a stopped string, a whisper |
| `routine` | Galena, saucer | A machine stuck in a round of four beats. It jams and runs down | press, valve, shears, a flat voice, a chute |
| `hold` | Amber, tether | Lift music, a bossa nova for people who wait | vibraphone, an office as the drum |
| `even` | Flint, white shell | All exact and symmetrical, but one note is late until she straightens it | harp |
| `welcome` | Granite, desert fortress | A parade that has gone on for a hundred years | an old low horn, a field drum |

## What holds them together

- D major or B minor, pure on D = 294 Hz: most sounds of the game are in it, so a tap is in key.
- The soft keys play in every song. Each race has one instrument that nobody else has.
- The first four notes of Thaw, B D A B, come back in every song but Even, where they would not be symmetrical.
- One pace: 107 beats a minute. Only Orbit has none.

## What the owner minds

Said while the songs were made. A new song keeps to it from the start.

| Said | So |
|---|---|
| "I don't like the background humming", "hum from High Note" | Nothing is held. Notes are struck and fade, high ones sooner than low ones. A small room, no echo |
| "the high pitch notes still hurts my ears" | No note above 441 Hz since Routine |
| "too many instruments at once" | Two most of the time, three, four once |
| "to prominent and annoying", then "barely audible" | A stroke lies about 8 dB below the band on a phone. A phone plays nothing below 250 Hz, so a drum needs a middle too |
| "feel more like noise" | A sound is known for what it is, or it is left out |
| "will be very visible that song has start and end" | No hole at the loop point |
| "more coherent update" | A change goes through the whole song, not through one part |

Low notes less than a fifth apart rub. Chords stay out of the way of the tune.

## Make one

Needs Python with numpy and scipy, and Blender for the last step.

| Command | Does |
|---|---|
| `python thaw.py out` | `out/thaw.wav`: about a minute. The same bytes each time |
| `python measure.py out/thaw.wav ...` | high notes, hum and the loop point of songs beside each other |
| `blender -b --factory-startup --python encode.py -- out/thaw.wav ../../../shell/music/thaw.mp3` | the file of the game |

- `instruments.py` has the instruments, `studio.py` the tape, the room and the mix, each song a file of its own.
- A song is a ring. Its MP3 holds one second more at both ends: a player loops from 1 second to 1 second plus the length of the song. Orbit is 126 seconds long, all others 144.
- `win.py` is the sketch of the win sound. The game makes its own in `crates/x/src/sounds.rs`.
