"""Draws look/styles.png: three styles for the pictures of the achievements, the same six in each.
Every pixel is placed here, at the size of the grid. python -I styles.py"""
import math
from pathlib import Path
from PIL import Image, ImageDraw

HERE = Path(__file__).parent
SPRITES = HERE / "../../../crates/kit/sprites"
# n night, s shade, g glacier, w snow, r red, b blue: six of the twelve tones of kit::Tone.
TONES = {"n": (12, 10, 30), "s": (54, 58, 130), "g": (95, 152, 168), "w": (239, 249, 247),
         "r": (255, 59, 59), "b": (31, 125, 255)}
GROUND = (40, 40, 44)
LIGHT = {"n": "s", "s": "g"}  # on a night ground what is dark is drawn one step lighter


class Pic:
    def __init__(self, n, fill):
        self.n, self.c = n, (n - 1) / 2
        self.g = [[fill] * n for _ in range(n)]
        self.mask = None

    def put(self, x, y, t):
        x, y = int(x), int(y)
        if 0 <= x < self.n and 0 <= y < self.n and (self.mask is None or (x, y) in self.mask):
            self.g[y][x] = t

    def get(self, x, y):
        return self.g[y][x] if 0 <= x < self.n and 0 <= y < self.n else None

    def all(self):
        return [(x, y) for y in range(self.n) for x in range(self.n)]

    def rect(self, x0, y0, x1, y1, t):
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                self.put(x, y, t)

    def disc(self, cx, cy, r, t):
        for x, y in self.all():
            if (x - cx) ** 2 + (y - cy) ** 2 <= r * r:
                self.put(x, y, t)

    def band(self, cx, cy, r0, r1, t, a0=0.0, a1=360.0):
        """A ring from r0 to r1, between two angles in degrees, 0 at the top, clockwise."""
        for x, y in self.all():
            d = math.hypot(x - cx, y - cy)
            a = math.degrees(math.atan2(x - cx, cy - y)) % 360
            if r0 < d <= r1 and (a0 <= a < a1 or a0 <= a - 360 < a1 or a0 <= a + 360 < a1):
                self.put(x, y, t)

    def circle(self, cx, cy, r, t):
        """A line of one pixel, no corners."""
        k = int(r / math.sqrt(2)) + 1
        for i in range(-k, k + 1):
            u = i + (0.5 if cx % 1 else 0)
            if abs(u) > r:
                continue
            v = math.sqrt(r * r - u * u)
            for s in (-1, 1):
                self.put(round(cx + u), round(cy + s * v), t)
                self.put(round(cx + s * v), round(cy + u), t)

    def line(self, x0, y0, x1, y1, t, wide=1):
        n = max(abs(x1 - x0), abs(y1 - y0))
        for i in range(n + 1):
            x, y = round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n)
            for k in range(wide):
                self.put(x + k, y, t)

    def poly(self, pts, t):
        ys = [p[1] for p in pts]
        for y in range(int(min(ys)), int(max(ys)) + 1):
            xs = []
            for (ax, ay), (bx, by) in zip(pts, pts[1:] + pts[:1]):
                if ay != by and min(ay, by) <= y < max(ay, by):
                    xs.append(ax + (y - ay) * (bx - ax) / (by - ay))
            xs.sort()
            for a, b in zip(xs[::2], xs[1::2]):
                for x in range(math.ceil(a), math.floor(b) + 1):
                    self.put(x, y, t)

    def image(self):
        im = Image.new("RGB", (self.n, self.n))
        im.putdata([TONES[c] for row in self.g for c in row])
        return im


# ---- Frames. Each gives the picture and where the thing may stand.

def hexagon(n):
    """A tile, point up, stairs of two to one. It fits into the circle a store cuts."""
    high, half, top = (60, 26, 2) if n == 64 else (30, 13, 1)
    inside = set()
    for y in range(high):
        d = min(y, high - 1 - y)
        w = min(half, 2 * d + 2)
        for x in range(n):
            if abs(x - (n - 1) / 2) < w:
                inside.add((x, y + top))
    return inside


