# The town: low houses of basalt in the snow and one line of light. It comes down from the mast, crosses the roof, falls down the front of the highest house and runs out through the
# snow to the lights of the next tiles: the capital's great fault in small. gates() says over which borders; drawn alone it goes to the front right one.
# 0, three houses in a row: the main house with two low columns at its left corner; a long house turned across, with a wedge of snow between the two; a low one in front of it.
# 1, a hall with two wings: on the right it drops to a terrace and to one last column; the left wing stands apart, before the dark side of the hall.
# A town never turns its back. Unturned the light falls down in the middle of its front, turned by one at the right end of the main house, by five at the left end: facing() chooses by the wires.
# On that side the tile is empty, so that they run over open snow. No other turn exists.
# Two rules keep the picture clear. Low white roofs stand before something dark; before bare snow they turn into bubbles. The owner's roof keeps its distance from the light and the
# mast on every turn, where it would melt into a blot or look like a flag, and it never sits on the middle axis of a house, or the house gets a face.
VARIANTS = 2
def build(t):
    facing(t, {1, 2} if t.variant else {1})
    if t.rot == 1 and 3 in borders(t): t.variant = 1                             # the low house of the first town stands in the way to the back right
    base(t); (hall if t.variant else row)(t)
    for k in gates(t): wire(t, t.foot, k)

def row(t):
    house(t, {-9: {-17.5: 14, -12.5: 14, -7.5: 14}, -6: {**({-20: 5} if t.rot else {}), -15: 14, -10: 14, -5: 14}, -3: {-17.5: 9}, 0: {} if t.rot else {-15: 5}}, 1,
          wide={(-10, -6): .5, (-15, -6): 0, **({(-20, -6): .5, (-5, -6): .5, (-17.5, -3): 0, (-15, 0): .5} if t.rot else {})},          # the empty place at -15, 0 keeps the column behind it off the light
          panes=[(-10, -6, 0, (6, 8, 10)), (-5, -6, 2, (4, 6, 8, 10)), (-17.5, -9, 5, (4, 6, 8, 10))],
          light=dict(front=((-7.5, -5), (-7.5, -7), (-10, -8)), roof=((-10, -8), (-10, -11)), top=14, back=(120, (3, 4))))
    if not t.rot:
        house(t, {-12: {5: 9, 10: 9}, -9: {7.5: 9, 12.5: 9}, -6: {10: 9, 15: 9}}, 5, cap=(12.5, -9),
              panes=[(7.5, -9, 0, (3, 5, 7)), (12.5, -9, 2, (3, 5)), (10, -12, 3, (3, 5)), (7.5, -9, 5, (3, 5))])
        return house(t, {0: {10: 5, 15: 5}, 3: {12.5: 5, 17.5: 5}}, 6, wide={(15, 0): 0, (17.5, 3): -.5})
    long, low = {-9: {17.5: 9}, -6: {15: 9, 20: 9}, -3: {17.5: 9, 22.5: 9}}, {0: {20: 5}, 3: {17.5: 5, 22.5: 5}, 6: {20: 5}}
    # turned by five the low house is a terrace of the long one, clear of the way to the front left
    house(t, {**long, **low} if t.rot == 5 else long, 5, cap=(20, -6), wide={(17.5, -3): 0, (22.5, -3): -.5},
          panes=[(15, -6, 0, (3, 5, 7)), (22.5, -3, 2, (3, 5)), (17.5, -9, 3, (3, 5)), (15, -6, 5, (3, 5))])
    if t.rot == 1: house(t, {3: {12.5: 5, 17.5: 5}, 6: {15: 5, 20: 5}}, None, wide={(17.5, 3): .5, (15, 6): -.5})
def hall(t):
    light = dict(front=((-2.5, -5), (-2.5, -7), (-5, -8), (-5, -10)), roof=((-5, -10), (-7.5, -11)), top=13, back=(180, (4,)))
    if not t.rot:                                                                # a wire to the right passes the last column: the two empty places before it leave a pixel of snow between them
        house(t, {-12: {-5: 13, 0: 13, 5: 13}, -9: {-7.5: 13, -2.5: 13, 2.5: 13, 7.5: 9}, -6: {-5: 13, 0: 13, 5: 9, 10: 9}, -3: {7.5: 5}}, 6,
              wide={(-5, -12): 0, (0, -12): 0, (5, -12): 0, (7.5, -9): 0, (10, -6): 0, (5, -6): .5, **({(7.5, -3): 0, (5, 0): .3, (10, 0): .3} if 2 in borders(t) else {})},
              panes=[(-5, -6, 0, (6, 8, 10)), (7.5, -9, 2, (3, 5)), (0, -12, 3, (4, 6, 8))], light=light)
        return house(t, {-6: {-15: 7}, -3: {-17.5: 7, -12.5: 7}, 0: {-15: 7, -10: 7}, 3: {-12.5: 7}}, None, cap=(-17.5, -3), wide={(-10, 0): .5},
                     panes=[(-12.5, 3, 0, (2, 4)), (-10, 0, 2, (2, 4)), (-15, -6, 3, (2, 4)), (-15, 0, 5, (2, 4))])
    house(t, {-12: {-5: 13, 0: 13, 5: 13}, -9: {-7.5: 13, -2.5: 13, 2.5: 13}, -6: {-5: 13, 0: 13}}, None, wide={(-7.5, -9): -.5, (-2.5, -9): -.5},
          panes=[(-5, -6, 0, (6, 8, 10)), (2.5, -9, 1, (5, 7, 9)), (0, -12, 3, (4, 6, 8)), (-7.5, -9, 5, (6, 8, 10))], light=light)
    house(t, {-9: {17.5: 9}, -6: {15: 9, 20: 9}, -3: {17.5: 5}}, None, wide={(15, -6): .5, (17.5, -3): -.5}, panes=[(17.5, -9, 2, (3, 5)), (15, -6, 0, (3, 5))])
    house(t, {-9: {-17.5: 7}, -6: {-20: 7, -15: 7}, -3: {-17.5: 7}}, None, cap=(-20, -6), wide={(-17.5, -3): -.5},
          panes=[(-17.5, -3, 0, (2, 4)), (-15, -6, 2, (2, 4)), (-15, -6, 3, (2, 4)), (-20, -6, 5, (2, 4))])
def paint(idx, G, t, m): far_edge(idx, G, m); masts(idx, G, t)
