# lab.py: model hex tiles in one style, draw them alone or as a map in strict-palette pixel art. Background Blender; see BRIEF.md.
import bpy, bmesh, math, random, json, os, sys, time, struct, zlib
import numpy as np
from math import sin, cos, pi, radians, sqrt, hypot, atan2
from mathutils import Vector, Matrix
from mathutils.bvhtree import BVHTree

TILE_R = 11.28                      # hex circumradius, vertices at 0, 60, 120 ... degrees, flat edges at front and back
APOTHEM = TILE_R * sqrt(3) / 2      # 9.77
FRAME = 30.0                        # units across the hero picture
EDGE_ANGLES = (-90, -30, 30, 90, 150, 210)   # outward directions of the six tile edges, front first


class State: pass
S = State()


def _srgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
def _lin(c): c /= 255; return c / 12.92 if c <= .04045 else ((c + .055) / 1.055) ** 2.4
def _oklab_L(h):
    r, g, b = (_lin(c) for c in _srgb(h))
    l, m, s = (.4122214708*r + .5363325363*g + .0514459929*b, .2119034982*r + .6806995451*g + .1073969566*b, .0883024619*r + .2817188376*g + .6299787005*b)
    return .2104542553*l**(1/3) + .7936177850*m**(1/3) - .0040720468*s**(1/3)


# ---------------------------------------------------------------- setup and materials
def setup(name, grid, palette, factions, bg, seed=1):
    """palette: dict name -> '#rrggbb', exactly 8, 12, 16 or 24 entries.
    factions: dict with red, yellow, green, blue -> 'shade bright' (two palette names each)."""
    assert grid in (16, 24, 32), "grid must be 16, 24 or 32"
    assert 4 <= len(palette) <= 24, "palette may have up to 24 colours, not %d" % len(palette)
    assert len(set(v.lower() for v in palette.values())) == len(palette), "palette has a repeated colour"
    assert set(factions) == {"red", "yellow", "green", "blue"}, "factions needs red, yellow, green, blue"
    S.name, S.grid, S.wp, S.pal, S.names = name, grid, 24 / grid, dict(palette), list(palette)
    S.fac = {k: v.split() for k, v in factions.items()}
    for k, v in S.fac.items(): assert len(v) == 2 and all(c in palette for c in v), "faction %s needs two palette names" % k
    S.bg = bg.split() if isinstance(bg, str) else list(bg); [_idx(b) for b in S.bg]
    S.mats, S.parts, S.part_names, S.part_tile, S.tiles, S.cur, S.place = {}, [], [], [], [], -1, Matrix.Identity(4)
    random.seed(seed); np.random.seed(seed)
    for o in list(bpy.data.objects): bpy.data.objects.remove(o, do_unlink=True)
    for c in list(bpy.data.collections): bpy.data.collections.remove(c)
    S.col = bpy.data.collections.new(name); bpy.context.scene.collection.children.link(S.col)
    return S.wp


def _idx(n):
    if n == "faction0": return len(S.names)
    if n == "faction": return len(S.names) + 1
    assert n in S.pal, "colour %r is not in the palette %s" % (n, S.names)
    return S.names.index(n)


def colour(n):
    """Index of a palette colour, for a post function."""
    return _idx(n)


def mat(name, ramp=None, bias=0.0, gloss=0.0, emit=None, power=1.0, spill=None, alpha=1.0, glass=0.0, mirror=False):
    """ramp: palette names dark to bright, e.g. 'ink steel alloy'; 'faction0' and 'faction' are the owner's shade and bright.
    emit: unlit colour; it also lights its surroundings with the ramp `spill` (dark to bright), as strongly as `power`.
    bias: shifts brightness, -1..1. gloss: sun highlight 0..1. alpha < 1: stippled see-through. glass 0..1: clear, seen at
    grazing angles; higher is more visible. mirror: shows what it reflects, one step darker."""
    if name in S.mats:                                       # the same material may be asked for twice
        assert S.mats[name].spec == (ramp, bias, gloss, emit, power, spill, alpha, glass, mirror), "material %r is already defined differently; choose another name" % name
        return name
    m = State(); m.spec = (ramp, bias, gloss, emit, power, spill, alpha, glass, mirror); m.name, m.bias, m.gloss, m.power, m.alpha, m.glass, m.mirror = name, bias, gloss, power, alpha, glass, mirror
    m.emit = _idx(emit) if emit else None
    m.ramp = [_idx(c) for c in (ramp or emit).split()]
    m.spill = [_idx(c) for c in (spill or emit or ramp).split()]
    m.id = len(S.mats); S.mats[name] = m
    return name


# ---------------------------------------------------------------- geometry
def ngon(n, r, x=0, y=0, rot=0):
    """Regular polygon as [(x, y)], counter-clockwise. rot in degrees; ngon(6, r) has the tile's own orientation."""
    return [(x + r*cos(radians(rot) + 2*pi*i/n), y + r*sin(radians(rot) + 2*pi*i/n)) for i in range(n)]
def rect(w, d, x=0, y=0, rot=0):
    c, s = cos(radians(rot)), sin(radians(rot))
    return [(x + a*c - b*s, y + a*s + b*c) for a, b in ((-w/2, -d/2), (w/2, -d/2), (w/2, d/2), (-w/2, d/2))]
def hexplan(d, x=0, y=0):
    """Hexagon with walls parallel to the tile edges; d is one distance or six (front, front-right, back-right, back, back-left, front-left)."""
    d = [d]*6 if isinstance(d, (int, float)) else d; out = []
    for i in range(6):
        a, b = radians(EDGE_ANGLES[i-1]), radians(EDGE_ANGLES[i]); det = cos(a)*sin(b) - sin(a)*cos(b); p, q = d[i-1], d[i]
        out.append((x + (p*sin(b) - sin(a)*q)/det, y + (cos(a)*q - p*cos(b))/det))
    return out
def inset(poly, t):
    """Moves every side of a convex counter-clockwise polygon inwards by t (outwards if negative)."""
    n, out = len(poly), []
    for i in range(n):
        (x0, y0), (x1, y1), (x2, y2) = poly[i-1][:2], poly[i][:2], poly[(i+1) % n][:2]
        ax, ay, bx, by = x1-x0, y1-y0, x2-x1, y2-y1; la, lb = hypot(ax, ay) or 1, hypot(bx, by) or 1
        n1, n2 = (ay/la, -ax/la), (by/lb, -bx/lb); det = n1[0]*n2[1] - n1[1]*n2[0]
        p, q = n1[0]*x1 + n1[1]*y1 - t, n2[0]*x1 + n2[1]*y1 - t
        out.append((x1 - n1[0]*t, y1 - n1[1]*t) if abs(det) < 1e-6 else ((p*n2[1] - n1[1]*q)/det, (n1[0]*q - p*n2[0])/det))
    return out
def ring(poly, z): return [(p[0], p[1], z) for p in poly]
def lerp(a, b, t): return tuple(p + (q - p)*t for p, q in zip(a, b))


class _Move:
    def __init__(s, part, m): s.p, s.m = part, m
    def __enter__(s): s.old = s.p.M; s.p.M = s.p.M @ s.m; return s.p
    def __exit__(s, *a): s.p.M = s.old