def land(n, space=False):
    """1 Land: the tile is yours, so its border is red. Day on a planet, night in space."""
    p = Pic(n, "n")
    tile, wide = hexagon(n), (2 if n == 64 else 1)
    inner = {(x, y) for (x, y) in tile
             if all((x + i, y + j) in tile for i in range(-wide, wide + 1) for j in range(-wide, wide + 1)
                    if n == 64 or 0 in (i, j))}
    for x, y in tile:
        p.put(x, y, "r")
    for x, y in inner:
        p.put(x, y, "n" if space else "g")
    p.mask = inner
    return p


def horizon(n):
    return 46 if n == 64 else 23


def planet(n, space=False):
    """2 Planet: the thing stands on the small planet, its halo is the frame."""
    p = Pic(n, "n" if space else "g")
    r = n * 0.75
    p.disc(p.c, horizon(n) + r, r, "w")
    return p


def halo(p):
    p.mask = None
    p.circle(p.c, p.c, 30 if p.n == 64 else 14.5, "w")


def night(n, space=True):
    """3 Night: light on dark, as the map of the galaxies. Two rings as round a sun."""
    p = Pic(n, "n")
    if n == 64:
        p.band(p.c, p.c, 28.2, 30.4, "s")
        p.circle(p.c, p.c, 26, "g")
        p.mask = {(x, y) for x, y in p.all() if math.hypot(x - p.c, y - p.c) < 24.8}
    else:
        p.circle(p.c, p.c, 14.5, "s")
        p.mask = {(x, y) for x, y in p.all() if math.hypot(x - p.c, y - p.c) < 13.2}
    return p


def stars(p, spots):
    for x, y, t in spots:
        if p.get(x, y) == "n":
            p.put(x, y, t)


SKY = [(13, 15, "s"), (50, 12, "g"), (53, 45, "s"), (10, 39, "g"), (24, 53, "s"), (42, 51, "g"), (37, 9, "s")]


# ---- The things.

def figure(p, n, ox, oy, back, cloth, opening, folds):
    """Hood from three outlines, each a list of (first row, left edge, right edge) with the edges as functions of the row."""
    for tone, parts in (("n", back), ("s", cloth), ("n", opening)):
        for top, left, right in parts:
            for y in range(top, n + 2):
                for x in range(math.ceil(left(y)), math.floor(right(y)) + 1):
                    p.put(x + ox, y + oy, tone)
    for x0, y0, x1, y1, wide in folds:
        p.line(x0 + ox, y0 + oy, x1 + ox, y1 + oy, "n", wide)


def arc(cx, top, a, b, lo_left, lo_right):
    """An arch: round down to row top + b, then the two given edges."""
    def left(y):
        return cx - a * math.sqrt(max(0, 1 - ((top + b - y) / b) ** 2)) if y < top + b else lo_left(y)
    def right(y):
        return cx + a * math.sqrt(max(0, 1 - ((top + b - y) / b) ** 2)) if y < top + b else lo_right(y)
    return top, left, right


def hood(p, ox=0, oy=0):
    """Hood, turned a little to the right: the cloth against the sky, the dark where a face would be, the visor
    with its line of sound, the grille. The light comes from the right."""
    figure(p, 64, ox, oy,
           [arc(29.5, 5, 18.5, 20, lambda y: 11 - max(0, y - 33) * 0.9, lambda y: 48)],
           [arc(32, 5, 17, 20, lambda y: 15 - max(0, y - 33) * 0.9, lambda y: 49 + max(0, y - 37) * 0.7)],
           [arc(34, 10, 11.5, 14, lambda y: 22.5 + max(0, y - 38) * 0.5 if y < 50 else 28.5,
                lambda y: 45.5 - max(0, y - 38) * 0.5 if y < 50 else 39.5)],
           [(19, 14, 17, 36, 1), (17, 36, 26, 65, 1), (8, 42, 17, 65, 2), (1, 50, 7, 65, 2), (51, 44, 55, 65, 1)])
    p.rect(19 + ox, 21 + oy, 48 + ox, 31 + oy, "n")      # the visor
    p.rect(19 + ox, 20 + oy, 49 + ox, 20 + oy, "w")
    p.rect(18 + ox, 32 + oy, 49 + ox, 32 + oy, "w")
    p.rect(49 + ox, 20 + oy, 49 + ox, 32 + oy, "w")
    p.rect(22 + ox, 26 + oy, 47 + ox, 26 + oy, "w")      # the line of sound
    p.rect(22 + ox, 25 + oy, 23 + ox, 27 + oy, "w")
    for x, up, down in ((26, 1, 1), (28, 2, 1), (30, 1, 2), (32, 3, 2), (34, 1, 1), (36, 3, 3), (38, 2, 1),
                        (40, 4, 3), (42, 1, 2), (44, 4, 4), (46, 3, 4)):
        p.rect(x + ox, 26 - up + oy, x + ox, 26 + down + oy, "w")
    p.rect(33 + ox, 34 + oy, 35 + ox, 53 + oy, "s")      # the nose piece
    for y in (36, 40, 44):                               # the grille
        p.rect(25 + ox, y + oy, 31 + ox, y + 1 + oy, "w")
        p.rect(37 + ox, y + oy, 43 + ox, y + 1 + oy, "w")
        p.rect(25 + ox, y + 1 + oy, 26 + ox, y + 1 + oy, "g")
        p.rect(37 + ox, y + 1 + oy, 38 + ox, y + 1 + oy, "g")
    for y in (49, 52, 55):
        p.rect(30 + ox, y + oy, 32 + ox, y + oy, "g")
        p.rect(36 + ox, y + oy, 38 + ox, y + oy, "g")


