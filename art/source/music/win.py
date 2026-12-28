"""The sound of a win, made of the music: the keys and the stone that go through all songs, in their key.

The first four notes of Thaw, quickly, and this time they come home: up to a chord of D, and the stone sets the last mark.
No note lies above 441 Hz. As the other sounds of the game: one channel, 22,050 samples a second, at most three seconds.

    python win.py <folder>       needs numpy and scipy
"""

import sys
import wave
from pathlib import Path

import numpy as np
from scipy.signal import butter, fftconvolve, resample_poly, sosfilt

from instruments import SR, dull, hz, keys, stone
from studio import gain, room, weighted

LONG = 2.9
# As loud in its loudest twentieth of a second as the win sound before it, as the ear counts it.
LOUD = -15.0
rng = np.random.default_rng(4)
tape = np.zeros(int(LONG * SR))


def put(seconds, sound):
    at = int(seconds * SR)
    sound = sound[: tape.size - at]
    tape[at : at + sound.size] += sound


for at, note, long, strength in [(0, "B3", 0.14, 0.5), (0.14, "D4", 0.14, 0.54), (0.28, "A3", 0.14, 0.52), (0.42, "B3", 0.2, 0.56), (0.63, "D4", 0.14, 0.58), (0.77, "F#4", 0.16, 0.6)]:
    put(at, keys(rng, hz(note), long, strength))
for late, note, strength in [(0, "D3", 0.62), (0.012, "A3", 0.5), (0.024, "F#4", 0.56), (0.036, "A4", 0.5)]:
    put(0.94 + late, keys(rng, hz(note), 1.3, strength, ring=1.5))
for at, note, strength in [(0, "D3", 0.4), (0.42, "D3", 0.4), (0.94, "D3", 0.9), (1.22, "A3", 0.45)]:
    put(at, 0.55 * dull(stone(rng, hz(note), 1.3 * strength, 0.4), 1_300))


def main(folder):
    folder.mkdir(parents=True, exist_ok=True)
    answer = room(np.random.default_rng(66), size=0.13)[0]
    sent = sosfilt(butter(2, [330, 2_000], "bandpass", fs=SR, output="sos"), tape)
    out = tape + 0.35 * fftconvolve(sent, answer)[: tape.size]
    t = np.arange(out.size) / SR
    out *= np.clip(t / 0.002, 0, 1) * np.clip((LONG - t) / 0.25, 0, 1)
    heard = (weighted(out[None])[0] ** 2)[: out.size // 2400 * 2400].reshape(-1, 2400).mean(axis=1).max()
    out = resample_poly(out * gain(LOUD - 10 * np.log10(heard)), 147, 320)
    assert np.abs(out).max() < 0.89, "too loud"
    with wave.open(str(folder / "win.wav"), "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(22_050)
        file.writeframes(np.round(out * 32_767).astype("<i2").tobytes())
    print(f"win.wav: {out.size / 22_050:.2f} s, peak {20 * np.log10(np.abs(out).max()):.1f} dBFS")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
