"""Build Moonford's spring assets using Blender 4.5 and the human base bundle."""

import sys
from math import cos, sin, tau
from pathlib import Path

import bpy
from mathutils import Vector as V

BASE = Path(__file__).resolve().parent
sys.path.insert(0, str(BASE.parents[1] / "scripts"))
import models as tools

tools.ROOT = BASE
tools.OUTPUT = BASE / "assets"
INK = "1c2338"
SOLE = "382634"
CREAM = "fff5ce"
GOLD = "ffbd43"

# Cloth, hood, deepest fold, scarf, badge.
DYES = [
    ("58519f", "7974ce", "302956", "ffac32", "ffe577"),
    ("bd3834", "e95636", "64223a", "253d5c", "fff2b4"),
    ("166a89", "3699b5", "193855", "cdf7dc", "ffc255"),
    ("458448", "78ac42", "204b41", "ff7162", "ffeab7"),
]


def soft(m, center, radii, dye, n=10, rows=5):
    x, y, z = center
    w, d, h = radii
    angles = [(i / rows - 0.5) * tau * 0.48 for i in range(rows + 1)]
    m.loft([(x, y, z + h * sin(a), w * cos(a), d * cos(a)) for a in angles], dye, n)


def finish(m, name):
    # Bake broad highlights and cool ambient shadow onto each curved piece.
    obj = m.build(name)
    colors = obj.data.color_attributes["Pigment"]
    light = V((-0.45, -0.55, 0.92)).normalized()
    for vertex in obj.data.vertices:
        n = vertex.normal
        t = min(1.0, max(0.0, (n.dot(light) + 0.24) * 1.24))
        lit = t * t * (3.0 - 2.0 * t)
        rim = max(0.0, n.dot(V((0.68, 0.39, 0.62)))) ** 4
        rgb = m.paint[vertex.index]
        tint = [
            c * (0.58 + 0.39 * lit + 0.09 * n.z) + r * rim + 0.025 * lit
            for c, r in zip(rgb, (0.09, 0.12, 0.11))
        ]
        colors.data[vertex.index].color = (*(max(0.0, min(1.0, v)) for v in tint), 1.0)
    return obj


def lining(m, heavy):
    # Keep the human shoulder, knee and elbow topology and its joint weights
    # under the clothes. Simplify only this mostly enclosed mesh.
    original = tools.Surface()
    tools.tailored_body(original, heavy)
    body = tools.Surface()
    indices = {}
    for i, p in enumerate(original.points):
        if 0.23 < p.z < 1.37:
            indices[i] = body.add((p.x * 1.34, p.y * 1.19, p.z * 0.804), INK, original.skin[i])
    body.faces = [
        tuple(indices[i] for i in face) for face in original.faces if all(i in indices for i in face)
    ]
    temp = body.build("Cotton lining")
    tools.activate(temp)
    reduce = temp.modifiers.new("Under costume", "DECIMATE")
    reduce.ratio = min(1.0, 320 / sum(len(f.vertices) - 2 for f in temp.data.polygons))
    bpy.ops.object.modifier_apply(modifier=reduce.name)
    for p in temp.data.vertices:
        weights = {temp.vertex_groups[g.group].name: g.weight for g in p.groups}
        m.add(p.co, INK, weights)
    m.faces.extend(tuple(f.vertices) for f in temp.data.polygons)
    bpy.data.objects.remove(temp, do_unlink=True)


def blossom(m, center, size, color):
    for j in range(5):
        a = tau * j / 5
        soft(
            m,
            V(center) + V((cos(a), 0, sin(a))) * size * 0.61,
            (size * 0.465, size * 0.32, size * 0.465),
            color,
            6,
            3,
        )
    soft(m, V(center) + V((0, -size * 0.35, 0)), (size * 0.34,) * 3, GOLD, 6, 3)


