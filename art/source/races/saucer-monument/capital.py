# The capital of the saucer race, in the look of the basalt set: a wide dish with two rings of joints on a narrow lit drum, a thin double tower behind it on
# the left, a stair with pale cheeks and a low curved wall in front, three wedges of rock on the right. The owner's light climbs in the slot of the tower and
# glows between the columns of the drum. All measures are px of the picture; places on the dish and around it are a distance from its middle and an angle:
# 0 right, 90 in front, 180 left, 270 behind. Everything is a real shape or a line in space, so that it holds from every side.
VARIANTS = 1
TONES = (dict(face="frost", dark="steel", deep="shade", lip="snow", cheek="frost", tread="pale", riser="shade"),)      # one family with the basalt
DX, DY, DR = 5, 1, 19.9                                # the dish: middle and radius
BASE, NECK, RIM, TOP = 5, 13, 19, 20                   # heights: crown of the mound, top of the drum, lower and upper edge of the rim
CROWN, WALL, FALL, NR = 12, 17, 21, 8.4                # radius of the crown, of the low wall, of the foot of the mound, of the drum
RINGS, SPOKES = (10.2, 15.4), ((20.2, 15), (45, 45), (69.8, 75))      # the two joints around the dish; the joints between them in one quarter, angles at the inner and at the outer ring
DRIFT = 242, 21, 36.7, 16.2                            # the snow on the dish lies outside a circle that is moved away from this angle by so much, and its radius; and outside the outer joint
VENTS, HATCH, PLANT = ((-7.5, -3.5, .5), -1.8, .8), (3.4, 6.6, -1.6, .6), (3, 9, -8.4, -6.4)       # from the middle of the dish: columns, back, front; left, right, back, front; the same
LAMPS = 16                                             # around the drum, one in front; the columns stand between them
TX, TA, TC, TB = -22, 34, 33, 26                       # the tower: its left corner, heights of the slab, the core and the second slab
WEDGES = (4, 1), (11, -2), (18, -5)                    # the tips of the rocks in the picture
STEPS, STAIR = 5, (-3, 6)                              # steps of the stair; left end and back of the uppermost one. Each lies one px lower, more to the left and to the front
FOOT = (-17.5, -5)                                     # where the wire begins in the snow before the tower
SIDES = (-22, 24)

def tone(t, n): return TONES[t.variant][n]
def own(t, n): return "saucer%d_%s" % (t.variant, n)   # a material of this variant
def materials():
    for k, c in enumerate(TONES):
        for n, ramp in dict(slab="night {face} snow snow", second="{dark} {face} snow snow", core="{dark} {dark} snow snow", spread="night night night night", snow="snow snow snow snow", dish="{face} {face} {face} {face}",
                            night="night night night night", ledge="{face} {face} {face} {face}", floor="shade shade shade shade", mound="snow snow snow snow", low="shade shade shade shade",
                            plant="{deep} {deep} {cheek} {cheek}", rock="{dark} {face} {dark} {face}", rock_dim="{dark} {dark} {dark} {dark}", rock_lit="{face} {face} {face} {face}").items(): top(mat("saucer%d_%s" % (k, n), ramp.format(**c)), loose=True)
def spot(r, a): return plan(DX + r*cos(radians(a)), DY + r*sin(radians(a))*.57735)
def arc(r, a, b, step=6): n = max(1, round(abs(b - a)/step)); return [spot(r, a + (b - a)*k/n) for k in range(n + 1)]
def disc(r): return arc(r, 0, -360, 5)[:-1]
def at(outline, z): return [(x, y, z) for x, y in outline]
def on_dish(*q): return [(*plan(DX + x, DY + y), level(TOP)) for x, y in q]
def foot(a): return (WALL - .5, 1.6 + .58) if 118 < a % 360 < 205 else (FALL, 0)                                     # radius and height of the lower edge of the mound
def ground_at(X, Y):
    """The place on the mound or the snow that the main picture shows at X, Y -> x, y, z in units."""
    for k in range(120, -1, -1):
        z = k*.05; a, b = X - DX, (Y + z - DY)/.57735; r, (f, low) = hypot(a, b), foot(atan2(b, a)*180/pi)
        if z <= (BASE + .58 if r < CROWN else BASE + .58 - (BASE + .58 - low)*(r - CROWN)/(f - CROWN) if r < f else 0) + .001: return (*plan(X, Y + z), z*PZ)
    return (*plan(X, Y), 0)

