# Builds striders.blend from the numbers below:
#   blender --background --factory-startup --python-exit-code 3 --python build.py
# 1 unit of Blender is 1 pixel of the game: X to the right, Z up, the ground at 0. Only the front view counts (numpad 1), because a unit always faces the viewer.
import os

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
TONES = {"night": "0c0a1e", "shade": "363a82", "side": "ff3b3b"}

# pipe: left edge, width, lower end, top at the left edge, fall of the roof for each pixel to the right, pixels of its black wall
# needle: pixels from the rock to the foot; the part below the second pixel is what steps
# light: pixel across, lowest and highest pixel


def straight(x, high, foot_x=None, foot=0):
    """A needle that stands: down from the rock, one pixel aside at the knee, down to the foot."""
    foot_x = x if foot_x is None else foot_x
    knee = (high + foot) // 2
    return [(x, high), (x, knee + 1), (foot_x, knee), (foot_x, foot)]


def folded(x, way, points):
    """An outer needle of a sunk unit: its knee stands out beside the rock."""
    return [(x + way * i, y) for i, y in points]


NEAR_KNEE = [(0, 3), (1, 4), (2, 3), (2, 2), (3, 1), (3, 0)]
FAR_KNEE = [(0, 2), (1, 1), (1, 0)]

MODELS = {
    "near-1-ready": dict(
        pipes=[(-3, 3, 8, 15, -0.5, 3), (1, 3, 7, 17, 1, 2)],
        needles=[straight(-3, 8, -5), straight(0, 7, foot=-1), straight(3, 8, 5)],
        light=(0, 7, 16),
    ),
    "near-1-done": dict(
        pipes=[(-3, 3, 1, 7, 0, 3), (0, 1, 1, 7, 0, 0), (1, 3, 1, 7, 0, 2)],
        needles=[folded(-4, -1, NEAR_KNEE), folded(4, 1, NEAR_KNEE)],
        light=(0, 1, 5),
    ),
    "near-2-ready": dict(
        pipes=[(-7, 4, 7, 15, 0, 3), (-3, 3, 8, 11, 0, 3), (0, 3, 8, 18, -0.5, 3), (4, 3, 7, 20, 1, 2)],
        needles=[straight(-7, 8, -8), straight(-4, 8, foot=-1), straight(-1, 8, foot=1), straight(3, 7, foot=-1), straight(6, 8, 7)],
        light=(3, 7, 19),
    ),
    "near-2-done": dict(
        pipes=[(-7, 4, 1, 8, 0, 3), (-3, 3, 1, 5, 0, 3), (0, 3, 1, 8, 0, 3), (3, 1, 1, 8, 0, 0), (4, 3, 1, 8, 0, 2)],
        needles=[folded(-8, -1, NEAR_KNEE), straight(-4, 1, foot=-1), straight(-1, 1, foot=-1), folded(7, 1, NEAR_KNEE)],
        light=(3, 1, 5),
    ),
    "near-3-ready": dict(
        pipes=[(-10, 4, 8, 19, 0, 3), (-6, 3, 9, 14, 0, 3), (-3, 3, 9, 24, -0.5, 3), (1, 3, 8, 26, 1, 2), (4, 2, 9, 13, 0, 1), (6, 4, 8, 17, 0, 3)],
        needles=[straight(-10, 9, -11), straight(-7, 9, foot=-1), straight(-4, 9, foot=1), straight(0, 8, foot=-1), straight(3, 9, foot=1), straight(6, 9, foot=-1), straight(9, 9, 10)],
        light=(0, 8, 25),
    ),
    "near-3-done": dict(
        pipes=[(-10, 4, 1, 10, 0, 3), (-6, 3, 1, 7, 0, 3), (-3, 3, 1, 10, 0, 3), (0, 1, 1, 10, 0, 0), (1, 3, 1, 10, 0, 2), (4, 2, 1, 7, 0, 1), (6, 4, 1, 10, 0, 3)],
        needles=[folded(-11, -1, NEAR_KNEE), straight(-7, 1, foot=-1), straight(-4, 1, foot=-1), straight(3, 1, foot=-1), straight(6, 1, foot=-1), folded(10, 1, NEAR_KNEE)],
        light=(0, 1, 5),
    ),
    "far-1-ready": dict(
        pipes=[(-2, 2, 4, 8, 0, 2), (1, 2, 4, 10, 1, 1)],
        needles=[straight(-2, 4, -3), straight(0, 4, foot=-1), straight(2, 4, 3)],
        light=(0, 4, 9),
    ),
    "far-1-done": dict(
        pipes=[(-2, 2, 0, 5, 0, 2), (0, 1, 0, 5, 0, 0), (1, 2, 0, 5, 0, 1)],
        needles=[folded(-3, -1, FAR_KNEE), folded(3, 1, FAR_KNEE)],
        light=(0, 0, 3),
    ),
    "far-2-ready": dict(
        pipes=[(-4, 3, 4, 9, 0, 2), (-1, 1, 4, 6, 0, 1), (0, 2, 4, 11, 0, 2), (3, 2, 4, 13, 1, 1)],
        needles=[straight(-4, 4, -5), straight(-2, 4, foot=-1), straight(0, 4), straight(2, 4, foot=-1), straight(4, 4, 5)],
        light=(2, 4, 12),
    ),
    "far-2-done": dict(
        pipes=[(-4, 3, 0, 6, 0, 2), (-1, 1, 0, 4, 0, 1), (0, 2, 0, 6, 0, 2), (2, 1, 0, 6, 0, 0), (3, 2, 0, 6, 0, 1)],
        needles=[folded(-5, -1, FAR_KNEE), folded(5, 1, FAR_KNEE)],
        light=(2, 0, 3),
    ),
    "far-3-ready": dict(
        pipes=[(-6, 3, 4, 12, 0, 2), (-3, 1, 4, 8, 0, 1), (-2, 2, 4, 15, 0, 2), (1, 2, 4, 17, 1, 1), (3, 1, 4, 7, 0, 1), (4, 3, 4, 11, 0, 2)],
        needles=[straight(-6, 4, -7), straight(-4, 4, foot=-1), straight(-2, 4), straight(0, 4, foot=-1), straight(2, 4), straight(4, 4, foot=-1), straight(6, 4, 7)],
        light=(0, 4, 16),
    ),
    "far-3-done": dict(
        pipes=[(-6, 3, 0, 7, 0, 2), (-3, 1, 0, 5, 0, 1), (-2, 2, 0, 7, 0, 2), (0, 1, 0, 7, 0, 0), (1, 2, 0, 7, 0, 1), (3, 1, 0, 5, 0, 1), (4, 3, 0, 7, 0, 2)],
        needles=[folded(-7, -1, FAR_KNEE), folded(7, 1, FAR_KNEE)],
        light=(0, 0, 3),
    ),
}


