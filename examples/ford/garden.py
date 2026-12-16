"""Editable spring scenery. Blender objects are batched only at GLB export."""

from itertools import pairwise
from math import cos, sin, tau
from random import Random

import bpy
import models as tools
from mathutils import Vector as V


# Positive Z points down the screen in the runtime.
def point(t, w, h):
    return (0.76 * t + 0.65 * w, 0.76 * w - 0.65 * t, h)


def shore(t):
    return 66 + 7 * sin(t * 0.023) + 3 * cos(0.047 * t)


def make(base, finish, soft):
    tools.reset()
    rng = Random(546)
    objects = {}
    anchors = []
    profiles = []
    for line in (base / "banks.txt").read_text().splitlines():
        xy = list(map(float, line.split()))
        profiles.append([V((x, -y, 0)) for x, y in zip(xy[::2], xy[1::2], strict=True)])

    def inside(p):
        return any(
            sum(
                (a.y > p.y) != (b.y > p.y) and p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y)
                for a, b in zip(line, line[1:] + line[:1])
            )
            % 2
            for line in profiles
        )

    sites = [
        (k, float(x), float(z), float(size))
        for k, x, z, size in (
            l.split() for l in (base / "grove.txt").read_text().splitlines() if l and l[0] != "#"
        )
    ]

    def add(m, name, group="valley", anchor=None, weights=None):
        if name in ("Riverbed", "Running water", "Meadow", "Silt path"):
            m.upward.update(range(len(m.points)))
        if group == "valley" and name not in ("Meadow", "Silt path", "Riverbed", "Ford pebble"):
            for v in m.points:
                assert inside(v) or abs(v.x) > 284 or abs(v.y) > 212, (name, tuple(v))
        obj = finish(m, name)
        if group == "valley":
            uv = obj.data.uv_layers.new(name="Stone and earth")
            for loop in obj.data.loops:
                v = obj.data.vertices[loop.vertex_index].co
                uv.data[loop.index].uv = (v.x * 0.01, v.y * 0.01)
        if group == "rushes":
            colors = obj.data.color_attributes["Pigment"]
            for k, pt in enumerate(m.paint):
                colors.data[k].color = (*(max(0.0, min(1.0, v * rng.uniform(0.92, 1.0))) for v in pt), 1.0)
        objects.setdefault(group, []).append(obj)
        if anchor is not None:
            mesh = obj.data
            attr = mesh.uv_layers.new(name="Motion")
            for loop in mesh.loops:
                k = loop.vertex_index
                attr.data[loop.index].uv = (weights[k], len(anchors) + 0.5)
            anchors.append(anchor)
        return obj

    def color(code):
        return tools.tint(code)

    def shade(t, w):
        x, y, _ = point(t, w, 0)
        sh = 1.0
        for _, tx, tz, s in sites:
            d = ((x - tx - 18) ** 2 + (y + tz + 14) ** 2) / (65 * s) ** 2
            sh = min(sh, 0.64 + max(0.0, d) * 0.36)
        return min(1.0, sh) * (0.977 + 0.042 * sin(t * 0.083 + w * 0.03) + 0.036 * cos(w * 0.05 - t * 0.02))

    # A broad, shallow channel and dry banks share the exact shoreline.
    for sign in [-1, 1]:
        m = tools.Surface()
        rows = []
        for j in range(49):
            t = (j - 24) * 29.0
            row = []
            for n, offset in enumerate([0, 6, 13, 23, 40, 61, 87, 120, 164, 223, 321, 440, 650]):
                w = sign * (shore(t) + offset)
                lane = abs(t - 10 * sin(w * 0.034))
                grass = color("509c4c" if lane < 143 else "207551")
                if n < 3:
                    grass = color(["9a9980", "d5ca73", "a6c848"][n])
                elif n % 3 == 1:
                    grass = grass.lerp(color("c2d338"), 0.32)
                mix = min(1, max(0, (lane - 51.0) / 46))
                h = min(1.0, offset / 15) * mix * (1.5 + 1.2 * sin(t * 0.072 + w * 0.013))
                row.append(m.add(point(t, w, h - 0.95), color("d0a765").lerp(grass, mix) * shade(t, w)))
            rows.append(row)
        m.connect(rows, closed=False)
        add(m, "Meadow")
        # Independently sculpt the road with warm irregular worn edges.
        m = tools.Surface()
        rows = []
        for j in range(31):
            offset = j * 21.0
            center = 10 * sin(0.034 * (offset + 68) * sign)
            width = 56.0 + 6 * sin(offset * 0.062)
            row = []
            for f, c in [
                (-1.0, "c9b069"),
                (-0.88, "e1bd73"),
                (-0.69, "f3c78a"),
                (-0.14, "f4ce92"),
                (0.3, "f6d18b"),
                (0.82, "e9bc74"),
                (1.0, "c9ae66"),
            ]:
                t = center + width * f
                w = sign * (shore(t) + offset)
                row.append(m.add(point(t, w, -0.27 + 0.22 * (1 - f * f)), color(c) * shade(t, w)))
            rows.append(row)
        m.connect(rows, closed=False)
        add(m, "Silt path")
    for river in [False, True]:
        m = tools.Surface()
        rows = []
        for j in range(97):
            t = (j - 48) * 14.0
            width = shore(t) + 1.0
            row = []
            for edge, c in [
                (-1.0, "9dd6a1"),
                (-0.94, "65cfa9"),
                (-0.78, "38baa7"),
                (-0.52, "23a9a5"),
                (-0.22, "188f99"),
                (0.17, "168f97"),
                (0.54, "219d9b"),
                (0.78, "35b4a2"),
                (0.94, "65d5ae"),
                (1.0, "9cdbac"),
            ]:
                w = width * edge
                h = -0.4 if river else -6 + 5 * edge**2
                row.append(m.add(point(t, w, h), color(c) * shade(t, w) if river else "347474"))
            rows.append(row)
        m.connect(rows, closed=False)
        obj = add(m, "Running water" if river else "Riverbed", "stream" if river else "valley")
        if river:
            uv = obj.data.uv_layers.new(name="Flow")
            for loop in obj.data.loops:
                k = loop.vertex_index
                uv.data[loop.index].uv = (k // 10 / 96, 1 - k % 10 / 9)

    def crag(x, y, w, h, back=False):
        m = tools.Surface()
        rows = []
        n = 7
        scale = [rng.uniform(0.82, 1.14) for _ in range(n)]
        for f, rad, c in [
            (-0.3, 0.96, "455551"),
            (0.26, 1.0, "69786a"),
            (0.65, 0.83, "767d66"),
            (0.77, 0.77, "6c9f46"),
            (1.0, 0.43, "99bf59"),
        ]:
            row = []
            for i in range(n):
                a = i * tau / n
                r = w * rad * scale[i]
                row.append(
                    m.add((x + r * cos(a), y + 0.79 * r * sin(a), h * f * (0.94 + 0.08 * cos(3 * a))), c)
                )
            rows.append(row)
        m.connect(rows, caps=True)
        if all(inside(v) or abs(v.x) > 284 or abs(v.y) > 212 for v in m.points):
            add(m, "Mossy outcrop" if back else "Shore wall")

    for line in profiles:
        mid = sum(line, V((0, 0, 0))) / len(line)
        for a, b in pairwise(line[:6]):
            axis = (b - a).normalized()
            normal = V((-axis.y, axis.x, 0.0))
            if normal.dot(mid - a) < 0:
                normal = -normal
            count = max(1, round((b - a).length / 49))
            for j in range(count):
                center = a.lerp(b, (j + 0.5) / count)
                if abs(center.x) > 360 or abs(center.y) > 355:
                    continue
                w = rng.uniform(14, 27)
                q = center + normal * (w * 1.165) + axis * rng.uniform(-9, 9)
                if rng.random() > 0.24:
                    crag(q.x, q.y, w, rng.uniform(9, 29))
                if j % 3 == 0:
                    q = center + normal * 68
                    crag(q.x, q.y, 43, rng.uniform(24, 52), True)
    # Stone lamps and hand-shaped posts, rails, roof ridges.
    for x, y in [(-249, -12), (65, 224), (268, -50), (-117, -264)]:
        m = tools.Surface()
        m.loft(
            [
                (x, y, h, w, w)
                for h, w in [
                    (-2, 13),
                    (6, 13),
                    (8, 8),
                    (26, 6),
                    (28, 11),
                    (32, 11),
                    (33, 8),
                    (45, 8),
                    (46, 15),
                    (49, 15),
                    (56, 4),
                    (61, 2),
                ]
            ],
            [
                "526460",
                "9b9881",
                "baa879",
                "aca183",
                "c9bd96",
                "72675e",
                "ffb54d",
                "fff3ab",
                "535868",
                "758482",
                "a9ad95",
                "dad2a2",
            ],
            6,
        )
        add(m, "Stone lantern")
    for x, y, angle in [(-269, -17, -0.65), (264, 41, -0.72), (-64, -234, 0.66)]:
        m = tools.Surface()
        u = V((cos(angle), sin(angle), 0.0))

        def beam(d, h, x=x, y=y, u=u):
            return V((x, y, h)) + u * d

        for d in [-36, 0, 36]:
            m.sweep([beam(d, h) for h in (-3, 19, 24)], [3, 3, 3.2], ["91342b", "ed5733", "432f37"], 6)
        for h in (7, 17):
            m.sweep([beam(d, h) for d in (-39, 39)], [2.3, 2.3], "e54e2a", 5)
        add(m, "Vermilion rail")
    m = tools.Surface()
    for s in [-1, 1]:
        m.loft(
            [(s * 36, 195, h, w, w) for h, w in [(0, 8), (18, 7), (19, 7), (86, 5)]],
            ["2f3742", "444248", "dd3726", "f75a31"],
            8,
        )
    m.sweep([(-50, 195, 62), (50, 195, 62)], [5, 5], "cb3821", 6)
    for z, c, w in [(78, "ed492d", 6), (86, "333646", 7)]:
        m.sweep([(x, 195, z + 0.002 * x * x) for x in [-63, -40, 0, 40, 63]], [w] * 5, c, 7)
    add(m, "Valley gate")
    # Independently rooted trees. Each branch and bloom is part of its tree
    # and follows the trunk's hinge with a height-dependent bend.
    for kind, x, z, s in sites:
        y = -z
        m = tools.Surface()
        m.sweep(
            [(x, y, -5), (x + 5, y - 2, 25 * s), (x - 3, y, 51 * s), (x + 5, y, 85 * s)],
            [14 * s, 10 * s, 8 * s, 3 * s],
            ["463642", "713a38", "774334", "844a3c"],
            8,
        )
        shades = {
            "pink": ["872e5b", "da5875", "fa8594", "ffc0b4"],
            "green": ["163f48", "156344", "47a142", "87c44c"],
            "gold": ["a0492d", "ca5724", "ed8526", "ffc055"],
        }[kind]
        for j in range(7):
            a = tau * j / 6 + 0.4
            top = j == 6
            d = 0 if top else rng.uniform(22, 41) * s
            center = V((x + cos(a) * d, y + sin(a) * d, s * (102 if top else rng.uniform(68, 88))))
            if not top:
                m.sweep(
                    [(x, y, s * 35), (x + d * 0.78 * cos(a), y + d * 0.7 * sin(a), s * 55), center],
                    [5 * s, 3 * s, 1 * s],
                    "663635",
                    5,
                )
            r = (32 if top else rng.uniform(20, 32)) * s
            rows = []
            for k, (h, w) in enumerate(
                [(-0.68, 0.52), (-0.28, 0.94), (0.22, 1.0), (0.63, 0.72), (0.86, 0.32)]
            ):
                row = []
                for i in range(11):
                    ang = tau * i / 11
                    off = r * w * (1.0 + 0.13 * cos(ang * 4 + j) + 0.063 * sin(ang * 7 + j * 4))
                    row.append(
                        m.add(
                            center
                            + V((off * cos(ang), off * sin(ang), r * (h + 0.103 * sin(ang * 4 + j)))),
                            shades[min(3, k)],
                        )
                    )
                rows.append(row)
            m.connect(rows, caps=True)
            # Offset leaf sprays, no sphere caps or repeated dots.
            for b in range(9):
                ang = tau * b / 9 + j * 0.71
                u = V((cos(ang), sin(ang), 0.0))
                v = V((-sin(ang), cos(ang), 0.0))
                span = r * rng.uniform(0.18, 0.35)
                q = center + u * (r * rng.uniform(0.48, 0.94)) + V((0, 0, r * rng.uniform(0.26, 0.79)))
                c = rng.choice([shades[2], shades[3], shades[3]])
                first = len(m.points)
                for dp in [-u * 0.84, -v * 0.65, u * 0.45 - v * 0.71, u, v * 0.81, V((0.0, 0.0, 0.44))]:
                    m.add(q + dp * span, c)
                m.faces.extend((first + i, first + (i + 1) % 5, first + 5) for i in range(5))
        add(
            m,
            "Blossom tree " + kind,
            "boughs",
            (x, z, 1),
            [max(0.0, p.z / (116 * s)) ** 1.6 for p in m.points],
        )

    # Every tuft has its own anchor, bend weights and root-to-tip gradient.
    def tuft(x, y, h, flower=False):
        m = tools.Surface()
        if abs(0.65 * x + 0.76 * y) < shore(0.76 * x - 0.65 * y) + 13:
            return
        if min((x - 211) ** 2 + (y - 166) ** 2, (x + 211) ** 2 + (y + 166) ** 2) < 40**2:
            return
        weights = []
        for b in range(5):
            a = b * 2.4 + x * 0.1
            u = V((cos(a), sin(a), 0.0))
            across = V((-sin(a), cos(a), 0.0))
            root = V((x, y, 0.0)) + u * rng.uniform(0, 5)
            height = h * rng.uniform(0.61, 1.25)
            a1 = root + V((0, 0, -1))
            b1 = root + u * 3 + V((0, 0, height * 0.54))
            c1 = root + u * 7 + V((2, 0, height))
            start = len(m.points)
            for p, f in [(a1, 0.0), (b1, 0.41)]:
                for side in [-1, 1]:
                    m.add(p + across * (side * 2.75), "438945" if not f else "82b63b")
                    weights.append(f)
            m.add(c1, rng.choice(["cfe752", "a2d543", "eee45e"]))
            weights.append(1.0)
            m.faces.extend([(start, start + 1, start + 3, start + 2), (start + 2, start + 3, start + 4)])
        if flower:
            bud = V((x, y, h))
            k = len(m.points)
            for b in range(5):
                a = tau * b / 5
                m.add(bud + V((cos(a) * 4, sin(a) * 4, 1.7)), "fff7c6")
            m.add(bud, GOLD)
            weights.extend([1.0] * 6)
            m.faces.extend((k + i, k + (i + 1) % 5, k + 5) for i in range(5))
        add(m, "Bloom" if flower else "Grass clump", "rushes", (x, -y, 0), weights)

    for sign in [-1, 1]:
        for i in range(158):
            w = rng.uniform(74, 355) * sign
            t = rng.choice([-1, 1]) * rng.uniform(65, 172)
            x, y, _ = point(t, w, 0)
            if abs(x) < 365 and abs(y) < 326:
                tuft(x, y, rng.uniform(9, 17), i % 6 == 0)
    for x, z in [
        (-121, 26),
        (112, -37),
        (-22, -104),
        (20, 93),
        (-143, 58),
        (135, -53),
        (-78, 146),
        (97, -153),
    ]:
        for i in range(15):
            tuft(x + rng.uniform(-21, 21), -z + rng.uniform(-14, 14), rng.uniform(11, 22), i % 9 == 0)
    # Low, curved stepping stones and little grouped stones along the shore.
    for sign in [-1, 1]:
        for n in range(14):
            t = rng.uniform(-370, 370)
            w = sign * (shore(t) + rng.uniform(-5.0, 4.0))
            x, y, _ = point(t, w, 0)
            if abs(t) < 84:
                continue
            m = tools.Surface()
            r = rng.uniform(3, 7)
            m.loft(
                [(x, y, -3, r * 1.24, r), (x, y, 0.41, 1.37 * r, r), (x + 1, y, 1.24, 0.95 * r, 0.683 * r)],
                ["345353", "659181", "aac399"],
                6,
            )
            add(m, "Ford pebble")
    (base / "roots.txt").write_text("\n".join(f"{x:.3f} {z:.3f} {t}" for x, z, t in anchors) + "\n")
    bpy.ops.wm.save_as_mainfile(filepath=str(base / "art/valley.blend"), compress=True)
    # Each object remains separately editable in the .blend. Batch only at
    # export so hundreds of clumps do not require hundreds of draw calls.
    for name, group in objects.items():
        bpy.ops.object.select_all(action="DESELECT")
        for ob in group:
            ob.select_set(True)
        bpy.context.view_layer.objects.active = group[0]
        if len(group) > 1:
            bpy.ops.object.join()
        ob = group[0]
        if name == "boughs":
            # Keep broad canopy masses, thin out distant clusters.
            dec = ob.modifiers.new("Foliage LOD", "DECIMATE")
            dec.ratio = 0.45
            bpy.ops.object.modifier_apply(modifier=dec.name)
            ob.data.validate()
            assert not ob.data.validate(verbose=True)
        for f in ob.data.polygons:
            f.material_index = 0
        while len(ob.data.materials) > 1:
            ob.data.materials.pop(index=len(ob.data.materials) - 1)
        print(
            name,
            len(group),
            "independent objects",
            sum(len(p.vertices) - 2 for p in ob.data.polygons),
            "tris",
        )
        bpy.ops.export_scene.gltf(
            filepath=str(base / "assets" / f"{name}.glb"),
            use_selection=True,
            export_format="GLB",
            export_yup=True,
            export_vertex_color="NAME",
            export_vertex_color_name="Pigment",
            export_animations=False,
        )


GOLD = "ffbc33"
