# The town "Desert fortress": the quarry. Where the capital steps up to a tower, the town steps down: one low, wide block of stone around a square court, open to the sky.
# The court goes down in terraces to a pool of the owner's light. It runs out through one cut in the low front, into the snow. A slim wind tower stands on the far corner.
VARIANTS = 1
FOOT = (6, 7)                                                                    # where the light of the town meets the snow, in front of it: px right and down from the middle of the tile
SIDES = (-20, 20)                                                                # where a wire from the left and from the right meets the town, on the middle row
PROW = (-6.3, 9)                                                                 # the front corner of the block, px
STEP = .9                                                                        # units in one step of the plan: all lengths on the ground below are steps
WIDE, DEEP = 11.6, 10.4                                                          # the block, along the front and into the depth
C0, C1, D0, D1 = 2.6, 9.0, 2.2, 7.8                                              # the court in it: left, right, front, rear
GA, GB = 4.4, 6.6                                                                # the cut in the front
FLOOR = 3                                                                        # px, the floor of the court
def T(t, u):
    """Steps along the front (right and back) and into the depth (left and back), from the prow -> x, y."""
    return plan(PROW[0] + STEP*(.8660254*t - .5*u)/PX, PROW[1] - STEP*(.5*t + .8660254*u)*.57735/PX)
def materials():
    for name, tones in dict(
        fort_wall="dusk pale snow snow",                                         # stone: left wall, right wall, top in shadow, top in light
        fort_lip="steel pale snow snow",                                         # the edge of a roof ...
        fort_cornice="night dusk dusk dusk",                                     # ... and the dark row under it
        fort_band="steel steel steel steel",                                     # a layer of darker rock, 1 px
        fort_deep="night shade night shade", fort_step="night shade steel steel",      # all that lies deep: the court with its terraces and the cut
        fort_ledge="steel pale pale pale",                                       # a roof the wind sweeps clear of snow
        ).items(): mat(name, tones); top(name, loose=True)
def wires(t):
    """The coloured wire to the neighbours. Drawn alone it leaves to the front right."""
    for k in gates(t) or [1]:
        U, V = gate(t, k); X, Y = FOOT; rows = [r for r in (2.5, 5.5, 8.5, 11.5) if r > Y]; way = [FOOT]
        if k in (2, 5): trail(t, [(U, 0), (SIDES[k == 2], 0)])
        if k not in (0, 1): continue                                             # what comes from behind goes in behind the houses
        for i, r in enumerate(rows): x = X + (U - X)*(i + 1)/len(rows); way += [(way[-1][0], r), (x, r)]
        trail(t, [*way, (U, V)])
class Mass:
    """A block h px high whose walls lean back. lean: left, front, right, rear, per unit of height. bands: heights of 1 px layers, courses: of dark ones. roof: its material, well: a square hole in it. inner: {wall: material}, walls 0 front, 1 right, 2 rear, 3 left."""
    def __init__(s, p, t0, t1, u0, u1, h, lean, bands=(), courses=(), inner={}, m="fort_wall", lip=True, roof="fort_wall", well=None):
        s.box, s.lean = (t0, t1, u0, u1), lean; a, b, c, d = lean; rows = [m]*h
        for n in bands: rows[n] = "fort_band"
        for n in courses: rows[n] = "fort_cornice"
        if lip: rows[h-1] = rows[h-2] = "fort_lip"; rows[h-3] = "fort_cornice"
        cuts = [0] + [n for n in range(1, h) if rows[n] != rows[n-1]] + [h]
        ring = lambda z: [(*T(t, u), z) for t, u in ((t0 + a*z, u0 + b*z), (t1 - c*z, u0 + b*z), (t1 - c*z, u1 - d*z), (t0 + a*z, u1 - d*z))]
        p.loft([ring(level(n)) for n in cuts], lambda k, i: inner.get(i, rows[cuts[k]]), None if well else roof)
        if not well: return
        w0, w1, v0, v1 = well; z = level(h); hole = [(*T(*q), z) for q in ((w0, v0), (w1, v0), (w1, v1), (w0, v1))]; low = [(x, y, z - 2) for x, y, _ in hole]; R = ring(z)
        for i in range(4): j = (i + 1) % 4; p.face([R[i], R[j], hole[j], hole[i]], roof); p.face([hole[i], hole[j], low[j], low[i]], "fort_deep")
        p.face(low, "fort_deep")
    def at(s, wall, q, n):
        """The point of a wall n px high; q: units along the front for walls 0 and 2, into the depth for 1 and 3."""
        z = level(n); t0, t1, u0, u1 = s.box; a, b, c, d = s.lean
        return *T(*((q, u0 + b*z - .04), (t1 - c*z + .04, q), (q, u1 - d*z + .04), (t0 + a*z - .04, q))[wall]), z
    def slits(s, t, wall, places, lo, hi, tone="night"):
        k = .57735*(level(hi) - level(lo))/2*(s.lean[1], 0, -s.lean[3], 0)[wall]     # upright in the picture although the wall leans
        for q in places: line(t, [s.at(wall, q - k, lo), s.at(wall, q + k, hi)], tone, wall=(1, 3, 4, 0)[wall])
