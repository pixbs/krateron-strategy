"""The instruments of the seven songs. Every one is made of tones and noise, no samples. What each may do and why: `README.md`."""

import numpy as np
from scipy.signal import butter, sosfilt

SR = 48_000
TAU = 2 * np.pi
# Pure steps on D = 294 Hz, as the sounds of the game have them: whatever the player taps is in key.
D4 = 294.0
STEP = {"C#": 15 / 16, "D": 1, "E": 9 / 8, "F#": 5 / 4, "G": 4 / 3, "A": 3 / 2, "B": 5 / 3}


def hz(note):
    return D4 * STEP[note[:-1]] * 2.0 ** (int(note[-1]) - 4)


def cents(value):
    return 2.0 ** (np.asarray(value) / 1200)


def clock(seconds):
    return np.arange(int(seconds * SR)) / SR


def swell(t, rise, hold, fall):
    """Up in `rise`, down in `fall` after `hold`, without a corner."""
    up = np.clip(t / rise, 0, 1)
    down = np.clip((t - hold) / fall, 0, 1)
    return np.sin(up * np.pi / 2) ** 2 * np.cos(down * np.pi / 2) ** 2


def wander(rng, count, every=0.35):
    """A slow random line between about -1 and 1."""
    points = rng.normal(0, 0.6, int(count / SR / every) + 4)
    x = np.arange(count) / SR / every
    left = x.astype(int)
    part = x - left
    part = part * part * (3 - 2 * part)
    return points[left] * (1 - part) + points[left + 1] * part


def noise(rng, count, low, high):
    top = min(high, SR * 0.45)
    return sosfilt(butter(2, [low, top], "bandpass", fs=SR, output="sos"), rng.normal(0, 1, count))


def pan(mono, place):
    """`place` -1 is left, 1 right, as loud everywhere."""
    angle = (place + 1) * np.pi / 4
    return np.stack([mono * np.cos(angle), mono * np.sin(angle)])


def stone(rng, freq, strength=1.0, ring=1.0):
    """A struck column. The three tones of the game's stone, with a longer ring."""
    t = clock(2.6 * ring)
    long = 0.62 * ring * (220 / freq) ** 0.45
    out = np.zeros(t.size)
    for ratio, share, less, hard in [(1, 1, 1, 0), (2.0, 0.2, 1.5, 0.3), (2.76, 0.3, 3.2, 0.7), (5.4, 0.24, 7, 1.2), (8.93, 0.14, 12, 1.6), (13.3, 0.07, 18, 2)]:
        pitch = freq * ratio * cents(rng.normal(0, 2.5) * (ratio > 2))
        if pitch < 14_000:
            out += share * strength**hard * np.sin(TAU * pitch * t + rng.uniform(0, 0.6)) * np.exp(-t / long * less)
    out += 0.35 * np.sin(TAU * freq * cents(3) * t) * np.exp(-t / long / 1.3)
    out += 0.3 * strength * noise(rng, t.size, 250, 7_000) * np.exp(-t / 0.005)
    return strength * out * np.clip(t / 0.0015, 0, 1) * np.clip((t[-1] - t) / 0.1, 0, 1)


def glass(rng, freq, seconds, strength=1.0):
    """A clear tone and faint ones above it. The higher, the shorter, and the hand stops it after `seconds`: glass that rings on hums."""
    t = clock(seconds + 0.6)
    out = np.zeros(t.size)
    for ratio, share, long in [(1, 1, 0.55), (2.01, 0.42, 0.4), (3.02, 0.22, 0.25), (5.43, 0.06, 0.1)]:
        if freq * ratio < 14_000:
            out += share * np.sin(TAU * freq * ratio * t + rng.uniform(0, TAU)) * np.exp(-t / long * (freq / 500) ** 0.5)
    lifted = np.exp(-np.maximum(t - seconds, 0) / 0.09)
    return strength * out * lifted * np.clip(t / 0.008, 0, 1) * np.clip((t[-1] - t) / 0.05, 0, 1)


