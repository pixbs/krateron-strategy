# Swirl: a wall that begins flat in the ground, runs round a court in one sweep, rises higher and higher and ends in a tall leaning blade. Its outer side flows out over the ground, ribs with lit slits open where it is high; one line of the owner's light climbs along its crest to the tip. In the court there is room for a unit.
# As heavy to the eye as the other five towers (weight.mjs): tight and steep, not spread over the tile.
# High: a second wall rises inside against the first, higher still, and turns the other way. As many lit crests as the rank it stops: one, two.
def materials(): capital_shells(); grown()
def wall(t, group, R, H, hand, a0, sweep_=330, wide=2.6, rise=1.35, thick=.55):
    n = 44; ang = lambda s: radians(a0 + hand*sweep_*s); h = lambda s: .3 + H*s**rise*min(1, .25 + s*3); rt = lambda s: R - .5 - .9*s; rb = lambda s: rt(s) + (.25 + wide*s**.7); ws = (0, .06, .14, .24, .36, .5, .66, .83, 1.0)
    gill = lambda i: 20 < i < 40 and i % 4 == 0; low = lambda s: .62
    def outer(s, w):
        i = round(s*n); r = rt(s) + (rb(s) - rt(s))*(1 - w)**2.4; d = .75*max(0, 1 - w/.6)**.5 if gill(i) else 0; ex = .35 if (20 < i < 41 and i % 4 == 2 and w < .1) else 0; r = max(rt(s) - .1, r - d*(rb(s) - rt(s))*.75) + ex; return (r*cos(ang(s)), r*sin(ang(s)), h(s)*w)
    inner = lambda s, w: ((rt(s) - thick - .35*s*sin(pi*w))*cos(ang(s)), (rt(s) - thick - .35*s*sin(pi*w))*sin(ang(s)), h(s)*w); p = Part("%d Wall" % group); S_ = steps_(n); O, I = ([[f(s, w) for w in ws] for s in S_] for f in (outer, inner))
    for i in range(n):
        for j in range(len(ws) - 1):
            dark = (gill(i) or gill(i + 1)) and ws[j] < .5; p.face([O[i][j], O[i + 1][j], O[i + 1][j + 1], O[i][j + 1]], "hollow" if dark else "tall"); p.face([I[i][j], I[i][j + 1], I[i + 1][j + 1], I[i + 1][j]], "g_vio")
        p.face([O[i][-1], O[i + 1][-1], I[i + 1][-1], I[i][-1]], "cut")
    for j in range(len(ws) - 1): p.face([O[-1][j], O[-1][j + 1], I[-1][j + 1], I[-1][j]], "tall")
    p.done(); chain(t, group, [lerp(o[-1], i[-1], .3) for o, i in zip(O, I)], "faction", .35)
    for i in range(n + 1):
        if gill(i): chain(t, group, O[i][:6], "faction", .35)
    for w in (6, 7): chain(t, group, [o[w] for o in O[26:]], "pale", .12)
    for i in (41, 42):
        for w in (.62, .72, .82): s = i/n; v = outer(s, w); d = Vector((cos(ang(s)), sin(ang(s)), 0)); seam(t, group, [tuple(Vector(v) + d*.06)]*2, "shade", tuple(d), None, .3)
def build(t):
    turn(t, 0); base(t); high = t.kind == "high"; t.motion = dict(centre=(0, 0, 0), groups={1: [((0, 0, 1), 1, 0)], 2: [((0, 0, 1), -1, 0)]}); q = wheel(4.6 if not high else 6.0, .04, 30)
    wall(t, 1, 5.2 if not high else 6.05, 13.65 if not high else 13.0, 1, 60, 325, 3.0, .85 if not high else 1.0, .8)
    if high: wall(t, 2, 3.5, 18.2, -1, 250, 310, 1.8, 1.0, .7)
    q = wheel(8.0 if not high else 8.8, .04, 40); line(t, [*q, q[0]], hide=.3); root(t, 8.0 if not high else 8.8)