def build(t):
    turn(t, 0); base(t)                                                          # it always faces the viewer
    p = Part("Town"); deep = "fort_deep"; a = .26                                # a: how far the outer walls lean
    Mass(p, C0, GA, 0, D0, 5, (0, a, 0, 0), inner={1: deep, 2: deep}, roof="fort_ledge")     # the low front, left and right of the cut, swept clear of snow
    Mass(p, GB, C1, 0, D0, 5, (0, a, 0, 0), inner={2: deep, 3: deep}, roof="fort_ledge")
    west = Mass(p, 0, C0, 0, DEEP, 9, (a, a, 0, a), (3,), inner={1: deep})       # three wings of unequal height
    east = Mass(p, C1, WIDE, 0, DEEP, 7, (0, a, a, a), (3,), inner={3: deep})
    rear = Mass(p, C0, C1, D1, DEEP, 11, (0, 0, 0, a), (3, 7), inner={0: deep})
    for n, w in ((7, 0), (5, .8)):                                               # the terraces, on three sides of the court
        for t0, t1, u0 in ((C0 + w, C0 + w + .8, D0), (C1 - w - .8, C1 - w, D0), (C0 + w + .8, C1 - w - .8, D1 - w - .8)): Mass(p, t0, t1, u0, D1 - w, n - 2*(t0 > GB), (0, 0, 0, 0), m="fort_step", roof="fort_step", lip=False)
    Mass(p, C0 + 1.6, C1 - 1.6, 1.0, D1 - 1.6, FLOOR, (0, 0, 0, 0), m="fort_step", roof="fort_step", lip=False)
    tower = Mass(p, 8.1, 11.3, 6.8, 10.0, 20, (.05, .05, .05, .05), (7,), (10,), roof="fort_ledge", well=(9.0, 10.4, 7.7, 9.1))
    p.done()
    p = Part("Light"); m = 5.5; w = .35
    def fall(u, hi, lo): p.face([(*T(m - w, u - .05), level(lo)), (*T(m + w, u - .05), level(lo)), (*T(m + w, u - .05), level(hi) + .05), (*T(m - w, u - .05), level(hi) + .05)], "fault")
    def flow(u0, u1, n, w=w): p.face([(*T(m - w, u0 - .05), level(n) + .05), (*T(m + w, u0 - .05), level(n) + .05), (*T(m + w, u1), level(n) + .05), (*T(m - w, u1), level(n) + .05)], "fault")
    fall(D1, 9, 7); flow(D1 - .8, D1, 7); fall(D1 - .8, 7, 5); flow(D1 - 1.6, D1 - .8, 5); fall(D1 - 1.6, 5, FLOOR)                             # from the rear wall down the terraces ...
    flow(3.0, 5.8, FLOOR, 1.4); flow(5.6, D1 - 1.6, FLOOR); flow(1.0, 3.2, FLOOR); fall(1.0, FLOOR, 0); flow(-1.2, 1.0, 0); p.done()                                    # ... through a pool and out of the cut
    for wall, q in ((0, (9.0, 9.7, 10.4)), (2, (9.0, 9.7, 10.4)), (1, (7.7, 8.4, 9.1)), (3, (7.7, 8.4, 9.1))): tower.slits(t, wall, q, 14, 16.6)      # the vents
    z = level(FLOOR) + .1; line(t, [(*T(*q), z) for q in ((m + 1.5, 2.9), (m + 1.5, 5.9), (m - 1.5, 5.9), (m - 1.5, 2.9), (m + 1.5, 2.9))], "pale")      # the rim of the pool
    rear.slits(t, 2, (3.6, 4.4, 5.2), 4, 6); east.slits(t, 1, (1.2, 2.0, 2.8), 1, 3.4)
    west.slits(t, 0, (1.0, 1.7), 4, 6.4)
    wires(t)
def paint(idx, G, t, m): masts(idx, G, t)
