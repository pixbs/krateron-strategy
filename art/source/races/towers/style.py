# style.py: the drawing kit of the towers: all of ../style.py, and below it what the six models need besides.
exec(compile(open("../style.py", encoding="utf-8").read(), "style.py", "exec"))


# ---------------- all towers
def moving(t, points, colour, normal, group, hide=.3):
    """A line on a part that moves: in sight while its normal looks at the viewer. "contrast": black on what looks right, blue on what looks left."""
    line(t, points, "shade" if colour == "contrast" else colour, hide=hide); t.__dict__.setdefault("extra", {})[len(t.lines) - 1] = [normal and [round(float(v), 4) for v in normal], group, int(colour == "contrast")]
def seam(t, group, pts, tone, n=None, M=None, hide=.25):
    M = M or Matrix.Identity(4); moving(t, [tuple(M @ Vector(q)) for q in pts], tone, n and tuple(M.to_3x3() @ Vector(n)), group, hide)
def solid(t, group, name, rings, m, cap="m_snowy", M=None, bottom=False):
    M = M or Matrix.Identity(4); p = Part("%d %s" % (group, name)); p.loft([[tuple(M @ Vector(q)) for q in r] for r in rings], m, cap, bottom); p.done()
def shine(t, group, q, z0, z1, M=None): solid(t, group, "Shine", [[(x, y, z0) for x, y in q], [(x, y, z1) for x, y in q]], "pearl", "pearl", M, "pearl")
def wheel(r, z, n=20, cx=0, cy=0): return [(cx + r*cos(2*pi*k/n), cy + r*sin(2*pi*k/n), z) for k in range(n)]
def hoop_(t, group, q, tone, n=None, M=None, hide=.2): [seam(t, group, [a, b], tone, n, M, hide) for a, b in zip(q, q[1:] + q[:1])]
def lantern(name, c, r, h, m="pearl"):
    """The owner's light as one solid: a long six-sided drop."""
    p = Part(name); hx = lambda q: ngon(6, q, c[0], c[1]); p.loft([ring(hx(.05), c[2] - h), ring(hx(r), c[2] - h*.15), ring(hx(r), c[2] + h*.15), ring(hx(.05), c[2] + h)], m); p.done()
def root(t, r, z=0):
    """The wire from the foot of a round tower, r units from the middle, to the border at the front right."""
    e = Vector((cos(radians(-60)), sin(radians(-60)))); q = e*(r + .02)
    if z: line(t, [(*(q*.3), z + .06), (*q, z + .06), (*q, .04)])
    X, Y = shown(*q)
    for k in gates(t): U, V = gate(t, k); trail(t, [(X + .5, Y), *stair(X + .5, U, V, [q for q in STEPS["near"] if q > Y + 1])])
def relic():
    """The artifacts: smooth and dark in the pale fortress, cold and pale in the black keep."""
    for n, ramp in dict(dark="night dusk shade shade", cold="shade steel steel frost", void="night night night night").items(): mat("a_" + n, ramp); top("a_" + n, loose=True)
def solid_cut(t, group, rings, m, M=None, edge="frost", cap=True, rim=False):
    """A smooth body from outlines with its sharp edges drawn."""
    n = len(rings[0]); solid(t, group, "Relic", rings, m, m if cap else None, M, m)
    for a, b in zip(rings, rings[1:]) if not rim else ():
        for i in range(n):
            if math.dist(a[i], b[i]) > .05: seam(t, group, [a[i], b[i]], edge, None, M, .12)
    for r in ((rings[0], rings[-1]) if not rim else (rings[-1],)): [seam(t, group, [a, b], edge, None, M, .12) for a, b in zip(r, r[1:] + r[:1]) if math.dist(a, b) > .05]


