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
WINDS = "breath", "halo"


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


def thirds(power, freqs, parts=1):
    """The sums of `power` in each third of an octave, or in smaller parts of one, along its last axis."""
    edges = np.searchsorted(freqs, 1_000 * 2.0 ** ((np.arange(-13 * parts, 12 * parts + 1) - parts / 2) / 3 / parts))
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


def alone(song, chances, kinds):
    """The worst faults of each kind of note, in dB: how loud it is, its thirds, its fading."""
    game(song, "alone")
    path = LOOK / f"{song}.alone"
    data, at, ours = np.fromfile(path, "<u4"), 0, []
    path.unlink()
    while at < data.size:
        sides, count = (int(x) for x in data[at : at + 2])
        ours.append(profile(data[at + 2 : at + 2 + sides * count].view("<f4").reshape(sides, count).astype("f8"), RATE))
        at += 2 + sides * count
    with ThreadPoolExecutor(6) as pool:
        theirs = list(pool.map(lambda kind: profile(original(chances, *kind), instruments.SR), kinds))
    return np.array([[np.abs(db(a) - db(b))[db(b) > db(b.max()) - 40].max() for a, b in zip(*pair)] for pair in zip(ours, theirs)])


def starts(song, notes, kinds):
    """The first twentieth of a second of each note, in sixths of an octave: a step is no less. The winds are left out: they take four seconds to begin."""
    at = np.unique([at for at, kind, *_ in notes if PLAYERS[kinds[kind][0] & 31] not in WINDS])
    near = at[:, None] + np.arange(STEP // 2)
    shape = np.hanning(near.shape[1])
    power = sum(np.abs(np.fft.rfft(side[near % side.size] * shape, 2 * STEP, axis=1)) ** 2 for side in song)
    return thirds(power, np.fft.rfftfreq(2 * STEP, 1 / RATE), 2)


def apart(ours, theirs, below):
    """How far two pictures are apart, where one of them is louder than `below`."""
    return np.abs(db(np.maximum(ours, below)) - db(np.maximum(theirs, below)))


class Approved:
    """An approved song, and how far another one is from it."""

    # The first three are asked for. The others find what these do not: one wrong note, or what is soft all the time.
    LIMITS = {"half": 0.5, "95 %": 2, "quarters": 0.5, "colour": 1, "starts": 2}

    def __init__(self, name, song, list):
        self.song, (*_, self.kinds, self.notes) = song, list
        # `starts` looks 20 dB down. In Orbit 10: there the soft part of the wind is another chance, and as loud as that.
        deep, limit = (10, 3.5) if name == "orbit" else (20, self.LIMITS["starts"])
        self.deep, self.limits = 10 ** (deep / 10), self.LIMITS | {"starts": limit}
        self.thirds = thirds(*picture(song))
        self.starts = starts(song, self.notes, self.kinds)

    def faults(self, song):
        assert song.shape == self.song.shape, "not as long as the approved song"
        ours, theirs = thirds(*picture(song)), self.thirds
        off = np.abs(db(ours) - db(theirs))[db(theirs) > db(theirs.max()) - 35]
        quarters = [db((x.reshape(2, 4, -1) ** 2).mean(axis=2)) for x in (song, self.song)]
        colours = [x.mean(axis=0) for x in (ours, theirs)]
        begins = apart(starts(song, self.notes, self.kinds), self.starts, self.starts.max(axis=1, keepdims=True) / self.deep)
        numbers = *np.percentile(off, (50, 95)), np.abs(quarters[0] - quarters[1]).max(), apart(*colours, colours[1].max() / 10**3.5).max(), begins.max()
        return dict(zip(self.LIMITS, numbers))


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
    head, stems, *more, notes = list
    chances, kinds = more
    louder = 10 ** (3 / 20)
    for at, (volume, room) in enumerate(stems):
        yield "an instrument 3 dB louder", (head, [*stems[:at], (volume * louder, room), *stems[at + 1 :]], *more, notes)
    yield "high tones 3 dB up", ([head[0], head[1] * louder, *head[2:]], stems, *more, notes)
    tones = [at for at, note in enumerate(notes) if kinds[note[1]][2] and PLAYERS[kinds[note[1]][0] & 31] not in WINDS]
    for at in tones[:: len(tones) // 12]:
        begin, kind, *sides = notes[at]
        rest = notes[:at] + notes[at + 1 :]
        yield "a note 40 ms late", (head, stems, *more, [*rest, ((begin + RATE // 25) % head[0], kind, *sides)])
        who, strength, height, *others = kinds[kind]
        yield "a note a step too high", (head, stems, chances, [*kinds, (who, strength, height * 9 // 8, *others)], [*rest, (begin, len(kinds), *sides)])


def found(approved, list, song):
    """How many of the planted faults the numbers find."""

    def one(number, what, wrong):
        path = LOOK / f"{song}-{number}.notes"
        path.write_bytes(pack(*wrong))
        game(str(path))
        faults = approved.faults(read(path.with_suffix(".wav")))
        path.unlink()
        path.with_suffix(".wav").unlink()
        return what, any(faults[name] > limit for name, limit in approved.limits.items())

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
        made, approved = read(LOOK / f"{song}.wav"), Approved(song, read(path), notes)
        numbers = dict(zip(limits, alone(song, *notes[2:4]).max(axis=0))) | approved.faults(made) | {"measure": minded(made, path)}
        fine = all(numbers[name] <= limit for name, limit in (limits | approved.limits).items())
        print(f"{song:10}" + "".join(f"{numbers[name]:10.2f}" for name in limits) + ("   passes" if fine else "   FAILS"))
        good &= fine
        if "--faults" in sys.argv:
            faults = found(approved, notes, song)
            for what in dict.fromkeys(what for what, _ in faults):
                seen = [seen for name, seen in faults if name == what]
                print(f"    {what}: found {sum(seen)} of {len(seen)}")
                good &= all(seen)
    sys.exit(not good)