def sculpt(name, i):
    tools.reset()
    m = tools.Surface()
    heavy = i in (1, 2)
    lining(m, heavy)
    cloth, hood, fold, scarf, badge = DYES[i]
    m.bone = "Pelvis"
    m.loft(
        [
            (0, 0, 0.416, 0.292, 0.238),
            (0, 0, 0.461, 0.326, 0.253),
            (0, 0, 0.6, 0.284, 0.218),
            (0, 0, 0.75, 0.24, 0.197),
        ],
        [fold, cloth, cloth, cloth],
        12,
    )
    m.loft(
        [(0, 0, 0.592, 0.29, 0.224), (0, 0, 0.625, 0.301, 0.234), (0, 0, 0.704, 0.284, 0.227)],
        [fold, INK, INK],
        12,
    )
    m.bone = "Chest"
    m.loft(
        [
            (0, 0, 0.647, 0.262, 0.201),
            (0, 0, 0.836, 0.305, 0.245),
            (0, 0, 1.016, 0.326, 0.248),
            (0, 0, 1.138, 0.242, 0.19),
        ],
        [fold, cloth, hood, cloth],
        14,
    )
    m.sweep(
        [(-0.22, -0.11, 1.092), (-0.113, -0.252, 0.948), (0.056, -0.247, 0.81), (0.164, -0.187, 0.674)],
        [0.052, 0.048, 0.042, 0.034],
        fold,
        6,
        0.46,
    )
    m.loft(
        [
            (0, 0, 1.003, 0.299, 0.27),
            (0, 0, 1.069, 0.371, 0.322),
            (0, 0, 1.148, 0.38, 0.338),
            (0, 0, 1.19, 0.346, 0.31),
        ],
        [scarf, scarf, scarf, badge],
        14,
    )
    soft(m, (0, -0.267, 0.949), (0.073, 0.067, 0.073), badge, 9, 4)
    # Loop the sash knot off center. A narrow obi distinguishes the styles.
    m.bone = "Pelvis"
    m.loft([(0, 0, 0.626, 0.311, 0.251), (0, 0, 0.657, 0.306, 0.247)], scarf, 14)
    soft(m, (0.117, -0.227, 0.652), (0.064, 0.051, 0.055), badge, 8, 3)
    if i == 2:
        m.sweep(
            [(-0.27, -0.12, 0.68), (-0.093, -0.264, 0.804), (0.16, -0.22, 1.014), (0.259, -0.131, 1.081)],
            [0.04, 0.049, 0.054, 0.032],
            scarf,
            6,
            0.45,
        )
    if i == 3:
        for side in [-1, 1]:
            m.sweep(
                [(0.142, -0.196, 0.688), (0.158 * side, -0.267, 0.562), (0.275 * side, -0.174, 0.402)],
                [0.034, 0.086, 0.003],
                scarf,
                7,
                0.34,
            )
    for s in [-1, 1]:
        suffix = "+" if s > 0 else "-"
        m.bone = "Leg" + suffix
        m.loft(
            [
                (s * 0.167, 0, 0.293, 0.107, 0.108),
                (s * 0.165, 0, 0.381, 0.147, 0.161),
                (s * 0.144, 0, 0.56, 0.139, 0.146),
            ],
            [fold, fold, cloth],
            9,
        )
        m.bone = "Shin" + suffix
        x = s * 0.174
        m.loft(
            [
                (x, -0.06, 0.017, 0.132, 0.199),
                (x, -0.074, 0.053, 0.147, 0.214),
                (x, -0.081, 0.121, 0.142, 0.202),
                (x, -0.009, 0.204, 0.115, 0.121),
                (x, 0, 0.33, 0.124, 0.131),
            ],
            [SOLE, SOLE, INK, INK, fold],
            10,
        )
        m.loft(
            [(x, 0, 0.205, 0.133, 0.139), (x, 0, 0.234, 0.138, 0.147), (x, 0, 0.263, 0.135, 0.14)],
            [fold, scarf, scarf],
            9,
        )
        m.bone = "Arm" + suffix
        m.sweep(
            [(s * 0.211, 0, 1.015), (s * 0.331, 0, 1.016), (s * 0.379, 0.01, 0.871), (s * 0.396, 0, 0.808)],
            [0.138, 0.162, 0.156, 0.137],
            [cloth, hood, cloth, fold],
            10,
        )
        m.bone = "Forearm" + suffix
        m.sweep(
            [(s * 0.356, 0, 0.903), (s * 0.402, 0, 0.79), (s * 0.434, -0.026, 0.735)],
            [0.125, 0.117, 0.105],
            [fold, INK, scarf],
            9,
        )
        soft(m, (s * 0.469, -0.058, 0.62), (0.135, 0.134, 0.144), INK, 10, 5)
        soft(m, (s * 0.38, -0.157, 0.675), (0.055, 0.056, 0.075), INK, 7, 3)
    faces.face(m, i, soft, blossom)
    faces.prop(m, i, soft, blossom)
    # Distinguish the physique as well as the hair: a stockier drummer,
    # broad-shouldered tide keeper and shorter forest courier.
    for k, v in enumerate(m.points):
        if next(iter(m.skin[k]), None) in ("Head", "Smile", "Eyes", "Brows", "Trinket", "Train"):
            continue
        if abs(v.x) < 0.32 and v.z < 1.16:
            v.x *= [0.93, 1.16, 1.07, 0.91][i]
            v.y *= [0.92, 1.09, 1.02, 0.9][i]
    obj = finish(m, name)
    rig = tools.skeleton(obj, heavy)
    tools.activate(rig)
    bpy.ops.object.mode_set(mode="EDIT")
    for bone in rig.data.edit_bones:
        for co in (bone.head, bone.tail):
            co.x *= 1.34
            co.y *= 1.19
            co.z *= 0.804
    faces.joints(rig)
    bpy.ops.object.mode_set(mode="OBJECT")
    faces.motion(rig, i)
    tools.save(name, True)
    # Preserve the complete rig and source geometry in the journal, and
    # derive a smaller skinned copy for the overhead view only.
    tools.activate(obj)
    modifier = obj.modifiers.new("Handheld camera", "DECIMATE")
    modifier.ratio = 2450 / sum(len(f.vertices) - 2 for f in obj.data.polygons)
    bpy.ops.object.modifier_move_to_index(modifier=modifier.name, index=0)
    bpy.ops.object.modifier_apply(modifier=modifier.name)
    # Collapsed details can create coincident triangles. Remove and recheck.
    obj.data.validate()
    assert not obj.data.validate(verbose=True)
    bpy.ops.export_scene.gltf(
        filepath=str(BASE / "assets" / (name + "-field.glb")),
        export_format="GLB",
        export_yup=True,
        export_vertex_color="NAME",
        export_vertex_color_name="Pigment",
        export_animations=True,
        export_force_sampling=True,
        export_animation_mode="ACTIVE_ACTIONS",
        export_optimize_animation_size=False,
        export_frame_range=True,
    )


