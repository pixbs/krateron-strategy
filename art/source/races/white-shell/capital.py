# The capital "White shell": a slim pale blade with one slanted tip. In its lowest third the skin sweeps out into ribs that end in points on the snow, the longest far out to the right. The owner's light lies deep
# in the slits between the ribs and runs down the long right edge. Everything is part of the model: the slits are gaps with a dark ground, what is one pixel wide (light, windows, joints) is a line on the skin.
VARIANTS = 1
FOOT = (13, 6)                                                               # where the owner's light meets the snow, in front of the building: px right and down from the middle of the tile
SIDES = (-19, 24)                                                                # where a wire from the left and from the right meets the building, on the middle row
HIGH, CUT = 40.6, 9                                                                # height of the tip in px; how far the top edge falls to the left
# The ribs from the left to the right: left edge at the tip, foot on the ground, how high the slit on its left reaches, how much broader the rib is halfway down (right, down). In px
RIBS = [(-7.8, (-14.5, 6.6), 6, (2.4, -.6)), (-6.8, (-7.5, 9.4), 9, (2, -.6)), (-5.8, (.5, 11), 12, (1.1, -.8)), (-4.6, (9, 10.6), 14, (1.2, -1)), (-3.4, (17.5, 8), 15, (1.2, -1.2)), (-2.2, (25, 3), 16, (1.2, -2))]
LEFT, RIGHT, SHADY = -8.8, -1, 2                                                 # the blade at the tip; so many ribs lie on the side without sun
ROOT = (-5, -2)                                                                  # the ground of the slits draws back towards this point
WINDOWS = (-2.5, -4.5), range(27, 38, 2)                                         # their columns, and how high they lie in the main picture
POINT, SLANT = 7, 2.5                                                            # a slit draws together to a point over the last px of its height, and the point leans so far to the left
JOINTS = 27.4, 18.4                                                                 # the joints of the plates: how high they start on the left in the main picture
BEHIND = 9, (-2, range(23, 34, 2))                                               # on the far side one joint more at this height, and one column of windows
PLATES = (-23, 5.5), (-18, 9), (-11, 11.7), (-3, 12.9), (6, 12.9), (14, 11.7), (21, 8.6), (24.6, 6)              # the edge of the paving around the feet
MANY = len(RIBS)
TONES = dict(lit="frost", side="pale", left="steel", rim="snow", deep0="dusk", **{k + str(j): "shade" if j < SHADY else "night" for j in range(1, MANY) for k in ("deep", "dark")})
def skin():
    """The outline of the building from the left to the right: where each corner lies at the tip and on the ground, how far it swells between, what follows it below the top of its slit and above, and that top."""
    out = [((LEFT, -3.4), (-22.5, 2.5), (0, 0), "left", "left", 99), ((LEFT + .4, -3), (-16.5, 1), (0, 0), "deep0", "left", RIBS[0][2])]
    for j, (x, (u, v), high, (a, b)) in enumerate(RIBS):
        shady = j < SHADY; body = "left" if shady else "lit"; last = j + 1 == MANY; right, top = (RIGHT, 99) if last else (RIBS[j+1][0], RIBS[j+1][2])
        out += [((x, -2), (u - .2, v + .2), (0, .3), "side" if shady else "rim" if last else "lit", body, high), ((x + .3, -2), (u, v), (.4, 0), body, body, 99), ((right - (.05 if last else .8), -2.2), (u + .3, v - .4), (a, b), "side" if last else "deep%d" % (j + 1), body, top)]
        if not last: out += [((right - .7, -2.4), tuple(p + (q - p)*.6 for p, q in zip((u + 3, v - 1), ROOT)), (0, 0), "dark%d" % (j + 1), body, top)]
    return out + [((RIGHT + 1, -3), (25.4, 2.2), (2, -3.4), "side", "side", 99), ((-5, -4.6), (-4, -5), (0, 0), "side", "side", 99)]
SKIN = skin(); EDGE = len(SKIN) - 3
GAPS = [(1, 2)] + [(4*j, 4*j + 1, 4*j + 2) for j in range(1, MANY)]              # for each slit the corners of its left edge, of its ground and of the rib on its right
def tone(q, z):
    """The tone of the skin right of a corner at the height z. The snow edge is short, and at its very foot a slit has filled up."""
    a = q[3 if z < q[5] else 4]; return "lit" if a == "rim" and not 2.5 < z < q[5] - 5 or a[:4] == "deep" and int(a[4:]) >= SHADY and z < 1.4 else a
def materials():
    for k, c in TONES.items(): mat("shell_" + k, " ".join([c]*4), emit=c, power=0); top("shell_" + k, loose=True)               # one tone for each face, whatever way it looks, also where it hangs over
def natural(i, n):
    """Corner i of the outline at the height n: px right, px down, px up."""
    (x, y), (u, v), (a, b), *_ = SKIN[i]; r = .45*math.exp(-n/2.2) + .55*max(0, 1 - n/38)**2; w = 4*r*(1 - r); X = x + (u - x)*r + a*w
    fall = CUT*min(1, max(0, (RIGHT - X)/(RIGHT - LEFT))) if i <= EDGE else 3 if i == EDGE + 1 else 5       # the top is one slope from the tip down to the left
    return X, y + (v - y)*r + b*w, n - fall*max(0, (n - 20)/(HIGH - 20))
def corner(i, n):
    """The same with the slits closed: towards its top a slit draws together, until its edge and its ground lie on the next rib."""
    j = next((j for j, g in enumerate(GAPS) if i in g), None); p = natural(i, n)
    if j is None: return p
    high = RIBS[j][2]; X, Y, h = lerp(natural(GAPS[j][-1], n), p, min(1, max(0, (high - n)/(POINT if j else 3))))
    return X - (SLANT*max(0, 1 - abs(n - high)/POINT) if j >= SHADY else 0), Y, h
