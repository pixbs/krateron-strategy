"""Draws look/badges.png: frames for the pictures of the achievements, built from what the game has already.
Nothing is drawn by hand and nothing is stretched: one pixel here is one pixel of the game. python -I badges.py

The parts: tiles, units and signs from crates/kit/sprites. The hexagon, the burst and the star are those of
crates/kit/src/shape.rs, a thing stands out of its hexagon as in `looks_out` of crates/game/src/map.rs. The characters are
carved from their solids at half the size of a talk, by figure.mjs. planet-1 to 3 are planets of the scene `map`, phone, cut from its look picture at a third of its size."""
import json, math, os, re, subprocess
from pathlib import Path
from PIL import Image, ImageDraw

HERE = Path(__file__).parent
SPRITES = HERE / "../../../crates/kit/sprites"
TONES = {"n": (12, 10, 30), "s": (54, 58, 130), "g": (95, 152, 168), "w": (239, 249, 247),
         "r": (255, 59, 59), "b": (31, 125, 255), "d": (33, 31, 80), "t": (74, 104, 150), "p": (143, 186, 196), "f": (195, 220, 223)}
NAME = {v: k for k, v in TONES.items()}
GROUND, N = (40, 40, 44), 64


def sprites(file):
    found, name = {}, None
    for line in (SPRITES / file).read_text().split("\n"):
        if re.fullmatch(r"[a-z0-9-]+ \d+ \d+", line):
            name = line.rsplit(" ", 2)[0]
            found[name] = []
        elif line and name:
            found[name].append(line)
    return found


def letters(file):
    found = {}
    for block in (SPRITES / file).read_text().split("\n\n"):
        head, *rows = block.strip("\n").split("\n")
        found[head.rsplit(" ", 2)[0]] = rows
    return found


TILES, UNITS, FIGURES = sprites("tiles.txt"), sprites("units.txt"), sprites("figures.txt")
SIGNS, SMALL_SIGNS = sprites("signs-big.txt"), sprites("signs.txt")


def new(tone):
    return [[tone] * N for _ in range(N)]


def put(p, x, y, t):
    if 0 <= x < N and 0 <= y < N:
        p[y][x] = t


def trace(p, left, top, wide, high, inside, face, border):
    """shape.rs: fills what lies inside, a pixel is border if one of the four beside it lies outside."""
    is_ = lambda x, y: inside(x - (wide / 2 - 0.5), y - (high / 2 - 0.5))
    for y in range(high):
        for x in range(wide):
            if is_(x, y):
                within = is_(x - 1, y) and is_(x + 1, y) and is_(x, y - 1) and is_(x, y + 1)
                put(p, left + x, top + y, face if within else border)


def in_hexagon(r):
    return lambda x, y: abs(x) <= r * 0.866 and abs(y) + abs(x) * 0.5774 <= r


def hexagon(p, x, y, r, face, border):
    trace(p, x - r, y - r, 2 * r, 2 * r, in_hexagon(r), face, border)


def burst(p, x, y, radius, face, border):
    """The star of Win: eight wide points."""
    turned, sin, cos = math.sqrt(0.5), math.sin(math.pi / 8), math.cos(math.pi / 8)
    near = [radius * 0.8 * cos, radius * 0.8 * sin]
    def inside(x, y):
        long, short = max(abs(x), abs(y)), min(abs(x), abs(y))
        if short * cos > long * sin:
            long, short = (long + short) * turned, (long - short) * turned
        return short * (radius - near[0]) <= near[1] * (radius - long)
    far = math.ceil(radius)
    trace(p, x - far, y - far, 2 * far, 2 * far, inside, face, border)


def star(p, x, y, radius, tone):
    """The star of the keys. Its rim of night is left out: it stands on night."""
    for radius, tone in ((radius, tone),):
        near = radius * 0.22 * math.sqrt(0.5)
        inside = lambda x, y: min(abs(x), abs(y)) * (radius - near) <= near * (radius - max(abs(x), abs(y)))
        far = math.ceil(radius)
        trace(p, x - far, y - far, 2 * far, 2 * far, inside, tone, tone)


def draw(p, rows, x, y, paint):
    for j, row in enumerate(rows):
        for i, c in enumerate(row):
            if c != ".":
                put(p, x + i, y + j, paint.get(c, c))


def rim(p, x, y, r, bands):
    """A hexagon with lines around it, each as thick as said, from the outside in. Every line is the border that
    shape.rs draws, taken off again and again, so all are equally thick on every side. Gives what is left inside."""
    inner = in_hexagon(r)
    left = {(x - r + i, y - r + j) for i in range(2 * r) for j in range(2 * r) if inner(i - (r - 0.5), j - (r - 0.5))}
    for tone, thick in bands:
        for _ in range(thick):
            edge = {(i, j) for (i, j) in left if not {(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)} <= left}
            for i, j in edge:
                put(p, i, j, tone)
            left -= edge
    return left


