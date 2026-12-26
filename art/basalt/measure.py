# measure.py: checks the picture of a tile against the numbers of STYLE.md, and shows it as a player sees it. Needs Python with numpy.
#
#   python measure.py player <out.png> <picture.png> ...    the pictures at 2 and at 3 screen pixels for each px, on one sheet: near-<kind>.png and near-<kind>-small.png. Look at this first
#   python measure.py six <map.png> [<out.png>]             a sheet with one tile on all six turns (STYLE.md, section 17): the owner's share, windows, light and the owner's roof on every turn.
#                                                           <out.png>: the six turns, below them the light alone, below that all that is dark, in black
#   python measure.py check <kind> <picture.png>            one tile, drawn alone in the main view, against the table of section 15; in its own size or enlarged by a whole number.
#                                                           kind: capital town field forest land sea; building for anything new that somebody built; ruin; rock for a rock that stands alone
#   python measure.py letters <picture.png>                 the pixels as letters: ~ night, b shade, . glacier, # snow, R owner. A gap of one pixel shows here and nowhere else
#   python measure.py table                                 the table of section 15. It is printed from RANGES below, so that the guide and the check never differ
#   python measure.py picture <picture.png>                 the same numbers for any other picture in the style, a map or a planet; without limits
#
# To measure the whole set again: python measure.py snapshot <kit folder>, then tiles | turns | maps | near | colours, then report. That needs snap/ and standin.py, which draws every
# picture again without Blender to learn what each pixel shows; the first table of the report says in how many pixels it differs from the kit's own file.
import json, math, os, shutil, struct, sys, time, zlib
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/") + "/"
TONES = dict(night="#0c0a1e", shade="#363a82", glacier="#5f98a8", snow="#eff9f7")
OWNERS = dict(red="#ff3b3b", yellow="#ffc22e", green="#35cf6e", blue="#1f7dff")
NIGHT, SHADE, GLACIER, SNOW, OWNER = range(5)
WORDS = ("night", "shade", "glacier", "snow", "owner")
KINDS = ("capital", "town", "field", "forest", "land", "sea")
SIDE = 80                                                                        # a tile drawn alone: 80 x 80 pixels of .375 units; the tile itself is 52 wide
PX, PZ = .375, .375/.81650                                                       # units across, and units of height, for one pixel of the main picture

# The numbers of STYLE.md, section 15, for the main view, alone. Shares are per cent of the tile without the sky and without the pipes of its sides. The ranges are the finished tiles of
# 2026-12-26, widened by about a fifth. building: anything new that somebody built; it lies between empty land and a town and reaches neither the town nor the capital. ruin: such a building
# without an owner. rock: a rock that stands alone in the snow; no such tile exists, its ranges come from trials. A dash in the table (None here) means that the measure says nothing about
# this kind.
ROWS = (("night", "`night` %"), ("shade", "`shade` %"), ("glacier", "`glacier` %"), ("snow", "`snow` %"), ("owner", "Owner %"), ("lightness", "Lightness of the four tones blended, 0 to 100"), ("calm", "Inside plain squares of 5 × 5 px, %"),
        ("busy", "Neighbouring px that differ, %"), ("plate", "Largest white area, %. A wire across it does not count"), ("patches", "Separate patches of one colour"), ("windows", "Windows in sight"), ("rise", "Highest px, above the back corner of the tile"),
        ("roof", "Highest white px, above the back corner"), ("black", "Largest black area, px"), ("joints", "Px of joint in white roofs"), ("corners", "Places where the light holds only by a corner"), ("wide_light", "Light wider than 1 px, % of its px"), ("stray", "Lone px that are no windows, %"))
KEYS = [k for k, _ in ROWS]
def limits(*v): return {k: q for k, q in zip(KEYS, v) if q is not None}
_ = None
RANGES = dict(
    #                 night     shade     glacier  snow       owner     light     calm      busy      plate     patches     windows   rise      roof      black       joints     corners  wide     lone
    capital=limits(  (20, 28), (26, 34), (4, 10), (28, 38),  (5, 9),   (60, 72), (4, 12),  (28, 36), (13, 20), (100, 150), (18, 30), (26, 32), (24, 30), (80, 125),  (80, 120), (0, 4),  (0, 20), (0, .4)),
    town=limits(     (11, 20), (10, 20), (1, 5),  (50, 76),  (2.5, 5), (78, 88), (38, 62), (14, 23), (42, 70), (31, 50),   (4, 10),  (12, 15), (7, 10),  (45, 70),   (24, 40),  (0, 3),  (0, 0),  (0, .4)),
    building=limits( (8, 20),  (8, 20),  (1, 5),  (50, 80),  (2.5, 4.2), (78, 90), (38, 70), (11, 23), (40, 78), (20, 40), (3, 10), (8, 12),   (4, 6),   (25, 55),   (18, 40),  (0, 3),  (0, 0),  (0, .4)),
    ruin=limits(     (6, 20),  (8, 20),  (1, 5),  (50, 84),  (0, 0),   (78, 92), (38, 78), (8, 20),  (40, 84), (16, 45),   (0, 0),   (5, 10),  (5, 10),  (25, 70),   (12, 40),  _,       _,       (0, .4)),
    field=limits(    (3, 6),   (19, 30), (12, 23), (38, 64), (2, 4),   (72, 86), (30, 52), (19, 31), (29, 53), (27, 45),   (0, 0),   (0, 2),   _,        _,          _,         _,       (0, 0),  (0, .4)),
    forest=limits(   (23, 35), (37, 57), (0, 2),  (18, 29),  (0, 0),   (46, 68), (17, 28), (18, 28), (4, 9),   (33, 52),   (0, 0),   (6, 10),  _,        _,          _,         _,       _,       (0, .4)),
    rock=limits(     (9, 20),  (10, 22), (0, 2),  (56, 80),  (0, 0),   (78, 92), (50, 84), (5, 14),  (45, 80), (8, 30),    (0, 0),   (4, 14),  _,        (20, 100),  _,          _,       _,       (0, .4)),
    land=limits(     (0, 0),   (0, 5),   (0, 35), (60, 100), (0, 0),   (85, 98), (80, 100),(0, 10),  (60, 100),(1, 8),     (0, 0),   (0, 2),   _,        _,          _,         _,       _,       (0, .4)),
    sea=limits(      (45, 85), (10, 50), (2, 25), (0, 15),   (0, 0),   (14, 52), (55, 85), (8, 18),  (0, 12),  (4, 18),    (0, 0),   (-8, -4), _,        _,          _,         _,       _,       (0, .4)))