def keys(rng, freq, seconds, strength=0.6, rise=0.012, ring=1.0):
    """A soft electric piano with felt on its hammers. Low notes are pure, high ones short: what is rich and low, or high and long, hums."""
    high = np.clip((freq - 90) / 300, 0.12, 1)
    long = 0.6 * ring * min(1, (350 / freq) ** 0.45)
    t = clock(min(seconds + 0.8, 5 * long))
    bright = strength * high * (0.7 * np.exp(-t / 0.22) + 0.75 * np.exp(-t / 0.9))
    turn = TAU * freq * t
    out = np.sin(turn + bright * np.sin(turn))
    # The front stands back a little, so that no note jumps out.
    out *= swell(t, rise, t[-1], 1) * (1 - 0.2 * np.exp(-t / 0.1))
    lifted = np.exp(-np.maximum(t - seconds, 0) / 0.09)
    return strength * out * np.exp(-t / long) * lifted * np.clip((t[-1] - t) / 0.05, 0, 1)


def breath(rng, freq, seconds, rise, fall):
    """Wind that finds a pipe: air around one tone, a third wide. Narrower, it becomes a tone itself and hums. Each side has its own."""
    t = clock(seconds)
    out = np.zeros((2, t.size))
    for side in (0, 1):
        for order, share, wide in ((1, 1, 0.13), (2, 0.35, 0.13), (3, 0.12, 0.13)):
            air = noise(rng, t.size, freq * order * (1 - wide), freq * order * (1 + wide))
            out[side] += share * air / air.std()
        out[side] += 0.12 * noise(rng, t.size, 500, 3_000)
    return out * swell(t, rise, seconds - fall, fall)


def pluck(rng, freq, strength=0.7):
    """A string of black glass, stopped with the palm: round, dry and over at once."""
    long = 0.2 * (200 / freq) ** 0.2
    t = clock(7 * long)
    out = np.zeros(t.size)
    for order in range(1, 9):
        if freq * order < 3_200:
            # Plucked near a quarter of its length, so that every fourth tone is missing. The harder, the more of the high ones.
            share = np.sin(np.pi * order * 0.26) / order ** (1.7 - 0.4 * strength)
            out += share * np.sin(TAU * freq * order * cents(0.3 * order**2) * t) * np.exp(-t / long * (0.55 + 0.45 * order))
    out += 0.1 * noise(rng, t.size, 120, 900) * np.exp(-t / 0.008)
    return strength * out * np.clip(t / 0.004, 0, 1) * np.clip((t[-1] - t) / 0.05, 0, 1)


def hush(rng, seconds, strength=1.0, low=1_500, high=4_200):
    """A whisper: breath between the teeth, without a tone."""
    t = clock(seconds + 0.05)
    return strength * noise(rng, t.size, low, high) * swell(t, 0.025, 0.03, seconds - 0.03)


def dull(x, above, order=2):
    """Takes off what is high."""
    return sosfilt(butter(order, above, fs=SR, output="sos"), x)


# The parts of a machine. No chance in them: each one sounds the same every time.
def stamp(strength=1.0):
    """A press comes down: a low push, and the wooden knock of its foot."""
    t = clock(0.5)
    out = np.sin(TAU * np.cumsum(62 + 40 * np.exp(-t / 0.02)) / SR) * np.exp(-t / 0.085)
    out += 0.6 * np.sin(TAU * 172 * t) * np.exp(-t / 0.03) + 0.3 * np.sin(TAU * 311 * t) * np.exp(-t / 0.016)
    out += 0.5 * dull(np.random.default_rng(1).normal(0, 1, t.size), 420) * np.exp(-t / 0.018)
    return strength * out * np.clip(t / 0.003, 0, 1)


def clack(freq, strength=1.0):
    """Two blocks of hard wood."""
    t = clock(0.2)
    out = sum(share * np.sin(TAU * freq * ratio * t) * np.exp(-t / long) for ratio, share, long in ((1, 1, 0.026), (1.51, 0.5, 0.017), (2.13, 0.2, 0.01)))
    out += 0.35 * dull(np.random.default_rng(2).normal(0, 1, t.size), 1_300) * np.exp(-t / 0.005)
    return strength * out * np.clip(t / 0.002, 0, 1)