def looks_out(p, x, y, r, bands, face, thing, over=True):
    """map.rs: a thing on a hexagon. Above its middle it may stand out, below it ends with the hexagon.
    New here: it stands out only above the two upper corners, the upright sides keep their lines.
    `over`: false for what floats in space, it stays inside."""
    window = rim(p, x, y, r, bands)
    for i, j in window:
        put(p, i, j, face)
    before = [row[:] for row in p]
    thing(p, x, y, r)
    for py in range(N):
        for px in range(N):
            if (px, py) not in window and not (over and py < y - r / 2):
                p[py][px] = before[py][px]


# ---- The six things. Each is a function that draws itself on a hexagon at x, y with radius r.

def tile(rows, paint=None):
    """As map.rs places it: the front corner of the tile two thirds down the hexagon."""
    return lambda p, x, y, r: draw(p, rows, x - len(rows[0]) // 2, y + round(r * 2 / 3) - len(rows), paint or {"o": "r"})


def carved(name, big=0.5, **how):
    """A character from its solid, whole, in a mood and from a side: figure.mjs. `big`: 1 is half the size of a
    talk on a phone, the nearest that fits, so that the wave in a face can be read. Never stretched: carved so.
    Carved twice: the second time so high that the top of its head lies one pixel below the edge of the picture.
    Hood in his painted cloth cannot be moved up: his middle stays where a talk has it."""
    def once(**more):
        made = subprocess.run(["node", "figure.mjs", name, *(f"{k}={v}" for k, v in {**how, **more}.items())], cwd=HERE,
                              env={**os.environ, "BIG": str(big)}, check=True, capture_output=True, text=True)
        return json.loads(made.stdout)
    if name == "hood" and "yaw" not in how:
        return once(middle=46)
    top = next(j for j, row in enumerate(once(middle=80)) if row.strip("."))
    return once(middle=80 - round((top - 1) / big))


def figure(rows):
    """A character stands in the middle of the picture, the top of its head one pixel below the edge."""
    top = next(j for j, row in enumerate(rows) if row.strip("."))
    return lambda p, x, y, r: draw(p, rows, x - len(rows[0]) // 2, 1 - top, {})


def middle(rows):
    return lambda p, x, y, r: draw(p, rows, x - len(rows[0]) // 2, y - len(rows) // 2, {})


def cut_out(file):
    """A planet of the map with its first ring: round its land, red and blue, and three pixels more."""
    im = Image.open(HERE / file).convert("RGB")
    tone = lambda x, y: NAME[im.getpixel((x, y))]
    land = [(x, y) for x in range(8, im.width - 8) for y in range(8, im.height - 8) if tone(x, y) in "rb"]
    mx, my = (min(x for x, _ in land) + max(x for x, _ in land)) / 2, (min(y for _, y in land) + max(y for _, y in land)) / 2
    radius = max(math.hypot(x - mx, y - my) for x, y in land) + 3
    return ["".join(tone(x, y) if math.hypot(x - mx, y - my) <= radius else "." for x in range(im.width)) for y in range(im.height)]


def planets(files):
    """Planets of the map, won: red is the player's land."""
    spots = {1: [(0, 0)], 3: [(-8, -9), (9, -3), (-3, 10)]}[len(files)]
    def thing(p, x, y, r):
        for file, (dx, dy) in zip(files, spots):
            rows = cut_out(file)
            draw(p, rows, x + dx - len(rows[0]) // 2, y + dy - len(rows) // 2, {})
    return thing


def taken(p, x, y, r):
    """Three units of a rival, rank 1 to 3, as the signs over a tile, under the sign "a tap takes it"."""
    tile(TILES["plain"])(p, x, y, r)
    for name, dx, dy in (("rank-2", -11, -27), ("rank-1", -22, -9), ("rank-3", 0, -9)):
        draw(p, SIGNS[name], x + dx, y + dy, {"o": "b"})
    draw(p, SMALL_SIGNS["target"], x - 6, y - 14, {})


# name, what it is called, the face of the hexagon, the thing, a small key at the lower right, may it stand out
def things():
    three = planets(["planet-2.png", "planet-3.png", "planet-1.png"])
    return [
        ("hood", "A favour for Hood", "g", figure(carved("hood", 0.75, mood="glad", right=-8)), None, True),
        ("busy", "Busy turn", "g", taken, None, True),
        ("spires", "Count the spires", "g", tile(FIGURES["skill-harvest"]), None, True),
        ("twentyone", "Twenty-one", "n", three, None, False),
        ("sharpest", "Sharpest", "n", three, "hard", False),
        ("week", "This week", "n", planets(["planet-1.png"]), None, False),
    ]


def galaxies():
    """Who speaks for a galaxy stands on the picture of its last win, in the mood of its story."""
    return [
        ("tuff", "One people", "g", figure(carved("ring", 0.625, mood="glad")), None, True),
        ("galena", "Switched off", "g", figure(carved("lid", 0.625, mood="low")), None, True),
        ("amber", "Next in line", "g", figure(carved("cap", 0.625, mood="calm", yaw=0)), None, True),
        ("flint", "Good neighbours", "g", figure(carved("harp", 0.625, mood="glad")), None, True),
        ("granite", "Walls tested", "g", figure(carved("hat", 0.625, mood="surprise")), None, True),
        ("late", "Not today", "g", figure(carved("hood", 0.75, mood="surprise", yaw=-0.46)), None, True),
    ]


def moods():
    return [(mood, "Hood, " + mood, "g", figure(carved("hood", 0.75, mood=mood, right=-8)), None, True)
            for mood in ("calm", "low", "think", "surprise", "angry", "alarm")]


def sides():
    return [(f"{name}{i}", says, "g", figure(carved(name, big, yaw=yaw)), None, True) for i, (name, says, big, yaw) in enumerate((
        ("hood", "Hood, front", 0.75, 0), ("hood", "Hood, from the left", 0.75, -0.46), ("ring", "Ring, from the left", 0.625, -0.36),
        ("hat", "Commander, front", 0.625, 0), ("cap", "Officer, from the left", 0.625, -0.42), ("lid", "Machine, front", 0.625, 0)))]


# ---- The frame: a white hexagon. Two ways to read "a double border".

ONE = [("w", 2), ("n", 1)]
TWO = [("w", 1), ("n", 1), ("w", 1), ("n", 1)]


def badge(bands, face, thing, mark=None, over=True):
    p = new("n")
    looks_out(p, 32, 34, 29, bands, face, thing, over)
    if mark:
        hexagon(p, 50, 52, 10, "s", "n")
        sign = SMALL_SIGNS[mark]
        draw(p, sign, 50 - len(sign[0]) // 2, 52 - len(sign) // 2, {"n": "w"})
    return p


ROWS = [("band", "A white band, a dark line", ONE, things), ("lines", "Two white lines", TWO, things),
        ("band", "The six galaxies, in the white band", ONE, galaxies), ("band", "Hood in his moods", ONE, moods),
        ("band", "From other sides", ONE, sides)]


# ---- The sheet.

def image(p):
    im = Image.new("RGB", (N, N))
    im.putdata([TONES[c] for row in p for c in row])
    return im


def word(sheet, letters, text, x, y, size, tone="w"):
    for c in text:
        rows = letters["space" if c == " " else c]
        mark = Image.new("RGB", (len(rows[0]), len(rows)), GROUND)
        for j, row in enumerate(rows):
            for i, ch in enumerate(row):
                if ch == "n":
                    mark.putpixel((i, j), TONES[tone])
        sheet.paste(mark.resize((mark.width * size, mark.height * size), Image.NEAREST), (x, y))
        x += (len(rows[0]) + (2 if len(rows) > 13 else 1)) * size


def circle(im, grey, small=120):
    # A store takes the picture at 1024 and shows it small: 60 points are 120 pixels on a phone.
    out = im.resize((1024, 1024), Image.NEAREST).resize((small, small), Image.LANCZOS)
    mask = Image.new("L", (small * 4, small * 4), 0)
    ImageDraw.Draw(mask).ellipse((0, 0, small * 4 - 1, small * 4 - 1), fill=255)
    return (out.convert("L").convert("RGB") if grey else out), mask.resize((small, small), Image.LANCZOS)


BIG, SMALL, GAP = 256, 120, 24

if __name__ == "__main__":
    big, small = letters("letters-big.txt"), letters("letters.txt")
    row = 84 + BIG + 12 + SMALL + GAP
    sheet = Image.new("RGB", (GAP + 6 * (BIG + GAP), 16 + len(ROWS) * row + 40), GROUND)
    (HERE / "look/badges").mkdir(parents=True, exist_ok=True)
    made = {}
    for k, (key_, title, bands, which) in enumerate(ROWS):
        y = 16 + k * row
        word(sheet, big, title, GAP, y, 2)
        made[which] = made.get(which) or which()
        for i, (name, says, face, thing, mark, over) in enumerate(made[which]):
            im = image(badge(bands, face, thing, mark, over))
            im.save(HERE / f"look/badges/{key_}-{name}.png", optimize=True)
            x = GAP + i * (BIG + GAP)
            word(sheet, small, says, x, y + 56, 2, "g")
            sheet.paste(im.resize((BIG, BIG), Image.NEAREST), (x, y + 84))
            for j, grey in enumerate((False, True)):
                round_, mask = circle(im, grey)
                sheet.paste(round_, (x + j * (SMALL + 16), y + 84 + BIG + 12), mask)
    word(sheet, small, "Below each: in a circle at 60 points, and grey, as before it is achieved.", GAP, sheet.height - 36, 2, "g")
    sheet.save(HERE / "look/badges.png", optimize=True)
