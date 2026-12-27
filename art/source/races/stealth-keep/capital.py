# The capital "Stealth keep" in the look of the basalt set: a black hull folded from flat plates, one steep fin on the left, a low body on the right.
# It floats on a slit of the owner's light above a dark foot. In the fold of the front lies a lit court with the gate, its post and a ramp.
VARIANTS = 1
SIDES = (-24, 24)                                                                # where a wire from the left and from the right meets the building, on the middle row
FOOTING, SLIT = 5, 7                                                             # the slit of light lies between these heights, in pixels
def materials():
    for m, c in dict(hull="night", plate="dusk", pale="shade", cold="glacier", mist="frost", white="snow").items(): mat(m, c)
def wires(t):
    """The coloured wires to the neighbours: to the left from the front corner under the fin, to the right from the lip of the court. Drawn alone it leaves to the right."""
    for k in gates(t) or [1]:
        U, V = gate(t, k)
        if k in (2, 5): trail(t, [(U, 0), (SIDES[k == 2], 0)])
        if k == 0: trail(t, [(-8, 7), (-8, 11.5), (U, 11.5), (U, V)])
        if k == 1: trail(t, [(9, 8), (9, 11.5), (U, 11.5), (U, V)])              # what comes from behind goes in behind the building

# Points of the hull: pixels right and down on the ground, and pixels up. In the picture a point lies at (right, down - up).
FEET = dict(E1=(-20, -2), S1=(-8, 8), N1=(1, 1), S2=(12, 6), E2=(20, -2), R3=(15, -9), R2=(-1, -12), R1=(-16, -9))
K, KL, KR, KB = (-10, 4, 45), (-15, 1, 38), (-2, 0, 32), (-7, -3, 37)            # the fin: tip, left shoulder, right shoulder, back
Q1, E1t, N1t, S2t, E2t = (-15, 1, 13), (-20, -2, 9), (1, 1, 15), (12, 5, 15), (20, -2, 13)
R3t, R2t, R1t, T1, M2 = (20, -8, 15), (-1, -12, 17), (-14, -9, 9), (-1, -1, 26), (19, -5, 15)
def at(q): return (*plan(q[0], q[1]), q[2]*PZ)
def seen(face, x, row, lift=.4):
    """The point of a face behind a pixel of the picture, a little in front of it."""
    x, row = x + .3, row + .3; a, b, c = (np.array(q, float) for q in face); n = np.cross(b - a, c - a); y = (n @ a - n[0]*x + n[2]*row)/(n[1] + n[2]) + lift; return x, y, y - row
