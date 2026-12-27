# 13 "Basalt organ": an ice world whose rock is hexagonal basalt columns. Four flat tones, no dither, no outline. STYLE.md explains the style, GUIDE.md lists the calls.
import heapq, sys
from functools import lru_cache
KIT = dict(name="Basalt organ", grid=16, palette=dict(
    night="#0c0a1e", shade="#363a82", glacier="#5f98a8", snow="#eff9f7",         # the four flat tones: basalt in shade, basalt in light, ice in shade, ice in light
    dusk="#211f50", steel="#4a6896", pale="#8fbac4", frost="#c3dcdf",             # four steps between them, same tint
    red="#ff3b3b", yellow="#ffc22e", green="#35cf6e", blue="#1f7dff"),           # the owners; never painted by name, always as "faction"
    factions=dict(red="shade red", yellow="shade yellow", green="shade green", blue="shade blue"), bg="glacier", hero="red", rival="blue")
def sun_from(az, el):
    """World azimuth and elevation in the main view -> LOOK's direction, which stays with the viewer."""
    s = np.array([cos(radians(az))*cos(radians(el)), sin(radians(az))*cos(radians(el)), sin(radians(el))])
    return tuple(float(v) for v in (s @ (cos(radians(30)), sin(radians(30)), 0), s @ (-.28868, .5, .81650), s @ (.40825, -.70711, .57735)))
LOOK = dict(sun_dir=sun_from(-18, 50), spill=0, ao=0)                            # only the direction matters: draw() gives every face its tone
TURNS = True


# ================================================================ measures: one pixel of the main picture
C30, S30 = cos(radians(30)), sin(radians(30))
PX, PZ = .375, .375/.81650                                                       # one pixel sideways, and the height that lifts a point by one pixel (.46), in units
def plan(X, Y):
    """Pixels on the ground, right and down in the main picture from the middle of the tile -> x, y in units. One pixel down is .65 units towards the viewer."""
    a, b = X*PX, Y*PX/.57735; return a*C30 + b*.5, a*S30 - b*C30
def shown(x, y):
    """And back: a point of the tile -> pixels right and down from its middle."""
    return (x*C30 + y*S30)/PX, (x*.5 - y*C30)*.57735/PX
def turned(x, y, n):
    """A point of the ground turned about the middle of its tile by n sixths: by t.rot from the tile to the picture, by -t.rot back."""
    a = radians(60*n); return x*cos(a) - y*sin(a), x*sin(a) + y*cos(a)
def level(n):
    """Height in units of a top that stands n whole pixels above the ground in the main picture; 0 is flush with the ice. level(8) = 3.9, level(15) = 7.2."""
    return (n + .58)*PZ if n > 0 else 0


# ================================================================ the honeycomb
DIRS = np.array([(cos(radians(a)), sin(radians(a))) for a in EDGE_ANGLES])       # outward normals of walls 0-5: front left, front right, right, back right, back left, left, in the main picture; on a turned tile wall k lies where wall k + t.rot is there
NB = [(0, -1), (1, -1), (1, 0), (0, 1), (-1, 1), (-1, 0)]                        # the cell behind each of them
def nb(c, k): return c[0] + NB[k % 6][0], c[1] + NB[k % 6][1]
def around(c, steps=1):
    """Cell c and all cells within so many steps of it: 7, 19, 37 ..."""
    out = [c]
    for _ in range(steps): out += [x for x in dict.fromkeys(nb(q, k) for q in out for k in range(6)) if x not in out]
    return out
def clip(poly, nx, ny, lim):
    """The part of an outline where x*nx + y*ny <= lim."""
    out = []
    for P, Q in zip(poly, poly[1:] + poly[:1]):
        u, v = P[0]*nx + P[1]*ny - lim, Q[0]*nx + Q[1]*ny - lim
        if u <= 0: out.append(P)
        if u*v < 0: out.append(lerp(P, Q, u/(u - v)))
    return out
def on_tile(poly, reach=APOTHEM):
    """The part of an outline that lies on the tile."""
    for x, y in DIRS: poly = clip(poly, x, y, reach) if poly else poly
    return poly

class Comb:
    """A honeycomb whose walls run parallel to the tile's edges. w: width of a cell, row: distance from row to row, both in pixels of the main picture, so that all
    cells look alike there. COMB is the column of this world, 1.9 units wide; FLOOR, PANS and PLATES are regular hexagons, which look the same on turned tiles.
    Cells are pairs (i, j): (1, 0) lies to the right in the main picture, (0, 1) behind and half a cell to the right; (0, 0) is the middle of the tile."""
    def __init__(s, w=5, row=3, shift=(.25, 0)):
        s.a, s.b, s.at, s.turn, s.key, s.kind = plan(w, 0), plan(w/2, -row), plan(*shift), 0, None, (w, row, *shift)
        s.half = [PX*(w/8 + row*.75), PX*(w/8 + row*.75), PX*w/2]*2
    def of(s, t):
        """The same honeycomb fixed to the world, seen from tile t: for everything that runs on across borders (pans, plates, the floor of a wood). Its cell numbers are the
        world's: two tiles call a cell on their border by the same pair, and cells of one j are one row over the whole map, also on turned tiles."""
        q = Comb.__new__(Comb); a = radians(-60*t.rot); turn = lambda x, y: (x*cos(a) - y*sin(a), x*sin(a) + y*cos(a)); o = S.tiles[0]
        q.a, q.b, q.at = turn(*s.a), turn(*s.b), turn(s.at[0] + o.x - t.x, s.at[1] + o.y - t.y); q.half = [s.half[(k + t.rot) % 6] for k in range(6)]; q.turn, q.key, q.kind = t.rot, s.kind, s.kind; return q
    def centre(s, c):
        """Middle of a cell, x and y in units."""
        return s.at[0] + c[0]*s.a[0] + c[1]*s.b[0], s.at[1] + c[0]*s.a[1] + c[1]*s.b[1]
    def outline(s, c):
        """The six corners of a cell; wall k runs from corner k to corner k + 1."""
        return hexplan(s.half, *s.centre(c))
    def nb(s, c, k):
        """The cell behind wall k of cell c (0 front left, 1 front right, 2 right, 3 back right, 4 back left, 5 left, before the tile turns)."""
        return nb(c, k + s.turn)
    def whole(s, c):
        """Whether a cell lies wholly on the tile."""
        return (DIRS @ np.array(s.centre(c)) + s.half).max() <= APOTHEM + 1e-6
    def cell(s, x, y):
        """The cell under a point of the tile."""
        u, v = x - s.at[0], y - s.at[1]; det = s.a[0]*s.b[1] - s.a[1]*s.b[0]; i, j = math.floor((u*s.b[1] - v*s.b[0])/det), math.floor((s.a[0]*v - s.a[1]*u)/det)
        return min([(i + p, j + q) for p in (0, 1) for q in (0, 1)], key=lambda c: (DIRS @ (np.array((x, y)) - s.centre(c)) - s.half).max())
    def grid(s):
        """More than enough cells around the middle of the tile."""
        i, j = s.cell(0, 0); w, row = s.kind[:2]; n, m = max(10, math.ceil(27/w + 9/row) + 1), max(9, math.ceil(18/row) + 1); return [(i + p, j + q) for p in range(-n, n + 1) for q in range(-m, m + 1)]
    def cells(s, t, also="all"):
        """The cells of a tile: all that lie wholly on it, and those cut by an edge if the kind behind that edge is in `also`; None stands for the end of the map.
        With also=("field", None) two fields share the cells on their border, a field ends in whole cells towards other land, and runs to the edge of the world."""
        out = []
        for c in s.grid():
            if not s.whole(c):
                cut = on_tile(s.outline(c)); over = DIRS @ np.array(s.centre(c)) + s.half > APOTHEM + 1e-6
                if len(cut) < 3 or max(math.dist(p, r) for p in cut for r in cut) < .3: continue
                if also != "all" and any(t.near[k] not in also for k in np.nonzero(over)[0]): continue
            out.append(c)
        return out
COMB, FLOOR, PANS, PLATES = Comb(5, 3), Comb(8, 4), Comb(10, 5), Comb(12, 6)          # columns; floors of a wood; pans of a field; plates of ice on land and sea
def cell(X, Y):
    """The column of COMB at a point given in pixels of the main picture, right and down from the middle of the tile. Rows lie 3 pixels apart, columns 5: in the rows
    Y = 0, 6, 12, -6 ... their middles are X = 0, 5, 10 ..., in the rows Y = 3, 9, -3 ... they are X = 2.5, 7.5 ... The tile's corners are at (26, 9), (0, 17), (-26, 9),
    (-26, -9), (0, -17) and (26, -9)."""
    j = -round(Y/3); return round(X/5 - j/2), j
def city(rows):
    """Heights for a Stand, laid out as the picture shows them: {Y: {X: height in pixels}}, back row first."""
    for Y, r in rows.items():
        assert Y % 3 == 0, "city: rows lie at Y = ... -6, -3, 0, 3, 6 ..., not at %s" % Y
        for X in r: assert (X - (Y % 6 != 0)*2.5) % 5 == 0, "city: in row %s the columns lie at X = %s, not at %s" % (Y, "... -2.5, 2.5, 7.5 ..." if Y % 6 else "... -5, 0, 5 ...", X)
    return {cell(X, Y): level(n) for Y, r in rows.items() for X, n in r.items()}

