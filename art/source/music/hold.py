"""Hold: the music of Amber, the tether. Two minutes and 24 seconds that go round.

A line to the sky is a lift, and a lift has music. So has a counter where you wait: "You are number 9,214."
A bossa nova that has time. The keys play bass and chords, the vibraphone the tune and the call for the next number,
and the office is the drum: a rubber stamp and a finger on the desk, low and wide, and now and then somebody turns a page. The tune begins with the first four notes of Thaw, an octave lower.
In the middle it turns out to be the wrong form, and all begins again at counter 1. No tone lies above 441 Hz.

    python hold.py <folder>       needs numpy and scipy
"""

import sys
from pathlib import Path

import numpy as np

from instruments import SR, desk, hz, keys, page, pan, seal, vibes
from studio import Tape, finish

STEP = 0.28125  # half a beat, as in Thaw
CELL = 16  # steps: two bars
CELLS = 32
COUNT = int(CELLS * CELL * STEP * SR)
rng = np.random.default_rng(9)
tape = Tape(-1, CELLS * CELL * STEP + 10)

# Name: root and fifth for the bass, two notes above them, a fourth apart or more and never right beside the tune.
CHORDS = {
    "D": ("D3", "A2", ["F#3", "C#4"]), "D6": ("D3", "A2", ["B3", "F#4"]), "Em": ("E3", "B2", ["G3", "D4"]), "A": ("A2", "E3", ["C#4", "G4"]),
    "Bm": ("B2", "F#3", ["D4", "A4"]), "G": ("G2", "D3", ["B3", "F#4"]),
}  # fmt: skip
VERSE = [("D6", "D6"), ("Em", "A"), ("D6", "Bm"), ("Em", "A"), ("G", "G"), ("D6", "Bm"), ("Em", "A"), ("D6", "D6")]
# Step, length, note.
TUNE = [
    [(0, 3, "B3"), (3, 3, "D4"), (6, 2, "A3"), (8, 5, "B3"), (14, 1, "D4"), (15, 1, "E4")],
    [(0, 3, "F#4"), (3, 3, "G4"), (6, 2, "F#4"), (8, 3, "E4"), (11, 4, "C#4")],
    [(0, 3, "B3"), (3, 3, "D4"), (6, 2, "A3"), (8, 5, "F#4"), (13, 3, "D4")],
    [(0, 3, "G4"), (3, 3, "F#4"), (6, 2, "E4"), (8, 3, "C#4"), (11, 4, "E4")],
    [(1, 2, "D4"), (3, 3, "F#4"), (6, 2, "D4"), (8, 5, "A4"), (13, 3, "F#4")],
    [(0, 3, "A4"), (3, 3, "F#4"), (6, 2, "D4"), (8, 6, "B3")],
    [(0, 3, "D4"), (3, 3, "E4"), (6, 2, "G4"), (8, 3, "E4"), (11, 4, "C#4")],
    [(0, 6, "D4")],
]


def at(cell, step, loose=0.008):
    return (cell * CELL + step) * STEP + rng.normal(0, loose)


def press(cell, step, note, long, strength, place=-0.1):
    sound = keys(rng, hz(note), long * STEP, strength * rng.uniform(0.94, 1.05))
    tape.put("keys", at(cell, step), pan(sound, place))