def build(t):
    turn(t, 0); base(t)                                                          # it always faces the viewer
    lo = {k: (*q, FOOTING) for k, q in FEET.items()}; ft = {k: (q[0]*.95, q[1]*.9, 0) for k, q in FEET.items()}; hi = {k: (*q, SLIT) for k, q in FEET.items()}; names = list(FEET)
    p = Part("Hull"); F = lambda m, *q: p.face([at(v) for v in q], m)
    def L(c, *q): line(t, [at(v) for v in q], c, hide=1.2, wall=0 if c == "night" else None)            # wall: so that masts() does not take a joint for a mast
    def on(face, c, *q): L(c, *[seen(face, *v) for v in q])
    for a, b in zip(names, names[1:] + names[:1]): F("glow", lo[a], lo[b], hi[b], hi[a]); F("hull", ft[a], ft[b], lo[b], lo[a])
    F("hull", hi["E1"], hi["S1"], K, KL, Q1, E1t)
    F("plate", hi["S1"], hi["N1"], N1t, K); F("plate", K, N1t, T1, KR)
    F("hull", hi["N1"], hi["S2"], S2t, N1t); F("hull", hi["S2"], hi["E2"], E2t, S2t); F("hull", hi["E2"], hi["R3"], R3t, E2t)
    F("hull", hi["R3"], hi["R2"], R2t, R3t); F("hull", hi["R2"], hi["R1"], R1t, R2t); F("hull", hi["R1"], hi["E1"], E1t, R1t)
    F("plate", N1t, S2t, M2); F("hull", N1t, M2, T1); F("plate", S2t, E2t, M2); F("hull", E2t, R3t, M2)
    F("hull", T1, M2, R3t); F("plate", T1, R3t, R2t); F("pale", T1, R2t, KB); F("hull", T1, KB, KR)
    F("plate", KB, R2t, R1t); F("hull", KB, R1t, KL); F("plate", KL, R1t, Q1); F("hull", Q1, R1t, E1t)
    F("white", K, KR, KB); F("hull", K, KB, KL)

    # the joints of the plates, black on blue and blue on black, windows, and on top of them the pale edges
    S1h = hi["S1"]; roof, left, right, body, flank = (N1t, S2t, M2), (S1h, K, KL), (S1h, N1t, K), (hi["N1"], hi["S2"], S2t), (hi["S2"], hi["E2"], E2t)
    for a, b in (((-8, -27), (-2, -30)), ((-7, -18), (-1, -21)), ((-6, -8), (0, -11))): on(right, "night", a, b)
    on(roof, "night", (14, -12), (17, -18)); on(roof, "night", (8, -14), (10, -14)); on(roof, "night", (8, -15), (10, -15)); on(roof, "glacier", (8, -16), (10, -16))
    back = (N1t, M2, T1)                                                         # the black slope behind the deck
    on(back, "shade", (1, -22), (12, -20)); on(back, "shade", (5, -21), (5, -16)); on(back, "shade", (10, -20), (10, -18))
    on(left, "shade", (-14, -25), (-11, -8)); on(left, "shade", (-17, -9), (-10, -5.5))
    on(left, "glacier", (-12, -31), (-12, -28))
    for i in range(3): on(left, "glacier", (-14, -15 + 2*i), (-14, -15 + 2*i))
    for i in range(4): on(body, "glacier", (3 + 2*i, -9 + i), (3 + 2*i, -9 + i))
    on(flank, "shade", (16, -10), (16, -6))
    for a, b, u in (("E1", "S1", .35), ("E1", "S1", .7), ("S1", "N1", .5), ("S2", "E2", .03), ("S2", "E2", .5)): L("shade", (*lerp(FEET[a], FEET[b], u), 4), (*lerp(ft[a], ft[b], u)[:2], 1))      # joints of the foot
    L("glacier", S1h, K); L("glacier", N1t, S2t, E2t); line(t, [at((x, y, n + .5)) for x, y, n in (R2t, R3t, E2t)], "frost", hide=2.5); L("glacier", E1t, Q1)
    L("faction", (*FEET["S1"], FOOTING), (*FEET["S1"], 0))

    # behind: three planes that meet in the top of the fin, a joint every third of the way up, one group of windows, a gate in the wall below them and a line of light up to it
    def far(face, c, *q, lift=.12, hide=.6):
        """A line on a face behind. Its points: how far from the first corner to the second, and to the third."""
        a, b, d = (np.array(at(v)) for v in face); n = np.cross(b - a, d - a); n = n/np.linalg.norm(n)*lift; n = n if n[1] > 0 else -n; line(t, [tuple(a + (b - a)*u + (d - a)*v + n) for u, v in q], c, hide=hide, wall=4 if c == "night" else None)
    main, slim, low, side = (KB, R2t, R1t), (KB, T1, R2t), (R2t, R3t, T1), (KB, R1t, KL)
    for u in (.4, .7): far(main, "night", (u, .03), (.03, u)); far(side, "shade", (u, .04), (u*.75, 1 - u))
    far(main, "night", (.7*.5, .7*.5), (.5, .5)); far(main, "night", (.4*.42, .4*.58), (.7*.42, .7*.58))
    far(low, "night", (.5, .02), (.3, .62)); far(slim, "night", (.0, .5), (.42, .5))
    for i in range(4): far(main, "glacier", (.62 - .07*i, .2 + .07*i), (.62 - .07*i, .2 + .07*i), lift=.2)
    for i in range(3): far(low, "glacier", (.42 + .1*i, .16), (.42 + .1*i, .16), lift=.2)
    L("glacier", KB, R2t); L("shade", KB, R1t); L("glacier", R1t, R2t, R3t)
    g = [lerp(FEET["R1"], FEET["R2"], u) for u in (.42, .62)]; F("cold", *[(x, y - .5, n) for (x, y), n in ((g[1], SLIT), (g[0], SLIT), (g[0], SLIT + 5), (g[1], SLIT + 5))]); q = [lerp(g[0], g[1], u) for u in (.14, .86)]
    F("hull", *[(x, y - .8, n) for (x, y), n in ((q[1], SLIT), (q[0], SLIT), (q[0], SLIT + 4), (q[1], SLIT + 4))])

    # on the deck: a house with the tall mast, a hatch, tail fins, a short mast
    def house(x, y, w, d, n0, n1):
        a, b, c, e = (x, y), (x + w, y - w*.55), (x + w - d, y - (w + d)*.55), (x - d, y - d*.55); F("plate", (*a, n0), (*b, n0), (*b, n1), (*a, n1)); F("hull", (*e, n0), (*a, n0), (*a, n1), (*e, n1))
        F("pale", (*a, n1), (*b, n1), (*c, n1), (*e, n1)); L("frost", (*e, n1), (*a, n1), (*b, n1))
    house(6, -2, 5, 4, 12, 25)
    for x, y, n, h in ((19, -7, 13, 25), (14, -8, 14, 27)): F("hull", (x - 4, y - 2, n), (x, y, n), (x, y - 1, h))
    p.done()
    p = Part("Mast")
    for x, y, a, b, tip in ((6, -4, 24, 39, True), (9, -5, 24, 33, False)): mast(p, t, *plan(x, y), a*PZ, b*PZ, tip=tip)
    p.done()

    # the court: light on the floor, the ramp, the gate and its post
    p = Part("Court"); flat = lambda m, n, *q: F(m, *[(x, y, n) for x, y in q])
    flat("glow", .03, (-8, 7), (1, 0), (13, 4), (14, 8), (6, 9.2), (-3, 10.2), (-8, 8.6))
    flat("hull", .05, (3, 2), (6, 3), (0, 13), (-3, 13)); L("shade", (6, 3, .4), (0, 13, .4))
    for x, y in ((3.8, 5), (2, 8), (.2, 11)): L("frost", (x, y, .5), (x, y, .5))
    F("mist", (4, 3.4, 0), (6, 3.6, 0), (6, 3.6, 5), (4, 3.4, 5))
    # broken plates of the old lava round the foot
    def slab(n, *q):
        for a, b in zip(q, q[1:] + q[:1]): F("hull", (*a, 0), (*b, 0), (*b, n), (*a, n))
        flat("plate", n, *q)
    slab(2, (-24, 2), (-18, 5), (-9, 7), (-16, -8), (-23, -6)); slab(1, (-20, 6), (-14, 10), (-9, 9), (-9, 6), (-14, 4)); slab(3, (17, 4), (20, 6), (24, 4), (24, -6), (20, -8), (17, -4))
    L("night", (-23, -2, 2.1), (-17, 0, 2.1)); L("night", (18, 0, 3.1), (24, -1, 3.1))
    p.done(); wires(t)
def paint(idx, G, t, m): masts(idx, G, t)
