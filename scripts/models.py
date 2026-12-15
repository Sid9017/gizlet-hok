"""Riftwatch art build. Blender 4.5, see ASSETS.md for the source files."""

import random
import sys
from itertools import pairwise
from math import cos, pi, radians, sin, tau
from pathlib import Path

import bmesh
import bpy
from mathutils import Quaternion, Vector

ROOT = Path(__file__).resolve().parents[1]
SOURCE = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
OUTPUT = ROOT / "assets"
V = Vector
GOLD, BRASS, LIGHT = "f5bb51", "ad5a19", "fff1aa"
PEARL, ICE, BLUE, JADE = "e9f4ff", "50faff", "134477", "048ca5"
INK, SLATE, RED, FIRE = "171830", "49536b", "cf1530", "ff8023"


def mix(a, b, t):
    return a * (1 - t) + b * t


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.context.scene.render.fps = 24
    random.seed(37)


def activate(obj):
    bpy.ops.object.select_all(action="DESELECT")
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)


def source_mesh(file, name, ratio):
    with bpy.data.libraries.load(str(SOURCE / file)) as (_, data):
        data.objects = [name]
    obj = data.objects[0]
    bpy.context.collection.objects.link(obj)
    obj.hide_set(False)
    obj.hide_viewport = False
    obj.modifiers.clear()
    activate(obj)
    decimate = obj.modifiers.new("Silhouette preserving reduction", "DECIMATE")
    decimate.ratio = ratio
    bpy.ops.object.modifier_apply(modifier=decimate.name)
    vertices = [p.co.copy() for p in obj.data.vertices]
    faces = [tuple(face.vertices) for face in obj.data.polygons]
    bpy.data.objects.remove(obj, do_unlink=True)
    return vertices, faces


def tint(hex_code):
    return V(tuple(int(hex_code[i : i + 2], 16) / 255 for i in (0, 2, 4)))


