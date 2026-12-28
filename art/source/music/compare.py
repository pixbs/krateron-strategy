"""The song of the game against the approved one, in numbers: nobody listens.

    python compare.py <folder> <song> ... [--faults]

`<folder>` holds the approved songs, as `python <song>.py <folder>` or `notes.py` writes them. With `--faults` it also plants
faults into the list of a song, and each of them has to be found.
"""

import subprocess
import sys
import wave
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from scipy.signal import resample_poly

import instruments
from notes import FOLDER, PLAYERS, RATE, original, pack, unpack

ROOT = FOLDER.parents[2]
LOOK = ROOT / ".look"
STEP = RATE // 10
THIRDS = 1_000 * 2.0 ** (np.arange(-13, 12) / 3)
TAKES = 10


def db(power):
    return 10 * np.log10(np.maximum(power, 1e-20))


def game(*words):
    """`cargo x song`, in a release build."""
    subprocess.run(["cargo", "run", "--quiet", "--release", "--package", "x", "--", "song", *words], cwd=ROOT, check=True, stdout=subprocess.PIPE)


def read(path):
    """A song at the rate of the game, left and right."""
    with wave.open(str(path)) as file:
        rate = file.getframerate()
        song = np.frombuffer(file.readframes(file.getnframes()), "<i2").reshape(-1, 2).T.astype("f4") / 32_768
    return song if rate == RATE else resample_poly(song, RATE // 16_000, rate // 16_000, axis=1)


def thirds(power, freqs):
    """The sums of `power` in each third of an octave, along its last axis."""
    edges = np.searchsorted(freqs, np.append(THIRDS / 2 ** (1 / 6), THIRDS[-1] * 2 ** (1 / 6)))
    sums = np.concatenate([np.zeros((*power.shape[:-1], 1)), np.cumsum(power, axis=-1, dtype="f8")], axis=-1)
    return np.maximum(np.diff(sums[..., edges], axis=-1), 0)


def picture(song, size=2 * STEP, hop=STEP):
    """Power by time and frequency, both sides together. The song is a ring."""
    ring = np.concatenate([song[:, -size // 2 :], song, song[:, : size // 2]], axis=1)
    windows = np.lib.stride_tricks.sliding_window_view(ring, size, axis=1)[:, ::hop]
    shape = np.hanning(size).astype("f4")
    return sum((np.abs(np.fft.rfft(side * shape, axis=1)) ** 2).astype("f4") for side in windows), np.fft.rfftfreq(size, 1 / RATE)


def profile(sound, rate):
    """How strong a note is in each third of an octave, and in each fiftieth of a second."""
    pair = np.atleast_2d(sound)
    seconds = 4.096 * np.ceil(pair.shape[1] / rate / 4.096)
    count = round(seconds * rate)
    heights = thirds((np.abs(np.fft.rfft(pair, count, axis=1)) ** 2).sum(axis=0) * 2 / count / rate, np.fft.rfftfreq(count, 1 / rate))
    size = rate // 50
    power = np.pad((pair**2).sum(axis=0), (0, -pair.shape[1] % size)).reshape(-1, size).mean(axis=1)
    return np.array([(pair**2).sum() / rate]), heights, np.pad(power, (0, 1_000 - power.size))


def takes(song, takes):
    """What the game makes of each kind of note, over many takes."""
    sums = None
    for take in range(takes):
        game(song, "alone", str(take))
        data = np.fromfile(LOOK / f"{song}.alone", "<u4")
        at, made = 0, []
        while at < data.size:
            made.append(profile(data[at + 1 : at + 1 + data[at]].view("<f4").astype("f8"), RATE))
            at += 1 + int(data[at])
        sums = made if sums is None else [[a + b for a, b in zip(*pair)] for pair in zip(sums, made)]
    (LOOK / f"{song}.alone").unlink()
    return sums


def original_takes(kind, takes):
    made = [profile(original(np.random.default_rng(take), *kind), instruments.SR) for take in range(takes)]
    return [sum(parts) for parts in zip(*made)]


def alone(song, kinds):
    """The worst faults of each kind of note, in dB: how loud it is, its thirds, its fading."""
    with ThreadPoolExecutor(6) as pool:
        ours, theirs = pool.submit(takes, song, TAKES), list(pool.map(lambda kind: original_takes(kind, TAKES), kinds))
    return np.array([[np.abs(db(a) - db(b))[db(b) > db(b.max()) - 40].max() for a, b in zip(*pair)] for pair in zip(ours.result(), theirs)])


def starts(song, notes, kinds):
    """Each note in its first twentieth of a second: how strong each height of the song is there, by note and height."""
    heights = np.unique([kinds[note[1]][2] / 64 for note in notes])
    steps = np.arange(STEP // 2)
    hands = np.hanning(steps.size)[:, None] * np.exp(-2j * np.pi * heights * steps[:, None] / RATE)
    near = np.unique([note[0] for note in notes])[:, None] + steps
    return sum(np.abs(side[near % side.size] @ hands) ** 2 for side in song)


class Approved:
    """An approved song, and how far another one is from it."""

    LIMITS = {"half": 0.5, "95 %": 2, "quarters": 0.5, "starts": 4}

    def __init__(self, song, list):
        self.song, (_, _, self.kinds, self.notes) = song, list
        self.thirds = db(thirds(*picture(song)))
        self.heard = self.thirds > self.thirds.max() - 35
        self.starts = starts(song, self.notes, self.kinds)

    def faults(self, song):
        assert song.shape == self.song.shape, "not as long as the approved song"
        off = np.abs(db(thirds(*picture(song))) - self.thirds)[self.heard]
        quarters = [db((x.reshape(2, 4, -1) ** 2).mean(axis=2)) for x in (song, self.song)]
        # What is 20 dB below the strongest height is not looked at.
        floor = self.starts.max(axis=1, keepdims=True) / 100
        begins = [db(np.maximum(x, floor)) for x in (starts(song, self.notes, self.kinds), self.starts)]
        return dict(zip(self.LIMITS, (*np.percentile(off, (50, 95)), np.abs(quarters[0] - quarters[1]).max(), np.abs(begins[0] - begins[1]).max())))


def minded(song, path):
    """High notes, hum and loop point: how far `measure.py` says they lie apart."""
    ours = LOOK / f"{path.stem}-48.wav"
    data = np.round(resample_poly(song, 3, 2, axis=1) * 32_767).astype("<i2")
    with wave.open(str(ours), "wb") as file:
        file.setparams((2, 2, instruments.SR, 0, "NONE", None))
        file.writeframes(data.T.tobytes())
    said = subprocess.run([sys.executable, Path(__file__).parent / "measure.py", ours, path], check=True, capture_output=True, text=True).stdout
    ours.unlink()
    a, b = ([float(word) for word in line.split()[1:]] for line in said.splitlines()[1:])
    return max(abs(x - y) for x, y in zip(a, b))


def planted(list):
    """The list with one fault in it, many times: what the fault is, and the list."""
    head, stems, kinds, notes = list
    louder = 10 ** (3 / 20)
    for at, (volume, room) in enumerate(stems):
        yield "an instrument 3 dB louder", (head, [*stems[:at], (volume * louder, room), *stems[at + 1 :]], kinds, notes)
    yield "high tones 3 dB up", ([head[0], head[1] * louder, *head[2:]], stems, kinds, notes)
    for at in np.linspace(0, len(notes) - 1, 12).astype(int):
        begin, kind, *sides = notes[at]
        rest = notes[:at] + notes[at + 1 :]
        yield "a note 40 ms late", (head, stems, kinds, [*rest, ((begin + RATE // 25) % head[0], kind, *sides)])
        who, strength, height, *more = kinds[kind]
        yield "a note a step too high", (head, stems, [*kinds, (who, strength, height * 9 // 8, *more)], [*rest, (begin, len(kinds), *sides)])


def found(approved, list, song):
    """How many of the planted faults the numbers find."""

    def one(number, what, wrong):
        path = LOOK / f"{song}-{number}.notes"
        path.write_bytes(pack(*wrong))
        game(str(path))
        faults = approved.faults(read(path.with_suffix(".wav")))
        path.unlink()
        path.with_suffix(".wav").unlink()
        return what, any(faults[name] > limit for name, limit in approved.LIMITS.items())

    with ThreadPoolExecutor(6) as pool:
        return [*pool.map(lambda job: one(job[0], *job[1]), enumerate(planted(list)))]


if __name__ == "__main__":
    words = [word for word in sys.argv[1:] if word != "--faults"]
    limits = {"loud": 0.5, "thirds": 1.5, "fading": 1.5, **Approved.LIMITS, "measure": 1}
    print(f"{'':10}" + "".join(f"{name:>10}" for name in limits) + "   dB away from the approved song")
    print(f"{'at most':10}" + "".join(f"{limit:10.1f}" for limit in limits.values()))
    good = True
    for song in words[1:]:
        path, notes = Path(words[0]) / f"{song}.wav", unpack((FOLDER / f"{song}.notes").read_bytes())
        game(song)
        made, approved = read(LOOK / f"{song}.wav"), Approved(read(path), notes)
        numbers = dict(zip(limits, alone(song, notes[2]).max(axis=0))) | approved.faults(made) | {"measure": minded(made, path)}
        fine = all(numbers[name] <= limit for name, limit in limits.items())
        print(f"{song:10}" + "".join(f"{numbers[name]:10.2f}" for name in limits) + ("   passes" if fine else "   FAILS"))
        good &= fine
        if "--faults" in sys.argv:
            faults = found(approved, notes, song)
            for what in dict.fromkeys(what for what, _ in faults):
                seen = [seen for name, seen in faults if name == what]
                print(f"    {what}: found {sum(seen)} of {len(seen)}")
                good &= all(seen)
    sys.exit(not good)
