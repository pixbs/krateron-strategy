"""Draws the pictures of the achievements, look/badges/<id>.png, and all of them on look/sheet.png.
Nothing is drawn by hand and nothing is stretched: one pixel here is one pixel of the game. python -I badges.py
It stops with a list when a picture is cut where it should not be: README.md, "Never".

The parts: tiles, units and signs from crates/kit/sprites. The hexagon is that of crates/kit/src/shape.rs, a thing
stands out of it as in `looks_out` of crates/game/src/map.rs. The characters are carved from their solids by
figure.mjs. planet-1 to 3 are planets of the scene `map`, phone, cut from its look picture at a third of its size.
clouds is cut from that of the scene `fog-before`, phone."""
import json, math, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from PIL import Image, ImageDraw

HERE = Path(__file__).parent
SPRITES = HERE / "../../../crates/kit/sprites"
TONES = {"n": (12, 10, 30), "s": (54, 58, 130), "g": (95, 152, 168), "w": (239, 249, 247),
         "r": (255, 59, 59), "y": (255, 194, 46), "e": (53, 207, 110), "b": (31, 125, 255),
         "d": (33, 31, 80), "t": (74, 104, 150), "p": (143, 186, 196), "f": (195, 220, 223)}
NAME = {v: k for k, v in TONES.items()}
GROUND = (40, 40, 44)
# The picture, the middle and the radius of the hexagon, its lines from the outside in, the row of its upper corners.
N, X, Y, R, BANDS = 64, 32, 34, 29, [("w", 2), ("n", 1)]
CORNER = Y - R / 2


def sprites(file):
    found, name = {}, None
    for line in (SPRITES / file).read_text("utf8").split("\n"):
        if re.fullmatch(r"[a-z0-9-]+ \d+ \d+", line):
            name = line.rsplit(" ", 2)[0]
            found[name] = []
        elif line and name:
            found[name].append(line)
    return found


def letters(file):
    found = {}
    for block in (SPRITES / file).read_text("utf8").split("\n\n"):
        head, *rows = block.strip("\n").split("\n")
        found[head.rsplit(" ", 2)[0]] = rows
    return found


TILES, UNITS, FIGURES = sprites("tiles.txt"), sprites("units.txt"), sprites("figures.txt")
SIGNS, SMALL = sprites("signs-big.txt"), sprites("signs.txt")


def in_hexagon(r):
    return lambda x, y: abs(x) <= r * 0.866 and abs(y) + abs(x) * 0.5774 <= r


def hexagon(x, y, r):
    """shape.rs: the pixels of a hexagon on a point."""
    inner = in_hexagon(r)
    return {(x - r + i, y - r + j) for i in range(2 * r) for j in range(2 * r) if inner(i - (r - 0.5), j - (r - 0.5))}


def lines(p, left, bands):
    """Lines around a shape, each as thick as said, from the outside in. Every line is the border that shape.rs
    draws, taken off again and again, so all are equally thick on every side. Gives what is left inside."""
    left = set(left)
    for tone, thick in bands:
        for _ in range(thick):
            edge = {(i, j) for (i, j) in left if not {(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)} <= left}
            for i, j in edge:
                if 0 <= i < N and 0 <= j < N:
                    p[j][i] = tone
            left -= edge
    return left


# ---- Things. Each is a layer, pixel to tone, and the pixels where its own picture ends.

def sprite(rows, x, y, paint=None):
    return {(x + i, y + j): (paint or {}).get(c, c) for j, row in enumerate(rows) for i, c in enumerate(row) if c != "."}


