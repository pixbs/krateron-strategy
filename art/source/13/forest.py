# The forest: what nobody tends. Needles of bare basalt, black on the left, blue on the right, and only the last pixels of a tip are white. They grow in bundles, like crystals from
# one root: the tallest in the middle, lower ones close around it, bare dark ground between the bundles. This ground runs on into the next forest, so that several tiles make one
# wood. 0: a crowd around one giant. 1: the wood falls away from the giant on the left to low needles on the right, where a bay of three or four floor cells stays bare. Beside a
# capital the wood gets lower and ends before its foot: the outline of the city comes first.
VARIANTS = 2
def materials():
    mat("forest_rock", "night shade night shade"); top("forest_rock", loose=True)            # basalt that carries no snow
    mat("forest_tip", "night snow night snow"); top("forest_tip", loose=True)                # the end of a needle

# Bundles as {(X, Y): height}, the leader first, in pixels of the main picture, right and down from the middle of the tile. X is a multiple of 3, and X/3 + Y is even: these points
# are one regular lattice that looks the same from all six sides, so that a needle covers half of the one behind it or all of it, never a slice of a pixel. One or two steps apart,
# the black sides of a bundle join at the foot and part into points. A needle straight behind its leader (Y - 2) is hidden here and makes a dark shoulder when the tile is turned.
# Before you move a bundle, look at all six turns: two of them in one column make a pole.
CROWD = [
    {(9, -7): 19, (6, -8): 15, (3, -7): 11, (12, -4): 8},                                    # the giant
    {(-15, -7): 15, (-12, -6): 11, (-18, -8): 8}, {(18, 4): 14, (15, 3): 11, (18, 6): 7},    # left and right
    {(-3, 1): 13, (-9, 1): 9}, {(3, 9): 12, (0, 8): 9, (6, 10): 7}, {(-12, 8): 12, (-9, 9): 8},                    # middle and front
    {(0, -14): 9}, {(21, -7): 9}, {(-21, -1): 9}]
FALL = [
    {(-9, -7): 19, (-6, -6): 14, (-12, -8): 10, (-9, -9): 15},                               # the giant
    {(6, -8): 12, (3, -9): 9, (6, -6): 7}, {(0, 2): 12, (3, 3): 9, (-3, 1): 7, (0, 0): 8},   # behind and middle
    {(-21, 1): 13, (-21, -1): 10}, {(-12, 10): 13, (-9, 11): 9, (-15, 7): 7, (-12, 8): 10}, {(-15, 3): 8},         # left
    {(6, 12): 10, (6, 10): 7}, {(0, 14): 7}, {(21, -3): 9, (21, -1): 7}, {(15, -7): 7}, {(15, 1): 7}, {(18, 6): 7}]                     # around the bay
LEAN = {(-12, -6): 2, (18, 4): 2}, {(-6, -6): 2}                                             # how far to the right the tip stands out; only tall ones, low ones turn into hooks

def build(t):
    base(t); patch(t, FLOOR.of(t).cells(t, also=("forest",)), "bare"); p = Part("Growth"); t.tips = []
    for (X, Y), n in (q for bundle in (CROWD, FALL)[t.variant] for q in bundle.items()):
        d = apart(t, *plan(X, Y), ("capital",)); n = round(n*min(1, .4 + .05*d)) + .25       # a bundle beside a capital is lower as a whole, not cut to one height
        if n < 5 or d < 3.5: continue
        r = (6.3 if n > 15 else 5.6 if n > 12 else 4.8)*PX/1.732; h = n*PZ; tip = .66*r; z = h - 2.2*tip; s = z - PZ            # snow begins one pixel below the point
        (x, y), (u, v) = plan(X, Y), plan(LEAN[t.variant].get((X, Y), 0)*(d > 9), 0); foot, neck = r*1.02, tip + (r*1.02 - tip)*PZ/(z + .2)
        ends = [ring(ngon(6, q, x + u*k/h, y + v*k/h), k) for q, k in ((foot, -.2), (neck, s), (tip, z), (.02, h))]
        p.loft(ends[:2], "forest_rock", False); p.loft(ends[1:], "forest_tip"); t.tips.append(complex(x + u, y + v))
    p.done(); hx = ngon(6, TILE_R)
    for k in range(6):                                           # above a cliff the last pixels of the ground are a line of snow, or the dark floor melts into the dark wall
        if t.near[k] in (None, "sea"): line(t, [(*np.subtract(lerp(hx[k-2], hx[k-1], i/13), DIRS[k]*.3), 0) for i in range(14)], "snow", wall=k)