def place(t, x, y):
    """The world's x and y of a point of the tile, for patterns that run on over the borders. A tile drawn alone lies somewhere else with each variant."""
    X, Y, _ = t.world(x, y); return X + ALONE*t.variant*t.single, Y
ALONE = 104
def dice(t, x, y, salt=0):
    """A random number 0..1 that belongs to a place in the world: two tiles get the same one for a point on their border."""
    X, Y, _ = t.world(x, y); return random.Random("%d %d %d" % (round(X*8), round(Y*8), salt)).random()
def apart(t, x, y, kinds):
    """Distance in units from a point to the nearest neighbour tile whose kind, or the number of the wall before it, is in `kinds`: 0 on that tile, 99 if there is none. Two tiles agree on it along their
    border up to a distance of 7."""
    hx = [np.array(p) for p in ngon(6, TILE_R)]; out = 99.0
    for k in range(6):
        if t.near[k] not in kinds and k not in kinds: continue
        p = np.array((x, y)) - DIRS[k]*2*APOTHEM
        if (DIRS @ p).max() <= APOTHEM: return 0.0
        for a, b in zip(hx, hx[1:] + hx[:1]): u = min(1, max(0, (p - a) @ (b - a)/TILE_R**2)); out = min(out, math.dist(p, a + (b - a)*u))
    return out


# ================================================================ materials
TOPS = {}
def top(name, soft=False, joint=None, rim=None, loose=False):
    """How the tops of a material are drawn. soft: cast shadows keep their shape on it (open ground); otherwise each top is wholly in light or wholly in shade.
    joint: 'light shade', the one-pixel line between two tops of one height. rim: 'light shade', a one-pixel rim around each top; the material shows inside it.
    loose: no joints and no lines around its tops: for everything small that leans, hangs or grows."""
    TOPS[name] = dict(soft=soft, joint=joint, rim=rim, loose=loose); return name
def materials():
    # a ramp of four names is a recipe: left wall, right wall, top in shade, top in light
    mat("rock", "night shade glacier snow"); top("rock", joint="glacier shade")            # a basalt column under snow
    mat("ice", "night shade shade snow"); top("ice", soft=True)                            # the snow plain, where cast shadows are deep
    mat("clear", "night shade shade glacier"); top("clear", soft=True, joint="snow shade") # plates of ice that the wind blew clear of snow
    mat("bare", "night shade shade shade"); top("bare")                                    # basalt without snow: always blue, black stays with the walls
    mat("frost", "shade glacier glacier snow"); top("frost")                               # snow with a body: drifts, thick caps
    mat("melt", "night shade night shade"); top("melt", rim="snow glacier")                # dark melt water in a pan with a rim of snow
    mat("algae", "night shade shade glacier"); top("algae", rim="snow glacier")            # pale growth in such a pan
    mat("cap", emit="faction", spill="faction0 faction", power=.3); top("cap", rim="snow snow")     # the owner's roof inside a rim of snow
    mat("glow", emit="faction", spill="faction0 faction")                                  # the owner's light
    mat("fault", emit="faction", spill="faction0 faction"); mat("core", emit="snow", power=0)       # the capital's great fault and its white-hot heart: capital only
    mat("slot", emit="snow", power=0); mat("crack", emit="shade", power=0)                 # a window; a break across a column. Their tones follow the wall
    mat("growth", "night shade night snow"); top("growth", loose=True)                   # wild columns
    mat("rime", "night glacier night snow"); top("rime", loose=True)                     # the same, crusted with ice on its right side
    mat("dark", "night"); mat("mast", "night"); mat("deck", "night night snow snow"); mat("leaner", "shade shade glacier snow"); mat("cliff", "night shade glacier snow")
    for m in ("mast", "deck", "leaner", "cliff"): top(m, loose=True)
    mat("seam", "night shade glacier glacier"); top("seam", joint="glacier shade")         # joints of the 3D model; the picture draws its own


# ================================================================ shapes
class Part(Part):
    """The Part of lab.py. What belongs to nobody (t.owned = False at the start of build) has no light. There a joint is closed, black in a wall like any groove; an owner's roof is plain snow,
    and light on the ground is not there. Stand and line() keep to that, too, so that no tile has to ask whose it is."""
    def face(s, pts, m):
        if not S.tiles[S.cur].owned and (m == "core" or m in S.mats and S.mats[m].emit == colour("faction")):
            z = [p[2] for p in pts]; high = max(z) - min(z)
            if m == "cap" or high < .01 and z[0] < .1: return
            m = "dark" if high > max(math.dist(p[:2], q[:2]) for p in pts for q in pts) else "rock"
        super().face(pts, m)

