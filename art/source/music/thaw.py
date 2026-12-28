"""Thaw: a light song for the home planet. Two minutes and 24 seconds that go round.

Four beats a bar, 107 a minute, 64 bars. D major on the pure tuning of the game's sounds.
Nothing is held: each note is struck and fades. The step is 3, 3 and 2 half beats.

One song, three instruments, each with one sound and one height from start to end:
    keys, low      the bass, 110 to 196 Hz, one note at a time and nothing close to it
    keys, middle   the low voice of the theme, and the chords, 220 to 588 Hz
    stone          the walk, 184 to 441 Hz
    glass          the high voice of the theme, 330 to 735 Hz
The two voices are one tune, a third or a fourth apart: the keys tell it, the glass lifts it.

    python thaw.py <folder>       needs numpy and scipy
"""

import sys
from pathlib import Path

import numpy as np

from instruments import SR, glass, hz, keys, pan, stone
from studio import Tape, finish

STEP = 0.28125  # half a beat
CELL = 16 * STEP  # two bars, one chord
CELLS = 32
COUNT = int(CELLS * CELL * SR)
rng = np.random.default_rng(12)
tape = Tape(-1, CELLS * CELL + 10)

# Name: the bass, the two keys above it, never closer than a fifth, the four stones.
CHORDS = {
    "G": ("G3", ["B3", "F#4"], ["G3", "B3", "D4", "G4"]),
    "D": ("D3", ["A3", "F#4"], ["A3", "D4", "F#4", "A4"]),
    "Bm": ("B2", ["D4", "A4"], ["F#3", "B3", "D4", "F#4"]),
    "A": ("A2", ["C#4", "A4"], ["A3", "C#4", "E4", "A4"]),
    "F#": ("F#3", ["A3", "F#4"], ["F#3", "A3", "D4", "F#4"]),
}
VERSE = ["G", "D", "Bm", "A", "G", "F#", "A", "D"]
# For each chord: start and length of the notes in steps, the low voice, the high voice.
LONG = [(0, 3), (3, 3), (6, 2), (8, 6)]
THEME = [
    (LONG, ["G4", "B4", "F#4", "G4"], ["B4", "D5", "A4", "B4"]),
    (LONG, ["F#4", "D4", "C#4", "D4"], ["A4", "F#4", "E4", "F#4"]),
    (LONG, ["D4", "F#4", "A4", "B4"], ["F#4", "B4", "D5", "E5"]),
    (LONG, ["C#5", "A4", "F#4", "E4"], ["E5", "C#5", "B4", "A4"]),
    (LONG, ["G4", "A4", "B4", "D5"], ["B4", "D5", "E5", "F#5"]),
    (LONG, ["D5", "B4", "A4", "F#4"], ["F#5", "E5", "D5", "A4"]),
    ([(0, 3), (3, 3), (6, 2), (8, 4), (12, 4)], ["E4", "A4", "B4", "A4", "E4"], ["B4", "C#5", "E5", "C#5", "B4"]),
    ([(0, 9)], ["F#4"], ["D5"]),
]
# Step, which of the four stones, strength.
WALK = [(0, 0, 1.0), (3, 2, 0.8), (5, 1, 0.45), (6, 3, 0.75), (8, 2, 0.85), (11, 1, 0.7), (13, 2, 0.45), (14, 3, 0.7)]
FEW = [(0, 0, 1.0), (3, 2, 0.8), (6, 3, 0.75), (11, 1, 0.7), (14, 2, 0.6)]
# Under the keys, which lie at its own height, the stone waits for their long note and answers.
REPLY = [(0, 0, 0.8), (10, 1, 0.55), (11, 2, 0.7), (13, 1, 0.45), (14, 2, 0.65)]


def at(cell, step=0):
    return cell * CELL + step * STEP + rng.normal(0, 0.007)


def stones(cell, name, pattern, strength=0.75):
    for step, which, weight in pattern:
        freq = hz(CHORDS[name][2][which])
        sound = stone(rng, freq, 1.3 * strength * weight * rng.uniform(0.88, 1.08), 0.55)
        tape.put("stone", at(cell, step), pan(sound, float(np.clip(np.log2(freq / 300) * 0.8, -0.6, 0.6))))


def press(cell, step, note, long, strength, place=0.0):
    sound = keys(rng, hz(note), long * STEP, strength * rng.uniform(0.95, 1.04))
    tape.put("keys", at(cell, step), pan(sound, place))


def bass(cell, name, strength=0.5):
    press(cell, 0, CHORDS[name][0], 2.6, strength)
    press(cell, 11, CHORDS[name][0], 1.8, 0.7 * strength)


def low_voice(cell, line, strength=0.66):
    for (step, long), note in zip(line[0], line[1]):
        press(cell, step, note, long, strength * (0.94 + 0.01 * long), -0.12)


def high_voice(cell, line, strength=0.7):
    drops(cell, [(step, long, note) for (step, long), note in zip(line[0], line[2])], strength)


def drops(cell, notes, strength):
    for step, long, note in notes:
        sound = glass(rng, hz(note), long * STEP, strength * (0.88 + 0.02 * long) * rng.uniform(0.95, 1.04))
        tape.put("glass", at(cell, step), pan(sound, 0.2))


# 0 to 3. Stone alone, then the bass tells where it goes.
for cell, name in enumerate(VERSE[:4]):
    stones(cell, name, WALK)
    if cell > 1:
        bass(cell, name)
# 4 to 11. The keys tell the theme, the low voice.
for cell, name in enumerate(VERSE, 4):
    stones(cell, name, REPLY)
    bass(cell, name)
    low_voice(cell, THEME[cell - 4])
# 12 to 15. A clearing: the keys walk slowly through the chords, the first drops of glass fall and climb to the high voice.
FALL = [[(6, 4, "D5"), (11, 5, "B4")], [(6, 4, "A4"), (11, 5, "F#4")], [(6, 4, "B4"), (11, 5, "D5")], [(6, 3, "A4"), (9, 3, "B4"), (12, 4, "C#5")]]
for cell, (name, line) in enumerate(zip(["G", "F#", "G", "A"], FALL), 12):
    low, pair, _ = CHORDS[name]
    for step, note, hit in [(0, low, 0.5), (3, pair[0], 0.45), (8, pair[1], 0.5), (13, pair[0], 0.4)]:
        press(cell, step, note, 4, hit)
    drops(cell, line, 0.62)
# 16 to 23. The glass lifts the theme to the high voice, the stone walks again, the keys give the chords.
for cell, name in enumerate(VERSE, 16):
    stones(cell, name, WALK)
    bass(cell, name)
    for step in (4, 10):
        for note in CHORDS[name][1]:
            press(cell, step, note, 1.6, 0.36)
    high_voice(cell, THEME[cell - 16])
# 24 to 27. The end of the theme once more, without the chords.
for cell, name in enumerate(VERSE[4:], 24):
    stones(cell, name, WALK)
    bass(cell, name, 0.4)
    high_voice(cell, THEME[cell - 20], 0.6)
# 28 to 31. It thins out, and begins again.
for cell, name in enumerate(["G", "F#", "G", "A"], 28):
    stones(cell, name, FEW if cell < 30 else FEW[:4], 0.7)
    bass(cell, name, 0.45)

# How loud each one is while it plays, in LUFS, and how much of it goes into the room.
MIX = {"stone": (-22.7, 0.35), "keys": (-21.7, 0.35), "glass": (-22.0, 0.45)}


if __name__ == "__main__":
    finish(tape, COUNT, MIX, Path(sys.argv[1]) / "thaw")
