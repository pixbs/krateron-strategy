# The capital: a city grown as hexagonal columns. One line of light climbs from the bedrock at the front corner of the tile through
# the ice, up a sheer cliff of pipes and over the summit. Approved by the owner: `run.sh 13 compare` must stay at 0. Among other tiles
# the light does not go to the corner: from the foot of the great fault the wires of the realm start. He approved one view of the city,
# so it faces the viewer on every turn of its tile, as the cities of the planet do.
VARIANTS = 1
def across(p): return (p[0]*C30 + p[1]*S30)/PX                                  # x, y -> picture pixels to the right ...
def down(p): return (p[0]*.5 - p[1]*C30)*.57735/PX                              # ... and down

# Heights in picture pixels, back row first; the number in front is the row's distance down the picture, the keys go from left
# to right. 0 is flush with the ice: the ground is made of the same columns.
CITY = {
    -12: {-10: 13, -5: 22, 0: 20, 5: 9, 10: 3},
     -9: {-17.5: 3, -12.5: 27, -7.5: 30, -2.5: 30, 2.5: 20, 7.5: 20, 12.5: 0, 17.5: 0},
     -6: {-20: 0, -15: 30, -10: 36, -5: 36, 0: 36, 5: 20, 10: 20, 15: 0, 20: 0},
     -3: {-22.5: 0, -17.5: 30, -12.5: 35, -7.5: 35, -2.5: 36, 2.5: 20, 7.5: 20, 12.5: 0, 17.5: 0, 22.5: 0},
      0: {-20: 0, -15: 32, -10: 33, -5: 33, 0: 30, 5: 20, 10: 20, 15: 0, 20: 17},
      3: {-22.5: 0, -17.5: 24, -12.5: 30, -7.5: 27, -2.5: 21, 2.5: 15, 7.5: 15, 12.5: 9, 17.5: 0, 22.5: 0},
      6: {-20: 0, -15: 0, -10: 0, -5: 0, 0: 5, 5: 9, 10: 9, 15: 4, 20: 0},
      9: {-17.5: 0, -12.5: 0, -7.5: 0, -2.5: 0, 2.5: 0, 7.5: 0, 12.5: 0, 17.5: 0},
     12: {-10: 0, -5: 0, 0: 0, 5: 0, 10: 0},
     15: {-2.5: 0, 2.5: 0},
}
OWNER = [cell(0, 0), cell(20, 0), cell(12.5, 3)]
LEFT, RIGHT = cell(-12.5, 3), cell(-7.5, 3)                    # the two columns beside the great fault
# The two wires to the front, as corners in pixels, by border. Both start where the right bank of the great fault meets the snow, as the
# approved light does: to the left it comes down in narrow steps, to the right it follows two joints of the paving and then runs clear of it,
# at the height where the light of the next tile begins: if it ran lower, a pixel of that light would stick up.
# A wire from the left or right ends at the wall of the city, and one from behind is hidden by it: around its foot light would be a red hem.
WAYS = {0: ((-8.5, 4), (-8.5, 8.5), (-10.5, 8.5), (-10.5, 11.5)),
        1: ((-8.5, 4), (-8.5, 7.5), (-4.5, 7.5), (-4.5, 10.5), (-1.5, 10.5), (-1.5, 12.72))}
BANKS = ((0, 9, -12, -8), (9, 17, -11, -8), (17, 99, -11, -9)) # from, to (height), left and right bank: it opens towards the ground