class Stand:
    """Basalt columns side by side on one honeycomb, each with a flat top. Towers, houses, terraces, pans and plates of ice are all stands.

        s = Stand(t, city({-3: {-2.5: 14, 2.5: 14}, 0: {0: 9, 5: 4}}), fill={cell(2.5, -3): "cap"})
        s.light([plan(0, 0), plan(0, -6)]); s.slots(cell(0, 0), 0, (3, 5)); s.build()

    heights   {cell: height in units}; 0 is flush with the ground. Neighbours of one height become one terrace with fine joints; otherwise let them differ by 4 pixels or more
    comb      COMB, another Comb, or one fixed to the world: PANS.of(t)
    fill      {cell: material} for tops that are not snow: 'cap', the owner's roof; 'melt', 'algae' and your own
    breathe   0..1, how far the walls move, so that widths run from 1.5 to 2.6; seed: another breath. Use 0 for what must be regular or crosses a border
    ring      paving one cell wide around the foot, seen in front of the stand. Only for a straight front of four columns or more: around small or stepped blocks it turns into bubbles
    reach     nothing stands further out than this; APOTHEM for what fills the tile up to its edge
    stone     material of the columns
    joints    lines between tops of one height. False: none, one calm plate; 'inner': only between two cells of this stand, so that they end open in the snow. Columns of
              COMB show no joints on tiles that are turned against the picture, where they would run ragged"""
    def __init__(s, t, heights, comb=COMB, fill=None, breathe=1.0, ring=False, reach=9.44, seed=0, stone="rock", joints=True, breath=None, heart=None):
        s.t, s.h, s.comb, s.fill, s.stone, s.joints, s.z = t, dict(heights), comb, dict(fill or {}), stone, joints, t.top
        s.gap, s.lit, s.veins, s.panes, s.dist, s.inside, s.plain, s.net, s.cells, s.grid = {}, [], [], [], {}, set(), set(), None, None, comb.grid(); s.breath = breath or {}
        lost = [c for c in s.fill if c not in s.h]; assert not lost, "Stand: fill names cells without a height: %s" % lost[:4]
        if breath is None and breathe:
            for c in dict.fromkeys(q for x in s.h for q in around(x, 2)): s.breath[c] = random.Random("%d %d %d" % (*c, seed)).choice((-.5, 0, 0, .5))*PX*breathe
            for c in [c for c, m in s.fill.items() if m == "cap"]:               # the owner's roofs are wide enough to show their colour
                s.breath.update({q: min(0, s.breath.get(q, 0)) for q in around(c)}); s.breath[c] = .5*PX
        if not t.owned: s.fill = {c: m for c, m in s.fill.items() if m != "cap"}     # a roof of nobody is as wide, but plain snow
        tall = [c for c, h in s.h.items() if h]; s.heart = heart or (tuple(np.mean([comb.centre(c) for c in tall], 0)) if tall else (0, 0))
        for c in tall if ring else ():
            for q in around(c)[1:]:
                if comb.whole(q): s.h.setdefault(q, 0)
        for c in s.grid:                                                         # distances of the six walls from the middle of the cell; a shared wall moves with both of its columns
            room = (reach if s.h.get(c, 0) else APOTHEM) - DIRS @ np.array(comb.centre(c)); d = [comb.half[k] + s.breath.get(c, 0) - s.breath.get(comb.nb(c, k), 0) for k in range(6)]
            s.dist[c] = [min(u, v) for u, v in zip(d, room)] if min(room) >= .1 else d
            if min(room) >= .1 and min(s.dist[c]) >= .1: s.inside.add(c)
    # -------- light and windows: call these before build()
    def early(s): assert s.cells is None, "Stand: call light, vein and slots before build()"
    def way(s, points):
        """Corners of the honeycomb on the shortest way along its joints through the given points (x, y)."""
        if s.net is None:
            s.net = {}, {}; corner = lambda c, k: frozenset((c, s.comb.nb(c, k-1), s.comb.nb(c, k)))
            for c in s.grid:
                if c not in s.inside and c not in s.h: continue
                v = hexplan(s.dist[c], *s.comb.centre(c))
                for k in range(6):
                    a, b = corner(c, k), corner(c, k+1); s.net[0].setdefault(a, v[k])
                    s.net[1].setdefault(a, {})[b] = s.net[1].setdefault(b, {})[a] = (c, k)
        pos, adj = s.net; stops = [min(pos, key=lambda v: math.dist(pos[v], q)) for q in points]; out = stops[:1]
        for a, b in zip(stops, stops[1:]):
            best, heap, prev, n = {a: 0}, [(0, 0, a)], {}, 0
            while heap:
                d, _, u = heapq.heappop(heap)
                if u == b: break
                for v in adj[u]:
                    e = d + math.dist(pos[u], pos[v])
                    if v not in best or e < best[v] - 1e-9: best[v] = e; prev[v] = u; n += 1; heapq.heappush(heap, (e, n, v))
            back, u = [], b
            while u != a: back.append(u); u = prev[u]
            out += back[::-1]
        return out
    def route(s, *points):
        """The same way as joints (cell, wall)."""
        v = s.way(points); return [s.net[1][b][a] for a, b in zip(v, v[1:])]
    def path(s, *points, z=0):
        """The same way as 3D points at height z, for line(): a crack in a roof, light on a joint between two steps."""
        return [(*s.net[0][v], z) for v in s.way(points)]
    def light(s, points, z0=0, gap=.4, deep=0):
        """The owner's light between columns: opens the joints on a route through the points and fills them from height z0 up to the lower of the two roofs. One pixel
        wide: an upright line where the route comes to the front of the stand, a line over the roofs behind it. deep: so many units behind its front the light begins; with .3 the
        open joint is dark from the side, where fault() draws the light. The joint of nobody stays closed: a black line up the front."""
        s.early(); start = s.path(points[0])[0][:2]; way = s.route(*points)
        if not s.t.owned:
            high = min((s.h.get(q, 0) for c, k in way[:1] for q in (c, s.comb.nb(c, k))), default=0)
            return line(s.t, [(*start, s.z), (*start, s.z + high)], "night") if high else None
        for i, (c, k) in enumerate(way): s.gap[c, k] = s.gap[s.comb.nb(c, k), (k+3) % 6] = gap; s.lit.append((c, k, z0, start, deep*(not i)))
    def vein(s, points=(), row=None):
        """The owner's light in the ice: a one-pixel line along the joints on the shortest way through the points; or, on a comb fixed to the world, along the whole joint
        between row j and the row behind it, from border to border. Meant for tops of one height; over a step it runs on the edge of the higher one."""
        s.early()
        if not s.t.owned: return
        way = s.route(*points) if points else []; k0 = 3 - s.comb.turn
        if row is not None: way += [(c, k % 6) for c in s.h if c[1] == row for k in (k0, k0 + 1) if s.comb.nb(c, k) in s.h]
        for c, k in way:
            s.veins.append((c, k))
            for q in (c, s.comb.nb(c, k)):
                if q not in s.h: s.h[q] = 0; s.plain.add(q)
    def slots(s, c, wall, rows, at=.5):
        """Windows of one pixel on wall 0-5 of a column (0 front left and 1 front right are in sight, 3 and 4 at the back). rows: heights in pixels above the ground, at least two apart;
        at: place along the wall, 0..1. White on black walls, black on blue ones, whichever way the tile is turned."""
        s.early(); s.panes += [(c, wall, n, at) for n in rows]
    # -------- geometry
    def outline(s, c, wall=None, inwards=0):
        """The six corners of a column as it stands, with breath and gaps."""
        return hexplan([d - s.gap.get((c, k), 0)/2 - (inwards if k == wall else 0) for k, d in enumerate(s.dist[c])], *s.comb.centre(c))
    def build(s, skip=()):
        """Makes the parts. skip: columns that you build yourself."""
        first = len(S.parts); p, e, g, w, f = Part("Columns"), Part("Light"), Part("Ground"), Part("Seams"), Part("Pans"); near, z = s.comb.nb, s.z
        strip = lambda o, i, k, z: ring([o[k], o[(k+1) % 6], i[(k+1) % 6], i[k]], z)
        s.paved = {c for c in s.h if c not in s.plain and any(s.h.get(x, 0) for x in around(c))} if any(s.h.values()) else set(s.h) - s.plain
        for c, h in s.h.items():
            o = s.outline(c); o = o if c in s.inside else on_tile(o); m = s.fill.get(c)
            if len(o) < 3: continue
            if h:
                if c not in skip: p.extrude(o, z - .5, z + h, s.stone)
                if m: (e if m == "cap" else p).face(ring(inset(o, .42) if c in s.inside else o, z + h + .03), m); continue
                for k in range(6 if c in s.inside and s.stone == "rock" else 0):
                    if s.h.get(near(c, k), 0) == h and (c, k) not in s.gap: w.face(strip(o, s.outline(c, k, .24), k, z + h + .02), "seam")
            else:
                (f if TOPS.get(m, {}).get("rim") else g).face(ring(o, z + .006), m or "ice")
                for k in range(6 if c in s.inside and not m else 0):
                    if c in s.paved or near(c, k) in s.paved: g.face(strip(o, s.outline(c, k, .2), k, z + .012), "seam")
        for c, k, z0, start, deep in s.lit:
            a, b = s.outline(c), s.outline(near(c, k)); o = [a[(k+1) % 6], a[k], b[(k+4) % 6], b[(k+3) % 6]]; z1 = z + min(s.h.get(c, 0), s.h.get(near(c, k), 0)) + .03
            u, v = lerp(o[0], o[3], .5), lerp(o[1], o[2], .5); line(s.t, [(*lerp(u, v, .2), z1), (*lerp(u, v, .8), z1)]); flip = math.dist(v, start) < math.dist(u, start)          # whether the front of the joint is its second end
            for q, black in ((u, k+1), (v, k-2)): line(s.t, [(*q, z + z0), (*q, z1)], only="far", wall=(black % 6, (black+1) % 6) if deep and (q is v) == flip else None)      # its other views are drawn by fault()
            for i, j in (((1, 0), (2, 3)) if flip else ((0, 1), (3, 2))) if deep else (): o[i] = lerp(o[i], o[j], deep/math.dist(u, v))
            if z0: p.extrude(o, z - .5, z + z0, "dark")
            e.extrude(o, z + (z0 or -.5), z1, "glow")
        for c, k in s.veins:
            o = s.outline(c); a, b = Vector(o[k]), Vector(o[(k+1) % 6]); q = Vector((b.y - a.y, a.x - b.x)).normalized()*.2; o = on_tile([tuple(v) for v in (a - q, a + q, b + q, b - q)])
            low, high = sorted((s.h[c], s.h[near(c, k)])); q = on_tile([tuple(a), tuple(b)])
            if len(o) > 2 and low == high: e.face(ring(o, z + high + (.038 if high else .018)), "glow")
            elif len(q) > 1 and high - low < 2.4: line(s.t, [(*v, z + high + .03) for v in max(((u, v) for u in q for v in q), key=lambda w: math.dist(*w))])
        for q in (p, e, g, w, f):
            if q.f: q.done()
        if s.panes:
            f = Part("Windows")
            for c, wall, n, u in s.panes: o = s.outline(c); slot(f, o[wall], o[(wall+1) % 6], z + n*PZ, u)
            f.done()
        s.cells = list(s.h); s.cen = np.array([s.comb.centre(c) for c in s.cells]); s.lim = np.array([s.dist[c] for c in s.cells]); s.tops = np.array([s.h[c] for c in s.cells])
        s.parts = list(range(first, len(S.parts))); s.t.stands = getattr(s.t, "stands", []) + [s]; return s
    def column(s, P):
        """Index of the cell under each point of the tile, -1 where there is none."""
        out = np.full(len(P), -1)
        for a in range(0, len(P), 8000):
            over = (np.einsum("pcx,kx->pck", P[a:a+8000, None, :2] - s.cen[None], DIRS) - s.lim[None]).max(2); i = over.argmin(1); out[a:a+8000] = np.where(over[np.arange(len(i)), i] < .02, i, -1)
        return out
def patch(t, cells, m="bare", comb=FLOOR):
    """Cells flush with the ground in one material, without joints: the floor of a wood, a yard. cells: numbers of comb.of(t)."""
    return Stand(t, {c: 0 for c in cells}, comb.of(t), {c: m for c in cells}, breathe=0, joints=False).build() if cells else None

def line(t, points, colour="faction", below=None, only=None, wall=None, hide=.4):
    """A line through 3D points of the tile, one pixel wide in every view, drawn last where nothing hides it: for all that is thinner than a pixel (.4 units).
    below: a second colour one pixel underneath. only: 'near', a detail to leave out at the far size; 'far', for a shape of the model that would break into dots there.
    wall: 0-5, only in views that look at walls of that direction; or two of them, only in the view that shows both. Of nobody's light only the upright pieces are left, as black joints."""
    if colour == "faction" and not t.owned:
        for a, b in zip(points, points[1:]):
            if math.dist(a[:2], b[:2]) < .01: line(t, (a, b), "night", below, only, wall, hide)
        return
    t.lines = getattr(t, "lines", []) + [([tuple(q) for q in points], colour, below, only, () if wall is None else wall if isinstance(wall, tuple) else (wall,), hide)]
