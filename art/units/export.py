# Turns striders.blend into the pictures the planet draws, ../planet-js/units-b-striders.json:
#   blender --background striders.blend --python-exit-code 3 --python export.py
# It reads the front view: walls and roofs by the middle of each pixel, needles and light as lines of one pixel, so none can vanish.
import json
import math
import os

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
SIGN = {"night": "~", "shade": "b", "side": "o"}

BOB = 2  # pixels the rock rises on its needles, both sizes
STRIDE = {"near": 2, "far": 1}  # pixels a foot goes to and fro
LIFT = {"near": 2, "far": 1}  # pixels a foot is lifted
# where a unit stands, from the middle of its tile: units to the east and to the south; on a drill the sign of the first number comes from "yard"
SPOTS = {"land": [0, 0], "field": [0, 0], "town": [4.1, 5.2], "capital": [3, 7.2], "forest": [0, 6]}
YARD = [1, 1, -1, 1, -1, 1, -1, 1, -1, 1, 1]  # the side of each of the eleven drills that has no low house


def line(points):
    """Every pixel between the points."""
    out = []
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        out += [(round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n)) for i in range(n + 1)]
    return out


def read(root):
    """The parts of one model in whole pixels: walls {pixel: sign}, needles and light as points."""
    walls, deep, needles, light = {}, {}, [], []
    for o in root.children:
        to = root.matrix_world.inverted() @ o.matrix_world
        if o.type == "CURVE":
            points = [tuple(math.floor(v) for v in (to @ p.co.to_3d()).xz) for p in o.data.splines[0].points]
            if o.name.startswith("light"):
                light = points
            else:
                needles.append(points)
            continue
        for face in o.data.polygons:
            if (to.to_3x3() @ face.normal).y > -1e-3:
                continue
            ring = [to @ o.data.vertices[i].co for i in face.vertices]
            sign = SIGN[o.data.materials[face.material_index].name]
            xs, zs = [p.x for p in ring], [p.z for p in ring]
            for x in range(math.floor(min(xs)), math.ceil(max(xs))):
                for z in range(math.floor(min(zs)), math.ceil(max(zs))):
                    u, v, inside = x + 0.5, z + 0.5, False
                    for a, b in zip(ring, ring[1:] + ring[:1]):
                        if (a.z > v) != (b.z > v) and u < (b.x - a.x) * (v - a.z) / (b.z - a.z) + a.x:
                            inside = not inside
                    y = sum(p.y for p in ring) / len(ring)
                    if inside and y < deep.get((x, z), 99):
                        walls[x, z], deep[x, z] = sign, y
    return walls, sorted(needles), light


def picture(model, up=0, steps=None):
    """up: how much higher the rock stands; steps: for each needle how far its foot has gone to the right, and how high."""
    walls, needles, light = model
    px = {}
    for i, points in enumerate(needles):
        aside, lift = steps[i] if steps else (0, 0)
        points = [(x, y + up) if k < 2 else (x + (aside if k > 2 else int(aside / 2)), y + lift) for k, (x, y) in enumerate(points)]
        px |= dict.fromkeys(line(points), "~")
    px |= {(x, y + up): sign for (x, y), sign in walls.items()}
    px |= {(x, y + up): "o" for x, y in line(light)}
    for x, y in list(px):
        for at in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            px.setdefault(at, "#")
    xs, ys = [x for x, _ in px], [y for _, y in px]
    rows = ["".join(px.get((x, y), ".") for x in range(min(xs), max(xs) + 1)) for y in range(max(ys), min(ys) - 1, -1)]
    return {"x": min(xs), "y": max(ys), "rows": rows}


def walk(model, size):
    """Six pictures to the right. Every other needle stands and goes back under the rock while the rest is in the air and goes on; then they change."""
    far, high = STRIDE[size], LIFT[size]
    ground, air = [(far, 0), (0, 0), (-far, 0)], [(-far, 1), (0, high), (far, 1)]
    turn = [ground + air, air + ground]
    return [picture(model, (0, 1, 0)[k % 3], [turn[i % 2][k] for i in range(len(model[1]))]) for k in range(6)]


bpy.context.view_layer.update()
out = {"family": "b-striders", "near_from": 2.2, "spots": SPOTS, "yard": YARD}
for size in ("near", "far"):
    out[size] = []
    for rank in (1, 2, 3):
        ready, done = (read(bpy.data.objects[f"{size}-{rank}-{pose}"]) for pose in ("ready", "done"))
        out[size].append({"ready": [picture(ready), picture(ready, BOB)], "done": [picture(done)], "walk": walk(ready, size)})
with open(os.path.join(HERE, "..", "planet-js", "units-b-striders.json"), "w", newline="\n") as f:
    json.dump(out, f, indent=1)
