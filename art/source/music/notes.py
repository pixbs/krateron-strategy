"""Writes down the notes of an approved song as they were played: for the crate `music`, which plays them again.

    python notes.py <folder> <song> ...      crates/music/notes/<song>.notes, and the approved song in <folder>
    python notes.py room                     crates/music/notes/room.bin

It runs the song and listens in on its instruments, its tape and its mix. The numbers of a list are little endian:
    count u32       samples of a round at 32,000 a second
    stems u8, kinds u16, notes u16
    lift, before, after f32     the lift above 1,500 Hz, and the volume before and after the levelling, as factors
    stem            volume f32, share of it that goes into the room f32
    kind            who u8 (instrument, and its stem in the upper three bits), strength u8, height u16, length u16, a u8, b u8
    note            samples since the note before u16, kind u16, left u8, right u8
"""

import inspect
import runpy
import struct
import sys
from pathlib import Path

import numpy as np
from scipy.signal import butter, resample_poly, sosfilt

import instruments
import studio

RATE = 32_000
FOLDER = Path(__file__).resolve().parents[3] / "crates/music/notes"
# The order is that of `Who` in the crate.
PLAYERS = ["keys", "stone", "glass"]
# A harder stroke sounds different, not only louder. What is within a twelfth of an octave of strength is made once.
FINE = 12
ROOM_RATE, ROOM_COUNT, ROOM_FADE = 8_000, 3_900, 0.083


def strength_of(value):
    return 2 ** ((value - 128) / FINE)


def level(gain):
    """Loudness as a byte: a quarter of a decibel each, 0 is silence."""
    return 0 if gain < 2e-3 else int(np.clip(round(80 * np.log10(gain)) + 216, 1, 255))


def kind_of(name, args):
    """What makes this sound differ from others of its instrument: strength, height, length and two numbers of its own."""
    hit = args.get("strength", 1.0)
    # Glass is the same glass, only louder.
    step = 128 if name == "glass" else round(FINE * np.log2(hit)) + 128
    a, b = {"keys": lambda: (args["rise"] * 1_000, args["ring"] * 100), "stone": lambda: (args["ring"] * 100, 0), "glass": lambda: (0, 0)}[name]()
    kind = (name, step, round(args["freq"] * 64), round(args.get("seconds", 0) * 1_000), round(a), round(b))
    return kind, hit / strength_of(step)


# Where the lowest tone of an instrument stands in its turn when it starts, in the crate. In Python chance decides it.
STARTS = {"stone": 0.22, "glass": 0.0}


