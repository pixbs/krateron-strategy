"""Writes crates/planet/shapes/<race>.txt for each race of figure.json, in the form of squads.txt: a line for each face
with its tone, its part, the ranks that have it and its points. python -I shapes.py

The page draws a figure on the graphics card, the game about twenty pixels high on the processor. So what is round has
fewer sides there and the same area, a tube of many pieces has fewer pieces, cloth has wider folds, and a face is left out
for a rank on which nobody sees it. What throws the shadow stays: what one would see from behind the figure and below it,
where the sun looks to."""
import json
from itertools import groupby
from math import cos, dist, pi, radians, sin, sqrt
from pathlib import Path

# Sides of what is round, by those it has.
SIDES = {16: 8, 14: 8, 12: 8, 10: 6, 8: 4}
# Cloth: how many pieces along each way, by those it has.
PIECES = {14: 8, 12: 7, 10: 6, 9: 5, 7: 4, 6: 3, 5: 3, 4: 4, 3: 2}
# Two pieces of a tube that are no longer together become one.
SHORT = 3.5
# So many square pixels of the main picture a face shows at least, from its best side; and of what only the sun sees.
LEAST, SHADOW = 0.4, 0.5
# Parts that move by themselves: nothing else hides them for good.
ALONE = ("left foot", "right foot", "spear", "cloth")


def mix(a, b, t):
    return [u + (v - u) * t for u, v in zip(a, b)]


def same(a, b):
    return all(abs(u - v) < 0.002 for u, v in zip(a[:3], b[:3]))


def solids(faces):
    """The faces in rings around one axis: (rows of faces, lids). What is no ring comes with no rows."""
    at = 0
    while at < len(faces):
        first = faces[at]["points"]
        n = next(
            (
                n
                for n in (16, 14, 12, 10, 8)
                if at + n <= len(faces)
                and all(len(f["points"]) == 4 for f in faces[at : at + n])
                and all(
                    same(faces[at + i]["points"][1], faces[at + (i + 1) % n]["points"][0])
                    and same(faces[at + i]["points"][2], faces[at + (i + 1) % n]["points"][3])
                    for i in range(n)
                )
            ),
            0,
        )
        if not n:
            yield [], [faces[at]]
            at += 1
            continue
        rows = [faces[at : at + n]]
        at += n
        while (
            at + n <= len(faces)
            and len(faces[at]["points"]) == 4
            and all(same(faces[at + i]["points"][0], rows[-1][i]["points"][3]) for i in range(n))
        ):
            rows.append(faces[at : at + n])
            at += n
        lids = []
        while at < len(faces) and len(faces[at]["points"]) == n and len(lids) < 2:
            lids.append(faces[at])
            at += 1
        yield rows, lids


def rings_of(rows):
    return [[f["points"][0] for f in rows[0]], *([f["points"][3] for f in row] for row in rows)]


def tubes(all_solids):
    """Short pieces of a bent tube, two and two, become one."""
    kept, open_ = [], False
    middle = lambda ring: [sum(p[k] for p in ring) / len(ring) for k in range(3)]
    for rows, lids in all_solids:
        limb = len(rows) == 1 and len(rows[0]) == 8 and len(lids) == 2
        if limb and open_ and kept[-1][0][0][0]["tone"] == rows[0][0]["tone"]:
            (a, b), (c, d) = rings_of(kept[-1][0]), rings_of(rows)
            if same(middle(b), middle(c)) and dist(middle(a), middle(d)) < SHORT:
                walls = [
                    {**f, "points": [a[i], a[(i + 1) % 8], d[(i + 1) % 8], d[i]]} for i, f in enumerate(kept[-1][0][0])
                ]
                kept[-1], open_ = ([walls], [lids[0], kept[-1][1][1]]), False
                continue
        kept.append((rows, lids))
        open_ = limb
    return kept


