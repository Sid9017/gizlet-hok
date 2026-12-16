"""Blender 4.5 source builder for Moonford, running from the project root."""

import sys
from math import cos, sin, sqrt, tau
from pathlib import Path
from random import Random

import bpy
from mathutils import Vector

BASE = Path(__file__).resolve().parent
sys.path.insert(0, str(BASE.parents[1] / "scripts"))
import models as tools

tools.ROOT = BASE
tools.OUTPUT = BASE / "assets"
V = Vector
GOLD = "ecad52"
BRONZE = "9d5531"
IVORY = "fff3c4"
INK = "201939"
STEEL = "42527c"
PALE = "c5dafe"
# Hair shadow, hair light, coat, scarf, light, gem
PALETTE = [
    ("281543", "8769e7", "4c278a", "793fb9", "d3afff", "ff83f8"),
    ("912135", "ff7536", "7b2431", "303e8c", "ffae55", "ff5121"),
    ("596983", "fff2df", "105f67", "189591", "87eedd", "4dfeda"),
    ("207658", "bbf7ba", "105038", "6cab4a", "9ada7b", "94ff66"),
]


def limit_mesh(obj, name, triangles):
    tools.activate(obj)
    modifier = obj.modifiers.new("Handheld silhouette", "DECIMATE")
    modifier.ratio = min(1.0, triangles / sum(len(f.vertices) - 2 for f in obj.data.polygons))
    bpy.ops.object.modifier_apply(modifier=modifier.name)
    assert not obj.data.validate(verbose=True), name
    print("Budget", name, sum(len(f.vertices) - 2 for f in obj.data.polygons))


