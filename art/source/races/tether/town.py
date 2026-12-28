# town.py: a sliced drum with an open ring as its top, the owner's light in its dark well. From behind the ring a wall sweeps in one curve to the right and down to a small block,
# and a thin cable runs from two posts on the ring to that block. On the left a flat platform with one row of windows.
VARIANTS = 1
FOOT = (-6.5, 7)                                                                   # where the light of the town meets the snow, in front of it: px right and down from the middle of the tile
SIDES = (-23, 20)                                                                # where a wire from the left and from the right meets the town, on the middle row
TONES = dict(dark="dusk", lit="steel", edge="pale", fine="snow", seam="night", lip="shade")      # as in the capital
CX, CY = -6.5, -1                                                                  # the drum: px right and down from the middle of the tile
RO, RI, HIGH, LEAN, RIM = 3.2, 2.3, 14.5, .62, 3                                 # its radii in units; the height of its middle, px; how much lower per unit to the right; height of the rim, px
WALL = ((-2, -5, 13.5), (3, -8, 15), (9, -8.6, 14.5), (14.5, -6.5, 12), (18, -3, 8.6), (19.4, 1, 6), (19, 4.8, 4.6))      # the wall: px right, px down, px high
THICK = .56                                                                      # half its thickness, units
RIBS, PANES = (6, 11, 16, 20), (9, 1.12, range(5, 8))                                # steps of the wall with a joint; its row of windows: px up, distance in units, which


def materials():
    d, l, e = (TONES[k] for k in ("dark", "lit", "edge"))
    for name, ramp in dict(wall=(d, l, l, e), edge=(l, e, e, e), ledge=(d, l, "snow", "snow"), well=("night",)*4).items(): m = "tether_town_" + name; mat(m, " ".join(ramp)); top(m, loose=True)


def wires(t):
    """The coloured wire to the neighbours. Drawn alone it leaves to the front right."""
    for k in gates(t) or [1]:
        U, V = gate(t, k); X, Y = FOOT; rows = [r for r in (2.5, 5.5, 8.5, 11.5) if r > Y]; way = [FOOT]
        if k in (2, 5): trail(t, [(U, 0), (SIDES[k == 2], 0)])
        if k not in (0, 1): continue                                             # what comes from behind goes in behind the houses
        for i, r in enumerate(rows): x = X + (U - X)*(i + 1)/len(rows); way += [(way[-1][0], r), (x, r)]
        trail(t, [*way, (U, V)])


