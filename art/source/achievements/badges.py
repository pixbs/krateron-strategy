"""Draws look/badges.png: frames for the pictures of the achievements, built from what the game has already.
Nothing is drawn by hand and nothing is stretched: one pixel here is one pixel of the game. python -I badges.py

The parts: tiles, units and signs from crates/kit/sprites. The hexagon, the burst and the star are those of
crates/kit/src/shape.rs, a thing stands out of its hexagon as in `looks_out` of crates/game/src/map.rs. The characters are
carved from their solids at half the size of a talk, by figure.mjs. planet.png is a planet of the scene `map`."""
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


def looks_out(p, x, y, r, face, thing):
    """map.rs: a thing on a hexagon. Above its middle it may stand out, below it ends with the hexagon.
    New here: it stands out only over the two upper edges, the upright sides keep their border."""
    hexagon(p, x, y, r, face, "n")
    before = [row[:] for row in p]
    thing(p, x, y, r)
    inner, wide = in_hexagon(r), int(r * 0.866)
    is_ = lambda i, j: inner(i - (r - 0.5), j - (r - 0.5))
    for py in range(N):
        for px in range(N):
            i, j = px - (x - r), py - (y - r)
            within = is_(i, j) and is_(i - 1, j) and is_(i + 1, j) and is_(i, j - 1) and is_(i, j + 1)
            if not within and (j >= r / 2 or not (r - wide < i < r + wide - 1)):
                p[py][px] = before[py][px]


# ---- The six things. Each is a function that draws itself on a hexagon at x, y with radius r.

def tile(rows, paint=None):
    """As map.rs places it: the front corner of the tile two thirds down the hexagon."""
    return lambda p, x, y, r: draw(p, rows, x - len(rows[0]) // 2, y + round(r * 2 / 3) - len(rows), paint or {"o": "r"})


def carved(name, mood, right=0, fixed=None):
    """A character from its solid, at half the size of a talk, whole: figure.mjs. Carved twice: the second time so
    high that the top of its head lies one pixel below the edge of the picture. `fixed`: middle and paint of a
    figure with painted cloth, which cannot be moved up."""
    def once(*more):
        made = subprocess.run(["node", "figure.mjs", name, mood, str(right), *map(str, more)], cwd=HERE,
                              env={**os.environ, "BIG": "0.5"}, check=True, capture_output=True, text=True)
        return json.loads(made.stdout)
    if fixed:
        return once(*fixed)
    top = next(j for j, row in enumerate(once(80)) if row.strip("."))
    return once(80 - 2 * (top - 1))


def figure(rows):
    """A character stands in the middle of the picture and fills it down to the lower edge."""
    return lambda p, x, y, r: draw(p, rows, x - len(rows[0]) // 2, 0, {})


def middle(rows):
    return lambda p, x, y, r: draw(p, rows, x - len(rows[0]) // 2, y - len(rows) // 2, {})


def cut_out(file):
    im = Image.open(HERE / file).convert("RGB")
    mid = (im.width - 1) / 2
    return ["".join(NAME[im.getpixel((x, y))] if math.hypot(x - mid, y - mid) <= im.width / 2 else "." for x in range(im.width)) for y in range(im.height)]


def things():
    return [
        ("hood", "A favour for Hood", "g", figure(carved("hood", "calm", 0, (46, 17)))),
        ("busy", "Busy turn", "g", tile(UNITS["unit-3"])),
        ("spires", "Count the spires", "g", tile(FIGURES["skill-harvest"])),
        ("twentyone", "Twenty-one", "g", figure(carved("ring", "glad"))),
        ("sharpest", "Sharpest", "g", figure(carved("hat", "surprise"))),
        ("week", "This week", "n", middle(cut_out("planet.png"))),
    ]


# ---- The frames. Each gets the face of the hexagon and the thing.

def plate(face, thing):
    """1 Plate: the hexagon of "You have", nothing more."""
    p = new("n")
    looks_out(p, 32, 34, 30, face, thing)
    return p


def key(face, thing):
    """2 Key: a key of the game around it, shade with a light edge."""
    p = new("n")
    hexagon(p, 32, 32, 32, "s", "g")
    looks_out(p, 32, 33, 27, face, thing)
    return p


def seal(face, thing):
    """3 Seal: the star of Win behind it."""
    p = new("n")
    burst(p, 32, 32, 32, "w", "n")
    looks_out(p, 32, 33, 25, face, thing)
    return p


def rays(face, thing):
    """4 Star: the star of the keys behind it, a snow rim around the hexagon."""
    p = new("n")
    star(p, 32, 32, 32, "w")
    hexagon(p, 32, 32, 26, "w", "n")
    looks_out(p, 32, 33, 23, face, thing)
    return p


FRAMES = [("plate", "1 Plate", plate), ("key", "2 Key", key), ("seal", "3 Seal", seal), ("star", "4 Star", rays)]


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
    big, small, six = letters("letters-big.txt"), letters("letters.txt"), things()
    row = 60 + BIG + 12 + SMALL + GAP * 2
    sheet = Image.new("RGB", (GAP + len(six) * (BIG + GAP), 48 + len(FRAMES) * row + 28), GROUND)
    for i, (_, name, _, _) in enumerate(six):
        word(sheet, small, name, GAP + i * (BIG + GAP), 18, 2, "g")
    (HERE / "look/badges").mkdir(parents=True, exist_ok=True)
    for k, (key_, title, frame) in enumerate(FRAMES):
        y = 56 + k * row
        word(sheet, big, title, GAP, y, 2)
        for i, (name, _, face, thing) in enumerate(six):
            im = image(frame(face, thing))
            im.save(HERE / f"look/badges/{key_}-{name}.png", optimize=True)
            x = GAP + i * (BIG + GAP)
            sheet.paste(im.resize((BIG, BIG), Image.NEAREST), (x, y + 60))
            for j, grey in enumerate((False, True)):
                round_, mask = circle(im, grey)
                sheet.paste(round_, (x + j * (SMALL + 16), y + 60 + BIG + 12), mask)
    word(sheet, small, "Below each: in a circle at 60 points, and grey, as before it is achieved.", GAP, sheet.height - 40, 2, "g")
    sheet.save(HERE / "look/badges.png", optimize=True)
