"""Tape, room and mix. All of it is a ring: what rings on after the last bar sounds in the first one, so a track loops without a seam."""

import sys
import wave

import numpy as np
from scipy.fft import irfft, rfft
from scipy.signal import butter, lfilter, resample_poly, sosfilt

from instruments import SR


class Tape:
    """A piece of the track: `start` is where it lies, in seconds, `length` how long it is."""

    def __init__(self, start, length):
        self.start, self.count, self.stems = int(start * SR), int(length * SR), {}

    def put(self, stem, seconds, sound):
        """Adds a sound, mono or stereo, at a time of the track."""
        if sound.ndim == 1:
            sound = np.stack([sound, sound]) * np.sqrt(0.5)
        track = self.stems.setdefault(stem, np.zeros((2, self.count), "f4"))
        at = max(0, int(round(seconds * SR)) - self.start)
        assert at + sound.shape[1] <= self.count, f"{stem} at {seconds:.1f} s is longer than its tape"
        track[:, at : at + sound.shape[1]] += sound


def ring(tape, count):
    """The tape as a ring: what goes over the end goes on at the start."""
    stems = {}
    for name, sound in tape.stems.items():
        track = stems[name] = np.zeros((2, count))
        at = tape.start % count
        while sound.shape[1]:
            piece = sound[:, : count - at]
            track[:, at : at + piece.shape[1]] += piece
            sound, at = sound[:, piece.shape[1] :], 0
    return stems


def ring_filter(sos, x):
    """A filter that has already heard the track once when it starts."""
    lead = min(x.shape[1], 4 * SR)
    return sosfilt(sos, np.concatenate([x[:, -lead:], x], axis=1), axis=1)[:, lead:]


def room(rng, seconds=6.5, size=1.0):
    """A hall of rock and ice: long in the low middle, short up high. White in the sum, each side its own."""
    t = np.arange(int(seconds * SR)) / SR
    out = np.zeros((2, t.size))
    bands = [(90, 250, 3.0), (250, 900, 4.4), (900, 2_600, 3.8), (2_600, 6_000, 2.6), (6_000, 14_000, 1.2)]
    for low, high, long in bands:
        sos = butter(2, [low, high], "bandpass", fs=SR, output="sos")
        out += sosfilt(sos, rng.normal(0, 1, out.shape), axis=1) * np.exp(-6.9 * t / long / size)
    out *= 1 - np.exp(-t / 0.03)
    out = np.pad(out, ((0, 0), (int(0.024 * SR), 0)))
    for side in (0, 1):  # the nearest walls
        for _ in range(7):
            out[side, int(rng.uniform(0.012, 0.075) * SR)] += rng.choice([-1, 1]) * rng.uniform(1.5, 4)
    return out / np.sqrt((out**2).sum(axis=1, keepdims=True))


def in_room(x, answer):
    count = x.shape[1]
    return irfft(rfft(x, axis=1, workers=2) * rfft(answer, count, axis=1, workers=2), count, axis=1, workers=2)


def weighted(x):
    """What the ear counts, ITU-R BS.1770 at 48 kHz."""
    x = lfilter([1.53512485958697, -2.69169618940638, 1.19839281085285], [1, -1.69065929318241, 0.73248077421585], x, axis=1)
    return lfilter([1, -2, 1], [1, -1.99004745483398, 0.99007225036621], x, axis=1)


def lufs(x):
    """Loudness of the whole, quiet parts left out as BS.1770 says."""
    heard = weighted(x) ** 2
    size, hop = int(0.4 * SR), int(0.1 * SR)
    sums = np.pad(np.cumsum(heard.sum(axis=0)), (1, 0))
    starts = np.arange(0, x.shape[1] - size + 1, hop)
    power = (sums[starts + size] - sums[starts]) / size
    power = power[power > 10 ** ((-70 + 0.691) / 10)]
    if not power.size:
        return -99.0
    kept = power[power > power.mean() * 0.1]
    return -0.691 + 10 * np.log10(kept.mean())


def true_peak(x):
    return 20 * np.log10(np.abs(resample_poly(x, 4, 1, axis=1)).max())


def gain(db):
    return 10 ** (db / 20)


def glue(x, over=-21.0, ratio=1.7):
    """Leans on what is loud, slowly: 60 ms down, half a second back."""
    heard = weighted(x)
    power = (heard**2).sum(axis=0)[: x.shape[1] // 48 * 48].reshape(-1, 48).mean(axis=1)
    level = -0.691 + 10 * np.log10(power + 1e-12)
    want = np.minimum(0, (over - level) * (1 - 1 / ratio))
    down, up = np.exp(-1 / 60), np.exp(-1 / 500)
    now, line = 0.0, np.empty(want.size)
    for turn in range(2):  # the second time round it starts where it ended
        for step, target in enumerate(want):
            k = down if target < now else up
            now = target + (now - target) * k
            line[step] = now
    curve = np.interp(np.arange(x.shape[1]), np.arange(line.size) * 48 + 24, line, period=x.shape[1])
    return x * gain(curve)


def air(x, db, above=2_400):
    """Lifts what is high."""
    return x + (gain(db) - 1) * ring_filter(butter(1, above, "highpass", fs=SR, output="sos"), x)


def soft(x, top=0.84):
    """Straight up to two thirds, then round: no peak goes over `top`."""
    knee = top * 0.66
    size = np.abs(x)
    over = np.maximum(size - knee, 0) / (top - knee)
    return np.sign(x) * np.where(size > knee, knee + (top - knee) * np.tanh(over), size)


def write(path, x, seed=1):
    dust = np.random.default_rng(seed).triangular(-1, 0, 1, x.shape)
    data = np.clip(np.round(x * 32_767 + dust), -32_768, 32_767).astype("<i2")
    with wave.open(str(path), "wb") as file:
        file.setnchannels(2)
        file.setsampwidth(2)
        file.setframerate(SR)
        file.writeframes(data.T.tobytes())


def finish(tape, count, mix, path, loud=-18, bright=4):
    """From the tape to the file, the same for every song. `mix`: how loud each instrument is while it plays, in LUFS, and how much of it goes into the room."""
    stems = ring(tape, count)
    stems = {name: track * gain(mix[name][0] - lufs(track)) for name, track in stems.items()}
    # A small room, over in half a second, and no echo: in a large one the high notes run together and hum.
    sent = sum(mix[name][1] * track for name, track in stems.items())
    sent = ring_filter(butter(2, [330, 2_000], "bandpass", fs=SR, output="sos"), sent)
    out = sum(stems.values()) + in_room(sent, room(np.random.default_rng(66), size=0.13))
    out = air(ring_filter(butter(2, 60, "highpass", fs=SR, output="sos"), out), bright, 1_500)
    out = glue(out * gain(loud - 1 - lufs(out)))
    out = soft(out * gain(loud - lufs(out)))
    path.parent.mkdir(parents=True, exist_ok=True)
    write(path.with_suffix(".wav"), out)
    if "--stems" in sys.argv:
        np.savez(path.with_suffix(".npz"), out=out.astype("f4"), **{name: track.astype("f4") for name, track in stems.items()})
    print(f"{path.name}: {count / SR:.1f} s, {lufs(out):.1f} LUFS, peak {true_peak(out):.1f} dBTP")