def slot(p, a, b, z, at=.5):
    """A window of one pixel in any wall. a, b: foot of the wall, left to right seen from outside; z: lower edge of the window in units. Stand.slots() is easier."""
    A, B = Vector(a[:2]), Vector(b[:2]); d = (B - A).normalized(); q = A + (B - A)*at; n = Vector((d.y, -d.x))*.03; u, v = q - d*PX/2 + n, q + d*PX/2 + n
    p.face([(*u, z), (*v, z), (*v, z + PZ), (*u, z + PZ)], "slot")
def mast(p, t, x, y, z0, z1, tip=False):
    """An antenna: one pixel wide, black, from a roof at z0 up to z1. 2 to 4.5 units long. tip=True: its last pixel or two are the owner's light."""
    p.prism(x, y, z0 - .2, .13, z1 - z0 + .2, "mast"); line(t, [(x, y, z0 + PZ*.6), (x, y, z1 - PZ*.4)], "night")
    if tip: p.prism(x, y, z1 - PZ, .14, PZ + .02, "glow" if t.owned else "mast"); line(t, [(x, y, z1 - PZ*.9), (x, y, z1 - .05)])
def bridge(p, t, a, b, w=.5, h=.45):
    """A thin deck between two stands: a line of snow over a line of black. a, b: 3D points inside the columns it joins, a little below their roofs."""
    p.beam(a, b, w, "deck", h); line(t, [(*a[:2], a[2] + h/2 - .1), (*b[:2], b[2] + h/2 - .1)], "snow", below="night")
def leaner(p, a, b, r=.95, m="leaner"):
    """A column that broke off and leans or lies: axis from a to b, snow along its back. r = .95 is one column. m: 'growth' for a fallen spire, which has a black side."""
    A, B = Vector(a), Vector(b); d = (B - A).normalized(); u = d.cross(Vector((0, 0, 1))).normalized(); v = u.cross(d)
    p.loft([[tuple(P + u*x + v*y) for x, y in ngon(6, r, rot=30)] for P in (A, B)], m, True, True)
def spire(p, x, y, h, r=.8, lean=(0, 0), m="growth"):
    """One wild column: slim, pointed, black and blue, with a white tip where the light falls. h: 2 to 9.5 units; r: half its width, .55 to 1 (.8 is four pixels);
    lean: how far the tip stands out from the foot, along x and y, at most a quarter of h. m: 'rime' has a pale right side. 22 triangles."""
    at = lambda z: (x + lean[0]*z/h, y + lean[1]*z/h); z = h - min(h*.6, r*2)
    p.loft([ring(ngon(6, r, *at(-.2)), -.2), ring(ngon(6, r*.92, *at(z)), z), ring(ngon(6, .02, *at(h)), h)], m)
def thicket(p, x, y, h, n=6, r=.8, seed=0, pale=.2):
    """A bundle of spires from one root, the way everything grows here: the tallest, h units high, in the middle, up to six lower ones close around it, each leaning
    outwards. It reaches 3 units from its middle. n: 1 to 7 spires; pale: share of the lower ones that are crusted with rime. Another seed, another bundle."""
    q = random.Random("%s %.1f %.1f" % (seed, x, y)); spire(p, x, y, h, r); first = q.randrange(6)
    for k in range(min(n, 7) - 1):
        a = pi/3*(k + first) + q.uniform(-.2, .2); u, v = cos(a), sin(a); g = h*q.uniform(.35, .8)
        spire(p, x + u*r*1.9, y + v*r*1.9, g, r*q.uniform(.8, 1.1), (u*g*.08, v*g*.08), "rime" if q.random() < pale else "growth")


# ================================================================ houses
def house(t, rows, seed, panes=(), cap=None, wide={}, light=None):
    """One block of columns, laid out as for city(). seed: another breath, so that the pipes of a wall differ, None for regular columns; wide: columns that are wider than normal by
    so many pixels. An empty place in it pushes back only the walls that look at it: a narrower column loses most of its white top. panes: X, Y, wall, heights; a row on most sides,
    because each of the six walls faces the viewer on some turn. cap: the column with the owner's roof; every second one of a row shows it as a clean box on all turns (X = -10, 0,
    10 ... or -7.5, 2.5, 12.5 ...). light: see fault()."""
    h = city(rows); r = random.Random(seed); b = {c: r.choice((-.5, 0, 0, .5)) if seed else 0 for c in h}; b.update({cell(*c): n for c, n in wide.items()})
    if cap: b.update({q: 0 for q in around(cell(*cap)) if q in b}); b[cell(*cap)] = .5
    s = Stand(t, h, fill={cell(*cap): "cap"} if cap else None, breath={c: n*PX for c, n in b.items()})
    for X, Y, wall, n in panes: s.slots(cell(X, Y), wall, n, .4)                                  # left of the middle: at its right end a wall may have a black edge
    if light: s.light([plan(*q) for q in light["front"]], deep=.3)
    above = getattr(t, "lines", []); t.lines = []; s.build(); lit = t.lines; t.lines = above      # what follows is drawn below the light
    tops(t, s); edges(t, s); t.lines += lit
    if light: fault(t, s, **light)
def tops(t, s):
    """The joints of a roof that draw() leaves out, as lines: all of them on turned tiles, those between two rows from far away. A roof always shows that it is made of columns."""
    for c, h in s.h.items():
        for k in (0, 1, 2):                                                      # walls 2 and 5, right and left, are seen on the four turned tiles only, not from the front, the back or above
            q = nb(c, k)
            if not h or s.h.get(q) != h or (c, k) in s.gap or c in s.fill or q in s.fill: continue
            o = s.outline(c); joint = [(*o[k], h + .05), (*o[(k+1) % 6], h + .05)]
            for w in (2, 5): line(t, joint, "glacier", only="near", wall=w)
            if k < 2: line(t, joint, "glacier", only="far")
def edges(t, s):
    """A black pixel at the outer corner of a house, on every wall that looks right on some turn: on snow and in blue shadow the house keeps its outline."""
    tall = {c: h for c, h in s.h.items() if h}; at = {c: np.array(s.comb.centre(c)) for c in tall}
    for k in range(6):
        for c, h in tall.items():
            foot, beside = s.h.get(nb(c, k), 0), s.h.get(nb(c, k+1), 0); right = DIRS[(k+1) % 6]
            if max(foot, beside) >= h or any(g >= h and right @ (at[q] - at[c]) > .5 for q, g in tall.items()): continue
            o = s.outline(c); u, v = Vector(o[k]), Vector(o[(k+1) % 6]); d = (u - v).normalized(); q = v + d*.5*PX/C30 + Vector((-d.y, d.x))*.03
            line(t, [(*q, h - .5*PZ), (*q, foot + .4*PZ)], "night", wall=k)
def fault(t, s, front, roof, top, back):
    """The light of the main house, `top` pixels high. front: from the foot of the wall over the roof, an open joint; roof: on to the mast, a line. back: where it goes down behind the mast, the
    direction in which that corner opens and the walls beside it on which it may show. Leaves t.foot, where the light that is in sight meets the snow: there the wires of the tile start."""
    z = level(top); foot, end = (s.path(plan(*q))[0][:2] for q in (front[0], roof[-1])); t.foot = t.foot_far = shown(*(end if 1 < t.rot < 5 else foot))
    line(t, s.path(*(plan(*q) for q in ((*front, *roof) if t.rot else roof)), z=z + .05))             # on a turned tile the open joint of the roof breaks into pieces: the line runs over it, too
    go = lambda q, a, d: (q[0] + d*cos(radians(a)), q[1] + d*sin(radians(a)))
    def up(p, v, only=None):
        """The light upright at a point beside the corner q, in the view whose black wall is v. If its foot lies a pixel below the middle row of the tile, where the wires run, it ends in them."""
        low = shown(*turned(*p, t.rot))[1]; low = low*(.774 if only == "far" else PZ) if 0 < low < 2 else 0           # the height that lifts its end by so many pixels, seen from far away or close up
        for a, b in ((*p, low), (*p, z)), ((*p, z), (*q, z + .05)): line(t, (a, b), only=only, wall=(v % 6, (v+1) % 6))
        if (v + t.rot) % 6 == 0: t.foot, t.foot_far = (old if only == other else shown(*p) for old, other in ((t.foot, "far"), (t.foot_far, "near")))
    for q, a, on in ((foot, -60, (0, 1)), (end, *back)):                         # both lie in a corner between two columns: wall k looks 30 degrees to the right of a, wall k + 1 to the left
        k = round(a/60) + 1
        if q is end and {k % 6, (k+1) % 6} & {*on}: up(go(q, a, .2), k)          # seen from the front, where the open joint of the first one shows by itself
        for v, w, d in ((k+1, k+1, -1), (k-1, k, 1)):                            # seen from the side one column covers the corner: the light moves half a pixel onto the wall w of the other one
            for only, px in (("far", 1/1.5), ("near", PX)) if w % 6 in on else (): up(go(go(q, a + 60*d, .5*px/C30), a - 30*d, .05), v, only)
    p = Part("Antenna"); mast(p, t, *end, z, level(top + 8), tip=True); p.done()
