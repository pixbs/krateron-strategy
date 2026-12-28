# capital.py: the foot of a space elevator. A thin shaft with the owner's light goes straight up out of the picture; it stands in an open ring on heavy buttresses,
# and on the right one great arm sweeps from the clamp down to the ground, with a cable stretched over it.
VARIANTS = 1
TONES = (dict(dark="dusk", lit="steel", edge="pale", fine="snow", seam="night", lip="shade"),)      # wall that looks left, wall that looks right, upper faces, windows and cable, joint under the rim, edge of a dark wall against the dark well
CX, CY = -3.5, -2                                                                # the shaft: px right and down from the middle of the tile, on the middle of a pixel
FOOT = (CX, 8.4)                                                                 # where the owner's light meets the snow
SIDES = (-22, 22)                                                                # where a wire from the left and from the right meets the building, on the middle row
RO, RI, R0, R1 = 5.2, 3.5, 17, 23                                                # the ring: radii in units, bottom and top in px
RP = RO + .6                                                                     # radius of the plinth
CLAMP = 32                                                                       # bottom of the clamp, px
CLOUD = ((0, 58), (60, 64), (67, 69), (72, 73))                                  # the shaft ends in pieces, in the cloud above the picture of one tile
PULSES = 24, 43, 52                                                              # where the light in the shaft swells, px up
ARM = ((11.0, 0, 6.4, 0), (11.0, 7, 6.2, 3), (10, 7.6, 6.0, 6), (8.6, 9.6, 5.8, 8), (7.2, 13.2, 5.6, 11), (6.1, 18, 5.2, 15.5), (5.2, 23.2, 4.6, 20.5), (4.0, 25.6, 3.3, 23),
       (2.8, 29.2, 2.3, 26), (1.75, 35, 1.6, 31))                                  # outer and inner edge: units from the shaft, px up
LEG = ((.95, 0, .62, 0), (.95, 6, .6, 3), (.84, 8.5, .56, 6), (.74, 13, .52, 11), (.66, 19, .52, 17))      # the same for a lesser buttress, as a part of its reach
LEGS = (90, 7.6, 2.0, "lit"), (196, 7.4, 1.8, "lit"), (-97, 8.6, 2.4, "dark")      # direction, reach, width, tone of the back


def materials():
    for v, c in enumerate(TONES):
        d, l, e = c["dark"], c["lit"], c["edge"]
        for name, ramp in dict(wall=(d, l, l, e), edge=(l, e, e, e), ledge=(d, l, "snow", "snow"), well=("night",)*4, dark=(d,)*4, lit=(l,)*4).items(): m = "tether%d_%s" % (v, name); mat(m, " ".join(ramp)); top(m, loose=True)


def wires(t):
    """The coloured wire to the neighbours. Drawn alone it leaves to the front right."""
    for k in gates(t) or [1]:
        U, V = gate(t, k); X, Y = FOOT; rows = [r for r in (2.5, 5.5, 8.5, 11.5) if r > Y]; way = [FOOT]
        if k in (2, 5): trail(t, [(U, 0), (SIDES[k == 2], 0)])
        if k not in (0, 1): continue                                             # what comes from behind goes in behind the building
        for i, r in enumerate(rows): x = X + (U - X)*(i + 1)/len(rows); way += [(way[-1][0], r), (x, r)]
        trail(t, [*way, (U, V)])


