# The field of the race "Stealth keep": rows of low black fins like a cooler, all of one shape, each a wedge with a long slope to the right and as deep as it is wide, so that a row stands sharp from every side.
# One plan for the whole land, see joined.py. 0: a small faceted hut among the rows behind the light. 1: a flat hatch before the light.
VARIANTS = 2
exec(compile(open(S.dir + "../joined.py", encoding="utf-8").read(), "joined.py", "exec"))
END, STEP, MANY = 19, HALF/3, 4                                                  # half the light of a lone field; from fin to fin; so many rows from light to light, the first is the row of the light
DEEP, HIGH = 2.1, 5                                                              # half the depth of a fin on the ground in px, its height
def materials():
    for m, c in dict(hull="night", plate="dusk", pale="shade", cold="glacier", mist="frost").items(): mat(m, c)
def at(q): return (*plan(q[0], q[1]), q[2]*PZ)
def fin(t, p, x, y):
    """A wedge: a steep edge on the left, a long slope to the right, a ridge from the tip to its right foot. Front and back have a dark plane, the slope a lit one."""
    F = lambda m, *q: p.face([at(v) for v in q], m); a, b, c, d = (x + .6, y + DEEP, 0), (x + STEP - 1.9, y + DEEP, 0), (x + STEP - 1.9, y - DEEP, 0), (x + .6, y - DEEP, 0); u, v = (x + 1.1, y + .3, HIGH), (x + 1.1, y - .3, HIGH); w = (x + STEP - 2.3, y, .5)
    F("pale", a, b, w, u); F("pale", c, d, v, w); a1, a2 = lerp(u, w, .4), lerp(v, w, .4); F("hull", u, a1, a2, v); F("pale", a1, w, a2); F("hull", d, a, u, v); F("hull", b, c, w); line(t, [at(lerp(u, w, 0)), at(lerp(u, w, .4))], "glacier", hide=.5)
def hut(t, p, x, y):
    F = lambda m, *q: p.face([at((a + x, b + y, z)) for a, b, z in q], m); L = lambda c, *q: line(t, [at((a + x, b + y, z)) for a, b, z in q], c, hide=.7)
    foot = [(-5, 3.2), (6, 2.2), (6, -2.4), (-6, -3)]; eave = [(-4.6, 2.3, 3), (5.4, 1.6, 2.6), (5.4, -1.8, 2.6), (-5.4, -2.4, 3)]; peak, low = (-3, 0, 6), (3.4, -.2, 5)
    for i in range(4): j = (i + 1) % 4; F("hull", (*foot[i], 0), (*foot[j], 0), eave[j], eave[i])
    F("plate", eave[0], eave[1], low, peak); F("pale", eave[1], eave[2], low); F("plate", eave[2], eave[3], peak, low); F("hull", eave[3], eave[0], peak)
    L("glacier", eave[0], eave[1]); L("glacier", eave[2], eave[3]); L("glacier", peak, low)
def hatch(t, p, x, y):
    q = [(x + a, y + b) for a, b in ((-6, 2.4), (5, 2.4), (6.5, 0), (5, -2.4), (-6, -2.4), (-7.5, 0))]; r = [(x + (a - x)*.75, y + (b - y)*.6) for a, b in q]
    p.loft([[at((*v, 0)) for v in q], [at((*v, 1.6)) for v in r]], lambda j, i: ("hull", "hull", "hull", "plate", "plate", "hull")[i], "pale"); line(t, [at((x - 3.5, y, 1.7)), at((x + 3.5, y, 1.7))], "night", hide=.5)
THING = (hut, -8.7, -HALF/4, 9, 2.6), (hatch, 6.5, HALF/4, 8.5, 2.6)     # what it is, its middle, and how far around it no fin stands: right and down
def build(t):
    turn(t, 0); base(t); light(t, END); p = Part("Blades"); f, X, Y, R, D = THING[t.variant]
    for n, y in rows(t, HALF/MANY, skip=(0,)):
        for i in range(-5, 6):
            x = (i + .5*(n % 2))*STEP; o = [(x, y + DEEP), (x + STEP, y + DEEP), (x + STEP, y - DEEP), (x, y - DEEP)]
            if mine(t, x + STEP/2, y) and fits(t, o, .8) and clear(t, x + STEP/2, y, 3, 2) and not (abs(x + STEP/2 - X) < R + 1 and abs(y - Y) < D): fin(t, p, x, y)
    f(t, p, X, Y); p.done()
def paint(idx, G, t, m): masts(idx, G, t)