def wires(t):
    """The coloured wire to the neighbours. Drawn alone it leaves to the front right, past the low wall and the foot of the stair."""
    X, Y = FOOT
    for k in gates(t) or [1]:
        U, V = gate(t, k)
        if k in (2, 5): trail(t, [(U, 0), (SIDES[k == 2], 0)])
        if k == 0: trail(t, [FOOT, (X, 2.5), (X + 2, 2.5), (X + 2, 5.5), (X + 4, 5.5), (X + 4, 8.5), (U, 8.5), (U, V)])
        if k == 1: trail(t, [FOOT, (X, 2.5), (X + 2, 2.5), (X + 2, 5.5), (X + 4, 5.5), (X + 4, 8.5), (X + 7, 8.5), (X + 7, V), (U, V)])

def tower(t):
    """Two slabs with a wall to the left and one to the right, and between them, set back, a core with the light on its front and on its back."""
    p = Part("Tower"); P = lambda *q: [plan(TX + X, Y) for X, Y in q]
    def slab(m, h, *q): o = P(*q); p.extrude(o, 0, level(h - 1), own(t, m), top=False); p.extrude(o, level(h - 1), level(h), own(t, "snow"))
    one = (0, -6.5), (2, -5.3), (4, -6.5), (2, -7.7); two = (6, -5), (8, -3.85), (11, -5.6), (9, -6.75); core = (3, -6.6), (6.5, -6.6), (6.5, -7.8), (3, -7.8)
    slab("slab", TA, *one); slab("core", TC, *core); slab("second", TB, *two)
    for x, h in (-1, 12), (-2, 5): p.extrude(P((x, -6.5), (x + 2, -5.3), (x + 3, -5.9), (x + 1, -7.1)), 0, level(h), own(t, "spread"))      # the foot spreads
    for a, b in (one[:2], one[2:]):
        for row in range(7, TA - 2, 5): slot(p, *P(a, b), level(row), .75)
    p.done()
    for y in (-6.55, -7.85):
        z = level(TB - 2); x = plan(TX + 5.5, y); line(t, [(*x, 0), (*x, z + PZ*.4)], "night"); x = plan(TX + 4.5, y); line(t, [(*x, .05), (*x, z)])
    line(t, [(*plan(FOOT[0], y), .05) for y in (-6.55, FOOT[1])]); x = plan(TX + 11.2, -5.6); line(t, [(*x, 0), (*x, level(TB - 1))], "night", wall=(0, 1))
    p = Part("Antennas"); mast(p, t, *plan(TX + 2.5, -6.95), level(TA), level(TA + 6.5), tip=True); mast(p, t, *plan(TX + 4.5, -6.75), level(TC), level(TC + 5)); p.done()

def ground(t):
    turn_ = [-5*k for k in range(72)]; rim = [(*spot(foot(a)[0], a), foot(a)[1]*PZ) for a in turn_]
    p = Part("Mound"); p.loft([rim, at(disc(CROWN), level(BASE))], lambda k, i: own(t, "floor" if 125 < (turn_[i] - 2.5) % 360 < 228 else "mound"), top=own(t, "floor")); p.done()      # the hollow between the low wall and the drum
    p = Part("Low wall"); p.extrude(arc(WALL + .6, 132, 200) + arc(WALL - 1, 200, 132), 0, level(2), own(t, "low")); p.done(); line(t, at(arc(WALL + .5, 138, 194), level(2)), tone(t, "face"), hide=1)
    p = Part("Stair"); X, Y = STAIR; n = STEPS
    for i in range(n):
        z = level(n + 1 - i) + .03; p.extrude([plan(X - i + a, b) for a, b in ((0, Y + 1 + i), (4.6, Y + 1 + i), (4.6, Y), (0, Y))], 0, z, own(t, "low"))
        line(t, [(*plan(X - i + a, Y + .55 + i), z) for a in (.5, 4.2)], tone(t, "tread"))
    p.extrude([plan(X - n + a, b) for a, b in ((.9, Y + n + .15), (5.7, Y + n + .15), (5.7, Y + n - .1), (.9, Y + n - .1))], 0, level(1), own(t, "snow"))            # a landing in the snow
    p.face([(*plan(X - n + a, b), .02) for a, b in ((-2, Y + n + 2), (5.7, Y + n + 2), (5.7, Y + n - 2), (-2, Y + n - 2))], own(t, "snow")); p.done()
    X, Y, q = -4, 5.4, 3.6
    for u, c, n in ((0, tone(t, "cheek"), 1), (5, tone(t, "cheek"), 1), (6, "shade", .8)): line(t, [(*plan(X + u, Y + min(u, 5)/3), level(BASE + 1)), (*plan(X + u - q*n, Y + min(u, 5)/3 + q*n), level(BASE + 1 - (BASE + .4)*n))], c, hide=.8)

