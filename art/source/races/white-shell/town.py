# The town "White shell": a small family of pointed shells that all lean the same way, like sails of bone in the snow. The great hall stands at the back left: a steep heel, a sharp peak, and a long hollow ridge that runs
# out in the snow to the right. Two small ones follow it, one before it on the left and one behind its foot on the right. In the front of each the skin opens in slits with the owner's light at their bottom.
# The light of the town runs down the ridge of the hall and on into the wire. Everything is part of the model, as on the capital.
VARIANTS = 1
FOOT = (11, 1.2)                                                                 # where the light of the town meets the snow, in front of it: px right and down from the middle of the tile
SIDES = (-19, 11)                                                                # where a wire from the left and from the right meets the town, on the middle row
TONES = dict(lit="frost", rib="pale", roof="frost", left="steel", back="pale", rim="snow", deep="night", far="shade")
# A shell, all in px. heel, peak, tail: places on the ground, the peak with its height. foot: where the front begins below the peak, and how far it swings out before the ridge. roof: how broad the skin lies behind the ridge at the peak
# and at its broadest. slits: begin and end along the foot (0 the heel side, 1 the tail) and where the slit ends below the ridge (0 at the ridge, 1 on the ground). behind: the same for the far side
HALL = dict(heel=(-22, -5), peak=(-15.4, -5.6, 20), tail=FOOT, foot=(-13.6, 5.4), roof=(2.6, 6.4), slits=((.14, .28, .16), (.34, .48, .2), (.54, .67, .26)), behind=((.2, .32, .3), (.42, .54, .36)), joints=(.2, .38, .56), hall=True)
def small(X, Y, k=1.0): return dict(heel=(X - 3.6*k, Y), peak=(X, Y - .4, 9*k), tail=(X + 10*k, Y + 2.6*k), foot=(X + .8*k, 2.6*k), roof=(1.6*k, 3.4*k), slits=((.26, .54, .14),), behind=((.3, .55, .35),), joints=(), hall=False)
TOWN = [HALL, small(9.2, -6, 1.15), small(-17.4, 5, 1.1)]
STEPS_, RINGS = 22, [0, .08, .16, .24, .32, .4, .5, .6, .7, .8, .88, .94, 1]           # how finely a skin is cut: along the ridge, and from the ridge to the ground
def materials():
    for k, c in TONES.items(): mat("hall_" + k, " ".join([c]*4), emit=c, power=0); top("hall_" + k, loose=True)                # one tone for each face, whatever way it looks
def put(X, Y, h): return (*plan(X, Y), h*PZ)
def shell(t, p, heel, peak, tail, foot, roof, slits, behind, joints, hall):
    (px, py, H), (tx, ty) = peak, tail; big = H/20
    def ridge(u): return px + (tx - px)*u, py + (ty - py)*u**1.3, H*(1 - u)**1.8
    def broad(u): return (roof[0] + (roof[1] - roof[0])*min(1, u/.35)**.7)*(1 - max(0, (u - .3)/.7)**1.6)
    def eave(u): X, Y, h = ridge(u); return X + .06*H*(1 - u), Y - broad(u), h*.8                                             # the far edge of the roof lies lower
    def wall(u, v, side):
        """The skin under the ridge (side 1) or under the far edge of the roof (-1): at v = 0 it hangs from there, at v = 1 it stands on the snow. It is hollow, and swings out to the right."""
        X, Y, h = (ridge if side > 0 else eave)(u); a = v**1.7; w = foot[1]*(1 if side > 0 else .55)*(1 - u)**.6
        return X + (foot[0] - px + .1*H)*(1 - u)*a*(1 if side > 0 else .6), Y + side*w*a, h*(1 - v)
    def face(side, cuts):
        """The columns of a skin from the heel to the tail: (place at v, tone to the next one)."""
        out = [(lambda v: wall(0, v, side), "lit" if side > 0 else "back")]
        for a, b, high in cuts:
            def edge_(v, a=a, b=b, high=high): return b - (b - a)*(1 - min(1, max(0, (v - high)/.4)))
            def left(v, a=a, b=b, e=edge_): X, Y, h = wall(b - (e(v) - a), v, side); k = max(0, v - .75)*4; return X + .7*k*big, Y + (.6 if side > 0 else -.3)*k*big, h      # the rib runs out in a point on the snow
            def deep(v, a=a, b=b, high=high): X, Y, h = wall(b - .15*(b - a), v, side); k = min(1, max(0, (v - high)/.4)); return X, Y - side*(1.5 if side > 0 else .9 if hall else .2)*big*k*(1 - .4*v)*min(1, 1.4*(1 - b)), h
            def right(v, b=b): return wall(b, v, side)
            dark = "deep" if side > 0 else "far"; out += [(left, dark), (deep, dark), (right, "rib" if side > 0 else "back")]
        n = max(2, round((1 - cuts[-1][1])*10))
        for i in range(1, n + 1): u = cuts[-1][1] + (1 - cuts[-1][1])*i/n; out.append((lambda v, u=u: wall(u, v, side), "rib" if side > 0 else "back"))
        return out
    for side, cuts in (1, slits), (-1, behind):
        cols = face(side, cuts)
        for (f, m), (g, _) in zip(cols, cols[1:]):
            for a, b in zip(RINGS, RINGS[1:]):
                q = [put(*f(b)), put(*g(b)), put(*g(a)), put(*f(a))]; p.face(q if side > 0 else q[::-1], "hall_" + m)
    us = [i/STEPS_ for i in range(STEPS_ + 1)]
    for a, b in zip(us, us[1:]): p.face([put(*ridge(a)), put(*ridge(b)), put(*eave(b)), put(*eave(a))], "hall_roof" if hall else "hall_back")
    def back(v): X, Y, h = lerp(ridge(0), eave(0), .5); a = v**1.5; return X + (heel[0] - X)*a, Y + (heel[1] - Y)*a, h*(1 - v)                  # the edge of the heel
    for a, b in zip(RINGS, RINGS[1:]):
        for m, f, g in ("left", back, lambda v: wall(0, v, 1)), ("left", lambda v: wall(0, v, -1), back): p.face([put(*f(b)), put(*g(b)), put(*g(a)), put(*f(a))], "hall_" + m)
    fine = lambda pts, tone="faction", **k: line(t, [put(*q) for q in pts], tone, only="near", **k)
    for u in joints: fine([lerp(ridge(u), eave(u + .05), s/6) for s in range(7)], "pale", hide=.3, wall=2)
    for side, cuts in (1, slits), (-1, behind):                                  # the owner's light at the bottom of the slits
        for a, b, high in cuts: fine([lerp(wall(a, v, side), wall(b, v, side), .95) for v in (high + .25, .7, .8, .9)], hide=1.5, wall=(0, 1) if side > 0 else (3, 4))
    if hall:
        for side in (1, -1):                                                     # one column of windows in the heel
            X, Y, h = lerp(back(.5), wall(0, .5, side), .5)
            for j in (-2, 0, 2): q = X, Y, h + j; fine([q, q], "night", hide=.6)
        line(t, [put(*ridge(u)) for u in us], hide=.5)
        for v in (.34, .62): fine([wall(0, v, -1), back(v), lerp(back(v), wall(0, v, 1), .5), wall(0, v, 1)], "frost", hide=.4)
    if hall: fine([eave(u) for u in us[1:-2]], "pale", hide=.3)                           # a darker edge: the white roof stands clear of the snow behind it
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
    p = Part("Shells")
    for s in TOWN: shell(t, p, **s)
    p.done(); wires(t)
def paint(idx, G, t, m): masts(idx, G, t)