# ---------------- basalt
def eye_tones(): mat("hoop", "night shade night shade"); top("hoop", loose=True); mat("hoop_rim", "night shade shade snow"); top("hoop_rim", loose=True); mat("pearl", emit="faction", spill="faction0 faction")
def polar(d, a): return d*cos(radians(a)), d*sin(radians(a))
def pipes(t, list_, r=1.5):
    """Single large columns of basalt: x, y, height in pixels."""
    p = Part("Pipes"); [p.extrude(ngon(6, r*.99, x, y), -.3, level(n), "rock") for x, y, n in list_]; p.done()
def hot_well(t, r, n):
    """The well of light in a low column, and the wire from it to the front."""
    e = polar(1, -60); p = Part("Well"); p.extrude(ngon(6, r), -.3, level(n), "rock"); p.done(); shine(t, 0, ngon(6, r*.62), level(n) - .2, level(n) + .06); q = lambda d, z: (e[0]*d, e[1]*d, z)
    for s in (-.13, .13): line(t, [(x + s*.87, y + s*.5, z) for x, y, z in (q(r*.55, level(n) + .08), q(r*.88, level(n) + .08), q(r*.9, .05))], hide=.5)
    root(t, r*.9)
def hoop_eye(t, c, R, wide, deep, group, lit=True, face=-30):
    n, u = (Vector((cos(radians(face + b)), sin(radians(face + b)), 0)) for b in (0, 90)); C = Vector(c); h = deep/2; r1, r2 = R - wide*.35, R - wide; at = lambda r, k, d: tuple(C + u*r*cos(radians(60*k)) + Vector((0, 0, 1))*r*sin(radians(60*k)) + n*d); p = Part("%d Hoop" % group)
    for k in range(6):
        for s in (1, -1):
            for a, da, b, db in ((R, h*.62, r1, h), (r1, h, r2, h)): p.face([at(a, k, da*s), at(a, k + 1, da*s), at(b, k + 1, db*s), at(b, k, db*s)][::s], "hoop")
            if lit: moving(t, [at(r2 + .03, k, (h + .02)*s), at(r2 + .03, k + 1, (h + .02)*s)], "faction", n*s, group)
            moving(t, [at(r2 + wide*.25, k, (h + .03)*s), at(R, k, (h*.62 + .03)*s)], "contrast", n*s, group)
        p.face([at(R, k, -h*.62), at(R, k + 1, -h*.62), at(R, k + 1, h*.62), at(R, k, h*.62)], "hoop_rim"); p.face([at(r2, k, h), at(r2, k + 1, h), at(r2, k + 1, -h), at(r2, k, -h)], "dark")
    p.done(); return u
def eye_art(t, C, k, high, first=1):
    """The Eye of basalt at the height C, k times its first size. Its rings are the groups from `first` on."""
    G = t.motion["groups"]; c = (0, 0, C); up = (0, 0, 1)
    lean = 30; w = high and hoop_eye(t, c, 8.8*k, 1.6*k, 2.1*k, first); G.update({first: [(tuple(w), 0, lean), (up, 1, 0)]} if high else {})
    a = first + (1 if high else 0); u = hoop_eye(t, c, 6.8*k, 1.35*k, 1.75*k, a, not high); G[a] = [(tuple(u), 0, -lean if high else lean), (up, -2 if high else 1, 35 if high else 0)]; b = a + 1; hoop_eye(t, c, 4.7*k, 1.1*k, 1.35*k, b, high); G[b] = [(tuple(u), 3, 50), *G[a]] if high else [(tuple(u), 0, -lean), (up, -2, 60)]
    p = Part("Lens"); p.loft([ring(ngon(6, q*k), C + z*k) for q, z in ((.05, -1.8), (1.0, -.25), (1.0, .25), (.05, 1.8))], "pearl"); p.done()


# ---------------- white shell
def shells():
    """The skin of the race: frost in the light, pale turned away, steel without sun; its hollow side is dark."""
    mat("skin", "steel pale pale frost"); top("skin", loose=True); mat("hollow", "night dusk dusk shade"); top("hollow", loose=True); mat("pearl", emit="faction", spill="faction0 faction")
