# The sea: black water under hexagonal plates of ice, crowded and pale along the shore, blue where they sink, gone further out. 0: open; 1: an iceberg,
# a flat table, and a piece that broke off.
VARIANTS = 2
LANDS = ("capital", "town", "field", "forest", "land")
def materials():
    mat("deep", "night"); top("deep", soft=True, joint="night night"); mat("sunk", "night night night shade"); top("sunk", soft=True, joint="night night")
    mat("thin", "night shade shade glacier"); top("thin", soft=True, joint="night night"); mat("berg", "shade glacier glacier snow"); top("berg")
def ice(t, x, y):
    """What lies on the water at a place: 'thin', 'sunk' or None. It depends on the world and the shore alone, so that two tiles agree on the plates between them. Pale ice
    keeps to the shore, and there is none at the end of the map: it has the colour of the sky and would look like a hole."""
    if any(t.near[k] is None and DIRS[k] @ (x, y) > APOTHEM - 1.2 for k in range(6)): return None
    X, Y = place(t, x, y); shore = max(0, 1 - apart(t, x, y, LANDS)/6); much = noise2(X/9 + 1.7, Y/9 + 4.2, 3)*.7 + dice(t, x, y, 7)*.3 + .55*shore
    return "thin" if much > .78 and shore > .2 else "sunk" if much > .6 else None
def build(t):
    p = Part("Ground"); p.face(ring(ngon(6, TILE_R + .004), t.top), "deep"); p.done(); sides(t); comb = PLATES.of(t)
    m = {c: ice(t, *comb.centre(c)) for c in comb.cells(t)}; m = {c: v for c, v in m.items() if v}
    if m: Stand(t, {c: 0 for c in m}, comb, m, breathe=0).build()
    if t.variant:
        q = lambda k: dice(t, 0, 0, k); x, y = plan((q(8) - .5)*8, (q(9) - .5)*4); a = radians((63, 153, 243, 333)[int(q(20)*4)] + 24*q(21) - 60*t.rot); p = Part("Iceberg")
        def table(x, y, r, k, h): p.extrude(hexplan([r*(.85 + .35*q(k + i)) for i in range(6)], x, y), t.top - .1, t.top + h, "berg")
        table(x, y, 2.9, 0, .95); table(x + 6.6*cos(a), y + 6.6*sin(a), 1.1, 10, .5); p.done()                                  # and a piece that broke off, always on a diagonal of the picture
    hx = ngon(6, TILE_R)
    for k in range(6):                                                           # where the world ends the water ends in a rim of ice
        if t.near[k] is None: line(t, [(*hx[k-2], t.top), (*hx[k-1], t.top)], "glacier", wall=k)