def moved(name, args, sound):
    """Seconds, less than half a turn of its tone, by which a note of the crate starts later to stand in its turn as this one did.

    Where two instruments play the same tone at once, they strengthen or weaken each other by it."""
    if name not in STARTS:
        return 0
    t = np.arange(instruments.SR // 10) / instruments.SR
    turn = np.angle((sound[: t.size] * np.hanning(t.size) * np.exp(-1j * instruments.TAU * args["freq"] * t)).sum()) + np.pi / 2
    return -((turn - STARTS[name] + np.pi) % instruments.TAU - np.pi) / instruments.TAU / args["freq"]


def original(rng, who, step, height, length, a, b):
    """The sound of a kind, as the instrument in Python makes it."""
    freq, seconds, strength = height / 64, length / 1_000, strength_of(step)
    match PLAYERS[who & 31]:
        case "keys":
            return instruments.keys(rng, freq, seconds, strength, a / 1_000, b / 100)
        case "stone":
            return instruments.stone(rng, freq, strength, a / 100)
        case "glass":
            return instruments.glass(rng, freq, seconds, strength)


def pack(head, stems, kinds, notes):
    """A list as bytes. `notes`: at which sample, kind, left, right."""
    rows, now = [], 0
    for at, *rest in sorted(notes):
        # A long rest is a note without a sound.
        while at - now > 65_535:
            rows.append((65_535, 0, 0, 0))
            now += 65_535
        rows.append((at - now, *rest))
        now = at
    out = struct.pack("<IBHH3f", head[0], len(stems), len(kinds), len(rows), *head[1:])
    return out + b"".join(struct.pack(form, *row) for form, rows in (("<2f", stems), ("<BBHHBB", kinds), ("<HHBB", rows)) for row in rows)


def unpack(made):
    count, stems, kinds, notes, *master = struct.unpack_from("<IBHH3f", made)
    at, tables = struct.calcsize("<IBHH3f"), []
    for form, rows in (("<2f", stems), ("<BBHHBB", kinds), ("<HHBB", notes)):
        size = struct.calcsize(form) * rows
        tables.append(list(struct.iter_unpack(form, made[at : at + size])))
        at += size
    times = np.cumsum([note[0] for note in tables[2]])
    tables[2] = [(int(at), *rest) for at, (_, *rest) in zip(times, tables[2]) if any(rest[1:])]
    return [count, *master], *tables


class Heard:
    """A song that is played while somebody writes."""

    def __init__(self, folder, song):
        self.notes, self.last, self.loud = [], None, []
        saved = {name: getattr(instruments, name) for name in PLAYERS}, studio.Tape.put, studio.finish, studio.lufs
        for name, make in saved[0].items():
            setattr(instruments, name, self.listen(name, make))
        studio.Tape.put = lambda tape, *what: self.put(saved[1], tape, *what)
        studio.finish = lambda *what, **how: self.finish(saved[2], *what, **how)
        studio.lufs = lambda x: self.loud.append(saved[3](x)) or self.loud[-1]
        sys.argv = [song, str(folder)]
        runpy.run_path(str(Path(__file__).parent / f"{song}.py"), run_name="__main__")
        for name, make in saved[0].items():
            setattr(instruments, name, make)
        studio.Tape.put, studio.finish, studio.lufs = saved[1:]

    def listen(self, name, make):
        shape = inspect.signature(make)

        def play(*what, **how):
            sound = make(*what, **how)
            bound = shape.bind(*what, **how)
            bound.apply_defaults()
            self.last = name, {key: value for key, value in bound.arguments.items() if key != "rng"}, sound
            return sound

        return play

    def put(self, put, tape, stem, seconds, sound):
        name, args, raw = self.last
        pair, own = (np.stack([x, x]) if x.ndim == 1 else x for x in (sound * (np.sqrt(0.5) if sound.ndim == 1 else 1), raw))
        gains = (pair * own).sum(axis=1) / (own**2).sum(axis=1)
        left = ((pair - gains[:, None] * own) ** 2).sum() / (pair**2).sum()
        assert left < 1e-6, f"{name} at {seconds:.1f} s was changed on its way to the tape"
        self.notes.append((stem, name, args, seconds + moved(name, args, raw), gains))
        put(tape, stem, seconds, sound)

    def finish(self, finish, tape, count, mix, path, loud=-18, bright=4):
        self.loud.clear()
        finish(tape, count, mix, path, loud, bright)
        self.count, self.stems = count * RATE // instruments.SR, list(tape.stems)
        self.volumes = [(studio.gain(mix[stem][0] - heard), mix[stem][1]) for stem, heard in zip(self.stems, self.loud)]
        before, after = self.loud[len(self.stems) :][:2]
        self.master = studio.gain(bright), studio.gain(loud - 1 - before), studio.gain(loud - after)

    def list(self):
        """The song as bytes."""
        kinds, rows = {}, []
        for stem, name, args, seconds, gains in self.notes:
            kind, more = kind_of(name, args)
            number = kinds.setdefault((self.stems.index(stem), *kind), len(kinds))
            rows.append((round(seconds * RATE) % self.count, number, level(gains[0] * more), level(gains[1] * more)))
        return pack([self.count, *self.master], self.volumes, [(stem << 5 | PLAYERS.index(name), *rest) for stem, name, *rest in kinds], rows)


def room():
    """What the small room answers to what goes into it, below 4,000 Hz: it hears nothing above. A byte a sample, its fading taken out."""
    answer = studio.room(np.random.default_rng(66), size=0.13)[:, : instruments.SR]
    answer = sosfilt(butter(2, [330, 2_000], "bandpass", fs=instruments.SR, output="sos"), answer, axis=1)
    answer = resample_poly(answer, 1, 6, axis=1)[:, :ROOM_COUNT] * 6
    flat = answer * np.exp(np.arange(ROOM_COUNT) / ROOM_RATE / ROOM_FADE)
    most = np.abs(flat).max()
    return struct.pack("<f", most / 127) + np.round(flat * 127 / most).astype("i1").tobytes()


if __name__ == "__main__":
    FOLDER.mkdir(parents=True, exist_ok=True)
    if sys.argv[1] == "room":
        (FOLDER / "room.bin").write_bytes(room())
    folder, songs = sys.argv[1], sys.argv[2:]
    for song in songs:
        made = Heard(folder, song).list()
        (FOLDER / f"{song}.notes").write_bytes(made)
        _, _, kinds, notes = unpack(made)
        print(f"{song}: {len(notes)} notes, {len(kinds)} different, {len(made) / 1000:.1f} KB")