def capital_shells(): shells(); mat("tall", "steel frost pale snow"); top("tall", loose=True); mat("cut", "steel pale glacier snow"); top("cut", loose=True)
def grown():
    mat("pearl", emit="faction", spill="faction0 faction")
    for n, ramp in dict(out="steel pale steel frost", inn="night dusk dusk shade", rim="frost frost frost snow", hole="night night night night", vio="dusk shade shade steel", sail="steel frost frost frost").items(): mat("g_" + n, ramp); top("g_" + n, loose=True)
def chain(t, group, q, tone, hide=.2, M=None): [seam(t, group, [a, b], tone, None, M, hide) for a, b in zip(q, q[1:])]
def steps_(n, a=0.0, b=1.0): return [a + (b - a)*i/n for i in range(n + 1)]


# ---------------- saucer monument
def monument():
    mat("m_dim", "night night shade shade"); top("m_dim", loose=True)
    mat("pearl", emit="faction", spill="faction0 faction")
    for n, ramp in dict(mass="shade frost pale snow", dark="night pale steel frost", wall="steel frost pale snow", hole="night night night night", court="pale pale pale pale", snowy="snow snow snow snow",
                        **{"t_" + c: " ".join([c]*4) for c in ("night", "dusk", "shade", "steel", "pale", "frost", "snow")}).items(): mat("m_" + n, ramp); top("m_" + n, loose=True)
def slab_(t, g, q, z0, z1, M=None, m="m_mass", cap="m_t_frost", rim="snow", name="Slab"):
    """A plain slab from an outline, with one bright line round its top."""
    solid(t, g, name, [[(x, y, z0) for x, y in q], [(x, y, z1) for x, y in q]], m, cap, M, "m_hole"); [seam(t, g, [(*a, z1), (*b, z1)], rim, None, M, .2) for a, b in zip(q, q[1:] + q[:1])] if rim else None
def round_walls(t, M, r, h, n=3, first=60, wide=34, thick=1.0):
    """Equal curved walls round a paved court, open between them, the same from all sides."""
    for k in range(n):
        a = first + 360*k/n; arc = [radians(a - wide + 2*wide*i/6) for i in range(7)]; q = [(r*cos(u), r*sin(u)) for u in arc] + [((r - thick)*cos(u), (r - thick)*sin(u)) for u in arc[::-1]]; slab_(t, 0, q, 0, h, M, m="m_wall", cap="m_t_snow", rim=None); [seam(t, 0, [(r*cos(u)*1.004, r*sin(u)*1.004, .1), (r*cos(u)*1.004, r*sin(u)*1.004, h - .1)], "steel", (cos(u), sin(u), 0), M, .2) for u in (arc[2], arc[4])]
def lead(t, M, x0, x1, z, x2, y=0.0):
    """The light from the well over the slab, down its edge and to the wire."""
    for d in (-.14, .14): line(t, [tuple(M @ Vector(v)) for v in ((x0, d + y, z + .06), (x1, d + y, z + .06), (x2, d + y, .05))], hide=.5)


# ---------------- stealth keep
def armour():
    mat("pearl", emit="faction", spill="faction0 faction")
    for n, ramp in dict(hull="night dusk night shade", hole="night night night night", void_="night night night dusk", foot="night dusk dusk dusk", **{c: " ".join([c]*4) for c in ("dusk", "shade")}).items(): mat("s_" + n, ramp); top("s_" + n, loose=True)
def keep_():
    """The keep's own tones: night and dusk, one tone for each plate; blue only in its joints, frost on one ridge and one small plate."""
    armour(); mat("s_keep", "night dusk night dusk"); top("s_keep", loose=True); mat("s_pale", "frost frost frost frost"); top("s_pale", loose=True)
def plates(t, group, name, faces, m="s_hull", M=None):
    """Flat plates, each a list of points. The kit gives every one its single tone."""
    M = M or Matrix.Identity(4); p = Part("%d %s" % (group, name))
    for f in faces: p.face([tuple(M @ Vector(q)) for q in f], m)
    p.done()
def edges_(t, group, pairs, tone, M=None, hide=.15):
    for q in pairs: seam(t, group, list(q), tone, None, M, hide)
