# The towns of the planet: eleven layouts, all made from the two towns of the kit, see ..\13\town.py for its rules. There a town turns with its wires. On the planet it always looks south and its wire may come from any side,
# so each layout leaves another side of the main house free. Which tile has which one, and where it stands on its tile: TOWNS in world.js of the planet.
# 0, the row of the kit: the main house with two low columns at its left corner; a long house turned across, with a wedge of snow between the two; a low one in front of it.
# 1, its hall with two wings: on the right it drops to a terrace and to one last column; the left wing stands apart, before the dark side of the hall. 2, the hall in a mirror, for a wire from the left.
# 3, the main house with nothing on its right, the wing before its left half, for a wire from the right or from behind; 4, the same in a mirror. 5, two houses with their fronts in one line, for a wire that passes from side to side.
# 6, as 4, but narrow, with a low house instead of the wing; 7, its mirror. 8 and 9, low, for the tiles behind a capital, which has to stay the only tower. 10, slim, for the tile in the capital's shadow: the wire passes between its two houses.
VARIANTS = 11
SOUTH = (.5, -math.sqrt(.75))                               # the way from a town to its viewer

def build(t):
    base(t)
    for h in TOWNS[t.variant]: house(t, **h)
def house(t, rows, seed, panes=(), cap=None, wide={}, light=None):
    """As house() of the kit, but a window may also say its place on the wall, .4 if it does not, and the light is left to fault(). The page finds the joints of the roofs by itself."""
    h = city(rows); r = random.Random(seed); b = {c: r.choice((-.5, 0, 0, .5)) if seed else 0 for c in h}; b.update({cell(*c): n for c, n in wide.items()})
    if cap: b.update({q: 0 for q in around(cell(*cap)) if q in b}); b[cell(*cap)] = .5
    s = Stand(t, h, fill={cell(*cap): "cap"} if cap else None, breath={c: n*PX for c, n in b.items()})
    for X, Y, wall, n, *at in panes: s.slots(cell(X, Y), wall, n, *(at or [.4]))
    s.build(); edges(t, s)
    if light: fault(t, s, **light)
def fault(t, s, front, roof, top, tall=8):
    """The light of the main house, `top` pixels high, in the pieces that the page needs: first the upright, then the mast, `tall` pixels long, its tip and the way over the roof. front: from the foot of the wall over the roof; roof: on to the
    mast. On the planet the net brings the light, so no wire runs through the yard. The mast is only a line: the shadow of a real one is thinner than a pixel and leaves crumbs on the snow."""
    way = lambda q: [v[:2] for v in s.path(*(plan(*p) for p in q))]; up, over = way(front), way(roof); foot = tuple(v + .2*d for v, d in zip(up[0], SOUTH))          # just before the wall
    z, tip = level(top) + .05, level(top + tall); t.lights = [
        ("faction", None, "near", 1.6, 1, [(*foot, .03), (*foot, z)], SOUTH), ("night", None, "near", .4, 0, [(*over[-1], z), (*over[-1], tip - 1.5*PZ)]),
        ("faction", None, "near", .4, 0, [(*over[-1], tip - 1.5*PZ), (*over[-1], tip + .5*PZ)]), ("faction", None, "near", .4, 0, [(*q, z) for q in [foot] + up + over[1:]])]

# ---------------------------------------------------------------- the houses: what house() takes. Places in pixels to the right and down from the middle of the tile, heights in pixels
def mirror(rows, seed, panes=(), cap=None, wide={}, light=None):
    """The same house with left and right exchanged."""
    x = lambda q: (-q[0], *q[1:]); w = lambda k: (1 - k) % 6
    if light: light = {**light, **{k: tuple(map(x, light[k])) for k in ("front", "roof")}}
    return dict(rows={Y: {-X: n for X, n in r.items()} for Y, r in rows.items()}, seed=seed, panes=[(-X, Y, w(k), *n) for X, Y, k, *n in panes], cap=cap and x(cap), wide={x(c): n for c, n in wide.items()}, light=light)
def turned(houses, **panes):
    """All houses in a mirror. panes: other windows for some of them, h0 for the first one: a white one on a black wall may touch a blue pipe, but a black one on a blue wall has to stay clear of the black ones."""
    return [mirror(**{**h, "panes": panes.get("h%d" % i, h.get("panes", ()))}) for i, h in enumerate(houses)]
def main(top, tall=8, panes=((-5, -6, 0, (6, 8, 10)), (5, -6, 2, (4, 6, 8, 10))), back=(-7.5, -2.5, 2.5)):
    """The main house of the row alone, its light close to the right end. back: the columns of its back row."""
    return dict(rows={-9: {X: top for X in back}, -6: {-5: top, 0: top, 5: top}}, seed=1, wide={(0, -6): .5, (-5, -6): 0}, panes=panes, light=dict(front=((2.5, -5), (2.5, -7), (0, -8)), roof=((0, -8), (0, -10), (-2.5, -11)), top=top, tall=tall))