def build(t):
    turn(t, 0); base(t)                                                          # it always faces the viewer
    m = "tether%d_" % t.variant; c = TONES[t.variant]; lit, edge, fine, seam, lip = (c[k] for k in ("lit", "edge", "fine", "seam", "lip"))
    x0, y0 = plan(CX, CY); up = lambda X, n: (*plan(CX + X, CY), n*PZ); r12 = lambda r: ngon(12, r, x0, y0, 15); dot = lambda p: line(t, [p, p], fine)
    def at(r, a, n):
        """A point on a wall of twelve sides round the shaft: radius, direction, px up."""
        r *= cos(radians(15))/cos(radians((a + 15) % 30 - 15)) + .004; return x0 + r*cos(radians(a)), y0 + r*sin(radians(a)), n*PZ
    def on(r, X, n, back=False):
        """The same by the px right of the shaft, on the side that faces the viewer or on the one behind."""
        lo, hi = (-150, 30) if not back else (210, 30)
        for _ in range(24): a = (lo + hi)/2; lo, hi = (a, hi) if shown(*at(r, a, 0)[:2])[0] - CX < X else (lo, a)
        return at(r, lo, n)
    def blade(p, az, rows, w0, w1, back):
        """A buttress: a curved wall that stands on edge, w0 wide at its foot and w1 at its head. Gives back: a point at step s, from 0 the outer to 1 the inner edge, on side h."""
        c, s = cos(radians(az)), sin(radians(az)); q = lambda r, h, n: (x0 + c*r - s*h, y0 + s*r + c*h, n*PZ); wide = lambda i: (w0 + (w1 - w0)*i/(len(rows) - 1))/2
        rings = [[q(ro, wide(i), zo), q(ri, wide(i), zi), q(ri, -wide(i), zi), q(ro, -wide(i), zo)] for i, (ro, zo, ri, zi) in enumerate(rows)]
        p.loft(rings, lambda k, i: (m + "wall", m + "well", m + "wall", back if k else m + "wall")[i], top=back)
        def spot(i, f, h): k = min(int(i), len(rows) - 2); ro, zo, ri, zi = lerp(rows[k], rows[k + 1], i - k); return q(ro + (ri - ro)*f, h*(wide(i) + .02), zo + (zi - zo)*f)
        return q, spot
    def block(p, az, R, d, w, n, more=0):
        """An anchor block, snow on its top; more: how much further it reaches to the viewer."""
        c, s = cos(radians(az)), sin(radians(az)); p.extrude([(x0 + c*r - s*h, y0 + s*r + c*h) for r, h in ((R - d, -w/2), (R, -w/2), (R, w/2 + more), (R - d, w/2 + more))], 0, level(n), m + "ledge")

    # ---- the foot: slabs in the snow, a plinth, the well
    p = Part("Plinth"); p.loft([ring(r12(RP), 0), ring(r12(RP), level(2))], m + "ledge"); p.face(ring(r12(RI), level(2) + .03), m + "well"); p.done()
    line(t, [at(RP + 1.3, a, .1) for a in range(-105, -14, 30)], "glacier")
    for a in range(-105, -44, 30): line(t, [at(RP, a, .1), at(RP + 1.3, a, .1)], "glacier")
    for a in range(-105, -14, 30): line(t, [at(RI + .1, a, 2.7), at(RP - .1, a, 2.7)], "glacier")
    p = Part("Shell"); arc = lambda r, n: [at(r, a, n) for a in range(30, 211, 15)]
    p.loft([arc(RI, 2), arc(RI, R0 + 1)], m + "well", False, closed=False); p.loft([arc(RI + .1, 2)[::-1], arc(RI + .1, R0 + 1)[::-1]], m + "wall", False, closed=False); p.done()
    line(t, [at(2.5, a, 2.6) for a in range(-135, 226, 30)])      # light round the foot of the shaft

    # ---- the buttresses
    p = Part("Legs")
    for az, R, w, tone in LEGS:
        _, spot = blade(p, az, [(a*R, b, c*R, d) for a, b, c, d in LEG], w, w*.7, m + tone); block(p, az, R, *((3.2, 2.6, 4, 1.9) if az == 196 else (2.2, w + 1.1, 5)))
        line(t, [spot(i/4, 0, -1 if az < 0 else 1) for i in range(4, 17)], edge)      # one pale edge
    a = radians(196); side = lambda r, h: (x0 + cos(a)*r - sin(a)*h, y0 + sin(a)*r + cos(a)*h)
    for r, h, w, d, n in ((6.5, 2.1, 1.7, 1.4, 5), (4.9, 2.4, 1.1, 1.1, 3)): p.box(*side(r, h), level(4), w, d, n*PZ, m + "ledge")      # huts
    for r, h, n in ((7.0, -.7, 16), (6.2, -.4, 13)): mast(p, t, *side(r, h), level(4), n*PZ)
    p.done(); hx, hy = side(6.5, 2.1); dot((hx + .1, hy - .72, 6.2*PZ))                     # a window

    # ---- the arm
    p = Part("Arm"); q, spot = blade(p, 0, ARM, 2.6, 1.7, m + "edge"); block(p, 0, 11.0, 2.4, 3.6, 7); p.box(*q(10.6, 0, 0)[:2], 0, .9, .9, 13.4*PZ, m + "wall"); p.done()
    line(t, [spot(i/4, .97, -1) for i in range(26, 37)], lip)
    for i in range(8, 34, 5): line(t, [spot(i/4, 0, -1), spot(i/4, 0, 1)], lit)      # its back in segments
    for n in range(3): dot(q(7.6, -1.25, 2.2 + 3*n))                           # windows
    line(t, [q(2.0, 0, CLAMP + 10), q(10.6, 0, 14)], fine, below="night", hide=1.2)      # the cable

    # ---- the ring
    p = Part("Ring"); xs = range(-13, 12)
    p.loft([ring(r12(r), n*PZ) for r, n in ((RI, R0), (RO, R0), (RO, R1), (RI, R1), (RI, R0))], lambda k, i: (m + "well", m + "wall", m + "edge", m + "well")[k], False); p.done()
    for a, b in zip(xs, list(xs)[1:]): line(t, [on(RO, a, R1 - 1.6), on(RO, b, R1 - 1.6)], seam)      # in pieces of two points: masts() takes no longer black line
    line(t, [on(RO, X, R0 + .5) for X in range(-7, 9)], lip)
    for X in range(-12, 13, 3): dot(on(RO, X, R0 + 2.4))
    line(t, [on(RI - .1, X, R1 - 1.5, True) for X in range(-8, 9)])                   # one line of light round the eye

    # ---- the shaft and its clamp
    p = Part("Clamp"); jaw = lambda g, n: [(*plan(CX + X*(1 + g/4.5), CY + Y*(1 + g/4.5)), n*PZ) for X, Y in ((-4.5, 1.5), (4.5, 1.5), (4.5, -.5), (3.5, -1.5), (-3.5, -1.5), (-4.5, -.5))]
    p.loft([jaw(0, CLAMP), jaw(0, CLAMP + 2)], m + "wall", m + "edge"); p.loft([jaw(-.1, CLAMP + 2), jaw(-.1, CLAMP + 5)], "glow", False); p.loft([jaw(0, CLAMP + 5), jaw(0, CLAMP + 7)], m + "wall", m + "ledge"); p.box(*q(1.75, 0, 0)[:2], level(CLAMP + 6), .6, .6, 3.6*PZ, m + "wall"); p.done()
    p = Part("Shaft"); p.prism(x0, y0, 0, .3, CLOUD[0][1]*PZ, m + "well"); p.done()
    for X, c in ((-2, edge), (-1, "night"), (1, "night"), (2, edge), (0, "faction")):
        for a, b in CLOUD: line(t, [up(X, max(a, 3)), up(X, b)], c)
    for n in PULSES:
        for X in (-1, 1): line(t, [up(X, n), up(X, n + 1)])
        line(t, [up(0, n - 1), up(0, n + 2)], "snow")
    line(t, [up(0, 3), on(RP, 0, 2.6), (*plan(*FOOT), .1)], hide=1.2)            # out of the well, over the plinth, down to the snow
    wires(t)


def paint(idx, G, t, m):
    masts(idx, G, t); q = np.pad(idx == colour("shade"), 1); n = q[:-2, 1:-1]*1 + q[2:, 1:-1] + q[1:-1, :-2] + q[1:-1, 2:]
    idx[q[1:-1, 1:-1] & (n < 1) & m & (G.L[:, 2] < .1).reshape(idx.shape)] = colour("snow")      # no single pixel of shadow on the snow
