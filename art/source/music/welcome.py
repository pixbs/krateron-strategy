"""Welcome: the music of Granite, the desert fortress. Two minutes and 24 seconds that go round.

"We have built walls for a hundred years. Nobody has ever come. Would you attack us, please?" So the commander has a march,
rehearsed for a hundred years: an old low horn, a drum, and the keys of Thaw. While it goes on he calls over the desert, and nobody answers.
Then somebody comes: the stone of Thaw knocks at the wall, and he is delighted. Hood, the string of Cloak, takes the back door. Is that allowed?
It is the best day in a hundred years. Please come back tomorrow. The march begins with the first four notes of Thaw, an octave lower.
No note lies above 441 Hz.

    python welcome.py <folder>       needs numpy and scipy
"""

import sys
from pathlib import Path

import numpy as np

from instruments import SR, dull, horn, hz, keys, pan, pluck, skin, stone
from studio import Tape, finish

STEP = 0.28125  # half a beat, as in Thaw
BAR, BARS = 8, 64
COUNT = int(BARS * BAR * STEP * SR)
rng = np.random.default_rng(19)
tape = Tape(-1, BARS * BAR * STEP + 10)

# Bass on one and three, two notes on two and four.
CHORDS = {"G": ("G2", "D3", ["G3", "D4"]), "D": ("D3", "A2", ["A3", "F#4"]), "A": ("A2", "E3", ["E3", "C#4"]), "Bm": ("B2", "F#3", ["F#3", "D4"])}
MARCH = ["G", "D", "G", "A", "D", "Bm", "A", "D"]
# For each bar: step, length, note.
PARADE = [
    [(0, 2, "B3"), (2, 1.5, "D4"), (3.5, 0.5, "A3"), (4, 3, "B3")], [(0, 2, "A3"), (2, 2, "D4"), (4, 3, "F#4")],
    [(0, 2, "B3"), (2, 1.5, "D4"), (3.5, 0.5, "A3"), (4, 3, "B3")], [(0, 1.5, "E4"), (1.5, 0.5, "D4"), (2, 2, "C#4"), (4, 3, "A3")],
    [(0, 1, "A3"), (1, 1, "D4"), (2, 2, "F#4"), (4, 3, "D4")], [(0, 1, "D4"), (1, 1, "C#4"), (2, 2, "B3"), (4, 3, "F#3")],
    [(0, 1.5, "A3"), (1.5, 0.5, "B3"), (2, 2, "C#4"), (4, 2, "E4"), (6, 1, "C#4")], [(0, 3, "D4")],
]  # fmt: skip
OLD_DAYS = ["D", "G", "D", "A", "Bm", "G", "A", "D"]
MEMORY = [
    [(0, 3, "F#4"), (3, 1, "E4"), (4, 3, "D4")], [(0, 2, "B3"), (2, 2, "D4"), (4, 3, "G4")], [(0, 3, "F#4"), (3, 1, "D4"), (4, 3, "A4")],
    [(0, 2, "G4"), (2, 2, "E4"), (4, 3, "C#4")], [(0, 3, "D4"), (3, 1, "E4"), (4, 3, "F#4")], [(0, 2, "G4"), (2, 2, "F#4"), (4, 3, "D4")],
    [(0, 2, "E4"), (2, 2, "C#4"), (4, 2, "B3"), (6, 1, "C#4")], [(0, 5, "D4")],
]  # fmt: skip
CALL = [(0, 1, "A3"), (1, 1, "D4"), (2, 3, "F#4")]


def at(bar, step=0.0, loose=0.01):
    return (bar * BAR + step) * STEP + rng.normal(0, loose)


def blow(bar, line, strength=0.62, place=-0.1):
    for step, long, note in line:
        # Short notes are short, long ones end before the next: he needs his breath.
        sound = horn(rng, hz(note), long * STEP * (0.7 if long < 2 else 0.82), strength * (0.9 + 0.04 * long) * rng.uniform(0.94, 1.05))
        tape.put("horn", at(bar, step), pan(sound, place))


def press(bar, step, note, long, strength, place=0.1):
    tape.put("keys", at(bar, step, 0.006), pan(keys(rng, hz(note), long * STEP, strength), place))


def play(bar, line, strength=0.6):
    for step, long, note in line:
        press(bar, step, note, long, strength)


def band(bar, name, strength=1.0):
    root, fifth, pair = CHORDS[name]
    press(bar, 0, root, 1.4, 0.54 * strength, 0)
    press(bar, 4, fifth, 1.4, 0.46 * strength, 0)
    for step in (2, 6):
        for note in pair:
            press(bar, step, note, 0.8, 0.36 * strength, 0.25)


def beat(bar, strength=1.0, steps=((0, True, 1.0), (2, False, 0.7), (4, True, 0.8), (6, False, 0.7), (7, False, 0.5))):
    for step, low, hit in steps:
        tape.put("drum", at(bar, step, 0.006), skin(low, 0.6 * strength * hit * rng.uniform(0.92, 1.06)))


def roll(bar, first=4.0, last=8.0, strength=0.5):
    strokes = int((last - first) * 3)
    for number in range(strokes):
        tape.put("drum", at(bar, first + number / 3, 0.004), skin(False, strength * (0.25 + 0.75 * number / strokes)))


def knock(bar, step, note="D3", strength=0.9, place=0.35):
    sound = dull(stone(rng, hz(note), 1.3 * strength, 0.32), 1_300)
    tape.put("stone", at(bar, step, 0.004), pan(sound, place))


# The march never stops, so that nobody hears where the song begins again: bass, drum or knocks in every bar, and the last bars
# lead into the first as into any other verse.

