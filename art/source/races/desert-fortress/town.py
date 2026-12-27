# The town "Desert fortress": one mass of stone with sloping walls, stepped up from the front house to a tower with one mast at the back left; a second, lower tower at its right end.
# Between the two lies a cut, open at both ends. In it the owner's light falls down to the snow, in front and behind.
VARIANTS = 1
FOOT = (4, 6)                                                                    # where the light of the town meets the snow, in front of it: px right and down from the middle of the tile
SIDES = (-20, 20)                                                                # where a wire from the left and from the right meets the town, on the middle row
PROW = (-9, 11)                                                                  # the front corner of the front house, px
GA, GB = 5.6, 8.6                                                                # the cut lies between them, units along the front
STAIR = -5, -1, 13, 5                                                             # left, right, foot in px, number of steps: 1 px tread, 1 px riser
def T(t, u):
    """Units along the front (right and back) and into the depth (left and back), from the prow -> x, y."""
    return plan(PROW[0] + (.8660254*t - .5*u)/PX, PROW[1] - (.5*t + .8660254*u)*.57735/PX)
def materials():
    for name, tones in dict(
        fort_wall="dusk pale snow snow",                                         # stone: left wall, right wall, top in shadow, top in light
        fort_lip="steel pale snow snow",                                         # the edge of a roof ...
        fort_cornice="night dusk dusk dusk",                                     # ... and the dark row under it
        fort_band="steel steel steel steel",                                     # a layer of darker rock, 1 px
        fort_red="steel steel pale snow", fort_rock="dusk shade pale snow",    # rough rock at the foot, in turns, with snow on its ledges
        fort_deep="night shade night shade", fort_step="night shade steel steel",      # all that lies deep: the walls of the cut and its floor
        fort_stair="dusk dusk pale pale",                                        # riser and tread
        fort_mast="snow snow snow snow").items(): mat(name, tones); top(name, loose=True)
def wires(t):
    """The coloured wire to the neighbours. Drawn alone it leaves to the front right."""
    for k in gates(t) or [1]:
        U, V = gate(t, k); X, Y = FOOT; rows = [r for r in (2.5, 5.5, 8.5, 11.5) if r > Y]; way = [FOOT]
        if k in (2, 5): trail(t, [(U, 0), (SIDES[k == 2], 0)])
        if k not in (0, 1): continue                                             # what comes from behind goes in behind the houses
        for i, r in enumerate(rows): x = X + (U - X)*(i + 1)/len(rows); way += [(way[-1][0], r), (x, r)]
        trail(t, [*way, (U, V)])
class Mass:
    """A block h px high whose walls lean back. lean: left, front, right, rear, per unit of height. bands: heights of 1 px layers, courses: of dark ones. inner: {wall: material}, walls 0 front, 1 right, 2 rear, 3 left."""
    def __init__(s, p, t0, t1, u0, u1, h, lean, bands=(), courses=(), inner={}, m="fort_wall", lip=True):
        s.box, s.lean = (t0, t1, u0, u1), lean; a, b, c, d = lean; rows = [m]*h
        for n in bands: rows[n] = "fort_band"
        for n in courses: rows[n] = "fort_cornice"
        if lip: rows[h-1] = rows[h-2] = "fort_lip"; rows[h-3] = "fort_cornice"
        cuts = [0] + [n for n in range(1, h) if rows[n] != rows[n-1]] + [h]
        ring = lambda z: [(*T(t, u), z) for t, u in ((t0 + a*z, u0 + b*z), (t1 - c*z, u0 + b*z), (t1 - c*z, u1 - d*z), (t0 + a*z, u1 - d*z))]
        p.loft([ring(level(n)) for n in cuts], lambda k, i: inner.get(i, rows[cuts[k]]), m)
    def at(s, wall, q, n):
        """The point of a wall n px high; q: units along the front for walls 0 and 2, into the depth for 1 and 3."""
        z = level(n); t0, t1, u0, u1 = s.box; a, b, c, d = s.lean
        return *T(*((q, u0 + b*z - .04), (t1 - c*z + .04, q), (q, u1 - d*z + .04), (t0 + a*z - .04, q))[wall]), z
    def slits(s, t, wall, places, lo, hi, tone="night"):
        k = .57735*(level(hi) - level(lo))/2*(s.lean[1], 0, -s.lean[3], 0)[wall]     # upright in the picture although the wall leans
        for q in places: line(t, [s.at(wall, q - k, lo), s.at(wall, q + k, hi)], tone, wall=(1, 3, 4, 0)[wall])