def hexa_(r, z, sx=1.0): return [(x*sx, y, z) for x, y in ngon(6, r, 0, 0, 30)]
def ledge_(t, g, a, b, m="s_keep", M=None): plates(t, g, "Ledge", [[a[i], a[(i + 1) % len(a)], b[(i + 1) % len(b)], b[i]] for i in range(len(a))], m, M)
def rim_(t, q, tone, M, hide=.2): edges_(t, 0, [(q[i], q[(i + 1) % len(q)]) for i in range(len(q))], tone, M, hide)
def plinth(t, M, r, h=2.9):
    """A folded platform: foot, slit of light, one plate that leans in to a flat deck with a well."""
    a, b = hexa_(r*1.04, 0), hexa_(r, .9); ledge_(t, 0, a, b, "s_hole", M); plates(t, 0, "Foot", [b], "s_hole", M); shine(t, 0, [(x*.97, y*.97) for x, y, _ in b], .85, 1.6, M); c, d, e = hexa_(r, 1.6), hexa_(r*1.05, 2.0), hexa_(r*.74, h); ledge_(t, 0, c, d, "s_keep", M); ledge_(t, 0, d, e, "s_keep", M); plates(t, 0, "Deck", [e, c[::-1]], "s_dusk", M); rim_(t, e, "frost", M); return h
def shrink(t, k, parts, lines):
    """Scales all that was built since `parts` and `lines` (their counts before) around the middle of the tile, its motion too. Call it before the wire is drawn."""
    for o in S.parts[parts:]:
        for v in o.data.vertices: v.co = v.co*k
    t.lines[lines:] = [([tuple(c*k for c in q) for q in l[0]], *l[1:]) for l in t.lines[lines:]]; m = getattr(t, "motion", None) or dict(groups={})
    if "centre" in m: m["centre"] = tuple(c*k for c in m["centre"])
    for g, list_ in m["groups"].items(): m["groups"][g] = [(e[0], e[1], e[2], [c*k for c in e[3]] if isinstance(e[3], list) else e[3]*k) if e[0] == "lift" else (*e[:4], tuple(c*k for c in e[4])) if len(e) > 4 and e[4] else e for e in list_]


# ---------------- desert fortress
def stone():
    mat("pearl", emit="faction", spill="faction0 faction")
    for n, ramp in dict(wall="dusk pale steel frost", back="dusk steel steel frost", deep="night shade night dusk", hole="night night night night", roof="frost frost frost frost").items(): mat("d_" + n, ramp); top("d_" + n, loose=True)
