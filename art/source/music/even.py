"""Even: the music of Flint, the white shell. Two minutes and 24 seconds that go round.

One line rules all, and the rest follows it at even distances. So: 8 steps a bar, 8 bars a round, 8 rounds. All notes are equally long,
equally strong and exactly in time. Every bar is an arch that is the same forwards and backwards, so are the chords of a round,
and so is the order of the rounds. The second harp is the mirror image of the first: where one goes up, the other goes down.
Only one note is crooked: the top of the fifth bar comes too late and stands too far to the right, in every round. In the middle
the Lady cannot bear it any more. She stops, measures, tries it again, a little to the left, more, stop. After that it is perfect,
until the song begins again. No note lies above 441 Hz.

    python even.py <folder>       needs numpy and scipy
"""

import sys
from pathlib import Path

import numpy as np

from instruments import SR, clack, harp, hz, keys, pan
from studio import Tape, finish

STEP = 0.28125  # half a beat, as in Thaw
BAR, ROUND = 8, 64  # steps
COUNT = int(8 * ROUND * STEP * SR)
tape = Tape(-1, 8 * ROUND * STEP + 10)

# The five notes of an arch from its foot to its top, and the bass.
CHORDS = {
    "D": (["D3", "A3", "D4", "F#4", "A4"], "D3"), "A": (["E3", "A3", "C#4", "E4", "A4"], "A2"), "Bm": (["B2", "F#3", "B3", "D4", "F#4"], "B2"),
    "F#m": (["C#3", "F#3", "A3", "C#4", "F#4"], "F#2"), "G": (["D3", "G3", "B3", "D4", "G4"], "G2"),
}  # fmt: skip
HALF = ["D", "A", "Bm", "F#m", "G"]
CHAIN = HALF + HALF[-2:0:-1]  # there and back
ARCH = [0, 1, 2, 3, 4, 3, 2, 1]
SONG = [("F#4", "A4"), ("E4", "C#4"), ("D4", "B3"), ("C#4", "A3"), ("B3", "D4")]
SONG = SONG + SONG[-2:0:-1]
# The crooked note: bar and step in the round, how late in seconds, how far to the right.
CROOKED, LATE, ASIDE = (4, 4), 0.115, 0.75


def string(step, note, place, strength=0.6, late=0.0):
    # No chance in it: the same hand each time, and it lifts a moment before the next note, so that no two run into each other.
    tape.put("harp", step * STEP + late, pan(harp(np.random.default_rng(0), hz(note), 0.62 * STEP, strength, 0.03), place))


def key(step, note, long, strength):
    tape.put("keys", step * STEP, pan(keys(np.random.default_rng(0), hz(note), long * STEP, strength), 0))


def tick(step, right=False, strength=0.5):
    tape.put("ruler", step * STEP, pan(clack(220 if right else 247, strength * (1.2 if right else 1)), 0.5 if right else -0.5))


def around(number, mirror=False, song=False, bass=True, ruler=False, crooked=False):
    """One round. Alone the harp stands in the middle, with its mirror image each has its own side."""
    for bar, name in enumerate(CHAIN):
        tones, low = CHORDS[name]
        first = number * ROUND + bar * BAR
        for step, height in enumerate(ARCH):
            off = crooked and (bar, step) == CROOKED
            string(first + step, tones[height], ASIDE if off else -0.4 if mirror else 0, 0.72 if off else 0.6, LATE if off else 0)
            if mirror:
                string(first + step, tones[4 - height], 0.4, 0.5)
        if bass:
            key(first, low, 4, 0.52)
        if song:
            for half, note in enumerate(SONG[bar]):
                key(first + 4 * half, note, 3.0, 0.56)
        if ruler:
            tick(first)
            tick(first + 4, right=True)


# The rounds, there and back: 0 1 2 3 (4) 3 2 1. The first half has the crooked note, the second is as it should be.
around(0, bass=False, crooked=True)
around(1, song=True, crooked=True)
around(2, mirror=True, ruler=True, crooked=True)
around(3, mirror=True, song=True, ruler=True, crooked=True)

# The middle. Up to the crooked note, and stop. Three taps to measure. Again, and it is a little better. Again.
tones, low = CHORDS["G"]
middle = 4 * ROUND
for number, (late, aside) in enumerate(((LATE, ASIDE), (0.06, 0.4), (0.025, 0.15), (0, 0))):
    first = middle + number * 12
    for step in range(4):
        string(first + step, tones[step], 0)
    string(first + 4, tones[4], aside, 0.72 if late else 0.6, late)
    if late:
        for tap in (7, 8, 9):
            tick(first + tap, right=tap == 8, strength=0.55)
# Stop. That is it. The whole arch once more, only to look at it, then twice, to be sure.
key(middle + 41, "G2", 5, 0.5)
key(middle + 41, "G4", 5, 0.5)
for bar, name in ((6, "Bm"), (7, "A")):
    for step, height in enumerate(ARCH):
        string(middle + bar * BAR + step, CHORDS[name][0][height], 0)
    key(middle + bar * BAR, CHORDS[name][1], 4, 0.5)

around(5, mirror=True, song=True, ruler=True)
around(6, mirror=True, ruler=True)
around(7, song=True)

MIX = {"harp": (-20.5, 0.3), "keys": (-22.0, 0.3), "ruler": (-36.5, 0.35)}

if __name__ == "__main__":
    finish(tape, COUNT, MIX, Path(sys.argv[1]) / "even", bright=0)