def at(i, n): X, Y, h = corner(i, n); return (*plan(X, Y), h*PZ)
def on(X, s, back=False):
    """The place on the skin that the main picture shows X px right of the middle and s px above it; back=True: the place behind it, on the far side."""
    def cut(n):
        q = [corner(i, n) for i in range(len(SKIN))]; hit = []
        for a, b in zip(q, q[1:] + q[:1]):
            if min(a[0], b[0]) <= X <= max(a[0], b[0]) and a[0] != b[0]: hit.append(lerp(a, b, (X - a[0])/(b[0] - a[0])))
        return (min if back else max)(hit, key=lambda p: p[1]) if hit else None
    low, high = 0, HIGH
    for _ in range(24):
        n = (low + high)/2; p = cut(n)
        if p is None or p[2] - (0 if back else p[1]) > s: high = n
        else: low = n
    p = cut(low); return p and (*plan(p[0], p[1] + (-.1 if back else .1)), p[2]*PZ)
def wires(t):
    """The coloured wire to the neighbours. Drawn alone it leaves to the front right."""
    for k in gates(t) or [1]:
        U, V = gate(t, k); X, Y = FOOT
        if k in (2, 5): trail(t, [(U, 0), (SIDES[k == 2], 0)])
        if k == 1: trail(t, [FOOT, (X, 10.5), (U, 10.5), (U, V)])                # what comes from behind goes in behind the building
        if k == 0: trail(t, [FOOT, (X, 12), (U, 12), (U, V)])
def build(t):
    turn(t, 0); base(t)                                                          # it always faces the viewer
    zs = [0, .2, .4, .7, 1, 1.4, 1.8, 2.3, 2.8, 3.4, 4, 4.7, 5.4, 6, *range(7, 33), 34, 36, 38, HIGH]; ground = lambda *q: [(*plan(X, Y), .03) for X, Y in q]
    line(t, ground(*PLATES), "glacier")
    p = Part("Shell"); p.loft([[at(i, z) for i in range(len(SKIN))] for z in zs], lambda k, i: "shell_" + tone(SKIN[i], zs[k]), "shell_rim")
    p.face(ground(*((u, v + 2*(v > 6)) for u, v in (SKIN[i][1] for i in (1, *(g[-1] for g in GAPS), EDGE + 1, EDGE + 2)))), "shell_rim"); p.done()                      # clean snow between the feet
    fine = lambda points, tone="faction", **k: line(t, points, tone, only="near", **k)          # from far away the faces are enough
    along = lambda i, low, high: [at(i, z) for z in (high, *[z for z in zs[::-1] if low < z < high], low)]
    fine(along(EDGE - 1, 1.5, 12), "snow", hide=.15)             # the thin edge of snow on the last rib
    for j, (edge, deep, rib) in enumerate(GAPS[1:], 1):
        high = RIBS[j][2]; fine(along(rib, high - POINT, high), "shade" if j < SHADY else "night", wall=(0, 1), hide=.15)                 # the point of a slit
        a, b = (at(q, .1) for q in (deep, rib)); inside = lambda z: lerp(at(edge, z), lerp(at(deep, z), at(rib, z), .7), .12*min(1, z/4)); X, Y = shown(*a[:2]); U, V = shown(*b[:2])
        above = lambda q: (lambda x, y: y - q[2]/PZ < Y + (j < MANY - 2) + (V - Y)*(x - X)/(U - X))(*shown(*q[:2])); way = [inside(z) for z in zs[::-1] if (1.8 if j < SHADY else .4) <= z <= (5 if j < SHADY else high - POINT/2)]
        way = [q for q in way if j < SHADY or above(q)]; f = (shown(*way[-1][:2])[0] - X)/(U - X)
        for w, hide in ((1, .3), (0, .5)):                                       # the owner's light on its lower left edge, and on along its foot to the point of the next rib
            fine(way, wall=w, hide=hide)
            if j >= SHADY: fine([lerp(a, b, f), lerp(a, b, .9)], wall=w, hide=.6)
    line(t, [at(EDGE, z) for z in zs], hide=.4)                                  # the light on the long edge
    for s in JOINTS:                                                             # joints of the plates, like the growth lines of a shell: they fall to the right on the front and run on behind
        n = next(z for z in zs if (lambda q: q[2] - q[1])(corner(0, z)) >= s); X = corner(0, n)[0] + .5
        fine([q for q in (on(X + i/2, s - i/6) for i in range(2*round(-5 - X) + 1)) if q], "frost", hide=.3); fine([at(i, n) for i in (0, -1, -2)], "frost", wall=(3, 4))
    fine([at(i, BEHIND[0]) for i in (0, -1, -2)], "frost", wall=(3, 4))
    for X, rows, back in (*((X, WINDOWS[1], False) for X in WINDOWS[0]), (*BEHIND[1], True)):                                     # each column stands upright, so that it is even from every side
        x, y, z = on(X, rows[len(rows)//2], back); up = 0 if back else shown(x, y)[1]
        for s in rows: q = (x, y, (s + up)*PZ); fine([q, q], "shade", wall=(3, 4) if back else (0, 1), hide=.6)
    p = Part("Mast"); x, y, z = at(EDGE, HIGH); mast(p, t, x, y, z - .3, z + 5*PZ, tip=True); p.done()
    wires(t)
def paint(idx, G, t, m): masts(idx, G, t)
