"""Editable spring scenery. Blender objects are batched only at GLB export."""

from itertools import pairwise
from math import cos, sin, tau
from random import Random

import bpy
import models as tools
from crossing import LAMPS, gate, lanterns, pave
from mathutils import Vector as V
from meadow import Floodplain, point, shore


def compose(groups):
    """Make the saved Blender scene open at the same angle as the game."""
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x = 1600
    scene.render.resolution_y = 1200
    scene.render.resolution_percentage = 100
    scene.view_settings.view_transform = "Raw"
    scene.display.shading.light = "FLAT"
    scene.display.shading.color_type = "VERTEX"
    lens = bpy.data.cameras.new("River crossing")
    camera = bpy.data.objects.new("Moonford camera", lens)
    scene.collection.objects.link(camera)
    scene.camera = camera
    camera.location = (0, -529.15, 600)
    camera.rotation_euler = (-camera.location).to_track_quat("-Z", "Y").to_euler()
    lens.type = "ORTHO"
    lens.ortho_scale = 640
    lens.clip_end = 2400
    for space in bpy.context.screen.areas:
        if space.type == "VIEW_3D":
            pane = space.spaces.active
            pane.shading.light = "FLAT"
            pane.shading.color_type = "VERTEX"
            pane.overlay.show_overlays = False
            pane.clip_end = 3000
            pane.camera = camera
            pane.region_3d.view_location = (0, 0, 0)
            pane.region_3d.view_distance = 545
            pane.region_3d.view_rotation = camera.rotation_euler.to_quaternion()
            pane.region_3d.view_perspective = "ORTHO"
    for group, title in [
        ("valley", "Banks and paving"),
        ("stream", "Channel"),
        ("boughs", "Orchard"),
        ("rushes", "Meadow tiles"),
    ]:
        layer = bpy.data.collections.new(title)
        scene.collection.children.link(layer)
        for ob in groups[group]:
            layer.objects.link(ob)
            for original in list(ob.users_collection):
                if original != layer:
                    original.objects.unlink(ob)
    bpy.context.view_layer.update()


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

    plain = Floodplain(sites, LAMPS)

    def add(m, name, group="valley", anchor=None, weights=None, motion=None):
        if name in ("Riverbed", "Running water", "Meadow", "Lily rafts"):
            m.upward.update(range(len(m.points)))
        if group == "valley" and name not in (
            "Meadow",
            "Lane flags",
            "Riverbed",
            "Ford pebble",
            "Lily rafts",
        ):
            for v in m.points:
                assert inside(v) or abs(v.x) > 284 or abs(v.y) > 212, (name, tuple(v))
        obj = finish(m, name)
        if group == "boughs":
            colors = obj.data.color_attributes["Pigment"]
            for k in m.sprays:
                a = V(colors.data[k].color[:3]).lerp(m.paint[k], 0.68)
                colors.data[k].color = (*(min(1.0, c) for c in a), 1.0)
        if group == "valley":
            uv = obj.data.uv_layers.new(name="Stone and earth")
            for loop in obj.data.loops:
                v = obj.data.vertices[loop.vertex_index].co
                uv.data[loop.index].uv = (v.x * 0.01, v.y * 0.01)
        if group in ("rushes", "stream") or name == "Meadow":
            colors = obj.data.color_attributes["Pigment"]
            for k, pt in enumerate(m.paint):
                colors.data[k].color = (*(max(0.0, min(1.0, v)) for v in pt), 1.0)
        if motion is not None:
            assert len(motion) == len(m.points)
            attr = obj.data.uv_layers.new(name="Motion")
            for loop in obj.data.loops:
                attr.data[loop.index].uv = motion[loop.vertex_index]
        objects.setdefault(group, []).append(obj)
        if anchor is not None:
            mesh = obj.data
            attr = mesh.uv_layers.new(name="Motion")
            for loop in mesh.loops:
                k = loop.vertex_index
                attr.data[loop.index].uv = (weights[k], len(anchors) + 0.5)
            anchors.append(anchor)
        return obj

    # Draw the shallow water above a separate riverbed.
    for river in [False, True]:
        m = tools.Surface()
        rows = []
        for j in range(169):
            t = (j - 84) * 8.0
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
                h = -0.39 if river else -6 + 5 * edge**2
                row.append(
                    m.add(
                        point(t, w, h),
                        tools.tint(c) * (1.0 - 0.55 * plain.light(*point(t, w)[:2])) if river else "347474",
                    )
                )
            rows.append(row)
        m.connect(rows, closed=False)
        obj = add(m, "Running water" if river else "Riverbed", "stream" if river else "valley")
        if river:
            uv = obj.data.uv_layers.new(name="Flow")
            for loop in obj.data.loops:
                k = loop.vertex_index
                uv.data[loop.index].uv = (k // 10 / 168, 1 - k % 10 / 9)

    def crag(x, y, w, h, back=False):
        m = tools.Surface()
        rows = []
        n = 9
        phase = rng.random() * tau
        scale = [rng.uniform(0.82, 1.14) for _ in range(n)]
        for f, rad, c in [
            (-0.3, 0.96, "283e51"),
            (0.29, 1.0, "485869"),
            (0.34, 0.91, "394a5d"),
            (0.43, 0.97, "657575"),
            (0.73, 0.92, "818c81"),
            (0.81, 0.86, "4c8a57"),
            (0.91, 0.78, "7fb956"),
            (1.0, 0.49, "aacb65"),
        ]:
            row = []
            for i in range(n):
                a = phase + i * tau / n
                r = w * rad * scale[i]
                row.append(
                    m.add(
                        (x + r * cos(a), y + 0.79 * r * sin(a), h * f * (0.97 + 0.085 * cos(3 * a))),
                        tools.tint(c) * (0.93 + 0.08 * sin(a * 3.8)),
                    )
                )
            rows.append(row)
        m.connect(rows, caps=True)
        if all(inside(v) or abs(v.x) > 284 or abs(v.y) > 212 for v in m.points):
            # Keep a level plinth under the shrine posts and stone lamps.
            if any(
                ((x - a) / (w * 1.10 + 9)) ** 2 + ((y - b) / (w * 0.88 + 9)) ** 2 < 1
                for a, b in (*LAMPS, (-36, 192), (36, 206))
            ):
                return
            plain.reserve(x, y, w * 0.95)
            # Uneven turf along the upper lip interrupts the stone courses.
            moss = Random(int(51 * x + 157 * y))
            for _ in range(int(w * 0.74)):
                a = moss.uniform(0, tau)
                rx = moss.uniform(0.28, 0.71) * w
                q = V((x + rx * cos(a), y + rx * 0.79 * sin(a), h * 0.87))
                for k in range(3):
                    tip = q + V(
                        (moss.uniform(-4.0, 3.0), moss.uniform(-2.0, 2.0), h * 0.11 + moss.uniform(2, 7))
                    )
                    p = len(m.points)
                    m.add(q - V((1.1, 0, 0)), "4c7e50")
                    m.add(q + V((1.1, 0, 0)), "83b252")
                    m.add(tip, moss.choice(["c9de75", "aed45d", "8bb454"]))
                    m.faces.append((p, p + 1, p + 2))
            plain.shadow(x + 5, y - 5, w * 1.4, w * 1.1, 0.65)
            add(m, "Mossy outcrop" if back else "Shore wall")

    for line in profiles:
        mid = sum(line, V((0, 0, 0))) / len(line)
        for a, b in pairwise(line[:6]):
            axis = (b - a).normalized()
            normal = V((-axis.y, axis.x, 0.0))
            if normal.dot(mid - a) < 0:
                normal = -normal
            count = max(1, round((b - a).length / 38))
            for j in range(count):
                center = a.lerp(b, (j + 0.5) / count)
                if abs(center.x) > 360 or abs(center.y) > 355:
                    continue
                w = rng.uniform(14, 27)
                q = center + normal * (w * 1.165) + axis * rng.uniform(-9, 9)
                if rng.random() > 0.24:
                    crag(q.x, q.y, w, rng.uniform(13, 35))
                if j % 3 == 0:
                    q = center + normal * 68
                    crag(q.x, q.y, 43, rng.uniform(31, 59), True)
    plain.banks(add)
    pave(add, plain)
    lanterns(add)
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
    gate(add)
    # Independently rooted trees. Each branch and bloom is part of its tree
    # and follows the trunk's hinge with a height-dependent bend.
    for kind, x, z, s in sites:
        y = -z
        m = tools.Surface()
        m.sprays = []
        m.sweep(
            [(x, y, -5), (x + 5, y - 2, 25 * s), (x - 3, y, 51 * s), (x + 5, y, 85 * s)],
            [14 * s, 10 * s, 8 * s, 3 * s],
            ["463642", "713a38", "774334", "844a3c"],
            8,
        )
        shades = {
            "pink": ["712e54", "b74469", "fa8398", "ffc9bd"],
            "green": ["163450", "10615c", "29965a", "9dce57"],
            "gold": ["79414c", "b84c25", "f19029", "ffd570"],
        }[kind]
        for j in range(7):
            a = tau * j / 6 + 0.4 + (x * 0.049) % tau + rng.uniform(-0.26, 0.26)
            top = j == 6
            d = 0 if top else rng.uniform(20, 37) * s
            center = V((x + cos(a) * d, y + sin(a) * d, s * (98 if top else rng.uniform(62, 88))))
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
                [(-0.68, 0.54), (-0.28, 0.92), (0.19, 0.994), (0.61, 0.81), (0.88, 0.41)]
            ):
                row = []
                for i in range(11):
                    ang = tau * i / 11
                    off = r * w * (1.0 + 0.17 * cos(ang * 4 + j) + 0.106 * sin(ang * 7 + j * 4))
                    row.append(
                        m.add(
                            center + V((off * cos(ang), off * sin(ang), r * (h + 0.103 * sin(ang * 4 + j)))),
                            tools.tint(shades[min(3, k)]) * rng.uniform(0.8, 1.03),
                        )
                    )
                rows.append(row)
            m.connect(rows, caps=True)
            # Staggered sprays grow from the actual surface of each crown.
            # The dark undersides meet the branch. The lighter tips break up
            # the silhouette in front of both pale water and dark foliage.
            petals = Random(1907 + int(x * 17 + z * 31) + j * 7)
            for b in range(32):
                row = petals.choice([1, 2, 2, 3, 3])
                k = (b * 7 + j * 13) % 11
                u = petals.random()
                v = petals.random()
                lo, hi = rows[row : row + 2]
                q = (
                    m.points[lo[k]]
                    .lerp(m.points[lo[k - 1]], u)
                    .lerp(m.points[hi[k]].lerp(m.points[hi[k - 1]], u), v)
                )
                normal = (q - center).normalized()
                tangent = V((-normal.y, normal.x, 0.0)).normalized()
                axis = normal.cross(tangent).normalized()
                span = r * petals.uniform(0.11, 0.32)
                # Five scallops on flowering cherry, sharp fans on broadleaf trees.
                sides = 15 if kind == "pink" else 7
                petal_color = tools.tint(shades[2]).lerp(tools.tint(shades[3]), 0.14 + 0.36 * (row - 1))
                if kind == "pink" and row >= 2 and b % 5 == 0:
                    petal_color = tools.tint("ffdbd5")
                tip = petal_color * petals.uniform(1.0, 1.12)
                heart = m.add(q + normal * span * 0.51, tip)
                edge = []
                for a in range(sides):
                    theta = tau * a / sides + j * 0.85
                    w = (0.61 if a % 3 == 0 else 1.0) if kind == "pink" else (0.82 if a % 2 else 1.0)
                    offs = tangent * cos(theta) + axis * (sin(theta) * 0.81)
                    edge.append(
                        m.add(
                            q + offs * (span * w) + normal * (0.09 * span),
                            petal_color * petals.uniform(0.75, 1.04),
                        )
                    )
                m.sprays.extend(range(heart, len(m.points)))
                for k in range(sides):
                    m.faces.append((heart, edge[k - 1], edge[k]))
                if row == 1:
                    # A few peripheral leaves beneath the denser flowers.
                    for s in [-1, 1]:
                        p = q + tangent * (s * span * 0.58) + normal * span * 0.6
                        m.sweep(
                            [q, p, p - axis * span * 0.73],
                            [0.42, 0.362 * span, 0.12],
                            [shades[1], shades[2], shades[2]],
                            4,
                            0.19,
                        )

        add(
            m,
            "Blossom tree " + kind,
            "boughs",
            (x, z, 1),
            [max(0.0, p.z / (116 * s)) ** 1.6 for p in m.points],
        )

    plain.grasses(add, anchors)
    assert 0 < len(anchors) <= 4096
    (base / "roots.txt").write_text("\n".join(f"{x:.3f} {z:.3f} {t}" for x, z, t in anchors) + "\n")
    compose(objects)
    bpy.ops.wm.save_as_mainfile(filepath=str(base / "art/valley.blend"), compress=True)
    # Preserve separate editable props in the saved scene. Keep local mesh
    # indices small enough for raylib on the handheld, including UV splits.
    for name, group in objects.items():
        batches = []
        count = 0
        for obj in group:
            n = len(obj.data.vertices)
            if not batches or name == "rushes" or count + n > 49000:
                batches.append([])
                count = 0
            batches[-1].append(obj)
            count += n
        meshes = []
        for batch in batches:
            bpy.ops.object.select_all(action="DESELECT")
            for ob in batch:
                ob.select_set(True)
            ob = batch[0]
            bpy.context.view_layer.objects.active = ob
            if len(batch) > 1:
                bpy.ops.object.join()
            for f in ob.data.polygons:
                f.material_index = 0
            while len(ob.data.materials) > 1:
                ob.data.materials.pop(index=len(ob.data.materials) - 1)
            meshes.append(ob)
        bpy.ops.object.select_all(action="DESELECT")
        for ob in meshes:
            ob.select_set(True)
        bpy.context.view_layer.objects.active = meshes[0]
        print(
            name,
            len(group),
            "objects",
            len(meshes),
            "batches",
            sum(len(f.vertices) - 2 for ob in meshes for f in ob.data.polygons),
            "tris",
        )

        bpy.ops.export_scene.gltf(
            filepath=str(base / "assets" / f"{name}.glb"),
            use_selection=True,
            export_format="GLB",
            export_normals=False,
            export_yup=True,
            export_vertex_color="NAME",
            export_vertex_color_name="Pigment",
            export_animations=False,
        )