def pour(seconds, strength=1.0):
    """A valve opens, and closes again."""
    t = clock(seconds)
    return strength * dull(noise(np.random.default_rng(3), t.size, 350, 1_500), 1_500) * swell(t, 0.05, seconds * 0.35, seconds * 0.65)


def speak(freq, seconds, strength=1.0):
    """The voice of the machine: a flat, hollow tone, on and off, without rise or fall."""
    t = clock(seconds + 0.04)
    out = sum(np.sin(TAU * freq * order * t) / order for order in (1, 3, 5) if freq * order < 700)
    return strength * dull(out, 520) * np.clip(t / 0.008, 0, 1) * np.clip((seconds + 0.03 - t) / 0.03, 0, 1)


def vibes(rng, freq, seconds, strength=0.6):
    """Metal bars under soft felt, with slow fans below them: the tone leans a little from side to side. A pedal stops it."""
    t = clock(seconds + 0.5)
    turn = TAU * freq * t
    out = np.sin(turn) + 0.16 * strength * np.sin(2 * turn) * np.exp(-t / 0.3) + 0.12 * np.sin(4 * turn) * np.exp(-t / 0.06)
    out *= np.exp(-t / 0.62) * np.exp(-np.maximum(t - seconds, 0) / 0.08) * swell(t, 0.009, t[-1], 1) * strength
    fans = 0.2 * np.sin(TAU * 4.4 * t + rng.uniform(0, TAU)) * np.clip(t / 0.25, 0, 1)
    return np.stack([out * (1 + fans), out * (1 - fans)]) * np.clip((t[-1] - t) / 0.05, 0, 1)


def both(seed, count, above, below=60):
    """Dull noise, each side its own: wide, and never sharp."""
    return sosfilt(butter(2, [below, above], "bandpass", fs=SR, output="sos"), np.random.default_rng(seed).normal(0, 1, (2, count)), axis=1)


def page(rng, way=1, strength=1.0):
    """A page is turned: it is lifted with a crackle, swings over, and falls flat. `way` 1 goes from left to right, -1 back."""
    t = clock(0.62)
    # Paper is not a hiss but hundreds of tiny folds, each one a click of its own.
    lift, swing, fall = swell(t, 0.05, 0.07, 0.09), swell(t - 0.13, 0.1, 0.1, 0.12) * (t > 0.13), np.exp(-np.maximum(t - 0.37, 0) / 0.035) * (t > 0.37)
    folds = np.zeros(t.size)
    often = (420 * lift + 130 * swing + 650 * fall) / SR
    for at in np.flatnonzero(rng.random(t.size) < often):
        here = clock(0.012)[: t.size - at]
        folds[at : at + here.size] += rng.uniform(0.35, 1) * rng.choice([-1, 1]) * np.sin(TAU * rng.uniform(420, 1_350) * here) * np.exp(-here / rng.uniform(0.0012, 0.003))
    folds *= 0.8 * lift + 0.5 * swing + 1.0 * fall
    # The air it moves, and the soft slap at the end.
    air = noise(rng, t.size, 280, 950) * (0.25 * lift + 0.55 * swing)
    slap = np.sin(TAU * 165 * (t - 0.37)) * np.exp(-np.maximum(t - 0.37, 0) / 0.022) * (t > 0.37)
    out = dull(0.9 * folds + air, 1_900) + 0.5 * slap
    place = way * np.interp(t, [0, 0.12, 0.4], [-0.75, -0.6, 0.75])
    angle = (place + 1) * np.pi / 4
    return strength * np.stack([out * np.cos(angle), out * np.sin(angle)]) * np.clip((t[-1] - t) / 0.05, 0, 1)


