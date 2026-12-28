"""Writes crates/kit/sprites/units.txt from figure.json: a squad of each rank on a plain tile, seen as the tiles beside it.
python -I signs.py"""
import json
from math import cos, floor, radians, sin
from pathlib import Path

HERE = Path(__file__).parent
SPRITES = HERE / "../../../crates/kit/sprites"
WIDE = 52
# A pixel in units: sideways, in height, on the ground away from the viewer.
SIDE, UP, AWAY = 0.375, 0.4593, 0.65
TILT = radians(35.264)
# Left wall, right wall, top. What looks down is night.
TONES = {"coat": "nss", "shell": "sgw", "black": "nnn", "light": "ooo", "white": "www"}
RADIUS = 3.2


def turned(f, l, degrees):
    c, s = cos(radians(degrees)), sin(radians(degrees))
    return f * c - l * s, f * s + l * c


def squad(data, rank, middle, high):
    """Tone by (column, row) of the three figures, and the places of their shadow."""
    figures, shadow = {}, set()

    def dot(x, y, near, tone):
        if near > figures.get((x, y), (-1e9,))[0]:
            figures[x, y] = near, tone

    def fill(points, put):
        """Every pixel whose middle lies in a flat face, with its depth."""
        (x0, y0, _), *rest = points
        for a, b in zip(rest, rest[1:]):
            area = (a[0] - x0) * (b[1] - y0) - (b[0] - x0) * (a[1] - y0)
            if abs(area) < 1e-6:
                continue
            xs, ys = [x0, a[0], b[0]], [y0, a[1], b[1]]
            for x in range(floor(min(xs)), floor(max(xs)) + 1):
                for y in range(floor(min(ys)), floor(max(ys)) + 1):
                    px, py = x + 0.5 - x0, y + 0.5 - y0
                    u = (px * (b[1] - y0) - (b[0] - x0) * py) / area
                    v = ((a[0] - x0) * py - px * (a[1] - y0)) / area
                    if min(u, v, 1 - u - v) >= -1e-6:
                        put(x, y, points[0][2] + u * (a[2] - points[0][2]) + v * (b[2] - points[0][2]))

    def seen(east, north, up):
        """Column, row, nearness."""
        x, y = middle + east, high - up - north * SIDE / AWAY
        return x, y, up * UP * sin(TILT) - north * SIDE * cos(TILT)

    for forward, left, turn in data["places"]:
        def place(f, l, up):
            f, l = turned(f, l, turn)
            east, north = turned(forward + f, left + l, -60)
            return east, north, up

        for face in data["faces"]:
            if rank not in face["ranks"]:
                continue
            solid = [place(*p[:3]) for p in face["points"]]
            flat = [seen(*p) for p in solid]
            area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(flat, flat[1:] + flat[:1]))
            if area < 0:
                a, b = ([q - p for p, q in zip(solid[0], solid[k])] for k in (1, 2))
                normal = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
                wall = 2 if normal[2] > 1.2 * max(abs(normal[0]), abs(normal[1])) else int(normal[0] > 0)
                tone = "n" if normal[2] < -0.1 * abs(normal[0]) and face["tone"] == "coat" else TONES[face["tone"]][wall]
                fill(flat, lambda x, y, near: dot(x, y, near, tone))
            # the sun stands in the south-east; a spear would leave only crumbs
            if face["part"] != "spear":
                fill([seen(e - up * 0.75, n + up * 0.45, 0) for e, n, up in solid], lambda x, y, _: shadow.add((x, y)))
        x, y, near = seen(*place(0, 0, data["collar"]))
        x, y = floor(x), floor(y - RADIUS)
        for right in range(-3, 4):
            for up in range(-3, 4):
                if (right * right + up * up) ** 0.5 <= RADIUS + 0.15:
                    line = abs(right) < rank and (right + rank) % 2 and abs(up) <= 2
                    dot(x + right, y + up, near + 6, "n" if line else "o")
    return {at: tone for at, (_, tone) in figures.items()}, shadow


def main():
    data = json.loads((HERE / "figure.json").read_text("utf8"))
    head, *plain = next(t for t in (SPRITES / "tiles.txt").read_text("utf8").split("\n\n") if t.startswith("plain ")).split()[2:]
    ground = len(plain) - 19
    out = []
    for rank in (1, 2, 3):
        figures, shadow = squad(data, rank, WIDE / 2, ground)
        over = max(0, -min(y for _, y in figures))
        rows = [["."] * WIDE for _ in range(over)] + [list(row) for row in plain]
        for x, y in shadow:
            # it lies on the tile only
            if 0 <= x < WIDE and rows[y + over][x] != ".":
                rows[y + over][x] = "s"
        for (x, y), tone in figures.items():
            rows[y + over][x] = tone
        out.append(f"unit-{rank} {WIDE} {len(rows)}\n" + "\n".join(map("".join, rows)) + "\n")
    (SPRITES / "units.txt").write_text("\n".join(out), "utf8", newline="\n")


if __name__ == "__main__":
    main()