def masts(idx, G, t):
    """For the paint() of a tile with masts. A black mast is lost before black water or beside a black needle, and its lit tip hangs there as a loose dot. Between two black pixels the mast turns
    blue, beside a single one that pixel does."""
    if alone(t): return
    night, shade = colour("night"), colour("shade"); t.drawn = getattr(t, "drawn", t.lines); t.lines = []               # drawn: all lines as built, because near and far are two pictures of one scene
    for q in t.drawn:
        if q[1] != "night" or q[4]: t.lines.append(q); continue                  # of all black lines only masts, and the closed joints of nobody, are seen on every turn
        c, r, d = project([t.world(*p) for p in q[0]], G); x, (a, b) = math.floor(c[0] + .5), sorted(math.floor(v + .5) for v in r)
        for y in range(max(a, 0), min(b + 1, G.h)):
            f = min(1, max(0, (y - r[0])/(r[1] - r[0] or 1))); p = lerp(*q[0], f); far = lambda i: G.depth[y*G.w + x + i] - d[0] - (d[1] - d[0])*f
            lost = [i for i in (-1, 1) if 0 < x < G.w - 1 and idx[y, x+i] == night and G.tile[y*G.w + x + i] != t.index and min(far(0), far(i)) > -.4]
            if len(lost) == 1: idx[y, x + lost[0]] = shade
            t.lines.append(([p, p], "shade" if len(lost) == 2 else "night", *q[2:]))
def far_edge(idx, G, m):
    """For the paint() of a tile with houses. From far away draw() gives the edge of a roof on the snow the pale tone; here it stays blue, as it is close up, or low roofs melt into the ground."""
    if G.ppu >= 2: return
    own = lambda q: q.reshape(G.h, G.w); high = np.pad(m & own(G.L[:, 2] > 1.6), 1); beside = high[:-2, 1:-1] | high[2:, 1:-1] | high[1:-1, :-2] | high[1:-1, 2:]
    idx[beside & (idx == colour("glacier")) & own((G.L[:, 2] < .1) & G.sunny)] = colour("shade")


# ================================================================ the net of light
# From the capital a wire runs through the snow to every town and every field of its realm. It crosses a border only in the middle, the one place that two tiles share on all their turns.
# A wire lies on the ground, and one must see that. What runs straight up or down over open snow stands there like a pole or hangs like a cord; so a wire runs level, or as an even stair, 3 pixels
# down and about 3 across, and it goes straight down only in the joint of a wall. gates(t) says which borders the light crosses, wire() draws the way there. In this part "the picture" is a point
# in pixels right and down from the middle of the tile as it stands on the map.
MID = [shown(*map(float, d*APOTHEM)) for d in DIRS]                              # the middles of the borders in the picture: front left, front right, right, back right, back left, left
STEPS = dict(near=(2.5, 5.5, 8.5, 11.5), far=(2.95, 5.85, 8.75, 11.65))          # where the steps of a stair lie, up or down from the middle row: the same on every tile, so that it runs on over the
                                                                                 # borders. Far away a step is 2 pixels high, never one, or the wire would be two wide there
SIDES = {5, 4, 0}, {1, 2, 3}                                                     # the borders on the left and on the right
WILD = ("forest", "land", "sea")                                                 # what the net does not have to reach
NET = {}                                                                         # what net() found. This file is read again for every scene, so it starts empty
def alone(t):
    """Whether a tile is drawn without any neighbour."""
    return t.single or not any(t.near)
def spot(t, o):
    """The place of a tile on the map in halves of a tile, counted from tile o along the same axes as the cells of a Comb."""
    x, y = (t.x - o.x)/APOTHEM/C30, (t.y - o.y)/APOTHEM; return round(x), round(y - x/2)
def beyond(c, d): return c[0] + 2*NB[d % 6][0], c[1] + 2*NB[d % 6][1]            # the place behind border d of the picture
def mapped():
    """All tiles of the map. lab.py builds each tile as soon as it is placed; only the list that its _map() works through knows what will stand beside it."""
    f = sys._getframe()
    while f and f.f_code.co_name != "_map": f = f.f_back
    return [Tile(k if _have(k) else "land", v, float(p[0]), float(p[1]), rot, dict(a=S.hero, b=S.rival).get(o), single=False) for (k, v, o, rot), p in f.f_locals["cells"]] if f else S.tiles
def price(q, g):
    """What the wires of a tile cost if the light crosses the borders g of the picture: about their pixels, and more for what looks worse than another way."""
    if q.kind == "field":                                                        # short from the side, where its light begins, longer from behind. Over the front a wire would cut its rows: only where there is no other way
        return sum(abs(U - X) + abs(V - X/3) + 200*(V > 1) for U, V in (MID[d] for d in g) for X in [min(15, max(-21, U))])
    if q.kind == "capital": return sum((14, 30, 25, 40, 40, 25)[d] for d in g)   # best from the great fault to the front. At its sides a wire ends at the wall of the city, and behind it nobody sees it
    if q.kind in WILD: return 26*len(g)*(1 if q.owned else 1.25)                 # open land is a detour
    return 8*bool(g) + 55*len(g) - 30*len(g & SIDES[side(g)]) + 20*len(g & {3, 4})                    # a house has its light on one side; a wire from the other one ends at its wall
def side(g):
    """The side on which the wires of a house start at the foot of its light if they cross the borders g: 0 left, 1 right. It is the one with more of them; but what comes from behind on the left
    needs its foot there, or it ends at the mast."""
    return int(4 not in g and len(g & SIDES[1]) >= len(g & SIDES[0]))
def runs_on(q, r, d):
    """Whether light goes on over border d without a wire: from field to field along their pans, and from a field behind the capital into the city, whose cliff stands before it."""
    return q.kind == r.kind == "field" and d in (2, 5) or (q.kind, r.kind) == ("capital", "field") and d in (3, 4) or (q.kind, r.kind) == ("field", "capital") and d in (0, 1)
def net():
    """The net of every realm: the capital is joined with the nearest town or field of its owner, both with the next one, and so on, over own tiles and over open land that no other net uses. The
    nearest is the one that costs least, see price(). Leaves for each place: .gates, the borders that light crosses, counted as in MID, and .light, whose it is."""
    tiles = mapped(); at = {spot(q, tiles[0]): q for q in tiles}
    for c, q in at.items(): q.at, q.gates, q.light = c, set(), q.owner if q.owned else None
    for c in tiles:
        if c.kind != "capital" or not c.owned or c.gates: continue               # a second capital in a net that is laid
        mine = {c}; goals = {q for q in tiles if q.owned and q.owner == c.owner and q.kind not in WILD and q is not c}
        while goals:
            best, back, heap, end, n = {}, {}, [], None, iter(range(10**6))
            def leave(q, e, w):
                """On from tile q, which the way entered over border e, over all its other borders."""
                for d in set(range(6)) - q.gates - {e}:
                    r = at.get(beyond(q.at, d)); f = (d + 3) % 6
                    if not r or r in mine or r.kind in ("forest", "sea") or r.light != c.owner and (r.light or r.kind != "land"): continue
                    v = w if runs_on(q, r, d) else w + price(q, q.gates | {d, e} - {None}) - price(q, q.gates) + (price(r, {f}) if r in goals else 0)
                    if v < best.get((r, f), 1e9) - 1e-6: best[r, f] = v; back[r, f] = q, e, d; heapq.heappush(heap, (v, next(n), r, f))
            for q in tiles: leave(q, None, 0) if q in mine else None
            while heap and not end:
                w, _, r, f = heapq.heappop(heap)
                if r in goals: end = r, f
                elif w <= best[r, f]: leave(r, f, w)
            if not end: break                                                    # what is left lies behind the sea, a wood or another realm
            while end in back:
                (r, f), (q, e, d) = end, back[end]; mine.add(r); r.light = c.owner
                if not runs_on(q, r, d): q.gates.add(d); r.gates.add(f)
                end = q, e
            goals -= mine
    return at
def behind(t, k=None):
    """The tile behind wall k as the plan of the map knows it: .kind, .variant, .rot, .owned, .owner, .gates. None at the end of the map or beside a tile drawn alone. Without k the tile itself."""
    if t.single: return None
    if not NET: NET.update(net())
    c = spot(t, S.tiles[0]); return NET.get(c if k is None else beyond(c, k + t.rot))
def mate(t, k):
    """Whether behind wall k lies a tile of the same kind and the same owner: their walls and lights run on over the border."""
    q = behind(t, k); return bool(q) and (q.kind, q.owned, q.owner) == (t.kind, t.owned, t.owner)
def gates(t):
    """The walls of a tile, 0 to 5, that the light of its realm crosses. Open land with light on it takes the owner of the light. Drawn alone a house sends its light to the front right border."""
    if alone(t): return [] if t.kind in ("capital", "field", *WILD) else [1]
    q = behind(t)
    if q.gates and not t.owned: t.owned, t.owner = True, q.light
    return [(d - t.rot) % 6 for d in sorted(q.gates)]
def borders(t):
    """The same as borders of the picture, counted as in MID."""
    return {(k + t.rot) % 6 for k in gates(t)}
def gate(t, k):
    """The point of the picture where light crosses the border behind wall k. Both tiles draw the same pixel there and a little of the next one, so that their wires hold together on every map.
    At the end of the map it lies just before the edge."""
    U, V = MID[(k + t.rot) % 6]; e = .3 if t.near[k] else -.3; return (U + (e if U > 0 else -e), 0) if abs(V) < 1 else (U + .25, V + (e if V > 0 else -e))