ROW = [dict(rows={-9: {-17.5: 14, -12.5: 14, -7.5: 14}, -6: {-15: 14, -10: 14, -5: 14}, -3: {-17.5: 9}, 0: {-20: 5}}, seed=1, wide={(-10, -6): .5, (-15, -6): 0},
            panes=[(-10, -6, 0, (6, 8, 10)), (-5, -6, 2, (4, 6, 8, 10)), (-17.5, -9, 5, (4, 6, 8, 10))], light=dict(front=((-7.5, -5), (-7.5, -7), (-10, -8)), roof=((-10, -8), (-10, -11)), top=14)),
       dict(rows={-12: {5: 9, 10: 9}, -9: {7.5: 9, 12.5: 9}, -6: {10: 9, 15: 9}}, seed=5, cap=(12.5, -9), panes=[(7.5, -9, 0, (3, 5, 7)), (12.5, -9, 2, (3, 5)), (10, -12, 3, (3, 5)), (7.5, -9, 5, (3, 5))]),
       dict(rows={0: {10: 5, 15: 5}, 3: {12.5: 5, 17.5: 5}}, seed=6, wide={(15, 0): 0, (17.5, 3): -.5})]
HALL = [dict(rows={-12: {-5: 13, 0: 13, 5: 13}, -9: {-7.5: 13, -2.5: 13, 2.5: 13, 7.5: 9}, -6: {-5: 13, 0: 13, 5: 9, 10: 9}, -3: {7.5: 5}}, seed=6,
             wide={(-5, -12): 0, (0, -12): 0, (5, -12): 0, (7.5, -9): 0, (10, -6): 0, (5, -6): .5}, panes=[(-5, -6, 0, (6, 8, 10)), (7.5, -9, 2, (3, 5)), (0, -12, 3, (4, 6, 8))],
             light=dict(front=((-2.5, -5), (-2.5, -7), (-5, -8), (-5, -10)), roof=((-5, -10), (-7.5, -11)), top=13)),
        dict(rows={-9: {-17.5: 7}, -6: {-20: 7, -15: 7}, -3: {-17.5: 7, -12.5: 7}, 0: {-15: 7}}, seed=None, cap=(-20, -6), wide={(-12.5, -3): .5},
             panes=[(-15, 0, 0, (2, 4)), (-12.5, -3, 2, (2, 4)), (-17.5, -3, 5, (2, 4))])]
WING = dict(rows={-6: {-15: 7}, -3: {-17.5: 7, -12.5: 7}, 0: {-15: 7, -10: 7}, 3: {-12.5: 7}}, seed=None, cap=(-17.5, -3), wide={(-10, 0): .5}, panes=[(-12.5, 3, 0, (2, 4)), (-10, 0, 2, (2, 4)), (-15, 0, 5, (2, 4))])
SIDE = [main(14), WING]
LINE = [dict(rows={-9: {-2.5: 13, 2.5: 13, 7.5: 13, 12.5: 9}, -6: {0: 13, 5: 13, 10: 13, 15: 5}}, seed=1, wide={(5, -6): .5, (0, -6): 0, (12.5, -9): 0, (15, -6): 0}, panes=[(0, -6, 0, (5, 7, 9)), (12.5, -9, 2, (3, 5))],
             light=dict(front=((7.5, -5), (7.5, -7), (5, -8)), roof=((5, -8), (5, -10), (2.5, -11)), top=13)),
        dict(rows={-9: {-17.5: 8, -12.5: 8}, -6: {-20: 8, -15: 8, -10: 8}}, seed=5, cap=(-10, -6), panes=[(-20, -6, 0, (2, 4, 6)), (-10, -6, 2, (2, 4))])]
BEHIND = [main(14), dict(rows={0: {-15: 5, -10: 5}, 3: {-12.5: 5, -7.5: 5}}, seed=6, cap=(-10, 0), panes=[(-12.5, 3, 0, (1, 3))])]
LOWLINE = [main(11, 7), dict(rows={-9: {-22.5: 6, -17.5: 6}, -6: {-20: 6, -15: 6}}, seed=5, cap=(-15, -6), panes=[(-20, -6, 0, (2, 4))])]
ASIDE = (-5, -6, 0, (6, 8, 10), .8)
NARROW = turned([main(14, panes=[ASIDE])]) + [dict(rows={6: {10: 6, 15: 6}, 9: {7.5: 6, 12.5: 6}}, seed=6, cap=(15, 6), panes=[(7.5, 9, 0, (2, 4))])]
SLIM = [dict(rows={-9: {-7.5: 14, -2.5: 14}, -6: {-5: 14, 0: 14}}, seed=1, wide={(-5, -6): 0, (-7.5, -9): 0}, panes=[(-5, -6, 0, (6, 8, 10)), (0, -6, 2, (4, 6, 8, 10))],
             light=dict(front=((-2.5, -5), (-2.5, -7), (-5, -8)), roof=((-5, -8), (-5, -10), (-7.5, -11)), top=14)),
        dict(rows={6: {-20: 5, -15: 5}, 9: {-17.5: 5, -12.5: 5}}, seed=6, cap=(-15, 6), panes=[(-17.5, 9, 0, (1, 3))])]
LOW = [main(8, 6, ((-5, -6, 0, (2, 4, 6)), (5, -6, 2, (2, 4))), (-2.5, 2.5)), dict(rows={-9: {17.5: 5, 22.5: 5}, -6: {15: 5, 20: 5}}, seed=5, cap=(20, -6), panes=[(15, -6, 0, (1, 3))])]
TOWNS = [ROW, HALL, turned(HALL, h0=[ASIDE, (7.5, -9, 2, (3, 5))], h1=[(-17.5, -3, 0, (2, 4))]), SIDE, turned(SIDE, h0=[ASIDE], h1=[(-15, 0, 0, (2, 4))]), LINE, NARROW, BEHIND, LOW, LOWLINE, SLIM]
