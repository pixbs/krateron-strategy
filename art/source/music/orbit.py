"""Orbit: the music of the menu, of the title and the map. Two minutes and six seconds that go round.

No beat. Each note is a planet: it comes back in its own time, some 9 times in the song, some 15 times,
so no two moments are alike until all of them meet again at the start. D major on the pure tuning of the game's sounds.
Three instruments: the keys and the glass of Thaw, softer, and a breath of air that swells and is gone again.
Twice the glass says the first four notes of Thaw. The stone is missing: it enters when a match begins.

    python orbit.py <folder>       needs numpy and scipy
"""

import sys
from pathlib import Path

import numpy as np

from instruments import SR, breath, glass, hz, keys, pan
from studio import Tape, finish

LONG = 126.0
COUNT = int(LONG * SR)
rng = np.random.default_rng(3)
tape = Tape(-1, LONG + 14)

# The slowest orbit: nine low notes, each with the air above it.
SUNS = [
    ("D3", ["A3", "D4", "F#4"]), ("D3", ["A3", "E4", "F#4"]), ("G3", ["B3", "D4", "F#4"]),
    ("B2", ["B3", "D4", "F#4"]), ("G3", ["B3", "D4", "A4"]), ("D3", ["A3", "D4", "F#4"]),
    ("G3", ["B3", "D4", "F#4"]), ("A2", ["A3", "E4", "A4"]), ("A2", ["A3", "E4", "B4"]),
]  # fmt: skip
# Instrument, note, how often it comes, strength. All of them are the five steps a player claims land with.
PLANETS = [
    ("keys", "A3", 11, 0.5), ("keys", "D4", 13, 0.55), ("keys", "F#4", 15, 0.55), ("keys", "A4", 14, 0.5),
    ("keys", "B4", 10, 0.45), ("keys", "E4", 9, 0.45), ("glass", "D5", 9, 0.5), ("glass", "A4", 11, 0.5),
]  # fmt: skip
QUOTE = [(0, 1.6, "B4"), (1.7, 1.6, "D5"), (3.4, 1.4, "A4"), (4.9, 2.4, "B4")]
QUOTES = [33.5, 92.0]


def orbits():
    """Where each planet starts: of 4000 skies the one in which the notes lie most evenly, neither together nor far apart."""
    fixed = [start + step for start in QUOTES for step, *_ in QUOTE] + [LONG / len(SUNS) * sun for sun in range(len(SUNS))]
    best = None
    for _ in range(4_000):
        starts = [rng.uniform(0, LONG / often) for _, _, often, _ in PLANETS]
        times = np.sort(fixed + [start + LONG / often * turn for start, (_, _, often, _) in zip(starts, PLANETS) for turn in range(often)])
        gaps = np.diff(np.append(times, times[0] + LONG))
        fault = 3 * np.maximum(0.45 - gaps, 0).sum() + np.maximum(gaps - 2.2, 0).sum() + 2 * np.maximum(gaps - 3, 0).sum()
        if best is None or fault < best[0]:
            best = (fault, starts)
    return best[1]


def play(what, note, seconds, strength, place):
    if what == "keys":
        sound = keys(rng, hz(note), 2.2, strength, 0.05, 1.05)
    else:
        sound = glass(rng, hz(note), 1.6, strength)
    tape.put(what, seconds, pan(sound, place))


for sun, (low, air) in enumerate(SUNS):
    start = LONG / len(SUNS) * sun
    tape.put("keys", start, pan(keys(rng, hz(low), 2.0, 0.5, 0.06), 0))
    for index, note in enumerate(air):
        # Four seconds up, five down, and then there is silence for a while.
        tape.put("air", start + 0.3 + 0.7 * index, (1, 0.8, 0.6)[index] * breath(rng, hz(note), 9.2, 4.0, 5.0))
for (what, note, often, strength), first in zip(PLANETS, orbits()):
    for turn in range(often):
        # It goes from side to side, and is a little nearer or farther each time.
        angle = 2 * np.pi * turn / often
        play(what, note, first + LONG / often * turn, strength * (0.85 + 0.2 * np.cos(2 * angle)), 0.55 * np.sin(angle))
for start in QUOTES:
    for step, long, note in QUOTE:
        tape.put("glass", start + step, pan(glass(rng, hz(note), long, 0.55), 0.1))

MIX = {"keys": (-22.0, 0.45), "glass": (-25.5, 0.5), "air": (-30.0, 0.2)}

if __name__ == "__main__":
    # A menu is quieter than a match.
    finish(tape, COUNT, MIX, Path(sys.argv[1]) / "orbit", -21)