for r in RANGES.values(): r["foreign"] = (0, 0)                                  # and no colour that is not in the palette
NAMES = dict(capital="Capital", town="Town", building="New building", ruin="Ruin", field="Field", forest="Forest", rock="Single rock", land="Land", sea="Sea")
MEANING = dict({k: w.replace("`", "").replace("×", "x") for k, w in ROWS}, foreign="Px in a colour that is not in the palette")

# ================================================================ pictures
def rgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
def read(path):
    """An 8-bit PNG of any colour type, not interlaced, as height x width x 3."""
    b = open(path, "rb").read(); assert b[:8] == b"\x89PNG\r\n\x1a\n", "%s is no PNG" % path
    w, h, bits, kind, _, _, lace = struct.unpack(">IIBBBBB", b[16:29]); assert bits == 8 and not lace, "%s: only 8 bits a channel, not interlaced" % path
    i, data, plte = 8, b"", None
    while i < len(b):
        n = struct.unpack(">I", b[i:i+4])[0]; name, body = b[i+4:i+8], b[i+8:i+8+n]; i += 12 + n
        if name == b"IDAT": data += body
        if name == b"PLTE": plte = np.frombuffer(body, np.uint8).reshape(-1, 3)
    c = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[kind]; raw = np.frombuffer(zlib.decompress(data), np.uint8).reshape(h, 1 + w*c); out = np.zeros((h, w*c), np.uint8)
    for y in range(h):
        f, row, up = raw[y, 0], raw[y, 1:].astype(int), (out[y-1].astype(int) if y else np.zeros(w*c, int))
        if f == 0: out[y] = row
        elif f == 2: out[y] = (row + up) & 255
        else:
            line = [0]*(w*c)
            for x in range(w*c):
                a = line[x-c] if x >= c else 0; u = int(up[x]); q = int(up[x-c]) if x >= c else 0; p = a + u - q
                line[x] = (int(row[x]) + {1: a, 3: (a + u)//2, 4: min((abs(p - a), 0, a), (abs(p - u), 1, u), (abs(p - q), 2, q))[2]}[int(f)]) & 255
            out[y] = line
    out = out.reshape(h, w, c); return plte[out[..., 0]] if kind == 3 else out[..., :3] if c > 2 else out[..., :1].repeat(3, 2)
def native(a):
    """Back to one pixel for one pixel."""
    h, w, _ = a.shape
    for k in range(min(h, w), 0, -1):
        if h % k == 0 and w % k == 0 and (a == a[::k, ::k].repeat(k, 0).repeat(k, 1)).all(): return a[::k, ::k]
def tones(a):
    """The colour of every pixel: 0 night, 1 shade, 2 glacier, 3 snow, 4 an owner's; and how many pixels have a colour that is not in the palette."""
    out = np.full(a.shape[:2], -1)
    for i, h in enumerate(TONES.values()): out[(a == rgb(h)).all(2)] = i
    for h in OWNERS.values(): out[(a == rgb(h)).all(2)] = OWNER
    return np.maximum(out, 0), int((out < 0).sum())


# ================================================================ what a pixel shows
class Look: """c: colours. tile: not sky. side: the pipes under the edge of a tile. top: the tile without them. The rest only from the stand-in: ground, roof, wall, right, cap, no, z."""
def exact(ns, idx, G, tiles):
    """From the stand-in: nothing is guessed."""
    S = ns["S"]; q = Look(); f = lambda a: np.asarray(a).reshape(G.h, G.w); mat = lambda *n: G.hit & np.isin(G.mat, [S.mats[x].id for x in n if x in S.mats]); q.c = np.where(f(idx) > 3, OWNER, f(idx)); q.no = f(G.tile); q.tile = q.no >= 0
    q.side = f(mat("cliff")) & (q.c <= SHADE); q.top = q.tile & ~q.side; q.z = f(G.L[:, 2] - np.array([t.top for t in tiles] + [0.0])[G.tile]); hit, up, lights = f(G.hit), f(G.N[:, 2]), f(mat("mast", "glow", "fault", "core", "cap"))
    q.ground, q.roof, q.wall = hit & (up > .8) & (q.z < .1), hit & (up > .8) & (q.z >= .1), hit & (np.abs(up) <= .3) & ~f(mat("cliff")) & ~lights; q.right, q.cap = f(G.N @ G.r) > .1, f(mat("cap")); q.edge = f((G.L[:, :2] @ st_dirs(ns).T).max(1)); return q
def st_dirs(ns): return np.array([(math.cos(math.radians(a)), math.sin(math.radians(a))) for a in ns["EDGE_ANGLES"]])
def alone(c, kind):
    """From the picture of one tile drawn alone, by the known place of the tile and a flood of sky from the border. Against the stand-in it is wrong in 2 to 12 pixels of a tile, in 31 of the capital."""
    q = Look(); q.c = c; h, w = c.shape; assert (h, w) == (SIDE, SIDE), "a tile drawn alone has 80 x 80 pixels, or a whole multiple of that, not %d x %d" % (w, h); z = -3.0 if kind == "sea" else 0.0
    a, b = math.radians(30), math.radians(35.264); hx = [(11.28*math.cos(math.radians(60*k)), 11.28*math.sin(math.radians(60*k))) for k in range(6)]; X, Y = np.meshgrid(np.arange(w) + .5, np.arange(h) + .5); inside = np.ones((h, w), bool)
    pts = [((x*math.cos(a) + y*math.sin(a))/PX + 40, 40 - ((y*math.cos(a) - x*math.sin(a))*math.sin(b) + (z - 4.4)*math.cos(b))/PX) for x, y in hx]
    for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]): inside &= (x1 - x0)*(Y - y0) - (y1 - y0)*(X - x0) <= 1e-6
    low = np.array([max((y for y in range(h) if inside[y, x]), default=-1) for x in range(w)]); q.side = (np.arange(h)[:, None] > low) & (low >= 0) & (c <= SHADE)
    pale = (c == GLACIER) & ~inside; sky = solid(c, pale, 2); lab, _ = patches(c, sky); rim = np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1]])); q.tile = ~np.isin(lab, rim[rim >= 0]); q.top = q.tile & ~q.side; return q      # a joint of one pixel is no sky


# ================================================================ measures of any picture
def patches(c, mask, corners=False):
    """Areas of one colour: their number at every pixel, and their sizes. corners: pixels that touch at a corner belong together."""
    h, w = c.shape; lab, par, near = np.full((h, w), -1), [], ((0, -1), (-1, 0)) + (((-1, -1), (-1, 1)) if corners else ())
    def root(a):
        while par[a] != a: par[a] = par[par[a]]; a = par[a]
        return a
    for y, x in zip(*np.nonzero(mask)):
        best = -1
        for dy, dx in near:
            v, u = y + dy, x + dx
            if v >= 0 and 0 <= u < w and mask[v, u] and c[v, u] == c[y, x]:
                r = root(lab[v, u])
                if best < 0: best = r
                elif r != best: par[max(r, best)] = min(r, best); best = min(r, best)
        if best < 0: best = len(par); par.append(best)
        lab[y, x] = best
    if not par: return lab, np.zeros(0, int)
    u, inv = np.unique([root(i) for i in range(len(par))], return_inverse=True); lab = np.where(lab >= 0, inv[np.maximum(lab, 0)], -1); return lab, np.bincount(lab[lab >= 0], minlength=len(u))