def rounder(rows, lids):
    """Rings with fewer corners: one where the tone changes, the rest spread evenly."""
    rings, n = rings_of(rows), len(rows[0])
    turn = [2 * pi * i / n for i in range(n)]
    ovals = []
    for ring in rings:
        mean = [sum(p[k] for p in ring) / n for k in range(4)]
        a, b = ([2 / n * sum(p[k] * way(t) for p, t in zip(ring, turn)) for k in range(4)] for way in (cos, sin))
        ovals.append((mean, a, b))
    at = lambda oval, t, r: [oval[0][k] + r * (oval[1][k] * cos(t) + oval[2][k] * sin(t)) for k in range(4)]
    for oval, ring in zip(ovals, rings):
        if any(abs(u - v) > 0.02 for p, t in zip(ring, turn) for u, v in zip(p, at(oval, t, 1))):
            return rows, lids
    if len(rings) == 5 and n == 8:
        # a ball
        ovals, rows = [ovals[0], ovals[2], ovals[4]], [rows[0], rows[2]]
    changes = [i for i in range(n) if any(row[i]["tone"] != row[i - 1]["tone"] for row in rows)]
    start = changes or [0]
    corners = []
    for i, j in zip(start, [*start[1:], start[0] + n]):
        parts = max(1, round((j - i) * SIDES[n] / n))
        corners += [i + (j - i) * k / parts for k in range(parts)]
    ways = [2 * pi * c / n for c in corners]
    gaps = [(b - a) for a, b in zip(ways, [*ways[1:], ways[0] + 2 * pi])]
    wider = sqrt(n * sin(2 * pi / n) / sum(map(sin, gaps)))
    new = [[at(oval, t, wider) for t in ways] for oval in ovals]
    m = len(ways)
    out = []
    for row, low, high in zip(rows, new, new[1:]):
        out.append(
            [{**row[int(corners[i] + 1e-6) % n], "points": [low[i], low[(i + 1) % m], high[(i + 1) % m], high[i]]} for i in range(m)]
        )
    top = rings[-1]
    ends = [{**lid, "points": new[-1] if any(same(lid["points"][0], p) for p in top) else new[0][::-1]} for lid in lids]
    return out, ends


def turned(points):
    return [points[3], *points[:3]]


def sheets(faces):
    """Cloth: rows of faces side by side, as corners of a net. What is none is given back as it is."""
    beside = lambda f, g: same(f[1], g[0]) and same(f[2], g[3])
    at = 0
    while at < len(faces):
        look, first = faces[at], faces[at]["points"]
        way = next(
            (w for w in (lambda p: p, turned) if at + 1 < len(faces) and beside(w(first), w(faces[at + 1]["points"]))), None
        )
        if not way or len(first) != 4:
            yield look, None
            at += 1
            continue
        rows = []
        while at < len(faces):
            row = [way(faces[at]["points"])]
            at += 1
            while at < len(faces) and beside(row[-1], way(faces[at]["points"])):
                row.append(way(faces[at]["points"]))
                at += 1
            rows.append(row)
            if at == len(faces) or len(faces) - at < len(row):
                break
            after = way(faces[at]["points"])
            if not (same(after[0], row[0][3]) or same(after[3], row[0][0])):
                break
        up = len(rows) == 1 or same(rows[1][0][0], rows[0][0][3])
        if not up:
            rows.reverse()
        line = lambda row, a, b: [row[0][a], *(q[b] for q in row)]
        yield look, [line(rows[0], 0, 1), *(line(row, 3, 2) for row in rows)]


def wider(net):
    """The same sheet from fewer pieces."""
    spread = lambda n: [i * n / PIECES.get(n, n) for i in range(PIECES.get(n, n) + 1)]

    def point(r, c):
        i, j = min(int(r), len(net) - 2), min(int(c), len(net[0]) - 2)
        return mix(mix(net[i][j], net[i][j + 1], c - j), mix(net[i + 1][j], net[i + 1][j + 1], c - j), r - i)

    new = [[point(r, c) for c in spread(len(net[0]) - 1)] for r in spread(len(net) - 1)]
    for low, high in zip(new, new[1:]):
        for i in range(len(low) - 1):
            yield [low[i], low[i + 1], high[i + 1], high[i]]


