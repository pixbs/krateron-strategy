"""Writes down the notes of an approved song as they were played: for the crate `music`, which plays them again.

    python notes.py <folder> <song> ...      crates/music/notes/<song>.notes, and the approved song in <folder>
    python notes.py room                     crates/music/notes/room.bin

It runs the song and listens in on its instruments, its tape and its mix. The numbers of a list are little endian:
    count u32       samples of a round at 32,000 a second
    stems u8, chances u8, kinds u16, notes u16
    lift, before, after f32     the lift above 1,500 Hz, and the volume before and after the levelling, as factors
    stem            volume f32, share of it that goes into the room f32
    chance          state u128, step u128 of a generator PCG64
    kind            who u8 (instrument, and its stem in the upper three bits), strength u8, height u16, length u16, a u8, b u8,
                    its chance u8 (255: it has none), and if it has one, how many numbers were drawn before it u32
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
PLAYERS = "keys stone glass breath pluck hush stamp clack pour speak vibes page desk seal harp horn skin halo".split()
# Chance is heard in these, so each note has its own. Of the others one is made for all notes that are alike.
OWN = ["stone", "glass", "vibes", "breath", "hush", "page", "horn"]
# A harder stroke sounds different, not only louder. What is within a twelfth of an octave of strength is made once.
FINE = 12
ROOM_RATE, ROOM_COUNT, ROOM_FADE = 8_000, 3_200, 0.083


def strength_of(value):
    return 2 ** ((value - 128) / FINE)


def level(gain):
    """Loudness as a byte: a quarter of a decibel each, 0 is silence."""
    return 0 if gain < 2e-3 else int(np.clip(round(80 * np.log10(gain)) + 216, 1, 255))


def kind_of(name, args):
    """What makes this sound differ from others of its instrument: strength, height, length and two numbers of its own."""
    hit = args.get("strength", 1.0)
    # The others are the same, only louder.
    step = round(FINE * np.log2(hit)) + 128 if name in ("keys", "stone", "pluck", "vibes", "harp") else 128
    a, b = 0, 0
    match name:
        case "keys":
            a, b = args["rise"] * 1_000, args["ring"] * 100
        case "stone":
            a, b = args["ring"] * 100, args.get("dull", 0) / 100
        case "breath" | "halo":
            a, b = args["rise"] * 10, args["fall"] * 10
        case "page":
            # The coin of its first fold may have been thrown with the last one of the page before.
            a, b = args["way"] > 0, args["coin"]
        case "harp":
            a = args["lift"] * 1_000
        case "skin":
            a = args["low"]
        case "stamp" | "clack" | "pour" | "speak":
            b = args.get("speed", 1) * 200
    kind = (name, step, round(args.get("freq", 0) * 64), round(args.get("seconds", 0) * 1_000), round(a), round(b))
    return kind, hit / strength_of(step)


def original(chances, who, step, height, length, a, b, row, drawn=0):
    """The sound of a kind, as the instrument in Python makes it."""
    freq, seconds, strength = height / 64, length / 1_000, strength_of(step)
    source = np.random.PCG64()
    if row != NONE:
        source.state = source.state | {"state": dict(zip(("state", "inc"), chances[row]))}
        source.advance(drawn)
    rng = np.random.Generator(source)
    match PLAYERS[who & 31]:
        case "keys":
            return instruments.keys(rng, freq, seconds, strength, a / 1_000, b / 100)
        case "stone":
            sound = instruments.stone(rng, freq, strength, a / 100)
            return instruments.dull(sound, b * 100) if b else sound
        case "breath" | "halo" as name:
            # `breath` in two parts: the air around its tone, for one side, and what lies above it, which nobody can tell apart.
            pipe = lambda freq, size: (lambda air: air / air.std())(instruments.noise(rng, size, freq * 0.87, freq * 1.13))
            t = instruments.clock(seconds)
            if name == "breath":
                out = pipe(freq, t.size)
            else:
                half = (t.size + 1) // 2
                there = 0.12 * instruments.noise(rng, half, 500, 3_000) + 0.35 * pipe(2 * freq, half) + 0.12 * pipe(3 * freq, half)
                out = np.stack([np.append(there, there[::-1]), np.append(there[::-1], there)])[:, : t.size]
            return out * instruments.swell(t, a / 10, seconds - b / 10, b / 10)
        case "hush":
            return instruments.hush(rng, seconds)
        case "page":
            if b:
                source.state = source.state | {"has_uint32": 1, "uinteger": (b - 1) << 31}
            return instruments.page(rng, 1 if a else -1)
        case "harp":
            return instruments.harp(rng, freq, seconds, strength, a / 1_000)
        case "pluck":
            return instruments.pluck(rng, freq, strength)
        case "glass" | "vibes" | "horn" as name:
            return getattr(instruments, name)(rng, freq, seconds, strength)
        case "desk" | "seal" as name:
            return getattr(instruments, name)()
        case "skin":
            return instruments.skin(bool(a))
        case name:
            what = {"stamp": (), "clack": (freq,), "pour": (seconds,), "speak": (freq, seconds)}[name]
            whole = getattr(instruments, name)(*what)
            return whole if b == 200 else np.interp(np.arange(0, whole.size - 1, b / 200), np.arange(whole.size), whole)


def distance(old, new):
    """How many numbers a generator has drawn from one state to a later one."""
    (now, step), by, bit, count = old, 0x2360ED051FC65DA44385DF649FCCF645, 1, 0
    while now != new:
        if (now ^ new) & bit:
            now, count = (now * by + step) % 2**128, count | bit
        step, by, bit = (by + 1) * step % 2**128, by * by % 2**128, bit << 1
    return count


FORMS = "<2f", "<16s16s", "<BBHHBBB", "<HHBB"
NONE = 255


def pack(head, stems, chances, kinds, notes):
    """A list as bytes. `notes`: at which sample, kind, left, right."""
    rows, now = [], 0
    for at, *rest in sorted(notes):
        # A long rest is a note without a sound.
        while at - now > 65_535:
            rows.append((65_535, 0, 0, 0))
            now += 65_535
        rows.append((at - now, *rest))
        now = at
    tables = stems, [[number.to_bytes(16, "little") for number in row] for row in chances], kinds, rows
    out = struct.pack("<IBBHH3f", head[0], *map(len, tables), *head[1:])
    # A kind with a chance is four bytes longer than its form.
    form_of = lambda form, row: form + "I" * (len(row) == 8)
    return out + b"".join(struct.pack(form_of(form, row), *row) for form, table in zip(FORMS, tables) for row in table)


def unpack(made):
    count, *sizes, lift, before, after = struct.unpack_from("<IBBHH3f", made)
    at, tables = struct.calcsize("<IBBHH3f"), []
    for form, rows in zip(FORMS, sizes):
        tables.append([])
        for _ in range(rows):
            row = struct.unpack_from(form, made, at)
            at += struct.calcsize(form)
            if form == FORMS[2] and row[-1] != NONE:
                row += struct.unpack_from("<I", made, at)
                at += 4
            tables[-1].append(row)
    tables[1] = [tuple(int.from_bytes(number, "little") for number in row) for row in tables[1]]
    times = np.cumsum([note[0] for note in tables[3]])
    tables[3] = [(int(at), *rest) for at, (_, *rest) in zip(times, tables[3]) if any(rest[1:])]
    return [count, lift, before, after], *tables


class Heard:
    """A song that is played while somebody writes."""

    def __init__(self, folder, song):
        self.notes, self.last, self.loud, self.states = [], None, [], []
        # What a song does to a sound before it lies on the tape.
        dull, slow, noise, new = instruments.dull, np.interp, instruments.noise, np.random.default_rng
        instruments.noise = lambda rng, *what: self.states.append(rng.bit_generator.state) or noise(rng, *what)
        np.random.default_rng = lambda *seed: self.begun(new(*seed))
        instruments.dull = lambda x, above, order=2: self.changed(x, dull(x, above, order), dull=above)
        np.interp = lambda at, points, x, **how: self.changed(x, slow(at, points, x, **how), speed=at[1] - at[0])
        saved = {name: getattr(instruments, name) for name in PLAYERS if name != "halo"}, studio.Tape.put, studio.finish, studio.lufs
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
        instruments.dull, np.interp, instruments.noise, np.random.default_rng = dull, slow, noise, new

    def listen(self, name, make):
        shape = inspect.signature(make)

        def play(*what, **how):
            bound = shape.bind(*what, **how)
            bound.apply_defaults()
            args = dict(bound.arguments)
            # Its generator, at each noise it asks for: the first state is that of the note.
            self.states = [args.pop("rng").bit_generator.state] if "rng" in args else []
            sound = make(*what, **how)
            if name == "page":
                coin = self.states[0]
                args["coin"] = coin["has_uint32"] * (1 + (coin["uinteger"] >> 31))
            self.last = name, args, sound, self.states
            return sound

        return play

    def begun(self, rng):
        """Some instruments bring a chance of their own, which is the same each time."""
        self.states = self.states or [rng.bit_generator.state]
        return rng

    def changed(self, sound, now, **how):
        """Remembers a change if it is one to the last sound, louder or softer."""
        name, args, raw, states = self.last or (None, {}, None, [])
        if raw is not None and np.shape(sound) == raw.shape:
            loud = (sound * raw).sum() / (raw**2).sum()
            if np.allclose(sound, raw * loud, atol=1e-9):
                self.last = name, args | how, now / loud, states
        return now

    def put(self, put, tape, stem, seconds, sound):
        name, args, raw, states = self.last
        pair, own = (np.stack([x, x]) if x.ndim == 1 else x for x in (sound * (np.sqrt(0.5) if sound.ndim == 1 else 1), raw))
        gains = (pair * own).sum(axis=1) / (own**2).sum(axis=1)
        left = ((pair - gains[:, None] * own) ** 2).sum() / (pair**2).sum()
        assert left < 1e-6, f"{name} at {seconds:.1f} s was changed on its way to the tape"
        states = states or [None]
        parts = [(name, states[0], gains)]
        if name == "breath":
            # The first noise of each side is the air around the tone. What lies above it is the same for all of one height.
            parts = [(name, states[1], (gains[0], 0)), (name, states[5], (0, gains[1])), ("halo", states[2], gains)]
        for name, state, gains in parts:
            self.notes.append((stem, name, args, state, seconds, gains))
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
        kinds, rows, chances = {}, [], {}
        for stem, name, args, state, seconds, gains in self.notes:
            kind, more = kind_of(name, args)
            chance = (NONE,)
            if state and name != "keys":
                state, step = state["state"].values()
                begin = chances.setdefault(step, (state, step))
                chance = list(chances).index(step), distance(begin, state)
            key = self.stems.index(stem) << 5 | PLAYERS.index(name), *kind[1:]
            number, _ = kinds.setdefault((key, chance if name in OWN else None), (len(kinds), (*key, *chance)))
            rows.append((round(seconds * RATE) % self.count, number, level(gains[0] * more), level(gains[1] * more)))
        return pack([self.count, *self.master], self.volumes, [*chances.values()], [kind for _, kind in kinds.values()], rows)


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
        *_, kinds, notes = unpack(made)
        print(f"{song}: {len(notes)} notes, {len(kinds)} different, {len(made) / 1000:.1f} KB")