def turn(t, n):
    """Turns a tile to n sixths, whatever the map says. Call it before all else in build(): all that is built after it stands on the turned tile."""
    t.near = [t.near[(k + n - t.rot) % 6] for k in range(6)]; t.rot, t.matrix = n, Matrix.Translation((t.x, t.y, 0)) @ Matrix.Rotation(radians(60*n), 4, "Z"); S.place = t.matrix.copy()
def facing(t, front):
    """Turns a house so that it shows the viewer its light, and the light falls down on the side of its wires: only there they can start at its foot. front: the borders to which its wires find a free
    way while it is not turned; for the others it is turned by one, the light at its right end, or by five, the light at its left end. What stands on the tile leaves that side open.
    Without a wire the turn that the map asks for picks one of the three."""
    g = borders(t); turn(t, (0, 1, 5)[t.rot % 3] if not g else 0 if g <= front else 1 if side(g) else 5)
def stair(X, U, V, rows):
    """Corners of an even stair from the column X of the picture to a gate at U, V in front or behind, with its steps on these rows. It begins with the drop to the first one."""
    s, n = 1 if V > 0 else -1, len(rows); return [(X + (U - X)*(i + j)/n, s*r) for i, r in enumerate(rows) for j in (0, 1)] + [(U, V)]
def wire(t, foot, wall):
    """The owner's light on the ground, one pixel wide: from the foot of a light to the middle of the border behind a wall, where the light of the next tile meets it. foot: right and down from the
    middle of the tile in pixels, as for plan(). To the front it goes in one stair. To the left, to the right and behind it runs along the middle row of the tile; from there a second wire
    branches off, 6 pixels or more beside the foot, so that no two wires part at one point like legs. Only the wires of one side start at the foot, see side(). One from the other side ends at
    the wall that it meets first, and so does every wire that finds a house in its way."""
    for only, q in ("near", foot), ("far", t.foot_far if foot == getattr(t, "foot", 0) else foot): trail(t, course(t, q, (wall + t.rot) % 6, *gate(t, wall), STEPS[only]), only=only)
def course(t, foot, d, U, V, steps):
    """The corners of a wire from a foot to border d of the picture, where it ends at U, V. steps: as in STEPS."""
    X, Y = shown(*turned(*plan(*foot), t.rot)); Y = 0 if 0 < Y < 2 else Y; g = borders(t); right = side(g); D = abs(U - X); level = [(X, Y), (X, 0)]
    rows = [r for r in (*(2*steps[0] - r for r in steps[2:0:-1]), *steps) if r > Y + 1.5]
    x = (4 if right else -4) if V < 0 else max(.5, X + 6) if right else min(.5, X - 6)               # where a stair leaves the middle row
    if not V: way = [*level, (U, 0)]
    elif V > 0 and g & SIDES[right] == {d} and D < 4.5*len(rows): way = [(X, Y), *stair(X, U, V, rows[-max(1, round(D/3)):])]
    else: way = [*level, (x, 0), *stair(x, U, V, steps)]
    clear = free(t, way)[1] > .15; out = clear.argmax()                           # out: where it has left the wall of the light
    if d in SIDES[right] and out < 16 and clear[out:].all(): return way
    for way in [(U, V), (U, V + 7*(V < 0) - 7*(V > 0)) if V else (U - 7*(U > 0) + 7*(U < 0), 0)], [*(stair(.5, U, V, steps)[::-1] if V else [(U, V)]), (.5, 0), (X, 0), (X, Y)]:       # straight on, or in steps, up to the first wall
        way, room = free(t, way); near = np.nonzero(room < .5)[0]
        if len(near): break
    else: return way
    i = near[0]
    while i + 1 < len(way) and 0 < room[i + 1] < room[i]: i += 1
    return way[:i + 2]
def free(t, pts):
    """A way as points a quarter of a pixel apart, and for each of them its distance in units from the houses of the tile, below 0 inside of one."""
    way = [lerp(p, q, i/n) for p, q in zip(pts, pts[1:]) for n in [max(1, math.ceil(4*math.dist(p, q)))] for i in range(n)] + pts[-1:]; P = np.array([turned(*plan(*q), -t.rot) for q in way]); room = np.full(len(P), 99.0)
    for s in getattr(t, "stands", ()):
        q = s.tops > 0
        if q.any(): room = np.minimum(room, (np.einsum("pcx,kx->pck", P[:, None] - s.cen[q], DIRS) - s.lim[q]).max(2).min(1))
    return way, room
def trail(t, pts, hide=1.2, only=None):
    """The owner's light through points of the picture: right, down, and the height in units if it does not lie on the ground. hide, only: as for line()."""
    line(t, [(*turned(*plan(X + .002, Y + .002), -t.rot), *(z or (.03,))) for X, Y, *z in pts], only=only, hide=hide)              # .002: what lies between two pixels falls on the same one at both ends
def crossing(t):
    """The wires of an empty tile: from border to border through its middle. Straight through is one stair."""
    ends = sorted((gate(t, k) for k in gates(t)), key=lambda q: q[1]); through = len(ends) == 2 and ends[0][1]*ends[1][1] < 0 and ends[0][0]*ends[1][0] < 0
    for only, steps in STEPS.items():
        for U, V in ends[:1] if through else ends:
            if through: way = [(U, V), *stair(U, *ends[1], [*(-r for r in steps[::-1]), 0, *steps])]
            else: way = [(.5, 0), *(stair(.5, U, V, steps) if V else [(U, V)])]
            trail(t, way, only=only)


# ================================================================ the ground
BUSY = ("capital", "town", "field", "forest", "sea", None)
GUST = (4.54, 9.71)
def gust(t, x, y):
    """How bare the wind keeps the ground at a point of the world, 0..1: above .66 lies clear ice."""
    X, Y = place(t, x, y); return noise2(X/14 + GUST[0], Y/14 + GUST[1], 5)*.72 + noise2(X/3.6, Y/3.6, 9)*.28
def base(t):
    """The ground of a land tile: a snow plain at z = 0 and the pipes of its sides down to t.depth. On bare land the wind sweeps plates of ice free, in fields that run on over
    the borders. They keep away from all that is built or grows, from the light in the snow, from the shore, and from the end of the map, where pale ice would look like a hole."""
    p = Part("Ground"); p.face(ring(ngon(6, TILE_R + .004), 0), "ice"); p.done(); sides(t)
    if t.kind != "land" or gates(t): return
    busy = (*BUSY, *(k for k in range(6) if t.near[k] == "land" and behind(t, k).gates))
    comb = PLATES.of(t); at = lru_cache(None)(lambda c: gust(t, *comb.centre(c))); here = {c: at(c) - .8*max(0, 1 - apart(t, *comb.centre(c), busy)/4) for c in comb.cells(t)}
    ice = [c for c, v in here.items() if v > .66 and sum(at(q) > .66 for q in around(c, 2)) > 4]                                              # never a plate or two alone
    ice = [c for c in ice if any(q in ice for q in around(c)[1:]) or not all(q in here for q in around(c))]
    beside = [c for c, v in here.items() if .56 < v <= .66 and any(at(comb.nb(c, k)) > .66 for k in range(6))]                                 # snow with a few open joints
    if ice: Stand(t, {c: 0 for c in ice + beside}, comb, {c: "clear" for c in ice}, breathe=0, joints="inner").build()
def sides(t):
    """The sides of a tile from t.top down to t.depth: basalt pipes of uneven width and length, 1.3 to 2.1 units wide, divided by grooves."""
    p = Part("Ground"); hx = ngon(6, TILE_R); low, high = t.top - t.depth, t.top; r = random.Random(4) if t.single else random.Random("%d %d" % (round(t.x), round(t.y)))
    for s in range(6):
        a, b = Vector(hx[s]), Vector(hx[(s+1) % 6]); d = (b - a)/TILE_R; inn = Vector((-d.y, d.x)); u = 0; pts, dep = [(0, 0)], []
        while u < TILE_R - 2.2:
            w, g, z = r.choice((1.3, 1.7, 1.7, 2.1)), r.choice((.9, .9, 1.3)), low + r.choice((-.9, -.45, 0, .45)); u += w; pts.append((u, 0)); dep.append(z)
            if u < TILE_R - 2.2: pts += [(u + g/2, g*C30), (u + g, 0)]; dep += [z + .3]*2; u += g
        pts.append((TILE_R, 0)); dep.append(low); P3 = [a + d*x + inn*y for x, y in pts]
        for P, Q, z in zip(P3, P3[1:], dep): p.face([(*P, z), (*Q, z), (*Q, high), (*P, high)], "cliff")
    p.done()


