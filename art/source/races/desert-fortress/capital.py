# The capital "Desert fortress": four stone masses with sloping walls, stepped up to a tower with masts at the back left.
# One canyon splits the front, and the owner's light falls down in it from step to step and out over the snow.
VARIANTS = 1
FOOT = (7.5, 5.5)                                                                # where the owner's light meets the snow: px right and down from the middle of the tile
SIDES = (-17, 17)                                                                # where a wire from the left and from the right meets the building, on the middle row
PROW = (-7.5, 9)                                                                 # the front corner of the left block, px
GA, GB = 5.6, 9.7                                                                # the canyon lies between them, units along the front
STAIR = 9, 13, 6, 7                                                             # left, right, foot in px, number of steps: 1 px tread, 1 px riser
def T(t, u):
    """Units along the front (right and back) and into the depth (left and back), from the prow -> x, y."""
    return plan(PROW[0] + (.8660254*t - .5*u)/PX, PROW[1] - (.5*t + .8660254*u)*.57735/PX)
def materials():
    for name, tones in dict(
        fort_wall="dusk pale snow snow",                                         # stone: left wall, right wall, top in shadow, top in light
        fort_lip="steel pale snow snow",                                          # the edge of a roof ...
        fort_cornice="night dusk dusk dusk",                                     # ... and the dark row under it
        fort_band="steel steel steel steel",                                         # a layer of darker rock, 1 px
        fort_red="steel steel pale snow", fort_dark="dusk steel steel steel",         # rough rock at the foot, in turns, with snow on its ledges
        fort_deep="night shade night shade", fort_step="night shade steel steel",  # all that lies deep: wells, canyon and its landings
        fort_stair="dusk dusk pale pale",                                        # riser and tread
        fort_mast="snow snow snow snow").items(): mat(name, tones); top(name, loose=True)
def wires(t):
    """The coloured wire to the neighbours. Drawn alone it leaves to the front right."""
    X, Y = FOOT
    for k in gates(t) or [1]:
        U, V = gate(t, k)
        if k in (2, 5): trail(t, [(U, 0), (SIDES[k == 2], 0)])
        if k == 1: trail(t, [FOOT, (X, 8.5), (X + 3, 8.5), (X + 3, 11.5), (U, 11.5), (U, V)])
        if k == 0: trail(t, [FOOT, (X, 11), (X - 3, 11), (X - 3, V), (U, V)])
class Mass:
    """A block h px high whose walls lean back. lean: left, front, right, rear, per unit of height. bands: heights of 1 px layers. well: a square hole in the roof."""
    def __init__(s, p, t0, t1, u0, u1, h, lean, bands=(), well=None, inner=None, m="fort_wall", lip=True):
        a, b, c, d = lean; s.t0, s.u0, s.lean, s.h = t0, u0, lean, h
        rows = [m]*h
        for n in bands: rows[n] = "fort_band"
        if lip: rows[h-1] = rows[h-2] = "fort_lip"; rows[h-3] = "fort_cornice"
        cuts = [0] + [n for n in range(1, h) if rows[n] != rows[n-1]] + [h]; z = level(h)
        ring = lambda z: [(*T(t, u), z) for t, u in ((t0 + a*z, u0 + b*z), (t1 - c*z, u0 + b*z), (t1 - c*z, u1 - d*z), (t0 + a*z, u1 - d*z))]
        p.loft([ring(level(n)) for n in cuts], lambda k, i: inner if inner and i == 3 else rows[cuts[k]], None if well else m)
        if not well: return
        w0, w1, v0, v1 = well; hole = [(*T(*q), z) for q in ((w0, v0), (w1, v0), (w1, v1), (w0, v1))]; low = [(x, y, z - 3.2) for x, y, _ in hole]; R = ring(z)
        for i in range(4): j = (i + 1) % 4; p.face([R[i], R[j], hole[j], hole[i]], m); p.face([hole[i], hole[j], low[j], low[i]], "fort_deep")
        p.face(low, "fort_deep")
    def front(s, X, n):
        """The point of the front wall in column X, n px high."""
        z = level(n); u = s.u0 + s.lean[1]*z; return *T(((X - PROW[0])*PX + .5*u)/.8660254, u - .04), z
    def left(s, X, n):
        z = level(n); a = s.t0 + s.lean[0]*z; return *T(a - .04, (.8660254*a - (X - PROW[0])*PX)/.5), z
def rough(p, layers):
    """Rough rock against the left walls: layers of uneven depth, each from the one below it up to its height in px, with the material of its walls."""
    z = 0
    for h, m, pts in layers: p.extrude([T(*q) for q in [*pts[::-1], (1.6, pts[0][1]), (1.6, pts[-1][1])][::-1]][::-1], level(z), level(h), m); z = h
