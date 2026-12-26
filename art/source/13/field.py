# The field: hexagonal pans in rows. Dark melt water stands on both sides of the owner's heater line, further away grows something pale. Behind the line the land climbs in two low steps, and the light runs along the edge
# of the first one. All tiles have the same pans, so rows, steps and light run on over every border, also on turned tiles. From far away the pans are smaller hexagons, never bands.
# 0: the rows are whole. 1: at the back and at the front one pan is missing.
VARIANTS = 2
# Lengths are pixels of the main picture: X to the right and Y down from the middle of the tile, heights up from the ground.
HALF, MANY = APOTHEM/PX, 5                                       # half the width of a tile; so many pans fit between its left and its right border, and so many rows lie between the middles of two tiles
ROW = HALF/MANY                                                  # 5.2, from one row of pans to the next, and half the width of a pan. The place of a pan in its row is counted in such steps from the middle of the tile
PAN = Comb(2*ROW, ROW, (0, ROW/2))
WATER = {2: "algae", 1: "melt", 0: "melt", -1: "algae"}          # the rows, counted from the light: 0 lies right before it, 1 right behind it. After these four one stays snow
RISE = {2: 4, 1: 2}                                              # how high a row lies
OPEN = (), ((2, 2), (-1, -3))                                    # the pans that are missing: row and place
OTHER = ("capital", "town", "forest", "land", "sea", None)
NEAR, FAR = (2, 4, 4, 4, 2), (1, 2, 2, 1)                        # the shape of a pan inside its rim of snow: half its width in every row of pixels, close up and far away. Right above the light the last row is narrower, or single pixels of the rim would sparkle
FX, FY = 1.5*PX, 1.5*PX*2*C30*math.sin(radians(50))              # pixels of the far size for one of the main picture, to the right and down
TOP = {2: -8, 1: -4, 0: 1, -1: 5}                                # far away: the uppermost row of pixels of a pan, counted from the light
# The way of a wire from the border behind (1) or in front (-1) to the light, along the joints between the pans: close up in steps of ROW, from far away in its pixels. To the left it is mirrored. 0: where the pan before that border is missing
WAY = {1: ((3, -11/6), (3, -7/6), (4, -5/6), (4, -1/6)), -1: ((2, 11/6), (2, 7/6), (3, 5/6), (3, 1/6)), 0: ((2, -5/6), (2, -1/6))}
FAR_WAY = {1: ((9, -9), (9, -5), (12, -5), (12, 0)), -1: ((6, 9), (6, 5), (9, 4), (9, 0)), 0: ((6, -9), (6, 0))}

def pans(t):
    """The pans of the tile: {cell: (row, place, height, Y of its light)}. A field ends in whole pans before other land, also before the field of another owner."""
    comb, out = PAN.of(t), {}; other = (*OTHER, *(k for k in range(6) if t.near[k] == "field" and not mate(t, k)))
    for c in comb.cells(t, also=("field",)):
        x, y = comb.centre(c); X, Y = shown(*turned(x, y, t.rot)); i, place = round(.5 - Y/ROW), round(X/ROW); n = (i + 1) % MANY - 1
        if n in WATER and (n, place) not in OPEN[t.variant] and apart(t, x, y, other) > 2.4: out[c] = n, place, RISE.get(n, 0), (n - i)*ROW
    return comb, out
def build(t):
    base(t); comb, t.pans = pans(t); Stand(t, {c: p[2]*PZ for c, p in t.pans.items()}, comb, {c: WATER[p[0]] for c, p in t.pans.items()}, breathe=0, reach=APOTHEM).build()
    if not t.owned: return
    high = lambda X, Y: t.pans.get(comb.cell(*turned(*plan(X, Y), -t.rot)), (0, 0, 0))[2]
    def near(points):
        """The light close up: on the edge of the higher one of two pans, and straight up or down where that changes. Every way ends on the first step, where the light of the field lies."""
        way = []
        for (X, Y), (U, V) in zip(points, points[1:]):
            x, y, l = (X + U)/2, (Y + V)/2, math.dist((X, Y), (U, V)) or 1; a, b = (V - Y)/l, (X - U)/l; z = max(high(x + a, y + b), high(x - a, y - b))*PZ + .03; way += [(X, Y, z), (U, V, z)]
        trail(t, [*way, (*points[-1], RISE[1]*PZ + .03)], .4, "near")
    far = lambda points: trail(t, points, 2.6, "far")            # 2.6: it lies on the ground, also behind a step
    a, b = (4 + mate(t, (k - t.rot) % 6) for k in (5, 2)); near([(k*ROW, (-1)**k*-ROW/6) for k in range(-a, b + 1)]); far([(-a*ROW, 0), (b*ROW, 0)])        # to the end of the field, or to the border with the next one
    for k in gates(t):
        U, V = gate(t, k); side = 1 if U > 0 else -1; end = side*4*ROW
        if not V: near([(U, 0), (end, 0), (end, -ROW/6)]); far([(U, 0), (end, 0)]); continue
        d = -1 if V > 0 else 0 if (2, 2*side) in OPEN[t.variant] else 1; way = [(side*X*ROW, Y*ROW) for X, Y in WAY[d]]; turn = math.copysign(11.5, V); near([(U, V), (U, turn), (way[0][0], turn), *way]); far([(U, V), *((side*x/FX, y/FY) for x, y in FAR_WAY[d])])

