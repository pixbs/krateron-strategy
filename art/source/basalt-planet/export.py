# Turns the tiles of style 13 into kit.json, the data of the basalt planet in the browser: the capital and the towns. Fields and woods are built by the page. How to run it: README.md
#
# kit.json is {"models": {"capital": .., "town0": .., ..}}. A model stands in the frame of its tile, lengths are units:
#   faces   [material, id, flags, points]: flat, convex, counter-clockwise from outside. id numbers the tops of the columns, 0 is for walls and loose things; flag 1: this top shows its joints
#   lines   [colour, below, only, hide, flow, points, wall]: one pixel wide, for the rest see line() in style.py. wall, where there is one: x and y of the way the wall under the line looks,
#           so that it is not seen from the other side. flow 1: the owner's light, its points in the direction in which it flows: through the ice, up the cliff, over the roofs
#   panes   middle and normal of every window
#   houses  only in towns: the last id of every house, for the ids of its roofs follow each other
#   high    the highest point
# The columns of the kit stand apart where a light runs between them. Here they touch and the light is a line in the valley between them, so there is no gap to look through.
import json, math, os
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__)); SOURCE = os.path.dirname(HERE)
lab = {"__name__": "lab", "__file__": os.path.join(SOURCE, "lab.py")}
exec(compile(open(lab["__file__"], encoding="utf-8").read(), "lab.py", "exec"), lab)
S, Vector = lab["S"], lab["Vector"]; S.dir = os.path.join(SOURCE, "13") + "/"
UP, SUNK = .03, .1                                          # the light lies this much above what carries it; walls start this much below the ground

# ---------------------------------------------------------------- what the planet has in another way than the kit
# The capital has no paving and not the two low stubs behind it: from above both looked like bubbles. Before the cliff a kerb of pale lines runs instead, corners in pixels right and down from the middle.
KERB = [[(-22.5, 8.2), (-2.5, 8.2), (-2.5, 11.2), (19.5, 11.2)]] + [[(X, 5), (X, 8.2)] for X in (-17.5, -12.5)] + [[(X, 8), (X, 11.2)] for X in (0, 5, 10, 15)]
STUB = 3
# Upright lights on its outside for whoever comes from another side, each in a valley between two columns: the corner in pixels, and, where it is not the way the valley opens, from which side it is seen.
OUTER = [(-17.5, -1, -1, 0), (-15, -8), (10, -8), (10, -4, 1, 0)]
SOUTH = (.5, -math.sqrt(.75))                               # a town always stands as in the main picture, and its viewer always stands there: what looks away from him is left out
def seen(look): return look[0]*SOUTH[0] + look[1]*SOUTH[1] > -.5

def start():
    """The kit, freshly read, with the towns of town.py in this folder. Every Stand remembers the ways of its lights and which columns it leaves to others; it makes no gaps and no lines, both come from here."""
    lab["_start"](); S.mods["town"] = lab["_load"](os.path.join(HERE, "town.py"), S.style); city = S.mods["capital"] = lab["_load"](S.dir + "capital.py", S.style)
    city["CITY"] = {Y: {X: n for X, n in row.items() if n > STUB} for Y, row in city["CITY"].items()}
    Stand, line, plan = S.style["Stand"], S.style["line"], S.style["plan"]; light, vein, build = Stand.light, Stand.vein, Stand.build

    def new_light(s, points, z0=0, *a, **k): s.__dict__.setdefault("ways", []).append((s.way(points), z0)); light(s, points, z0, *a, **k); s.gap.clear()
    def new_vein(s, points): s.__dict__.setdefault("creeks", []).append(s.way(points)); vein(s, points)
    def new_build(s, skip=()):
        s.skip = set(skip); n = len(getattr(s.t, "lines", [])); build(s, skip); s.t.lines = getattr(s.t, "lines", [])[:n]
        for way in KERB if s.t.kind == "capital" else (): line(s.t, [(*plan(X, Y), .03) for X, Y in way], "glacier", only="near")
        return s
    Stand.light, Stand.vein, Stand.build = new_light, new_vein, new_build


# ---------------------------------------------------------------- small helpers
def number(v): v = round(float(v), 3); return int(v) if v == int(v) else v
def flat(points): return [number(v) for p in points for v in p]
def near(a, b, d=.02): return math.dist(a, b) < d
def loose(m): return bool(S.style["TOPS"].get(m, {}).get("loose")) or m in ("leaner", "deck", "mast")
def shines(m): return S.mats[m].emit is not None
def middle(pts): return tuple(sum(p[k] for p in pts)/len(pts) for k in range(3))
def normal(pts):                                            # its length is twice the area
    n = Vector((0, 0, 0))
    for a, b in zip(pts, pts[1:] + pts[:1]): n += Vector(((a[1] - b[1])*(a[2] + b[2]), (a[2] - b[2])*(a[0] + b[0]), (a[0] - b[0])*(a[1] + b[1])))
    return n
