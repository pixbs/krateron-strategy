# The town "Stealth keep" in the look of the basalt set: a low hangar folded from flat plates, with one mast on its peak. It floats on a slit of the owner's light above a dark foot.
# Beside and before it stand three small blocks, each of its own shape and with one thing of its own: a row of vents, a pale post, a hatch.
VARIANTS = 1
FOOT = (-10, 3)                                                                  # where the light of the town meets the snow, in front of it: px right and down from the middle of the tile
SIDES = (-22, 9)                                                                 # where a wire from the left and from the right meets the town, on the middle row
FOOTING, SLIT = 3, 5                                                             # the slit of light lies between these heights, in pixels
def materials():
    for m, c in dict(hull="night", plate="dusk", pale="shade", cold="glacier", mist="frost", white="snow").items(): mat(m, c)
def wires(t):
    """The coloured wire to the neighbours. Drawn alone it leaves to the front right."""
    for k in gates(t) or [1]:
        U, V = gate(t, k); X, Y = FOOT; rows = [r for r in (2.5, 5.5, 8.5, 11.5) if r > Y]; way = [FOOT]
        if k in (2, 5): trail(t, [(U, 0), (SIDES[k == 2], 0)])
        if k not in (0, 1): continue                                             # what comes from behind goes in behind the houses
        for i, r in enumerate(rows): x = X + (U - X)*(i + 1)/len(rows); way += [(way[-1][0], r), (x, r)]
        trail(t, [*way, (U, V)])

# Points: pixels right and down on the ground, and pixels up. In the picture a point lies at (right, down - up).
FEET = dict(E1=(-22, -4), S1=(-10, 3), S2=(6, 1), E2=(10, -6), R2=(1, -12), R1=(-15, -11.4))
K, KB, M, MB = (-14, -5, 18), (-12, -7.5, 17), (4, -6, 13), (3, -8, 12.5)           # the ridge: peak in front and behind, low end in front and behind
E1t, S1t, S2t, E2t, R2t, R1t = (-20.5, -4.5, 9), (-10.9, 1.1, 8), (5.5, 0, 9), (9.5, -6.5, 8), (1, -11.5, 8), (-14.5, -10.9, 9)
def at(q): return (*plan(q[0], q[1]), q[2]*PZ)
def seen(face, x, row, lift=.4):
    """The point of a face behind a pixel of the picture, a little in front of it."""
    x, row = x + .3, row + .3; a, b, c = (np.array(q, float) for q in face[:3]); n = np.cross(b - a, c - a); y = (n @ a - n[0]*x + n[2]*row)/(n[1] + n[2]) + lift; return x, y, y - row
