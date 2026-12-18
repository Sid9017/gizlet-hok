"""Build Moonford's spring assets using Blender 4.5."""

import sys
from math import cos, sin, tau
from pathlib import Path

from mathutils import Vector as V

sys.dont_write_bytecode = True
BASE = Path(__file__).resolve().parent
sys.path.insert(0, str(BASE.parents[1] / "scripts"))
import models as tools

tools.ROOT = BASE
tools.OUTPUT = BASE / "assets"
INK = "1c2338"
SOLE = "382634"
CREAM = "fff5ce"
GOLD = "ffbd43"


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


def tower():
    tools.reset()
    m = tools.Surface()
    wood = "745238"
    slate = "3e4445"
    m.loft(
        [
            (0, 0, -0.12, 1.11, 1.11),
            (0, 0, 0.11, 1.14, 1.14),
            (0, 0, 0.222, 1.02, 1.02),
            (0, 0, 0.32, 0.873, 0.873),
            (0, 0, 0.45, 0.865, 0.865),
        ],
        ["514e4b", "858279", "c9bfaa", "968e7d", "bdb6a1"],
        8,
    )
    m.loft(
        [(0, 0, 0.42, 0.672, 0.672), (0, 0, 1.21, 0.62, 0.62), (0, 0, 1.34, 0.77, 0.77)],
        ["6d706b", "a89d89", "5a4533"],
        8,
    )
    m.loft([(0, 0, 1.15, 0.527, 0.527), (0, 0, 1.92, 0.55, 0.55)], [GOLD, "ffffbb"], 8)
    for j in range(4):
        a = tau * (j + 0.5) / 4
        m.sweep(
            [(0.665 * cos(a), 0.665 * sin(a), z) for z in [0.41, 0.52, 1.94]],
            [0.122, 0.091, 0.094],
            ["4e392b", wood, "a5774c"],
            6,
        )
    for offset, scale in [(1.81, 1.0), (2.265, 0.66)]:
        rings = []
        for z, w, c in [
            (0, 0.88, wood),
            (0.087, 0.977, slate),
            (0.156, 0.99, "737974"),
            (0.21, 0.789, slate),
            (0.405, 0.39, "696f6a"),
            (0.49, 0.31, "a2a596"),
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
        [slate, "90806c", "bea581"],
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
    import actors

    requested = sys.argv[sys.argv.index("--") + 2 :]
    selected = [name for name in requested if name not in ("cast", "roster")]
    unknown = set(selected).difference(actors.NAMES)
    if unknown:
        raise ValueError(f"Unknown Moonford heroes {sorted(unknown)}")
    for name in selected or actors.NAMES:
        actors.create(actors.NAMES.index(name))
    if not selected and "roster" not in requested:
        guard()
        tower()
else:
    tower()
if not any(mode in sys.argv for mode in ("cast", "roster")):
    import garden
    import sanctuaries

    garden.make(BASE, finish, soft)
    sanctuaries.build(finish, soft)
    sanctuaries.vanguard(finish, soft)