def build(t):
    turn(t, 0); base(t)                                                          # it always faces the viewer
    p = Part("Fortress")
    tower = Mass(p, .3, 6.2, 8.2, 11.9, 33, (.12, .05, .06, .02), (22,))
    lower = Mass(p, 8.9, 12.4, 8.4, 10.7, 26, (.02, .06, .1, .05), (21,), inner="fort_deep")
    west = Mass(p, 0, GA, 0, 8.6, 21, (.17, .17, .0, .1), (7,), well=(2.9, 4.8, 3.2, 5.8))
    east = Mass(p, GB, 13.4, -1.2, 8.4, 17, (.0, .17, .14, .1), (6, 11), well=(10.3, 11.7, 2.4, 4.8), inner="fort_deep")
    for u, h, t1 in ((1.1, 5, 7.78), (2.6, 14, GB + .3), (9.6, 23, GB)): Mass(p, GA - .5, t1, u, 11, h, (0, 0, 0, 0), m="fort_step", lip=False)     # the steps in the canyon
    rough(p, ((3, "fort_dark", ((-.9, 1.4), (-1.6, 3.0), (-1.9, 6.6), (-1.5, 9.5))),
              (6, "fort_red", ((-.3, 2.6), (-1.0, 4.0), (-1.3, 7.0), (-1.1, 9.4))),
              (10, "fort_dark", ((.1, 4.4), (-.4, 5.6), (-.6, 9.5))),
              (14, "fort_red", ((.6, 7.4), (.1, 8.4), (.0, 9.8)))))
    a, b, y, n = STAIR
    for k in range(n): p.extrude([plan(*q) for q in ((a, y - k), (b, y - k), (b, y - k - 1.02), (a, y - k - 1.02))], 0, (k + 1)*PZ, "fort_stair")     # one flight beside the falling light
    p.done()
    p = Part("Light")
    def fall(X, w, u, a, b):
        """A sheet of light w px wide at column X, in front of the step at depth u, from a down to b px."""
        s = lambda x: (x*PX - PROW[0]*PX + .5*u)/.8660254
        p.face([(*T(s(X), u - .05), level(b)), (*T(s(X + w), u - .05), level(b)), (*T(s(X + w), u - .05), level(a)), (*T(s(X), u - .05), level(a))], "fault")
    def flow(X, w, Y0, Y1, n): p.face([(*plan(x, y), level(n) + .05) for x, y in ((X, Y0), (X, Y1), (X + w, Y1), (X + w, Y0))], "fault")
    row = lambda X, u: PROW[1] - (.5*((X - PROW[0])*PX + .5*u)/.8660254 + .8660254*u)*.57735/PX                         # the row on the ground of depth u in column X
    fall(7, 2, 2.6, 14, 5); fall(7, 2, 1.1, 5, 0); flow(7, 2, row(8, 2.6), row(8, 1.1), 5); flow(7, 2, row(8, 1.1) - .3, 5.9, 0); fall(-2.3, 2, 9.6, 23, 14)
    s = lambda x: (x*PX - PROW[0]*PX + 1.3)/.8660254; p.face([(*T(q, u), level(14) + .05) for q, u in ((s(7), 2.55), (s(9), 2.55), (s(9), 9.6), (s(7), 9.6))], "fault")     # between the two falls it runs in the open bed
    p.done()
    def stroke(wall, X, lo, hi, tone, X1=None): line(t, [wall(X + .5, lo), wall((X if X1 is None else X1) + .5, hi)], tone)
    for X, lo, hi in ((-4, 11, 16), (-1, 12, 16), (2, 13, 16)): stroke(west.front, X, lo, hi, "night")                   # slits
    for X, n in ((-15, 15), (-13, 14), (-11, 13)): stroke(west.left, X, n - 3, n, "pale")
    for X in (18, 21): stroke(east.front, X, 8, 9, "night")
    for n in (27, 25): [stroke(tower.front, X, n, n, "night") for X in (-14, -11, -8)]
    for X in (3, 5): stroke(lower.front, X, 17, 19, "night")
    z = level(12); line(t, [(*T(GA - .3, .8), z), (*T(GB + .1, .8), z)], "snow", below="night")     # a thin bridge: the measure of all else
    for w0, w1, v0, v1, h in ((2.9, 4.8, 3.2, 5.8, 21), (10.3, 11.7, 2.4, 4.8, 17)):                 # the wells: a rim at the near edges, light down at the far wall
        z = level(h); line(t, [(*T(w0, v1), z), (*T(w0, v0), z), (*T(w1, v0), z)], "pale"); x, y = T((w0 + w1)/2 + .2, v1 - .05); line(t, [(x, y, z - 1.7), (x, y, z - .5)])
    for X0, X1, u, joints in ((-7, 5, 0, (-7, -3, 1, 5)), (16, 24, -1.2, (16, 20, 24))):                        # paving at the foot: slabs 3 px deep
        P = lambda X, down: (*plan(X + .5, row(X + .5, u) + down), .04)
        line(t, [P(X0, 3), P(X1, 3)], "glacier"); [line(t, [P(X, .2), P(X, 3)], "glacier") for X in joints]
    p = Part("Masts")
    for X, n in ((-15, 38), (-13, 37), (-11, 36), (-9, 35)):
        x, y = plan(X + .5, -9); p.prism(x, y, level(31), .13, level(n) - level(31), "fort_mast"); line(t, [(x, y, level(32)), (x, y, level(n) - .18)], "snow")
    p.done(); wires(t)
def paint(idx, G, t, m): masts(idx, G, t)