def desk(strength=1.0):
    """A finger on a heavy wooden desk. Its upper tones are what a small speaker can play of it."""
    t = clock(0.4)
    wood = 0.8 * np.sin(TAU * 185 * t) * np.exp(-t / 0.045) + 0.7 * np.sin(TAU * 291 * t) * np.exp(-t / 0.032) + 0.35 * np.sin(TAU * 437 * t) * np.exp(-t / 0.02)
    return strength * (0.6 * wood + 0.5 * both(5, t.size, 850, 150) * np.exp(-t / 0.022)) * np.clip(t / 0.004, 0, 1)


def seal(strength=1.0):
    """A large rubber stamp: a tap on the ink, then the form."""
    t = clock(0.6)
    out, noisy = np.zeros((2, t.size)), both(4, t.size, 750)
    for start, part in ((0, 0.22), (0.14, 1)):
        here = np.maximum(t - start, 0)
        hit = 0.8 * np.sin(TAU * np.cumsum(78 + 30 * np.exp(-here / 0.02)) / SR) * np.exp(-here / 0.075) + 0.6 * np.sin(TAU * 176 * here) * np.exp(-here / 0.04) + 0.4 * np.sin(TAU * 283 * here) * np.exp(-here / 0.025)
        out += part * (hit + 0.8 * noisy * np.exp(-here / 0.04)) * np.clip(here / 0.007, 0, 1)
    return strength * out


def harp(rng, freq, seconds, strength=0.6, lift=0.1):
    """A string plucked near its middle with the soft of a finger: hollow and open. A hand stops it after `seconds`."""
    long = 0.5 * (250 / freq) ** 0.35
    t = clock(min(seconds + 0.5, 6 * long))
    out = np.zeros(t.size)
    for order in range(1, 7):
        if freq * order < 1_400:
            share = np.sin(np.pi * order * 0.42) / order ** (2.1 - 0.35 * strength)
            out += share * np.sin(TAU * freq * order * cents(0.25 * order**2) * t + 0.3 * order) * np.exp(-t / long * (0.7 + 0.3 * order))
    out += 0.05 * noise(rng, t.size, 200, 900) * np.exp(-t / 0.006)
    lifted = np.exp(-np.maximum(t - seconds, 0) / lift)
    return strength * out * lifted * np.clip(t / 0.005, 0, 1) * np.clip((t[-1] - t) / 0.05, 0, 1)


def horn(rng, freq, seconds, strength=0.6):
    """An old, low horn in an old chest: it finds its note from a little below, and does not hold it quite still or quite as strong."""
    t = clock(seconds + 0.25)
    tune = -45 * np.exp(-t / 0.035) + 5 * wander(rng, t.size, 0.16) + rng.normal(0, 2)
    turn = TAU * np.cumsum(freq * cents(tune)) / SR
    # Breath opens the tone and lets it close again.
    open_ = np.clip(t / 0.05, 0, 1) * (0.55 + 0.45 * np.exp(-t / 0.35))
    out = np.zeros(t.size)
    for order, share in enumerate((1, 0.3, 0.17, 0.08, 0.04, 0.02), 1):
        if freq * order < 1_100:
            out += share * open_ ** (0.8 * (order - 1)) * np.sin(order * turn + 0.4 * order)
    out += 0.05 * noise(rng, t.size, 250, 900) * np.exp(-t / 0.04)
    return strength * dull(out, 520, 1) * swell(t, 0.028, seconds, 0.09) * np.exp(-t / 0.75)


def skin(low=True, strength=1.0):
    """A wide old field drum, struck with a felt stick: in its middle, or lightly near the edge."""
    t = clock(0.6 if low else 0.3)
    tones = ((94, 0.8, 0.1), (150, 0.4, 0.07), (201, 0.45, 0.055), (297, 0.35, 0.035)) if low else ((186, 0.5, 0.04), (283, 0.5, 0.03), (412, 0.25, 0.018))
    out = sum(share * np.sin(TAU * freq * t) * np.exp(-t / long) for freq, share, long in tones)
    felt = both(6 if low else 7, t.size, 700 if low else 900, 120) * np.exp(-t / (0.025 if low else 0.018))
    return strength * (out + 0.5 * felt) * np.clip(t / 0.004, 0, 1)
