# Blade on a platform: a cold pale blade hangs point down over a well of light, cut through, light in the cut. The keep has laid one folded black plate under it, six-sided, the same from all sides, on a slit of light. Nothing touches the blade.
# High: a longer blade with two cuts, a second plate on the first. As many cuts as the rank it stops: one, two.
def materials(): keep_(); relic()
LEFT, RIGHT = [(0, 0), (.54, -3.1), (1, -2.6)], [(0, 0), (.42, 2.5), (1, 3.0)]; FOLD, DEEP = [(0, 0), (.5, -.4), (1, .5)], [(0, 0), (.5, 1.7), (1, 1.4)]
def of(way, u):
    u = min(max(u, 0), 1)
    for (a, x), (b, y) in zip(way, way[1:]):
        if u <= b: return x + (y - x)*(u - a)/(b - a)
def blade_(t, G, M, z0, L, k, cuts, m="a_cold"):
    slope, gap = -.3, .85; F = M @ Matrix.Translation((0, 0, z0))
    def section(u, s): return [(of(x, u + s*slope*of(x, u)*k/L)*k, y*of(DEEP, u + s*slope*of(x, u)*k/L)*k, (u + s*slope*of(x, u)*k/L)*L) for x, y in ((LEFT, 0), (FOLD, -1), (RIGHT, 0), (FOLD, 1))]
    bounds = [0, *cuts, .9]
    for i, (a, b) in enumerate(zip(bounds, bounds[1:])):
        up = gap*i; us = [a] + [u for u in (.42, .5, .54) if a + .02 < u < b - .02] + [b]; R = [[(x, y, z + up) for x, y, z in (section(u, 1 if u in cuts else 1.5 if u == .9 else 0) if u else [(0, 0, 0)]*4)] for u in us]; f = []
        for q, w in zip(R, R[1:]): f += [[q[j], q[(j + 1) % 4], w[(j + 1) % 4], w[j]] if q[0] != q[1] else [q[0], w[(j + 1) % 4], w[j]] for j in range(4)]
        g = i + 1; plates(t, g, "Blade", f + [R[-1]] + ([R[0]] if a else []), m, F); edges_(t, g, [(q[j], w[j]) for q, w in zip(R, R[1:]) for j in (1, 3)], "snow", F); e = R[-1]; b == .9 and edges_(t, g, [(e[j], e[(j + 1) % 4]) for j in range(4)], "snow", F); G[g] = [((0, 0, 1), 1, 15), ("lift", 2, 0, .5), ("lift", 2, 90, .4*i)]
        if a: q = [(x*.9, y*.9, z + up) for x, y, z in section(a, 1)]; p = Part("%d Cut" % g); p.loft([[tuple(F @ Vector((x, y, z - gap - .5))) for x, y, z in q], [tuple(F @ Vector((x, y, z + .02))) for x, y, z in q]], "pearl", "pearl", "pearl"); p.done()
def build(t):
    turn(t, 0); base(t); high = t.kind == "high"; t.motion = dict(centre=(0, 0, 0), groups={}); G = t.motion["groups"]; before = len(S.parts), len(getattr(t, "lines", ())); M = Matrix.Rotation(radians(-60), 4, "Z"); L = 11.6 if high else 10.0; kb = 1.2 if high else 1.0; cuts = (.38, .68) if high else (.62,)
    d = plinth(t, M, 5.4)
    if high: q = lambda r, z: hexa_(r, z); shine(t, 0, [(x, y) for x, y, _ in q(3.95, 0)], d - .1, d + .12, M); shine(t, 0, [(x, y) for x, y, _ in q(3.2, 0)], d - .1, d + .55, M); ledge_(t, 0, q(3.35, d + .5), q(3.5, d + .8), "s_keep", M); ledge_(t, 0, q(3.5, d + .8), q(2.6, d + 1.5), "s_keep", M); plates(t, 0, "Deck", [q(2.6, d + 1.5)], "s_dusk", M); rim_(t, q(2.6, d + 1.5), "frost", M); d += 1.5
    shine(t, 0, [(x, y) for x, y, _ in hexa_(2.1 if high else 2.5, 0)], d - .2, d + .1, M); blade_(t, G, M, d + .7, L, kb, cuts); k = .93 if high else .865; shrink(t, k, *before); e = M.to_3x3() @ Vector((k, 0, 0)); line(t, [(e.x*4.75, e.y*4.75, 1.2*k), (e.x*5.0, e.y*5.0, .05)], hide=.8); root(t, 5.0*k)