def band(cell, pair, strength=1.0, chords=True):
    """Two bars of bossa nova. Bass: long, short, long, short. Chords: 3 and 3 and 4 and 3 and 3."""
    for bar, name in enumerate(pair):
        root, fifth, _ = CHORDS[name]
        for step, note, long, hit in ((0, root, 2.6, 0.55), (3, fifth, 0.9, 0.36), (4, fifth, 2.6, 0.5), (7, root, 0.9, 0.34)):
            press(cell, 8 * bar + step, note, long, strength * hit, 0)
    if chords:
        for step, long in ((0, 1), (3, 1), (6, 1.4), (10, 1), (13, 1.4)):
            for note in CHORDS[pair[step // 8]][2]:
                press(cell, step, note, long, 0.36 * strength)


def lean(sound, place):
    """Moves a wide sound a little to one side."""
    return sound * np.array([[1 - 0.5 * place], [1 + 0.5 * place]])


def office(cell, strength=1.0, pen=True, stamp=False):
    """Behind the band, but heard: a finger on the desk three times in two bars, and one page is turned, once to the right and once to the left."""
    turn(cell, 8, 1 if cell % 2 else -1, strength)
    if pen:
        for step, place in ((3, -0.8), (6, 0.8), (13, -0.4)):
            tape.put("desk", at(cell, step), lean(desk(0.4 * strength), place))
    if stamp:
        mark(cell, 14)


def turn(cell, step, way, strength=1.0):
    # The page falls flat on the step: it is lifted 0.37 seconds before.
    tape.put("paper", at(cell, step, 0.01) - 0.37, page(rng, way, strength * rng.uniform(0.85, 1.1)))


def mark(cell, step, strength=0.75, place=0.2):
    # The form is hit on the step, the ink just before.
    tape.put("stamp", at(cell, step, 0) - 0.14, lean(seal(strength), place))


def tune(cell, line, strength=0.62):
    for step, long, note in line:
        tape.put("vibes", at(cell, step, 0.012), vibes(rng, hz(note), long * STEP * 0.95, strength * (0.92 + 0.02 * long)))


def next_number(cell, step=8, strength=0.6):
    """Bing, bong, bong."""
    tune(cell, [(step, 2, "A4"), (step + 2, 2, "F#4"), (step + 4, 4, "D4")], strength)


WAIT = [("D6", "D"), ("Em", "A"), ("D6", "D"), ("Em", "A")]

# 0 to 3. Please wait here.
next_number(0, 0)
for cell, pair in enumerate(WAIT):
    band(cell, pair, 0.95)
    office(cell, pen=cell > 1, stamp=cell == 3)
# 4 to 11. The music for it.
for cell, pair in enumerate(VERSE, 4):
    band(cell, pair)
    office(cell, stamp=cell % 4 == 3)
    tune(cell, TUNE[cell - 4])
next_number(11)
# 12 to 15. Counter 1 only stamps what counter 2 has stamped, and the other way round.
ONE, TWO = [(0, 2, "D4"), (2, 1, "F#4"), (3, 2, "A4")], [(8, 2, "A3"), (10, 1, "D4"), (11, 2, "F#4")]
for cell, pair in enumerate([("G", "G"), ("D", "D"), ("G", "G"), ("Em", "A")], 12):
    band(cell, pair, 0.8, chords=False)
    # The form goes from counter 1 to counter 2.
    turn(cell, 10, 1, 0.9)
    for (step, long, note), side in [(word, -0.55) for word in ONE] + [(word, 0.55) for word in TWO]:
        if cell < 15:
            note = {"D4": "B3", "A3": "B3", "F#4": "D4", "A4": "G4"}[note] if pair[0] == "G" else note
            tape.put("vibes", at(cell, step), vibes(rng, hz(note), long * STEP, 0.55) * np.array([[1 - side], [1 + side]]))
    mark(cell, 6, 0.6, -0.9)
    mark(cell, 14, 0.6, 0.9)
# 16 to 20. The tune again, from the top. Then: oh, this is the wrong form.
for cell, pair in enumerate(VERSE[:4], 16):
    band(cell, pair)
    office(cell, stamp=cell == 19)
    tune(cell, TUNE[cell - 16])
press(20, 0, "G2", 5, 0.55, 0)
for note in ("B3", "F#4"):
    press(20, 0, note, 5, 0.42)
mark(20, 6, 0.9)
next_number(20, 10)
# 21 to 28. So back to counter 1, and this time to the end.
for cell, pair in enumerate(VERSE, 21):
    band(cell, pair)
    office(cell, stamp=cell in (24, 28))
    tune(cell, TUNE[cell - 21])
# 29 to 31. The gate is open. Until there is another form.
for cell, pair in enumerate([("G", "G"), ("D6", "D"), ("Em", "A")], 29):
    band(cell, pair, 0.95 - 0.07 * (cell - 29))
    office(cell, 0.9, pen=cell < 31)

MIX = {"keys": (-21.0, 0.35), "vibes": (-21.5, 0.4), "desk": (-34.0, 0.4), "stamp": (-29.0, 0.4), "paper": (-36.0, 0.5)}

if __name__ == "__main__":
    finish(tape, COUNT, MIX, Path(sys.argv[1]) / "hold", bright=1)