def fortress(): stone(); mat("m_snowy_", "snow snow snow snow"); top("m_snowy_", loose=True)
def box(x0, x1, y0, y1, z): return [(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)]
def mesa(t, group, x0, x1, y0, y1, z0, z1, M=None, lean=.16, m="d_wall", bands=(.42,), roof=True, wins=(), cuts=(), base_=False):
    """A block of rock whose walls lean back. wins: (side, first, rows, columns) small windows near the top; cuts: (side, place, height) pairs of slits. Sides: "x" the lit one, "y" the dark one, "-x", "-y" behind."""
    M = M or Matrix.Identity(4); h = z1 - z0; L = min(lean*h, .32*min(x1 - x0, y1 - y0)); at = lambda f, z: [(x0 + L*f, y0 + L*f, z), (x1 - L*f, y0 + L*f, z), (x1 - L*f, y1 - L*f, z), (x0 + L*f, y1 - L*f, z)]; f = lambda z: (z - z0)/h
    p = Part("%d Mesa" % group); q = lambda r: [tuple(M @ Vector(v)) for v in r]; par = min(.75, h*.22) if roof else 0; a, b = at(0, z0), at(f(z1 - par), z1 - par); p.loft([q(a), q(b)], m, None if roof else "d_roof", base_ and "d_hole")
    if roof:
        o = .13; c = [(x + (o if x < (x0 + x1)/2 else -o)*-1, y + (o if y < (y0 + y1)/2 else -o)*-1, z1 - par) for x, y, z in b]; d = [(x, y, z1) for x, y, z in c]; i = [((x - (x0 + x1)/2)*.66 + (x0 + x1)/2, (y - (y0 + y1)/2)*.66 + (y0 + y1)/2, z1) for x, y, z in d]; p.loft([q(c), q(d)], m, None, "d_hole")
        for k in range(4): j = (k + 1) % 4; p.face(q([d[k], d[j], i[j], i[k]]), "m_snowy_")
        p.face(q(i), "d_roof")
    p.done(); face = lambda s, u, z: {"y": (x0 + (x1 - x0)*u, y0 + L*f(z) - .04, z), "x": (x1 - L*f(z) + .04, y0 + (y1 - y0)*u, z), "-y": (x1 - (x1 - x0)*u, y1 - L*f(z) + .04, z), "-x": (x0 + L*f(z) - .04, y1 - (y1 - y0)*u, z)}[s]; n = dict(x=(1, 0, 0), y=(0, -1, 0)); n["-x"], n["-y"] = (-1, 0, 0), (0, 1, 0)
    for s in n:
        e = lambda z: L*f(z)/((x1 - x0) if "y" in s else (y1 - y0))
        if roof: seam(t, group, [face(s, e(z1 - par), z1 - par - .12), face(s, 1 - e(z1 - par), z1 - par - .12)], "shade" if s in ("x", "-y") else "night", n[s], M, .3)
        for b_ in bands: z = z0 + h*b_; seam(t, group, [face(s, e(z), z), face(s, 1 - e(z), z)], "steel" if s in ("x", "-y") else "shade", n[s], M, .2)
    for s, z, rows, cols in wins:
        for r in range(rows):
            for u in cols: seam(t, group, [face(s, u, z1 - z - 1.3*r)]*2, "dusk" if s in ("x", "-y") else "pale", n[s], M, .3)
    for s, u, zz, l in cuts:
        for du in (0, .16): seam(t, group, [face(s, u + du, z0 + h*zz), face(s, u + du, z0 + h*zz + l)], "night" if s in ("x", "-y") else "steel", n[s], M, .3)


# ---------------- tether
def moor():
    mat("hollow", "night dusk dusk shade"); top("hollow", loose=True)
    mat("pearl", emit="faction", spill="faction0 faction")
    for n, ramp in dict(hull="dusk steel shade pale", dark="night shade night dusk", hole="night night night night", rim="pale pale pale pale", block="shade steel steel pale").items(): mat("t_" + n, ramp); top("t_" + n, loose=True)
def cable(t, points, groups, tone="snow", below="night", hide=.35):
    """A taut line with a dark one under it. groups: for each point the group it moves with, 0 for what stands still."""
    line(t, points, tone, below=below, hide=hide); t.__dict__.setdefault("extra", {})[len(t.lines) - 1] = [None, groups, 0]
def anchor(t, x, y, k=1.0, h=1.7):
    """A plain heavy block with an eye on top. Returns the eye."""
    a = atan2(y, x); M = Matrix.Translation((x, y, 0)) @ Matrix.Rotation(a, 4, "Z"); w = .95*k; solid(t, 0, "Anchor", [[(-w, -w, 0), (w*1.3, -w, 0), (w*1.3, w, 0), (-w, w, 0)], [(-w*.55, -w*.8, h), (w*1.1, -w*.8, h), (w*1.1, w*.8, h), (-w*.55, w*.8, h)]], "t_block", "t_rim", M); return tuple(M @ Vector((0, 0, h + .15)))
def taut(t, a, b, ga, gb, thick=True):
    """The owner's line, two pixels wide, between two groups."""
    for d in ((.17, .1), (-.17, -.1)) if thick else ((0, 0),): line(t, [(a[0] + d[0], a[1] + d[1], a[2]), (b[0] + d[0], b[1] + d[1], b[2])], hide=.4); t.__dict__.setdefault("extra", {})[len(t.lines) - 1] = [None, [ga, gb], 0]