def hood32(p, ox=0, oy=0):
    """The same at half the grid: what stays is the arch, the visor and two bars."""
    figure(p, 32, ox, oy,
           [arc(14.5, 2, 9.5, 10, lambda y: 5 - max(0, y - 17) * 0.9, lambda y: 23)],
           [arc(16, 2, 8.5, 10, lambda y: 7.5 - max(0, y - 17) * 0.9, lambda y: 24.5 + max(0, y - 19) * 0.7)],
           [arc(17, 5, 5.5, 7, lambda y: 11.5 + max(0, y - 20) * 0.5 if y < 25 else 14,
                lambda y: 22.5 - max(0, y - 20) * 0.5 if y < 25 else 20)],
           [(8, 20, 12, 33, 1), (3, 24, 7, 33, 1)])
    p.rect(9 + ox, 11 + oy, 24 + ox, 15 + oy, "n")
    p.rect(9 + ox, 10 + oy, 24 + ox, 10 + oy, "w")
    p.rect(9 + ox, 16 + oy, 24 + ox, 16 + oy, "w")
    p.rect(24 + ox, 10 + oy, 24 + ox, 16 + oy, "w")
    p.rect(11 + ox, 13 + oy, 22 + ox, 13 + oy, "w")
    for x, up, down in ((13, 1, 0), (15, 1, 1), (17, 0, 1), (19, 2, 1), (21, 2, 2)):
        p.rect(x + ox, 13 - up + oy, x + ox, 13 + down + oy, "w")
    p.rect(16 + ox, 17 + oy, 17 + ox, 26 + oy, "s")
    for y in (18, 21):
        p.rect(12 + ox, y + oy, 15 + ox, y + oy, "w")
        p.rect(18 + ox, y + oy, 21 + ox, y + oy, "w")
    p.rect(14 + ox, 24 + oy, 15 + ox, 24 + oy, "g")
    p.rect(18 + ox, 24 + oy, 19 + ox, 24 + oy, "g")


def units(p, centres, r, side="b"):
    """Three units of a rival, rank 1 to 3, as the sign over a tile draws them. One red stroke goes through all."""
    layer = {}
    for rank, (cx, cy) in enumerate(centres, 1):
        for y in range(int(cy - r - 1), int(cy + r + 2)):
            for x in range(int(cx - r - 1), int(cx + r + 2)):
                d = math.hypot(x - cx - 0.5, y - cy - 0.5)
                if d <= r:
                    layer[(x, y)] = "n" if d > r - 1.3 else side
        for off in {1: [0], 2: [-2, 2], 3: [-4, 0, 4]}[rank]:
            x0 = cx + off
            for x in (x0, x0 + 1):
                for y in range(cy - round(r * 0.5) + 1, cy + round(r * 0.5) + 1):
                    if (x, y) in layer:
                        layer[(x, y)] = "n"
    for (x, y), t in layer.items():
        p.put(x, y, t)
    (ax, ay), (bx, by) = centres[0], centres[-1]
    ex, ey = (bx - ax) * 0.3, (by - ay) * 0.3
    x0, y0, x1, y1 = round(ax - ex), round(ay - ey), round(bx + ex), round(by + ey)
    p.line(x0, y0, x1, y1, "r", 2)