def solid(c, mask, k):
    """Pixels that lie in a square of k x k pixels of one colour."""
    h, w = c.shape; ok = mask[:h-k+1, :w-k+1].copy(); base = c[:h-k+1, :w-k+1]; out = np.zeros_like(mask); at = [(dy, dx) for dy in range(k) for dx in range(k)]
    for dy, dx in at: ok &= mask[dy:h-k+1+dy, dx:w-k+1+dx] & (c[dy:h-k+1+dy, dx:w-k+1+dx] == base)
    for dy, dx in at: out[dy:h-k+1+dy, dx:w-k+1+dx] |= ok
    return out
def stroke(c, mask, most=6):
    """Width of the stroke at every pixel: the largest plain square that holds it. A line of one pixel gives 1, at its corners too."""
    out = mask.astype(int)
    for k in range(2, most + 1): out[solid(c, mask, k)] = k
    return out
def across(c, mask):
    """Length of the run of one colour through every pixel, from left to right."""
    h, w = c.shape; k = np.where(mask, c, -1); cut = np.ones((h, w + 1), bool); cut[:, 1:-1] = k[:, 1:] != k[:, :-1]; out = np.zeros((h, w), int)
    for y in range(h): e = np.nonzero(cut[y])[0]; out[y] = np.repeat(np.diff(e), np.diff(e))
    return np.where(mask, out, 0)
def beside(c): p = np.pad(c, 1, constant_values=-1); return p[:-2, 1:-1], p[2:, 1:-1], p[1:-1, :-2], p[1:-1, 2:]
def lone(c): return np.logical_and.reduce([q != c for q in beside(c)])           # pixels whose four neighbours all have another colour
def windows(c, mask):
    """Single white pixels in a black wall, single black ones in a blue wall."""
    n = beside(c); return mask & lone(c) & (((c == SNOW) & (sum(q == NIGHT for q in n) >= 3)) | ((c == NIGHT) & (sum(q == SHADE for q in n) >= 3)))
def square(mask):
    """Side of the largest square that fits."""
    best, top = np.zeros(mask.shape[1] + 1, int), 0
    for row in mask:
        new = np.zeros_like(best)
        for x in np.nonzero(row)[0]: new[x+1] = 1 + min(best[x+1], best[x], new[x])
        best = new; top = max(top, int(best.max()))
    return top
def steps(mask):
    """Slanting edges of an area: how many pixels they run across before they go down by one (flat), or down before they go across by one (steep). An edge of the tile's own directions gives 3."""
    p = np.pad(mask, 1); nxt, flat, steep = {}, [], []
    for y, x in zip(*np.nonzero(mask)):
        for out, a, d in ((not p[y, x+1], (x, y), (1, 0)), (not p[y+1, x+2], (x+1, y), (0, 1)), (not p[y+2, x+1], (x+1, y+1), (-1, 0)), (not p[y+1, x], (x, y+1), (0, -1))):
            if out: nxt.setdefault(a, []).append(d)
    while nxt:
        at = next(iter(nxt)); d = nxt[at][0]; r = []
        while True:
            nxt[at].remove(d); nxt.pop(at) if not nxt[at] else None
            if r and r[-1][0] == d: r[-1][1] += 1
            else: r.append([d, 1])
            at = (at[0] + d[0], at[1] + d[1])
            if at not in nxt: break
            d = next(o for o in ((-d[1], d[0]), d, (d[1], -d[0])) if o in nxt[at])
        if len(r) > 1 and r[0][0] == r[-1][0]: r[0][1] += r.pop()[1]
        for i in range(len(r)):
            (a, la), (d, l), (b, lb) = r[i-1], r[i], r[(i+1) % len(r)]
            if a == b and la == lb == 1: (steep if d[0] == 0 else flat).append(l)
    return flat, steep
def tally(v): u, n = np.unique(np.asarray(v, int), return_counts=True); return {str(a): int(b) for a, b in zip(u, n)}
def general(q):
    """What any picture of a tile shows, without knowing how it was made."""
    c, top, out = q.c, q.top, {}; n = max(1, int(top.sum())); pct = lambda m, of=n: round(100*float(m.sum())/max(1, of), 1); out["pixels"] = n
    for i, w in enumerate(WORDS): out[w] = pct(top & (c == i))
    light = np.array([linear(rgb(h)) for h in TONES.values()]); m = top & (c <= SNOW); out["lightness"] = round(float(cielab(light[c[m]].mean(0))[0]), 1)
    out["with_sides"] = {w: pct(q.tile & (c == i), int(q.tile.sum())) for i, w in enumerate(WORDS)}
    lab, size = patches(c, top, True); col = np.zeros(len(size), int); col[lab[lab >= 0]] = c[lab >= 0]; out["patches"], out["by_tone"], out["under_4"] = len(size), {w: int((col == i).sum()) for i, w in enumerate(WORDS)}, int((size < 4).sum())      # a stair of one pixel is one line
    lab, size = patches(c, top); col = np.zeros(len(size), int); col[lab[lab >= 0]] = c[lab >= 0]
    white = sorted(size[col == SNOW].tolist(), reverse=True); out["white_plates"] = white[:5]; out["plate_square"] = square(lab == np.argmax(np.where(col == SNOW, size, 0))) if white else 0
    win, alone_ = windows(c, top), lone(c) & top; out["windows"], out["lone"], out["stray"], out["stray_pixels"] = int(win.sum()), pct(alone_), pct(alone_ & ~win), int((alone_ & ~win).sum())
    w = stroke(c, q.tile); own = top & (c == OWNER); cap = own & caps(c, top); line = own & ~cap; out.update(signs(c, top, line)); out["light_width"] = tally(w[line]); out["wide_light"] = pct(line & (w > 1), int(line.sum())); out["caps"] = int(patches(c, cap)[1].size)
    out["calm"] = pct(solid(c, top, 5)); pair = [(c[:, 1:] != c[:, :-1], top[:, 1:] & top[:, :-1]), (c[1:] != c[:-1], top[1:] & top[:-1])]; out["busy"] = round(100*sum(float((d & m).sum()) for d, m in pair)/max(1, sum(int(m.sum()) for _, m in pair)), 1); return out
