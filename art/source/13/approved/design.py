# 13 "Basalt organ": a city grown as hexagonal columns. One line of light climbs from the bedrock at the front corner of the
# tile through the ice, up a sheer cliff of pipes and over the summit.
import heapq
wp = setup("Basalt organ", 16, dict(
    night="#0c0a1e", shade="#363a82", glacier="#5f98a8", snow="#eff9f7",      # the four flat tones: basalt in shade, basalt in light, ice in shade, ice in light
    red="#ff3b3b", yellow="#ffc22e", green="#35cf6e", blue="#1f7dff"),
    dict(red="shade red", yellow="shade yellow", green="shade green", blue="shade blue"), bg="glacier")
RAMP = "night shade glacier snow"
for m in ("rock", "ice", "cliff", "seam", "dark", "leaner", "deck"): mat(m, RAMP)
mat("glow", emit="faction", spill="faction0 faction")          # light in a joint
mat("fault", emit="faction", spill="faction0 faction")         # light in the great fault, which has a halo
mat("core", emit="snow", power=0)                              # ... and a white-hot heart
mat("cap", emit="faction", spill="faction0 faction", power=.3) # the owner's roofs, with a rim of snow
mat("needle", "night shade", bias=-.4)
mat("pane", emit="snow", power=0)                              # windows shine on the dark walls and are dark on the lit ones
mat("crack0", emit="shade", power=0); mat("crack1", emit="night", power=0)      # a break across a column, on its dark and its lit wall

# ------------------------------------------------------------ a honeycomb that lands on the picture's pixels
PX, PZ = .375, .375/.81650                                     # one picture pixel sideways, and the height that lifts a point by one
WID, ROW = 5, 3                                                # mean column width and distance between rows, in picture pixels
REACH = 9.44
C30, S30 = cos(radians(30)), sin(radians(30))
DIRS = np.array([(cos(radians(a)), sin(radians(a))) for a in EDGE_ANGLES])       # outward normals of the walls: -90 -30 30 90 150 210 degrees
NB = [(0, -1), (1, -1), (1, 0), (0, 1), (-1, 1), (-1, 0)]                       # the neighbour across each of them
def plan(X, Y): a, b = X*PX, Y*PX/.57735; return a*C30 + b*.5, a*S30 - b*C30    # picture pixels on the ground (right, down) -> x, y
def across(p): return (p[0]*C30 + p[1]*S30)/PX                                  # x, y -> picture pixels to the right ...
def down(p): return (p[0]*.5 - p[1]*C30)*.57735/PX                              # ... and down
def centre(c): return plan(WID*(c[0] + c[1]/2) + .25, -ROW*c[1])
def cell(X, Y): j = -round(Y/ROW); return round(X/WID - j/2), j
def nb(c, k): return c[0] + NB[k % 6][0], c[1] + NB[k % 6][1]
def level(n): return (n + .58)*PZ if n > 0 else 0                               # .58 puts the roof corners between pixels

