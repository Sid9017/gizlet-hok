"""Blender source for the untextured magic meshes. Run with -- . after the script."""

import sys
from math import cos, pi, sin, tau
from pathlib import Path

import bpy
from mathutils import Vector as V

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT.parents[1] / "scripts"))
import models as tools


# Local X faces the target. Export vertices with Y up and Z across.
# Each mesh carries an intensity ramp, shared by previews and active casts.
def value(c):
    return V((c, c, c))


def loft(m, rows, sides=7, phase=0):
    m.loft([row[:5] for row in rows], [value(row[5]) for row in rows], sides)


def spine(m, nodes, n=7, flat=1, guide=(0, 1, 0)):
    m.sweep([a[:3] for a in nodes], [a[3] for a in nodes], [value(a[4]) for a in nodes], n, flat, guide)


def fin(m, points, high, weight):
    # A folded volume with a dark cutting edge and a raised, luminous spine.
    pivot = sum((V(p) for p in points), V((0, 0, 0))) / len(points)
    rim = [m.add(p, value(weight)) for p in points]
    tips = [m.add(pivot + V((0, 0, z)), value(c)) for z, c in [(high, 0.97), (-high * 0.72, 0.23)]]
    for j in range(len(rim)):
        m.faces.extend([(tips[0], rim[j - 1], rim[j]), (tips[1], rim[j], rim[j - 1])])


def moon(m):
    # Crescent cut from an eccentric oval. Different front/back bevels.
    rows = []
    for j in range(19):
        u = j / 18
        a = (u - 0.5) * pi * 1.16
        w = 0.245 * sin(u * pi) + 0.005
        x, y = 0.90 * cos(a) - 0.32, sin(a)
        rows.append(
            [
                m.add((x + dx * w, y, h * w), value(c))
                for dx, h, c in [
                    (1, 0, 1),
                    (0.57, 0.42, 0.91),
                    (-0.48, 0.57, 0.48),
                    (-1, 0, 0.13),
                    (-0.45, -0.47, 0.52),
                    (0.6, -0.36, 0.87),
                ]
            ]
        )
    m.connect(rows, caps=True)
    for s in (-1, 1):
        fin(
            m,
            [(0.42, 0.12 * s, 0.04), (0.03, 0.05 * s, 0.09), (-0.38, 0.44 * s, 0.02), (0.33, 0.31 * s, 0.11)],
            0.099,
            0.66,
        )
    loft(
        m, [(0, 0, -0.23, 0.02, 0.02, 0.19), (0, 0, 0.03, 0.20, 0.20, 0.68), (0, 0, 0.25, 0.01, 0.01, 1.0)], 5
    )


def swallow(m):
    spine(
        m,
        [
            (-0.61, 0, 0, 0.01, 0.12),
            (-0.26, 0, 0.01, 0.127, 0.51),
            (0.23, 0, 0.02, 0.157, 0.84),
            (0.43, 0, 0.05, 0.088, 0.96),
            (0.69, 0, 0.06, 0.006, 1.0),
        ],
    )
    for s in (-1, 1):
        fin(
            m,
            [
                (0.33, 0, 0.02),
                (0.15, 0.43 * s, 0.17),
                (-0.36, 1.0 * s, 0.38),
                (-0.28, 0.53 * s, 0.01),
                (-0.21, 0, 0),
            ],
            0.09,
            0.68,
        )
        fin(
            m,
            [(0.05, 0, 0.06), (-0.37, 0.68 * s, 0.13), (-0.52, 0.75 * s, 0.14), (-0.38, 0.24 * s, -0.1)],
            0.06,
            0.29,
        )
        fin(m, [(-0.21, 0.09 * s, 0), (-0.94, 0.43 * s, 0.06), (-0.55, 0, -0.08)], 0.07, 0.56)


def spirit(m):
    # Whiskered river dragon. Two curved horns, a brow, long split fins.
    spine(
        m,
        [
            (-1, 0, -0.03, 0.014, 0.18),
            (-0.63, 0, 0, 0.14, 0.32),
            (-0.17, 0, 0, 0.26, 0.52),
            (0.24, 0, 0.04, 0.339, 0.86),
            (0.55, 0, 0.014, 0.264, 0.61),
            (0.78, 0, -0.04, 0.197, 0.83),
            (0.94, 0, -0.02, 0.097, 1),
        ],
        9,
        1.08,
    )
    for s in (-1, 1):
        spine(
            m,
            [
                (0.28, s * 0.193, 0.201, 0.095, 0.4),
                (0.113, s * 0.31, 0.353, 0.09, 0.7),
                (-0.406, s * 0.42, 0.514, 0.019, 1),
            ],
            5,
        )
        spine(
            m,
            [
                (0.78, s * 0.15, -0.038, 0.033, 1),
                (0.49, s * 0.415, -0.15, 0.04, 0.68),
                (0.11, s * 0.57, -0.05, 0.025, 0.5),
                (-0.59, s * 0.674, 0.20, 0.002, 0.83),
            ],
            5,
        )
        fin(
            m,
            [
                (0.16, 0.16 * s, 0.17),
                (-0.07, 0.48 * s, 0.24),
                (-0.86, 0.83 * s, 0.31),
                (-0.49, 0.27 * s, -0.1),
            ],
            0.12,
            0.61,
        )
        fin(m, [(-0.37, 0.14 * s, 0.088), (-0.968, 0.51 * s, 0.18), (-0.692, 0.09 * s, 0)], 0.052, 0.28)
        spine(
            m,
            [
                (0.349, 0.295 * s, 0.14, 0.05, 0.1),
                (0.52, 0.24 * s, 0.151, 0.089, 0.08),
                (0.659, 0.136 * s, 0.117, 0.022, 0.19),
            ],
            5,
        )
        spine(
            m,
            [
                (0.445, 0.295 * s, 0.17, 0.02, 0.97),
                (0.537, 0.265 * s, 0.199, 0.047, 1),
                (0.613, 0.175 * s, 0.143, 0.015, 0.98),
            ],
            5,
        )
    for j in range(3):
        x = 0.19 - j * 0.26
        spine(
            m,
            [
                (x, 0, 0.146, 0.114, 0.26),
                (x - 0.125, 0, 0.28, 0.111, 0.78),
                (x - 0.36, 0, 0.49 - 0.05 * j, 0.002, 0.93),
            ],
            5,
            0.59,
        )