# 0 to 7. The parade, as every morning for a hundred years.
for bar, name in enumerate(MARCH):
    band(bar, name)
    beat(bar)
    blow(bar, PARADE[bar])
# 8 to 15. The old days, on the keys.
for bar, name in enumerate(OLD_DAYS, 8):
    band(bar, name, 0.9)
    play(bar, MEMORY[bar - 8])
    beat(bar, 0.85, ((0, True, 1.0), (4, True, 0.7), (6, False, 0.6)))
# 16 to 23. While they march he calls over the desert, and listens. Nobody. Again. Nobody.
for bar, name in enumerate(["G", "D", "G", "D", "Bm", "A", "G", "A"], 16):
    band(bar, name, 0.95)
    beat(bar, 0.9)
blow(17, CALL, 0.62)
blow(19, [(4, 1, "A3"), (5, 1, "D4"), (6, 1.8, "F#4")], 0.5, 0.5)
blow(21, [(0, 1, "A3"), (1, 1, "C#4"), (2, 3, "E4")], 0.66)
roll(23)
# 24 to 31. Somebody knocks at the wall! Wonderful. Write that down. Could you do it again?
for bar, name in enumerate(["D", "D", "G", "G", "A", "A", "D", "D"], 24):
    root, fifth, _ = CHORDS[name]
    if bar % 2 == 0:
        for step in (0, 3, 4) if bar < 30 else (0, 1, 2, 3, 4):
            knock(bar, step, fifth if step in (2, 3) and bar < 30 else "D3" if name != "A" else "A2")
        beat(bar, 0.8, ((2, False, 0.7), (6, False, 0.8), (7, False, 0.6)))
    else:
        blow(bar, {"D": [(0, 1, "D4"), (1, 1, "D4"), (2, 2.5, "F#4")], "G": [(0, 1, "B3"), (1, 1, "B3"), (2, 2.5, "D4")], "A": [(0, 1, "C#4"), (1, 1, "C#4"), (2, 2.5, "E4")]}[name])
        beat(bar, 0.9)
    press(bar, 0, root, 1.4, 0.5, 0)
    press(bar, 4, fifth, 1.4, 0.44, 0)
# 32 to 39. Nobody looks at the back door. On tiptoe, with a swing, while the drum goes on far away. Is that allowed?
TICK = 2 / 3 * STEP
WAYS = [("B2", "F#3", "B3"), ("G2", "D3", "G3"), ("B2", "F#3", "B3"), ("A2", "E3", "A3")]
for number, low in enumerate(WAYS):
    first = (32 + 2 * number) * BAR * STEP
    for tick, which, hit in ((0, 0, 1.0), (3, 1, 0.7), (6, 2, 0.8), (11, 1, 0.6), (12, 0, 0.9), (18, 1, 0.7), (23, 1, 0.5)):
        tape.put("string", first + tick * TICK + rng.normal(0, 0.006), pan(pluck(rng, hz(low[which]), 0.8 * hit), 0.6 - 0.35 * number))
    for bar in (32 + 2 * number, 33 + 2 * number):
        beat(bar, 0.6, ((0, True, 1.0), (4, True, 0.7)))
blow(35, [(4, 1, "A3"), (5, 2.5, "D4")], 0.5)
blow(38, [(4, 1, "A3"), (5, 1, "B3"), (6, 1, "C#4"), (7, 2.6, "E4")], 0.58)
roll(39, strength=0.6)
# 40 to 47. The heart. He opens the gate himself: everything he has, and the stone walks in step.
for bar, name in enumerate(MARCH, 40):
    band(bar, name, 1.05)
    beat(bar, 1.0, ((2, False, 0.7), (6, False, 0.7), (7, False, 0.5)))
    knock(bar, 0, {"G": "D3", "D": "D3", "A": "A2", "Bm": "F#3"}[name], 0.8, 0.2)
    knock(bar, 4, {"G": "G3", "D": "A3", "A": "E3", "Bm": "F#3"}[name], 0.6, 0.35)
    blow(bar, PARADE[bar - 40], 0.68)
# 48 to 55. The best day in a hundred years: the keys tell it, the horn agrees at the end of each line.
AGREES = {49: [(4, 1, "B3"), (5, 1, "B3"), (6, 1.5, "D4")], 51: [(4, 1, "A3"), (5, 1, "A3"), (6, 1.5, "C#4")], 53: [(4, 1, "B3"), (5, 1, "B3"), (6, 1.5, "G3")]}
for bar, name in enumerate(OLD_DAYS, 48):
    band(bar, name)
    beat(bar)
    play(bar, MEMORY[bar - 48], 0.64)
    if bar in AGREES:
        blow(bar, AGREES[bar], 0.5, -0.4)
# 56 to 63. Please come back tomorrow. The keys have the parade now, the horn only joins the last words, and tomorrow is the first bar.
for bar, name in enumerate([*MARCH[:7], "A"], 56):
    band(bar, name)
    beat(bar)
    play(bar, PARADE[bar - 56] if bar < 63 else [(0, 2, "C#4"), (2, 2, "E4")], 0.6)
for bar, line in ((57, [(4, 3, "D4")]), (59, [(4, 1, "A3"), (5, 1, "A3"), (6, 1.5, "C#4")]), (61, [(4, 3, "B3")]), (63, [(4, 1, "A3"), (5, 1, "B3"), (6, 1.7, "C#4")])):
    blow(bar, line, 0.52)

MIX = {"horn": (-20.5, 0.4), "keys": (-22.0, 0.35), "drum": (-32.0, 0.4), "stone": (-27.0, 0.4), "string": (-21.5, 0.35)}

if __name__ == "__main__":
    finish(tape, COUNT, MIX, Path(sys.argv[1]) / "welcome", bright=0)
