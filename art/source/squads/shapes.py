"""Writes crates/planet/shapes/squads.txt from figure.json: a line for each face with its tone, its part, the ranks that
have it and its points. A fourth number of a point is its part of `follows`, if less than 1. python -I shapes.py

The game draws a figure about twenty pixels high, on the processor. So what is round has fewer sides there and the same
area, 4 for 8 and 6 for 10, and a face is left out for a rank on which nobody sees it while the figure stands: lids inside
the coat. What looks down stays, for it throws the shadow, and so do the legs, for they are seen when he runs."""
import json
from math import cos, pi, radians, sin, sqrt
from pathlib import Path

FEWER = {8: 4, 10: 6}
# So many pixels of the main picture a face shows at least, from its best side.
LEAST = 0.3


def fewer(ring):
    """The same oval with fewer corners; none if it is no oval, as the shield."""
    n, m = len(ring), FEWER[len(ring)]
    turn = [2 * pi * i / n for i in range(n)]
    mean = [sum(p[k] for p in ring) / n for k in range(4)]
    a, b = ([2 / n * sum(p[k] * way(t) for p, t in zip(ring, turn)) for k in range(4)] for way in (cos, sin))
    at = lambda t, r: [mean[k] + r * (a[k] * cos(t) + b[k] * sin(t)) for k in range(4)]
    if any(abs(u - v) > 0.01 for p, t in zip(ring, turn) for u, v in zip(p, at(t, 1))):
        return None
    wider = sqrt(n * sin(2 * pi / n) / (m * sin(2 * pi / m)))
    return [at(2 * pi * i / m, wider) for i in range(m)]


def solids(faces):
    """The faces of each solid. One with many sides ends with its two lids."""
    solid = []
    for face in faces:
        if solid and len(face["points"]) == 4 and any(solid[-1][k] != face[k] for k in ("tone", "part")):
            yield solid
            solid = []
        solid.append(face)
        if len(face["points"]) > 4 and len(solid[-2]["points"]) > 4:
            yield solid
            solid = []
    yield solid


def simpler(solid):
    walls, lids = [f for f in solid if len(f["points"]) == 4], [f for f in solid if len(f["points"]) > 4]
    if not lids:
        return solid
    n = len(lids[0]["points"])
    rows = [walls[i : i + n] for i in range(0, len(walls), n)]
    rings = [fewer(ring) for ring in [[f["points"][0] for f in rows[0]], *([f["points"][3] for f in r] for r in rows)]]
    if None in rings:
        return solid
    m = FEWER[n]
    out = []
    for row, low, high in zip(rows, rings, rings[1:]):
        out += [{**row[0], "points": [low[i], low[(i + 1) % m], high[(i + 1) % m], high[i]]} for i in range(m)]
    top = rows[-1][0]["points"][3]
    out += [{**lid, "points": rings[-1] if top in lid["points"] else rings[0][::-1]} for lid in lids]
    return out


def seen(faces, turn, high, scale=6):
    """How many square pixels of the figure each face shows from one side."""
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


def looks_down(face):
    a, b, c = face["points"][:3]
    return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) < -1e-6


here = Path(__file__).resolve().parent
figure = json.loads((here / "figure.json").read_text())
for face in figure["faces"]:
    face["points"] = [[*p, w] for p, w in zip(face["points"], face.get("follows", [1] * 99))]
faces = [face for solid in solids(figure["faces"]) for face in simpler(solid)]
for face in faces:
    if face["tone"] == "black" and face["ranks"] == [1, 2, 3]:
        face["tone"] = "boot"
    stays = "foot" in face["part"] or face["tone"] in ("coat", "black") and looks_down(face)
    face["shown"] = "".join(map(str, face["ranks"])) if stays else ""
for rank in "123":
    those = [face for face in faces if int(rank) in face["ranks"]]
    views = [seen(those, turn, high) for turn in range(0, 360, 30) for high in (15, 40, 62, 85)]
    for face, most in zip(those, map(max, zip(*views))):
        if most > LEAST and rank not in face["shown"]:
            face["shown"] += rank
faces = [face for face in faces if face["shown"]]
lines = []
for face in faces:
    points = [",".join(f"{round(v, 3) + 0:g}" for v in (point if point[3] < 0.999 else point[:3])) for point in face["points"]]
    lines.append(" ".join([face["tone"], face["part"].replace(" ", "-"), face["shown"], *points]))
out = here.parents[2] / "crates/planet/shapes/squads.txt"
out.write_text("\n".join(lines) + "\n", newline="\n")
print([sum(rank in face["shown"] for face in faces) for rank in "123"], "faces for ranks 1, 2, 3")