def shard(p, left, right, base, tip, ridge, tones=None, cut=None):
    """A spire: the side away from the light is night, the lit one shade, the tip snow. Cut: a stump with a snow face."""
    t = tones or {}
    n, s = t.get("n", "n"), t.get("s", "s")
    tx, ty = tip
    shoulder = ty + (base - ty) * 0.3
    body_l = [(left, base), (left + 1, shoulder), (tx, ty), (ridge, base)]
    body_r = [(ridge, base), (tx, ty), (right - 1, shoulder + 2), (right, base)]
    if cut is None:
        p.poly(body_l, n)
        p.poly(body_r, s)
        for i in range(max(3, (base - ty) // 6)):
            p.put(tx + 1 + i // 2, ty + 1 + i, "w")
            p.put(tx + i // 2, ty + 1 + i, "w")
    else:
        end = cut + 3
        p.poly([(left, base), (left, cut + 2), (ridge, end), (ridge, base)], n)
        p.poly([(ridge, base), (ridge, end), (right, cut), (right, base)], s)
        p.poly([(left, cut + 1), (left + right - ridge, cut - 2), (right, cut - 1), (ridge, cut + 2)], "w")


def spires(p, base, tones=None, small=False):
    if small:
        for a in ((12, 19, 15, 14), (20, 29, 25, 8), (29, 35, 32, 25)):
            shard(p, a[0], a[1], base, (a[2], a[3]), a[0] + 3, tones)
        shard(p, 37, 45, base, (42, 6), 40, tones, cut=34)
        shard(p, 46, 53, base, (50, 12), 49, tones, cut=41)
    else:
        for a in ((10, 19, 15, 12), (19, 31, 26, 6), (30, 37, 34, 27)):
            shard(p, a[0], a[1], base, (a[2], a[3]), a[0] + 4, tones)
        shard(p, 36, 46, base, (42, 4), 40, tones, cut=35)
        shard(p, 46, 55, base, (51, 10), 49, tones, cut=43)


def sun(p, kind, cx, cy):
    """The six suns of the map, each as the map draws it."""
    if kind == 0:      # Tuff
        p.circle(cx, cy, 5, "s"); p.disc(cx, cy, 3.9, "g"); p.disc(cx, cy, 2.9, "w")
    elif kind == 1:    # Obsidian
        p.circle(cx, cy, 6, "s"); p.band(cx, cy, 2.2, 4.4, "w")
    elif kind == 2:    # Galena
        p.circle(cx, cy, 6, "s"); p.disc(cx - 3, cy, 1.6, "w"); p.disc(cx + 3, cy, 2.3, "w")
    elif kind == 3:    # Amber
        p.circle(cx, cy, 6, "s"); p.circle(cx, cy, 4.5, "s"); p.disc(cx, cy, 2.9, "w")
    elif kind == 4:    # Flint
        p.circle(cx, cy, 6, "s"); p.band(cx, cy, 2.4, 3.6, "w"); p.circle(cx, cy, 5, "g")
    else:              # Granite
        p.circle(cx, cy, 6, "s"); p.disc(cx, cy, 4.9, "g"); p.disc(cx, cy, 3.9, "w")


def galaxies(p, spots, home):
    """All six galaxies, the way to each red: it is yours."""
    for x, y in spots:
        n = round(max(abs(x - home[0]), abs(y - home[1])))
        for i in range(0, n + 1):
            if i % 3 != 2:
                p.put(round(home[0] + (x - home[0]) * i / n), round(home[1] + (y - home[1]) * i / n), "r")
    for kind, (x, y) in enumerate(spots):
        p.disc(x, y, 7.4, "n")
        sun(p, kind, x, y)
    p.disc(home[0], home[1], 5.4, "n")
    p.disc(home[0], home[1], 4.4, "r")
    p.put(home[0] - 1, home[1] - 2, "w"); p.put(home[0] - 2, home[1] - 1, "w")


def skull(p, ox, oy, outline=True, shade="g"):
    """The sign of hard, large, and cracked: it is beaten."""
    bone = set()
    for y in range(36):
        for x in range(40):
            if y < 12:
                ok = abs(x - 19.5) < 20 * (1 - ((12 - y) / 12.5) ** 2.6) ** (1 / 2.6)
            elif y < 24:
                ok = True
            elif y < 28:
                ok = (2 if y == 24 else 4) <= x <= (37 if y == 24 else 35)
            else:
                ok = any(a <= x <= b for a, b in ((7, 12), (16, 23), (27, 32))) and not (y == 35 and x in (7, 12, 16, 23, 27, 32))
            if ok:
                bone.add((x, y))
    holes = set()
    for ex in (4, 24):                       # the eyes
        for y in range(12, 21):
            for x in range(ex, ex + 12):
                if not ((x in (ex, ex + 11)) and (y in (12, 20))):
                    holes.add((x, y))
    for y in range(20, 25):                  # the nose
        for x in range(18 if y < 22 else 17, 22 if y < 22 else 23):
            holes.add((x, y))
    bone -= holes
    crack = [(27, 0), (26, 1), (25, 2), (24, 3), (23, 4), (24, 5), (25, 6), (26, 7), (27, 8), (26, 9), (25, 10),
             (24, 11), (23, 11), (22, 12), (28, 8), (29, 9)]
    if outline:
        for x, y in bone:
            for i in (-1, 0, 1):
                for j in (-1, 0, 1):
                    p.put(x + i + ox, y + j + oy, "n")
    for x, y in holes:
        p.put(x + ox, y + oy, "n")
    for x, y in bone:
        away = x < 3 + max(0, 6 - y) * 0.6 or (y >= 28 and x in (7, 16, 27))
        p.put(x + ox, y + oy, shade if away else "w")
    for x, y in crack:
        p.put(x + ox, y + oy, "n")


def week(p, cx, cy, r, ring):
    """The planet of the week: a planet as the map draws it, and its ring in seven parts."""
    p.disc(cx, cy, r, "w")
    for x, y in p.all():                     # its dark side, lower right as on every planet of the game
        d, e = math.hypot(x - cx, y - cy), math.hypot(x - cx + r * 0.3, y - cy + r * 0.3)
        if d <= r and e > r * 1.02:
            p.put(x, y, "s")
    k = r / 13
    blot = [(-7, -6), (-2, -9), (4, -7), (5, -2), (2, 0), (3, 4), (-1, 6), (-3, 3), (-7, 4), (-9, 0), (-6, -2)]
    keep = p.mask
    on = {(x, y) for x, y in p.all() if math.hypot(x - cx, y - cy) <= r}
    p.mask = on if keep is None else keep & on
    p.poly([(cx + x * k, cy + y * k) for x, y in blot], "r")
    for x, y in ((-3, -4), (1, -3), (-5, 1)):
        p.put(round(cx + x * k), round(cy + y * k), "n")
        p.put(round(cx + x * k) + 1, round(cy + y * k), "n")
    p.mask = keep
    for i in range(7):
        a = i * 360 / 7 - 360 / 14
        p.band(cx, cy, ring, ring + (2 if r > 10 else 1.2), "w", a + 5, a + 360 / 7 - 5)


# ---- The six, in each style.

HEXES = [(31.5, 11.5), (48.5, 21.5), (48.5, 41.5), (31.5, 51.5), (14.5, 41.5), (14.5, 21.5)]


def behind(p, draw, ox, oy):
    """In the style Planet the planet stands before the shoulders, the head before the halo."""
    sky = {(x, y) for x, y in p.all() if p.get(x, y) != "w"}
    p.mask = sky
    draw(p, ox, oy)
    halo(p)
    p.mask = {(x, y) for (x, y) in sky if y < p.n * 0.3}
    draw(p, ox, oy)
    p.mask = None


def six(style):
    out = {}
    frame = {"land": land, "planet": planet, "night": night}[style]
    dark = LIGHT if style == "night" else None

    p = frame(64)                                             # A favour for Hood
    if style == "planet":
        behind(p, hood, 0, -2)
    else:
        hood(p, 0, 1 if style == "land" else 0)
    out["hood"] = p

    p = frame(64)                                             # Busy turn
    if style == "planet":
        halo(p); units(p, [(14, 36), (31, 24), (48, 12)], 8)
    elif style == "night":
        units(p, [(20, 43), (31, 31), (42, 19)], 8)
    else:
        units(p, [(19, 44), (31, 31), (43, 18)], 8)
    out["busy"] = p

    p = frame(64)                                             # Count the spires
    if style == "planet":
        halo(p); spires(p, 49, small=True)
    elif style == "night":
        spires(p, 60, dark)
    else:
        for x, y in [m for m in p.mask if m[1] >= 50]:
            p.put(x, y, "w")
        spires(p, 52)
    out["spires"] = p

    p = frame(64, space=True)                                 # Twenty-one
    stars(p, SKY)
    if style == "planet":
        galaxies(p, [(11, 31), (21, 14), (41, 11), (52, 27), (41, 37), (24, 38)], (31, 24))
        halo(p)
    else:
        k = 0.82 if style == "night" else 1
        galaxies(p, [(round(31.5 + (x - 31.5) * k), round(31.5 + (y - 31.5) * k)) for x, y in HEXES], (31, 31))
    out["twentyone"] = p

    p = frame(64)                                             # Sharpest
    if style == "planet":
        skull(p, 12, 10); halo(p)
    elif style == "night":
        skull(p, 12, 14, outline=False)
    else:
        skull(p, 12, 13)
    out["sharpest"] = p

    p = frame(64, space=True)                                 # This week
    stars(p, SKY)
    if style == "planet":
        week(p, 31.5, 23.5, 10.2, 16); halo(p)
    elif style == "night":
        week(p, 31.5, 31.5, 12.2, 19)
    else:
        week(p, 31.5, 31.5, 13.2, 20)
    out["week"] = p

    p = frame(32)                                             # Hood on the grid of 32
    if style == "planet":
        behind(p, hood32, 0, -1)
    else:
        hood32(p, 0, 0)
    out["hood32"] = p
    return out


# ---- The sheet.

def sprites(path):
    found = {}
    for block in Path(path).read_text().split("\n\n"):
        head, *rows = block.strip("\n").split("\n")
        found[head.rsplit(" ", 2)[0]] = rows
    return found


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


STYLES = [("land", "1 Land"), ("planet", "2 Planet"), ("night", "3 Night")]
NAMES = [("hood", "A favour for Hood"), ("busy", "Busy turn"), ("spires", "Count the spires"),
         ("twentyone", "Twenty-one"), ("sharpest", "Sharpest"), ("week", "This week"), ("hood32", "Hood at 32")]
BIG, SMALL, GAP = 256, 120, 24

if __name__ == "__main__":
    big, small = sprites(SPRITES / "letters-big.txt"), sprites(SPRITES / "letters.txt")
    row = 60 + BIG + 12 + SMALL + GAP * 2
    sheet = Image.new("RGB", (GAP + len(NAMES) * (BIG + GAP), 48 + len(STYLES) * row + 28), GROUND)
    for i, (_, name) in enumerate(NAMES):
        word(sheet, small, name, GAP + i * (BIG + GAP), 18, 2, "g")
    (HERE / "look/styles").mkdir(parents=True, exist_ok=True)
    for k, (style, title) in enumerate(STYLES):
        y = 56 + k * row
        word(sheet, big, title, GAP, y, 2)
        drawn = six(style)
        for i, (key, _) in enumerate(NAMES):
            im = drawn[key].image()
            im.save(HERE / f"look/styles/{style}-{key}.png", optimize=True)
            x = GAP + i * (BIG + GAP)
            sheet.paste(im.resize((BIG, BIG), Image.NEAREST), (x, y + 60))
            for j, grey in enumerate((False, True)):
                round_, mask = circle(im, grey)
                sheet.paste(round_, (x + j * (SMALL + 16), y + 60 + BIG + 12), mask)
    word(sheet, small, "Below each: in a circle at 60 points, and grey, as before it is achieved.", GAP, sheet.height - 40, 2, "g")
    sheet.save(HERE / "look/styles.png", optimize=True)