def signs(c, top, line):
    """What a building of this world shows. plate: the largest white area, where a wire across the snow does not count. roof: how far the highest white pixel lies above the back corner of the
    tile. black: the largest black area. joints: pixels of joint in the white of the roofs. corners: places where the light holds together only by the corners of two pixels."""
    up, down, left, right = beside(c); n = max(1, int(top.sum())); lit = lambda q: (q == SNOW) | (q == OWNER); sheet = top & ((c == SNOW) | line & (lit(left) & lit(right) | lit(up) & lit(down))); size = patches(np.where(sheet, SNOW, c), sheet)[1]; dark = patches(c, top & (c == NIGHT))[1]
    y = np.nonzero((top & (c == SNOW)).any(1))[0]; p = np.pad(line, 1); hang = sum(int((p[1:-1, 1:-1] & p[2:, 1 + d:p.shape[1] - 1 + d] & ~p[2:, 1:-1] & ~p[1:-1, 1 + d:p.shape[1] - 1 + d]).sum()) for d in (-1, 1))
    return dict(plate=round(100*float(size.max())/n, 1) if len(size) else 0, roof=32 - int(y.min()) if len(y) else 0, black=int(dark.max()) if len(dark) else 0, joints=int((top & (c == GLACIER) & ((left == SNOW) & (right == SNOW) | (up == SNOW) & (down == SNOW))).sum()), corners=hang)
def caps(c, mask):
    """The owner's roofs: patches of his colour, two pixels thick or more everywhere, inside a rim of snow."""
    own = mask & (c == OWNER); lab, size = patches(c, own); thick = stroke(c, own) > 1; out = np.zeros_like(mask); n = beside(c)
    for i in range(len(size)): m = lab == i; out |= m & bool(thick[m].all() and np.mean([(q[m] == SNOW) | (q[m] == OWNER) for q in n]) > .95)
    return out
def scene(c):
    """Any other picture: the sky is the pale ground that reaches the left, right or upper border."""
    q = Look(); q.c = c; lab, _ = patches(c, solid(c, c == GLACIER, 2)); rim = np.unique(np.concatenate([lab[0], lab[:, 0], lab[:, -1]])); q.tile = ~np.isin(lab, rim[rim >= 0]); q.side = np.zeros_like(q.tile); q.top = q.tile; return q
def grid_cover(ppu, pitch):
    """How much of the ground a line of one pixel on every border between tiles covers, in per cent, and how wide a tile is on the screen. ppu: pixels for a unit; pitch: how steeply one looks down."""
    n = 400; X, Y = np.meshgrid((np.arange(n) + .5 - n/2)/ppu, (n/2 - np.arange(n) - .5)/ppu/math.sin(math.radians(pitch))); a = 11.28*math.sqrt(3); best, own = np.full((n, n), 1e9), np.zeros((n, n), int); j0 = np.floor(Y/(a*C)); i0 = np.floor(X/a - j0/2)
    for di in range(-1, 3):
        for dj in range(-1, 3): i, j = i0 + di, j0 + dj; d = np.hypot(X - (i + j/2)*a, Y - j*a*C); m = d < best; best[m] = d[m]; own[m] = (i*1000 + j)[m].astype(int)
    e = np.zeros((n, n), bool); e[:, :-1] |= own[:, :-1] != own[:, 1:]; e[:-1] |= own[:-1] != own[1:]; return round(100*float(e[20:-20, 20:-20].mean()), 1), round(a*ppu, 1)
C = math.sqrt(3)/2
def rise(q): y = np.nonzero(q.tile.any(1))[0]; return 32 - int(y.min())            # the back corner of a land tile lies on row 32
def lies_on(q):
    """Colours beside the owner's light, in per cent of its outline."""
    own = q.tile & (q.c == OWNER); v = np.concatenate([n[own] for n in beside(np.where(q.tile, q.c, 5))]); v = v[v != OWNER]; return {w: int(round(100*float((v == i).mean()))) for i, w in ((0, "night"), (1, "shade"), (2, "glacier"), (3, "snow"), (5, "sky"))} if len(v) else {}


# ================================================================ measures that need to know roofs, walls and ground
FOOT = 1352                                                                      # pixels of the flat hexagon of a tile in the main picture
def built(ns, q, G, t):
    S, out, c = ns["S"], {}, q.c; n = int(q.top.sum()); snow = c == SNOW; lab, size = patches(c, q.ground & snow); out["empty"], out["empty_plate"], out["empty_square"] = round(100*float((q.ground & snow).sum())/FOOT, 1), int(size.max()) if len(size) else 0, square(lab == size.argmax()) if len(size) else 0
    lab, size = patches(c, q.roof & snow); out["roofs"] = [[int(size[i]), int(np.ptp(np.nonzero(lab == i)[1])) + 1, int(np.ptp(np.nonzero(lab == i)[0])) + 1] for i in np.argsort(-size)[:6]]; out["roof"], out["wall"] = round(100*float(q.roof.sum())/n, 1), round(100*float(q.wall.sum())/n, 1)
    if q.wall.sum() > 60:
        win = windows(c, q.wall); shut = c.copy(); y, x = np.nonzero(win); shut[y, x] = c[y, x-1]; m = q.wall & (shut <= SHADE); a = across(shut, m)[m]; out["stripe_share"] = {str(k): int(round(100*float((a == k).mean()))) for k in range(1, 11) if (a == k).mean() > .005}; out["stripe_middle"] = float(np.median(a))
        first = q.wall & ~np.pad(q.wall, ((1, 0), (0, 0)))[:-1]; d = across(np.zeros_like(c).T, q.wall.T).T[first]; out["wall_heights"] = [int(d.min()), int(np.median(d)), int(d.max())]
        for name, m in (("left_walls", q.wall & ~q.right & ~win), ("right_walls", q.wall & q.right & ~win)): out[name] = {w: round(100*float((c[m] == i).mean()), 1) for i, w in enumerate(WORDS) if (c[m] == i).any()}
    half = np.arange(c.shape[1])[None] < c.shape[1]//2; out["sides"] = {"left_night": int(round(100*float((c[q.side & half] == NIGHT).mean()))), "right_shade": int(round(100*float((c[q.side & ~half] == SHADE).mean())))}
    rows = []; w = windows(c, q.top)
    for x in np.nonzero(w.any(0))[0]: y = np.nonzero(w[:, x])[0]; rows += [("white " if c[r[0], x] == SNOW else "black ") + str(len(r)) for r in np.split(y, np.nonzero(np.diff(y) > 5)[0] + 1)]
    out["window_rows"] = rows; up = q.top & ~np.pad(q.tile, ((1, 0), (0, 0)))[:-1]; out["skyline"] = {w_: int((up & (c == i)).sum()) for i, w_ in enumerate(WORDS) if (up & (c == i)).any()}
    rig = q.tile & ~ns["parts"](G, "Ground").reshape(c.shape); rig = rig if rig.any() else q.tile; out["as_the_rig_prints"] = dict(owner_share=round(float((rig & (c == OWNER)).sum()/rig.sum()), 3), stray_share=round(float((rig & lone(c)).sum()/rig.sum()), 3))
    lab, size = patches(c, q.top); flat, steep = [], []
    for i in np.nonzero(size >= 10)[0]:
        if c[lab == i][0] == SNOW: a, b = steps(lab == i); flat += a; steep += b
    out["edge_across"], out["edge_steep"] = tally(flat), tally(steep); z = q.z[q.top & (q.z > .1)]; out["height"] = [round(float(z.max()), 1), round(float(z.max())/PZ, 1)] if len(z) else [0, 0]; blocks, step = [], []
    for s in getattr(t, "stands", ()):
        n_ = lambda k: int(round(s.h[k]/PZ - .58)); step += [abs(n_(k) - n_(s.comb.nb(k, j))) for k in s.h for j in range(3) if s.h[k] > 0 and s.h.get(s.comb.nb(k, j), 0) > 0]
        todo = {k for k, h in s.h.items() if h > 0}
        while todo:
            group = [todo.pop()]; h = s.h[group[0]]
            for g in group:
                for k in range(6):
                    b = s.comb.nb(g, k)
                    if b in todo and abs(s.h[b] - h) < 1e-6: todo.remove(b); group.append(b)
            xs = [(x*S.style["C30"] + y*S.style["S30"])/PX for g in group for x, y in s.outline(g)]; blocks.append([len(group), int(round(h/PZ - .58)), round(max(xs) - min(xs), 1)])
    out["blocks"] = sorted(blocks, key=lambda b: (-b[1], -b[0])); out["height_steps"] = tally(step); return out                                      # [columns, height, width], both in pixels
