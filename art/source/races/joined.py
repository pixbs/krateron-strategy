# What the fields of the five races share: the light, and the ground of one field that may run over many tiles.
# A field is one plan for the whole land: a pattern that repeats from tile to tile, so all tiles have the same pieces in the same places and rows run on over every border, also on turned tiles.
# Every piece belongs to the tile that holds its middle. It is built if it lies wholly on land of the same field, so a field ends in whole pieces before other land and before the field of another owner.
# All measures are px of the picture, right and down from the middle of the tile. From tile to tile it is 2*HALF to the right, or HALF to the right and HALF down: a pattern whose steps divide HALF repeats.
HALF = APOTHEM/PX                                                                # 26.05
UP = .57735                                                                      # so many px down is one px to the right on the ground
STAIR = (2.5, 5.5, 8.5, 11.5)
def light(t, end, z=0):
    """The light of a field runs along the middle row of the tile, on into the next field of the same owner, else to `end` px from the middle. To the wire behind another border it goes down in steps."""
    ends = [HALF + .3 if mate(t, k) else 0 for k in (5, 2)]; at = lambda X, Y: (X, Y, z) if z else (X, Y)
    trail(t, [at(-(ends[0] or end), 0), at(ends[1] or end, 0)])
    for k in gates(t):
        U, V = gate(t, k)
        if k in (2, 5): trail(t, [at(math.copysign(end, U), 0), at(U, 0)]); continue
        s = 1 if V > 0 else -1; way = [(U*.35, 0)]
        for i, r in enumerate(STAIR): x = U*(.35 + .65*(i + 1)/len(STAIR)); way += [(way[-1][0], s*r), (x, s*r)]
        trail(t, [at(*q) for q in (*way, (U, V))])
def wires(t):
    """The steps of the light that leave the middle row, as pieces (X0, Y0, X1, Y1): what stands high keeps clear of them."""
    out = []
    for pts, *_ in getattr(t, "lines", ()):
        P = [shown(*q[:2]) for q in pts]; out += [(min(a, c), min(b, d), max(a, c), max(b, d)) for (a, b), (c, d) in zip(P, P[1:]) if abs(b) + abs(d) > 1]
    return out
def clear(t, X, Y, right=3, down=2):
    """Whether no step of the light passes so near a place."""
    return not any(a - right < X < c + right and b - down < Y < d + down for a, b, c, d in wires(t))
def _strangers(t):
    """The middles of all tiles near this one that are no part of its field, in units."""
    if not hasattr(t, "strangers"):
        t.strangers = []
        for i in range(-2, 3):
            for j in range(-2, 3):
                if not (i or j) or abs(i + j) > 2: continue
                q = None
                if not t.single:
                    behind(t); c = spot(t, S.tiles[0]); q = NET.get((c[0] + 2*i, c[1] + 2*j))
                if not (q and (q.kind, q.owned, q.owner) == (t.kind, t.owned, t.owner)): X, Y = HALF*(2*i + j), -HALF*j; t.strangers.append(plan(X, Y))
        t.strangers = np.array(t.strangers) if t.strangers else np.zeros((0, 2))
    return t.strangers
def room(t, X, Y):
    """How far a place lies inside the field, in units; below 0 it lies outside."""
    s = _strangers(t)
    if not len(s): return 99.0
    return float(((np.array(plan(X, Y)) - s) @ DIRS.T).max(1).min() - APOTHEM)
def mine(t, X, Y):
    """Whether a place lies on this tile. On a border one of the two tiles has it."""
    return (DIRS @ np.array(plan(X + .013, Y + .007))).max() <= APOTHEM
def fits(t, outline, margin=1.0): return all(room(t, *q) >= margin for q in outline)
def rows(t, step, first=0, skip=()):
    """The rows of the tile, `step` px from one to the next: how many rows it is from the light behind it (0 is the row of a light), and Y."""
    n = round(HALF/step); return [(i % n, first + i*step) for i in range(-n, n + 1) if i % n not in skip]
def run(t, Y, step, need, more=0):
    """The pieces of a row that runs on along X: [(X of the left end, X of the right end, whether the row begins here, whether it ends here)]. need(X) says whether the row may stand at X."""
    n = math.ceil((HALF + more)/step) + 1; ok = lambda i: need(i*step) and need((i + 1)*step)
    return [(i*step, (i + 1)*step, not ok(i - 1), not ok(i + 1)) for i in range(-n, n) if mine(t, (i + .5)*step, Y) and ok(i)]
def chance(t, X, Y, salt=0):
    """0..1 for a place in the world: the same on every tile that asks."""
    return dice(t, *plan(X, Y), salt)