def build(t):
    turn(t, 0); base(t)                                                          # it always faces the viewer
    lo = {k: (*q, FOOTING) for k, q in FEET.items()}; ft = {k: (q[0]*.95, q[1]*.9, 0) for k, q in FEET.items()}; hi = {k: (*q, SLIT) for k, q in FEET.items()}; names = list(FEET)
    p = Part("Hull"); F = lambda m, *q: p.face([at(v) for v in q], m)
    def L(c, *q, hide=.7): line(t, [at(v) for v in q], c, hide=hide, wall=0 if c == "night" else None)      # wall: so that masts() does not take a joint for a mast
    def on(face, c, *q): L(c, *[seen(face, *v) for v in q])
    def across(face, c, u, v, a=0, b=.9, wall=None):
        """A joint across a face of four corners: from the share u of its first edge to the share v of the one across; a, b: the part of it that is drawn. wall: where a black one shows, 1 from the front and the right, 4 from behind and the left."""
        P, Q = lerp(face[0], face[1], u), lerp(face[3], face[2], v); n = np.cross(np.subtract(at(face[1]), at(face[0])), np.subtract(at(face[2]), at(face[0]))); n = n/np.linalg.norm(n)*.12
        line(t, [tuple(np.array(at(lerp(P, Q, w))) + n) for w in (a, b)], c, hide=.5, wall=wall)

    # the hangar
    for a, b in zip(names, names[1:] + names[:1]): F("glow", lo[a], lo[b], hi[b], hi[a]); F("hull", ft[a], ft[b], lo[b], lo[a])
    chin, roof, end = (hi["S1"], hi["S2"], S2t, S1t), (S1t, S2t, M, K), (hi["S2"], hi["E2"], E2t, S2t)
    rear, side, low = (R2t, R1t, KB, MB), (hi["R2"], hi["R1"], R1t, R2t), (hi["E2"], hi["R2"], R2t, E2t)
    F("hull", hi["E1"], hi["S1"], S1t, K); F("hull", hi["E1"], K, E1t); F("hull", *chin); F("plate", S1t, S2t, M); F("plate", S1t, M, K); F("hull", *end); F("pale", S2t, E2t, M)
    F("hull", *low); F("hull", *side); F("hull", hi["R1"], hi["E1"], E1t, R1t)
    F("hull", E2t, R2t, MB); F("hull", E2t, MB, M); F("plate", R2t, R1t, KB); F("plate", R2t, KB, MB); F("pale", R1t, E1t, KB); F("hull", E1t, K, KB); F("mist", K, M, MB); F("mist", K, MB, KB)
    for u, v in ((.36, .3), (.7, .66)): across(roof, "night", u, v, wall=1)
    for u, v in ((.34, .36), (.68, .7)): across(rear, "night", u, v, wall=4)
    for i in range(4): on(chin, "glacier", (-4 + 2*i, -6), (-4 + 2*i, -6)); q = lerp(FEET["R1"], FEET["R2"], .3 + .125*i); L("glacier", (q[0], q[1] - .3, 6.4), (q[0], q[1] - .3, 6.4))
    L("glacier", hi["S1"], K); L("glacier", S1t, S2t, E2t); L("glacier", R2t, R1t); line(t, [at(K), at(M)], "frost", hide=.7, wall=1); line(t, [at(K), at(M)], "glacier", hide=.7, wall=4)
    L("faction", (*FEET["S1"], FOOTING), (*FEET["S1"], 0))

    # the small blocks: foot and top go round from the front corner to the right
    def block(foot, tops, walls, lid):
        n = len(foot); low = [(*q, 0) for q in foot]
        for i in range(n): j = (i + 1) % n; F(walls[i], low[i], low[j], tops[j]); F(walls[i], low[i], tops[j], tops[i])
        for m, *q in lid: F(m, *[tops[i] if isinstance(i, int) else i for i in q])
        return low, tops
    low, tops = block([(13.5, -2.4), (23, -5.6), (20.6, -9.8), (11.5, -7.6)], [(13.8, -3.4, 8), (22.3, -6.2, 7), (20, -9, 9), (12.2, -7.2, 11)], ["plate", "hull", "plate", "hull"], [("pale", 0, 1, 2), ("pale", 0, 2, 3)])
    L("glacier", tops[3], tops[0], tops[1]); across((tops[0], tops[1], tops[2], tops[3]), "night", .5, .5, .15, .9)
    for i in range(3): on((low[0], low[1], tops[1]), "glacier", (16 + 2*i, -8 - i//2), (16 + 2*i, -7 - i//2))         # vents
    low, tops = block([(16, 8), (20.4, 6.6), (18.6, 4), (13.6, 5.6)], [(16, 7.4, 3), (19.8, 6.3, 3), (18.2, 4.4, 3), (14.4, 5.6, 3)], ["plate", "hull", "plate", "hull"], [("pale", 0, 1, 2), ("pale", 0, 2, 3)])
    L("glacier", tops[3], tops[0], tops[1]); L("frost", (18, 5.6, 3), (18, 5.6, 8))                              # a post
    low, tops = block([(-17, 10), (-9.6, 7.4), (-13.6, 3), (-24, 4.6)], [(-17, 9.2, 4), (-10.6, 7, 2), (-14.2, 3.8, 3), (-22.8, 4.8, 4)], ["plate", "hull", "plate", "hull"], [("pale", 0, 1, 2), ("pale", 0, 2, 3)])
    L("glacier", tops[3], tops[0], tops[1]); F("cold", (-15, 9.5, 0), (-13, 8.8, 0), (-13.2, 8.5, 2), (-15.2, 9.2, 2))      # a hatch
    p.done()
    p = Part("Mast"); mast(p, t, *plan(-12.5, -6.5), 16*PZ, 25.5*PZ, tip=True); p.done(); wires(t)
def paint(idx, G, t, m): masts(idx, G, t)
