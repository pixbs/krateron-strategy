# The field of the tether race: low rows of crop that swing in even waves, with a pale back between two dark flanks. In the middle of the row behind the light stands a post, and from post to post a thin cable runs over the rows.
# One plan for the whole land, see joined.py: waves run on over every border, and the cable goes on to the next tile of the field on the right. 0: a slim pylon with a gap in the row behind it. 1: a low post, a gap in the row in front.
from itertools import takewhile
VARIANTS = 2
exec(compile(open(S.dir + "../joined.py", encoding="utf-8").read(), "joined.py", "exec"))
END, STEP, LONG, WAVE = 21, HALF/5, HALF/12, 1.1                                 # half the light of a lone field; from row to row; a piece of a row; how far a row swings
ACROSS = (1.75, 0), (1.25, 2), (-1.25, 2), (-1.75, 0)                            # a row from its front foot to its back one: px from its middle, px high
AT = -HALF/5                                                                 # where the posts stand: in the path behind the light, where no row lies
def own(n): return "tether_field_" + n
def materials():
    for n, c in dict(flank="dusk", crest="pale", mast="steel").items(): mat(own(n), emit=c, power=0); top(own(n), loose=True)
    mat(own("block"), "dusk steel frost frost"); top(own("block"), loose=True)
def q(X, Y, n): return (*plan(X, Y), n*PZ)
def swing(X): return WAVE*sin(X/HALF*2*pi)
def gap(t, n, X, Y): return abs(Y - (2*STEP if t.variant else -2*STEP)) < 1 and (3 < X < 13 if t.variant else abs(X) < 8)       # the missing pieces: before the light, or behind the pylon
def crop(t, p):
    for n, Y in rows(t, STEP, skip=(0, 4)):
        def there(i): x = [(i + e)*LONG for e in (0, 1)]; m = (i + .5)*LONG; return all(room(t, X, Y + swing(X) + d) > .5 for X in x for d in (-1.75, 1.75)) and not (mine(t, m, Y) and gap(t, n, m, Y))
        for i in range(-13, 13):
            if not mine(t, (i + .5)*LONG, Y) or not there(i): continue
            if sum(1 for _ in takewhile(there, range(i, 14))) + sum(1 for _ in takewhile(there, range(i, -15, -1))) < 5: continue          # never a crumb of a row
            a, b = ([q((i + e)*LONG, Y + swing((i + e)*LONG) + d, h) for d, h in ACROSS] for e in (0, 1))
            for j, w in enumerate(("flank", "crest", "flank")): p.face([a[j], b[j], b[j+1], a[j+1]], own(w))
            if not there(i - 1): p.face(a[::-1], own("flank"))
            if not there(i + 1): p.face(b, own("flank"))
HEAD = {0: (0, AT, 7), 1: (0, AT, 4)}                                       # the top of the mast of each variant
def anchor(t):
    p = Part("Anchor"); x, y, n = HEAD[t.variant]
    if t.variant: p.extrude([plan(X, AT + Y) for X, Y in ((-2, 1.2), (2, 1.2), (2, -1.2), (-2, -1.2))], 0, level(1), own("block")); line(t, [q(0, AT, 1), q(0, AT, n)], "night")
    else:
        foot = lambda r, z: [(*np.add(plan(x, y), (r*cos(radians(a)), r*sin(radians(a)))), z*PZ) for a in (30, 90, 150, 210, 270, 330)]
        p.loft([foot(1.25, 0), foot(1.05, 1.5), foot(.42, 1.6), foot(.34, n)], lambda j, i: own("block") if j != 1 else own("crest"), own("block")); p.box(*plan(x, y), n*PZ, 1.1, 1.1, 1*PZ, own("block"))
    p.done()
def cable(t):
    """From the top of the mast to the next one on the right, or down to a small block where the field ends; the first one of a row holds its mast with a rope to the left as well."""
    a = HEAD[t.variant]; C = lambda *w: line(t, [q(X, Y, n) for X, Y, n in w], "steel", hide=1.2)
    r = behind(t, 2) if mate(t, 2) else None
    if r: X, Y, n = HEAD[r.variant % 2]; b = (X + 2*HALF, Y, n); C(a, *(tuple(lerp(a, b, s)[:2]) + (lerp(a, b, s)[2] - 5*s*(1 - s),) for s in (.25, .5, .75)), b)
    for s in ([] if r else [1]) + ([] if mate(t, 5) else [-1]): X = s*15; p = Part("Block"); p.extrude([plan(X + u, AT + v) for u, v in ((-1.5, 1.2), (1.5, 1.2), (1.5, -1.2), (-1.5, -1.2))], 0, level(2), own("block")); p.done(); C(a, (X, AT, 2.4))
def build(t):
    turn(t, 0); base(t); light(t, END); p = Part("Rows"); crop(t, p); p.done(); anchor(t); cable(t)
def paint(idx, G, t, m): masts(idx, G, t)
