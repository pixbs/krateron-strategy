# The field of the saucer race: long low planting beds in even rows with a path between them. On every tile one flat thing of concrete stands among them, and the beds leave it room.
# One plan for the whole land, see joined.py: beds run on over every border and end in whole pieces. 0: a flat roof on columns behind the light, with an arm on a post. 1: a round basin like the saucer of the capital, before the light.
VARIANTS = 2
exec(compile(open(S.dir + "../joined.py", encoding="utf-8").read(), "joined.py", "exec"))
END, STEP, LONG, DEEP = 20, HALF/5, HALF/8, 1.5                                  # half the light of a lone field; from bed to bed; a piece of a bed; half the width of a bed
ROOF = (-15, 5, -8, -2.8, 4)                                                     # left, right, back, front, height
ARM, POST = ((9, -4.6), (17, -9.6)), (11, -5.8)                                  # the arm: its two ends; where its post stands
BASIN = (8, 7.8, 7.2)                                                            # its middle; its half width
def own(n): return "saucer_field_" + n
def materials():
    for n, ramp in dict(bed="shade steel pale pale", roof="steel frost frost frost", under="night night night night", rim="shade steel frost frost", water="steel steel steel steel").items(): top(mat(own(n), ramp), loose=True)
def box(a, b, c, d): return [plan(X, Y) for X, Y in ((a, d), (b, d), (b, c), (a, c))]
def taken(t, X, Y):
    if t.variant: x, y, r = BASIN; return math.hypot(X - x, (Y - y)/UP) < r + 2.6
    a, b, c, d, _ = ROOF; return a - 1.6 < X < b + 1.6 and c - 1.8 < Y < d + 1.8
def beds(t):
    p = Part("Beds")
    for n, Y in rows(t, STEP, skip=(0,)):
        def need(X, Y=Y): return all(room(t, X, Y + d) > .9 for d in (-DEEP, DEEP))
        def there(i): x = (i + .5)*LONG; return need(i*LONG) and need((i + 1)*LONG) and not (mine(t, x, Y) and taken(t, x, Y))
        for i in range(-9, 9):
            if not there(i) or not mine(t, (i + .5)*LONG, Y): continue
            path = lambda i: (i + 4*(n % 2)) % 8 == 0                            # where a bed ends for the path across
            a, b = i*LONG + (.9 if path(i) else 0), (i + 1)*LONG - (.9 if path(i + 1) else 0); q = box(a, b, Y - DEEP, Y + DEEP); z = 1.3*PZ; A, B = [(*v, 0) for v in q], [(*v, z) for v in q]
            p.face(B, own("bed")); p.face([A[0], A[1], B[1], B[0]], own("bed")); p.face([A[2], A[3], B[3], B[2]], own("bed"))
            if path(i) or not there(i - 1): p.face([A[3], A[0], B[0], B[3]], own("bed"))
            if path(i + 1) or not there(i + 1): p.face([A[1], A[2], B[2], B[1]], own("bed"))
    p.done()
def roof(t):
    """A thin slab on a dark hall that stands back below it, with even columns along both sides. The arm on its post reaches over the beds beside it."""
    a, b, c, d, h = ROOF; at = lambda q, z: [(x, y, level(z)) for x, y in q]; q = box(a, b, c, d)
    p = Part("Roof"); p.extrude(box(a + 1, b - 1, c + .8, d - .8), 0, level(h - 1), own("under"), top=False); p.loft([at(q, h - 1), at(q, h)], own("roof"), bottom=own("under")); p.done()
    for X in range(a + 1, b, 3):
        for y in (c + .5, d - .5): line(t, [(*plan(X + .3, y), z) for z in (PZ*.7, level(h - 2))], "frost")
    line(t, [(*plan(X, (c + d)/2), level(h) + .02) for X in (a + 3, b - 3)], "shade"); z = level(4); x = plan(*POST); line(t, [(*x, 0), (*x, z)], "night"); line(t, [(*plan(*q), z) for q in ARM], "dusk")
def basin(t):
    """A low round bowl: a sloping wall, a broad rim and still water inside."""
    x, y = plan(*BASIN[:2]); r = BASIN[2]*PX; c = lambda q, z: [(x + q*r*cos(k*pi/8), y + q*r*sin(k*pi/8), z*PZ) for k in range(16)]
    p = Part("Basin"); p.loft([c(.72, 0), c(1, 2.4)], own("rim"), top=False)
    R, Q = c(1, 2.4), c(.62, 2.4)
    for k in range(16): p.face([R[k], R[k-15], Q[k-15], Q[k]], own("rim"))
    p.face(c(.62, 1.9), own("water")); p.loft([c(.62, 2.4), c(.62, 1.9)], own("water"), top=False); p.done()
def build(t):
    turn(t, 0); base(t); light(t, END); beds(t); (basin if t.variant else roof)(t)
def paint(idx, G, t, m): masts(idx, G, t)