# ================================================================ the picture
def draw(idx, G):
    """Every colour of the picture. The renderer only tells what each pixel shows and where the sun falls; here each top and each wall gets one flat tone, and all
    lines get exactly one pixel. Leaves G.face, the number of the top under each pixel, and G.sunny, whether it is in light, for paint steps."""
    idx = settle(idx, G); A = State(); A.w, A.h, A.fine = G.w, G.h, G.ppu >= 2; A.out = idx.ravel().copy(); at = np.arange(G.w*G.h).reshape(G.h, G.w)
    A.pairs = (at[:, :-1].ravel(), at[:, 1:].ravel()), (at[:-1].ravel(), at[1:].ravel())                      # every pixel and its neighbour to the right, and below
    observe(A, G); number(A, G); tones(A, G); threads(A, G); tidy(A, G); halo(A, G, at); joints(A, G); rims(A, G); corners(A, G); skyline(A, G); steps(A, G); windows(A, G); G.face, G.sunny = A.F, A.sun
    return A.out.reshape(G.h, G.w)
def last(idx, G):
    """The lines, on top of everything."""
    k = max(1, round(G.ppu*PX))
    for t in S.tiles:
        eye = G.t[:2] @ np.array(t.matrix.to_3x3())[:2, :2]
        for pts, col, below, only, wall, hide in getattr(t, "lines", ()):
            if only == ("far" if G.ppu >= 2 else "near") or any(DIRS[w] @ eye < .1 for w in wall): continue
            c, r, d = project([t.world(*p) for p in pts], G)
            for i in range(len(pts) - 1):
                a, b, e, f = (int(math.floor(v + .5)) for v in (c[i], r[i], c[i+1], r[i+1])); m = max(abs(e - a), abs(f - b), 1)
                for j in range(m + 1):
                    x, y, q = math.floor(a + (e-a)*j/m + .5), math.floor(b + (f-b)*j/m + .5), d[i] + (d[i+1] - d[i])*j/m
                    for n, name in enumerate((col, below)):
                        for u, v in ((x + g, y + n*k + o) for g in range(k) for o in range(k)) if name else ():
                            if 0 <= u < G.w and 0 <= v < G.h and q < G.depth[v*G.w + u] + hide: idx[v, u] = colour(name); G.tile[v*G.w + u] = t.index     # the pixel now belongs to this tile and shows its owner
    return idx

def settle(idx, G):
    """Maps are traced again, moved by less than a pixel, so that the tiles stand on the pixels as they do when drawn alone."""
    if G.view != "map": return idx
    main = [t for t in S.tiles if t.kind == "capital"] or S.tiles; c, r, _ = project([t.world(0, 0, 0) for t in main], G)
    off = lambda v, want: float(np.angle(np.exp(2j*pi*(v - want)).mean())/(2*pi)); goal = G.target + (off(c, .5)*G.r - off(r, .08)*G.u)/G.ppu
    H = _trace(math.degrees(atan2(G.r[1], G.r[0])), math.degrees(math.asin(G.t[2])), G.w, G.ppu, goal, G.view, G.h); _light(H, S.look); idx = _compose(H, {**S.look, "post": None}, S.Lum)
    G.__dict__.update(H.__dict__); return idx
def observe(A, G):
    """What each pixel shows: a top, a wall, the ground, a light."""
    each = lambda f: np.array([f(m) for m in S.mlist]); rule = lambda key: each(lambda m: bool(TOPS.get(m.name, {}).get(key)))
    tone = lambda key: each(lambda m: [_idx(c) for c in (TOPS.get(m.name, {}).get(key) or "glacier shade").split()]); A.id = {m.name: m.id for m in S.mlist}
    A.of = lambda *names: G.hit & np.isin(G.mat, [A.id[x] for x in names]); A.ramp = each(lambda m: [m.ramp[round(i*(len(m.ramp) - 1)/3)] for i in range(4)]); A.shines = each(lambda m: m.emit is not None)
    A.rim_tone, A.joint_tone, A.z, A.nz = tone("rim"), tone("joint"), G.L[:, 2], G.N[:, 2]; A.right = G.N @ G.r > .1; A.up, A.wall = A.nz > .8, np.abs(A.nz) <= .3
    A.stone = G.hit & ~A.shines[G.mat]; q = A.of("seam"); A.mat = G.mat.copy(); A.mat[q] = np.where(A.z < .1, A.id["ice"], A.id["rock"])[q]
    A.has_rim, A.is_soft = rule("rim"), rule("soft"); A.trace = A.of("glow") & A.up & (A.z < .1)       # trace: light that runs through the ice
    A.loose = A.stone & rule("loose")[A.mat]; A.flat = A.up & (A.stone & ~A.loose | G.hit & A.has_rim[A.mat] | A.trace); A.show = A.flat & rule("joint")[A.mat]
def number(A, G):
    """Every top gets a number: the cell of its stand, the same from both sides of a border, or else its polygon."""
    poly, n = [], 0
    for o in S.parts: me = o.data; q = np.zeros(len(me.loop_triangles), int); me.loop_triangles.foreach_get("polygon_index", q); poly.append(q + n); n += len(me.polygons)
    A.F = np.where(G.hit, np.concatenate(poly)[G.tri], -1); known, A.red, keys, A.open = ~A.trace, [], {}, np.zeros(len(G.hit), bool)
    for t in S.tiles:
        eye = G.t[:2] @ np.array(t.matrix.to_3x3())[:2, :2]; mine = np.nonzero(A.flat & (G.tile == t.index))[0]; taken = np.zeros(len(G.hit), bool)
        for e, s in enumerate(getattr(t, "stands", ())):
            k = s.column(G.L[mine]); i, k = mine[k >= 0], k[k >= 0]; q = (np.abs(A.z[i] - s.z - s.tops[k]) < .1) | np.isin(G.obj[i], s.parts) & ~taken[i]; i, k = i[q], k[q]; known[i] = taken[i] = True
            num = np.array([keys.setdefault((s.comb.key, c) if s.comb.key else (t.index, e, c), n + len(keys)) for c in s.cells])
            behind = ((s.cen - s.heart) @ eye < .5) & (s.tops == 0) & (G.t[2] < .9) & bool(s.tops.any()); A.F[i] = num[k]; pan = lambda m: m and TOPS.get(m, {}).get("rim") and S.mats[m].emit is None
            across = abs(np.array(t.matrix.to_3x3())[:2, :2] @ s.comb.a @ G.r[:2])/math.hypot(*s.comb.a); ragged = s.comb.kind[0] != 2*s.comb.kind[1] and G.t[2] < .9 and across < .9       # COMB on a turned tile
            A.show[i] = (np.array([bool(s.joints) and not ragged and c in s.paved and not pan(s.fill.get(c)) for c in s.cells]) & ~behind)[k]; A.open[i] = s.joints == "inner"
            low = s.tops[k] == 0; A.mat[i[low]] = np.array([A.id[s.fill.get(c, "ice")] for c in s.cells])[k[low]]       # on the ground the cell decides, not the face that was hit
            who = dict(zip(s.cells, num)); A.red += [pair(who[c], who[s.comb.nb(c, k)]) for c, k in s.veins]
    A.count = n + len(keys); A.flat &= known; A.trace &= known; A.rimmed, A.soft = G.hit & A.has_rim[A.mat], G.hit & A.is_soft[A.mat]; A.roof = A.flat & ~A.soft & ~A.trace; A.ground = A.flat & ~A.roof
def pair(i, j): return np.minimum(i, j)*10000000 + np.maximum(i, j)
def share(F, q, of, n): return np.bincount(F[of], q[of], n)/np.maximum(np.bincount(F[of], minlength=n), 1)       # part of the pixels `of` where q holds, by number F
def tones(A, G):
    """One tone for each top and each wall. Cast shadows keep their shape on open ground, without single pixels and one-pixel teeth."""
    night, shade, glacier, snow = (colour(c) for c in ("night", "shade", "glacier", "snow")); ramp = A.ramp[A.mat]
    A.sun = (G.shadow > 0) & (G.ndl > .1)
    for q in (A.roof, A.loose & A.up): A.sun[q] = (share(A.F, A.sun, q, A.count) > .5)[A.F[q]]
    v = np.pad(((A.sun*2 - 1.0)*A.ground).reshape(A.h, A.w), 1); v = (v[:-2, 1:-1] + v[2:, 1:-1] + v[1:-1, :-2] + v[1:-1, 2:]).ravel(); A.sun = np.where(A.ground & (v >= 3), True, np.where(A.ground & (v <= -3), False, A.sun))
    q = A.stone & A.up; A.out[q] = np.where(A.sun, ramp[:, 3], ramp[:, 2])[q]; A.out[A.trace] = np.where(A.sun, snow, shade)[A.trace]
    q = A.stone & A.wall; A.out[q] = np.where(A.right, ramp[:, 1], ramp[:, 0])[q]; A.out[A.stone & (A.nz < -.3)] = night
    q = A.stone & (A.nz > .3) & ~A.up                                            # slopes are wholly in light if they look towards the sun and no shadow covers most of them
    if q.any():
        front = (G.t if G.t[2] < .99 else -G.u)*(1, 1, 0); towards = G.N @ (front/np.linalg.norm(front)*.743 + G.r*.669) > .5*np.sqrt(np.clip(1 - A.nz**2, 0, 1))
        A.out[q] = np.where(towards & (share(np.maximum(A.F, 0), G.shadow > 0, q, A.count) > .5)[A.F], ramp[:, 3], ramp[:, 2])[q]
    q = A.of("leaner"); A.out[q & (A.nz > .3) & (A.nz <= .9)] = snow; A.out[q & (A.nz > .9)] = glacier
    q = A.of("crack"); A.out[q] = np.where(A.right, night, shade)[q]; q = A.of("slot"); A.out[q] = np.where(A.right, shade, night)[q]
