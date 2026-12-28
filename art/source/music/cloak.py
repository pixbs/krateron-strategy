"""Cloak: the music of Obsidian, the stealth keep. Two minutes and 24 seconds that go round.

Hood sneaks: a plucked string walks on tiptoe, stops, looks round and goes on. As fast as Thaw, but it swings.
B minor, which has the same notes as the D major of Thaw. So his tune can begin with the first four notes of Thaw:
the same tune in a cloak. Two instruments most of the time: the string, which is his alone, and the keys of Thaw.
Now and then a whisper, and one bar in which nobody moves.

    python cloak.py <folder>       needs numpy and scipy
"""

import sys
from pathlib import Path

import numpy as np

from instruments import SR, hush, hz, keys, pan, pluck
from studio import Tape, finish

TICK = 0.1875  # a third of a beat
CELL = 24 * TICK  # two bars, one chord
CELLS = 32
COUNT = int(CELLS * CELL * SR)
rng = np.random.default_rng(8)
tape = Tape(-1, CELLS * CELL + 10)

# Root, fifth and octave of the walk, and two keys, never closer than a fifth.
CHORDS = {
    "Bm": (["B2", "F#3", "B3"], ["D4", "A4"]),
    "G": (["G2", "D3", "G3"], ["B3", "F#4"]),
    "D": (["D3", "A3", "D4"], ["A3", "F#4"]),
    "A": (["A2", "E3", "A3"], ["C#4", "A4"]),
}
VERSE = ["Bm", "G", "D", "A", "Bm", "G", "A", "Bm"]
# Tick, length, note. The off beat falls on the last third: that is the swing.
TUNE = [
    [(2, 1, "B4"), (3, 3, "D5"), (6, 2, "A4"), (8, 5, "B4")],
    [(2, 1, "B4"), (3, 3, "D5"), (6, 2, "A4"), (8, 4, "G4"), (14, 1, "F#4"), (15, 3, "E4"), (18, 4, "D4")],
    [(2, 1, "F#4"), (3, 3, "A4"), (6, 2, "E4"), (8, 5, "F#4")],
    [(2, 1, "E4"), (3, 3, "A4"), (6, 2, "B4"), (8, 4, "C#5"), (14, 1, "B4"), (15, 4, "A4")],
    [(2, 1, "B4"), (3, 3, "D5"), (6, 2, "A4"), (8, 5, "B4"), (20, 1, "B4"), (21, 3, "C#5")],
    [(0, 4, "D5"), (5, 1, "B4"), (6, 2, "A4"), (8, 4, "B4"), (14, 1, "A4"), (15, 4, "F#4")],
    [(2, 1, "E4"), (3, 3, "A4"), (6, 2, "C#5"), (8, 4, "B4"), (14, 1, "A4"), (15, 4, "E4")],
    [(2, 1, "F#4"), (3, 3, "A4"), (6, 7, "B4")],
]
# Tick, which note of the walk, strength. On tiptoe: three steps, a skip, a step, and a stop.
SNEAK = [(0, 0, 1.0), (3, 1, 0.7), (6, 2, 0.8), (11, 1, 0.6), (12, 0, 0.9), (18, 1, 0.7), (23, 1, 0.5)]
CREEP = [(0, 0, 1.0), (3, 1, 0.7), (6, 2, 0.8), (12, 0, 0.8), (17, 1, 0.55), (18, 2, 0.7)]
STEPS = [(0, 0, 0.9), (6, 1, 0.7), (12, 2, 0.7)]


def at(cell, tick, loose=0.007):
    return cell * CELL + tick * TICK + rng.normal(0, loose)


def walk(cell, name, pattern, strength=0.8):
    for tick, which, weight in pattern:
        note = CHORDS[name][0][which]
        sound = pluck(rng, hz(note), strength * weight * rng.uniform(0.92, 1.06))
        tape.put("string", at(cell, tick), pan(sound, (-0.12, 0.05, 0.18)[which]))


def tune(cell, line, strength=0.64):
    for tick, long, note in line:
        sound = keys(rng, hz(note), long * TICK, strength * (0.92 + 0.02 * long) * rng.uniform(0.95, 1.04))
        tape.put("keys", at(cell, tick), pan(sound, 0.1))


def answer(cell, line, strength=0.62):
    """The string takes the tune over, further to the side, as if from behind a rock."""
    for tick, _, note in line:
        tape.put("string", at(cell, tick), pan(pluck(rng, hz(note), strength * rng.uniform(0.94, 1.05)), 0.45))


def chords(cell, name, ticks, strength=0.36):
    for tick in ticks:
        for note in CHORDS[name][1]:
            tape.put("keys", at(cell, tick), pan(keys(rng, hz(note), 2 * TICK, strength), -0.15))


def whisper(cell, ticks, place=0.5):
    for tick, long in ticks:
        tape.put("whisper", at(cell, tick), pan(hush(rng, long * TICK, rng.uniform(0.8, 1)), place))


BRUSH = [(3, 0.6), (9, 0.7), (15, 0.6), (21, 0.7)]
PSST = [(8, 0.5), (9, 1.6)]

# 0 to 3. Somebody comes, on tiptoe.
for cell, name in enumerate(["Bm", "Bm", "G", "A"]):
    walk(cell, name, CREEP if cell % 2 == 0 else SNEAK)
whisper(1, [(20, 0.5), (21, 1.6)], -0.5)
# 4 to 11. The tune in its cloak.
for cell, name in enumerate(VERSE, 4):
    walk(cell, name, SNEAK if cell % 2 == 0 else CREEP, 0.72)
    tune(cell, TUNE[cell - 4])
# 12 to 15. Look normal: he stops, listens, steps on. In the last bar nobody moves.
for cell, name in enumerate(["G", "D", "G", "A"], 12):
    walk(cell, name, STEPS if cell < 15 else STEPS[:1], 0.7)
    if cell < 15:
        chords(cell, name, (17, 21), 0.42)
whisper(15, [(14, 0.5), (15, 1.6)], 0.5)
# 16 to 23. Two who sneak: the keys begin each line, the string ends it from behind a rock.
for cell, name in enumerate(VERSE, 16):
    walk(cell, name, CREEP, 0.75)
    line = TUNE[cell - 16]
    tune(cell, [note for note in line if note[0] < 8])
    answer(cell, [note for note in line if note[0] >= 8])
    whisper(cell, BRUSH)
# 24 to 27. Out into the light for a moment, in D major.
OPEN = [
    [(0, 5, "F#4"), (6, 2, "A4"), (8, 6, "B4"), (15, 4, "A4")], [(0, 5, "D5"), (6, 2, "B4"), (8, 6, "A4"), (15, 4, "B4")],
    [(0, 5, "A4"), (6, 2, "F#4"), (8, 6, "E4"), (15, 4, "F#4")], [(0, 5, "E4"), (6, 2, "A4"), (8, 6, "C#5"), (15, 4, "A4")],
]  # fmt: skip
for cell, name in enumerate(["D", "G", "D", "A"], 24):
    walk(cell, name, SNEAK, 0.8)
    tune(cell, OPEN[cell - 24])
    whisper(cell, BRUSH)
# 28 to 31. He slips away.
for cell, name in enumerate(["Bm", "G", "Bm", "A"], 28):
    walk(cell, name, CREEP if cell < 30 else STEPS, 0.7)
tune(28, TUNE[0], 0.55)

MIX = {"string": (-21.0, 0.35), "keys": (-22.0, 0.35), "whisper": (-39.0, 0.5)}

if __name__ == "__main__":
    finish(tape, COUNT, MIX, Path(sys.argv[1]) / "cloak")
