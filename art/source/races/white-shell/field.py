# The field "White shell": furrows that sweep from one light to the next in even curves, like the growth lines of a shell. Each is a low rib with a pale back between two dark flanks, so it reads from every side
# and on every ground. In every second tile a slim white pod lies across them behind the light.
# One plan for the whole land, see joined.py: a rib runs on over the borders and is cut straight where the field ends. 0: with the pod. 1: ribs only.
from itertools import takewhile
VARIANTS = 2
exec(compile(open(S.dir + "../joined.py", encoding="utf-8").read(), "joined.py", "exec"))
END = 20                                                                         # half the length of the light of a field that stands alone, px
EVERY, BEND, CUTS = HALF/3, 9, 14                                                # from rib to rib; how far a rib swings to the right on its way; into so many pieces it is divided from light to light
ACROSS = (-2.7, 0), (-1.8, 1.5), (1.8, 1.5), (2.7, 0)                            # a rib from its left foot to its right one: px from its middle, px high
FREE = 2.4                                                                       # so many px beside the light stay free
POD = (-15, -5.2), (13, -8.4), 2.3, 5                                            # tip, tip, half the width, height
TONES = dict(flank="shade", crest="pale", ring="steel", front="frost", side="frost", top="snow", back="pale")
def materials():
    for k, c in TONES.items(): mat("bed_" + k, " ".join([c]*4), emit=c, power=0); top("bed_" + k, loose=True)
def swing(Y): s = Y/HALF % 1; return BEND*sin(pi*s)
def cut(t, s, more=0):
    (X, Y), (U, V), wide, high = POD; k = sin(pi*s**.9) if 0 < s < 1 else 0; x, y = X + (U - X)*s, Y + (V - Y)*s; return [(*plan(x, y + d*(wide*k + more)), h*high*k*PZ) for d, h in ((1, .3), (.7, .75), (0, 1), (-.7, .75), (-1, .3))]
def beside(t, X, Y):
    """Whether a place lies on the pod or right beside it: no rib stands there."""
    if t.variant: return False
    (a, b), (c, d), wide, _ = POD; u, v = c - a, (d - b)/UP; x, y = X - a, (Y - b)/UP; s = min(1, max(0, (x*u + y*v)/(u*u + v*v))); return math.hypot(x - s*u, y - s*v) < 1.3 + wide/UP*sin(pi*(.12 + .76*s))
def ribs(t, p):
    step = (HALF - 2*FREE)/CUTS; m = 7; z = [h*PZ for _, h in ACROSS]
    for band in (-1, 0):
        lines = [band*HALF + FREE + i*step for i in range(CUTS + 1)]
        for k in range(-m, m + 1):
            X = (k + .5)*EVERY; at = [[(X + swing(Y) + a, Y) for a, _ in ACROSS] for Y in lines]; ok = [fits(t, [at[i][0], at[i][-1], at[i+1][0], at[i+1][-1]]) and not any(beside(t, *at[j][n]) for j in (i, i + 1) for n in (0, 3)) for i in range(CUTS)]
            ok = [o and sum(1 for _ in takewhile(bool, ok[i:])) + sum(1 for _ in takewhile(bool, ok[i::-1])) > 3 for i, o in enumerate(ok)]          # never a crumb of a rib
            for i in range(CUTS):
                if not ok[i] or not mine(t, X + swing(lines[i] + step/2), lines[i] + step/2): continue
                a, b = ([(*plan(*q), h) for q, h in zip(at[j], z)] for j in (i, i + 1))
                for j, w in enumerate(("flank", "crest", "flank")): p.face([b[j], b[j+1], a[j+1], a[j]], "bed_" + w)
                if i == 0 or not ok[i-1]: p.face(a[::-1], "bed_flank")
                if i == CUTS - 1 or not ok[i+1]: p.face(b, "bed_flank")
def pod(t, p):
    n = 16; rows = [cut(t, i/n) for i in range(n + 1)]
    for a, b in zip(rows, rows[1:]):
        for i, w in enumerate(("front", "top", "side", "back")): p.face([a[i], b[i], b[i+1], a[i+1]], "bed_" + w)
    out = [cut(t, i/n, .9) for i in range(n + 1)]; p.extrude([q[0][:2] for q in out] + [q[-1][:2] for q in out[::-1]], 0, 1.7*PZ, "bed_ring")     # its dark bed: so white stands clear of white
    for s in (.44, .54, .64):                                                    # an even row of windows on both sides
        for a, b in (0, 1), (4, 3): c = cut(t, s); q = lerp(c[a], c[b], .8); line(t, [q, q], "shade", only="near", hide=.4)
def build(t):
    turn(t, 0); base(t); p = Part("Furrows"); ribs(t, p); p.done(); p = Part("Pod"); None if t.variant else pod(t, p); p.done(); light(t, END)
def paint(idx, G, t, m): masts(idx, G, t)