def basalt(m):
    # Exposed fracture below the charred plate.
    rows = []
    for z, r, c in [
        (0, 0.6, 0.08),
        (0.19, 0.99, 0.22),
        (0.32, 0.94, 0.76),
        (0.37, 0.95, 0.25),
        (0.83, 0.71, 0.105),
        (1.0, 0.36, 0.32),
    ]:
        row = []
        for j in range(6):
            a = j * tau / 6
            row.append(
                m.add(
                    (
                        r * cos(a) + z * 0.42,
                        r * sin(a) * (0.76 + 0.23 * sin(a * 2)),
                        z * (0.86 + 0.16 * cos(a)),
                    ),
                    value(c + 0.05 * sin(4 * a)),
                )
            )
        rows.append(row)
    m.connect(rows, caps=True)


def spear(m):
    loft(
        m,
        [
            (0, 0, -0.97, 0.008, 0.008, 0.08),
            (-0.06, 0, -0.17, 0.465, 0.43, 0.23),
            (0, 0, 0.18, 0.40, 0.38, 0.72),
            (0.04, 0, 0.89, 0.027, 0.024, 1),
        ],
        5,
    )


def leaf(m):
    rows = []
    for j in range(8):
        f = j / 7
        x = 2 * f - 1
        w = 0.47 * sin(pi * f) + 0.006
        rows.append(
            [
                m.add((x, y * w, 0.19 * sin(4 * f) + z * w), value(c))
                for y, z, c in [(-1, 0, 0.49), (0, 0.45, 0.98), (1, 0, 0.19), (0, -0.12, 0.56)]
            ]
        )
    m.connect(rows, caps=True)


def thorn(m):
    spine(
        m,
        [
            (0, 0, 0, 0.301, 0.08),
            (-0.17, 0, 0.263, 0.228, 0.21),
            (-0.14, 0.02, 0.54, 0.163, 0.47),
            (0.047, 0.027, 0.866, 0.075, 0.69),
            (0.32, 0.045, 1.096, 0.002, 1.0),
        ],
        6,
        0.86,
    )
    for s in (-1, 1):
        spine(
            m,
            [
                (-0.14, 0, 0.265, 0.113, 0.22),
                (-0.01, s * 0.26, 0.37, 0.093, 0.48),
                (0.259, s * 0.381, 0.66, 0.002, 0.90),
            ],
            5,
        )


def lantern(m):
    loft(
        m,
        [
            (0, 0, -0.75, 0.015, 0.015, 0.38),
            (0, 0, -0.1, 0.411, 0.411, 0.68),
            (0, 0, 0.136, 0.411, 0.411, 0.87),
            (0, 0, 0.82, 0.005, 0.005, 1.0),
        ],
        6,
    )
    for s in (-1, 1):
        spine(
            m,
            [
                (s * 0.055, 0, -0.64, 0.053, 0.36),
                (s * 0.48, 0, -0.322, 0.092, 0.59),
                (s * 0.596, 0.0, 0.04, 0.076, 0.38),
                (s * 0.766, 0, 0.405, 0.008, 0.95),
            ],
            5,
        )


def build():
    tools.reset()
    folder = ROOT / "assets" / "magic"
    folder.mkdir(parents=True, exist_ok=True)
    for i, sculpt in enumerate((moon, swallow, spirit, basalt, spear, leaf, thorn, lantern)):
        m = tools.Surface()
        sculpt(m)
        obj = m.build(sculpt.__name__, flat=True)
        ramp = obj.data.color_attributes["Pigment"]
        for v in obj.data.vertices:
            k = m.paint[v.index][0]
            ramp.data[v.index].color = (k, k, k, 1.0)
        tools.activate(obj)
        bpy.ops.export_scene.gltf(
            filepath=str(folder / (obj.name + ".glb")),
            use_selection=True,
            export_format="GLB",
            export_yup=True,
            export_normals=False,
            export_vertex_color="NAME",
            export_vertex_color_name="Pigment",
            export_materials="EXPORT",
            export_animations=False,
        )
        obj.location = ((i % 4 - 1.5) * 2.65, (0.5 - i // 4) * 3, 0)
    bpy.ops.object.select_all(action="DESELECT")
    for area in bpy.context.screen.areas:
        if area.type == "VIEW_3D":
            pane = area.spaces.active
            pane.shading.color_type = "VERTEX"
            pane.overlay.show_overlays = False
            pane.region_3d.view_rotation = V((0, 9, -16)).to_track_quat("-Z", "Y")
            pane.region_3d.view_perspective = "ORTHO"
            pane.region_3d.view_distance = 9
    bpy.ops.wm.save_as_mainfile(filepath=str(ROOT / "art" / "spellcraft.blend"), compress=True)


if __name__ == "__main__":
    build()
