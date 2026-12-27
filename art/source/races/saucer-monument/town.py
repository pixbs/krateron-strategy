# The town of the saucer race, in the look of the basalt set: a small round pavilion, a thin dish on a lit drum, in the middle of a round plaza with one ring
# of even joints. Behind it a terrace house curves round, from a slim tower at the left down in three steps to a low wall at the right. The owner's light falls
# down the slot of the tower into the snow and on into the wire; the lamps of the drum have the same colour. All measures are px of the picture; places on the
# plaza are a distance from its middle and an angle: 0 right, 90 in front, 180 left, 270 behind. Everything is a real shape or a line in space.
VARIANTS = 1
CX, CY = 4.5, -2.5                                      # the middle of the plaza and of the pavilion
PLAZA, RING, SPOKES = 12.4, 8.2, 12                    # radius of the plaza, of the shadow below the dish; so many joints part the ring of slabs between them
NR, DR, NECK, RIM, TOP = 5.6, 9.2, 9, 11, 12          # radius of the drum and of the dish; top of the drum, lower and upper edge of the rim
LAMPS = 16                                             # around the drum; the columns stand between them
R0, R1 = 13, 17                                        # inner and outer side of the terrace house
HOUSES = (200, 265, 13, (4, 8)), (265, 308, 9, (4,)), (308, 340, 5, ())            # from angle to angle, height, height of each band of windows
WALL = 340, 410                                        # the low wall that runs out into the snow
TX, TY, TA, TC, TB = -20, -1.6, 21, 18, 17              # the tower: its left corner, its place, heights of the slab, the core and the second slab
FOOT = (-15.5, 0)                                      # where the light of the town meets the snow, in front of it: px right and down from the middle of the tile
SIDES = (-15.5, 17)                                  # where a wire from the left and from the right meets the town, on the middle row
def own(n): return "saucer_town_" + n
def materials():
    for n, ramp in dict(slab="night frost snow snow", second="steel frost snow snow", core="steel steel snow snow", night="night night night night", snow="snow snow snow snow", inner="steel frost snow snow",
                        outer="steel pale snow snow", end="shade shade shade shade", roof="frost frost frost frost", dish="frost frost frost frost", plaza="pale pale pale pale", shadow="shade shade shade shade",
                        low="steel pale snow snow").items(): top(mat(own(n), ramp), loose=True)
def spot(r, a): return plan(CX + r*cos(radians(a)), CY + r*sin(radians(a))*.57735)
FACET = 11                                             # the house is built of straight pieces of so many degrees
def arc(r, a, b, step=5): n = max(1, round(abs(b - a)/step)); return [spot(r, a + (b - a)*k/n) for k in range(n + 1)]
def disc(r): return arc(r, 0, -360, 6)[:-1]
def at(outline, z): return [(x, y, z) for x, y in outline]
def wires(t):
    """The coloured wire to the neighbours. Drawn alone it leaves to the front right."""
    for k in gates(t) or [1]:
        U, V = gate(t, k); X, Y = FOOT; rows = [r for r in (2.5, 5.5, 8.5, 11.5) if r > Y]; way = [FOOT]
        if k in (2, 5): trail(t, [(U, 0), (SIDES[k == 2], 0)])
        if k not in (0, 1): continue                                             # what comes from behind goes in behind the houses
        for i, r in enumerate(rows): x = X + (U - X)*(i + 1)/len(rows); way += [(way[-1][0], r), (x, r)]
        trail(t, [*way, (U, V)])

