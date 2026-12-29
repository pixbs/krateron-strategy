# Eye on pillars: a few large columns of basalt have been raised out of the ground, close together, no two of one height. In their middle is a well of light, and high over them, held by nothing but the light, the rings turn.
# High: a third ring, higher columns. As many lit rims as the rank it stops: one, two.
def materials(): eye_tones()
def build(t):
    turn(t, 0); base(t); high = t.kind == "high"; t.motion = dict(centre=(0, 0, 0), groups={}); r = 1.5; d = r*sqrt(3); k = .59 if high else .64; R = (8.8 if high else 6.8)*k; h = 2 if high else 0
    pipes(t, [(*polar(d, a), n + (h if n > 4 else 0)) for a, n in ((30, 7), (90, 10), (150, 8), (210, 5), (270, 2), (330, 3))] + [(*polar(3*r, a), n) for a, n in ((120, 5),)], r); hot_well(t, r, 2); C = level(10 + h) + .3 + R*.866; eye_art(t, C, k, high); t.motion["centre"] = (0, 0, C)
    for s in (-.12, .12): line(t, [(s, s, level(2)), (s, s, C - 1.6*k)], hide=.4)
