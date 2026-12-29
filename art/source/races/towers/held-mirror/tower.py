# Mirror: over the well of a stepped mesa hangs the same mesa once more, dark, smooth and upside down, as if the ground had an echo. It turns slowly and breathes with the light between the two. The fortress has built only the mesa below it, and the echo is larger than what it echoes.
# High: the echo itself has an echo: its upper part is cut free and turns the other way. As many hanging pieces as the rank it stops: one, two.
def materials(): fortress(); relic()
def build(t):
    turn(t, 0); base(t); high = t.kind == "high"; t.motion = dict(centre=(0, 0, 0), groups={}); G = t.motion["groups"]; k = .9 if high else .83; M = Matrix.Rotation(radians(-34), 4, "Z") @ Matrix.Scale(k, 4); q = lambda s, z: box(-s, s, -s, s, z); sq = lambda s: [(-s, -s), (s, -s), (s, s), (-s, s)]
    mesa(t, 0, -4.2, 4.2, -4.2, 4.2, 0, 1.5, M, lean=.2, bands=(), roof=False); mesa(t, 0, -2.9, 2.9, -2.9, 2.9, 1.5, 3.1, M, lean=.18, bands=(), roof=False, cuts=[("y", .3, .25, .8)]); shine(t, 0, sq(1.35), 2.9, 3.22, M)
    z = 4.3; e = 1.32 if high else 1.3; u = 1.12; A = [q(.75*e, z), q(1.5*e, z + 1.9*u)]; A2 = [q(1.85*e, z + 1.9*u), q(2.55*e, z + 3.8*u)]; B = [q(2.9*e, z + 3.8*u), q(3.5*e, z + 5.4*u), q(3.5*e, z + 6.2*u)]; d = 1.2 if high else 0; g = 2 if high else 1; solid_cut(t, 1, A, "a_dark", M, "steel", rim=True); solid_cut(t, 1, A2, "a_dark", M, "steel", rim=True); B = [[(x, y, v + d) for x, y, v in r] for r in B]; solid_cut(t, g, B[:2], "a_dark", M, "steel", rim=True)
    o, i, w = B[2], [(x*.5, y*.5, v) for x, y, v in B[2]], [(x*.42, y*.42, v - .55) for x, y, v in B[2]]; m = [(x*.76, y*.76, v + .03) for x, y, v in B[2]]; p = Part("%d Echo" % g); f = lambda *v: [tuple(M @ Vector(x)) for x in v]
    for a in range(4): b = (a + 1) % 4; p.face(f(B[1][a], B[1][b], o[b], o[a]), "a_dark"); p.face(f(o[a], o[b], i[b], i[a]), "a_dark"); p.face(f(i[a], i[b], w[b], w[a]), "a_void")
    p.face(f(*w), "pearl"); p.done(); [seam(t, g, [a, b], "pale", None, M, .15) for a, b in zip(o, o[1:] + o[:1])]; [seam(t, g, [a, b], "faction" if high else "dusk", None, M, .15) for a, b in zip(m, m[1:] + m[:1])]; r_ = lambda s, v: tuple(M @ Vector((s, 0, v)))
    if high: shine(t, 1, sq(2.0*e), z + 3.7*u, z + 3.8*u + 1.3, M); G[2] = [((0, 0, 1), -1, 0), ("lift", 2, 180, .6)]
    shine(t, 1, sq(.6*e), z - .12, z + .1, M); G[1] = [((0, 0, 1), 1, 0), ("lift", 2, 0, .6)]
    for d_ in (-.16, .16): line(t, [tuple(M @ Vector(v)) for v in ((1.3, d_, 3.16), (2.6, d_, 3.16), (2.95, d_, 1.56), (3.85, d_, 1.56), (4.28, d_, .05))], hide=.4)
    e = M @ Vector((4.3, 0, 0)); X, Y = shown(e.x, e.y)
    for k_ in gates(t): U, V = gate(t, k_); trail(t, [(X, Y), *stair(X, U, V, [r for r in STEPS["near"] if r > Y + .5] or [max(Y + .2, V - 1.2)])])