def plan_view(ns, kind, v):
    """From straight above: how much of the tile is free of anything that stands, and how much of it is untouched snow (shadows count as snow)."""
    idx, G, T = SI.single(ns, kind, v, "top"); q = exact(ns, idx, G, T); n = float(q.top.sum()); plain = q.ground & (G.mat == ns["S"].mats["ice"].id).reshape(G.h, G.w) & (q.c != OWNER) & (q.c != GLACIER); return [int(round(100*q.ground.sum()/n)), int(round(100*plain.sum()/n))]
def wires(ns, q, tiles):
    """The owner's light in a map: which borders inside a realm it crosses, how near it comes to the others, and where it stops in open ground."""
    own = q.tile & (q.c == OWNER) & ~q.cap; who = [t.owner if t.owned else None for t in tiles]; R = ns["APOTHEM"]; at = lambda m: np.argwhere(m).astype(float); borders, name = [], lambda k: "%s %d" % (tiles[k].kind, tiles[k].variant); out = {}
    for a in range(len(tiles)):
        for b in range(a + 1, len(tiles)):
            if who[a] and who[a] == who[b] and math.hypot(tiles[a].x - tiles[b].x, tiles[a].y - tiles[b].y) < 2*R + .1:
                A, B = at(own & (q.no == a)), at(own & (q.no == b)); far = np.abs(A[:, None] - B[None]).max(2) if len(A) and len(B) else None; low = q.z < .6
                touch = far is not None and any(far[i].min() == 1 and low[tuple(A[i].astype(int))] and R - q.edge[tuple(A[i].astype(int))] < 1.2 for i in np.nonzero(far.min(1) == 1)[0]); borders.append([who[a], name(a), name(b), "joined" if touch else "no light on one side" if far is None else "not joined, %d pixels apart" % far.min()])
    p = np.pad(own.astype(int), 1); n = sum(np.roll(np.roll(p, i, 0), j, 1) for i in (-1, 0, 1) for j in (-1, 0, 1))[1:-1, 1:-1] - own; open_ = own & (n <= 1) & (q.z < .6) & (R - q.edge > .4)
    for o in sorted({w for w in who if w}): m = own & np.isin(q.no, [k for k, w in enumerate(who) if w == o]); out[o] = dict(tiles=who.count(o), pieces=int(patches(q.c, m, True)[1].size), loose_ends=int((open_ & m).sum()))
    return dict(borders=borders, joined=sum(b[3] == "joined" for b in borders), realms=out)


# ================================================================ colour
def linear(c): c = np.asarray(c, float)/255; return np.where(c <= .04045, c/12.92, ((c + .055)/1.055)**2.4)
def oklab(l):
    m = np.cbrt(np.array([[.4122214708, .5363325363, .0514459929], [.2119034982, .6806995451, .1073969566], [.0883024619, .2817188376, .6299787005]]) @ np.clip(l, 0, None)); return np.array([[.2104542553, .7936177850, -.0040720468], [1.9779984951, -2.4285922050, .4505937099], [.0259040371, .7827717662, -.8086757660]]) @ m
def cielab(l):
    x = np.array([[.4123907993, .3575843394, .1804807884], [.2126390059, .7151686788, .0721923154], [.0193308187, .1191947798, .9505321522]]) @ np.clip(l, 0, None)/np.array([.9504559271, 1, 1.0890577508])
    f = np.where(x > 216/24389, np.cbrt(x), (24389/27*x + 16)/116); return np.array([116*f[1] - 16, 500*(f[0] - f[1]), 200*(f[1] - f[2])])
def ciede(p, q):
    """CIEDE2000 difference of two CIELAB colours."""
    (L1, a1, b1), (L2, a2, b2) = p, q; C = (math.hypot(a1, b1) + math.hypot(a2, b2))/2; g = .5*(1 - math.sqrt(C**7/(C**7 + 25**7))); a1, a2 = a1*(1 + g), a2*(1 + g); C1, C2 = math.hypot(a1, b1), math.hypot(a2, b2); h1, h2 = (math.degrees(math.atan2(b, a)) % 360 if a or b else 0.0 for a, b in ((a1, b1), (a2, b2)))
    dL, dC = L2 - L1, C2 - C1; d = 0 if C1*C2 == 0 else (h2 - h1 + 180) % 360 - 180; dH = 2*math.sqrt(C1*C2)*math.sin(math.radians(d/2)); L, C = (L1 + L2)/2, (C1 + C2)/2; H = h1 + h2 if C1*C2 == 0 else (h1 + h2)/2 if abs(h1 - h2) <= 180 else (h1 + h2 + (360 if h1 + h2 < 360 else -360))/2
    T = 1 - .17*math.cos(math.radians(H - 30)) + .24*math.cos(math.radians(2*H)) + .32*math.cos(math.radians(3*H + 6)) - .2*math.cos(math.radians(4*H - 63)); R = -math.sin(math.radians(60*math.exp(-((H - 275)/25)**2)))*2*math.sqrt(C**7/(C**7 + 25**7))
    SL, SC, SH = 1 + .015*(L - 50)**2/math.sqrt(20 + (L - 50)**2), 1 + .045*C, 1 + .015*C*T; return math.sqrt((dL/SL)**2 + (dC/SC)**2 + (dH/SH)**2 + R*dC/SC*dH/SH)