# Heights in picture pixels, back row first; the number in front is the row's distance down the picture, the keys go from left
# to right. 0 is flush with the ice: the ground is made of the same columns.
MAP = {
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
N = {cell(X, Y): n for Y, r in MAP.items() for X, n in r.items()}
OWNER = [cell(0, 0), cell(20, 0), cell(12.5, 3)]
GRID = [(i, j) for i in range(-10, 11) for j in range(-9, 10)]

# Every column breathes in or out a little. A shared wall moves with both of its columns, so there are no holes, all walls keep
# the tile's own directions, and widths run from 1.5 to 2.6 units. The paving in front of the city stays regular.
rnd = random.Random(11)
BREATH = {(i, j): rnd.choice((-.5, 0, 0, .5))*PX*(j > -2) for i in range(-11, 12) for j in range(-10, 11)}
for c in OWNER:
    for k in range(6): BREATH[nb(c, k)] = min(BREATH[nb(c, k)], 0)
for c in OWNER: BREATH[c] = .5*PX
HALF = [PX*(WID/8 + ROW*.75), PX*(WID/8 + ROW*.75), PX*WID/2]*2
DIST = {}
for c in GRID:
    room = (REACH if N.get(c, 0) else APOTHEM) - DIRS @ centre(c)
    DIST[c] = [min(HALF[k] + BREATH[c] - BREATH[nb(c, k)], room[k]) for k in range(6)]

# ------------------------------------------------------------ joints: routes along the edges of the honeycomb
def corner(c, k): return frozenset((c, nb(c, k-1), nb(c, k)))
POS, ADJ = {}, {}
for c in GRID:
    if min(DIST[c]) < .1: continue
    v = hexplan(DIST[c], *centre(c))
    for k in range(6):
        a, b = corner(c, k), corner(c, k+1); POS.setdefault(a, v[k])
        ADJ.setdefault(a, {})[b] = ADJ.setdefault(b, {})[a] = (c, k)
def route(*points):
    """Joints (column, wall) on the shortest way through the given points, in picture pixels on the ground."""
    stops = [min(POS, key=lambda v: math.dist(POS[v], plan(*q))) for q in points]; out = []
    for a, b in zip(stops, stops[1:]):
        best, heap, prev, n = {a: 0}, [(0, 0, a)], {}, 0
        while heap:
            d, _, u = heapq.heappop(heap)
            if u == b: break
            for v in ADJ[u]:
                e = d + math.dist(POS[u], POS[v])
                if v not in best or e < best[v] - 1e-9: best[v] = e; prev[v] = u; n += 1; heapq.heappush(heap, (e, n, v))
        way, u = [], b
        while u != a: way.append(ADJ[u][prev[u]]); u = prev[u]
        out += way[::-1]
    return out
GAP, LIT = {}, []
def light(points, gap, n0=0):
    """Opens the joints along a route and fills them with light, from n0 pixels above the ground up to the lower roof."""
    for c, k in route(*points): GAP[c, k] = GAP[nb(c, k), (k+3) % 6] = gap; LIT.append((c, k, n0))
light([(-10, 2), (-10, -8)], .42)                              # the great fault where it crosses the summit
light([(-15, 4), (-15, 2)], .4, 13)
light([(0, 4), (0, 2)], .4)
light([(5, 4), (5, 2)], .4, 10)
light([(-2.5, -13.5), (-2.5, -11)], .4)                        # at the back, for when the planet turns
ICE = [(c, k) for c, k in route((-10, 4), (-7.5, 7), (-5, 10), (-2.5, 13), (0, 17))]           # the great fault where it runs through the ice
def outline(c, wall=None, t=0): return hexplan([d - GAP.get((c, k), 0)/2 - (t if k == wall else 0) for k, d in enumerate(DIST[c])], *centre(c))
def strip(o, i, k, z): return ring([o[k], o[(k+1) % 6], i[(k+1) % 6], i[k]], z)

# ------------------------------------------------------------ the columns
def clip(poly, nx, ny, lim):
    """The part of an outline where x*nx + y*ny <= lim."""
    out = []
    for P, Q in zip(poly, poly[1:] + poly[:1]):
        u, v = P[0]*nx + P[1]*ny - lim, Q[0]*nx + Q[1]*ny - lim
        if u <= 0: out.append(P)
        if u*v < 0: out.append(lerp(P, Q, u/(u - v)))
    return out
p, q, e = Part("Columns"), Part("Seams"), Part("Light")
LEFT, RIGHT = cell(-12.5, 3), cell(-7.5, 3)                    # the two columns beside the great fault
STEPS = ((0, 9, -12, -8), (9, 17, -11, -8), (17, 99, -11, -9)) # from, to (height), left and right bank: it opens towards the ground
for c, n in N.items():
    if n == 0: continue
    o, h = outline(c), level(n)
    if c in (LEFT, RIGHT):
        for a, b, xl, xr in STEPS:
            bank = clip(o, C30, S30, xl*PX) if c == LEFT else clip(o, -C30, -S30, -xr*PX)
            p.extrude(bank, level(a) or -.5, min(h, level(b)), "rock")
    else: p.extrude(o, -.5, h, "rock")
    if c in OWNER: e.face(ring(inset(o, .42), h + .03), "cap"); continue
    for k in range(6):                                         # a seam between two roofs of the same height
        if N.get(nb(c, k), 0) == n and (c, k) not in GAP: q.face(strip(o, outline(c, k, .24), k, h + .02), "seam")
top = level(min(N[LEFT], N[RIGHT])) + .03
for a, b, xl, xr in STEPS:
    z0, z1 = level(a) or -.5, min(top, level(b)); e.extrude([plan(xl, 4.1), plan(xr, 4.1), plan(xr, 1.6), plan(xl, 1.6)], z0, z1, "fault")
    if xr - xl > 2: l, r = plan(xl + 1, 4.15), plan(xr - 1, 4.15); e.face([(*l, z0), (*r, z0), (*r, z1), (*l, z1)], "core")
for c, k, n0 in LIT:
    a, b = outline(c), outline(nb(c, k)); o = [a[(k+1) % 6], a[k], b[(k+4) % 6], b[(k+3) % 6]]
    if n0: p.extrude(o, -.5, level(n0), "dark")
    e.extrude(o, level(n0) or -.5, min(level(N.get(c, 0)), level(N.get(nb(c, k), 0))) + .03, "glow")
p.done(); q.done(); e.done(); print("PRINT columns: %d standing, %d flush with the ice" % (sum(n > 0 for n in N.values()), sum(n == 0 for n in N.values())))

# ------------------------------------------------------------ the pillar that fell against the cliff, the bridge, the needles
f = Part("Fallen pillar"); a, b = Vector((*plan(-22.3, 5.5), -.2)), Vector((*plan(-16.1, 5.5), level(12.4)))
d = (b - a).normalized(); u = d.cross(Vector((0, 0, 1))).normalized(); v = u.cross(d)
f.loft([[tuple(P + u*x + v*y) for x, y in ngon(6, .95, rot=30)] for P in (a, b)], "leaner", True, True); f.done()
f = Part("Bridge"); f.beam((*plan(12, 0), level(14)), (*plan(18.5, 0), level(14)), .5, "deck", .45); f.done()
f = Part("Needles")
for X, Y, n0, n1 in ((-7.5, -3, 35, 45), (-10.5, -6, 36, 40), (1.5, -6, 36, 41)):              # each fills one column of pixels
    x, y = plan(math.floor(X) + .5, Y); f.box(x, y, level(n0) - .2, .3, .3, level(n1) - level(n0), "needle", rot=30)
    if n1 == 45: f.box(x, y, level(n1) - PZ - .2, .34, .34, PZ + .02, "glow", rot=30)
f.done()

# ------------------------------------------------------------ windows that fill exact pixels of the hero picture
f = Part("Windows")
def pane(X, Y, wall, col, n, m, w=1):
    """On the left (0) or right (1) wall of the column at X, Y; col counts pixels from the wall's left edge, n from the ground."""
    o = outline(cell(X, Y)); a, b = across(o[wall]) + 40, across(o[wall+1]) + 40; x0 = math.ceil(min(a, b) - .5) + col
    x1 = min(x0 + w, math.floor(max(a, b) + .5)); y1 = round(49.58 + down(o[wall]) - n); nx, ny = DIRS[wall]; D = o[wall][0]*nx + o[wall][1]*ny + .03
    def at(px, py):
        t = ((px - 40)*PX - D*(nx*C30 + ny*S30))/(nx*S30 - ny*C30); P = (nx*D - ny*t, ny*D + nx*t); return *P, (49.58 + down(P) - py)*PZ
    f.face([at(x0, y1), at(x1, y1), at(x1, y1 - 1), at(x0, y1 - 1)], m)
for X, Y, wall, m, ns in ((0, -6, 1, "dark", range(24, 34, 2)), (-2.5, -3, 1, "dark", range(31, 36, 2)), (0, 0, 1, "dark", range(22, 29, 2)),
                          (10, 0, 1, "dark", range(8, 18, 2)), (10, 6, 1, "dark", (3, 5, 7)), (20, 0, 0, "pane", (6, 11, 13)), (-2.5, 3, 0, "pane", (8, 12, 14, 16))):
    for n in ns: pane(X, Y, wall, 1, n, m)
for wall in (0, 1): pane(-17.5, 3, wall, 0, 17, "crack%d" % wall, 9)                            # one cracked pipe
f.done()

# ------------------------------------------------------------ the tile, cut from the same rock
t = Part("Ground"); hx = ngon(6, TILE_R); t.face(ring(hx, 0), "ice")
BESIDE = {c: any(N.get(x, 0) for x in [c] + [nb(c, k) for k in range(6)]) for c in N}           # stands, or touches one that stands
for c, n in N.items():
    if n or min(DIST[c]) < .1: continue
    o = outline(c); t.extrude(o, -.5, .02, "ice")
    for k in range(6):                                         # joints show beside the city and fade out towards the edge
        if BESIDE[c] or BESIDE.get(nb(c, k)): t.face(strip(o, outline(c, k, .2), k, .03), "seam")
for c, k in ICE:
    o = outline(c); a, b = Vector(o[k]), Vector(o[(k+1) % 6]); s = Vector((b.y - a.y, a.x - b.x)).normalized()*.2
    t.face([(*(a - s), .04), (*(a + s), .04), (*(b + s), .04), (*(b - s), .04)], "glow")
t.face([(*plan(x, y), .04) for x, y in ((.02, 17.36), (.98, 17.05), (.98, 15.6), (.02, 15.6))], "glow")
a = Vector(hx[5]) + Vector(DIRS[1])*.02; b = a + (Vector(hx[0]) - Vector(hx[5])).normalized()*.46
t.face([(*a, -4), (*b, -4), (*b, 0), (*a, 0)], "glow")         # ... and down the front corner into the bedrock
r = random.Random(4)
for s in range(6):                                             # pipes of uneven width and depth, divided by grooves
    a, b = Vector(hx[s]), Vector(hx[(s+1) % 6]); d = (b - a)/TILE_R; inn = Vector((-d.y, d.x)); u = 0; pts, dep = [(0, 0)], []
    while u < TILE_R - 2.2:
        w, g, z = r.choice((1.3, 1.7, 1.7, 2.1)), r.choice((.9, .9, 1.3)), -4 + r.choice((-.9, -.45, 0, .45))
        u += w; pts.append((u, 0)); dep.append(z)
        if u < TILE_R - 2.2: pts += [(u + g/2, g*C30), (u + g, 0)]; dep += [z + .3]*2; u += g
    pts.append((TILE_R, 0)); dep.append(-4); P3 = [a + d*x + inn*y for x, y in pts]
    for P, Q, z in zip(P3, P3[1:], dep): t.face([(*P, z), (*Q, z), (*Q, 0), (*P, 0)], "cliff")
t.done()

# ------------------------------------------------------------ four flat tones, no blends: each roof, wall and joint gets exactly one
CELLS = list(N); CEN, LIM = np.array([centre(c) for c in CELLS]), np.array([DIST[c] for c in CELLS])
def column(P):
    """Index of the column under each point, -1 where there is none."""
    over = (np.einsum("pcx,kx->pck", P[:, None, :2] - CEN[None], DIRS) - LIM[None]).max(2); i = over.argmin(1)
    return np.where(over[np.arange(len(P)), i] < .02, i, -1)
def pair(i, j): return np.minimum(i, j)*1000 + np.maximum(i, j)
def tones(img, G):
    w = G.w; night, shade, glacier, snow, owner = (colour(c) for c in RAMP.split() + ["faction"]); out = img.ravel().copy(); nz = G.N[:, 2]
    ids = lambda *m: G.hit & np.isin(G.mat, [S.mats[x].id for x in m]); idx = np.arange(w*w).reshape(w, w)
    stone, up, wall = ids("rock", "ice", "cliff", "dark", "seam", "cap"), nz > .8, np.abs(nz) <= .3; ground = up & (G.P[:, 2] < .1)
    line = ids("glow") & ground; flat = (stone & up) | line; who = np.full(w*w, -1); who[flat] = column(G.P[flat]); line &= who >= 0; flat = (stone & up) | line
    # a roof is wholly lit or wholly in shade
    sun = (G.shadow > 0) & (G.ndl > .1); roof = flat & ~ground & (who >= 0); n = len(CELLS)
    sun[roof] = (np.bincount(who[roof], sun[roof], n)/np.maximum(np.bincount(who[roof], minlength=n), 1) > .5)[who[roof]]
    out[flat] = np.where(sun, snow, np.where(ground, shade, glacier))[flat]; out[line] = snow
    out[stone & wall] = np.where(G.N @ G.r > .1, shade, night)[stone & wall]; out[ids("dark", "needle")] = night
    q = ids("deck"); out[q] = np.where(up, snow, night)[q]
    q = ids("leaner"); out[q] = np.select([nz > .9, nz > .3, nz < -.3], [glacier, snow, night], shade)[q]
    # halo on the dark rock beside the great fault, wider at its foot
    hot = ids("fault", "core")
    for step in (1, 2):
        a, b = idx[:, :-step].ravel(), idx[:, step:].ravel()
        for i, j in ((a, b), (b, a)): out[j[hot[i] & stone[j] & wall[j] & ((step == 1) | (G.P[j, 2] < level(9)))]] = shade
    # one-pixel joints: where one roof ends and the next begins; paving behind the city only shows from above
    far = (CEN @ G.t[:2] < .5) & np.array([N[c] == 0 for c in CELLS]) & (G.t[2] < .9); near = np.append(np.array([BESIDE[c] for c in CELLS]) & ~far, False)[who]
    red = [pair(CELLS.index(c), CELLS.index(nb(c, k))) for c, k in ICE if c in N and nb(c, k) in N]
    for a, b in ((idx[:, :-1].ravel(), idx[:, 1:].ravel()), (idx[:-1].ravel(), idx[1:].ravel())):
        dz = G.P[a, 2] - G.P[b, 2]; both = flat[a] & flat[b]; same = both & (np.abs(dz) < .3)
        q = same & (who[a] != who[b]) & (near[a] | near[b]); out[b[q]] = np.where(sun[b], glacier, shade)[q]
        out[b[same & np.isin(pair(who[a], who[b]), red)]] = owner
        for low, d in ((b, dz), (a, -dz)): q = both & (d >= .3); out[low[q]] = np.where(d > 1.6, shade, glacier)[q]         # the foot of a higher column
    # the owner's roofs: light inside a rim of snow
    g = np.where(roof & np.isin(who, [CELLS.index(c) for c in OWNER]), who, -1); m = np.pad(g.reshape(w, w), 1, constant_values=-2); c = m[1:-1, 1:-1]
    inside = ((c == m[1:-1, :-2]) & (c == m[1:-1, 2:]) & (c == m[:-2, 1:-1]) & (c == m[2:, 1:-1])).ravel(); out[g >= 0] = np.where(inside, owner, snow)[g >= 0]
    # hard-edged roofs: where the corner of one catches a single pixel of a row, that pixel goes to what lies beyond it
    out = out.reshape(w, w); m = np.pad(np.where(roof, who, -1).reshape(w, w), 1, constant_values=-2); c = m[1:-1, 1:-1]; nub = (c >= 0) & (c != m[1:-1, :-2]) & (c != m[1:-1, 2:]); old = out.copy()
    for y, x in np.argwhere(nub):
        if 0 < y < w - 1: out[y, x] = old[y-1, x] if c[y+1, x] == c[y, x] else old[y+1, x]
    return out
def sun_from(az, el):
    """World azimuth and elevation -> the lab's direction, which is relative to the hero view."""
    s = np.array([cos(radians(az))*cos(radians(el)), sin(radians(az))*cos(radians(el)), sin(radians(el))])
    return s @ (C30, S30, 0), s @ (-.28868, .5, .81650), s @ (.40825, -.70711, .57735)

finish("red", concept="A city grown as hexagonal basalt columns on an ice world: a sheer organ-pipe cliff, broken terraces and a lone stack, "
       "split by one line of light that climbs from the bedrock through the ice and over the summit.",
       roles=dict(land="snow glacier", sea="shade blue glacier", forest="night green", fields="yellow green", towns="night shade snow red", interface="night glacier snow"),
       spill=0, post=tones, sun_dir=sun_from(-18, 42))