def paint(idx, G, t, m):
    """Rules that draw() has for roofs, here for points. The sunny side of a point in a cast shadow is as blue as the wall below it, not black. Where a needle in front leaves only one
    pixel of a black side, that pixel goes blue; and a needle of which only the edge of its point shows behind another one vanishes, or a thin line or a white fleck would float there.
    A cap of snow goes blue as a whole when its point is in the shade, or stands before white ground, where the needle would lose its outline. Its lower edge is flat, or it looks like
    a pennant. What is left of the sunny side of a needle beside the white tip in front of it vanishes, too, if it hangs on nothing dark. Single pixels that are left over
    take the colour of the pixel below them, as in tidy(); one that caught the light of an antenna in front of the wood goes blue again."""
    flat = lambda a: a.reshape(G.h, G.w); night, shade, snow, nz = colour("night"), colour("shade"), colour("snow"), G.N[:, 2]; front = (G.t if G.t[2] < .99 else -G.u)*(1, 1, 0)
    close = G.ppu >= 2 and G.t[2] < .9; far, at = flat(G.depth), flat(G.L[:, 0] + 1j*G.L[:, 1]); rock, tip = (m & flat(G.mat == S.mats[k].id) for k in ("forest_rock", "forest_tip"))
    sunny = flat((nz > .3) & (nz < .8) & (G.N @ (front/np.linalg.norm(front)*.743 + G.r*.669) > .5*np.sqrt(np.clip(1 - nz**2, 0, 1))))                   # as in tones()
    idx[(rock | tip) & sunny & (idx == night)] = shade
    def thin(): c = np.pad(idx, 1, mode="edge") == night; idx[rock & close & (idx == night) & ~c[1:-1, :-2] & ~c[1:-1, 2:]] = shade
    thin(); y, x = np.nonzero(tip); who = np.abs(at[y, x][:, None] - np.array(t.tips)).argmin(1); count = lambda q: np.bincount(who[q], minlength=len(t.tips))
    tone, sun = idx[y, x], sunny[y, x]; lit, dark = tone == snow, tone == night; own, cap, side = np.full((3, G.h + 2, G.w + 2), -1)
    for a, q in ((own, lit | True), (cap, lit), (side, dark)): a[y[q] + 1, x[q] + 1] = who[q]                 # whose point, whose snow, whose black side each pixel is
    edge = white = rim = clear = 0
    for v, u in ((y, np.minimum(x + 1, G.w - 1)), (np.maximum(y - 1, 0), x), (y, np.maximum(x - 1, 0))):       # what lies to the right of a point, above it and to the left
        q = own[v + 1, u + 1] != who; rim = rim + count(q); clear = clear + count(q & (idx[v, u] != shade) & (idx[v, u] != night)); q &= lit & (u >= x)
        edge = edge + count(q); white = white + count(q & (idx[v, u] == snow) & (far[v, u] - far[y, x] > .8))
    c = np.pad(rock & (idx == night), ((0, 1), (1, 1))); body = (side[y + 1, x] == who) | (side[y + 1, x + 2] == who) | c[y + 1, x] | c[y + 1, x + 1] | c[y + 1, x + 2]
    gone = close & (clear < .3*rim) & ((count(dark & body) == 0) | (count(dark) < .5*count(lit)))
    blue = (count(sun & (tone == shade)) > count(sun & lit)) | (white > .45*np.maximum(edge, 1)) | close & (count(lit) < 3)
    q = (lit | dark) & gone[who] | lit & (blue[who] | close & (cap[y, x + 2] == who) & (cap[y + 1, x + 2] != who)); idx[y[q], x[q]] = shade; thin()
    c = np.pad(idx, 1, mode="edge"); loose = (rock | tip) & close & (idx == shade) & ((c[1:-1, :-2] == snow) | (c[1:-1, :-2] == shade)); black = np.pad(idx == night, 1)
    for _ in range(9): c = np.pad((idx == shade) & ~loose, 1); loose &= ~((c | black)[:-2, 1:-1] | (c | black)[2:, 1:-1] | c[1:-1, :-2] | c[1:-1, 2:])
    idx[loose] = snow
    c = np.pad(idx, 1, mode="edge"); lone = m & (idx != c[:-2, 1:-1]) & (idx != c[2:, 1:-1]) & (idx != c[1:-1, :-2]) & (idx != c[1:-1, 2:]); idx[lone] = c[2:, 1:-1][lone]
    idx[m & (idx >= len(S.names))] = shade
