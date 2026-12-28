"""What the owner minds, in numbers: songs beside each other. The approved ones are the measure for a new one.

    python measure.py <song.wav> ...
"""

import sys
import wave
from pathlib import Path

import numpy as np
from scipy.signal import stft

from instruments import SR
from studio import weighted


def db(power):
    return 10 * np.log10(power + 1e-12)


def ear(freqs):
    """How strong the ear hears a tone, IEC 61672 A."""
    f2 = np.maximum(freqs, 1) ** 2
    return 2 + 20 * np.log10(12_194**2 * f2 * f2 / ((f2 + 20.6**2) * np.sqrt((f2 + 107.7**2) * (f2 + 737.9**2)) * (f2 + 12_194**2)))


def high(song):
    """The strongest tones of 480 to 700 and of 700 to 1400 Hz, against the loudness of the song."""
    freqs, _, tones = stft(song.mean(axis=0) / song.std(), SR, nperseg=4_096)
    heard = db(np.abs(tones) ** 2) + ear(freqs)[:, None]
    return [np.percentile(heard[(freqs >= low) & (freqs < top)].max(axis=0), 90) for low, top in ((480, 700), (700, 1_400))]


def hum(song):
    """The strongest tone that does not stop for two seconds, against all that sounds: in the worst tenth of the song."""
    freqs, _, tones = stft(song.mean(axis=0), SR, nperseg=16_384, noverlap=14_336)
    power = np.abs(tones[(freqs > 80) & (freqs < 1_300)]) ** 2
    floors = [np.percentile(power[:, at : at + 52], 10, axis=1) for at in range(0, power.shape[1] - 52, 26)]
    return np.percentile([db(floor[max(0, floor.argmax() - 2) : floor.argmax() + 3].sum() / power.mean(axis=1).sum()) for floor in floors], 90)


def seam(song):
    """The quietest four seconds around the loop point, against the song."""
    power = (weighted(song) ** 2).sum(axis=0)
    power = np.roll(power, power.size // 2)[: power.size // SR * SR].reshape(-1, SR).mean(axis=1)
    middle = power.size // 2
    return min(db(power[at : at + 4].mean()) for at in range(middle - 9, middle + 6)) - db(power.mean())


print(f"{'':10}{'480-700 Hz':>12}{'700-1400 Hz':>13}{'hum':>8}{'loop point':>12}   all in dB, lower is softer; at the loop point 0 is as loud as the song")
for path in map(Path, sys.argv[1:]):
    with wave.open(str(path)) as file:
        song = np.frombuffer(file.readframes(file.getnframes()), "<i2").reshape(-1, 2).T / 32_768
    numbers = [*high(song), hum(song), seam(song)]
    print(f"{path.stem:10}{numbers[0]:12.1f}{numbers[1]:13.1f}{numbers[2]:8.1f}{numbers[3]:12.1f}")