class Part:
    """A named mesh. Add shapes, then call done()."""
    def __init__(s, name): s.name, s.f, s.M = name, [], S.place.copy()
    def move(s, x=0, y=0, z=0, rot=0, tilt=0, axis="X", scale=1):
        """with p.move(x, y, z, rot=30): ... everything inside is placed, turned about Z (degrees), then tilted about its own axis."""
        return _Move(s, Matrix.Translation((x, y, z)) @ Matrix.Rotation(radians(rot), 4, "Z") @ Matrix.Rotation(radians(tilt), 4, axis) @ Matrix.Scale(scale, 4))
    def face(s, pts, m):
        assert m in S.mats, "material %r is not defined" % m
        s.f.append(([tuple(s.M @ Vector(p)) for p in pts], m))
    def loft(s, rings, m, top=True, bottom=False, closed=True):
        """Skin over equal-length outlines, lowest first. m, top, bottom: material name; m may be f(ring, side)."""
        n = len(rings[0])
        for k in range(len(rings) - 1):
            a, b = rings[k], rings[k+1]
            for i in range(n if closed else n - 1):
                j = (i+1) % n; q = [a[i], a[j], b[j], b[i]]; mm = m(k, i) if callable(m) else m
                if mm: s.face([p for t, p in enumerate(q) if t == 0 or (Vector(p) - Vector(q[t-1])).length > 1e-6], mm)
        mm = m(0, 0) if callable(m) else m
        if top: s.face(rings[-1], mm if top is True else top)
        if bottom: s.face(rings[0][::-1], mm if bottom is True else bottom)
    def extrude(s, poly, z0, z1, m, top=True, shrink=0, scale=1, steps=1, twist=0, shift=(0, 0)):
        """Raises an outline from z0 to z1. shrink insets the top in units (convex outlines), scale resizes it, twist turns it."""
        cx, cy = sum(p[0] for p in poly)/len(poly), sum(p[1] for p in poly)/len(poly); rings = []
        for k in range(steps + 1):
            t = k/steps; q = inset(poly, shrink*t) if shrink else poly; f = 1 + (scale - 1)*t; a = radians(twist*t)
            rings.append([(cx + shift[0]*t + ((x-cx)*cos(a) - (y-cy)*sin(a))*f, cy + shift[1]*t + ((x-cx)*sin(a) + (y-cy)*cos(a))*f, z0 + (z1-z0)*t) for x, y in q])
        s.loft(rings, m, top); return rings[-1]
    def box(s, x, y, z, w, d, h, m, top=True, rot=0, shrink=0):
        """Box standing on z, centred on x, y."""
        return s.extrude(rect(w, d, x, y, rot), z, z + h, m, top, shrink)
    def prism(s, x, y, z, r, h, m, n=6, r2=None, top=True, rot=0):
        """Upright n-sided column; r2 is the top radius."""
        s.loft([ring(ngon(n, r, x, y, rot), z), ring(ngon(n, r if r2 is None else max(r2, 1e-3), x, y, rot), z + h)], m, top)
    def lathe(s, x, y, profile, m, n=16, top=False, rot=0):
        """Turns [(radius, z), ...] about the vertical through x, y. m may be f(ring, side)."""
        s.loft([ring(ngon(n, max(r, 1e-3), x, y, rot), z) for r, z in profile], m, top)
    def tube(s, path, r, m, n=6, caps=True):
        """Pipe along 3D points; r is one radius or one per point."""
        P = [Vector(p) for p in path]; rs = [r]*len(P) if isinstance(r, (int, float)) else r; rings, ref = [], None
        for i, p in enumerate(P):
            d = (P[min(i+1, len(P)-1)] - P[max(i-1, 0)]).normalized()
            if ref is None: ref = Vector((0, 0, 1)) if abs(d.z) < .9 else Vector((1, 0, 0))
            u = d.cross(ref).normalized(); v = u.cross(d); ref = v
            rings.append([tuple(p + (u*cos(2*pi*k/n + pi/n) + v*sin(2*pi*k/n + pi/n))*rs[i]*1.0) for k in range(n)][::-1])
        s.loft(rings, m, caps, caps)
    def beam(s, a, b, w, m, h=None):
        """Straight square strut from a to b."""
        A, B = Vector(a), Vector(b); d = (B - A).normalized(); ref = Vector((0, 0, 1)) if abs(d.z) < .95 else Vector((1, 0, 0))
        u = d.cross(ref).normalized()*w/2; v = u.cross(d).normalized()*(h or w)/2
        q = lambda p: [tuple(p + u*i + v*j) for i, j in ((-1, -1), (-1, 1), (1, 1), (1, -1))]
        s.loft([q(A), q(B)], m, True, True)
    def truss(s, a, b, w, m, bays=None, t=None, sides=4):
        """Lattice girder or mast from a to b: chords, rungs and diagonals."""
        A, B = Vector(a), Vector(b); L = (B - A).length; d = (B - A).normalized(); t = t or S.wp*.3; bays = bays or max(1, round(L/w))
        ref = Vector((0, 0, 1)) if abs(d.z) < .95 else Vector((1, 0, 0)); u = d.cross(ref).normalized(); v = u.cross(d)
        off = [(u*cos(2*pi*k/sides + pi/sides) + v*sin(2*pi*k/sides + pi/sides))*w/2*1.2 for k in range(sides)]
        for k in range(sides):
            s.beam(A + off[k], B + off[k], t, m)
            for i in range(bays + 1):
                p = A + d*L*i/bays; s.beam(p + off[k], p + off[(k+1) % sides], t*.8, m)
                if i < bays: e = (k + i) % 2; s.beam(p + off[(k+e) % sides], p + d*L/bays + off[(k+1-e) % sides], t*.8, m)
    def sphere(s, x, y, z, r, m, n=16, lo=-90, hi=90, sz=1):
        """Sphere or a band of it between the latitudes lo and hi."""
        k = max(3, n//2); s.lathe(x, y, [(r*cos(radians(lo + (hi-lo)*i/k)), z + sz*r*sin(radians(lo + (hi-lo)*i/k))) for i in range(k+1)], m, n)
    def torus(s, x, y, z, R, r, m, n=32, k=8, tilt=0, rot=0, arc=360, start=0):
        """Ring lying flat; tilt 90 stands it up, rot turns it about Z. m may be f(ring, side)."""
        with s.move(x, y, z, rot, tilt):
            N = max(3, round(n*arc/360)); rings = []
            for i in range(N + 1):
                a = radians(start + arc*i/N); rings.append([((R + r*cos(2*pi*j/k + pi/k))*cos(a), (R + r*cos(2*pi*j/k + pi/k))*sin(a), r*sin(2*pi*j/k + pi/k)) for j in range(k)][::-1])
            s.loft(rings, m, arc < 360, arc < 360)
    def dish(s, x, y, z, r, inside, outside, rim=None, az=-60, el=50, depth=.28, n=16, feed=None, back=True):
        """Parabolic antenna whose bowl bottom sits at x, y, z, looking to azimuth az and elevation el."""
        with s.move(x, y, z, az, 90 - el, "Y"):
            pr = [(r*t, r*depth*2*t*t) for t in (0, .35, .7, 1)]; s.lathe(0, 0, pr, inside, n)
            if back: s.lathe(0, 0, [(q, h - .12*r) for q, h in pr], outside, n)
            h = r*depth*2; s.lathe(0, 0, [(r, h), (r*1.06, h - .06*r), (r, h - .12*r)], rim or outside, n)
            if feed:
                f = r*.95; [s.beam((r*.8*cos(k*2*pi/3), r*.8*sin(k*2*pi/3), h*.66), (0, 0, f), max(.1, S.wp*.16), feed) for k in range(3)]
                s.prism(0, 0, f - .12*r, .14*r, .26*r, feed)
    def windows(s, a, b, h, cols, rows, lit, dark=None, w=.6, t=.5, chance=1.0, margin=(.1, .1), up=None, lift=.04, seed=None):
        """Rows of small panes on the wall whose bottom edge runs a -> b (left to right seen from outside). h: wall height, or
        `up`, a vector from the bottom to the top edge for a sloping wall. w, t: share of each cell that is glass. lit may be a list."""
        A, B = Vector(a), Vector(b); U = Vector(up) if up else Vector((0, 0, h)); n = (B - A).cross(U).normalized()*lift
        r = random.Random(seed if seed is not None else round(A.x*97 + A.y*31 + A.z*7 + B.x*13)); lits = [lit] if isinstance(lit, str) else list(lit)
        for i in range(cols):
            for j in range(rows):
                m = r.choice(lits) if r.random() < chance else dark
                if not m: continue
                u0 = margin[0] + (1 - 2*margin[0])*(i + .5 - w/2)/cols; u1 = u0 + (1 - 2*margin[0])*w/cols
                v0 = margin[1] + (1 - 2*margin[1])*(j + .5 - t/2)/rows; v1 = v0 + (1 - 2*margin[1])*t/rows
                s.face([A + (B-A)*p + U*q + n for p, q in ((u0, v0), (u1, v0), (u1, v1), (u0, v1))], m)
    def voxels(s, cells, x=0, y=0, z=0, size=None):
        """cells: dict (i, j, k) -> material. Only outside faces are built. size defaults to one world pixel."""
        q = size or S.wp; dirs = {(1,0,0): ((1,0,0),(1,1,0),(1,1,1),(1,0,1)), (-1,0,0): ((0,1,0),(0,0,0),(0,0,1),(0,1,1)), (0,1,0): ((1,1,0),(0,1,0),(0,1,1),(1,1,1)),
            (0,-1,0): ((0,0,0),(1,0,0),(1,0,1),(0,0,1)), (0,0,1): ((0,0,1),(1,0,1),(1,1,1),(0,1,1)), (0,0,-1): ((0,1,0),(1,1,0),(1,0,0),(0,0,0))}
        for (i, j, k), m in cells.items():
            for d, c in dirs.items():
                if (i+d[0], j+d[1], k+d[2]) not in cells: s.face([(x + (i+a)*q, y + (j+b)*q, z + (k+e)*q) for a, b, e in c], m)
    def adopt(s, obj, m):
        """Takes over any Blender mesh object (bevels, booleans ...) with its modifiers applied; m may be f(polygon)."""
        dg = bpy.context.evaluated_depsgraph_get(); e = obj.evaluated_get(dg); me = e.to_mesh()
        for p in me.polygons: s.face([e.matrix_world @ me.vertices[i].co for i in p.vertices], m(p) if callable(m) else m)
        e.to_mesh_clear(); bpy.data.objects.remove(obj, do_unlink=True)
    def done(s):
        v, f, k = [], [], {}
        for pts, _ in s.f:
            row = []
            for p in pts:
                q = (round(p[0], 4), round(p[1], 4), round(p[2], 4))
                if q not in k: k[q] = len(v); v.append(q)
                if k[q] not in row: row.append(k[q])
            f.append(row)
        keep = [i for i, r in enumerate(f) if len(r) > 2]
        me = bpy.data.meshes.new(s.name); me.from_pydata(v, [], [f[i] for i in keep]); used = list(dict.fromkeys(s.f[i][1] for i in keep))
        for u in used: me.materials.append(bpy.data.materials.get(u) or bpy.data.materials.new(u))
        for p, i in zip(me.polygons, keep): p.material_index = used.index(s.f[i][1])
        me.update(); o = bpy.data.objects.new(s.name, me); S.col.objects.link(o); S.parts.append(o); S.part_names.append(s.name); S.part_tile.append(S.cur); s.f = []; return o


def ground(fn, cliff, depth=4.0, z=0.0):
    """The hex tile. fn(x, y) returns a material name for a ground texel (or None for a hole). cliff: material names, top row first."""
    p = Part("Ground"); n = S.grid; q = 24/n
    half = lambda y: TILE_R - abs(y)/sqrt(3)
    for j in range(-n//2, n//2):
        y0, y1 = max(-APOTHEM, j*q), min(APOTHEM, (j+1)*q)
        if y1 - y0 < 1e-4: continue
        run = None
        cells = [(i, fn((i + .5)*q, (j + .5)*q)) for i in range(-n//2, n//2)] + [(n//2, None)]
        for i, c in cells:
            if run and c != run[1]:
                a, b = run[0]*q, i*q
                if run[1]:
                    c0, c1, d0, d1 = max(a, -half(y0)), min(b, half(y0)), max(a, -half(y1)), min(b, half(y1))
                    if c0 < c1 or d0 < d1:
                        c0, c1 = (c0, c1) if c0 < c1 else ((c0 + c1)/2,)*2; d0, d1 = (d0, d1) if d0 < d1 else ((d0 + d1)/2,)*2
                        s_ = [(c0, y0, z), (c1, y0, z), (d1, y1, z), (d0, y1, z)]; p.face(s_, run[1])
                run = None
            if run is None and c: run = [i, c]
    rows = max(1, round(depth/q)); r = random.Random(7); hx = ngon(6, TILE_R)
    for i in range(6):
        a, b = hx[i], hx[(i+1) % 6]; cols = max(1, round(TILE_R/q))
        for k in range(rows):
            for c in range(cols):
                t = max(0, min(len(cliff)-1, int(k*len(cliff)/rows) + (r.random() < .12) - (r.random() < .12)))
                u, w = lerp(a, b, c/cols), lerp(a, b, (c+1)/cols); z0, z1 = z - depth*(k+1)/rows, z - depth*k/rows
                p.face([(*u, z0), (*w, z0), (*w, z1), (*u, z1)], cliff[t])
    return p.done()


def noise2(x, y, seed=0):
    """Smooth value noise in 0..1, for ground patterns."""
    def h(i, j): v = sin(i*127.1 + j*311.7 + seed*74.7)*43758.5453; return v - math.floor(v)
    i, j = math.floor(x), math.floor(y); u, v = x-i, y-j; u, v = u*u*(3-2*u), v*v*(3-2*v)
    return (h(i, j)*(1-u) + h(i+1, j)*u)*(1-v) + (h(i, j+1)*(1-u) + h(i+1, j+1)*u)*v


# ---------------------------------------------------------------- pixel renderer
BAYER = (np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) + .5)/16


def _scene():
    V, T, M, O = [], [], [], []; dg = bpy.context.evaluated_depsgraph_get(); dg.update()
    for oi, o in enumerate(S.parts):
        me = o.data; me.calc_loop_triangles(); base = len(V); slots = [S.mats[m.name].id for m in me.materials]
        V += [tuple(v.co) for v in me.vertices]
        for t in me.loop_triangles: T.append(tuple(base + i for i in t.vertices)); M.append(slots[t.material_index]); O.append(oi)
    S.V, S.T, S.TM, S.TO = np.array(V), T, np.array(M), np.array(O); S.bvh = BVHTree.FromPolygons(V, T, all_triangles=True)
    S.mlist = sorted(S.mats.values(), key=lambda m: m.id)
    # emissive surfaces become small lamps, at most 160 for each tile
    P = S.V[np.array(T)]; cr = np.cross(P[:, 1]-P[:, 0], P[:, 2]-P[:, 0]); A = np.linalg.norm(cr, axis=1)/2; C = P.mean(1); N = cr/np.maximum(A*2, 1e-9)[:, None]; cells = {}
    for i in np.nonzero(np.array([S.mlist[m].emit is not None and S.mlist[m].power > 0 for m in M]))[0]:
        m = S.mlist[M[i]]; k = (S.part_tile[O[i]], tuple(m.spill), *np.floor(C[i]/1.6).astype(int), *np.round(N[i]).astype(int)); w = A[i]*m.power
        e = cells.setdefault(k, [0, np.zeros(3), np.zeros(3)]); e[0] += w; e[1] += C[i]*w; e[2] += N[i]*w
    L = {}
    for k, e in cells.items():
        if e[0] > 1e-6: L.setdefault(k[0], []).append((e[0], e[1]/e[0], e[2]/e[0], k[1]))
    S.lamps = {t: sorted(q, key=lambda x: -x[0])[:160] for t, q in L.items()}


def _basis(yaw, pitch):
    y, p = radians(yaw), radians(pitch); t = np.array([sin(y)*cos(p), -cos(y)*cos(p), sin(p)]); r = np.array([cos(y), sin(y), 0.0])
    return r, np.cross(t, r), t


def _trace(yaw, pitch, px, ppu, target, view="hero", height=None):
    """First visible surface of every pixel."""
    r, u, t = _basis(yaw, pitch); G = State(); G.w, G.h = px, height or px; G.r, G.u, G.t, G.ppu, G.view, G.target = r, u, t, ppu, view, np.array(target, float)
    X, Y = np.meshgrid((np.arange(G.w) + .5 - G.w/2)/ppu, -(np.arange(G.h) + .5 - G.h/2)/ppu); O = (np.array(target) + X[..., None]*r + Y[..., None]*u + t*120).reshape(-1, 3).tolist(); D0 = (-t).tolist(); rc = S.bvh.ray_cast
    n = G.w*G.h; hit = np.zeros(n, bool); P = np.zeros((n, 3)); N = np.zeros((n, 3)); I = np.zeros(n, int); dep = np.full(n, 1e3); mir = np.zeros(n, bool); gls = np.zeros(n, int); bay = np.tile(BAYER, (G.h//4 + 1, G.w//4 + 1))[:G.h, :G.w].ravel()
    mats = [S.mlist[m] for m in S.TM]
    for k in range(n):
        o, d, tot, first = O[k], D0, 0.0, None
        for _ in range(12):
            loc, nor, i, dist = rc(o, d)
            if i is None: break
            m = mats[i]; tot += dist; dd = Vector(d)
            if first is None: first = tot
            if m.alpha < 1 and bay[k] >= m.alpha: o = loc + dd*2e-3; continue
            if m.glass and abs(nor.dot(dd)) > m.glass: gls[k] = m.id + 1; o = loc + dd*2e-3; continue
            if m.mirror and not mir[k]:
                nn = nor if nor.dot(dd) < 0 else -nor; dd = dd - 2*dd.dot(nn)*nn; o, d, mir[k] = loc + nn*2e-3, dd, True; continue
            hit[k] = True; P[k] = loc; N[k] = nor if nor.dot(dd) < 0 else -nor; I[k] = i; dep[k] = tot if not mir[k] else first; break
    G.hit, G.P, G.N, G.tri, G.depth, G.mirror, G.glass, G.bayer = hit, P, N, I, dep, mir, gls, bay
    G.mat = np.where(hit, S.TM[I], -1); G.obj = np.where(hit, S.TO[I], -1)
    G.tile = np.where(hit, np.array(S.part_tile)[np.maximum(G.obj, 0)], -1); G.L, G.LN = P.copy(), N.copy()      # position and normal in the tile's own frame
    for k, q in enumerate(S.tiles):
        i = np.nonzero(G.tile == k)[0]
        if len(i): R = np.array(q.matrix.to_3x3()); G.L[i] = (P[i] - np.array(q.matrix.translation)) @ R; G.LN[i] = N[i] @ R
    return G


def _light(G, st):
    """Brightness from sky, sun and ambient occlusion, plus the light of the lamps by colour."""
    h = np.nonzero(G.hit)[0]; P, N = G.P[h], G.N[h]; rc = S.bvh.ray_cast; s = np.array(st["sun_dir"], float); s = s[0]*G.r + s[1]*G.u + s[2]*G.t; s /= np.linalg.norm(s)
    o = (P + N*.02).tolist(); ndl = np.clip(N @ s, 0, 1); sh = np.ones(len(h)); sl = s.tolist()
    if st["shadows"]:
        for i in np.nonzero(ndl > 0)[0]:
            if rc(o[i], sl, 60)[2] is not None: sh[i] = 0
    ao = np.ones(len(h))
    if st["ao"] > 0:
        k = 14; ga = pi*(3 - sqrt(5)); q = [(sqrt((i+.5)/k), i*ga) for i in range(k)]; loc = np.array([(r*cos(a), r*sin(a), sqrt(1 - r*r)) for r, a in q])
        ref = np.where(np.abs(N[:, 2:3]) < .9, np.array([[0, 0, 1.0]]), np.array([[1.0, 0, 0]])); T = np.cross(ref, N); T /= np.linalg.norm(T, axis=1)[:, None]; B = np.cross(N, T)
        R = st["ao_radius"]; occ = np.zeros(len(h))
        for v in loc:
            D = (T*v[0] + B*v[1] + N*v[2]).tolist()
            for i in range(len(h)):
                d = rc(o[i], D[i], R)[3]
                if d is not None: occ[i] += 1 - d/R
        ao = 1 - np.clip(occ/k*1.5, 0, 1)
    G.ndl, G.shadow, G.ao = np.zeros(len(G.hit)), np.ones(len(G.hit)), np.ones(len(G.hit)); G.ndl[h], G.shadow[h], G.ao[h] = ndl, sh, ao
    val = st["ambient"]*(.65 + .35*N[:, 2])*(1 - st["ao"]*(1 - ao)) + st["sun"]*ndl*sh
    H = s + G.t; H /= np.linalg.norm(H); gl = np.array([m.gloss for m in S.mlist])[G.mat[h]]; val += gl*sh*np.clip(N @ H, 0, 1)**30
    G.val = np.zeros(len(G.hit)); G.val[h] = val; G.lamp = {}
    if st["spill"] > 0:
        for tile, lamps in S.lamps.items():
            LP = np.array([l[1] for l in lamps]); LN = np.array([l[2] for l in lamps]); LW = np.array([l[0] for l in lamps]); grp = [l[3] for l in lamps]
            near = np.arange(len(h)) if len(S.tiles) < 2 or tile < 0 else np.nonzero(np.hypot(*(P[:, :2] - np.array(S.tiles[tile].matrix.translation)[:2]).T) < 24)[0]
            if not len(near): continue
            best = np.zeros((len(near), len(LP)), np.float32)
            for a in range(0, len(near), 4000):
                q = near[a:a+4000]; d = LP[None] - P[q, None]; d2 = (d*d).sum(2); dn = d/np.sqrt(d2 + 1e-6)[..., None]
                best[a:a+4000] = LW*np.clip((dn*N[q, None]).sum(2), 0, 1)*(.25 + .75*np.clip(-(dn*LN[None]).sum(2), 0, 1))/(d2 + .6)
            top = np.argsort(-best, axis=1)[:, :3]
            for c in range(top.shape[1]):
                for e, i in enumerate(near):
                    j = top[e, c]
                    if best[e, j] > .012:
                        v = LP[j] + LN[j]*.05 - o[i]; L = float(np.linalg.norm(v))
                        if L > .1 and rc(o[i], (v/L).tolist(), L - .08)[2] is not None: best[e, j] = 0
                    else: best[e, j] = 0
            for g in set(grp):
                a = np.zeros(len(G.hit)); a[h[near]] = best[:, [k for k, q in enumerate(grp) if q == g]].sum(1)*st["spill"]; G.lamp[g] = G.lamp.get(g, 0) + a


def edges(G, depth_step=1.0):
    """Pixel masks: silhouette (near side of a depth jump), convex edge, crease."""
    n = G.w*G.h; sil = np.zeros(n, bool); con = sil.copy(); cre = sil.copy(); idx = np.arange(n).reshape(G.h, G.w); up = G.t*.6 + G.u*.8
    for a, b in ((idx[:, :-1].ravel(), idx[:, 1:].ravel()), (idx[:-1].ravel(), idx[1:].ravel())):
        dd = G.depth[b] - G.depth[a]; ha, hb = G.hit[a], G.hit[b]
        # a jump counts only when it is more than the surface's own slope explains
        slope = np.abs(((G.P[b] - G.P[a])*G.N[a]).sum(1)); jump = (np.abs(dd) > depth_step) & ((slope > depth_step*.5) | ~ha | ~hb)
        sil[a[jump & (dd > 0) & ha]] = True; sil[b[jump & (dd < 0) & hb]] = True
        same = ha & hb & ~jump; bend = same & ((G.N[a]*G.N[b]).sum(1) < .88); v = ((G.P[b] - G.P[a])*G.N[a]).sum(1); cv = bend & (v < -1e-3); cc = bend & (v > 1e-3)
        first = (G.N[a] @ up) >= (G.N[b] @ up); con[a[cv & first]] = True; con[b[cv & ~first]] = True; cre[a[cc & ~first]] = True; cre[b[cc & first]] = True
    return sil, con, cre


STYLE = dict(sun_dir=(1.1, .9, 1.4), sun=.62, ambient=.42, shadows=True, ao=.7, ao_radius=3.0, spill=1.0, halo=0.0, dither=0.0, contrast=1.0,
             outline=0, outline_colour=None, edge_light=0, crease=0, haze=None, stars=None, post=None)


def _compose(G, st, Lum):
    """Palette index of every pixel."""
    n = len(G.hit); P = len(S.names); bay = G.bayer; out = np.zeros(n, int); rows = np.repeat(np.arange(G.h), G.w); k = len(S.bg)
    out[:] = np.array([_idx(b) for b in S.bg])[np.clip(np.floor(rows/G.h*k + (bay - .5)*(1 if k > 1 else 0)), 0, k-1).astype(int)]
    if st["stars"]:
        dens, cols = st["stars"]; rs = np.random.RandomState(5); pick = (rs.rand(n) < dens) & ~G.hit; out[pick] = np.array([_idx(c) for c in cols.split()])[rs.randint(0, len(cols.split()), n)[pick]]
    sil, con, cre = edges(G); G.sil, G.con, G.cre = sil, con, cre
    val = (G.val - .5)*st["contrast"] + .5; emis = np.zeros(n, bool); G.emit_mat = np.full(n, -1)
    for m in S.mlist:
        q = np.nonzero(G.mat == m.id)[0]
        if not len(q): continue
        if m.emit is not None: out[q] = m.emit; emis[q] = True; G.emit_mat[q] = m.id; continue
        L = len(m.ramp); f = np.clip(val[q] + m.bias, 0, .9999)*L + st["dither"]*(bay[q] - .5) - G.mirror[q]*.6
        i = np.floor(f).astype(int) + st["edge_light"]*con[q] - st["crease"]*cre[q]
        if st["outline"] and not st["outline_colour"]: i = i - st["outline"]*sil[q]
        out[q] = np.array(m.ramp)[np.clip(i, 0, L-1)]
    if st["outline"] and st["outline_colour"]: out[sil & ~emis] = _idx(st["outline_colour"])
    for g, a in G.lamp.items():                             # lamp light replaces a colour it outshines
        for j, c in enumerate(g):
            t = .16*(4.0**j)*(1 + .9*(bay - .5)*max(st["dither"], .5)); q = G.hit & ~emis & (a > t) & (Lum[out] < Lum[c] + 1e-6); out[q] = c
    if st["halo"] > 0:
        rad = max(1, round(G.ppu*.75))
        for g in {tuple(S.mlist[m].spill) for m in set(G.emit_mat[emis])}:
            f = np.isin(G.emit_mat, [m.id for m in S.mlist if m.emit is not None and tuple(m.spill) == g and m.power > 0]).reshape(G.h, G.w).astype(float)
            x = np.arange(-3*rad, 3*rad + 1); kr = np.exp(-x*x/(2.0*rad*rad)); kr /= kr.sum()
            f = np.apply_along_axis(lambda v: np.convolve(v, kr, "same"), 0, f); f = np.apply_along_axis(lambda v: np.convolve(v, kr, "same"), 1, f).ravel()*st["halo"]
            q = ~emis & (f > .06 + .22*bay) & (Lum[out] < Lum[g[0]]); out[q] = g[0]
    if st["haze"]:
        cols, z0, z1, dens = st["haze"]; cols = [_idx(c) for c in cols.split()]; d = np.clip((z1 - G.P[:, 2])/(z1 - z0), 0, 1)*dens
        for j, c in enumerate(cols): q = G.hit & ~emis & (d > (j + bay)/len(cols)); out[q] = c
    g = (G.glass > 0) & G.hit & ~emis                        # glass lightens what lies behind it by its own darkest colour
    for m in S.mlist:
        if m.glass: q = (G.glass == m.id + 1) & ((G.hit & ~emis & (bay < .25)) | ~G.hit); out[q] = m.ramp[0]
    if st["post"]: out = np.asarray(st["post"](out.reshape(G.h, G.w), G)).ravel()
    return out.reshape(G.h, G.w)


def _rgb(idx, G, owner=None):
    """Colours of a picture. Each tile shows its own owner, unless one owner is asked for."""
    base = np.array([_srgb(S.pal[n]) for n in S.names], np.uint8); P = len(S.names); q = idx.ravel(); out = base[np.minimum(q, P - 1)]
    who = np.array([S.tiles[k].owner if k >= 0 else S.tiles[0].owner for k in range(-1, len(S.tiles))])[G.tile + 1] if owner is None else np.full(len(q), owner)
    for f, c in S.fac.items():
        for e in (0, 1): out[(q == P + e) & (who == f)] = _srgb(S.pal[c[e]])
    return out.reshape(G.h, G.w, 3)
def _up(a, k): return a.repeat(k, 0).repeat(k, 1)
def _png(path, a):
    h, w, _ = a.shape; raw = b"".join(b"\0" + a[y].tobytes() for y in range(h)); c = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + c(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + c(b"IDAT", zlib.compress(raw, 6)) + c(b"IEND", b""))


def _viewport_materials(faction):
    """Blender materials that show the same ramps in the viewport: sun side picks the colour, no shadows."""
    lin = lambda i: (*(_lin(c) for c in _srgb((list(S.pal.values()) + [S.pal[c] for c in S.fac[faction]])[i])), 1)
    r, u, t = _basis(30, 35.264); s = np.array([1.1, .9, 1.4]); s = s[0]*r + s[1]*u + s[2]*t; s /= np.linalg.norm(s)
    for m in S.mlist:
        b = bpy.data.materials.get(m.name)
        if not b: continue
        b.use_nodes = True; tr = b.node_tree; tr.nodes.clear(); n, l = tr.nodes, tr.links; out = n.new("ShaderNodeOutputMaterial"); e = n.new("ShaderNodeEmission"); top = e.outputs[0]
        if m.emit is not None: e.inputs[0].default_value = lin(m.emit)
        else:
            g = n.new("ShaderNodeNewGeometry"); d = n.new("ShaderNodeVectorMath"); d.operation = "DOT_PRODUCT"; l.new(g.outputs["Normal"], d.inputs[0]); d.inputs[1].default_value = s
            c = n.new("ShaderNodeMapRange"); c.inputs[1].default_value = 0; c.inputs[2].default_value = 1; c.inputs[3].default_value = max(0, .34 + m.bias); c.inputs[4].default_value = min(1, .95 + m.bias); l.new(d.outputs["Value"], c.inputs[0])
            q = n.new("ShaderNodeValToRGB"); q.color_ramp.interpolation = "CONSTANT"; el = q.color_ramp.elements; R = m.ramp[:32]
            while len(el) > 1: el.remove(el[-1])
            el[0].position = 0; el[0].color = lin(R[0])
            for k in range(1, len(R)): el.new(k/len(R)).color = lin(R[k])
            l.new(c.outputs[0], q.inputs[0]); l.new(q.outputs[0], e.inputs[0])
        if m.alpha < 1 or m.glass:
            x = n.new("ShaderNodeMixShader"); x.inputs[0].default_value = m.alpha if m.alpha < 1 else .25; l.new(n.new("ShaderNodeBsdfTransparent").outputs[0], x.inputs[1]); l.new(e.outputs[0], x.inputs[2]); top = x.outputs[0]
        l.new(top, out.inputs[0]); b.diffuse_color = lin(m.emit if m.emit is not None else m.ramp[len(m.ramp)*2//3])




# ---------------------------------------------------------------- helpers for drawing steps
def project(P, G):
    """Column, row (floats, pixel centres on whole numbers) and depth of world points, shape (n, 3). Depth compares with G.depth."""
    d = np.atleast_2d(np.asarray(P, float)) - G.target
    return d @ G.r*G.ppu + G.w/2 - .5, G.h/2 - .5 - d @ G.u*G.ppu, 120 - d @ G.t
def parts(G, *names):
    """Flat mask of the pixels of all parts whose name starts with one of the names."""
    return np.isin(G.obj, [i for i, n in enumerate(S.part_names) if n.startswith(names)]) & G.hit
def dot(idx, G, p, col, tile=None, hide=.4):
    """One pixel at a 3D point, unless something hides it. With `tile`, p is in that tile's own coordinates."""
    q = tile.world(*p) if tile else p; c, r, d = project([q], G); c, r = int(round(float(c[0]))), int(round(float(r[0])))
    if 0 <= c < G.w and 0 <= r < G.h and d[0] < G.depth[r*G.w + c] + hide:
        idx[r, c] = _idx(col)
        if tile and col in ("faction", "faction0"): G.tile[r*G.w + c] = tile.index      # the owner's colour stays that of its own tile, also over a neighbour or the sky
def stroke(idx, G, pts, col, tile=None, width=1, hide=.4, dash=None):
    """A 3D line drawn exactly `width` picture pixels wide at any scale, where nothing hides it. dash: (on, off) in pixels."""
    W = [tile.world(*p) for p in pts] if tile else pts; c, r, d = project(W, G); n = 0; k = _idx(col)
    for i in range(len(W) - 1):
        a, b, e, f = (int(math.floor(v + .5)) for v in (c[i], r[i], c[i+1], r[i+1])); m = max(abs(e - a), abs(f - b), 1)
        for j in range(m + 1):
            t = j/m; x, y, z = math.floor(a + (e-a)*t + .5), math.floor(b + (f-b)*t + .5), d[i] + (d[i+1] - d[i])*t; n += 1
            if dash and n % (dash[0] + dash[1]) >= dash[0]: continue
            for w in range(width):
                if 0 <= x < G.w and 0 <= y + w < G.h and z < G.depth[(y + w)*G.w + x] + hide:
                    idx[y + w, x] = k
                    if tile and col in ("faction", "faction0"): G.tile[(y + w)*G.w + x] = tile.index


# ---------------------------------------------------------------- tiles
SEA_Z = -3.0                                                 # the sea lies this much below the land
KINDS = ("capital", "town", "field", "forest", "land", "sea", "pawn")
LIMITS = dict(pawn=(9, 2500), capital=(21, 12000), town=(12, 6000), field=(4, 4000), forest=(10, 6000), land=(1.6, 2000), sea=(1, 2000))     # height above the ground, triangles
PITCH = 35.264


class Tile:
    """One placed tile. kind, variant; owner: 'red' ... ; owned: False on nobody's land; near: kinds behind the six local edges
    (front, front-right, back-right, back, back-left, front-left), None outside the map; top: height of the surface (0, sea -3);
    depth: thickness of the ground below it; single: drawn alone; rot: sixths of a turn."""
    def __init__(s, kind, variant=0, x=0.0, y=0.0, rot=0, owner=None, near=None, depth=None, single=True):
        s.kind, s.variant, s.x, s.y, s.rot, s.single, s.near = kind, variant, x, y, rot, single, near or [None]*6
        s.owned, s.owner = single or owner is not None, owner or S.hero; s.top = SEA_Z if kind == "sea" else 0.0
        s.depth = depth if depth is not None else (2.6 if kind == "sea" else 4.0); s.matrix = Matrix.Translation((x, y, 0)) @ Matrix.Rotation(radians(60*rot), 4, "Z")
    def world(s, x, y, z=0.0):
        """World position of a local point. Use it for ground patterns, so that they run on across tile borders."""
        return tuple(s.matrix @ Vector((x, y, z)))
    def rnd(s, salt=0): return random.Random(s.variant*7919 + salt*104729 + KINDS.index(s.kind)*31)


def _load(path, base):
    g = dict(base); g["__name__"] = os.path.basename(path)[:-3]; exec(compile(open(path, encoding="utf-8").read(), os.path.basename(path), "exec"), g); return g
def _start():
    """Empty scene, freshly read style."""
    S.style = _load(S.dir + "style.py", LAB); st = S.style["KIT"]; S.hero, S.rival = st["hero"], st["rival"]
    setup(st["name"], st["grid"], st["palette"], st["factions"], st["bg"], st.get("seed", 1)); S.root = S.col; S.mods = {}; S.look = {**STYLE, **S.style.get("LOOK", {})}
    bad = set(S.look) - set(STYLE); assert not bad, "unknown LOOK settings %s; known: %s" % (bad, sorted(STYLE))
    S.style["materials"]() if "materials" in S.style else None
def _own(mod, name): return mod.get(name) if mod.get(name) is not S.style.get(name) else None
def _have(kind): return os.path.exists(S.dir + kind + ".py")
def _variants(kind): return _load(S.dir + kind + ".py", S.style).get("VARIANTS", 1)
def _put(kind, variant=0, **k):
    if kind not in S.mods:
        S.mods[kind] = _load(S.dir + kind + ".py", S.style); m = _own(S.mods[kind], "materials"); m() if m else None
    t = Tile(kind, variant % S.mods[kind].get("VARIANTS", 1), **k); t.index = len(S.tiles); S.tiles.append(t); S.cur, S.place = t.index, t.matrix.copy()
    S.col = bpy.data.collections.new("%s %d" % (kind, variant)); S.root.children.link(S.col); n = len(S.parts); random.seed(variant); S.mods[kind]["build"](t); S.cur, S.place, S.col = -1, Matrix.Identity(4), S.root
    assert len(S.parts) > n, "%s.py built nothing" % kind; return t
def _picture(view, yaw, pitch, px, ppu, target, height=None):
    """Rays, light, colours, then the drawing steps: style draw(idx, G), each tile's paint(idx, G, tile, mask), style last(idx, G)."""
    G = _trace(yaw, pitch, px, ppu, target, view, height); _light(G, S.look); idx = _compose(G, {**S.look, "post": None}, S.Lum)
    if "draw" in S.style: q = S.style["draw"](idx, G); idx = idx if q is None else np.asarray(q).reshape(G.h, G.w)
    for t in S.tiles:
        f = _own(S.mods[t.kind], "paint")
        if f and (G.tile == t.index).any(): q = f(idx, G, t, (G.tile == t.index).reshape(G.h, G.w)); idx = idx if q is None else np.asarray(q).reshape(G.h, G.w)
    if "last" in S.style: q = S.style["last"](idx, G); idx = idx if q is None else np.asarray(q).reshape(G.h, G.w)
    return idx, G
def _finish_scene(): _scene(); S.Lum = np.array([_oklab_L(S.pal[c]) for c in S.names] + [_oklab_L(S.pal[c]) for c in S.fac[S.hero]])
def _view(name):
    n = S.grid
    return dict(hero=("hero", 30, PITCH, 5*n, n/6, (0, 0, 4.4)), rear=("rear", 210, PITCH, 5*n, n/6, (0, 0, 4.4)), top=("top", 30, 90, 5*n, n/6, (0, 0, 0)), small=("small", 30, 50, 45, 1.5, (0, 0, 4.4)))[name]


# ---------------------------------------------------------------- maps
def L_(kind, v=0, owner=None, rot=0): return (kind, v, owner, rot)
# rows from the back to the front, each row runs left to right on the screen; owners: "a" the hero's colour, "b" the rival's
LAYOUT = [
    [L_("forest", 1), L_("forest", 0, None, 2), L_("land", 0), L_("sea", 0)],
    [L_("forest", 0), L_("capital", 0, "a"), L_("town", 0, "a"), L_("land", 1), L_("sea", 1)],
    [L_("town", 1, "a"), L_("field", 0, "a"), L_("field", 1, "a"), L_("land", 0, None, 1), L_("capital", 0, "b"), L_("forest", 1, None, 1)],
    [L_("land", 1, "a"), L_("field", 0, "a"), L_("forest", 0, None, 3), L_("field", 1, "b"), L_("town", 0, "b")],
    [L_("sea", 0), L_("sea", 1), L_("land", 0, None, 2), L_("field", 0, "b")],
]
def _map(rows):
    U, D = np.array([cos(radians(30)), sin(radians(30))])*2*APOTHEM, np.array([cos(radians(-90)), sin(radians(-90))])*2*APOTHEM; cells = []
    for r, row in enumerate(rows):
        for c, cell in enumerate(row):
            if not cell: continue
            cells.append((cell, U*(c - (len(row) - 1)/2) + (D + U/2)*(r - (len(rows) - 1)/2)))      # one row down on the screen
    at = lambda q: next((k[0] for k, p in cells if np.hypot(*(p - q)) < 1), None)
    for (kind, v, owner, rot), p in cells:
        if not _have(kind): kind = "land"
        rot = rot if S.style.get("TURNS", True) else 0; near = [at(p + 2*APOTHEM*np.array([cos(radians(a + 60*rot)), sin(radians(a + 60*rot))])) for a in EDGE_ANGLES]
        _put(kind, v, x=float(p[0]), y=float(p[1]), rot=rot, owner=dict(a=S.hero, b=S.rival).get(owner), near=[k if k is None or _have(k) else "land" for k in near], depth=3.5 if kind == "sea" else 6.5, single=False)
def _frame(yaw, pitch, margin=2.5):
    """Picture centre and size in units that hold every tile with what stands on it."""
    r, u, t = _basis(yaw, pitch); V = S.V; V = V[V[:, 2] < 22]; x, y = V @ r, V @ u; cx, cy = (x.min() + x.max())/2, (y.min() + y.max())/2
    return tuple(cx*r + cy*u), x.max() - x.min() + 2*margin, y.max() - y.min() + 2*margin
def _draw_map(rows, name, fast=False):
    _start(); _map(S.style.get(rows, LAYOUT) if isinstance(rows, str) else rows); _finish_scene(); n = S.grid; c, w, h = _frame(30, PITCH); ppu = n/6; px = lambda q, f: int(math.ceil(q*f/4)*4)
    idx, G = _picture("map", 30, PITCH, px(w, ppu), ppu, c, px(h, ppu)); k = dict([(16, 6), (24, 4), (32, 3)])[n]; _png(S.out + name + ".png", _up(_rgb(idx, G), k)); r = dict(tiles=len(S.tiles), triangles=len(S.T), picture="%d x %d pixels" % (G.w, G.h))
    if not fast: c, w, h = _frame(30, 50); idx, G = _picture("small", 30, 50, px(w, 1.5), 1.5, c, px(h, 1.5)); _png(S.out + name + "-small.png", _up(_rgb(idx, G), 6))
    return r


# ---------------------------------------------------------------- commands
def _read_png(path):
    b = open(path, "rb").read(); w, h = struct.unpack(">II", b[16:24]); i, d = 8, b""
    while i < len(b): n = struct.unpack(">I", b[i:i+4])[0]; d += b[i+8:i+8+n] if b[i+4:i+8] == b"IDAT" else b""; i += 12 + n
    return np.frombuffer(zlib.decompress(d), np.uint8).reshape(h, 1 + w*3)[:, 1:].reshape(h, w, 3)
def _native(path): a = _read_png(path); k = a.shape[0]//(5*S.grid); return a[::k, ::k]
def _box(a, w, h):
    o = np.empty((h, w, 3), np.uint8); o[:] = (24, 26, 30); y, x = (h - a.shape[0])//2, (w - a.shape[1])//2; o[y:y+a.shape[0], x:x+a.shape[1]] = a; return o
def _report(t, idx, G):
    high, tri = LIMITS[t.kind]; V = S.V; body = np.array([n != "Ground" for n in S.part_names]); body = body if body.any() else ~body; keep = np.unique(np.array(S.T)[body[S.TO]].ravel()); low = V[keep]; low = low[low[:, 2] < 60]
    reach = max((low[:, 0]*cos(radians(a)) + low[:, 1]*sin(radians(a))).max() for a in EDGE_ANGLES); m = (G.hit & ~parts(G, "Ground")).reshape(G.h, G.w); m = m if m.any() else G.hit.reshape(G.h, G.w); area = max(1, m.sum())
    q = np.pad(idx, 1, constant_values=-1); c = q[1:-1, 1:-1]; lone = (c != q[:-2, 1:-1]) & (c != q[2:, 1:-1]) & (c != q[1:-1, :-2]) & (c != q[1:-1, 2:]); own = float(((idx >= len(S.names)) & m).sum()/area); stray = float((lone & m).sum()/area)
    hx = ngon(6, TILE_R*.985); rim = [S.bvh.ray_cast((*lerp(hx[i], hx[(i+1) % 6], (j + .5)/12), 60), (0, 0, -1))[0] for i in range(6) for j in range(12)]; rim = [p[2] - t.top for p in rim if p]; warn = []; top = float(low[:, 2].max()) - t.top
    if reach > APOTHEM + .02 and any(n != "Ground" for n in S.part_names): warn.append("reaches %.2f, past the tile's edge at %.2f" % (reach, APOTHEM))
    if top > high: warn.append("is %.1f high; the limit for a %s is %s" % (top, t.kind, high))
    if len(S.T) > tri: warn.append("%d triangles; the limit is %d" % (len(S.T), tri))
    if t.kind in ("capital", "town", "field") and own < .008: warn.append("the owner's colour covers only %.1f%%" % (own*100))
    if t.kind in ("forest", "land", "sea") and own > .004: warn.append("a %s belongs to nobody by itself: no owner's colour" % t.kind)
    if stray > .10: warn.append("%.0f%% single stray pixels: noise" % (stray*100))
    if rim and (max(rim) > .45 or min(rim) < -.45): warn.append("the ground at the tile's edge runs from %.1f to %.1f; it must stay near 0 so that neighbours join" % (min(rim), max(rim)))
    return dict(tile="%s %d" % (t.kind, t.variant), triangles=len(S.T), height=round(top, 1), reach=round(float(reach), 2), owner_share=round(own, 3), stray_share=round(stray, 3), warnings=warn)
def _cmd_tile(kind, only=None):
    _start(); vs = range(_variants(kind)) if only is None else [only]; row = []; rep = []
    ref = S.out + "native/capital-0.png"; ref = ref if os.path.exists(ref) else S.dir + "approved/hero.png"; k = 480//(5*S.grid)
    for v in vs:
        _start(); t = _put(kind, v); _finish_scene(); idx, G = _picture(*_view("hero")); a = _rgb(idx, G); _png(S.out + "native/%s-%d.png" % (kind, v), a); _png(S.out + "%s-%d.png" % (kind, v), _up(a, 2*k)); rep.append(_report(t, idx, G)); row.append(_up(a, k))
        if S.fast: continue
        pics = [_picture(*_view(n)) for n in ("top", "rear", "small")]; four = [_rgb(idx, G, f)[::1] for f in ("red", "yellow", "green", "blue")]; h = 5*S.grid
        extra = [_up(_rgb(*pics[0]), k), _up(_rgb(*pics[1]), k), _box(_up(_rgb(*pics[2]), 8), 480, 480)]
        if kind in ("capital", "town", "field"): _png(S.out + "%s-%d-owners.png" % (kind, v), np.concatenate([_up(q, k) for q in four], 1))
        _png(S.out + "%s-%d-views.png" % (kind, v), np.concatenate(extra, 1))
    if not S.fast and kind != "capital":
        pics = [_up(_native(ref), k)] + row; _png(S.out + kind + "-beside-capital.png", np.concatenate(pics, 1))
    return rep
def _cmd_compare():
    _start(); a = _native(S.dir + "approved/hero.png"); _put("capital", 0); _finish_scene(); idx, G = _picture(*_view("hero")); b = _rgb(idx, G); d = (a != b).any(2); m = np.full_like(a, 24); m[d] = (255, 0, 200); k = 480//(5*S.grid)
    _png(S.out + "compare.png", np.concatenate([_up(a, k), _up(b, k), _up(m, k)], 1)); return [dict(compare="approved, yours, difference in out/compare.png", differs_percent=round(float(d.mean()*100), 2))]
def _around(kind):
    """The tile twice among its neighbours: what a player sees while building."""
    k = kind; o = "a" if k in ("capital", "town", "field") else None
    return [[L_("land", 0), L_(k, 1, o, 1)], [L_("forest" if k != "forest" else "land", 0), L_(k, 0, o), L_("capital" if k != "capital" else "town", 0, "a")], [L_("sea", 0), L_("land", 1)]]
def _cmd_set():
    _start(); pics = []; rep = []; k = 480//(5*S.grid)
    for kind in KINDS:
        if not _have(kind): continue
        for v in range(min(2, _variants(kind))):
            _start(); t = _put(kind, v); _finish_scene(); idx, G = _picture(*_view("hero")); a = _rgb(idx, G); _png(S.out + "native/%s-%d.png" % (kind, v), a); _png(S.out + "%s-%d.png" % (kind, v), _up(a, 2*k)); pics.append(_up(a, k)); rep.append(_report(t, idx, G))
    while len(pics) % 4: pics.append(np.full((480, 480, 3), 24, np.uint8))
    _png(S.out + "set.png", np.concatenate([np.concatenate(pics[i:i+4], 1) for i in range(0, len(pics), 4)], 0)); return rep
def _cmd_blend():
    _start(); x = 0
    for kind in KINDS:
        if _have(kind):
            for v in range(min(2, _variants(kind))): _put(kind, v, x=x, y=0); x += 28
    _finish_scene(); _viewport_materials(S.hero); bpy.context.scene.view_settings.view_transform = "Standard"; bpy.ops.wm.save_as_mainfile(filepath=S.out + "tiles.blend", compress=True)
    _start(); _map(S.style.get("MAP", LAYOUT)); _finish_scene(); _viewport_materials(S.hero); bpy.context.scene.view_settings.view_transform = "Standard"; bpy.ops.wm.save_as_mainfile(filepath=S.out + "map.blend", compress=True); return [dict(saved="tiles.blend, map.blend", triangles=len(S.T))]


def _cmd_spin(n, kind="capital"):
    """A building from n sides, all the way round: out/spin.png, n pictures side by side, one pixel each pixel. The first one is the main picture."""
    _start(); _put(kind, 0); _finish_scene(); k = S.grid; out = []; bad = []
    for i in range(n):
        yaw = 30 + 360*i/n; mid = np.array((0, 0, 4.4)) + _basis(yaw, PITCH)[1]*24/k          # 8 pixels of 16 more room above, so that no tower is cut
        try: idx, G = _picture("hero" if i == 0 else "turn", yaw, PITCH, 5*k, k/6, tuple(mid), 5*k + 8); out.append(_rgb(idx, G))
        except Exception as e: bad.append("%d: %s" % (i, e)); out.append(np.zeros((5*k + 8, 5*k, 3), np.uint8))
    _png(S.out + "spin.png", np.concatenate(out, 1)); return [dict(sides=n, failed=bad)]


def _cmd_export(kind="capital"):
    """A building as numbers for page/draw.js: triangles, what draw() in style.py knows about each of them, lines and windows. Replaces its entry in page/capitals.json."""
    _start(); t = _put(kind, 0); _finish_scene(); q = S.style; TOPS, ids = q["TOPS"], {m.name: m.id for m in S.mlist}; P = S.V[np.array(S.T)]; cr = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]); size = np.linalg.norm(cr, axis=1)
    nz = np.abs(cr[:, 2])/np.maximum(size, 1e-12); rule = lambda m, key: TOPS.get(m.name, {}).get(key); poly, n, win = [], 0, []
    for o in S.parts:
        me = o.data; a = np.zeros(len(me.loop_triangles), int); me.loop_triangles.foreach_get("polygon_index", a); poly.append(a + n); n += len(me.polygons)
        win += [[round(v, 3) for v in (*f.center, *f.normal)] for f in me.polygons if me.materials[f.material_index].name == "slot"]
    F, M = np.concatenate(poly), S.TM.copy(); up = nz > .8; mid = P.mean(1); z = mid[:, 2]; mats = [S.mlist[m] for m in S.TM]; stone = np.array([m.emit is None for m in mats])
    seam = S.TM == ids["seam"]; M[seam] = np.where(z < .1, ids["ice"], ids["rock"])[seam]; trace = up & (S.TM == ids["glow"]) & (z < .1); loose = stone & np.array([bool(rule(S.mlist[m], "loose")) for m in M])
    flat = up & (stone & ~loose | np.array([bool(rule(S.mlist[m], "rim")) for m in M]) | trace); show = flat & np.array([bool(rule(S.mlist[m], "joint")) for m in M]); known, opened, back = ~trace, np.zeros(len(F), bool), np.full(len(F), -1); keys, cells, red = {}, [], []
    for e, s in enumerate(getattr(t, "stands", ())):                              # as in number(): the cell of its stand, for every triangle that lies in one cell
        i = np.nonzero(flat)[0]; k = np.stack([s.column(mid[i]*.1 + P[i, c]*.9) for c in range(3)], 1); one = (k[:, 0] >= 0) & (k == k[:, :1]).all(1); i, k = i[one], k[one, 0]
        ok = (np.abs(z[i] - s.z - s.tops[k]) < .1) | np.isin(S.TO[i], s.parts); i, k = i[ok], k[ok]; num = np.array([keys.setdefault((s.comb.key, c) if s.comb.key else (e, c), n + len(keys)) for c in s.cells]); F[i] = num[k]; known[i] = True
        pan = lambda m: m and TOPS.get(m, {}).get("rim") and S.mats[m].emit is None; show[i] = np.array([bool(s.joints) and c in s.paved and not pan(s.fill.get(c)) for c in s.cells])[k]; opened[i] = s.joints == "inner"
        low = s.tops[k] == 0; M[i[low]] = np.array([ids[s.fill.get(c, "ice")] for c in s.cells])[k[low]]; base = len(cells); cells += [[round(float(v), 3) for v in c - np.array(s.heart)] for c in s.cen]
        if s.tops.any(): back[i[low]] = base + k[low]
        who = dict(zip(s.cells, num)); red += [[int(who[c]), int(who[s.comb.nb(c, w)])] for c, w in s.veins]
    keep = size > 1e-9; flat &= known; light = np.array([S.part_names[o].startswith("Light") for o in S.TO]); g = flat + 2*(trace & known) + 4*show + 8*opened + 16*light + 32*stone
    mat_ = lambda m: dict(name=m.name, ramp=[m.ramp[round(i*(len(m.ramp) - 1)/3)] for i in range(4)], emit=m.emit, soft=bool(rule(m, "soft")), loose=bool(rule(m, "loose")), rim=bool(rule(m, "rim")),
                          rims=[_idx(c) for c in (rule(m, "rim") or "glacier shade").split()], joints=[_idx(c) for c in (rule(m, "joint") or "glacier shade").split()])
    lines = [[[[round(float(v), 3) for v in p] for p in pts], _idx(col), _idx(below) if below else -1, [w % 6 for w in wall], hide] for pts, col, below, only, wall, hide in getattr(t, "lines", ()) if only != "far"]
    data = dict(colours=[S.pal[c] for c in S.names + S.fac[t.owner]], v=[round(float(v), 3) for v in S.V.ravel()], t=np.array(S.T)[keep].ravel().tolist(), m=M[keep].tolist(), f=F[keep].tolist(), g=g[keep].tolist(), c=back[keep].tolist(),
                cells=cells, red=red, mats=[mat_(m) for m in S.mlist], lines=lines, windows=win)
    path = "page/%ss.json" % kind; every = json.load(open(path, encoding="utf-8")) if os.path.exists(path) else {}; every[S.dir.rstrip("/")] = data
    with open(path + ".new", "w", encoding="utf-8") as f: json.dump(every, f, separators=(",", ":"))
    os.replace(path + ".new", path); return [dict(saved=path, triangles=len(data["m"]), lines=len(lines), kb=round(os.path.getsize(path)/1024))]


def _main():
    a = sys.argv[sys.argv.index("--") + 1:]; S.dir = a[0].rstrip("/") + "/"; S.fast = "fast" in a[2:]; S.out = S.dir + "out/"; os.makedirs(S.out + "native", exist_ok=True); cmd = a[1]; t0 = time.time(); S.hero = "blue"
    only = next((int(x) for x in a[2:] if x.isdigit()), None)
    try:
        if cmd in KINDS: rep = _cmd_tile(cmd, only)
        elif cmd == "compare": rep = _cmd_compare()
        elif cmd.startswith("near-"): _start(); rep = [_draw_map(_around(cmd[5:]), cmd, S.fast)]
        elif cmd == "map": _start(); rep = [_draw_map(S.style.get("MAP", LAYOUT), "map", S.fast)]
        elif cmd == "set": rep = _cmd_set()
        elif cmd == "blend": rep = _cmd_blend()
        elif cmd.split("-")[0] == "spin": rep = _cmd_spin(only or 72, (cmd + "-capital").split("-")[1])
        elif cmd.split("-")[0] == "export": rep = _cmd_export((cmd + "-capital").split("-")[1])
        else: raise SystemExit("unknown command %r" % cmd)
        for q in rep: print("REPORT", json.dumps(q))
        print("REPORT done in %.0f s" % (time.time() - t0), flush=True)
    except BaseException:
        import traceback; tb = traceback.format_exc().splitlines(); print("FAILED", "\n".join(tb)[-2600:], flush=True); os._exit(3)


LAB = dict(globals())
if __name__ == "__main__": _main()