def counter():
    """Numbers for tops, one for each column of each Stand; without a column always a new one."""
    seen, n = {}, [0]
    def ids(s=None, c=None):
        key = (id(s), c) if s else None
        if key not in seen or not s: n[0] += 1; seen[key] = n[0]
        return seen[key]
    return ids


# ---------------------------------------------------------------- columns
def columns(s, ids):
    """Tops and walls of one Stand. A wall that stands against another column shows only what rises above it."""
    on_tile = S.style["on_tile"]; faces = []
    for c, h in s.h.items():
        whole = c in s.inside; o = s.outline(c); o = o if whole else on_tile(o)
        if not h or len(o) < 3 or c in s.skip: continue
        z = s.z + h; faces.append((s.fill.get(c) or s.stone, ids(s, c), int(c in s.paved), [(*p, z) for p in o]))
        for k in range(len(o)):
            a, b, foot = o[k], o[(k + 1) % len(o)], s.z - SUNK
            if near(a, b, 1e-3): continue
            n = s.comb.nb(c, k) if whole else None
            if n in s.inside and n not in s.skip and s.h.get(n, 0):
                q = s.outline(n)
                if near(a, q[(k + 4) % 6]) and near(b, q[(k + 3) % 6]): foot = s.z + s.h[n] - .05
            if foot + .06 < z: faces.append((s.stone, 0, 0, [(*a, foot), (*b, foot), (*b, z), (*a, z)]))
    return faces


# ---------------------------------------------------------------- the owner's light on the capital
def lava(s):
    """The ways of the light over one Stand. A vein comes from its outer end; where it meets the foot of a light the two are one line."""
    pos = lambda v: s.net[0][v]; high = lambda cells: sorted((s.h.get(c, 0) for c in cells), reverse=True); creeks, lights, lines = [], [], []
    for way in getattr(s, "creeks", ()): creeks.append([way[::-1], [(*pos(v), s.z + UP) for v in way[::-1]]])
    for way, z0 in getattr(s, "ways", ()):
        tops = [high(a & b)[1] for a, b in zip(way, way[1:])]; pts = []                        # the light fills a joint up to the lower of its two columns
        for i, v in enumerate(way):
            x = pos(v); before, after = tops[i - 1] if i else None, tops[i] if i < len(tops) else None
            third = max(s.h.get(c, 0) for c in v - (way[1] if not i else way[-2])) if i in (0, len(way) - 1) else 0      # what stands before the end of the joint
            if before is None: before = min(after, max(z0, third))
            if after is None: after = min(before, max(z0, third))
            for z in (before, after):
                if not pts or not near(pts[-1], (*x, s.z + z + UP)): pts.append((*x, s.z + z + UP))
        lights.append([way, pts, z0])
    for way, pts, z0 in lights:
        creek = next((q for q in creeks if q[0][-1] == way[0]), None)
        if creek: creeks.remove(creek); pts = creek[1] + pts[near(pts[0], creek[1][-1], .05):]
        lines.append(("faction", None, None, .4, 1, pts))
        if z0: x = pos(way[0]); lines.append(("night", None, "near", .4, 0, [(*x, s.z + UP), (*x, s.z + z0)]))         # below the light the joint is an open, dark slit
    return lines + [("faction", None, None, .4, 1, pts) for _, pts in creeks]

def outer(s):
    out = []
    for X, Y, *side in OUTER:
        plan = S.style["plan"]; q = plan(X, Y); s.way([q]); v = min(s.net[0], key=lambda k: math.dist(s.net[0][k], q)); low, *pair = sorted(v, key=lambda c: s.h.get(c, 0)); x, z = s.net[0][v], min(s.h.get(c, 0) for c in pair)
        d = np.array(plan(*side)) if side else np.array(s.comb.centre(low)) - x; out.append(("faction", None, "near", .9, 1, [(*x, s.z + s.h.get(low, 0) + UP), (*x, s.z + z)], [number(k) for k in d/np.linalg.norm(d)]))
    return out


