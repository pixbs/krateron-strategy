"""Routine: the music of Galena, the saucer. Two minutes and 24 seconds that go round.

Machines without a mind, stuck in a loop: "Plant. Water. Harvest. Store is full. Throw away. Plant."
Each word is a part of the machine, and one round of them lasts four beats: a press, a valve, two shears, a flat voice, a chute.
Every round is the same to the last sample. Then it jams and says one word again and again, runs down, and starts as if nothing was.
The keys only give the harmony, as evenly as the machine. No note lies above 440 Hz: the ear has rest from high tones here.

    python routine.py <folder>       needs numpy and scipy
"""

import sys
from pathlib import Path

import numpy as np

from instruments import SR, clack, hz, keys, pan, pour, speak, stamp
from studio import Tape, finish

TICK = 0.140625  # a quarter of a beat, the beat is that of Thaw
ROUND = 16  # ticks: the machine says all its words once
ROUNDS = 64
COUNT = int(ROUNDS * ROUND * TICK * SR)
tape = Tape(-1, ROUNDS * ROUND * TICK + 10)

# The words: tick, what is heard, where it stands.
PLANT = [(0, lambda: stamp(1.0), -0.1)]
WATER = [(2, lambda: 0.55 * pour(0.3), 0.35)]
HARVEST = [(5, lambda: clack(330, 0.5), -0.4), (6, lambda: clack(392, 0.62), -0.4)]
FULL = [(8, lambda: stamp(0.62), -0.1)]
THROW = [(13, lambda: clack(392, 0.42), 0.4), (14, lambda: clack(294, 0.46), 0.48), (15, lambda: clack(220, 0.5), 0.56)]
MACHINE = PLANT + WATER + HARVEST + FULL + THROW
# "Store is full": two flat tones. Tick, note, length in ticks.
VOICE = [(8, "D3", 1), (9, "D3", 1), (10, "A3", 2)]

CHORDS = {"G": ("G2", ["B3", "F#4"]), "D": ("D3", ["A3", "F#4"]), "Bm": ("B2", ["D4", "A4"]), "A": ("A2", ["C#4", "A4"])}


def put(stem, tick, sound, place=0.0):
    tape.put(stem, tick * TICK, pan(sound, place))


def machine(number, parts=MACHINE, strength=1.0, shift=0, only=range(16), away=0.0):
    for tick, sound, place in parts:
        if tick in only:
            put("machine", number * ROUND + tick + shift, strength * sound(), np.clip(place + away, -0.8, 0.8))


def voice(number, words=VOICE, strength=1.0, shift=0, place=0.1):
    for tick, note, long in words:
        put("voice", number * ROUND + tick + shift, speak(hz(note), long * TICK * 0.72, strength), place)


def press(tick, note, long, strength, place=-0.1):
    # The same chance for each note is no chance at all.
    put("keys", tick, keys(np.random.default_rng(4), hz(note), long * TICK, strength), place)


def harmony(number, name, strength=0.42):
    """One chord for each round: the bass with the press, the chord always between the words."""
    low, pair = CHORDS[name]
    press(number * ROUND, low, 5, 0.5, 0)
    for tick in (4, 7, 12):
        for note in pair:
            press(number * ROUND + tick, note, 1.6, strength)


def tune(number, strength=0.55):
    """The first four notes of Thaw, an octave lower. The keys are stuck in them too."""
    for tick, note, long in ((0, "B3", 3), (3, "D4", 3), (6, "A3", 2), (8, "B3", 1.8)):
        press(number * ROUND + tick, note, long, strength, 0.2)


FOUR = ["G", "D", "Bm", "A"]

# 0 to 7. The machine works. It did so before you came.
for number in range(8):
    machine(number)
    voice(number)
    if number > 3:
        harmony(number, FOUR[number % 4])
# 8 to 23. It goes on. Each eighth round it skips: one word is said again, and it is late for nothing.
for number in range(8, 24):
    skips = number % 8 == 7
    machine(number, only=range(8) if skips else range(16))
    if skips:
        for tick in (8, 11, 14):
            put("machine", number * ROUND + tick, clack(392, 0.55), -0.4)
            put("machine", number * ROUND + tick + 1, clack(330, 0.45), -0.4)
    else:
        voice(number)
    harmony(number, FOUR[number // 2 % 4])
    if number > 15:
        tune(number, 0.5)
# 24 to 31. Broken part found. Broken part found. The round gets shorter and shorter, until only one word is left.
for number in range(24, 26):
    machine(number)
    voice(number)
    harmony(number, "Bm")
tick = 26 * ROUND
for long, times in ((8, 4), (4, 6), (2, 8)):
    for turn in range(times):
        put("machine", tick, stamp(0.8 if long > 2 else 0.6), -0.1)
        if long > 2:
            put("voice", tick + long // 2, speak(hz("A3" if long == 8 else "D3"), 0.75 * TICK, 0.9), 0.1)
        else:
            put("machine", tick + 1, clack(330, 0.35), -0.4)
        tick += long
# It hangs. A knock from outside, and it is repaired.
put("machine", 31 * ROUND + 8, clack(220, 0.8), 0.5)
put("machine", 31 * ROUND + 12, stamp(0.7), -0.1)
# 32 to 47. A second machine does the same, half a round later. Neither knows of the other.
for number in range(32, 48):
    machine(number)
    voice(number)
    if 34 <= number < 47:
        machine(number, HARVEST + THROW, 0.5, 8, away=0.5)
        voice(number, strength=0.45, shift=8, place=0.6)
    harmony(number, FOUR[number // 2 % 4], 0.36)
    if number > 39:
        tune(number, 0.5)
# 48 to 55. It runs down: slower, lower, and stops. One low note stays on for whoever comes home. Then it starts again.
for number in range(48, 50):
    machine(number)
    voice(number)
    harmony(number, "D")
words = sorted([(tick, sound, place, "machine") for tick, sound, place in MACHINE] + [(tick, lambda note=note, long=long: speak(hz(note), long * TICK * 0.72), 0.1, "voice") for tick, note, long in VOICE], key=lambda word: word[0])
for number in range(2):
    for step, sound, place, stem in words:
        # The speed falls evenly from 1 to a fifth within these two rounds.
        done = (number * ROUND + step) / (2 * ROUND)
        speed = 1 - 0.8 * done
        late = -np.log(speed) / 0.8 * 2 * ROUND
        whole = sound()
        slow = np.interp(np.arange(0, whole.size - 1, speed), np.arange(whole.size), whole)
        put(stem, 50 * ROUND + late, slow * (1 - 0.3 * done), place)
press(53 * ROUND + 14, "D4", 8, 0.45, 0.2)
press(54 * ROUND + 8, "D4", 8, 0.45, 0.2)
put("machine", 55 * ROUND, clack(220, 0.7), 0.5)
machine(55, PLANT + FULL + THROW, 0.8, only=range(4, 16))
# 56 to 63. As if nothing was.
for number in range(56, 64):
    machine(number)
    voice(number)
    harmony(number, FOUR[number % 4] if number < 60 else FOUR[number // 2 % 4], 0.38)

MIX = {"machine": (-21.5, 0.4), "voice": (-25.0, 0.35), "keys": (-22.0, 0.35)}

if __name__ == "__main__":
    finish(tape, COUNT, MIX, Path(sys.argv[1]) / "routine", bright=0)
