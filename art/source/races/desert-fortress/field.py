# The field "Desert fortress": low blocks of stone in a strict grid of diagonal rows on a paved bed, and one long channel of pale water with the light of the field in it.
# One plan for the whole land, see joined.py: bed, blocks and channel run on over every border; the bed ends in whole slabs, the channel with a gate house or a wall. 0: every block stands. 1: a long tank for two of them.
VARIANTS = 2
exec(compile(open(S.dir + "../joined.py", encoding="utf-8").read(), "joined.py", "exec"))
ROW, COL = HALF/5, HALF/3                                                        # from row to row and from block to block. Each row starts one ROW further left than the one behind it: so the blocks stand in diagonals
WIDE, DEEP, HIGH = 4.2, 1.35, 2                                                  # width of a block, half its depth, its height
END = 18
def materials():
    for name, tones in dict(
        fort_wall="dusk pale snow snow", fort_lip="steel pale snow snow", fort_cornice="night dusk dusk dusk",      # as in the capital
        fort_block="dusk shade pale pale", fort_bed="steel steel steel steel", fort_rim="shade steel frost frost", fort_water="glacier pale pale pale").items(): mat(name, tones); top(name, loose=True)
def box(a, b, c, d): return [plan(X, Y) for X, Y in ((a, d), (b, d), (b, c), (a, c))]
TANK = (-9, 8, ROW - 1.8, ROW + 1.8)                                     # left, right, back, front
def build(t):
    turn(t, 0); base(t); light(t, END)
    p = Part("Bed"); q = Part("Grid"); free = lambda a, b, c, d: fits(t, ((a, c), (b, c), (b, d), (a, d)), .42)
    for n, Y in rows(t, ROW, skip=(0,)):
        for k in range(-8, 9):
            X = (k + .5)*COL - Y; a, b, c, d = X - COL/2, X + COL/2, Y - ROW/2, Y + ROW/2
            if not mine(t, X, Y) or not free(a, b, c, d): continue
            p.face([(*v, .02) for v in box(a, b, c, d)], "fort_bed"); A, B, C, D = TANK
            if clear(t, X, Y, 3.2, 1.8) and not (t.variant and A - 1.4 < X < B + 1.4 and C - 1 < Y < D + 1): q.extrude(box(X - WIDE/2, X + WIDE/2, Y - DEEP, Y + DEEP), 0, level(HIGH), "fort_block")
    q.done(); w = Part("Channel"); step = COL/2; ok = lambda i: free(i*step, (i + 1)*step, -ROW/2, ROW/2)
    for i in range(-7, 7):
        if not mine(t, (i + .5)*step, 0) or not ok(i): continue
        a, b = i*step, (i + 1)*step; w.face([(*v, .04) for v in box(a, b, -ROW/2, ROW/2)], "fort_water")
        for y in (-ROW/2, ROW/2): w.extrude(box(a, b, y - .5, y + .5), 0, level(1), "fort_rim")
        if not ok(i - 1): w.extrude(box(a, a + 1.4, -ROW/2, ROW/2), 0, level(1), "fort_rim")
        if not ok(i + 1): house(t, b - 5)
    if t.variant and free(*TANK): A, B, C, D = TANK; w.extrude(box(A, B, C, D), 0, level(1), "fort_rim"); w.face([(*v, level(1) + .02) for v in box(A + 1.3, B - 1.3, C + 1, D - 1)], "fort_water")
    w.done(); p.done()
def house(t, X):
    """The gate at the right end of a channel: the light runs into it."""
    p = Part("Gate"); rows_ = ("fort_wall", "fort_cornice", "fort_lip"); q = lambda n: box(X + .012*n, X + 6 - .012*n, -3.6, 3.6)
    p.loft([[(*v, level(n)) for v in q(n)] for n in (0, 4, 5, 6)], lambda k, i: rows_[k], "fort_wall"); p.done()
    for u in (1.8, 4.2):
        for y, w in ((3.6, 0), (-3.6, 3)): line(t, [(*plan(X + u, y), level(1)), (*plan(X + u, y), level(2.7))], "night", hide=.6)
def paint(idx, G, t, m): masts(idx, G, t)