def threads(A, G):
    """The light between two columns is one pixel wide wherever its joint lands on the pixels: a second one goes back to the wall. From far away last() draws it."""
    q = (A.of("glow") & A.wall & parts(G, "Light")).reshape(A.h, A.w); n = np.cumsum(q, 1); first = q & ~np.pad(q, ((0, 0), (1, 0)))[:, :-1]
    q &= (n - np.maximum.accumulate(np.where(first, n - 1, 0), 1) > max(1, round(G.ppu*PX))) | (not A.fine); A.out[q.ravel()] = np.where(A.right, colour("shade"), colour("night"))[q.ravel()]
def take(A, G, y, x, v):
    """Pixels y, x take the colour of the ones above or below them, in the rows v. Never an owner's: his light would show in the snow and on the tiles of others. There they stay as they are.
    Only where the light itself turns, beyond a pixel and beside it on the same tile, the pixel between belongs to the line and closes it, as in the approved capital."""
    old, tile = (q.reshape(A.h, A.w) for q in (A.out.copy(), G.tile)); lit = lambda r, c: (old[r, c] >= len(S.names)) & (tile[r, c] == tile[y, x])
    A.out.reshape(A.h, A.w)[y, x] = np.where((old[v, x] < len(S.names)) | lit(v, x) & (lit(y, x - 1) | lit(y, (x + 1) % A.w)), old[v, x], old[y, x])
def tidy(A, G):
    """Single pixels of what grows or hangs, a tip behind another one, take the colour of the pixel below them."""
    c = np.pad(A.out.reshape(A.h, A.w), 1, mode="edge"); m = c[1:-1, 1:-1]; lone = (m != c[:-2, 1:-1]) & (m != c[2:, 1:-1]) & (m != c[1:-1, :-2]) & (m != c[1:-1, 2:])
    y, x = np.nonzero(lone & (A.loose & ~A.of("mast", "deck", "leaner", "cliff")).reshape(A.h, A.w)); take(A, G, y, x, np.minimum(y + 1, A.h - 1))
def halo(A, G, at):
    """The great fault lights the dark rock beside it, wider at its foot."""
    hot = A.of("fault", "core"); rock = A.of("rock", "cliff", "dark") & A.wall
    for step in (1, 2) if hot.any() else ():
        a, b = at[:, :-step].ravel(), at[:, step:].ravel()
        for i, j in ((a, b), (b, a)): A.out[j[hot[i] & rock[j] & ((step == 1) | (A.z[j] < level(9)))]] = colour("shade")
def joints(A, G):
    """One-pixel lines between tops of one height, and the edge of a higher top against white ground or a white roof below it. From far away only the edges of what
    stands more than 1.6 units above the rest."""
    snowy = A.out == colour("snow"); A.plain, A.edge = A.out.copy(), np.zeros(len(A.out), bool)
    for a, b in A.pairs:
        dz = G.P[a, 2] - G.P[b, 2]; both = A.flat[a] & A.flat[b]; same = both & (np.abs(dz) < .3) & (A.F[a] != A.F[b])
        if A.fine: q = same & (A.show[a] | A.show[b]) & (A.show[a] & A.show[b] | ~(A.open[a] | A.open[b])); m = np.where(snowy[b] | ~snowy[a], A.mat[b], A.mat[a]); A.out[b[q]] = A.joint_tone[m, np.where(A.sun[b], 0, 1)][q]
        A.out[b[same & np.isin(pair(A.F[a], A.F[b]), A.red)]] = colour("faction")
        for low, d in ((b, dz), (a, -dz)): q = both & (d >= (.3 if A.fine else 1.6)) & snowy[low]; A.edge[low[q]] = True; A.out[low[q]] = np.where((d > 1.6) & A.fine, colour("shade"), colour("glacier"))[q]
def rims(A, G):
    """Tops with a rim: the owner's roofs, pans. From far away the owner's colour fills its roofs, and pans share one line between two of them."""
    kind = np.full(A.count + 1, -1); q = A.rimmed & A.flat; kind[A.F[q]] = A.mat[q]; kind = np.where(A.roof | q, kind[A.F], -1); m = np.pad(np.where(kind >= 0, A.F, -1).reshape(A.h, A.w), 1, constant_values=-2); c = m[1:-1, 1:-1]
    beside = ((c == m[1:-1, :-2]) & (c == m[1:-1, 2:])).ravel(); inside = beside & ((c == m[:-2, 1:-1]) & (c == m[2:, 1:-1])).ravel(); q = np.nonzero(kind >= 0)[0]; m = kind[q]; dim = np.where(A.sun[q], 0, 1)
    small = np.bincount(A.F[q], inside[q], A.count + 1) < 4; inside[q] |= A.shines[m] & small[A.F[q]] & beside[q]      # a roof of the owner that shows little of itself does without its rim above and below
    A.out[q] = np.where(inside[q] | (not A.fine), np.where(A.shines[m], A.ramp[m, 0], A.ramp[m, 3 - dim]), A.rim_tone[m, dim])
    for a, b in A.pairs if not A.fine else ():
        i = b[(kind[a] >= 0) & (kind[b] >= 0) & (A.F[a] != A.F[b])]; i = i[~A.shines[kind[i]]]; A.out[i] = A.rim_tone[kind[i], np.where(A.sun[i], 0, 1)]
    for a, b in A.pairs if A.red else ():                                        # a vein between two pans
        A.out[b[(kind[b] >= 0) & A.flat[a] & A.flat[b] & (np.abs(G.P[a, 2] - G.P[b, 2]) < .3) & np.isin(pair(A.F[a], A.F[b]), A.red)]] = colour("faction")
def corners(A, G):
    """Hard-edged roofs: where the corner of one catches a single pixel of a row, that pixel goes to what lies beyond it."""
    m = np.pad(np.where(A.roof, A.F, -1).reshape(A.h, A.w), 1, constant_values=-2); c = m[1:-1, 1:-1]; nub = (c >= 0) & (c != m[1:-1, :-2]) & (c != m[1:-1, 2:]); nub[[0, -1]] = False
    y, x = np.nonzero(nub); above = c[y + 1, x] == c[y, x]; take(A, G, y, x, np.where(above, y - 1, y + 1))
    q = above & A.edge.reshape(A.h, A.w)[y - 1, x]; y, x = y[q] - 1, x[q]; A.out.reshape(A.h, A.w)[y, x] = A.plain.reshape(A.h, A.w)[y, x]        # ... and the line around it runs straight on
def skyline(A, G):
    """A top in the shade has the colour of the sky. One that stands in front of the sky turns blue, so that it does not look like a hole. Only the capital drawn alone
    stays as approved."""
    if len(S.tiles) == 1 and S.tiles[0].kind == "capital": return
    pale = A.up & G.hit & (A.out == colour("glacier")) & ~A.sun; n = np.zeros(A.count + 1, int)
    for a, b in A.pairs: n += np.bincount(A.F[a][pale[a] & ~G.hit[b]], minlength=len(n)) + np.bincount(A.F[b][pale[b] & ~G.hit[a]], minlength=len(n))
    A.out[pale & (n[A.F] > 1)] = colour("shade")
def steps(A, G):
    """From far away a step lower than 1.3 units would be a row of dots: it takes the colour of the top below it."""
    if A.fine: return
    out, wall, flat, z = (q.reshape(A.h, A.w) for q in (A.out, G.hit & A.wall & A.stone, A.flat, G.P[:, 2])); q = np.zeros_like(wall)
    q[1:-1] = wall[1:-1] & flat[:-2] & flat[2:] & (np.abs(z[:-2] - z[2:]) < 1.3); y, x = np.nonzero(q); out[y, x] = out[y + 1, x]
def windows(A, G):
    """Every window gets the same whole pixel, wherever its wall lands. From far away there are none."""
    out = A.out.reshape(A.h, A.w); n = max(1, round(G.ppu*PX))
    for o in S.parts if A.fine else ():
        me = o.data; own = [i for i, m in enumerate(me.materials) if m.name == "slot"]
        if not own: continue
        k = len(me.polygons); mi, C, N = np.zeros(k, int), np.zeros(k*3), np.zeros(k*3); me.polygons.foreach_get("material_index", mi); me.polygons.foreach_get("center", C); me.polygons.foreach_get("normal", N)
        i = np.isin(mi, own) & (N.reshape(-1, 3) @ G.t > .05); C, N = C.reshape(-1, 3)[i], N.reshape(-1, 3)[i]; c, r, d = project(C, G); tone = np.where(N @ G.r > .1, colour("night"), colour("snow"))
        for u in range(n):
            for v in range(n):
                x, y = np.floor(c + .5 + u - (n - 1)/2).astype(int), np.floor(r + .5 + v - (n - 1)/2).astype(int); q = (x >= 0) & (x < A.w) & (y >= 0) & (y < A.h); q[q] = d[q] < G.depth[y[q]*A.w + x[q]] + .2; out[y[q], x[q]] = tone[q]