def rough(p, layers):
    """Rough rock against the left walls: layers of uneven depth, each from the one below it up to its height in px, with the material of its walls."""
    z = 0
    for h, m, pts in layers: p.extrude([T(*q) for q in [*pts[::-1], (1.4, pts[0][1]), (1.4, pts[-1][1])]], level(z), level(h), m); z = h
def build(t):
    turn(t, 0); base(t)                                                          # it always faces the viewer
    p = Part("Town"); deep = "fort_deep"
    front = Mass(p, 0, 5.2, 0, 3.6, 5, (.14, .14, .02, 0))
    west = Mass(p, 0, GA, 3.0, 9.0, 12, (.14, .14, .0, .12), (6,), inner={1: deep})
    tower = Mass(p, .4, 3.7, 5.6, 9.03, 20, (.07, .04, .05, .115), (6,), (9,))
    east = Mass(p, GB, 13.0, 0, 5.6, 10, (.0, .14, .14, .12), (4,), inner={3: deep})
    second = Mass(p, 10.0, 13.05, -.05, 4.6, 16, (.03, .14, .14, .06), (4,), (7,))
    Mass(p, GA - .3, GB + .3, 4, 6.6, 8, (0, 0, 0, 0), m="fort_step", lip=False)       # the step in the cut
    rough(p, ((2, "fort_rock", ((-.9, 3.8), (-1.6, 5.2), (-1.8, 7.4), (-1.3, 8.8))),
              (5, "fort_red", ((-.3, 4.8), (-.9, 6.0), (-1.0, 8.6))),
              (8, "fort_rock", ((.2, 6.4), (-.2, 7.2), (-.2, 8.4)))))
    a, b, y, n = STAIR
    for k in range(n): p.extrude([plan(*q) for q in ((a, y - k), (b, y - k), (b, y - k - 1.02), (a, y - k - 1.02))], 0, (k + 1)*PZ, "fort_stair")
    p.done()
    p = Part("Light"); X, w, h, u0, u1 = 4, 2, 8, 4, 6.6
    s = lambda x, u: ((x - PROW[0])*PX + .5*u)/.8660254; a, b = s(X, u0), s(X + w, u0)
    for u in (u0 - .05, u1 + .05): p.face([(*T(a, u), 0), (*T(b, u), 0), (*T(b, u), level(h) + .05), (*T(a, u), level(h) + .05)][::1 if u < 5 else -1], "fault")
    p.face([(*T(q, u), level(h) + .05) for q, u in ((a, u0 - .05), (b, u0 - .05), (b, u1 + .05), (a, u1 + .05))], "fault")
    y0 = PROW[1] - (.5*a + .8660254*u0)*.57735/PX; p.face([(*plan(x, y), .05) for x, y in ((X, y0), (X, FOOT[1]), (X + w, FOOT[1]), (X + w, y0))], "fault"); p.done()
    for wall, q in ((0, (1.9, 2.77)), (2, (1.5, 2.37)), (1, (6.6, 8.0))): tower.slits(t, wall, q, 13, 15.6)          # one group in each tower
    tower.slits(t, 3, (6.7, 7.9), 13, 15.6)
    for wall, q in ((0, (10.75, 11.62)), (2, (11.1, 11.97)), (1, (1.6, 3.0))): second.slits(t, wall, q, 9, 11.6)
    west.slits(t, 2, (3.0, 3.87, 4.74), 2, 4)
    x, y = T(1.2, 7.4); p = Part("Mast"); p.prism(x, y, level(19), .13, level(25) - level(19), "fort_mast"); p.done(); line(t, [(x, y, level(20)), (x, y, level(25) - .18)], "snow")
    wires(t)
def paint(idx, G, t, m): masts(idx, G, t)