def build(t):
    turn(t, 0)
    P = lambda *q: [plan(*x) for x in q]
    # Every column breathes in or out a little. A shared wall moves with both of its columns, so there are no holes, all walls keep
    # the tile's own directions, and widths run from 1.5 to 2.6 units. The paving in front of the city stays regular.
    rnd = random.Random(11); breath = {(i, j): rnd.choice((-.5, 0, 0, .5))*PX*(j > -2) for i in range(-11, 12) for j in range(-10, 11)}
    for c in OWNER:
        for k in range(6): breath[nb(c, k)] = min(breath[nb(c, k)], 0)
    for c in OWNER: breath[c] = .5*PX
    s = Stand(t, city(CITY), COMB, {c: "cap" for c in OWNER}, breath=breath, ring=False, heart=(0, 0))
    s.light(P((-10, 2), (-10, -8)), gap=.42)                   # the great fault where it crosses the summit
    s.light(P((-15, 4), (-15, 2)), level(13))
    s.light(P((0, 4), (0, 2)))
    s.light(P((5, 4), (5, 2)), level(10))
    s.light(P((-2.5, -13.5), (-2.5, -11)))                     # at the back, for the view from behind
    if alone(t): s.vein(P((-10, 4), (-7.5, 7), (-5, 10), (-2.5, 13), (0, 17)))                  # the great fault where it runs through the ice
    base(t); s.build(skip=(LEFT, RIGHT))
    p, e = Part("Banks"), Part("Fault")
    for c in (LEFT, RIGHT):
        for a, b, xl, xr in BANKS:
            bank = clip(s.outline(c), C30, S30, xl*PX) if c == LEFT else clip(s.outline(c), -C30, -S30, -xr*PX)
            p.extrude(bank, level(a) or -.5, min(s.h[c], level(b)), "rock")
    top = min(s.h[LEFT], s.h[RIGHT]) + .03
    for a, b, xl, xr in BANKS:
        z0, z1 = level(a) or -.5, min(top, level(b)); e.extrude([plan(xl, 4.1), plan(xr, 4.1), plan(xr, 1.6), plan(xl, 1.6)], z0, z1, "fault")
        if xr - xl > 2: l, r = plan(xl + 1, 4.15), plan(xr - 1, 4.15); e.face([(*l, z0), (*r, z0), (*r, z1), (*l, z1)], "core")
    p.done(); e.done()
    # the pillar that fell against the cliff, the bridge, the needles
    f = Part("Fallen pillar"); leaner(f, (*plan(-22.3, 5.5), -.2), (*plan(-16.1, 5.5), level(12.4))); f.done()
    f = Part("Bridge"); bridge(f, t, (*plan(12, 0), level(14)), (*plan(18.5, 0), level(14))); f.done()
    f = Part("Needles")
    for X, Y, n0, n1 in ((-7.5, -3, 35, 45), (-10.5, -6, 36, 40), (1.5, -6, 36, 41)): mast(f, t, *plan(math.floor(X) + .5, Y), level(n0), level(n1) - .2, tip=n1 == 45)
    f.done()
    # windows that fill exact pixels of the main picture
    f = Part("Windows")
    def pane(X, Y, wall, col, n, m, w=1):
        """On the front left (0) or front right (1) wall of the column at X, Y; col counts pixels from the wall's left edge, n from the ground."""
        o = s.outline(cell(X, Y)); a, b = across(o[wall]) + 40, across(o[wall+1]) + 40; x0 = math.ceil(min(a, b) - .5) + col
        x1 = min(x0 + w, math.floor(max(a, b) + .5)); y1 = round(49.58 + down(o[wall]) - n); nx, ny = DIRS[wall]; D = o[wall][0]*nx + o[wall][1]*ny + .03
        def at(px, py):
            k = ((px - 40)*PX - D*(nx*C30 + ny*S30))/(nx*S30 - ny*C30); Q = (nx*D - ny*k, ny*D + nx*k); return *Q, (49.58 + down(Q) - py)*PZ
        f.face([at(x0, y1), at(x1, y1), at(x1, y1 - 1), at(x0, y1 - 1)], m)
    for X, Y, wall, ns in ((0, -6, 1, range(24, 34, 2)), (-2.5, -3, 1, range(31, 36, 2)), (0, 0, 1, range(22, 29, 2)),
                           (10, 0, 1, range(8, 18, 2)), (10, 6, 1, (3, 5, 7)), (20, 0, 0, (6, 11, 13)), (-2.5, 3, 0, (8, 12, 14, 16))):
        for n in ns: pane(X, Y, wall, 1, n, "slot")
    for wall in (0, 1): pane(-17.5, 3, wall, 0, 17, "crack", 9)                                 # one cracked pipe
    f.done()
    if not alone(t):                                           # among other tiles the light goes out to them
        for k in gates(t):
            (U, V), way = gate(t, k), WAYS.get(k)
            if way: trail(t, [*way, (U, way[-1][1]), (U, V)])
            elif k in (2, 5): trail(t, [(U, 0), (20 if k == 2 else -19.5, 0)])
            elif k == 3:                                       # snow covers what one would see of a wire from behind in the gap under the bridge
                for X in (13.5, 14.5, 15.5, 16.5): line(t, [(*plan(X, -21), .03), (*plan(X, -8), .03)], "snow", only="near")
        return
    # drawn alone the fault leaves the ice at the front corner and runs down into the bedrock
    f = Part("Ground"); [f.extrude(s.outline(c), -.5, .01, "ice") for c, h in s.h.items() if t.single and not h and c in s.inside]
    f.face([(*plan(x, y), .04) for x, y in ((.02, 17.36), (.98, 17.05), (.98, 15.6), (.02, 15.6))], "glow")
    hx = ngon(6, TILE_R); a = Vector(hx[5]) + Vector(DIRS[1])*.02; b = a + (Vector(hx[0]) - Vector(hx[5])).normalized()*.46
    f.face([(*a, -t.depth), (*b, -t.depth), (*b, 0), (*a, 0)], "glow"); f.done()
    line(t, [(*lerp(a, b, .5), -.3), (*lerp(a, b, .5), -t.depth)], only="far")

def paint(idx, G, t, m): masts(idx, G, t)