def rock_(a, start, rounds, p): return [((1, 0, 0), rounds, start, a, p), ((0, 1, 0), rounds, start + 90, a, p)]
def on_ball(C, r, lat, az): return (C[0] + r*cos(radians(lat))*cos(radians(az)), C[1] + r*cos(radians(lat))*sin(radians(az)), C[2] + r*sin(radians(lat)))
def ball(t, group, C, r, root_, n=20, belt="snow", low=-74, high=74):
    """A ball of heavy plates around C, with a belt that the cables hold and an opening below where the line goes in. root_: where its line comes from. Returns the place where the line ends."""
    z = 0; M = Matrix.Translation(C); way = (Vector(root_) - Vector(C)).normalized()
    la = [-74, -58, -42, -26, -9, 9, 26, 42, 58, 74]; R = [[(r*cos(radians(q))*cos(2*pi*k/n), r*cos(radians(q))*sin(2*pi*k/n), z + r*sin(radians(q))) for k in range(n)] for q in la]
    solid(t, group, "Under", R[:5], "t_dark", None, M, "t_hole"); w = lambda k, h: [(x*k/r, y*k/r, z + h) for x, y, _ in wheel(r, 0, n)]; h = r*.17; solid(t, group, "Belt", [w(r*1.06, -h), w(r*1.06, h)], "t_block", "t_rim", M, "t_hole"); solid(t, group, "Ball", R[5:], "t_hull", "t_hull", M)
    hoop_(t, group, w(r*1.07, h), belt, None, M, .15); hoop_(t, group, w(r*1.07, -h), "night", None, M, .15); hoop_(t, group, [tuple(Vector((0, 0, z)) + (Vector(v) - Vector((0, 0, z)))*1.012) for v in R[7]], "shade", None, M, .15)
    for k in range(0, n, 5 if r < 3 else 4):
        q = [tuple(Vector((0, 0, z)) + (Vector(v[(k + 2) % n]) - Vector((0, 0, z)))*1.012) for v in R[5:8]]; [seam(t, group, [i, j], "shade", None, M, .15) for i, j in zip(q, q[1:])]
    if r > 2:
        for k in range(n): u = 2*pi*(k + .5)/n; o = (cos(u), sin(u), 0); seam(t, group, [(r*1.07*o[0], r*1.07*o[1], z)]*2, "snow", o, M, .3)
    q = Vector(C) + way*r*.98; lantern("%d Root" % group, tuple(q), r*.26, r*.3); return tuple(q)
def well(t, g):
    """The well where the line of light comes out, and the wire."""
    solid(t, 0, "Well", [wheel(2.6, 0), wheel(2.0, g)], "t_block", None); p = Part("Mouth"); a, b = wheel(2.0, g), wheel(1.2, g)
    for i in range(20): j = (i + 1) % 20; p.face([a[i], a[j], b[j], b[i]], "t_rim")
    p.face([(x, y, g - .25) for x, y, _ in b], "pearl"); p.done(); hoop_(t, 0, a, "snow"); e = Vector((cos(radians(-60)), sin(radians(-60)))); line(t, [(*(e*1.15), g + .05), (*(e*2.05), g + .05), (*(e*2.62), .05)]); root(t, 2.6)
def moon_tower(t):
    """The approved tower: one moon on three cables."""
    t.motion = dict(centre=(0, 0, 0), groups={}); g = level(2); C, r = (0, 0, 9.0), 4.25; foot = (0, 0, g - .1); t.motion["groups"][1] = rock_(4.5, 0, 2, (0, 0, g)); taut(t, foot, ball(t, 1, C, r, foot, belt="faction"), 0, 1)       # the light on the belt is what a camera above the ball sees of it
    for b in (30, 150, 270): cable(t, [anchor(t, 7.9*cos(radians(b)), 7.9*sin(radians(b)), 1.2, 1.8), (r*1.08*cos(radians(b)), r*1.08*sin(radians(b)), C[2])], [0, 1])
    well(t, g)
