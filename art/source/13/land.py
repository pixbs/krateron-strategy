# Bare land: a snow plain, here and there with plates of blown ice (base() lays them, in fields that belong to the world). 0: nothing else; 1: a crevasse,
# the capital's fault without its light, another one in every place. Where the light of a realm crosses the tile there is nothing but the light: no ice, no crevasse.
VARIANTS = 2
SPOTS = np.array([(X + .5, Y) for X in range(-20, 21) for Y in range(-13, 1)])[:, None]          # where a crevasse may begin, at its far end
# What a tile covers in the picture with all that stands on it, and with its shadow, however it is turned: left, right, top and bottom, in pixels from its middle. Over
# the tips of its masts some air belongs to it, or the crevasse looks like a wire that leaves them.
COVERS = dict(capital=((-25, 25, -60, 14), (-43, 0, -26, 14)), town=((-24, 25, -36, 14), (-34, 0, -19, 14)), forest=((-29, 24, -30, 14),))

def build(t):
    base(t); crossing(t)
    if t.variant and not gates(t): crevasse(t)
def crevasse(t):
    """One calm line away from the viewer that never turns back, 14 to 21 pixels long: 1 across for 2 down, with one flatter piece. No border, no joint and no wire has this slant, and it has
    the pale tone of the ice: a dark one looked like a dead wire beside the live net. It lies free in the snow: well inside the tile, off the plates, not behind a house or in its shadow. A
    tile without such a place has none."""
    r = random.Random(dice(t, 0, 0, 220))
    for n in (8, 7, 7, 6, 6):                                                    # shorter where there is little room
        d, a = r.choice((-1, 1)), r.randint(2, n - 2); way = [(0, 0)]
        for x, y in ((a, 2*a), r.choice(((3, 1), (3, 1), (4, 4))), (n - a, 2*n - 2*a)): way.append((way[-1][0] + d*x, way[-1][1] + y))
        X, Y = np.moveaxis(SPOTS + [lerp(p, q, i/8) for p, q in zip(way, way[1:]) for i in range(9)], 2, 0); x, y = turned(*plan(X, Y), -t.rot); ok = np.hypot(x, y) < 8.4
        for u, v in (c for s in getattr(t, "stands", ()) for c in s.cen): ok &= np.hypot(x - u, y - v) > 3.4
        for q in NET.values():
            u, v = shown(q.x - t.x, q.y - t.y)
            for x0, x1, y0, y1 in COVERS.get(q.kind, ()): ok &= (X < u + x0) | (X > u + x1) | (Y < v + y0) | (Y > v + y1)
        at = np.nonzero(ok.all(1))[0]
        if len(at): o = SPOTS[r.choice(at), 0]; return line(t, [(*turned(*plan(*(o + p)), -t.rot), .02) for p in way], "glacier")