# ---------------------------------------------------------------- everything else
def shells(o, t):
    """The polygons of a part in the frame of its tile, as groups that hang together. A group that is inside out is turned."""
    inv = t.matrix.inverted(); me = o.data; V = [tuple(inv @ v.co) for v in me.vertices]; root = list(range(len(V))); groups = {}
    def find(i):
        while root[i] != i: root[i] = root[root[i]]; i = root[i]
        return i
    for p in me.polygons:
        for i in p.vertices[1:]: root[find(i)] = find(p.vertices[0])
    for p in me.polygons: groups.setdefault(find(p.vertices[0]), []).append((me.materials[p.material_index].name, [V[i] for i in p.vertices]))
    for g in groups.values():
        mid = Vector(middle([middle(p) for _, p in g])); out = sum((Vector(middle(p)) - mid) @ normal(p) for _, p in g)
        yield [(m, p[::-1]) for m, p in g] if out < -1e-6 else g

def take(t, ids):
    """Faces, lines and windows of one tile, in its own frame."""
    own = {i for s in t.stands for i in s.parts}; faces, lines, panes = [], [], []; DIRS = S.style["DIRS"]
    for i, o in enumerate(S.parts):
        if S.part_tile[i] != t.index or S.part_names[i] == "Ground": continue
        for group in shells(o, t):
            for m, p in group:
                if m == "slot": panes.append((*middle(p), *normal(p).normalized())); continue
                if i in own: continue
                x = middle(p); num = flag = 0
                if normal(p).normalized().z > .8:
                    if any(s.h[c] - .1 > x[2] - s.z > .1 and max(DIRS @ (np.array(x[:2]) - s.comb.centre(c)) - s.dist[c]) < 0 for s in t.stands for c in s.skip): continue     # inside a column
                    if not loose(m) and not shines(m):      # a top: that of a column which somebody else built, or one of its own
                        num = ids(); flag = int(bool(S.style["TOPS"].get(m, {}).get("joint")))
                        for s in t.stands:
                            k = s.column(np.array([x]))[0]
                            if k >= 0 and s.cells[k] in s.skip and abs(x[2] - s.z - s.tops[k]) < .1: num, flag = ids(s, s.cells[k]), int(s.cells[k] in s.paved)
                    elif m == "leaner" and normal(p).normalized().z > .9: m = "stump"           # the broken end of the pillar is pale
                faces.append((m, num, flag, p))
    for s in t.stands: faces += columns(s, ids); lines += lava(s) if t.kind == "capital" else []
    for pts, col, below, only, walls, hide in getattr(t, "lines", ()):
        assert len(walls) < 2; lines.append((col, below, only, hide, 0, pts, *(DIRS[k] for k in walls)))
    return faces, [(*q[:3], .9 if q[4] else q[3], *q[4:]) for q in lines if max(p[2] for p in q[5]) > 0], panes


# ---------------------------------------------------------------- the file
def rows(items): return "[\n" + ",\n".join(json.dumps(q, separators=(",", ":")) for q in items) + "\n]"
def model(kind, v):
    start(); t = lab["_put"](kind, v); ids = counter(); faces, lines, panes = take(t, ids); houses = ""
    if kind == "town":
        lines = [q for q in lines if len(q) < 7 or seen(q[6])] + t.lights; panes = [q for q in panes if seen(q[3:])]; houses = ',\n"houses": ' + json.dumps([max(ids(s, c) for c in s.h if s.h[c]) for s in t.stands])
    else: lines += outer(t.stands[0])
    high = max(p[2] for *_, pts in faces for p in pts); print("%-9s %4d faces %4d triangles %3d lines %3d windows  %5.2f high" % ("town%d" % v if kind == "town" else kind, len(faces), sum(len(pts) - 2 for *_, pts in faces), len(lines), len(panes), high))
    return '{"faces": %s,\n"lines": %s,\n"panes": %s%s,\n"high": %s}' % (rows([m, n, f, flat(p)] for m, n, f, p in faces), rows([*q[:5], flat(q[5]), *([number(v) for v in d] for d in q[6:])] for q in lines), rows([number(v) for v in p] for p in panes), houses, number(high))

def write_kit():
    start(); towns = S.mods["town"]["VARIANTS"]; models = ['"capital": ' + model("capital", 0)] + ['"town%d": %s' % (v, model("town", v)) for v in range(towns)]
    path = os.path.join(HERE, "kit.json")
    with open(path + ".new", "w", newline="\n") as f: f.write('{"models": {\n%s\n}}\n' % ",\n".join(models))
    os.replace(path + ".new", path); print("kit.json", os.path.getsize(path), "bytes,", len(models), "models", flush=True)


if __name__ == "__main__": write_kit()