def face_surface(mesh, kind, first, end, jacket, hem):
    # Keep eyes, brows and facial shading on a curved front UV patch.
    mesh.materials.append(mesh.materials[0].copy())
    mat = mesh.materials[1]
    mat.name = "Painted face"
    tree = mat.node_tree
    node = tree.nodes.new("ShaderNodeTexImage")
    image = bpy.data.images.load(str(BASE / "assets/cast.png"))
    image.scale(512, 512)
    image.pack()
    node.image = image
    tree.links.new(node.outputs["Color"], tree.nodes.get("Principled BSDF").inputs["Base Color"])
    # A dedicated costume atlas avoids sampling facial features on the coat.
    fabric = mesh.materials[0].copy()
    fabric.name = "Woven uniform"
    mesh.materials.append(fabric)
    weave = fabric.node_tree.nodes.new("ShaderNodeTexImage")
    weave.image = bpy.data.images.load(str(BASE / "art/weave.png"))
    weave.image.scale(512, 512)
    weave.image.pack()
    fabric.node_tree.links.new(
        weave.outputs["Color"], fabric.node_tree.nodes.get("Principled BSDF").inputs["Base Color"]
    )
    uv = mesh.uv_layers.new(name="Face")
    for poly in mesh.polygons:
        if not all(jacket <= i < hem for i in poly.vertices) or poly.center.z < 0.31:
            continue
        poly.material_index = 2
        for loop in poly.loop_indices:
            idx = mesh.loops[loop].vertex_index
            x, _, z = mesh.vertices[idx].co
            u = 0.5 + max(-0.46, min(0.46, x * 1.23))
            t = max(0.03, min(0.974, (1.212 - z) * 1.067))
            uv.data[loop].uv = ((kind % 2 + u) * 0.5, 1 - (kind // 2 + t) * 0.5)
            c = 0.88 + 0.12 * max(0.0, mesh.vertices[idx].normal.z)
            mesh.color_attributes["Pigment"].data[idx].color = (c, c, c, 1)

    eye_u = [0.435, 0.433, 0.416, 0.415][kind]
    eye_v = [0.493, 0.487, 0.465, 0.493][kind]
    for poly in mesh.polygons:
        if not all(first <= i < end for i in poly.vertices) or poly.center.y > -0.133:
            continue
        poly.material_index = 1
        for loop in poly.loop_indices:
            index = mesh.loops[loop].vertex_index
            x, _, z = mesh.vertices[index].co
            u = eye_u + 0.635 * x
            t = eye_v - (z - 1.505) * 0.76 - 0.157 * x
            uv.data[loop].uv = ((kind % 2 + u) * 0.5, 1 - (kind // 2 + t) * 0.5)
            mesh.color_attributes["Pigment"].data[index].color = (1.0, 1.0, 1.0, 1.0)


def sculpt(name, kind):
    tools.reset()
    dark, hair, cloth, scarf, light, gem = PALETTE[kind]
    m = tools.Surface()
    # Reshape the existing project's human topology below the collar. Each
    # joint follows the new short-legged proportions of this character.
    body = tools.Surface()
    tools.tailored_body(body, kind in (1, 2))
    indices = {}
    for i, p in enumerate(body.points):
        if p.z > 1.37 or p.z < 0.21:
            continue
        q = V((p.x * 1.34, p.y * 1.19, p.z * 0.804))
        color = cloth if q.z > 0.65 else INK
        if q.z < 0.12:
            color = BRONZE
        indices[i] = m.add(q, color, body.skin[i])
    m.faces.extend(
        tuple(indices[i] for i in face) for face in body.faces if all(i in indices for i in face)
    )
    m.bone = "Head"
    first = len(m.points)
    complexion = "b86a49" if kind == 2 else "f5ae88"
    m.loft(
        [
            (0, -0.11, 1.225, 0.083, 0.15),
            (0, -0.095, 1.266, 0.192, 0.21),
            (0, -0.055, 1.353, 0.299, 0.28),
            (0, -0.028, 1.49, 0.336, 0.331),
            (0, -0.015, 1.642, 0.351, 0.328),
            (0, 0, 1.78, 0.282, 0.267),
            (0, 0.012, 1.85, 0.13, 0.18),
        ],
        complexion,
        24,
    )
    end = len(m.points)
    # Swept side locks, crest and layered fringe create a strong overhead silhouette.
    for i in range(16):
        a = tau * i / 16
        x, y = cos(a), sin(a)
        offset = 0.07 * sin(5 * a)
        tip = 1.13 + 0.14 * sin(7 * a) if kind in (0, 3) else 1.48 + 0.18 * sin(4 * a)
        if y < -0.43:
            m.sweep(
                [
                    (0.015, 0.018, 1.87),
                    (0.20 * x, 0.29 * y, 1.883 + offset * 0.5),
                    (0.39 * x, 0.38 * y, 1.703),
                    (0.42 * x - 0.073, 0.398 * y, 1.536 + offset),
                ],
                [0.083, 0.137, 0.09, 0.004],
                [dark, hair, dark, hair],
                7,
                0.71,
            )
        else:
            scale = 0.54 if kind in (0, 1) else 0.42
            if kind == 1:
                tip += 0.48
            m.sweep(
                [
                    (0.01, 0.032, 1.848),
                    (0.25 * x, 0.24 * y, 1.888 + offset),
                    (0.397 * x, 0.383 * y, 1.682 + offset),
                    (0.414 * x, 0.402 * y, 1.508 + offset),
                    (scale * x - 0.1, scale * y + 0.082, tip),
                ],
                [0.104, 0.148, 0.135, 0.109, 0.006],
                [dark, hair, dark, hair, dark],
                7,
                0.84,
            )
    for k in range(3):
        sx = 0.06 * k
        m.sweep(
            [
                (0.119 + sx, 0.05, 1.837),
                (0.08 + sx, -0.191, 1.933 - k * 0.047),
                (-0.04 + sx, -0.327, 1.767),
                (-0.198 + sx, -0.38, 1.632),
                (-0.387 + sx, -0.327, 1.67 - 0.07 * k),
            ],
            [0.075, 0.087, 0.073, 0.052, 0.002],
            [
                dark,
                PALE if kind == 0 else hair,
                IVORY if kind == 0 else hair,
                PALE if kind == 0 else dark,
                hair,
            ],
            6,
            0.6,
        )
    for side in [-1, 1]:
        x = side * 0.337
        m.sweep(
            [(x, -0.032, 1.52), (x * 1.18, -0.04, 1.52), (x * 1.47, -0.02, 1.63)],
            [0.062, 0.048, 0.003],
            [complexion, complexion, light],
            5,
            0.65,
        )
        m.sweep(
            [(x, -0.25, 1.54), (x * 1.114, -0.262, 1.43), (x * 1.17, -0.277, 1.30)],
            [0.01, 0.048, 0.002],
            [GOLD, gem, IVORY],
            5,
        )
    if kind == 0:
        m.sweep(
            [
                (0.279 + 0.109 * cos(a), -0.304, 1.747 + 0.105 * sin(a))
                for a in [-1.37 + i * 0.55 for i in range(9)]
            ],
            [0.001, 0.013, 0.019, 0.029, 0.038, 0.027, 0.022, 0.01, 0.002],
            GOLD,
            5,
        )
    if kind in (2, 3):
        m.bone = "Train"
        m.sweep(
            [
                (0, 0.13, 1.79),
                (0, 0.34, 1.998),
                (0.06, 0.63, 1.83),
                (0.16, 0.784, 1.299),
                (0.28, 1.02, 1.04),
            ],
            [0.10, 0.192, 0.173, 0.119, 0.009],
            [GOLD, hair, dark, hair, light],
            8,
        )
    jacket = len(m.points)
    m.bone = "Chest"
    m.loft(
        [
            (0, 0.005, 0.617, 0.295, 0.238),
            (0, 0, 0.729, 0.207, 0.168),
            (0, 0, 0.88, 0.24, 0.206),
            (0, 0, 1.037, 0.286, 0.228),
            (0, 0, 1.14, 0.182, 0.167),
        ],
        [light, cloth, dark, cloth, scarf],
        14,
        0.035,
    )
    m.loft(
        [
            (0, -0.012, 1.03, 0.257, 0.26),
            (0, -0.03, 1.127, 0.322, 0.256),
            (0, -0.012, 1.17, 0.29, 0.244),
            (0, -0.02, 1.23, 0.207, 0.216),
        ],
        [GOLD, scarf, light, cloth],
        12,
    )
    for side in (-1, 1):
        suffix = "+" if side > 0 else "-"
        m.bone = "Chest"
        m.sweep(
            [(side * 0.15, -0.16, 1.12), (side * 0.093, -0.23, 0.955), (side * 0.009, -0.22, 0.825)],
            [0.021, 0.036, 0.003],
            [GOLD, IVORY, BRONZE],
            5,
        )
        m.sweep(
            [
                (side * 0.073, 0.13, 1.12),
                (side * 0.208, 0.255, 0.91),
                (side * 0.29, 0.456, 0.57),
                (side * 0.37, 0.678, 0.412),
                (side * 0.42, 0.795, 0.52),
            ],
            [0.095, 0.179, 0.195, 0.172, 0.008],
            [GOLD, cloth, scarf, light, GOLD],
            7,
            0.22,
            (0, 1, 0),
        )
        m.bone = "Leg" + suffix
        m.loft(
            [
                (side * 0.155, 0.02, 0.299, 0.135, 0.13),
                (side * 0.147, 0, 0.367, 0.148, 0.147),
                (side * 0.135, 0, 0.57, 0.138, 0.131),
                (side * 0.13, 0, 0.657, 0.11, 0.114),
            ],
            [GOLD, cloth, dark, INK],
            8,
        )
        m.bone = "Shin" + suffix
        m.loft(
            [
                (side * 0.165, -0.052, 0.015, 0.109, 0.176),
                (side * 0.165, -0.068, 0.087, 0.117, 0.186),
                (side * 0.161, 0.02, 0.16, 0.089, 0.093),
                (side * 0.149, 0, 0.301, 0.123, 0.108),
                (side * 0.145, 0, 0.343, 0.129, 0.137),
            ],
            [BRONZE, INK, cloth, light, GOLD],
            8,
        )
        m.bone = "Arm" + suffix
        m.loft(
            [
                (side * 0.33, 0, 0.87, 0.082, 0.098),
                (side * 0.305, 0, 0.937, 0.155, 0.155),
                (side * 0.28, 0, 1.046, 0.144, 0.178),
                (side * 0.253, 0, 1.117, 0.057, 0.1),
            ],
            [cloth, GOLD, scarf, light],
            9,
        )
        m.bone = "Forearm" + suffix
        m.sweep(
            [
                (side * 0.339, 0, 0.91),
                (side * 0.379, 0, 0.812),
                (side * 0.439, -0.043, 0.714),
                (side * 0.479, -0.109, 0.659),
                (side * 0.504, -0.133, 0.599),
            ],
            [0.102, 0.105, 0.136, 0.096, 0.056],
            [cloth, light, GOLD, INK, BRONZE],
            8,
        )
    m.bone = "Pelvis"
    m.loft(
        [
            (0, 0, 0.311, 0.376, 0.31),
            (0, 0, 0.34, 0.391, 0.327),
            (0, 0, 0.392, 0.368, 0.296),
            (0, 0, 0.52, 0.317, 0.256),
            (0, 0, 0.668, 0.237, 0.208),
            (0, 0, 0.699, 0.248, 0.223),
        ],
        [dark, GOLD, cloth, scarf, cloth, IVORY],
        16,
        0.055,
    )
    m.sweep(
        [(0, -0.246, 0.551), (0, -0.259, 0.677), (0, -0.227, 0.755)],
        [0.002, 0.072, 0.001],
        [LIGHT, gem, GOLD],
        5,
    )
    hem = len(m.points)
    m.bone = "Pelvis"
    for i in range(8):
        angle = i * tau / 8.0
        m.sweep(
            [
                (0.228 * cos(angle), 0.202 * sin(angle), 0.671),
                (0.301 * cos(angle), 0.274 * sin(angle), 0.52),
                (0.392 * cos(angle), 0.335 * sin(angle), 0.33),
            ],
            [0.014, 0.018, 0.013],
            [IVORY, GOLD, IVORY],
            5,
        )
    for side in [-1, 1]:
        suffix = "+" if side > 0 else "-"
        m.bone = "Shin" + suffix
        x = 0.166 * side
        m.loft(
            [
                (x, -0.068, 0.027, 0.112, 0.164),
                (x, -0.076, 0.055, 0.115, 0.176),
                (x, -0.062, 0.111, 0.106, 0.147),
                (x, 0, 0.14, 0.121, 0.128),
                (x, 0, 0.21, 0.109, 0.114),
                (x, -0.014, 0.265, 0.119, 0.134),
            ],
            [INK, BRONZE, INK, cloth, INK, GOLD],
            9,
        )
        m.bone = "Forearm" + suffix
        m.sweep(
            [(side * 0.46, -0.12, 0.707), (side * 0.497, -0.128, 0.649), (side * 0.517, -0.166, 0.614)],
            [0.084, 0.097, 0.054],
            [GOLD, INK, cloth],
            7,
        )
    m.bone = "Forearm-"
    grip = V((-0.465, -0.104, 0.67))
    axis = V((-0.13, -0.93, 0.08)).normalized()
    m.sweep(
        [grip + axis * k for k in (-0.468, -0.261, 0.184, 0.49, 0.517)],
        [0.012, 0.032, 0.027, 0.04, 0.054],
        [GOLD, BRONZE, INK, GOLD, LIGHT],
        6,
    )
    center = grip + axis * 0.67
    if kind in (0, 3):
        m.sweep(
            [
                center + V((0.168 * cos(a), 0.03 * sin(a), 0.168 * sin(a)))
                for a in [tau * i / 14 for i in range(15)]
            ],
            [0.023] * 15,
            GOLD,
            5,
        )
        m.sweep(
            [center - axis * 0.116, center, center + axis * 0.136],
            [0.002, 0.09, 0.002],
            [IVORY, gem, LIGHT],
            5,
        )
    else:
        m.sweep(
            [grip + axis * k for k in (0.377, 0.521, 0.797, 1.033)],
            [0.052, 0.139, 0.097, 0.003],
            [BRONZE, GOLD, gem, IVORY],
            5,
            0.64,
        )
    # Asymmetric crown accent and contrasting back trim for overhead views.
    m.bone = "Head"
    if kind == 0:
        m.sweep(
            [
                (0.126, -0.115, 1.924),
                (0.032, -0.257, 1.944),
                (-0.112, -0.324, 1.815),
                (-0.231, -0.38, 1.682),
                (-0.411, -0.292, 1.595),
            ],
            [0.018, 0.079, 0.069, 0.042, 0.004],
            ["c3bfff", IVORY, PALE, IVORY, light],
            7,
            0.79,
        )
        for i in range(2):
            m.sweep(
                [
                    (-0.18, 0.222, 1.697),
                    (-0.205, 0.34, 1.764),
                    (-0.198, 0.411, 1.676),
                    (-0.25, 0.49, 1.466),
                    (-0.37, 0.471, 1.27),
                ],
                [0.033, 0.063, 0.056, 0.034, 0.001],
                [GOLD, IVORY, PALE, "8f7dcd", light],
                6,
            )
        m.sweep(
            [(-0.276, 0.233, 1.728), (-0.217, 0.333, 1.714), (-0.089, 0.36, 1.744)],
            [0.004, 0.036, 0.004],
            GOLD,
            6,
        )
    m.bone = "Chest"
    for s in [-1, 1]:
        m.sweep(
            [
                (0, 0.222, 1.12),
                (s * 0.149, 0.272, 0.969),
                (s * 0.215, 0.393, 0.829),
                (s * 0.31, 0.548, 0.612),
            ],
            [0.015, 0.033, 0.042, 0.004],
            [GOLD, light, GOLD, light],
            5,
            0.6,
        )
    obj = m.build(name)
    face_surface(obj.data, kind, first, end, jacket, hem)
    limit_mesh(obj, name, 2320)
    rig = tools.skeleton(obj, kind in (1, 2))
    tools.activate(rig)
    bpy.ops.object.mode_set(mode="EDIT")
    for bone in rig.data.edit_bones:
        for co in (bone.head, bone.tail):
            co.x *= 1.34
            co.y *= 1.19
            co.z *= 0.804
    bpy.ops.object.mode_set(mode="OBJECT")
    tools.save(name, True)


def tower():
    tools.reset()
    m = tools.Surface()
    m.loft(
        [
            (0, 0, h, w, w)
            for h, w in [
                (-0.24, 1.1),
                (0.09, 1.15),
                (0.15, 1.122),
                (0.18, 1.0),
                (0.31, 1.02),
                (0.37, 0.826),
                (0.47, 0.77),
                (0.533, 0.86),
                (0.55, 0.765),
                (1.25, 0.43),
                (1.74, 0.36),
                (1.93, 0.58),
                (2.08, 0.59),
                (2.15, 0.471),
            ]
        ],
        [INK, STEEL, GOLD, BRONZE, INK, GOLD, STEEL, BRONZE, INK, STEEL, INK, GOLD, BRONZE, STEEL],
        12,
    )
    for i in range(5):
        a = tau * i / 5

        def p(d, h, r=0, a=a):
            return (d * cos(a + r), d * sin(a + r), h)

        m.sweep(
            [
                p(1.14, 0.18),
                p(0.87, 0.52, 0.12),
                p(0.42, 1.36, 0.63),
                p(0.59, 2.18, 1.12),
                p(0.69, 2.83, 1.21),
                p(0.41, 3.22, 1.31),
            ],
            [0.071, 0.164, 0.104, 0.121, 0.08, 0.003],
            [GOLD, BRONZE, GOLD, LIGHT, BRONZE, GOLD],
            6,
            0.63,
        )
        m.sweep(
            [p(0.73, 0.26), p(0.58, 0.58), p(0.31, 1.51), p(0.172, 1.9)],
            [0.065, 0.139, 0.082, 0.116],
            [INK, STEEL, BRONZE, IVORY],
            6,
        )
    m.build("Bell citadel")
    tools.save("tower")


def landscape():
    # An orthographic camera over a sculpted height field. Reproject the UVs
    # after displacement to register every stone and lantern in the painting.
    tools.reset()
    rng = Random(147)
    obj = tools.Surface()
    uv = []
    rows = []
    profiles = []
    for line in (BASE / "banks.txt").read_text().splitlines():
        values = list(map(float, line.split()))
        profiles.append([V((x, -z, 0.0)) for x, z in zip(values[::2], values[1::2], strict=True)])

    def height(x, z):
        # Only lift points on the non-playable side of a bank, including
        # their camera projection parallax. Keep the entire combat plane flat.
        for points in profiles:
            p = V((x, -z, 0.0))
            hits = 0
            distance = 1e6
            for a, b in zip(points, points[1:] + points[:1]):
                axis = b - a
                if (a.y > p.y) != (b.y > p.y) and p.x < a.x + (p.y - a.y) * axis.x / axis.y:
                    hits += 1
                foot = a + axis * max(0.0, min(1.0, (p - a).dot(axis) / axis.length_squared))
                distance = min(distance, (foot - p).length)
            if hits % 2:
                return max(0.0, min(1.0, (distance - 20.0) / 57.0)) * (
                    29.0 + 7.0 * sin(x * 0.09) + 4.0 * cos(z * 0.129)
                )
        return 0.0

    for j in range(41):
        row = []
        for i in range(53):
            u, v = i / 52, j / 40
            x, z = 810 * (u - 0.5), 810 * (v - 0.464)
            h = height(x, z)
            idx = obj.add((x, -z - h * sqrt(7) / 3, h), "ffffff")
            uv.append((u, 1 - v))
            row.append(idx)
            obj.upward.add(idx)
        rows.append(row)
    obj.connect(rows, closed=False)
    terrain = obj.build("Moonford • lowlands")
    data = terrain.data
    data.color_attributes.remove(data.color_attributes["Pigment"])
    coords = data.uv_layers.new(name="Ortho")
    for loop in data.loops:
        coords.data[loop.index].uv = uv[loop.vertex_index]
    mat = data.materials[0]
    tex = mat.node_tree.nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(str(BASE / "art/ford.png"))
    tex.image.pack()
    mat.node_tree.links.new(
        tex.outputs["Color"], mat.node_tree.nodes.get("Principled BSDF").inputs["Base Color"]
    )
    # Separate angular crystal clusters stand clear of the paths.
    garden = tools.Surface()
    stone = set()
    for x, z in [(-303.0, 21.0), (311.0, 48.0), (90.0, -271.0), (-91.0, 291.0)]:
        for i in range(4):
            cx = x + rng.uniform(-14, 14)
            cy = -z + rng.uniform(-8, 8)
            w = rng.uniform(2.0, 5.0)
            h = rng.uniform(9.0, 23.0)
            garden.loft(
                [(cx, cy, 0, w, w), (cx + 2, cy, h * 0.62, w * 1.24, w), (cx + 4, cy + 1, h, 0.05, 0.05)],
                ["19334c", "3886a2", "9bd9ef"],
                5,
            )
    # Building the silhouette directly from the movement polygons keeps the
    # top-down footprint, collision edges and raised walls in the same space.
    for group, profile in enumerate(profiles):
        inside = V((0, 0, 0))
        for point in profile:
            inside += point / len(profile)
        for i in range(1, 4):
            a, b = profile[i : i + 2]
            direction = (b - a).normalized()
            inward = V((-direction.y, direction.x, 0.0))
            if inward.dot(inside - a) < 0:
                inward = -inward
            if i != 2 and (i + group) % 2 == 0:
                continue
            count = max(2, round((b - a).length / 28))
            for j in range(count):
                start = a.lerp(b, j / count) + direction * 0.42
                finish = a.lerp(b, (j + 1) / count) - direction * 0.42
                h = rng.uniform(12, 19)
                first = len(garden.points)
                if i == 2:
                    # Capped, staggered masonry.
                    rows = []
                    for z, margin, c in [
                        (-3, 0.0, "21364a"),
                        (h * 0.65, 1.0, "375068"),
                        (h * 0.78, 0.0, "c39453"),
                        (h * 0.84, 0.0, "e8c481"),
                        (h, 1.4, "627671"),
                    ]:
                        row = []
                        for pos, dx, dy in [
                            (start, 1, 1),
                            (finish, -1, 1),
                            (finish, -1, 16),
                            (start, 1, 16),
                        ]:
                            width = dy + margin * (1 if dy < 3 else -1)
                            row.append(
                                garden.add(pos + direction * dx * margin + inward * width + V((0, 0, z)), c)
                            )
                        rows.append(row)
                    garden.connect(rows, caps=True)
                # Moss cushions and slate outcrops stay within the bank.
                mid = (start + finish) * 0.5 + inward * (22 if i == 2 else 19)
                radius = min(16.0, (finish - start).length * 0.65)
                x, y = mid.x, mid.y
                garden.loft(
                    [
                        (x, y, -1, radius, radius),
                        (x, y, h * 0.69, radius * 0.94, radius * 0.9),
                        (x + 3, y, h * 1.18, radius * 0.86, radius * 0.72),
                        (x + 2, y, h * 1.24, radius * 0.69, radius * 0.6),
                    ],
                    ["152342", "385068", "507961", "76a754"],
                    7,
                    0.06,
                )
                stone.update(range(first, len(garden.points)))
                for k in range(4):
                    root = mid + V((rng.uniform(-6, 6), rng.uniform(-6, 6), h * 0.92))
                    top = root + V((rng.uniform(-9, 9), rng.uniform(-9, 9), rng.uniform(7, 16)))
                    leaf = rng.choice(["63bca1", "67a977", "acc879", "ff9982", "b4aaf9"])
                    garden.sweep(
                        [root, root.lerp(top, 0.48), top], [0.6, 3.0, 0.02], ["215448", leaf, leaf], 3, 0.7
                    )
        x, y, _ = profile[3].lerp(inside, 0.20)
        for k in range(4):
            height = rng.uniform(18.0, 37.0)
            u, w = x + rng.uniform(-10.0, 10.0), y + rng.uniform(-10.0, 10.0)
            garden.loft(
                [
                    (u, w, -1.0, 5.0, 5.0),
                    (u, w, height * 0.65, 6.0, 6.0),
                    (u + 4.0, w + 2.0, height, 0.01, 0.01),
                ],
                ["284e78", "34c8ed", "ccfaff"],
                5,
            )
    bank = garden.build("Capped walls, hillocks and shore crystals")
    # Map the hand-painted bank onto the rocky parts of the 3D mesh.
    substrate = bank.data.materials[0]
    wall = substrate.copy()
    bank.data.materials.append(wall)
    rocks = wall.node_tree.nodes.new("ShaderNodeTexImage")
    rocks.image = tex.image
    wall.node_tree.links.new(
        rocks.outputs["Color"], wall.node_tree.nodes.get("Principled BSDF").inputs["Base Color"]
    )
    mapping = bank.data.uv_layers.new(name="Stone")
    # Orthographic projection for the masonry's point of contact with the
    # riverbank. Raised facets pick up a natural variation of stone and moss.
    colored = set()
    for face in bank.data.polygons:
        if face.vertices[0] not in stone:
            continue
        face.material_index = 1
        for index in face.loop_indices:
            k = bank.data.loops[index].vertex_index
            x, y, z = bank.data.vertices[k].co
            u = 0.5 + x / 810.0
            t = 0.536 + (y + z * sqrt(7) / 3) / 810.0
            mapping.data[index].uv = (u, t)
            # Preserve painted light, bevels and the thin brass line on top.
            if k in colored:
                continue
            colored.add(k)
            pigment = bank.data.color_attributes["Pigment"].data[k]
            c = V(pigment.color[:3])
            if garden.paint[k].x > 0.7:
                pigment.color = (1.0, 0.75, 0.28, 1.0)
            else:
                pigment.color = (*(min(1.0, 0.45 + 0.85 * v) for v in c), 1.0)

    # Horizontal coordinates map to (x, -y) in the exported GLB. Reject
    # any raised rock, wall or decoration that crosses into a walkable area.
    def on_bank(p):
        if abs(p.x) > 284 or abs(p.y) > 212 or p.z <= 0:
            return True
        for line in profiles:
            crossings = sum(
                (a.y > p.y) != (b.y > p.y) and p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y)
                for a, b in zip(line, line[1:] + line[:1])
            )
            if crossings % 2:
                return True
        return False

    for mesh in (data, bank.data):
        mesh.calc_loop_triangles()
        assert all(on_bank(v.co) for v in mesh.vertices), mesh.name
        assert all(on_bank(t.center) for t in mesh.loop_triangles), mesh.name
    tools.save("valley")


LIGHT = IVORY
for i, name in enumerate(("lilac", "ember", "tide", "fern")):
    sculpt(name, i)
tower()
landscape()