class Surface:
    """Connected rings, garment panels and organic sweeps with skin assignments."""

    def __init__(self):
        self.points, self.faces, self.paint, self.skin = [], [], [], []
        self.bone = None
        self.patterns = []
        self.pattern = None
        self.upward = set()
        self.face = None

    def add(self, point, paint, weights=None):
        self.points.append(V(point))
        self.patterns.append(self.pattern)
        self.paint.append(tint(paint) if isinstance(paint, str) else paint)
        self.skin.append(weights or {self.bone: 1})
        return len(self.points) - 1

    def connect(self, rows, closed=True, caps=False):
        for first, last in pairwise(rows):
            for i in range(0 if closed else 1, len(first)):
                self.faces.append((first[i - 1], first[i], last[i], last[i - 1]))
        if caps:
            self.faces.extend([tuple(reversed(rows[0])), tuple(rows[-1])])

    def loft(self, sections, paint, n=12, pleats=0, bone=None):
        # Section coordinates in the pattern are center, horizontal radius and depth.
        rings = []
        for index, (x, y, z, w, d) in enumerate(sections):
            color = paint[index] if isinstance(paint, list) else paint
            ring = []
            for i in range(n):
                a = tau * i / n
                fold = 1 + pleats * cos(6 * a)
                ring.append(self.add((x + w * fold * cos(a), y + d * fold * sin(a), z), color, bone))
            rings.append(ring)
        self.connect(rings, caps=True)

    def sweep(self, path, widths, paint, n=7, flat=1, normal=(0, 1, 0)):
        points = [V(p) for p in path]
        rings = []
        guide = V(normal)
        for k, (p, w) in enumerate(zip(points, widths, strict=True)):
            axis = (points[min(k + 1, len(points) - 1)] - points[max(k - 1, 0)]).normalized()
            span = guide.cross(axis)
            if span.length < 0.01:
                span = axis.orthogonal()
            span.normalize()
            guide = axis.cross(span).normalized()
            color = paint[k] if isinstance(paint, list) else paint
            rings.append(
                [
                    self.add(p + (span * cos(tau * i / n) + guide * flat * sin(tau * i / n)) * w, color)
                    for i in range(n)
                ]
            )
        self.connect(rings, caps=True)

    def apply_brocade(self, mesh, mat, pigment):
        # Separate UV pieces from the skin and hair that use painted colors.
        mesh.materials.append(mat.copy())
        if self.face:
            # UV map only the facial features. Jaw, cranium, eyes and hair are modeled.
            skin = mat.copy()
            skin.name = "Face"
            mesh.materials.append(skin)
            face_texture = skin.node_tree.nodes.new("ShaderNodeTexImage")
            face_texture.image = bpy.data.images.load(str(OUTPUT / "ui" / self.face))
            face_texture.image.scale(512, 512)
            face_texture.image.pack()
            skin.node_tree.links.new(
                face_texture.outputs["Color"],
                skin.node_tree.nodes.get("Principled BSDF").inputs["Base Color"],
            )
        for poly in mesh.polygons:
            if all(self.patterns[i] in (4, 5) for i in poly.vertices):
                poly.material_index = 2
            elif self.patterns[poly.vertices[0]] is None or self.patterns[poly.vertices[0]] == 4:
                poly.material_index = 1
        image = bpy.data.images.load(str(ROOT / "art" / "brocade.png"))
        # Keep the shared costume atlas power-of-two for GLES/WebGL mipmaps.
        image.scale(512, 512)
        image.pack()
        coords = mesh.uv_layers.new(name="Weave")
        for loop in mesh.loops:
            i = loop.vertex_index
            tile = self.patterns[i]
            x, y, z = self.points[i]
            if tile is None:
                continue
            if tile == 5:
                # Project the embroidered pattern across the fitted garment front.
                if z < 0.94:
                    coords.data[loop.index].uv = (0.392 + 0.57 * x, 0.045 + 0.225 * z)
                    continue
                if self.face == "anvil.png":
                    u = 0.544 + 0.84 * abs(x)
                    coords.data[loop.index].uv = (u, min(0.644, 0.385 + 0.86 * (z - 1.12)))
                else:
                    # Keep the neck and shoulders below the portrait's jaw line.
                    if abs(x) > 0.155:
                        u = 0.31 + (0.29 - abs(x)) * 0.78
                        v = 0.56 + (z - 1.31) * 0.50
                    else:
                        u = 0.510 + x * 0.78
                        v = 0.454 + 0.56 * (z - 1.12)
                    coords.data[loop.index].uv = (u, max(0.399, min(0.648, v)))
                continue
            if tile == 4:
                heavy = self.face == "anvil.png"
                u = (0.557 if heavy else 0.491) + x * (0.91 if heavy else 0.955)
                v = (0.829 if heavy else 0.807) + (z - (1.575 if heavy else 1.535)) * (
                    0.96 if heavy else 0.78
                )
                coords.data[loop.index].uv = (u, v)
                continue
            u = 0.5 + 0.46 * sin(2.9 * x + 1.4 * y)
            v = 0.5 + 0.45 * sin(3.4 * z - 1.2 * y)
            coords.data[loop.index].uv = ((u + tile % 2) / 2, (v + 1 - tile // 2) / 2)
        for i, tile in enumerate(self.patterns):
            if tile is None:
                continue
            if tile == 5:
                value = min(1.0, 0.79 + max(pigment.data[i].color[:3]) * 0.42)
                pigment.data[i].color = (value, value, value, 1.0)
                continue
            if tile == 4:
                pigment.data[i].color = (1.0, 1.0, 1.0, 1.0)
                continue
            c = V(pigment.data[i].color[:3])
            value = 0.62 + 0.55 * max(c)
            tone = V((0.66, 1.0, 1.0)) if tile == 0 else V((1.0, 0.94, 0.9))
            pigment.data[i].color = (*[min(1.0, channel * value) for channel in tone], 1.0)
        tree = mat.node_tree
        tex = tree.nodes.new("ShaderNodeTexImage")
        tex.image = image
        shader = tree.nodes.get("Principled BSDF")
        tree.links.new(tex.outputs["Color"], shader.inputs["Base Color"])

    def build(self, name, flat=False):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.points, [], self.faces)
        assert not mesh.validate(verbose=True), name
        mesh.update()
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        bm = bmesh.new()
        bm.from_mesh(mesh)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        bm.verts.index_update()
        bm.normal_update()
        if self.upward:
            for f in bm.faces:
                if all(v.index in self.upward for v in f.verts) and f.normal.z < 0:
                    f.normal_flip()
        bm.to_mesh(mesh)
        bm.free()
        mesh.update()
        for face in mesh.polygons:
            face.use_smooth = not flat
        color = mesh.color_attributes.new(name="Pigment", type="FLOAT_COLOR", domain="POINT")
        sun = V((-0.48, -0.60, 1.0)).normalized()
        for vertex in mesh.vertices:
            albedo = self.paint[vertex.index]
            normal = vertex.normal
            direct = max(0, normal.dot(sun))
            rim = max(0, normal.dot(V((0.85, 0.36, 0.37)))) ** 3
            occlusion = 0.61 + 0.13 * normal.z + 0.37 * direct
            rgb = albedo * occlusion + V((0.17, 0.20, 0.26)) * rim + V((0.085, 0.061, 0.029)) * direct**14
            color.data[vertex.index].color = (*[max(0.012, min(1, c)) for c in rgb], 1)
        mat = bpy.data.materials.new(name + " • painted light")
        mat.use_nodes = True
        node = mat.node_tree.nodes.new("ShaderNodeVertexColor")
        node.layer_name = "Pigment"
        shader = mat.node_tree.nodes.get("Principled BSDF")
        mat.node_tree.links.new(node.outputs["Color"], shader.inputs["Base Color"])
        mesh.materials.append(mat)
        if any(p is not None for p in self.patterns):
            self.apply_brocade(mesh, mat, color)
        groups = {}
        for i, weights in enumerate(self.skin):
            for joint, weight in weights.items():
                if joint and weight > 0.0001:
                    if joint not in groups:
                        groups[joint] = obj.vertex_groups.new(name=joint)
                    groups[joint].add([i], weight, "REPLACE")
        print(
            name,
            len(mesh.vertices),
            "vertices",
            sum(len(p.vertices) - 2 for p in mesh.polygons),
            "triangles",
        )
        return obj


def save(name, animated=False):
    for space in bpy.context.screen.areas:
        if space.type == "VIEW_3D":
            space.spaces.active.shading.color_type = "VERTEX"
            space.spaces.active.overlay.show_overlays = False
            space.spaces.active.region_3d.view_location = (0, 0, 1)
            space.spaces.active.region_3d.view_distance = 3.8 if animated else 6
    bpy.ops.wm.save_as_mainfile(filepath=str(ROOT / "art" / f"{name}.blend"), compress=True)
    bpy.ops.export_scene.gltf(
        filepath=str(OUTPUT / f"{name}.glb"),
        export_format="GLB",
        export_yup=True,
        export_vertex_color="NAME",
        export_vertex_color_name="Pigment",
        export_animations=animated,
        export_force_sampling=True,
        export_animation_mode="ACTIVE_ACTIONS",
        export_optimize_animation_size=False,
        export_frame_range=True,
        export_image_format="AUTO",
    )


def pair(a, b, t):
    if t <= 0:
        return {a: 1}
    if t >= 1:
        return {b: 1}
    return {a: 1 - t, b: t}


def tailored_body(mesh, heavy):
    sex = "male" if heavy else "female"
    mesh.face = "anvil.png" if heavy else "kite.png"
    vertices, faces = source_mesh("human_base_meshes_bundle.blend", "GEO-body_" + sex + "_realistic", 0.53)
    # Skin the continuous base surface across elbows, knees, neck and hips.
    for co in vertices:
        x, y, z = co
        s = "+" if x > 0 else "-"
        u = abs(x)
        if u > 0.30 and 0.65 < z < 0.88:
            # Close the glove around the palm, keeping the wrist fixed.
            t = min(1.0, (0.88 - z) / 0.14)
            co.z += t * t * 0.066
            co.x -= (0.072 if heavy else 0.074) * t * t * (1 if x > 0 else -1)
            co.y += t * t * 0.034
        is_arm = z > 0.66 and u > max(
            0.148 if heavy else 0.137, (0.20 if heavy else 0.15) + (1.16 - z) * 0.37
        )
        if z > (1.417 if heavy else 1.379):
            co.x *= 1.12
            co.y = (y + 0.048) * 1.1 - 0.048
            weights = pair("Chest", "Head", (z - 1.405) / 0.05)
            col = "ffaf81" if heavy else "ffdcbd"
            if y < -0.112 and u < 0.060:
                col = "ffbc91" if heavy else "ffe4d1"
            lip = 1.499 if heavy else 1.46
            if abs(z - lip) < 0.006 and u < 0.026 and y < -0.14:
                col = "aa5049"
            if heavy and z < 1.49 + u * 0.52 and y < -0.10:
                col = "302334"
        elif is_arm:
            elbow = 1.112 if heavy else 1.086
            weights = pair("Arm" + s, "Forearm" + s, (elbow + 0.045 - z) / 0.09)
            if z > 1.30:
                weights = pair("Chest", "Arm" + s, (u - 0.11) / 0.064)
            col = INK if heavy else PEARL
            if z < 0.92:
                col = "874630" if heavy else "fbd4ab"
            elif z < 1.06:
                col = BRASS if heavy else JADE
        elif z < 0.87:
            weights = pair("Leg" + s, "Shin" + s, (0.495 - z) / 0.105)
            if z > 0.73:
                weights = pair("Pelvis", "Leg" + s, (0.87 - z) / 0.14)
            col = "21263c" if heavy else "183967"
            if z < 0.41:
                col = "392638" if heavy else "164672"
            if z < 0.09:
                co.z += 0.012
                col = "242032"
        else:
            weights = pair("Pelvis", "Chest", (z - 0.925) / 0.22)
            col = INK if heavy else BLUE
        mesh.pattern = 4 if z > (1.448 if heavy else 1.414) and y < -0.079 else None
        mesh.add(co, col, weights)
    mesh.pattern = None
    mesh.faces.extend(faces)


def face_and_hair(m, heavy):
    m.bone = "Head"
    dz = 0.04 if heavy else 0
    root, mid, shine = ("100e1b", "261b2d", "64505b") if heavy else ("68789e", "cbddfe", "fff9ef")
    # Hairline raised at the forehead and wrapped behind the ears.
    rings = []
    for i in range(10):
        t = i / 9
        ring = []
        for j in range(32):
            a = j * tau / 32
            angle = (0.97 + 0.64 * (sin(a) + 1)) * t + 0.02
            w = 0.102 + 0.004 * cos(12 * a)
            ring.append(
                m.add(
                    (
                        w * cos(a) * sin(angle),
                        -0.045 + 0.13 * sin(a) * sin(angle),
                        1.529 + dz + 0.137 * cos(angle),
                    ),
                    mix(tint(shine), tint(root), t * 0.82),
                )
            )
        rings.append(ring)
    m.connect(rings)
    for s in (-1, 1):
        cx = s * 0.036
        z = 1.535 + dz
        eye = "ffa53a" if heavy else "16779b"
        for y, w, h, color in [
            (-0.141, 0.018, 0.008, "fff0d6"),
            (-0.146, 0.008, 0.006, eye),
            (-0.149, 0.0038, 0.005, INK),
        ]:
            m.loft(
                [(cx, y, z - h, 0.001, 0.001), (cx, y, z, w, 0.005), (cx, y, z + h, 0.001, 0.001)],
                color,
                10,
            )
        for brow in [0, 0.013]:
            m.sweep(
                [
                    (s * 0.012, -0.151, z + 0.003 + brow),
                    (s * 0.044, -0.150, z + 0.009 + brow),
                    (s * 0.068, -0.116, z + 0.014 + brow),
                ],
                [0.001, 0.006 if brow else 0.003, 0.001],
                root if brow else INK,
                5,
            )
        for k in range(5):
            m.sweep(
                [
                    (s * 0.012, -0.069, 1.656 + dz),
                    (s * (0.045 + 0.007 * k), -0.132 + 0.022 * k, 1.632 + dz),
                    (s * (0.086 + 0.005 * k), -0.128 + 0.026 * k, 1.548 + dz),
                    (s * (0.111 + 0.012 * k), -0.095 + 0.041 * k, 1.435 + dz - 0.025 * k),
                    (s * (0.105 + 0.017 * k), 0.056 + 0.045 * k, 1.344 + dz - 0.016 * k),
                ],
                [0.008, 0.033, 0.024, 0.018, 0.001],
                [mid, shine, mid, root, shine],
                6,
                0.63,
            )
        if heavy:
            m.sweep(
                [
                    (s * 0.065, -0.111, 1.554),
                    (s * 0.053, -0.142, 1.494),
                    (s * 0.017, -0.155, 1.466),
                    (0, -0.147, 1.418),
                ],
                [0.008, 0.018, 0.025, 0.001],
                [mid, root, root, mid],
                6,
            )
        else:
            m.sweep(
                [(s * 0.082, -0.079, 1.49), (s * 0.09, -0.098, 1.442), (s * 0.09, -0.10, 1.414)],
                [0.003, 0.013, 0.001],
                [GOLD, ICE, JADE],
                6,
            )
    m.loft(
        [
            (0, 0.021, 1.61 + dz, 0.068, 0.074),
            (0, 0.035, 1.684 + dz, 0.062, 0.064),
            (0, 0.056, 1.70 + dz, 0.05, 0.04),
        ],
        [BRASS, LIGHT, BRASS],
        14,
    )
    for k in range(7):
        a = tau * k / 7
        m.sweep(
            [
                (0.05 * cos(a), 0.03 + 0.059 * sin(a), 1.66 + dz),
                (0.062 * cos(a), 0.04 + 0.065 * sin(a), 1.706 + dz),
                (0.089 * cos(a), 0.052 + 0.080 * sin(a), 1.744 + dz + 0.022 * cos(2 * a)),
            ],
            [0.008, 0.017, 0.001],
            [BRASS, GOLD, LIGHT],
            5,
        )
    # Swept fringe, layered strand highlights and a faceted frontlet.
    for s in [-1, 1]:
        for i in range(7):
            u = i / 6
            m.sweep(
                [
                    (s * 0.023, 0.012, 1.674 + dz),
                    (s * (0.038 + 0.035 * u), -0.092, 1.644 + dz),
                    (s * (0.038 + 0.046 * u), -0.152 + 0.055 * u, 1.595 + dz),
                    (s * (0.061 + 0.033 * u), -0.143 + 0.06 * u, 1.573 + dz - 0.027 * u),
                    (s * (0.079 + 0.043 * u), -0.097 + 0.049 * u, 1.518 + dz - 0.068 * u),
                ],
                [0.013, 0.023, 0.018, 0.014, 0.0006],
                [root, mid, shine if i % 3 == 0 else mid, mid, root],
                7,
                0.54,
            )
        for i in range(3):
            m.sweep(
                [
                    (s * 0.036, -0.087, 1.623 + dz),
                    (s * (0.082 + 0.016 * i), -0.05, 1.65 + dz - 0.014 * i),
                    (s * (0.077 + 0.019 * i), 0.01, 1.728 + dz - 0.021 * i),
                ],
                [0.009, 0.014, 0.001],
                [BRASS, GOLD, LIGHT if heavy else PEARL],
                6,
                0.22,
            )
    m.sweep(
        [(0, -0.146, 1.585 + dz), (0, -0.155, 1.632 + dz), (0, -0.087, 1.692 + dz)],
        [0.001, 0.018, 0.002],
        [GOLD, FIRE if heavy else ICE, LIGHT],
        5,
        0.28,
    )
    for s in (-1, 1):
        for k in range(5):
            m.sweep(
                [
                    (s * 0.02, -0.079, 1.637 + dz),
                    (s * (0.05 + 0.01 * k), -0.101, 1.612 + dz),
                    (s * (0.070 + 0.014 * k), -0.112 + 0.022 * k, 1.503 + dz),
                    (s * (0.074 + 0.012 * k), -0.129 + 0.033 * k, 1.428 + dz),
                    (s * (0.135 + 0.004 * k), -0.141 + 0.045 * k, 1.342 + dz - 0.019 * k),
                ],
                [0.014, 0.023, 0.013, 0.009, 0.0005],
                [mid, shine, mid, root, mid],
                5,
                0.55,
            )
    # Loose side curls frame the jaw. Low-contrast catchlights keep white hair legible.
    for side in (-1, 1):
        for k in range(11):
            x = side * (0.046 + 0.004 * k)
            m.sweep(
                [
                    (x * 0.2, -0.077, 1.663 + dz),
                    (x, -0.141 + 0.005 * k, 1.61 + dz),
                    (side * (0.071 + 0.003 * k), -0.132 + 0.008 * k, 1.548 + dz),
                    (side * (0.092 + 0.006 * k), -0.105 + 0.007 * k, 1.445 + dz),
                    (side * (0.124 + 0.008 * k), -0.144 + 0.017 * k, 1.32 + dz - 0.01 * k),
                ],
                [0.005, 0.008, 0.006, 0.004, 0.0001],
                [mid, shine, mid, root, mid],
                5,
                0.47,
            )
    for side in (-1, 1):
        for k in range(3):
            x = side * (0.065 + 0.017 * k)
            m.sweep(
                [
                    (x, -0.10, 1.626 + dz),
                    (x + side * 0.04, -0.083, 1.603 + dz),
                    (x + side * 0.045, -0.08, 1.515 + dz),
                    (x + side * 0.039, -0.095, 1.452 + dz),
                ],
                [0.004, 0.006, 0.002, 0.003],
                [GOLD, LIGHT, BRASS, GOLD],
                6,
            )
            m.sweep(
                [
                    (x + side * 0.039, -0.095, 1.456 + dz),
                    (x + side * 0.039, -0.095, 1.436 + dz),
                    (x + side * 0.039, -0.088, 1.412 + dz),
                ],
                [0.001, 0.009, 0.001],
                [GOLD, FIRE if heavy else ICE, BRASS],
                6,
            )
    m.bone = "Train"
    for i in range(10):
        a = tau * i / 10
        length = 0.40 if heavy else 0.84
        m.sweep(
            [
                (0, 0.054, 1.675 + dz),
                (0.047 * cos(a), 0.118, 1.718 + dz + 0.042 * sin(a)),
                (0.08 * cos(a), 0.19, 1.67 + dz + 0.074 * sin(a)),
                (0.13 * cos(a), 0.18 + length * 0.32, 1.62 + dz - length * 0.22 + 0.073 * sin(a)),
                (0.13 * cos(a) - 0.13, 0.20 + length * 0.54, 1.63 + dz - length * 0.45 + 0.087 * sin(a)),
                (0.15 * cos(a) - 0.21, 0.20 + length * 0.81, 1.69 + dz - length * 0.54 + 0.095 * sin(a)),
            ],
            [0.018, 0.04, 0.045, 0.038, 0.026, 0.001],
            [root, mid, shine, mid, root, shine],
            6,
            0.74,
        )


def costume(m, heavy):
    dark, silk, hem = (INK, RED, "ff6136") if heavy else (BLUE, JADE, PEARL)
    width = 1.24 if heavy else 1
    m.bone = "Chest"
    # White silk cuffs on Kite, a bronze-trimmed arming doublet on Anvil.
    for s in (-1, 1):
        label = "+" if s > 0 else "-"
        m.bone = "Forearm" + label
        elbow = 0.264 if heavy else 0.232
        for k in range(3):
            m.pattern = 1 if heavy else 0
            dz = 0.04 * k
            x = s * (elbow + 0.036 + k * 0.013)
            m.sweep(
                [
                    (x, -0.012, 1.070 - dz),
                    (x + s * 0.021, -0.023, 1.024 - dz),
                    (x + s * 0.038, -0.039, 0.983 - dz),
                    (x + s * 0.065, -0.035, 0.945 - dz),
                ],
                [0.077, 0.081, 0.073, 0.052],
                [dark, BRASS if heavy else PEARL, GOLD, dark],
                12,
            )
    m.bone = "Chest"
    # Tailored jacket. Contours follow the waist, ribs and clavicles.
    jacket = [
        (0.881, 0.175, 0.162, -0.017),
        (0.935, 0.171, 0.145, -0.024),
        (1.012, 0.139, 0.124, -0.042),
        (1.075, 0.135, 0.125, -0.04),
        (1.133, 0.149, 0.142, -0.041),
        (1.16, 0.163, 0.16, -0.039),
        (1.202, 0.167, 0.17, -0.031),
        (1.248, 0.164, 0.159, -0.025),
        (1.295, 0.166, 0.138, -0.024),
        (1.333, 0.175, 0.116, -0.011),
        (1.363, 0.145, 0.102, -0.013),
        (1.376, 0.099, 0.094, -0.017),
        (1.419, 0.075, 0.078, -0.014),
    ]
    m.pattern = 5
    m.loft(
        [(0, offset, z, w * width, d * (1.08 if heavy else 1)) for z, w, d, offset in jacket],
        [dark] * len(jacket),
        40,
        0.012,
    )
    m.pattern = None
    if not heavy:
        for side in (-1, 1):
            m.sweep(
                [
                    (side * 0.070, -0.072, 1.40),
                    (side * 0.09, -0.118, 1.337),
                    (side * 0.093, -0.161, 1.291),
                    (side * 0.065, -0.194, 1.244),
                    (side * 0.03, -0.208, 1.198),
                    (-side * 0.048, -0.178, 1.097),
                    (-side * 0.109, -0.132, 0.962),
                ],
                [0.004, 0.007, 0.007, 0.006, 0.005, 0.006, 0.003],
                [GOLD, PEARL, GOLD, BRASS, GOLD, BRASS, LIGHT],
                6,
            )
    m.pattern = 3 if heavy else 0
    if heavy:
        m.sweep(
            [
                (-0.158, -0.074, 1.41),
                (-0.098, -0.173, 1.35),
                (0.048, -0.221, 1.296),
                (0.167, -0.169, 1.29),
                (0.24, -0.019, 1.32),
            ],
            [0.056, 0.081, 0.064, 0.073, 0.026],
            [RED, "fb3435", RED, "731822", RED],
            9,
            0.58,
        )
        for k in range(2):
            m.sweep(
                [
                    (0, 0.083, 1.378),
                    (-0.13, 0.26, 1.418),
                    (-0.29, 0.52, 1.28 - 0.08 * k),
                    (-0.34 + 0.24 * k, 0.76, 1.22 - 0.11 * k),
                    (-0.12 + 0.30 * k, 1.02, 1.31 - 0.16 * k),
                ],
                [0.05, 0.096, 0.115, 0.074, 0.004],
                [RED, "ff4131", RED, "921432", GOLD],
                8,
                0.17,
                (0, 0, 1),
            )
    # Silk mantles cover the shoulders and sweep backwards in a split train.
    for side in (-1, 1):
        base = RED if heavy else PEARL
        mid = "8e1430" if heavy else "72dfff"
        m.pattern = None
        for layer in range(3):
            m.sweep(
                [
                    (side * 0.071, 0.02, 1.349),
                    (side * 0.156, 0.139, 1.37 - 0.066 * layer),
                    (side * (0.25 + 0.03 * layer), 0.30, 1.25 - 0.089 * layer),
                    (side * (0.35 + 0.03 * layer), 0.49, 1.133 - 0.128 * layer),
                    (side * (0.417 + 0.04 * layer), 0.75, 1.03 - 0.113 * layer),
                    (side * (0.48 + 0.04 * layer), 0.92, 1.11 - 0.117 * layer),
                ],
                [0.03, 0.086, 0.078, 0.075, 0.062, 0.001],
                [GOLD, base, mid, base, mid, GOLD],
                6,
                0.19,
                (0, 0, 1),
            )
    m.pattern = None
    for side in (-1, 1):
        m.sweep(
            [
                (0, -0.183, 1.04),
                (side * 0.065, -0.176, 1.103),
                (side * 0.106, -0.149, 1.126),
                (side * 0.134, -0.128, 1.145),
            ],
            [0.009, 0.011, 0.006, 0.001],
            [GOLD, LIGHT, GOLD, BRASS],
            7,
        )
    m.sweep(
        [(0, -0.199, 0.995), (0, -0.192, 1.037), (0, -0.192, 1.076)],
        [0.001, 0.019, 0.001],
        [BRASS, FIRE if heavy else ICE, GOLD],
        6,
    )
    m.bone = "Pelvis"
    m.pattern = 2
    m.loft(
        [
            (0, -0.011, 0.862, 0.198, 0.175),
            (0, -0.015, 0.881, 0.203, 0.18),
            (0, -0.02, 0.949, 0.19, 0.177),
            (0, -0.026, 0.97, 0.182, 0.16),
        ],
        [GOLD, BRASS, dark, GOLD],
        24,
    )
    m.sweep(
        [(0, -0.214, 0.819), (0, -0.223, 0.917), (0, -0.212, 1.003)],
        [0.002, 0.089, 0.001],
        [BRASS, GOLD, LIGHT],
        4,
        0.36,
    )
    m.pattern = None
    m.sweep(
        [(0, -0.25, 0.856), (0, -0.253, 0.918), (0, -0.245, 0.978)],
        [0.001, 0.037, 0.001],
        [dark, FIRE if heavy else ICE, LIGHT],
        5,
        0.47,
    )
    for side in (-1, 1):
        for i in range(3):
            z = 0.906 - 0.06 * i
            m.pattern = 3 if heavy else 0
            m.sweep(
                [
                    (side * 0.073, -0.134, z),
                    (side * 0.133, -0.194, z - 0.07),
                    (side * 0.171, -0.182, z - 0.225),
                    (side * (0.31 + i * 0.06), -0.16, z - 0.392),
                    (side * (0.46 + i * 0.055), -0.08, z - 0.48),
                ],
                [0.021, 0.038, 0.056, 0.043, 0.002],
                [GOLD, RED if heavy else PEARL, INK if heavy else "82cdda", RED if heavy else PEARL, GOLD],
                8,
                0.22,
            )
    for j in range(11):
        # Curved panels part at the front so the legs can stride independently.
        m.pattern = (3 if j % 3 == 0 else 1) if heavy else (0 if j % 3 == 0 else 5)
        a = -0.92 + j * 0.50
        edge = 0.42 + (0.16 if heavy else 0.32) * (1 + sin(a)) / 2
        rows = []
        for t in (0, 0.15, 0.49, 0.83, 0.91, 0.965, 1.0):
            line = []
            for k in range(5):
                b = a + (k - 2) * 0.138
                w = 0.204 + 0.128 * t + 0.035 * t * t
                x = w * cos(b)
                y = -0.012 + w * sin(b) + (0.135 if heavy else 0.32) * t * t
                z = 0.906 - edge * t + 0.035 * abs(k - 2) * t
                color = [silk, hem, "b2edf4"][j % 3] if not heavy else [dark, "4a2440", RED][j % 3]
                if k in (0, 4) or t == 0.965:
                    color = GOLD
                if t == 1:
                    color = dark
                line.append(m.add((x, y, z), color))
            rows.append(line)
        m.connect(rows, closed=False)
        current = m.pattern
        m.pattern = None
        m.sweep([m.points[line[0]] + V((0.002, -0.006, 0)) for line in rows], [0.005] * len(rows), GOLD, 5)
        m.pattern = current
        lining = [
            [m.add(m.points[index] + V((0, 0.002, 0)), dark) for index in reversed(row)] for row in rows
        ]
        m.connect(lining, closed=False)
    for s in (-1, 1):
        label = "+" if s > 0 else "-"
        m.bone = "Arm" + label
        m.pattern = 1 if heavy else None
        x = s * (0.225 if heavy else 0.189)
        elbow_x = 0.264 if heavy else 0.232
        m.sweep(
            [(x, 0, 1.34), (x, 0.01, 1.27), (s * elbow_x, 0.016, 1.15), (s * elbow_x, 0.016, 1.071)],
            [0.102, 0.113, 0.082, 0.064],
            [dark, dark, silk, dark],
            14,
        )
        # Layered, curved shoulder plates are anchored to the upper arm.
        m.pattern = 5
        for k in range(3 if heavy else 2):
            z = 1.252 + 0.045 * k
            w = (0.122 if heavy else 0.096) + 0.011 * k
            m.loft(
                [
                    (x, 0, z - 0.084, w * 0.90, w * 0.97),
                    (x, 0, z - 0.06, w, w * 1.16),
                    (x, 0, z, w * 0.95, w * 1.12),
                    (x, 0, z + 0.05, w * 0.78, w * 0.85),
                    (x, 0, z + 0.074, w * 0.46, w * 0.53),
                    (x, 0, z + 0.082, w * 0.09, w * 0.16),
                ],
                [dark] * 6,
                20,
                0.026,
            )
            m.pattern = None
            m.sweep(
                [
                    (x + w * cos(a), w * 1.16 * sin(a), z - 0.059 + 0.012 * sin(a * 3))
                    for a in [tau * i / 24 for i in range(25)]
                ],
                [0.007] * 25,
                [GOLD if i % 2 else BRASS for i in range(25)],
                5,
            )
            m.pattern = 5
        if not heavy:
            for k in range(9):
                offset = k * 0.017
                m.sweep(
                    [
                        (x, -0.074, 1.356),
                        (x + s * 0.063, -0.127 + offset, 1.337),
                        (x + s * (0.144 + offset * 0.6), -0.103 + offset, 1.312 - 0.014 * k),
                        (x + s * (0.188 + offset), -0.068 + offset * 1.5, 1.249 - 0.016 * k),
                        (x + s * (0.25 + offset), 0.015 + offset * 2, 1.219 - 0.025 * k),
                    ],
                    [0.013, 0.036, 0.042, 0.021, 0.0004],
                    [GOLD, PEARL, PEARL, PEARL, ICE],
                    7,
                    0.28,
                    (0, 1, 0),
                )
        m.pattern = None
        for k in range(6):
            a = tau * k / 6
            m.sweep(
                [
                    (x, -0.145, 1.30),
                    (x + 0.036 * cos(a), -0.161, 1.30 + 0.041 * sin(a)),
                    (x + 0.058 * cos(a), -0.133, 1.30 + 0.069 * sin(a)),
                ],
                [0.009, 0.02, 0.001],
                [BRASS, GOLD, BRASS],
                5,
            )
        m.sweep(
            [(x, -0.158, 1.263), (x, -0.179, 1.304), (x, -0.164, 1.341)],
            [0.001, 0.024, 0.001],
            [BRASS, FIRE if heavy else ICE, GOLD],
            7,
        )
        m.bone = "Forearm" + label
        elbow = 0.264 if heavy else 0.232
        m.sweep(
            [
                (s * elbow, 0.016, 1.105),
                (s * (elbow + 0.034), -0.007, 1.045),
                (s * (elbow + 0.05), -0.014, 1.028),
                (s * (elbow + 0.081), -0.039, 0.946),
                (s * (elbow + 0.093), -0.043, 0.916),
            ],
            [0.055, 0.07, 0.069, 0.045, 0.053],
            [dark, GOLD, dark, silk, GOLD],
            10,
        )
        m.pattern = 1 if heavy else 0
        m.bone = "Shin" + label
        x = s * (0.16 if heavy else 0.12)
        m.loft(
            [
                (x, 0.032, 0.055, 0.068, 0.086),
                (x, 0.03, 0.163, 0.05, 0.058),
                (x, 0.026, 0.327, 0.082, 0.085),
                (x, 0.001, 0.397, 0.081, 0.081),
                (x, 0, 0.428, 0.068, 0.073),
            ],
            [dark, dark, silk, GOLD, dark],
            12,
        )
        m.pattern = None
        m.sweep(
            [(x, -0.035, 0.226), (x, -0.092, 0.376), (x, -0.075, 0.466)],
            [0.004, 0.043, 0.002],
            [BRASS, GOLD, LIGHT],
            5,
            0.33,
        )

        x = s * (0.181 if heavy else 0.143)
        m.pattern = 1 if heavy else 0
        m.loft(
            [
                (x, -0.018, -0.014, 0.069, 0.164),
                (x, -0.031, 0.026, 0.077, 0.18),
                (x, -0.015, 0.072, 0.067, 0.148),
                (x, 0.031, 0.131, 0.057, 0.072),
            ],
            [INK, BRASS, dark, dark],
            12,
        )
        m.pattern = 2
        m.sweep(
            [(x, -0.113, 0.089), (x, -0.196, 0.052), (x, -0.244, 0.094)],
            [0.048, 0.036, 0.001],
            [GOLD, BRASS, LIGHT],
            6,
        )


def insignia(m, heavy):
    m.pattern = None
    m.bone = "Forearm-"
    palm = V((-0.381, -0.113, 0.834) if heavy else (-0.354, -0.065, 0.827))
    axis = V((-0.44, -0.89, -0.14) if not heavy else (-0.43, -0.89, 0.034)).normalized()
    m.sweep(
        [
            palm + V((0.029, 0.062, 0.084)),
            palm + V((0.01, 0.019, 0.048)),
            palm,
            palm + V((-0.008, -0.026, -0.051)),
        ],
        [0.041, 0.057, 0.058, 0.031],
        [BRASS, INK, BRASS, INK],
        10,
    )
    for k in range(4):
        center = palm + axis * (0.021 * (k - 1.5))
        m.sweep(
            [
                center + V((-0.025, 0.01, 0.056)),
                center + V((-0.046, -0.008, 0.012)),
                center + V((-0.019, -0.018, -0.032)),
                center + V((0.012, -0.011, -0.022)),
            ],
            [0.015, 0.018, 0.014, 0.007],
            [BRASS, "d89669", "a76449", INK],
            6,
        )

    def pole(d):
        return palm + axis * d

    m.sweep(
        [pole(t) for t in [-0.91, -0.77, -0.70, -0.49, 0.12, 0.32, 0.65, 0.70, 0.75]],
        [0.001, 0.051, 0.027, 0.023, 0.026, 0.034, 0.031, 0.059, 0.025],
        [LIGHT, GOLD, BRASS, INK, GOLD, INK, GOLD, LIGHT, BRASS],
        8,
    )
    if heavy:
        for s in (-1, 1):
            m.pattern = 1
            tip = pole(0.61)
            across = V((0.83, -0.40, -0.404))
            points = [tip + across * s * d for d in [0, 0.133, 0.228, 0.249, 0.30, 0.32]]
            m.sweep(
                points, [0.139, 0.153, 0.14, 0.153, 0.158, 0.14], [GOLD, SLATE, INK, GOLD, BRASS, FIRE], 8
            )
            m.pattern = None
            m.sweep(
                [tip + across * s * d for d in (0.19, 0.216, 0.242, 0.255, 0.27)],
                [0.164, 0.182, 0.172, 0.182, 0.17],
                [BRASS, LIGHT, GOLD, BRASS, INK],
                8,
            )
            m.sweep(
                [tip + across * s * d for d in (0.32, 0.33, 0.35)],
                [0.111, 0.092, 0.04],
                [BRASS, FIRE, LIGHT],
                8,
            )
            for i in range(4):
                a = tau * i / 4
                normal = V((cos(a), -0.18 * sin(a), 0)) * 0.173 + axis * 0.17 * sin(a)
                m.sweep(
                    [
                        tip + normal,
                        tip + normal * 1.17 + across * s * 0.11,
                        tip + normal + across * s * 0.23,
                    ],
                    [0.016, 0.029, 0.005],
                    [FIRE, LIGHT, FIRE],
                    5,
                )
    else:
        m.sweep(
            [pole(t) for t in (0.69, 0.83, 1.01, 1.32)],
            [0.046, 0.119, 0.09, 0.001],
            [BRASS, JADE, ICE, PEARL],
            5,
            0.50,
            (0, 0, 1),
        )
        for k in range(5):
            a = tau * k / 5
            side = V((cos(a), -0.5 * cos(a), sin(a)))
            m.sweep(
                [pole(0.68), pole(0.744) + side * 0.091, pole(0.957) + side * 0.11, pole(1.26)],
                [0.014, 0.027, 0.017, 0.001],
                [BRASS, LIGHT, ICE, PEARL],
                5,
            )
        for side in (1, -1):
            m.sweep(
                [pole(0.57), pole(0.78) + V((side * 0.133, 0, 0)), pole(0.97) + V((side * 0.147, 0, 0))],
                [0.013, 0.036, 0.001],
                [GOLD, LIGHT, ICE],
                5,
            )


def skeleton(obj, heavy):
    arm = bpy.data.armatures.new("Guardian rig")
    rig = bpy.data.objects.new("Rig", arm)
    bpy.context.collection.objects.link(rig)
    activate(rig)
    bpy.ops.object.mode_set(mode="EDIT")

    def joint(name, origin, end, parent=None):
        bone = arm.edit_bones.new(name)
        bone.head, bone.tail = origin, end
        if parent:
            bone.parent = arm.edit_bones[parent]

    joint("Pelvis", (0, 0, 0.78), (0, 0, 1.02))
    joint("Chest", (0, 0, 1.02), (0, -0.01, 1.39), "Pelvis")
    joint("Head", (0, -0.01, 1.39), (0, -0.045, 1.67), "Chest")
    joint("Train", (0, 0.04, 1.68), (0, 0.4, 1.51), "Head")
    for s in (-1, 1):
        suffix = "+" if s > 0 else "-"
        shoulder = (s * (0.19 if heavy else 0.156), 0, 1.34)
        elbow = (s * (0.264 if heavy else 0.229), 0.018, 1.1)
        knee = (s * (0.137 if heavy else 0.107), 0, 0.45)
        joint("Arm" + suffix, shoulder, elbow, "Chest")
        joint("Forearm" + suffix, elbow, (s * 0.35, -0.05, 0.858), "Arm" + suffix)
        joint("Leg" + suffix, (s * 0.10, 0, 0.825), knee, "Pelvis")
        joint("Shin" + suffix, knee, (s * 0.14, 0.04, 0.075), "Leg" + suffix)
    bpy.ops.object.mode_set(mode="OBJECT")
    obj.modifiers.new("Skin", "ARMATURE").object = rig
    obj.parent = rig
    scene = bpy.context.scene
    scene.frame_start, scene.frame_end = 1, 61
    # The runtime selects a segment for idle, stride or attack.
    rig.animation_data_create()
    rig.animation_data.action = bpy.data.actions.new("Breathe • Stride • Strike")

    def pose(name, x=0, y=0, z=0, lift=0):
        bone = rig.pose.bones[name]
        basis = bone.bone.matrix_local.to_quaternion()
        delta = (
            Quaternion((0, 0, 1), radians(z))
            @ Quaternion((0, 1, 0), radians(y))
            @ Quaternion((1, 0, 0), radians(x))
        )
        bone.rotation_quaternion = basis.inverted() @ delta @ basis
        bone.location = basis.inverted() @ V((0, 0, lift))
        bone.keyframe_insert("rotation_quaternion")
        bone.keyframe_insert("location")

    for frame in range(1, 62):
        scene.frame_set(frame)
        run = 32 <= frame <= 48
        strike = sin(pi * (frame - 49) / 12) if frame >= 49 else 0
        swing = sin(tau * (frame - 32) / 16) if run else 0
        wave = sin(tau * (frame - 1) / 30)
        bounce = 0.041 * abs(swing) if run else 0.006 * wave
        pose("Pelvis", z=-6 + 4 * swing, lift=bounce - 0.014)
        pose("Chest", x=4 + 10 * run + wave + 9 * strike, z=16 - 36 * strike - 6 * swing)
        pose("Head", x=-6 - 6 * run, z=-10 + 16 * strike)
        pose("Train", x=10 * wave + 22 * run, z=7 * swing + 6 * wave)
        for s in (-1, 1):
            suffix = "+" if s > 0 else "-"
            pose("Leg" + suffix, x=8 * s + 31 * s * swing - 11 * run - 8 * strike, y=-2 * s)
            pose("Shin" + suffix, x=5 + max(s * swing, 0) * 48 + 12 * strike)
            pose(
                "Arm" + suffix,
                x=(-12 if s < 0 else 4) - s * swing * 20 + 32 * strike * s,
                y=-4 * s,
                z=s * 7,
            )
            pose(
                "Forearm" + suffix, x=(-40 if s < 0 else -32) + wave * 2 - 11 * run - 8 * strike, z=-s * 12
            )
    scene.frame_set(1)
    arm.display_type = "STICK"
    return rig


def hero(name, heavy):
    reset()
    m = Surface()
    tailored_body(m, heavy)
    face_and_hair(m, heavy)
    costume(m, heavy)
    insignia(m, heavy)
    body = m.build(name.title())
    skeleton(body, heavy)
    save(name, True)


if "heroes" in sys.argv or "all" in sys.argv:
    hero("kite", False)
    hero("anvil", True)


def pave():
    # Individual worn stones across a vaulted span, sharing continuous painted UVs.
    verts, faces, uvs = [], [], []

    def corner(x, y, h):
        verts.append((x, y, h))
        uvs.append((0.5 + x / 116, 0.508 + y * 0.023))
        return len(verts) - 1

    for row in range(-4, 4):
        start = -64.0
        while start < 63:
            width = random.uniform(2.75, 5.25)
            end = start + width
            y = row * 2.10
            lip = random.uniform(0.055, 0.12)
            plan = [
                (start + lip, y),
                (end - lip, y),
                (end, y + lip),
                (end, y + 2.10 - lip),
                (end - lip, y + 2.10),
                (start + lip, y + 2.10),
                (start, y + 2.10 - lip),
                (start, y + lip),
            ]
            rings = []
            for margin, height in [(0, -0.36), (0.005, -0.065), (0.042, -0.027)]:
                rings.append(
                    [
                        corner(
                            mix(a, start + width / 2, margin * 0.45),
                            mix(b, y + 1.05, margin),
                            height - 0.16 * (b / 8.4) ** 4,
                        )
                        for a, b in plan
                    ]
                )
            for bottom, top in pairwise(rings):
                for i in range(8):
                    faces.append((bottom[i - 1], bottom[i], top[i], top[i - 1]))
            faces.append(tuple(rings[-1]))
            start = end
    # Three bridges and the base plazas connect all three lanes.
    for side in (-1, 1):
        for x0, x1 in [(-65.0, -34.0), (-19.55, -14.45), (-3.4, 3.4), (14.45, 19.55), (34.0, 65.0)]:
            count = round((x1 - x0) / 2.8)
            for i in range(count):
                start = x0 + (x1 - x0) * i / count
                end = x0 + (x1 - x0) * (i + 1) / count
                for j in range(3):
                    y = side * (8.25 + j * 1.25)
                    row = []
                    for a, b in [(start, y), (end, y), (end, y + side * 1.27), (start, y + side * 1.27)]:
                        row.append(corner(a, b, -0.023))
                        uvs[-1] = (0.5 + a / 116, 0.507 + side * (12.0 - abs(b)) * 0.034)
                    faces.append(tuple(row if side > 0 else reversed(row)))
    mesh = bpy.data.meshes.new("Carved limestone")
    mesh.from_pydata(verts, [], faces)
    uv = mesh.uv_layers.new(name="Paving")
    for loop in mesh.loops:
        uv.data[loop.index].uv = uvs[loop.vertex_index]
    mat = bpy.data.materials.new("Compass inlay")
    mat.use_nodes = True
    image = bpy.data.images.load(str(ROOT / "art" / "lane-material.png"))
    image.scale(2048, 1024)
    image.pack()
    tex = mat.node_tree.nodes.new("ShaderNodeTexImage")
    tex.image = image
    mat.node_tree.links.new(
        tex.outputs["Color"], mat.node_tree.nodes.get("Principled BSDF").inputs["Base Color"]
    )
    mesh.materials.append(mat)
    bpy.context.collection.objects.link(bpy.data.objects.new("Copper Crossing • voussoirs", mesh))


def guardian():
    reset()
    m = Surface()
    m.pattern = 1
    m.loft(
        [
            (0, 0, z, w, w)
            for z, w in [
                (-0.22, 1.28),
                (0.12, 1.44),
                (0.20, 1.39),
                (0.31, 1.17),
                (0.52, 1.13),
                (0.57, 0.91),
                (0.79, 0.77),
                (0.89, 0.88),
                (1.0, 0.89),
                (1.58, 0.59),
                (1.67, 0.69),
                (2.0, 0.51),
                (2.13, 0.73),
                (2.23, 0.72),
                (2.29, 0.51),
            ]
        ],
        [INK, SLATE, GOLD, INK, "557889", GOLD, SLATE, BRASS, LIGHT, "32727b", GOLD, INK, SLATE, GOLD, INK],
        16,
        0.04,
    )
    m.pattern = None
    for i in range(6):
        a = tau * i / 6

        def at(d, z, delta=0, a=a):
            return (d * cos(a + delta), d * sin(a + delta), z)

        m.sweep(
            [at(0.71, 0.51), at(0.91, 1.05, 0.1), at(0.77, 1.51, 0.24), at(0.54, 2.22, 0.38)],
            [0.24, 0.17, 0.11, 0.17],
            [BRASS, LIGHT, GOLD, BRASS],
            6,
            0.6,
        )
        m.sweep(
            [
                at(0.54, 1.73),
                at(0.63, 2.16, 0.20),
                at(0.91, 2.64, 0.33),
                at(1.07, 3.25, 0.5),
                at(0.95, 3.64, 0.59),
                at(0.53, 3.98, 0.78),
            ],
            [0.1, 0.18, 0.19, 0.14, 0.075, 0.002],
            [BRASS, SLATE, "499995", GOLD, LIGHT, PEARL],
            6,
            0.8,
        )
        m.sweep(
            [at(0.57, 2.24), at(0.92, 2.47), at(1.44, 2.90)],
            [0.12, 0.24, 0.005],
            [GOLD, PEARL, LIGHT],
            6,
            0.33,
        )
    m.pattern = None
    m.loft(
        [
            (0, 0, 2.17, 0.02, 0.02),
            (0, 0, 2.99, 0.43, 0.43),
            (0, 0, 3.33, 0.36, 0.36),
            (0, 0, 4.36, 0.002, 0.002),
        ],
        ["a0ebfa", PEARL, "ffffff", PEARL],
        6,
    )
    m.build("Winged beacon")
    save("spire")


def sentinel():
    reset()
    m = Surface()
    m.loft(
        [
            (0, 0, 0.16, 0.28, 0.24),
            (0, 0, 0.45, 0.23, 0.18),
            (0, 0, 0.77, 0.38, 0.32),
            (0, 0, 0.92, 0.25, 0.22),
        ],
        [INK, "66859c", PEARL, GOLD],
    )
    m.loft(
        [
            (0, 0, 0.82, 0.25, 0.23),
            (0, 0, 0.99, 0.33, 0.29),
            (0, 0, 1.16, 0.31, 0.28),
            (0, 0, 1.29, 0.19, 0.2),
            (0, 0, 1.40, 0.025, 0.026),
        ],
        [INK, INK, LIGHT, PEARL, GOLD],
        10,
    )
    m.sweep(
        [(0, -0.28, 1.015), (0, -0.29, 1.069), (0, -0.27, 1.121)],
        [0.14, 0.25, 0.17],
        ["ffffff", PEARL, "f1f9fd"],
        5,
        0.22,
    )
    for s in (-1, 1):
        m.sweep(
            [(s * 0.13, 0, 0.37), (s * 0.21, 0, 0.17), (s * 0.23, -0.11, 0.03)],
            [0.112, 0.146, 0.113],
            [SLATE, INK, GOLD],
            6,
        )
        m.sweep(
            [(s * 0.28, 0, 0.56), (s * 0.44, 0, 0.86), (s * 0.61, 0.14, 1.06)],
            [0.19, 0.214, 0.004],
            [INK, PEARL, BRASS],
            6,
        )
    m.sweep(
        [(0, 0.06, 1.28), (0, 0.17, 1.56), (0, 0.56, 1.57), (0, 0.69, 1.36)],
        [0.068, 0.142, 0.085, 0.003],
        [GOLD, PEARL, PEARL, INK],
        7,
        0.69,
    )
    m.build("Plumed sentry")
    save("sentry")


def moon_gate(m, x, y):
    # Layered arch stones, brass inlays, flared roof ends and hanging lanterns.
    for i in range(15):
        angle = pi * i / 15
        next_angle = angle + pi / 15 - 0.008
        for radius, offset, thick, cols in [
            (3.08, 0, 0.37, ["688690", "769290", "9db6af"]),
            (3.38, -0.23, 0.105, [BRASS, GOLD, LIGHT]),
            (2.83, -0.24, 0.078, [GOLD, BRASS, GOLD]),
        ]:
            path = [
                (x + radius * cos(t), y + offset, 1.08 + radius * sin(t))
                for t in (angle, angle + 0.033, next_angle - 0.024, next_angle)
            ]
            m.sweep(
                path, [thick * 0.89, thick, thick, thick * 0.91], [cols[0], cols[1], cols[2], cols[0]], 8
            )
    for s in (-1, 1):
        m.loft(
            [
                (x + 3.1 * s, y, z, w, w)
                for z, w in [
                    (-1, 0.89),
                    (0.4, 0.79),
                    (0.6, 0.86),
                    (0.72, 0.62),
                    (1.46, 0.50),
                    (1.51, 0.60),
                    (1.68, 0.62),
                    (1.75, 0.41),
                ]
            ],
            ["203f4a", "627b77", GOLD, "537880", "90a59a", BRASS, GOLD, "abb9a4"],
            8,
        )
        m.sweep(
            [(x, y, 4.45), (x + 1.6 * s, y, 4.18), (x + 3.5 * s, y, 3.88), (x + 4.62 * s, y, 4.53)],
            [0.52, 0.51, 0.39, 0.025],
            ["307184", "1b565d", "164660", GOLD],
            7,
            0.63,
            (0, 0, 1),
        )
        m.sweep(
            [
                (x, y - 0.56, 4.39),
                (x + 1.6 * s, y - 0.52, 4.12),
                (x + 3.5 * s, y - 0.44, 3.81),
                (x + 4.62 * s, y, 4.53),
            ],
            [0.067, 0.068, 0.082, 0.018],
            [GOLD, LIGHT, GOLD, BRASS],
            6,
        )
        lantern(m, x + 3.88 * s, y - 0.27, 3.89)


def lantern(m, x, y, z):
    m.loft(
        [
            (x, y, z + dz, w, w)
            for dz, w in [
                (-1.79, 0.016),
                (-1.29, 0.069),
                (-1.2, 0.12),
                (-1.09, 0.23),
                (-0.76, 0.29),
                (-0.51, 0.24),
                (-0.44, 0.135),
                (-0.42, 0.21),
                (-0.35, 0.08),
                (0, 0.014),
            ]
        ],
        [RED, GOLD, BRASS, RED, "ff8645", "ff5040", GOLD, BRASS, INK, INK],
        8,
    )


def blossom(m, x, y):
    # Crooked trunks and branch forks carry several depths of blossom sprays.
    p = V((x, y, -0.54))
    m.sweep(
        [
            p,
            p + V((0.22, 0, 0.49)),
            p + V((-0.15, 0.07, 1.72)),
            p + V((-0.83, 0.23, 2.77)),
            p + V((-0.57, 0.13, 3.63)),
        ],
        [0.86, 0.51, 0.369, 0.29, 0.13],
        ["263442", "4c3441", "372638", "5a3944", "573641"],
        9,
    )
    for k in range(8):
        a = tau * k / 8
        base = p + V((-0.62, 0.21, 2.55 + random.random()))
        fork = base + V((1.24 * cos(a), 1.11 * sin(a), 0.96))
        end = fork + V((1.09 * cos(a), 1.28 * sin(a), 0.31 + random.random()))
        m.sweep([base, fork, end], [0.21, 0.114, 0.024], ["392137", "6e414e", "76454b"], 6)
        for index in range(9):
            pt = mix(fork, end, random.random()) + V(
                (random.uniform(-0.61, 0.6), random.uniform(-0.51, 0.57), random.uniform(-0.33, 0.53))
            )
            shade = random.choice(["bf5087", "ee7ea6", "ffb8c4", "b05892", "ed8cb0"])
            rings = []
            for h, w, col in [
                (-0.54, 0.12, "662d64"),
                (-0.18, 0.71, "b44b87"),
                (0.19, 0.64, shade),
                (0.54, 0.23, "ffd9dd"),
            ]:
                ring = []
                for j in range(7):
                    b = tau * j / 7
                    ring.append(
                        m.add(pt + V((w * cos(b), w * sin(b), h + random.uniform(-0.19, 0.16))), col)
                    )
                rings.append(ring)
            m.connect(rings, caps=True)
            if index % 3 == 0:
                m.sweep(
                    [pt, pt + V((0.1, 0, -0.57)), pt + V((0.2, -0.2, -1.35))],
                    [0.18, 0.22, 0.015],
                    [shade, "ffafcb", "ed649d"],
                    5,
                )


def partition_banks(obj):
    # Keep separate draw ranges for 10 m strips. Faces stay intact across cuts.
    mesh = obj.data
    sections = {}
    for face in mesh.polygons:
        key = int((face.center.x + 60.0) // 10)
        sections.setdefault(key, []).append(face)
    for index, polygons in sections.items():
        lookup = {}
        faces = []
        for poly in polygons:
            faces.append([lookup.setdefault(i, len(lookup)) for i in poly.vertices])
        name = f"{obj.name} {index:02}"
        part = bpy.data.meshes.new(name)
        part.from_pydata([mesh.vertices[i].co for i in lookup], [], faces)
        part.materials.append(mesh.materials[0])
        shade = part.color_attributes.new(name="Pigment", type="FLOAT_COLOR", domain="POINT")
        original = mesh.color_attributes["Pigment"]
        for old, new in lookup.items():
            shade.data[new].color = original.data[old].color
        for face in part.polygons:
            face.use_smooth = True
        bpy.context.collection.objects.link(bpy.data.objects.new(name, part))
    bpy.data.objects.remove(obj, do_unlink=True)


def landscape():
    reset()
    rock, faces = source_mesh("boulder.blend", "boulder_01_LOD3", 0.055)
    pave()
    banks = Surface()

    def is_path(x):
        return abs(x) >= 33.7 or abs(x) < 3.9 or abs(abs(x) - 17.0) < 3.2

    # Sloping banks with a recessed stream and a shallow, uneven grass shelf.
    for side in (-1, 1):
        rows = []
        section = [
            (0, -0.4, "435359"),
            (7.9, -0.34, "375541"),
            (8.56, -0.10, "709e49"),
            (9.12, 0.08, "7fba49"),
            (9.96, 0.20, "46904e"),
            (10.76, 0.12, "325c49"),
            (11.18, -0.83, "0f7866"),
            (11.62, -0.90, "2cc5a5"),
            (12.77, -1.1, "168b97"),
            (13.8, -1.19, "07566b"),
            (14.7, -1.12, "147e85"),
            (15.35, -0.95, "3fccac"),
            (15.81, -0.80, "569884"),
            (16.75, 0.33, "568648"),
            (17.92, 0.48, "26553c"),
            (19.6, 1.1, "273846"),
            (26, 1, "1f3540"),
        ]
        section = [entry for entry in section if entry[0] < 12.0] + [(12.05, -0.99, "10879e")]
        for i in range(171):
            x = (i - 85) * 0.77
            line = []
            for d, z, c in section:
                variation = 0.38 * sin(x * 0.58) + 0.17 * cos(x * 1.51) if 9 < d < 11.8 else 0
                point = (
                    x,
                    (d + variation) * side,
                    (-0.69 if is_path(x) else z) + random.uniform(-0.13, 0.07),
                )
                index = banks.add(point, tint(c) * random.uniform(0.84, 1.17))
                banks.upward.add(index)
                line.append(index)
            rows.append(line if side < 0 else line[::-1])
        banks.connect(rows, closed=False)
        for j in range(-16, 17):
            x = j * 3.45 + random.uniform(-0.67, 0.67)
            if is_path(x):
                continue
            y = side * random.choice([10.1, 10.8, 11.1])
            scale = random.uniform(1.48, 3.36)
            turn = Quaternion((0, 0, 1), random.uniform(0, tau))
            start = len(banks.points)
            for pt in rock:
                v = turn @ pt
                at = V((x, y, -0.60)) + V((v.x * scale * 1.38, v.y * scale * 0.78, v.z * scale * 0.78))
                shade = mix(tint("234452"), tint("82928c"), max(0, v.z))
                if v.z > 0.59 + 0.16 * sin(13 * v.x + 8 * v.y):
                    shade = mix(shade, tint("82ba43"), 0.82)
                banks.add(at, shade)
            banks.faces.extend(tuple(start + i for i in face) for face in faces)
    for side in (-1, 1):
        for k in range(145):
            x = random.uniform(-55, 55)
            if is_path(x):
                continue
            y = side * random.uniform(11.3, 11.99)
            size = random.uniform(0.062, 0.47)
            banks.sweep(
                [(x - size, y, -0.79), (x, y + 0.03, -0.775), (x + size, y, -0.79)],
                [0.001, 0.022, 0.001],
                random.choice(["59b5bf", "9cedcf", "419fbb"]),
                4,
            )
    partition_banks(banks.build("Stream • scan cliffs and moss"))
    garden = Surface()
    for side in (-1, 1):
        for j in range(255):
            x = random.uniform(-55, 55)
            if is_path(x):
                continue
            y = side * random.uniform(8.63, 10.36)
            for k in range(7):
                a = random.random() * tau
                h = random.uniform(0.29, 1.01)
                reach = h * random.uniform(0.38, 0.95)
                points = [
                    (x, y, -0.18),
                    (x + 0.32 * reach * cos(a), y + 0.32 * reach * sin(a), h * 0.59),
                    (x + reach * cos(a), y + reach * sin(a), h),
                ]
                col = random.choice(["62a850", "20987a", "3d8144", "5fa949"])
                garden.sweep(points, [0.018, 0.132, 0.002], ["255342", col, "c6dc67"], 3, 0.28)
            if j % 3 == 0:
                for i in range(4):
                    px = x + random.uniform(-0.46, 0.46)
                    garden.sweep(
                        [(px, y, 0.25), (px + 0.1, y, 0.63), (px + 0.11, y, 0.78)],
                        [0.014, 0.138, 0.035],
                        ["436338", "9f78e6", "e1daff"],
                        4,
                    )
    partition_banks(garden.build("Fern beds • irises"))
    arches = Surface()
    for x in (-26, 8):
        moon_gate(arches, x, 11.12)
    for x in (-31, -8, 22, 31):
        blossom(arches, x, 11.56)
    for x in (-23, -11, 12, 25):
        blossom(arches, x, -11.5)
    partition_banks(arches.build("Moon gates • flowering cherry"))
    # Bronze-capped coping and lanterns frame each footbridge.
    rail = Surface()
    for x, radius in [(-17.0, 2.55), (0.0, 3.4), (17.0, 2.55)]:
        for sign in (-1, 1):
            u = x + sign * radius
            for side in (-1, 1):
                rail.sweep(
                    [
                        (u, side * 8.31, 0.025),
                        (u, side * 8.62, 0.36),
                        (u, side * 11.0, 0.40),
                        (u, side * 12.0, 0.45),
                    ],
                    [0.14, 0.29, 0.25, 0.22],
                    ["4d6664", "85917e", "768985", "43717b"],
                    8,
                )
                rail.sweep(
                    [
                        (u, side * 8.39, 0.27),
                        (u, side * 8.62, 0.61),
                        (u, side * 11.0, 0.61),
                        (u, side * 12.0, 0.67),
                    ],
                    [0.055, 0.067, 0.071, 0.081],
                    [BRASS, GOLD, LIGHT, GOLD],
                    6,
                )
                rail.loft(
                    [
                        (u, side * 8.81, z, w, w)
                        for z, w in [
                            (-0.14, 0.44),
                            (0.47, 0.34),
                            (0.57, 0.425),
                            (0.65, 0.40),
                            (1.17, 0.29),
                            (1.24, 0.365),
                            (1.32, 0.32),
                            (1.62, 0.12),
                            (1.75, 0.025),
                        ]
                    ],
                    ["475553", "768783", GOLD, "426579", "ffaf4b", GOLD, "26535d", "598e8b", GOLD],
                    8,
                )
    partition_banks(rail.build("Bridges • copper lanterns"))
    # The far banks extend the terrain beyond the top and bottom viewport limits.
    border = Surface()
    rows = []
    for i in range(87):
        x = (i - 43) * 1.56
        row = []
        for y, z, c in [
            (11.98, -1.08, "0b948e"),
            (13.0, -0.96, "20c3c0"),
            (15.0, -1.04, "0b617c"),
            (17.0, -0.49, "148e8a"),
            (18.0, 0.45, "3b6c5c"),
            (20.0, 1.33, "32624a"),
            (24.0, 2.42, "1c4037"),
            (29.0, 1.12, "163937"),
        ]:
            idx = border.add((x, y, z + random.uniform(-0.16, 0.12)), c)
            border.upward.add(idx)
            row.append(idx)
        rows.append(row)
    border.connect(rows, closed=False)
    border.build("Outer shore")
    save("crossing")


def sanctuary():
    reset()
    m = Surface()
    # A recessed lotus pool between two rings of cupped petals.
    m.loft(
        [
            (0, 0, z, w, w)
            for z, w in [
                (-0.6, 4.12),
                (0.03, 4.06),
                (0.12, 3.97),
                (0.23, 3.83),
                (0.25, 3.7),
                (0.19, 3.61),
                (0.18, 3.44),
                (0.2, 3.2),
                (0.23, 2.47),
                (0.24, 1.51),
                (0.28, 0.49),
            ]
        ],
        [INK, "637788", GOLD, PEARL, GOLD, SLATE, "3790a1", "67dfe1", "30a5db", "8eeef5", PEARL],
        48,
    )
    for i in range(18):
        a = tau * i / 18

        def petal(d, z, a=a):
            return d * cos(a), d * sin(a), z

        if abs(sin(a)) > 0.58:
            m.sweep(
                [petal(3.67, 0.2), petal(3.89, 0.39), petal(4.03, 0.79), petal(4.05, 1.32)],
                [0.12, 0.56, 0.38, 0.012],
                [BRASS, JADE, PEARL, GOLD],
                8,
                0.33,
                (cos(a), sin(a), 0),
            )
        m.sweep(
            [petal(2.2, 0.22), petal(2.87, 0.28), petal(3.25, 0.26)],
            [0.015, 0.22, 0.012],
            [JADE, PEARL, LIGHT],
            6,
            0.10,
            (0, 0, 1),
        )
    m.build("Spring • lotus basin")
    save("fountain")


if "world" in sys.argv or "all" in sys.argv:
    guardian()
    sentinel()
    sanctuary()
    landscape()