def tower(t):
    """Two slabs and between them, set back, a core with the light on its front and on its back, as in the capital."""
    p = Part("Tower"); P = lambda *q: [plan(TX + X, TY + Y) for X, Y in q]
    def slab(m, h, *q): o = P(*q); p.extrude(o, 0, level(h - 1), own(m), top=False); p.extrude(o, level(h - 1), level(h), own("snow"))
    one = (0, -6.5), (2, -5.3), (4, -6.5), (2, -7.7); two = (6, -5), (7, -4.4), (10, -6.1), (9, -6.75); core = (3, -6.6), (6.5, -6.6), (6.5, -7.8), (3, -7.8)
    slab("slab", TA, *one); slab("core", TC, *core); slab("second", TB, *two)
    for a, b in (one[:2], one[2:]):
        for row in range(4, TA - 2, 4): slot(p, *P(a, b), level(row), .75)
    p.done()
    for y in (-6.55, -7.85):
        z = level(TB - 1); x = plan(TX + 5.5, TY + y); line(t, [(*x, 0), (*x, z)], "night"); x = plan(TX + 4.5, TY + y); line(t, [(*x, .05), (*x, z)])
    line(t, [(*plan(FOOT[0], y), .05) for y in (TY - 6.55, FOOT[1])])
    p = Part("Antenna"); mast(p, t, *plan(TX + 2.5, TY - 6.95), level(TA), level(TA + 4.5), tip=True); p.done()

def band(r, a, b, first):
    """A row of windows along one house, on the same straight pieces as its wall; it ends before the corner, on the right and, but for the first house, on the left."""
    q = arc(r, a, b, FACET); half = lambda u, v: ((u[0] + v[0])/2, (u[1] + v[1])/2); return [half(q[0], q[1]) if first else q[0], *q[1:-1], half(q[-2], q[-1])]
def terrace(t):
    """The curved house: each step is a ring between two angles, with a pale wall to the plaza, a dark one to the outside, and even bands of windows in both."""
    p = Part("Terrace")
    for i, (a, b, h, bands) in enumerate(HOUSES):
        q = arc(R0, a, b, FACET); n = len(q) - 1; o = q + arc(R1, b, a, FACET)
        p.loft([at(o, 0), at(o, level(h))], lambda k, j, n=n: own("inner" if j < n else "end" if j == n or j == 2*n + 1 else "outer"), top=own("roof" if i else "snow"))
    p.done()
    for i, (a, b, h, bands) in enumerate(HOUSES):
        for z in bands:
            for r in (R0 + .1, R1 - .15): line(t, at(band(r, a, b, i > 0), level(z + .3)), "dusk")
    a, b = WALL; p = Part("Low wall"); p.extrude(arc(R0, a, b) + arc(R0 + 1.6, b, a), 0, level(2), own("low")); p.done()

def plaza(t):
    p = Part("Plaza"); p.extrude(disc(PLAZA), 0, .06, own("plaza")); p.extrude(disc(RING), .06, .1, own("shadow")); p.done()
    for k in range(SPOKES): a = (k + .5)*360/SPOKES; line(t, at([spot(RING, a), spot(PLAZA, a)], .08), "shade")
    line(t, at(arc(PLAZA, 0, 360), .08), "steel")

def pavilion(t):
    p = Part("Drum"); p.extrude(disc(NR), 0, level(1), own("night")); p.extrude(disc(NR), level(1), level(NECK - 1), "glow" if t.owned else own("night"), top=False); p.extrude(disc(NR), level(NECK - 1), level(NECK), own("night")); p.done()
    for k in range(LAMPS): x = spot(NR + .1, 90 + (k + .5)*360/LAMPS); line(t, [(*x, 0), (*x, level(NECK - .5))], "night")
    p = Part("Dish"); z = level(TOP); p.loft([at(disc(NR + .8), level(NECK)), at(disc(DR - 1), level(RIM))], own("night"), top=False)
    p.loft([at(disc(DR), level(RIM)), at(disc(DR), z)], own("night"), top=own("dish"), bottom=own("night")); p.done()
    line(t, at(arc(DR - .8, 0, 360), z), "pale"); line(t, at(arc(5.2, 0, 360), z), "shade")

def build(t): turn(t, 0); base(t); plaza(t); terrace(t); pavilion(t); tower(t); wires(t)
def paint(idx, G, t, m): masts(idx, G, t)
