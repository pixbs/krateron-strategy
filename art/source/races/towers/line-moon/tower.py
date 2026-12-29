# Moon: a heavy ball that wants to fly, like a small moon caught on a leash. It strains away from the ground on one line of the owner's light; three taut cables hold its belt to three blocks. It sways as if the sky pulled at it.
# High: the moon under a net of ropes, tied down to five blocks, open in front where the line of light comes up. Below the net half a shell of black armour goes round it, so it waxes and wanes, and the edge of the shell burns. As many lights as the rank it stops: one, two.
# Never two balls side by side (the owner, 2026-12-28).
def materials(): moor()
def build(t):
    turn(t, 0); base(t)
    if t.kind != "high": return moon_tower(t)
    t.motion = dict(centre=(0, 0, 0), groups={}); G = t.motion["groups"]; g = level(2); foot = (0, 0, g - .1); C, r = (0, 0, 9.6), 4.27; ro, ri, net = r*1.16, r*1.08, r*1.2
    G[1] = rock_(3, 0, 2, (0, 0, g)); G[2] = [((0, 0, 1), 1, 55), *G[1]]; taut(t, foot, ball(t, 1, C, r, foot), 0, 1)
    # the shell
    la = [-24, -10, 5, 20, 35, 50, 65, 78, 89]; az = [-88 + 176*k/12 for k in range(13)]; o, i = ([[on_ball(C, q, a, b) for b in az] for a in la] for q in (ro, ri)); lip = [[on_ball(C, r*1.23, a, b) for b in az] for a in la]; p = Part("2 Shell")
    for u in range(len(la) - 1):
        for v in range(12): p.face([o[u][v], o[u][v + 1], o[u + 1][v + 1], o[u + 1][v]], "t_dark"); p.face([i[u][v], i[u + 1][v], i[u + 1][v + 1], i[u][v + 1]], "t_hole")
        for v in (0, 12): p.face([lip[u][v], lip[u + 1][v], i[u + 1][v], i[u][v]], "pearl")
    for v in range(12): p.face([o[0][v], o[0][v + 1], i[0][v + 1], i[0][v]], "t_rim")
    p.done()
    for a, b in zip(o[0], o[0][1:]): seam(t, 2, [a, b], "pale", None, None, .15)
    # the net: light where it lies on the ball, dark where it runs down before the snow
    for b in range(0, 360, 60):
        eye = b != 300 and anchor(t, 8.5*cos(radians(b)), 8.5*sin(radians(b)), 1.05, 1.7); way = [on_ball(C, net, q, b) for q in (82, 66, 50, 34, 18, 4)]; cable(t, way if b != 300 else way[:4], [1]*(6 if b != 300 else 4), "pale", "night", .3); cable(t, [way[-1], eye], [1, 0], "night", None, .35) if eye else None
    h = [on_ball(C, net, 40, a) for a in range(0, 361, 20)]; line(t, h, "pale", below="night", hide=.3); t.extra[len(t.lines) - 1] = [None, 1, 0]
    for v in (0, 12):                                                            # the burning edge, over the ropes
        for k in (1.17, 1.22): [seam(t, 2, [on_ball(C, r*k, a, az[v]), on_ball(C, r*k, b, az[v])], "faction", None, None, .35) for a, b in zip(la[:-1], la[1:-1])]
    p = Part("1 Knot"); p.loft([[(x, y, C[2] + net*.985) for x, y, _ in wheel(1.2, 0, 8)], [(x, y, C[2] + net*1.08) for x, y, _ in wheel(.85, 0, 8)]], "t_block", "t_rim"); p.done(); well(t, g)