def build(t):
    turn(t, 0); base(t)                                                          # it always faces the viewer
    m = "tether_town_"; edge, fine, seam, lip = (TONES[k] for k in ("edge", "fine", "seam", "lip"))
    x0, y0 = plan(CX, CY); dot = lambda p: line(t, [p, p], fine); q = lambda X, Y, n: (*plan(X, Y), n*PZ)
    def at(r, a, n, cut=0):
        """A point on the drum of twelve sides: radius, direction in the picture (0 right, -90 to the viewer), px up; cut: how much of the slant of the top it follows."""
        r *= cos(radians(15))/cos(radians((a + 15) % 30 - 15)) + .004; X = r*cos(radians(a)); a = radians(a + 30); return x0 + r*cos(a), y0 + r*sin(a), n*PZ - cut*LEAN*X*PZ
    turn12 = range(15, 375, 30); arc = lambda r, n, cut: [at(r, a, n, cut) for a in turn12]

    # ---- the drum with its ring
    p = Part("Drum")
    p.loft([arc(RO + .5, 0, 0), arc(RO + .5, 1.6, 0)], m + "ledge")
    p.loft([arc(RO, 1.5, 0), arc(RO, HIGH - RIM, 1)], m + "wall", False)
    p.loft([arc(RI, 3, 0), arc(RO + .25, HIGH - RIM, 1), arc(RO + .25, HIGH, 1), arc(RI, HIGH, 1), arc(RI, 3, 0)], lambda k, i: (m + "well", m + "wall", m + "edge", m + "well")[k], False); p.face(arc(RI, 3, 0), m + "well"); p.done()
    for a in range(-180, 180, 15): line(t, [at(RO - .1, b, HIGH - RIM - .4, 1) for b in (a, a + 15)], seam)      # in pieces of two points: masts() takes no longer black line
    for a in (*(-90 + s*b for s in (-1, 1) for b in (17, 32, 49)), *range(41, 140, 14)): dot(at(RO, a, HIGH - RIM - 2.6, 1))

    line(t, [*arc(RI + .1, HIGH + .1, 1), arc(RI + .1, HIGH + .1, 1)[0]], "faction")   # the light on the rim: from right above the well shows none

    # ---- the wall and its block
    P = [plan(X, Y) for X, Y, _ in WALL]; fall = [n for *_, n in WALL]; N = 4; path, high = [], []
    for i in range(len(P) - 1):                                                  # an even curve through the points
        a, b, c, d = (P[max(0, min(len(P) - 1, i + j))] for j in (-1, 0, 1, 2)); e, f, g, h = (fall[max(0, min(len(P) - 1, i + j))] for j in (-1, 0, 1, 2))
        for u in [k/N for k in range(N + (i == len(P) - 2))]:
            w = (-u + 2*u*u - u**3)/2, (2 - 5*u*u + 3*u**3)/2, (u + 4*u*u - 3*u**3)/2, (u**3 - u*u)/2; path.append(tuple(sum(k*v[j] for k, v in zip(w, (a, b, c, d))) for j in (0, 1))); high.append(sum(k*v for k, v in zip(w, (e, f, g, h))))
    def on(i, h, n):
        """A point of the wall: step, side (-1 inside, 1 outside), px up."""
        k = max(0, min(len(path) - 1, i)); (a, b), (c, d) = path[max(0, k - 1)], path[min(len(path) - 1, k + 1)]; l = hypot(c - a, d - b); s = h*THICK; return path[k][0] - (d - b)/l*s, path[k][1] + (c - a)/l*s, n*PZ
    p = Part("Wall"); rings = [[on(i, 1, 0), on(i, 1, high[i]), on(i, -1, high[i]), on(i, -1, 0)] for i in range(len(path))]
    p.loft(rings, lambda k, i: (m + "wall", m + "edge", m + "wall", m + "well")[i], top=m + "wall", bottom=m + "wall")
    p.extrude([plan(X, Y) for X, Y in ((16, 6), (18.5, 7.5), (21.5, 5.8), (19, 4.3))], 0, level(6), m + "ledge"); p.done()
    for i in RIBS:
        for h in (-1.05, 1.05): line(t, [on(i, h, .2), on(i, h, high[i] - 1.2)], lip)
    far = [0]
    for a, b in zip(path, path[1:]): far.append(far[-1] + math.dist(a, b))
    n, d, some = PANES
    for k in some:
        i = max(i for i, v in enumerate(far) if v <= k*d); u = (k*d - far[i])/(far[i + 1] - far[i])
        for h in (-1.05, 1.05): dot(lerp(on(i, h, n), on(i + 1, h, n), u))
    line(t, [on(i, 1, high[i]) for i in range(len(path))], TONES["lit"])         # the far edge of its top, so that it stands off from snow and sky

    # ---- the platform on the left, a house inside the curve
    p = Part("Houses"); slab = lambda X, Y, w, d, n: p.extrude([plan(X + a, Y + b) for a, b in ((0, 0), (w, w*.33), (w + d, w*.33 - d*.5), (d, -d*.5))], 0, level(n), m + "ledge")
    slab(-23.5, 1, 9, 5, 5); slab(3.5, 0, 6, 4, 4); p.done()
    for k in range(3): dot(q(-22 + 3*k, 1.6 + k, 3.2))
    for k in range(2): dot(q(5 + 2*k, .5 + .67*k, 2.6))

    # ---- two posts on the ring, the cable to the block
    p = Part("Posts"); a, b, c = at((RO + RI)/2, 62, HIGH, 1), at((RO + RI)/2, 128, HIGH, 1), (*plan(19, 5.8), level(6))
    mast(p, t, *a, a[2] + 9*PZ); mast(p, t, *b, b[2] + 6*PZ); mast(p, t, *c, c[2] + 3*PZ); p.done(); a, c = (*a[:2], a[2] + 9*PZ), (*c[:2], c[2] + 3*PZ)
    l = math.dist(a[:2], c[:2]); u, v = (a[1] - c[1])/l*.4, (c[0] - a[0])/l*.4; line(t, [(a[0] + u, a[1] + v, a[2]), (c[0] + u, c[1] + v, c[2])], "dusk", hide=1.2); line(t, [a, c], fine, below="night", hide=1.2)

    # ---- the light: in the well, down the front, to the snow
    line(t, [(x0, y0, 5*PZ), (x0, y0, (HIGH + 3)*PZ)])
    line(t, [at(RO + .3, -90, HIGH - RIM - .5), at(RO + .02, -90, 1.5), at(RO + .55, -90, 1.6), at(RO + .55, -90, .1), (*plan(*FOOT), .1)], hide=1.2)
    wires(t)


def paint(idx, G, t, m): masts(idx, G, t)