def dish(t):
    # the drum: the owner's light between dark columns, above it a row of brackets between the same columns
    p = Part("Drum"); p.extrude(disc(NR + .8), level(BASE), level(BASE + 1), own(t, "ledge")); p.extrude(disc(NR), level(BASE), level(BASE + 1), own(t, "night"))
    p.extrude(disc(NR), level(BASE + 1), level(NECK - 3.5), "glow" if t.owned else own(t, "night"), top=False); p.extrude(disc(NR), level(NECK - 3.5), level(NECK), own(t, "night")); p.done()
    for k in range(LAMPS): a = 90 + k*360/LAMPS; line(t, at([spot(NR + .1, a - 4), spot(NR + .1, a + 4)], level(NECK - 2)), tone(t, "face"))
    for k in range(LAMPS): x = spot(NR + .1, 90 + (k + .5)*360/LAMPS); line(t, [(*x, level(BASE + 1.3)), (*x, level(NECK - .5))], "night")
    # the dish itself
    p = Part("Dish"); z = level(TOP); p.loft([at(disc(NR + 1), level(NECK)), at(disc(DR - 1), level(RIM))], own(t, "night"), top=False)
    p.loft([at(disc(DR), level(RIM)), at(disc(DR), z)], own(t, "night"), top=own(t, "dish"), bottom=own(t, "night"))
    k, s, R, r = DRIFT; edge = [(a, max(r, sqrt(R*R - (s*sin(radians(a)))**2) - s*cos(radians(a)))) for a in range(-50, 51, 5)]
    for (a, u), (b, v) in zip(edge, edge[1:]): p.face([(*spot(q, k + w), z + .02) for q, w in ((DR - .3, b), (DR - .3, a), (u, a), (v, b))][::-1], own(t, "snow"))
    p.done()
    for r in RINGS: line(t, at(arc(r, 0, 360, 5), z), tone(t, "deep"))
    for q in range(0, 360, 90):
        for k in SPOKES: line(t, [(*spot(r, a + q), z) for r, a in zip(RINGS, k)], tone(t, "deep"))
    for x in VENTS[0]: line(t, on_dish((x, VENTS[1]), (x, VENTS[2])), tone(t, "deep"))
    a, b, c, d = HATCH; line(t, on_dish((a, c), (b, c), (b, d), (a, d), (a, c)), tone(t, "deep")); line(t, at(arc(DR - 1, 0, 360, 5), z), tone(t, "lip"))
    a, b, c, d = PLANT; p = Part("Plant"); p.extrude([plan(DX + x, DY + y) for x, y in ((a, d), (b, d), (b, c), (a, c))], z, level(TOP + 2), own(t, "plant")); p.done()
    p = Part("Aerials"); mast(p, t, *plan(DX + a + 1.5, DY + c + 1), level(TOP + 2), level(TOP + 11), tip=True); mast(p, t, *plan(DX + b - 1.5, DY + c + 1), level(TOP + 2), level(TOP + 7)); p.done()

def rocks(t):
    """Wedges of rock with a steep tip on their left: a dim wall, a lit one, a back. Their front lies on the mound where the main picture shows it."""
    p = Part("Rocks")
    for k, l in WEDGES:
        mid, low = ground_at(k + 4.7, l + 8.2), ground_at(k + 4.7, l + 8.2)[2] + 1.2*PZ
        left, right, back, top = ((x, y, min(z, low)) for x, y, z in (ground_at(k + x, l + y) for x, y in ((0, 7), (7.1, 8), (7.1, 5), (.5, 6)))); top = (*top[:2], ground_at(k + .5, l + 6)[2] + 6*PZ)
        for f, m in ((left, mid, top), "rock_dim"), ((mid, right, top), "rock_lit"), ((right, back, top), "rock"), ((back, left, top), "rock"): p.face(list(f), own(t, m))
    p.done()

def build(t): turn(t, 0); base(t); ground(t); rocks(t); dish(t); tower(t); wires(t)
def paint(idx, G, t, m): masts(idx, G, t)