# Full colour blindness on linear light: Machado, Oliveira, Fernandes 2009; and, as a second opinion, the planes of Vienot, Brettel, Mollon 1999
EYES = dict(all=np.eye(3), no_red=np.array([[.152286, 1.052583, -.204868], [.114503, .786281, .099216], [-.003882, -.048116, 1.051998]]), no_green=np.array([[.367322, .860646, -.227968], [.280085, .672501, .047413], [-.011820, .042940, .968881]]),
            no_red_1999=np.array([[.11238, .88762, 0], [.11238, .88762, 0], [.00401, -.00401, 1]]), no_green_1999=np.array([[.29275, .70725, 0], [.29275, .70725, 0], [-.02234, .02234, 1]]))
def shown(name, eye="all"): return np.clip(EYES[eye] @ linear(rgb({**TONES, **OWNERS}[name])), 0, 1)
def gap(a, b, eye="all"):
    """ok: distance in OKLab x 100. de: CIEDE2000. ratio: contrast as in WCAG. dL: difference of lightness L*."""
    p, q = shown(a, eye), shown(b, eye); y = sorted(float(l @ (.2126390059, .7151686788, .0721923154)) for l in (p, q)); return dict(ok=round(100*float(np.linalg.norm(oklab(p) - oklab(q))), 1), de=round(ciede(cielab(p), cielab(q)), 1), ratio=round((y[1] + .05)/(y[0] + .05), 2), dL=round(float(cielab(p)[0] - cielab(q)[0]), 1))
def group_colours():
    for a, b, want in (((50, 2.6772, -79.7751), (50, 0, -82.7485), 2.0425), ((50, 2.49, -.001), (50, -2.49, .0009), 7.1792), ((50, 2.5, 0), (73, 25, -18), 27.1492), ((60.2574, -34.0099, 36.2677), (60.4626, -34.1751, 39.4387), 1.2644)): assert abs(ciede(a, b) - want) < 1e-3      # published test values
    t, o, every = list(TONES), list(OWNERS), {**TONES, **OWNERS}; screen = lambda l: "#%02x%02x%02x" % tuple(int(round(255*float(12.92*v if v <= .0031308 else 1.055*v**(1/2.4) - .055))) for v in l)
    return dict(colours={n: dict(hex=h, L=round(float(cielab(shown(n))[0]), 1), okL=round(100*float(oklab(shown(n))[0]), 1), chroma=round(100*float(np.hypot(*oklab(shown(n))[1:])), 1), seen_as={e: screen(shown(n, e)) for e in EYES}) for n, h in every.items()},
                tones={"%s-%s" % (a, b): {e: gap(b, a, e) for e in EYES} for i, a in enumerate(t) for b in t[i+1:]}, owner_tone={"%s-%s" % (a, b): {e: gap(a, b, e) for e in EYES} for a in o for b in t}, owner_owner={"%s-%s" % (a, b): {e: gap(a, b, e) for e in EYES} for i, a in enumerate(o) for b in o[i+1:]})


# ================================================================ the groups of pictures
SI = None
def kit(folder, hide=()):
    global SI
    import standin as SI_; SI = SI_; return SI.kit(HERE + "snap/lab.py", HERE + "snap/" + folder, hide)
def differs(ns, idx, G, path, k=1, cut=None):
    b = read(HERE + "snap/" + path); b = b[cut[0]*480:(cut[0]+1)*480, cut[1]*480:(cut[1]+1)*480] if cut else b; b = b[::k, ::k]; a = ns["_rgb"](idx, G); return int((a != b).any(2).sum()) if a.shape == b.shape else -1
def stamp(path): return time.strftime("%H:%M", time.localtime(os.path.getmtime(HERE + "snap/" + path)))
def snapshot(folder):
    """The kit's sources and pictures, with their times. snap/src-old and snap/old, an earlier state for comparison, stay as they are."""
    f = folder.replace("\\", "/").rstrip("/") + "/"; jobs = [(f + "../lab.py", "lab.py"), (f + "approved/hero.png", "now/hero.png")] + [(f + k + ".py", "src-now/" + k + ".py") for k in ("style",) + KINDS] + [(f + "out/native/%s-%d.png" % r, "now/%s-%d.png" % r) for r in rest()]
    jobs += [(f + "out/%s%s.png" % (n, z), "now/%s%s.png" % (n, z)) for n in ("map", "near-land", "near-town", "near-forest", "near-field") for z in ("", "-small")]
    for a, b in jobs: os.makedirs(os.path.dirname(HERE + "snap/" + b) or ".", exist_ok=True); shutil.copy2(a, HERE + "snap/" + b); print(time.strftime("%H:%M:%S", time.localtime(os.path.getmtime(a))), b)
def rest(): return [(k, v) for k in KINDS for v in ((0,) if k == "capital" else (0, 1))]
def singles():
    ns = kit("src-now")
    for kind, v in rest(): yield ns, kind, v, "%s %d" % (kind, v), ("now/%s-%d.png" % (kind, v), 1, None)
    ns = kit("src-old")
    for v, cut in ((0, (0, 3)), (1, (1, 0))): yield ns, "field", v, "old field %d" % v, ("old/set.png", 6, cut)
def group_tiles():
    out = {}
    for ns, kind, v, name, (path, k, cut) in singles():
        idx, G, T = SI.single(ns, kind, v); q = exact(ns, idx, G, T); r = dict(kind=kind, file=path, time=stamp(path), differs=differs(ns, idx, G, path, k, cut)); r.update(general(q)); r.update(built(ns, q, G, T[0])); r["rise"], r["lies_on"], r["plan"] = rise(q), lies_on(q), plan_view(ns, kind, v)
        y, x = np.nonzero(q.tile); r["box"] = [int(np.ptp(x)) + 1, int(np.ptp(y)) + 1]; f = general(q := exact(ns, *SI.single(ns, kind, v, "small"))); y, x = np.nonzero(q.tile); f["box"] = [int(np.ptp(x)) + 1, int(np.ptp(y)) + 1]; r["far"] = f; out[name] = r; print(name, "differs", r["differs"], flush=True)
    a, b = (tones(native(read(HERE + "snap/" + p)))[0] for p in ("now/hero.png", "now/capital-0.png")); out["capital 0"]["approved_differs"] = int((a != b).sum()); return out
