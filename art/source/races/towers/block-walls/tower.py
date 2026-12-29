# Block between curved walls: a cube of concrete turns on one corner, far too heavy to stand, split from top to bottom with light in the split. Three equal curved walls stand round it on a paved court, open between them, the same from all sides.
# High: larger, split twice, into four. As many splits as the rank it stops: one, two.
def materials(): monument(); mat("m_face", "shade frost steel frost"); top("m_face", loose=True)
def clip(poly, n, keep=1):
    """The part of a face on one side of an upright plane through the axis."""
    out = []; d = lambda v: (v[0]*n[0] + v[1]*n[1])*keep
    for a, b in zip(poly, poly[1:] + poly[:1]):
        A, B = d(a), d(b)
        if A >= -1e-9: out.append(a)
        if A*B < -1e-12: f = A/(A - B); out.append(tuple(p + (q - p)*f for p, q in zip(a, b)))
    return out
def build(t):
    turn(t, 0); base(t); high = t.kind == "high"; F = Matrix.Rotation(radians(-60), 4, "Z"); g = .95; slab_(t, 0, wheel_(4.7), 0, g, F, m="m_wall", cap="m_t_pale", rim=None); round_walls(t, F, 5.9, 2.9); shine(t, 0, ngon(6, 1.2), g - .1, g + .12, F); t.motion = dict(centre=(0, 0, 0), groups={}); G = t.motion["groups"]; s = 6.25 if high else 5.5; H = s*sqrt(3); R = s*sqrt(2/3); z0 = g + .5; turn_ = -48
    P = lambda a, h: (R*cos(radians(a + turn_)), R*sin(radians(a + turn_)), h + z0); low = [P(-60 + 120*k, H/3) for k in range(3)]; up = [P(120*k, 2*H/3) for k in range(3)]; O, T = (0, 0, z0), (0, 0, H + z0)
    faces = [[O, low[k], up[k], low[(k + 1) % 3]] for k in range(3)] + [[T, up[k], low[(k + 1) % 3], up[(k + 1) % 3]] for k in range(3)]; mid = Vector((0, 0, z0 + H/2))
    A = radians(turn_ + 60); planes = [(cos(A + pi/2), sin(A + pi/2))] + ([(cos(A), sin(A))] if high else []); signs = [(a, b) for a in (1, -1) for b in (1, -1)] if high else [(1,), (-1,)]
    for i, sg in enumerate(signs):
        way = Vector((sum(k*n[0] for k, n in zip(sg, planes)), sum(k*n[1] for k, n in zip(sg, planes)), 0)).normalized(); still = way*(.8 if high else .6); move = lambda v: tuple(Vector(v) + still); group = i + 1; p = Part("%d Piece" % group); walls = [[] for _ in planes]
        for f in faces:
            q = [tuple(v) for v in f]
            for k, n in zip(sg, planes): q = clip(q, n, k) if len(q) > 2 else q
            if len(q) < 3: continue
            c = Vector([sum(v[j] for v in q)/len(q) for j in range(3)]); n_ = (Vector(q[1]) - Vector(q[0])).cross(Vector(q[2]) - Vector(q[0])).normalized(); n_ = n_ if n_.dot(Vector(f[2])/2 + Vector(f[0])/2 - mid) > 0 else -n_; p.face([move(v) for v in q], "m_face")
            for a, b in zip(q, q[1:] + q[:1]): inner = any(abs(a[0]*n[0] + a[1]*n[1]) < 1e-5 and abs(b[0]*n[0] + b[1]*n[1]) < 1e-5 for n in planes); seam(t, group, [move(a), move(b)], "snow" if n_.z > 0 else "steel", None, None, .15) if not inner else None
            for w, n in zip(walls, planes): w += [v for v in q if abs(v[0]*n[0] + v[1]*n[1]) < 1e-5]
            a, b, c_, d = map(Vector, f)                                          # one joint each way: four large plates on a side
            for x, y in ((a.lerp(b, .5), d.lerp(c_, .5)), (a.lerp(d, .5), b.lerp(c_, .5))):
                run = [x.lerp(y, j/40) for j in range(41)]; run = [v for v in run if all((v.x*n[0] + v.y*n[1])*k > .1 for k, n in zip(sg, planes))]
                if len(run) > 1: seam(t, group, [move(run[0] + n_*.04), move(run[-1] + n_*.04)], "steel" if n_.z > 0 else "dusk", tuple(n_), None, .2)
        for w, n in zip(walls, planes):
            e = Vector((-n[1], n[0], 0)); q = sorted({(round(x, 4), round(y, 4), round(z, 4)) for x, y, z in w}, key=lambda v: atan2(v[2] - mid.z, Vector(v).dot(e) - (way.dot(e)*2 if high else 0)))
            if len(q) > 2: p.face([move(v) for v in q], "m_t_dusk")
        p.done(); far = way*(.65 if high else .75); G[group] = [("lift", 2, 130 if high else 100, [round(v, 4) for v in far]), ((0, 0, 1), 1, 0)]
    for n in planes:                                                             # the light: a thin sheet in the split
        q = []
        for f in faces: q += [v for v in clip([tuple(x) for x in f], n) if abs(v[0]*n[0] + v[1]*n[1]) < 1e-5]
        e = Vector((-n[1], n[0], 0)); q = sorted({(round(x, 4), round(y, 4), round(z, 4)) for x, y, z in q}, key=lambda v: atan2(v[2] - mid.z, Vector(v).dot(e))); q = [mid + (Vector(v) - mid)*(1.06 if high else 1.0) for v in q]; p = Part("9 Sheet"); m = Vector((*n, 0))*.2
        p.loft([[tuple(v - m) for v in q], [tuple(v + m) for v in q]], "pearl", "pearl", "pearl"); p.done(); r = [tuple(v) for v in q]; [seam(t, 9, [u, v], "faction", None, None, .8 if high else .35) for u, v in zip(r, r[1:] + r[:1])]; G[9] = [((0, 0, 1), 1, 0)]
    lead(t, F, 1.1, 4.7, g, 4.85); root(t, 4.85)
def wheel_(r): return [(r*cos(2*pi*k/24), r*sin(2*pi*k/24)) for k in range(24)]