def tile(rows, paint=None):
    """As map.rs places it: the front corner of the tile two thirds down the hexagon. What is too high comes down."""
    return sprite(rows, X - len(rows[0]) // 2, max(1, Y + round(R * 2 / 3) - len(rows)), paint or {"o": "r"}), set()


def pieces(layer):
    """What hangs together in a layer, each piece by itself, the largest first."""
    left, found = dict(layer), []
    while left:
        piece, ends = {}, [next(iter(left))]
        while ends:
            x, y = ends.pop()
            if (x, y) in left:
                piece[x, y] = left.pop((x, y))
                ends += (x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)
        found.append(piece)
    return sorted(found, key=len, reverse=True)


def in_clouds(rows):
    """The same under the clouds of a planet in fog: the largest piece of them in clouds.png goes over it."""
    im = Image.open(HERE / "clouds.png").convert("RGB")
    sky = {(x, y): NAME[im.getpixel((x, y))] for x in range(N) for y in range(N)}
    layer, ends = tile(rows)
    return {**layer, **pieces({q: tone for q, tone in sky.items() if tone in "fp"})[0]}, ends


def over_land(*signs, land="plain"):
    """Signs as they stand over a tile: (name, tone of its side, right, down from the middle). Big ones, or small."""
    layer = dict(tile(TILES[land])[0]) if land else {}
    for name, tone, dx, dy in signs:
        rows = SMALL[name[1:]] if name.startswith("-") else SIGNS[name]
        layer.update(sprite(rows, X + dx, Y + dy, {"o": tone}))
    return layer, set()


def cut_out(file):
    """A planet of the map: round its land, red and blue, and its rim."""
    im = Image.open(HERE / file).convert("RGB")
    tone = lambda x, y: NAME[im.getpixel((x, y))]
    land = [(x, y) for x in range(8, im.width - 8) for y in range(8, im.height - 8) if tone(x, y) in "rb"]
    mx, my = (min(x for x, _ in land) + max(x for x, _ in land)) / 2, (min(y for _, y in land) + max(y for _, y in land)) / 2
    radius = max(math.hypot(x - mx, y - my) for x, y in land) + 1.5
    return {(math.floor(x - mx), math.floor(y - my)): tone(x, y) for x in range(im.width) for y in range(im.height)
            if math.hypot(x - mx, y - my) <= radius}


def planets(*spots):
    """Planets of the map, won: red is the player's land. (number of the planet, right, down from the middle)."""
    layer = {}
    for number, dx, dy in spots:
        layer.update({(X + dx + x, Y + dy + y): t for (x, y), t in cut_out(f"planet-{number}.png").items()})
    return layer, set()


CARVED = {}


def carved(name, big, **how):
    """A character from its solid, whole, in a mood and from a side: figure.mjs. `big`: how near, 1 is half the
    size of a talk on a phone. Never stretched: carved so. Carved twice: the second time so high that the top of
    its head lies at the upper edge. Below 0.5 the carved picture would end above the lower edge of the hexagon. Hood in his painted cloth cannot be moved up: his middle stays."""
    def once(**more):
        made = subprocess.run(["node", "figure.mjs", name, *(f"{k}={v}" for k, v in {**how, **more}.items())], cwd=HERE,
                              env={**os.environ, "BIG": str(big)}, check=True, capture_output=True, text=True)
        return json.loads(made.stdout)
    key = (name, big, *sorted(how.items()))
    if key not in CARVED:
        if name == "hood" and "yaw" not in how:
            CARVED[key] = once(middle=46)
        else:
            top = next(j for j, row in enumerate(once(middle=80)) if row.strip("."))
            CARVED[key] = once(middle=80 - round((top - 1) / big))
    return CARVED[key]


def person(name, mood="calm", yaw=None):
    """A character as near as it can be while its head is whole. Its head stands out of the hexagon, one pixel
    below the upper edge of the picture, or a little lower. It is never set down into the hexagon: a hat too wide
    stands out over the frame, as map.rs lets it. From 0.625 on a mood can be read in the wave.
    A mood is a loop of poses: the first that fits is taken."""
    how = {"mood": mood, **({} if yaw is None else {"yaw": yaw})}
    def placed(big, down, step):
        rows = carved(name, big, **how, step=step)
        top = next(j for j, row in enumerate(rows) if row.strip("."))
        head = [i for row in rows[top:top + round(40 * big)] for i, c in enumerate(row) if c != "."]
        x0, y0 = X - (min(head) + max(head) + 1) // 2, down - top
        ends = {(x0 + i, y0 + j) for j, row in enumerate(rows) for i in (0, len(row) - 1) if row[i] != "."}
        ends |= {(x0 + i, y0 + len(rows) - 1) for i, c in enumerate(rows[-1]) if c != "."}
        return sprite(rows, x0, y0), ends
    tried = []
    for meets, downs in (("out", (1, 3, 5, 7)), ("over", (1, 3, 5, 7, 9, 11, 13))):
        for big in (0.75, 0.625, 0.5):
            for step in ((0,) if mood == "calm" else (0, 2, 4, 6)):
                for down in downs:
                    layer, ends = placed(big, down, step)
                    chin = down + round(44 * big)
                    faults = compose(layer, ends, "g", None, meets, chin)[1]
                    if not faults:
                        return layer, ends, meets, chin
                    tried.append(f"{meets} {big} {down}: {', '.join(faults)}")
    sys.exit(f"{name} {mood}: no place without a cut\n" + "\n".join(tried[-24:]))


def below(row, thing):
    """A thing without what stands above this row: the light of an aerial whose stem is night over night."""
    layer, *more = thing
    return {q: tone for q, tone in layer.items() if q[1] >= row}, *more


def other(mood):
    """The ring of the other half of basalt: Ring, and its wave, all that is snow inside the ring, in the blue of its side."""
    layer, *more = person("ring", mood)
    ring = pieces({q: tone for q, tone in layer.items() if tone == "w"})[0]
    (left, *_, right), (top, *_, low) = (sorted(q[i] for q in ring) for i in (0, 1))
    x, y, inside = (left + right) / 2, (top + low) / 2, (right - left) / 2 - 7
    return {q: B if tone == "w" and math.hypot(q[0] - x, q[1] - y) < inside else tone for q, tone in layer.items()}, *more


# ---- A picture: the white hexagon, the thing, what is wrong with it.

def compose(layer, ends, face, mark=None, how="out", chin=None):
    """`how` a thing meets the hexagon. "out": above the row of the upper corners it may stand out, below it ends
    with the hexagon. "over": above the middle it may stand out, over the upright sides too: the rule of map.rs,
    for a hat wider than the hexagon. "whole": all of it is inside, for what floats in space.
    `chin`: the row where the head of a character ends. Above it nothing of it is cut. Ground may be cut: it
    fills the hexagon. `mark`: a small key of the game at the lower right."""
    p = [["n"] * N for _ in range(N)]
    window = lines(p, hexagon(X, Y, R), BANDS)
    for i, j in window:
        p[j][i] = face
    inside = lambda q: 0 <= q[0] < N and 0 <= q[1] < N
    until = {"out": CORNER, "over": Y}.get(how, 0)
    shown = {q for q in layer if q in window or (q[1] < until and inside(q))}
    hidden, faults = set(layer) - shown, []
    if any(q[1] < until and not inside(q) for q in layer):
        faults.append("leaves the picture")
    if how == "whole" and hidden:
        faults.append("does not fit into the hexagon")
    if chin and any(q[1] < chin for q in hidden):
        faults.append("its head is cut")
    if any(q not in window and {(q[0] - 1, q[1]), (q[0] + 1, q[1]), (q[0], q[1] + 1)} & hidden for q in shown):
        faults.append("stands out and is cut right below")
    if ends & shown:
        faults.append("its own picture ends inside")
    for q in shown:
        p[q[1]][q[0]] = layer[q]
    if mark:
        key = hexagon(46, 48, 10)
        for i, j in lines(p, key, [("n", 1)]):
            p[j][i] = "s"
        sign = SMALL[mark]
        for (i, j), t in sprite(sign, 46 - len(sign[0]) // 2, 48 - len(sign) // 2, {"n": "w"}).items():
            p[j][i] = t
    if any(p[j][i] != "n" and math.hypot(i - 31.5, j - 31.5) > 32 for j in range(N) for i in range(N)):
        faults.append("is cut by the circle of a store")
    return p, faults


B = "b"
ALL = [
    # id, name, the face of the hexagon, the thing, the small key, may it stand out
    ("first", "First light", "n", lambda: planets((1, 0, 0)), None, False),
    ("skill", "Quick study", "g", lambda: tile(TILES["panels"]), None, True),
    ("base", "Open door", "g", lambda: tile(TILES["base"], {"o": B}), None, True),
    ("whole", "All present", "g", lambda: tile(UNITS["unit-1"]), None, True),
    ("tuff", "One people", "g", lambda: person("ring", "glad"), None, True),
    ("obsidian", "A favour for Hood", "g", lambda: person("hood", "glad"), None, True),
    ("galena", "Switched off", "g", lambda: person("lid", "low"), None, True),
    ("amber", "Next in line", "g", lambda: person("ticket", "calm"), None, True),
    ("flint", "Good neighbours", "g", lambda: person("harp", "glad"), None, True),
    ("granite", "Walls tested", "g", lambda: person("hat", "glad"), None, True),
    ("jet", "Light reading", "g", lambda: person("lamp", "calm"), None, True),
    ("slate", "You were warned", "g", lambda: below(5, person("siren", "alarm", 0)), None, True),
    ("mica", "It is not lost", "g", lambda: person("lid", "think"), None, True),
    ("pyrite", "Satisfied customers", "g", lambda: person("hood", "worry", 1), None, True),
    ("pumice", "On course", "g", lambda: person("pilot", "calm", 0), None, True),
    ("onyx", "Almost sure", "g", lambda: person("knight", "worry"), None, True),
    ("salt", "Just a little more", "g", lambda: person("kettle", "glad"), None, True),
    ("chalk", "One too many", "g", lambda: person("level", "calm"), None, True),
    ("opal", "No comment", "g", lambda: person("harp", "surprise"), None, True),
    ("jasper", "Nothing to complain about", "g", lambda: person("hat", "calm", 0), None, True),
    ("gneiss", "All in order", "g", lambda: person("ticket", "calm", -0.5), None, True),
    ("quartz", "Good morning again", "g", lambda: person("needle", "surprise"), None, True),
    ("marble", "Page two of ninety", "g", lambda: person("hat", "think", 1), None, True),
    ("clay", "Nothing can happen", "g", lambda: person("bellows", "calm"), None, True),
    ("agate", "Not a sound", "g", lambda: person("cage", "worry"), None, True),
    ("coral", "Please hold the line", "g", lambda: person("plug", "calm"), None, True),
    ("garnet", "The real one", "g", lambda: other("angry"), None, True),
    ("krateron", "Promised to everybody", "n", lambda: planets((2, 0, 0)), "base", False),
    ("planets21", "Twenty-one", "n", lambda: planets((2, -7, -4), (3, 7, -4), (1, 0, 7)), None, False),
    ("planets50", "Fifty", "n", lambda: planets((1, -6, -5), (2, 6, 5)), "galaxy", False),
    ("planets75", "Seventy-five", "n", lambda: planets((3, -7, -4), (2, 7, -4), (1, 0, 7)), "galaxies", False),
    ("hard1", "Once more", "n", lambda: planets((2, 0, 0)), "hard", False),
    ("hard10", "Sharper", "n", lambda: planets((3, -6, -5), (2, 6, 5)), "hard", False),
    ("hard21", "Sharpest", "n", lambda: planets((2, -7, -4), (3, 7, -4), (1, 0, 7)), "hard", False),
    ("full1", "Nothing to add", "g", lambda: person("ring", "surprise"), None, True),
    ("full10", "To the point", "g", lambda: person("ring", "think", 0), None, True),
    ("coins30", "Small change", "n", lambda: over_land(("coin", B, -11, -26), ("coin", B, -22, -4), ("coin", B, 0, -4), land=None), None, True),
    ("skills8", "Well read", "g", lambda: tile(FIGURES["skill-crossing"]), None, True),
    ("look", "New clothes", "g", lambda: person("hood", "calm", 0), None, True),
    ("land", "Not a tile left", "g", lambda: tile(TILES["land"]), None, True),
    ("cut", "Cut off", "g", lambda: over_land(("rank-1", B, -22, -6), ("rank-2", B, 0, -6), ("energy-out", B, -9, -32)), None, True),
    ("three", "Busy turn", "g", lambda: over_land(("rank-2", B, -11, -27), ("rank-1", B, -22, -9), ("rank-3", B, 0, -9), ("-target", B, -6, -14)), None, True),
    ("late", "Not today", "g", lambda: person("cap", "surprise"), None, True),
    ("moved", "Moved house", "g", lambda: person("hood", "low"), None, True),
    ("learn5", "Fast learner", "g", lambda: tile(FIGURES["skill-again"]), None, True),
    ("spires50", "Count the spires", "g", lambda: tile(FIGURES["skill-harvest"]), None, True),
    ("hold", "Still here", "g", lambda: tile(FIGURES["tower"]), None, True),
    ("fog", "Out of the clouds", "g", lambda: in_clouds(UNITS["unit-1"]), None, True),
    ("favour", "Much obliged", "g", lambda: person("lid", "glad", 0), None, True),
    ("free1", "New ground", "n", lambda: planets((3, 0, 0)), "free", False),
    ("free10", "Far from home", "n", lambda: planets((1, -6, -5), (3, 6, 5)), "free", False),
    ("rivals3", "Three against one", "g", lambda: over_land(("rank-1", "y", -22, -26), ("rank-1", "e", 0, -26), ("rank-1", B, -22, -4), ("rank-1", "r", 0, -4)), None, True),
    ("sharp3", "Sharp company", "g", lambda: person("harp", "angry"), None, True),
    ("week1", "This week", "n", lambda: planets((1, 0, 0)), "again", False),
    ("week5", "Regular", "n", lambda: planets((2, 6, -5), (1, -6, 5)), "again", False),
]


# The two leaderboards: the planets of an achievement, and the key that leads to the leaderboards in the game.
BOARDS = [
    ("board.score", "Score", "n", lambda: planets((2, -7, -4), (3, 7, -4), (1, 0, 7)), "podium", False),
    ("board.week", "Weekly planet", "n", lambda: planets((3, 0, 0)), "podium", False),
]


# ---- The sheet.

def image(p):
    im = Image.new("RGB", (N, N))
    im.putdata([TONES[c] for row in p for c in row])
    return im


def word(sheet, abc, text, x, y, size, tone="w"):
    for c in text:
        rows = abc["space" if c == " " else c]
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


BIG, ROUND, GAP, ACROSS = 256, 120, 24, 8

if __name__ == "__main__":
    small, wrong = letters("letters.txt"), []
    row = 30 + BIG + 12 + ROUND + GAP
    sheet = Image.new("RGB", (GAP + ACROSS * (BIG + GAP), GAP + math.ceil(len(ALL + BOARDS) / ACROSS) * row + 30), GROUND)
    (HERE / "look/badges").mkdir(parents=True, exist_ok=True)
    text = []
    # Carving is slow: four at once.
    with ThreadPoolExecutor(4) as pool:
        things = list(pool.map(lambda one: one[3](), ALL + BOARDS))
    for k, (key, name, face, _, mark, over) in enumerate(ALL + BOARDS):
        layer, ends, *how = things[k]
        p, faults = compose(layer, ends, face, mark, *(how or ["out" if over else "whole"]))
        wrong += [f"{name}: {fault}" for fault in faults]
        text.append(f"{key} {N} {N}\n" + "\n".join("".join(row) for row in p) + "\n")
        im = image(p)
        im.save(HERE / f"look/badges/{key}.png", optimize=True)
        x, y = GAP + k % ACROSS * (BIG + GAP), GAP + k // ACROSS * row
        word(sheet, small, name, x, y, 2, "g")
        sheet.paste(im.resize((BIG, BIG), Image.NEAREST), (x, y + 30))
        for j, grey in enumerate((False, True)):
            round_, mask = circle(im, grey)
            sheet.paste(round_, (x + j * (ROUND + 16), y + 30 + BIG + 12), mask)
    word(sheet, small, "Below each: in a circle at 60 points, and grey, as before it is achieved.", GAP, sheet.height - 36, 2, "g")
    sheet.save(HERE / "look/sheet.png", optimize=True)
    # For `cargo x pictures`, which enlarges them for the stores: it reads no PNG.
    (HERE / "look/badges.txt").write_text("\n".join(text), "utf8", newline="\n")
    if wrong:
        sys.exit("Cut where it should not be:\n" + "\n".join(wrong))