def group_turns():
    """The same tiles turned by sixths of a circle, as a player sees them. The kit fixes fields, plates and water to the world: they do not turn."""
    out = {}; ns = kit("src-now")
    for kind, v in rest(): out["%s %d" % (kind, v)] = [dict(general(q := exact(ns, *SI.single(ns, kind, v, rot=r))), rise=rise(q)) for r in range(6)]; print(kind, v, flush=True)
    return out
def boards(names):
    out = {}
    for name in names:
        for far in (False, True):
            p = "now/" + name + ("-small" if far else "") + ".png"; r = None
            for hide in ((), ("forest",)):                                       # near-land was drawn before there was a forest
                ns = kit("src-now", hide); idx, G, T = SI.board(ns, ns["LAYOUT"] if name == "map" else ns["_around"](name[5:]), far); d = differs(ns, idx, G, p, 6)
                if r is None or 0 <= d < r["differs"]: q = exact(ns, idx, G, T); r = dict(file=p, time=stamp(p), differs=d, size=[G.w, G.h], all=general(q), lies_on=lies_on(q), wires=wires(ns, q, T), tiles=[]); own = [(dict(general(part(q, k)), kind=t.kind, variant=t.variant, turn=t.rot)) for k, t in enumerate(T)]
                if d == 0 or name != "near-land": break
            r["tiles"] = own; out[name + (" far" if far else "")] = r; print(name, "far" if far else "", "differs", r["differs"], "joined", r["wires"]["joined"], "of", len(r["wires"]["borders"]), flush=True)
    return out
def part(q, k): m = Look(); m.c, m.tile, m.side = np.where(q.no == k, q.c, -1), q.no == k, q.side; m.top = m.tile & ~q.side; return m
def group_maps(): return boards(["map"])
def group_near(): return boards(["near-land", "near-town", "near-forest", "near-field"])

# ================================================================ report and check
def verdicts(kind, r):
    if RANGES[kind]["windows"] == (0, 0): r = dict(r, stray=r["lone"], windows=0) if kind != "ruin" else r       # where nobody lives a single pixel is no window
    return [(k, r[k], lo, hi, lo <= r[k] <= hi) for k, (lo, hi) in RANGES[kind].items()]
def plain(v): return ("%.1f" % v).rstrip("0").rstrip(".") if v else "0"
def check(kind, path):
    assert kind in RANGES, "kinds: " + " ".join(RANGES)
    c, foreign = tones(native(read(path))); q = alone(c, kind); r = dict(general(q), rise=rise(q), foreign=foreign); bad = 0
    print("%s as a %s" % (path, NAMES[kind].lower())); say = lambda ok, what, v, want: print("  %-4s %-58s %7s   %s" % ("ok" if ok else "OUT", what, v, want))
    for k, v, lo, hi, ok in verdicts(kind, r): bad += not ok; say(ok, MEANING[k], plain(v), "%g to %g" % (lo, hi) if hi > lo else "%g" % lo)
    if kind in ("town", "building"):
        w = wire(c, q)
        for ok, what, v, want in ((w.arms == 1, "Arms of light that leave the foot of the upright", w.arms, "1"), (not w.loose, "Loose ends of light on the ground", len(w.loose), "0" + "".join(", one at column %d, row %d" % e[::-1] for e in w.loose)),
                                  (bool(w.gates), "The wire ends in the middle of a border", len(w.gates), "1 or more: " + (", ".join(w.gates) or "none"))): bad += not ok; say(ok, what, v, want)
    print("  %s" % ("No number is broken. That is not a yes. Now look: section 14, step 9" if not bad else "%d outside" % bad)); return bad
GATES = (("front left", 27, 62), ("front right", 53, 62), ("right", 65, 49), ("back right", 53, 36), ("back left", 27, 36), ("left", 14, 49))        # the middles of the borders of a tile drawn alone, column and row
ROUND = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]
def wire(c, q):
    """The owner's light as the eye follows it. foot: the lower end of the longest upright line between two dark walls. Then the px of light on the ground, step by step from there. arms: how many
    ways lie six steps from the foot, or on how many sides of it light lies ten steps on. Two are the legs of a walking man, also below a trunk; a branch off a wire that runs on is fine. loose: ends with nothing but one plain tone before and beside them. gates: the borders
    that the wire reaches in the middle."""
    own = q.top & (c == OWNER); own &= ~caps(c, q.top); h, w = c.shape; w_ = Look(); w_.foot, w_.arms, w_.loose, w_.gates = None, 0, [], []; wall = np.zeros_like(own); wall[:, 1:-1] = own[:, 1:-1] & (c[:, :-2] <= SHADE) & (c[:, 2:] <= SHADE); best = (0, 0, 0)
    for x in range(1, w - 1):
        y = 0
        while y < h:
            n = 0
            while y < h and wall[y, x]: n += 1; y += 1
            best = max(best, (n, y - 1, x)); y += 1
    if best[0] < 3: return w_
    n, y, x = best; block = {(v, x) for v in range(y)}; w_.foot = (y, x); step, todo = {w_.foot: 0}, [w_.foot]
    for p in todo:
        for v, u in ROUND:
            e = (p[0] + v, p[1] + u)
            if e not in step and e not in block and 0 <= e[0] < h and 0 <= e[1] < w and own[e] and not (e[0] < y and wall[e]): step[e] = step[p] + 1; todo.append(e)
    ring = np.zeros_like(own)
    for p, d in step.items(): ring[p] = 5 <= d <= 7
    sides = {e[1] > x for e, d in step.items() if 8 <= d <= 12 and abs(e[1] - x) > 1}; w_.arms = max(len(patches(c, ring, True)[1]), len(sides), int(len(step) > 1)); near = lambda p, g: abs(p[1] - g[1]) <= 1 and -2 <= p[0] - g[2] <= 2; w_.gates = [g[0] for g in GATES if any(near(p, g) for p in step)]; pad = np.pad(c, 4, constant_values=NIGHT)
    for y, x in step:
        n = [(v, u) for v, u in ROUND if (y + v, x + u) in step]
        if (y, x) == w_.foot or len(n) > 2 or len(n) == 2 and abs(n[0][0] - n[1][0]) + abs(n[0][1] - n[1][1]) > 1 or any(near((y, x), g) for g in GATES): continue
        v, u = next((e for e in n if 0 in e), n[0]); v, u = -v, -u*(v == 0)
        if len({pad[y + 4 + v*i + u*k, x + 4 + u*i + v*k] for i in (0, 1, 2, 3) for k in (-1, 0, 1) if i or k} - {OWNER}) == 1: w_.loose.append((y, x))
    return w_