def tones(names, lit): return np.array([colour(n) for n in names.split()])[np.where(lit, 0, 1)]             # the first tone where it is light, else the second
def spot(t, G, points): return [np.floor(v + .5).astype(int) for v in project([t.world(*p) for p in points], G)[:2]]       # columns and rows of the pixels that show some points of the tile
def beside(a, size):
    """The pixels that have one of `a` right beside them."""
    w = np.pad(a.reshape(size), 1); return (w[:-2, 1:-1] | w[2:, 1:-1] | w[1:-1, :-2] | w[1:-1, 2:]).reshape(-1)
def wide(a, size):
    """What of `a` is three pixels wide and high at least."""
    nine = lambda b, best: best([np.pad(b, 1)[1+i:size[0]+1+i, 1+j:size[1]+1+j] for i in (-1, 0, 1) for j in (-1, 0, 1)], 0); return nine(nine(a.reshape(size), np.min), np.max).reshape(-1)
def paint(idx, G, t, m):
    """Draws every pan as the same hexagon on whole pixels. Without this one would be a square and the next one a cross, as their corners happen to fall. From straight above they are right by themselves."""
    f = idx.reshape(-1).copy()
    if G.ppu < 2: distant(f, G, t, m.reshape(-1), idx.shape)
    elif abs(G.t[2] - S30/C30) < .02: close(f, G, t, m.reshape(-1), idx.shape)
    return f.reshape(idx.shape)
def close(f, G, t, m, size):
    """Close up, from the front or from behind: each pan inside its rim, and only on the pixels that show it, so that the lines around the steps stay."""
    s = t.stands[0]; q = np.nonzero(m & (G.N[:, 2] > .9))[0]; k = s.column(G.L[q]); i = (k >= 0) & (np.abs(G.L[q, 2] - s.tops[k]) < .1); q, k = q[i], k[i]; c, r = spot(t, G, [(*p, z) for p, z in zip(s.cen, s.tops)])
    row, sun = np.array([t.pans[c][0] for c in s.cells])[k], G.sunny[q]; dark = (row == 0) | (row == 1); pan, rim = np.where(dark, tones("shade night", sun), tones("glacier shade", sun)), tones("snow glacier", sun)
    x, y = np.abs(q % G.w - c[k]), q//G.w - r[k] + len(NEAR)//2; inside = (y >= 0) & (y < len(NEAR)) & ~beside(~G.hit, size)[q]                    # before the sky a line of the rim stays, or a pale pan would be a hole
    inside[inside] = (x <= np.array(NEAR)[np.clip(y, 0, len(NEAR) - 1)] - ((row == 1) & (y == len(NEAR) - 1)))[inside]; i = (f[q] == pan) | (f[q] == rim); f[q[i]] = np.where(inside, pan, rim)[i]
    # single pixels go: the last one of a step that sticks out, and one of a rim beside a step
    p = np.pad(f.reshape(size), 1, mode="edge"); c, above, under, left, right = (v.reshape(-1) for v in (p[1:-1, 1:-1], p[:-2, 1:-1], p[2:, 1:-1], p[1:-1, :-2], p[1:-1, 2:])); wall = np.abs(G.N[:, 2]) < .3
    i = m & (G.L[:, 2] > -.1) & (c != under) & (c != left) & (c != right) & (wall | beside(wall, size) & (c != above) & (G.L[:, 2] > .3)); f[i] = under[i]
def distant(f, G, t, m, size):
    """From far away: small hexagons on the bare snow, without steps. Of the shadows only wide ones stay, those of a terrace would be crumbs."""
    z, up = G.L[:, 2], G.N[:, 2] > .9; mine = m & (z > -.05); dark = wide(mine & up & ~G.sunny, size); q = np.nonzero(mine)[0]; f[q] = tones("shade snow", dark[q])
    f[beside(mine & (z > 1), size) & ~mine & up & (np.abs(z) < .1) & G.sunny & (f == colour("glacier"))] = colour("snow")                          # no line behind the second step, also on the next tile
    at = lambda x, Y: spot(t, G, [(*turned(*plan(x*ROW, Y), -t.rot), .03)]); there = {(x, Y, n) for n, x, h, Y in t.pans.values()}; more = mate(t, (5 - t.rot) % 6)
    for n, place, _, Y in t.pans.values():
        (c,), (r,) = at(place, Y); tight = c - at(place - 2, Y)[0][0] < 2*FAR[1] + 2 and ((place - 2, Y, n) in there or more and place < -3)          # where two pans come too close the right one is a pixel narrower: snow stays between them
        x, y = np.abs(q % G.w - c - tight/2), q//G.w - r - TOP[n]; i = (y >= 0) & (y < len(FAR)); i[i] = x[i] <= np.array(FAR)[y[i]] - tight/2
        if i.any(): f[q[i]] = tones("night shade" if WATER[n] == "melt" else "shade glacier", dark[q[i]].mean() > .5)