def tower():
    tools.reset()
    m = tools.Surface()
    wood = "9c4031"
    slate = "293952"
    m.loft(
        [
            (0, 0, -0.12, 1.11, 1.11),
            (0, 0, 0.11, 1.14, 1.14),
            (0, 0, 0.222, 1.02, 1.02),
            (0, 0, 0.32, 0.873, 0.873),
            (0, 0, 0.45, 0.865, 0.865),
        ],
        ["67606a", "948472", "dac6a1", "b7a281", "e4cd96"],
        8,
    )
    m.loft(
        [(0, 0, 0.42, 0.672, 0.672), (0, 0, 1.21, 0.62, 0.62), (0, 0, 1.34, 0.77, 0.77)],
        [wood, "fc8a44", "e43520"],
        8,
    )
    m.loft([(0, 0, 1.15, 0.527, 0.527), (0, 0, 1.92, 0.55, 0.55)], [GOLD, "ffffbb"], 8)
    for j in range(4):
        a = tau * (j + 0.5) / 4
        m.sweep(
            [(0.665 * cos(a), 0.665 * sin(a), z) for z in [0.41, 0.52, 1.94]],
            [0.122, 0.091, 0.094],
            ["4c2c34", wood, "de5331"],
            6,
        )
    for offset, scale in [(1.81, 1.0), (2.265, 0.66)]:
        rings = []
        for z, w, c in [
            (0, 0.88, wood),
            (0.087, 0.977, slate),
            (0.156, 0.99, "587285"),
            (0.21, 0.789, slate),
            (0.405, 0.39, "627784"),
            (0.49, 0.31, "96abb3"),
        ]:
            row = []
            for j in range(16):
                a = j * tau / 16
                corner = (1 - cos(4 * a)) * 0.5
                width = w * scale / max(abs(cos(a)), abs(sin(a)))
                row.append(
                    m.add((cos(a) * width, sin(a) * width, offset + z * scale + 0.13 * corner * w * w), c)
                )
            rings.append(row)
        m.connect(rings, caps=True)
    m.loft(
        [(0, 0, 2.532, 0.221, 0.221), (0, 0, 2.747, 0.158, 0.158), (0, 0, 2.984, 0.034, 0.034)],
        [slate, GOLD, GOLD],
        8,
    )
    finish(m, "Twin eaves")
    tools.save("tower")


def guard():
    tools.reset()
    m = tools.Surface()
    for s in [-1, 1]:
        m.loft(
            [
                (s * 0.136, -0.041, 0.0, 0.109, 0.154),
                (s * 0.136, -0.05, 0.174, 0.13, 0.164),
                (s * 0.109, 0, 0.45, 0.12, 0.11),
            ],
            INK,
            6,
        )
    m.loft(
        [(0, 0, 0.192, 0.29, 0.25), (0, 0, 0.51, 0.224, 0.194), (0, 0, 0.705, 0.288, 0.224)],
        ["9fa3b6", "ffffff", "eeeeec"],
        8,
    )
    m.loft(
        [
            (0, 0, 0.628, 0.236, 0.201),
            (0, 0, 0.8, 0.367, 0.324),
            (0, 0, 1.045, 0.345, 0.349),
            (0, 0, 1.128, 0.206, 0.214),
        ],
        INK,
        9,
    )
    for s in [-1, 1]:
        soft(m, (s * 0.129, -0.299, 0.921), (0.045, 0.045, 0.075), CREAM, 5, 2)
    m.loft(
        [
            (0, 0, 1.012, 0.574, 0.57),
            (0, 0, 1.096, 0.603, 0.598),
            (0, 0, 1.431, 0.131, 0.131),
            (0, 0, 1.48, 0.062, 0.061),
        ],
        ["717078", "ffffff", "f4ffff", "ffffff"],
        10,
    )
    finish(m, "Rice field sentry")
    tools.save("guard")


sys.path.insert(0, str(BASE))
if "ground" not in sys.argv:
    import faces

    for i, name in enumerate(("lilac", "ember", "tide", "fern")):
        sculpt(name, i)
    tower()
    guard()
if "cast" not in sys.argv:
    import garden

    garden.make(BASE, finish, soft)