def letters(path):
    """Every pixel as a letter, with its column above and its row at the left."""
    c, foreign = tones(native(read(path))); h, w = c.shape; print("~ night   b shade   . glacier   # snow   R owner   (%d pixels in a foreign colour)" % foreign)
    for k in (100, 10, 1) if w > 100 else (10, 1): print("     " + "".join(str(x//k % 10) for x in range(w)))
    for y, row in enumerate(c): print("%3d  %s" % (y, "".join("~b.#R"[v] for v in row)))
def roof(c, q):
    """The owner's roof on any turn: a small patch of light under a white rim, 3 px wide or more. One that is narrower peeps out beside a higher house: a slit."""
    own = q.top & (c == OWNER); lab, size = patches(c, own, True); p = np.pad(c, 1, constant_values=NIGHT); pale = (p == SNOW) | (p == GLACIER); out = []
    for i in np.nonzero((size > 1) & (size < 15))[0]:
        y, x = np.nonzero(lab == i); w, h = np.ptp(x) + 1, np.ptp(y) + 1; at = lambda y_, x_: pale[y_ + 1, x_ + 1]
        if h not in (2, 3) or w > 6 or not at(y.min() - 1, x[y == y.min()]).all(): continue                     # a wire, a mast, a line over a roof
        if w > 2 and size[i] > .6*w*h and at(y.max() + 1, x[y == y.max()]).any(): out.append("%d x %d" % (w, h))
        elif w == 1 and (p[y + 1, x] == SNOW).all() and p[y.max() + 2, x[0] + 1] != NIGHT: out.append("slit %d x %d" % (w, h))
    return ", ".join(out) or "not in sight"
def six(path, out=None):
    """One tile on all six turns: what a player sees of its owner from each side."""
    c, _ = tones(native(read(path))); lab, size = patches(np.where(scene(c).tile, 1, 0), scene(c).tile); found = []
    for i in np.nonzero(size > 900)[0]:
        y, x = np.nonzero(lab == i); x0 = x.min(); y0 = y[x == x0].min() - 41; a = np.full((SIDE, SIDE), GLACIER); part = np.where(lab == i, c, GLACIER)       # the left corner of a tile drawn alone lies in column 14, row 41
        for r in range(SIDE):
            if 0 <= y0 + r < c.shape[0]: s = part[y0 + r, max(0, x0 - 14):x0 + 66]; a[r, max(0, 14 - x0):max(0, 14 - x0) + len(s)] = s
        found.append((y0//40, x0, a))
    found = [a for _, _, a in sorted(found, key=lambda f: f[:2])]; print("%d tiles, from the left to the right, back row first" % len(found)); print("  turn   owner %   windows   light held by a corner   arms at the foot   loose ends   owner's roof")
    for k, a in enumerate(found):
        q = alone(a, "building"); g = general(q); w = wire(a, q); r = roof(a, q); note = ["too little of the owner: 1.7 at least"]*(0 < g["owner"] < 1.7) + ["%d arms: a walking man" % w.arms]*(w.arms > 1) + ["a slit"]*("slit" in r)
        print("  %4d   %7s   %7d   %22d   %16s   %10d   %12s%s" % (k, plain(g["owner"]), g["windows"], g["corners"], w.arms if w.foot else "not in sight", len(w.loose), r, "   " + "; ".join(note) if note else ""))
    if not out: return
    a = np.array([rgb(h) for h in [*TONES.values(), OWNERS["red"]]], np.uint8); dark = np.array(((24, 24, 28), (235, 235, 235)), np.uint8); cut = lambda p: p[13:75, 11:69].repeat(4, 0).repeat(4, 1); gap = lambda r: np.concatenate([np.pad(p, ((4, 4), (4, 4), (0, 0)), constant_values=128) for p in r], 1)
    write(out, np.concatenate([gap([cut(a[p]) for p in found]), gap([cut(np.where((p == OWNER)[..., None], a[OWNER], dark[0])) for p in found]), gap([cut(np.where(((p <= SHADE) & alone(p, "building").top)[..., None], dark[0], dark[1])) for p in found])])); print("  %s: the turns; the light alone; all that is dark, alone" % out)
def player(out, *paths):
    """Pictures as a player sees them: at 2 and at 3 screen pixels for each px, side by side."""
    pics = [native(read(p)) for p in paths]; big = [p.repeat(k, 0).repeat(k, 1) for k in (3, 2) for p in pics]; h = max(p.shape[0] for p in big); write(out, np.concatenate([np.pad(p, ((0, h - p.shape[0]), (0, 8), (0, 0)), constant_values=24) for p in big], 1)); print("%s: %d pictures at 3 and at 2 screen pixels for each px" % (out, len(pics)))
def write(path, a):
    h, w, _ = a.shape; part = lambda n, d: struct.pack(">I", len(d)) + n + d + struct.pack(">I", zlib.crc32(n + d))
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + part(b"IDAT", zlib.compress(b"".join(b"\0" + r.astype(np.uint8).tobytes() for r in a), 9)) + part(b"IEND", b""))
def table():
    kinds = list(NAMES); cell = lambda r, k: "–" if k not in r else "%g" % r[k][0] if r[k][0] == r[k][1] else "%g to %g" % r[k]; short = lambda s: s.replace("-", "−").replace(" 0.", " .")
    return "\n".join(["| | " + " | ".join(NAMES[k] for k in kinds) + " |", "|---|" + "---|"*len(kinds)] + ["| %s | %s |" % (w, " | ".join(short(cell(RANGES[k], key)) for k in kinds)) for key, w in ROWS])


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""; sys.stdout.reconfigure(encoding="utf-8")
    if cmd == "check": sys.exit(1 if check(sys.argv[2], sys.argv[3]) else 0)
    elif cmd == "letters": letters(sys.argv[2])
    elif cmd == "six": six(*sys.argv[2:4])
    elif cmd == "player": player(sys.argv[2], *sys.argv[3:])
    elif cmd == "table": print(table())
    elif cmd == "picture": c, foreign = tones(native(read(sys.argv[2]))); print("%d x %d pixels, %d in a foreign colour" % (*c.shape[::-1], foreign)); [print("  %-62s %s" % (MEANING[k], v)) for k, v in general(scene(c)).items() if k in MEANING]
    elif cmd == "snapshot": snapshot(sys.argv[2])
    elif cmd == "report": import report; report.write()
    elif "group_" + cmd in globals():
        t0 = time.time(); r = globals()["group_" + cmd](); os.makedirs(HERE + "numbers", exist_ok=True); open(HERE + "numbers/%s.json" % cmd, "w", encoding="utf-8", newline="\n").write(json.dumps(r, indent=1)); print("%s in %.0f s" % (cmd, time.time() - t0))
    else: raise SystemExit(open(__file__, encoding="utf-8").read().split("import json")[0])