def material(name):
    m = bpy.data.materials.new(name)
    rgb = [int(TONES[name][i : i + 2], 16) / 255 for i in (0, 2, 4)]
    m.diffuse_color = (*rgb, 1)
    return m


def add(name, data, parent):
    o = bpy.data.objects.new(name, data)
    o.parent = parent
    parent.users_collection[0].objects.link(o)


def pipe(parent, tones, x, width, low, top, fall, dark):
    """A column with its corner to the viewer: black wall, blue wall, a roof one pixel high, pointed below."""
    corner = x + dark
    at = lambda u: top - fall * (u - x - 0.5)
    cut = 0.9 if width > 2 else 0
    ring = [(x, 0), (corner, -1), (x + width, 0)] if 0 < dark < width else [(x, -0.5), (x + width, -0.5)]
    back = [(x + width, 2), (x, 2)]
    n = len(ring) + 2
    floor = [(u, y, low + (cut if u in (x, x + width) else 0)) for u, y in ring + back]
    wall = [(u, y, at(u)) for u, y in ring] + [(u, y, at(u) + 1) for u, y in back]
    faces = [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)] + [tuple(range(n, 2 * n)), tuple(reversed(range(n)))]
    mesh = bpy.data.meshes.new("pipe")
    mesh.from_pydata(floor + wall, [], faces)
    for m in (tones["night"], tones["shade"]):
        mesh.materials.append(m)
    blue = [i for i in range(n) if i >= 1 and len(ring) == 3 or dark == 0]
    for i in blue + [n]:
        mesh.polygons[i].material_index = 1
    add("pipe", mesh, parent)


def thread(parent, name, tone, pixels):
    """A line of one pixel, through the middles of its pixels."""
    curve = bpy.data.curves.new(name, "CURVE")
    curve.dimensions = "3D"
    curve.bevel_depth = 0.35
    curve.materials.append(tone)
    spline = curve.splines.new("POLY")
    spline.points.add(len(pixels) - 1)
    for p, (x, z) in zip(spline.points, pixels):
        p.co = (x + 0.5, -1.5 if name == "light" else 1, z + 0.5, 1)
    add(name, curve, parent)


bpy.ops.wm.read_factory_settings(use_empty=True)
tones = {name: material(name) for name in TONES}
for i, (name, m) in enumerate(MODELS.items()):
    group = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(group)
    root = bpy.data.objects.new(name, None)
    root.location = (i % 6 * 34, 0, 0 if i < 6 else -34)
    group.objects.link(root)
    for p in m["pipes"]:
        pipe(root, tones, *p)
    for pixels in m["needles"]:
        thread(root, "needle", tones["night"], pixels)
    x, low, high = m["light"]
    thread(root, "light", tones["side"], [(x, low), (x, high)])
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, "striders.blend"), compress=True)