def seen(faces, turn, high, scale=6):
    """How many square pixels of the figure each face shows from one side, as in `art/source/squads/shapes.py`."""
    (c, s), (q, t) = ((cos(radians(v)), sin(radians(v))) for v in (turn, high))
    near, shows = {}, {}
    for n, face in enumerate(faces):
        points = [(f, l, up * 0.4593 / 0.375) for f, l, up, _ in face["points"]]
        flat = [
            (scale * (l * c - f * s), scale * (up * q - (f * c + l * s) * t), (f * c + l * s) * q + up * t)
            for f, l, up in points
        ]
        for a, b, d in zip([flat[0]] * len(flat), flat[1:], flat[2:]):
            size = (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0])
            if size <= 1e-6:
                continue
            xs, ys = ([round(p[k]) for p in (a, b, d)] for k in (0, 1))
            for x in range(min(xs), max(xs) + 1):
                for y in range(min(ys), max(ys) + 1):
                    v = ((x - a[0]) * (d[1] - a[1]) - (y - a[1]) * (d[0] - a[0])) / size
                    w = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / size
                    if v >= 0 and w >= 0 and v + w <= 1:
                        depth = a[2] + v * (b[2] - a[2]) + w * (d[2] - a[2])
                        if depth > near.get((x, y), -99):
                            near[x, y], shows[x, y] = depth, n
    count = [0] * len(faces)
    for n in shows.values():
        count[n] += 1 / scale**2
    return count


def simpler(faces):
    for (part, ranks), group in groupby(faces, lambda f: (f["part"], f["ranks"])):
        group = list(group)
        flat = part == "cloth" or part == "hem" and ranks == [3]
        if not flat:
            for rows, lids in tubes(solids(group)):
                rows, lids = rounder(rows, lids) if rows else (rows, lids)
                yield from (face for row in rows for face in row)
                yield from lids
            continue
        for tone in dict.fromkeys(f["tone"] for f in group):
            for look, net in sheets([f for f in group if f["tone"] == tone]):
                if not net:
                    yield look
                    continue
                pieces = list(wider(net))
                yield from ({**look, "points": points} for points in pieces)
                # one side of it is another cloth, or it has two sides
                if part == "cloth" and not any(f["tone"] == "black" for f in group):
                    yield from ({**look, "points": points[::-1]} for points in pieces)


def shown(faces):
    """The ranks of each face for which it is there."""
    for face in faces:
        face["shown"] = ""
    for rank in (1, 2, 3):
        worn = [face for face in faces if rank in face["ranks"]]
        for alone in (*ALONE, None):
            group = [f for f in worn if (f["part"] == alone if alone else f["part"] not in ALONE)]
            if not group:
                continue
            # light throws no shadow
            for those, heights, least in (
                (group, (15, 40, 62, 85), LEAST),
                ([f for f in group if f["tone"] != "light"], (-20, -40, -60), SHADOW),
            ):
                views = [seen(those, turn, high) for turn in range(0, 360, 30) for high in heights]
                for face, most in zip(those, map(max, zip(*views))):
                    if most > least and str(rank) not in face["shown"]:
                        face["shown"] += str(rank)
    return [face for face in faces if face["shown"]]


here = Path(__file__).resolve().parent
for race, faces in json.loads((here / "figure.json").read_text()).items():
    for face in faces:
        face["points"] = [[*p, w] for p, w in zip(face["points"], face.get("follows", [1] * 99))]
    before = [sum(rank in face["ranks"] for face in faces) for rank in (1, 2, 3)]
    faces = shown([{**face} for face in simpler(faces)])
    lines = []
    for face in faces:
        points = [
            ",".join(f"{round(v, 2) + 0:g}" for v in (point if point[3] < 0.999 else point[:3])) for point in face["points"]
        ]
        lines.append(" ".join([face["tone"], face["part"].replace(" ", "-"), face["shown"], *points]))
    out = here.parents[3] / f"crates/planet/shapes/{race}.txt"
    out.write_bytes(("\n".join(lines) + "\n").encode())
    print(race, before, "->", [sum(rank in face["shown"] for face in faces) for rank in "123"], "faces for ranks 1, 2, 3")
