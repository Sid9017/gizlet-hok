"""Blender 4.5 character workshop for Moonford. Run via sculpt.py."""

from math import atan2, cos, degrees, pi, radians, sin, sqrt, tau
from pathlib import Path

import bpy
import models as tools
from mathutils import Quaternion
from mathutils import Vector as V
from mathutils.bvhtree import BVHTree

BASE = Path(__file__).resolve().parent
CARD_CAMERA = (-1.46, -7.0, 1.76)
CARD_YAW = degrees(atan2(CARD_CAMERA[0], -CARD_CAMERA[1]))
NAMES = ("lilac", "ember", "tide", "fern", "slate", "swift", "wick", "silk", "ink", "koi")
INK = "211936"
BONE = "fff3d9"
GOLD = "ffb32c"
# Waist, shoulder and head heights, shoulder span, waist radius, boot stance,
# head half-extents, elbow and grip positions. Positive X is screen right.
BLOCKS = [
    (
        0.72,
        1.32,
        1.745,
        0.295,
        0.175,
        0.18,
        (0.355, 0.337, 0.383),
        (-0.455, -0.06, 1.05),
        (-0.54, -0.32, 1.23),
        (0.47, 0, 1.07),
        (0.306, -0.22, 0.86),
    ),
    (
        0.59,
        1.255,
        1.697,
        0.475,
        0.288,
        0.272,
        (0.448, 0.365, 0.374),
        (-0.61, -0.08, 0.89),
        (-0.638, -0.428, 1.126),
        (0.605, -0.025, 0.876),
        (0.47, -0.398, 0.90),
    ),
    (
        0.525,
        1.085,
        1.537,
        0.425,
        0.388,
        0.233,
        (0.425, 0.382, 0.385),
        (-0.565, -0.09, 0.782),
        (-0.482, -0.39, 1.015),
        (0.588, 0.01, 0.834),
        (0.336, -0.307, 0.784),
    ),
    (
        0.676,
        1.237,
        1.689,
        0.284,
        0.174,
        0.242,
        (0.351, 0.325, 0.385),
        (-0.423, -0.07, 0.968),
        (-0.504, -0.36, 0.824),
        (0.471, -0.018, 0.994),
        (0.563, -0.29, 1.163),
    ),
    (
        0.51,
        1.329,
        1.702,
        0.555,
        0.376,
        0.308,
        (0.461, 0.385, 0.371),
        (-0.722, -0.06, 0.927),
        (-0.67, -0.376, 0.787),
        (0.729, -0.035, 0.946),
        (0.72, -0.27, 0.649),
    ),
    (
        0.723,
        1.28,
        1.716,
        0.321,
        0.196,
        0.315,
        (0.36, 0.337, 0.367),
        (-0.463, -0.048, 0.952),
        (-0.478, -0.345, 1.073),
        (0.492, 0.088, 0.988),
        (0.322, -0.141, 0.851),
    ),
    (
        0.485,
        0.995,
        1.478,
        0.314,
        0.293,
        0.212,
        (0.441, 0.369, 0.467),
        (-0.431, -0.039, 0.792),
        (-0.58, -0.265, 1.09),
        (0.487, 0, 0.784),
        (0.452, -0.16, 0.503),
    ),
    (
        0.795,
        1.374,
        1.83,
        0.28,
        0.168,
        0.14,
        (0.335, 0.316, 0.37),
        (-0.451, 0.03, 1.066),
        (-0.602, -0.177, 1.21),
        (0.381, 0.04, 1.067),
        (0.161, -0.30, 1.204),
    ),
    (
        0.472,
        1.007,
        1.414,
        0.312,
        0.202,
        0.353,
        (0.426, 0.341, 0.345),
        (-0.432, -0.129, 0.77),
        (-0.483, -0.36, 0.695),
        (0.54, 0, 0.802),
        (0.673, -0.218, 0.786),
    ),
    (
        0.66,
        1.257,
        1.698,
        0.324,
        0.184,
        0.311,
        (0.379, 0.332, 0.367),
        (-0.402, -0.071, 0.91),
        (-0.578, -0.333, 0.822),
        (0.51, 0.066, 1.098),
        (0.636, -0.116, 1.30),
    ),
]
# Skin, primary, shaded cloth, accent, hair, highlight.
PAINT = [
    ("c08060", "8751df", "32205e", "62f4fa", "352074", "a578ff"),
    ("af4a2c", "e83528", "482034", "ffb125", "631a21", "ff571b"),
    ("d4824d", "087a90", "162f53", "f6af25", "dcefee", "fff4d7"),
    ("69b784", "117664", "10354a", "cbea35", "124253", "42cf76"),
    ("718790", "4c6278", "26354a", "4bffe2", "425470", "d59548"),
    ("ee9961", "ffad12", "273357", "ff4439", "b83221", "ff6522"),
    ("191534", "353377", "161c40", "ffdc47", "26335f", "24caba"),
    ("874335", "cf2b65", "502046", "79f1d0", "ffddd9", "fff9dc"),
    ("302642", "47328a", "1a1833", "b7fd40", "251a41", "9454ff"),
    ("ed8054", "f55035", "59193d", "ffd142", "af1a3b", "ff6430"),
]


def power(x, exponent):
    return abs(x) ** exponent * (1 if x >= 0 else -1)


class Actor(tools.Surface):
    def __init__(self, i):
        super().__init__()
        self.i = i
        self.name = NAMES[i]
        (
            self.waist,
            self.shoulder,
            self.z,
            self.span,
            self.w,
            self.step,
            self.head,
            left,
            grip,
            right,
            fist,
        ) = BLOCKS[i]
        self.elbow = {-1: V(left), 1: V(right)}
        self.grip = {-1: V(grip), 1: V(fist)}
        self.skin_tone, self.cloth, self.dark, self.accent, self.hair, self.light = PAINT[i]
        self.heavy = i in (1, 2, 4)
        self.joints = {}
        self.permanent = set()
        self.panels = set()

    def joint(self, key, origin, parent=None):
        # Parallel rest axes keep the rotations of deeply bent limbs predictable.
        self.joints[key] = (V(origin), parent)
        self.bone = key

    def rings(self, sections, dye, square=0.86, n=16):
        rows = []
        for k, (x, y, z, w, d) in enumerate(sections):
            c = dye[k] if isinstance(dye, list) else dye
            rows.append(
                [
                    self.add(
                        (x + w * power(cos(tau * j / n), square), y + d * power(sin(tau * j / n), square), z),
                        c,
                    )
                    for j in range(n)
                ]
            )
        self.connect(rows, caps=True)

    def ball(self, point, radii, color, n=12, steps=8, square=1.0, angle=0):
        p = V(point)
        rot = Quaternion((0, 1, 0), radians(angle))
        w, d, h = radii
        rows = []
        for k in range(steps + 1):
            b = (k / steps - 0.5) * pi * 0.977
            r = power(cos(b), square)
            rows.append(
                [
                    self.add(
                        p
                        + rot
                        @ V(
                            (
                                w * r * power(cos(tau * j / n), square),
                                d * r * power(sin(tau * j / n), square),
                                h * power(sin(b), square),
                            )
                        ),
                        color,
                    )
                    for j in range(n)
                ]
            )
        self.connect(rows, caps=True)

    def curve(self, points, widths, color, flat=1, n=10, steps=3, normal=(0, 1, 0)):
        # Hermite sections keep the silhouette of a tapered hair lock or ribbon
        # smooth, while transporting its wide axis around bends.
        path = [V((*p, r)) for p, r in zip(points, widths, strict=True)]
        rings = []
        for j in range(len(path) - 1):
            a, b = path[j : j + 2]
            left = (b - path[max(j - 1, 0)]) * 0.5
            right = (path[min(j + 2, len(path) - 1)] - a) * 0.5
            for k in range(steps):
                t = k / steps
                rings.append(a.lerp(b, t * t * (3 - 2 * t)) + t * (1 - t) * ((1 - t) * left - t * right))
        rings.append(path[-1])
        self.sweep([v.xyz for v in rings], [max(0.002, v.w) for v in rings], color, n, flat, normal)

    def rod(self, a, b, width, c, end=None, n=12):
        a, b = V(a), V(b)
        w = width if end is None else end
        self.sweep([a, a.lerp(b, 0.09), a.lerp(b, 0.91), b], [width * 0.81, width, w, w * 0.81], c, n)

    def slab(self, contour, y, d, c, bevel=0.012):
        # Convex chamfered cut, in the XZ plane.
        mid = sum((V(v) for v in contour), V((0, 0))) / len(contour)
        rings = []
        for depth, pad in [(d, bevel), (d * 0.75, 0), (-d * 0.7, 0), (-d, bevel)]:
            edge = []
            for p in contour:
                u, v = V(p) + (mid - V(p)).normalized() * pad
                edge.append(self.add((u, y + depth, v), c))
            rings.append(edge)
        self.connect(rings, caps=True)

    def block(self, p, size, c, corner=0.048):
        x, y, z = p
        a, b, h = size
        d = min(corner, a * 0.7, h * 0.7)
        self.slab(
            [
                (x - a + d, z - h),
                (x + a - d, z - h),
                (x + a, z - h + d),
                (x + a, z + h - d),
                (x + a - d, z + h),
                (x - a + d, z + h),
                (x - a, z + h - d),
                (x - a, z - h + d),
            ],
            y,
            b,
            c,
            min(d * 0.52, b * 0.55),
        )

    def fixed(self, fn, *args, **kw):
        start = len(self.points)
        fn(*args, **kw)
        self.permanent.update(range(start, len(self.points)))

    def finish(self):
        obj = self.build(self.name)
        mesh = obj.data
        for face in mesh.polygons:
            if face.normal.y > 0 and all(k in self.panels for k in face.vertices):
                face.flip()
        mesh.update()
        # Bake contact shadow and saturated bounce into the same color attribute
        # read by Blender's illustration shader and raylib's unlit shader.
        bvh = BVHTree.FromPolygons(self.points, self.faces)
        dirs = []
        for k in range(24):
            z = (k + 0.5) / 12 - 1
            h = sqrt(1 - z * z)
            dirs.append(V((h * cos(k * 2.4), h * sin(k * 2.4), z)))
        key = V((-0.47, -0.52, 0.86)).normalized()
        back = V((0.72, 0.13, 0.63)).normalized()
        colors = mesh.color_attributes["Pigment"].data
        for v in mesh.vertices:
            rgb = self.paint[v.index]
            normal = v.normal
            factor = normal.dot(key)
            lit = min(1.0, max(0.0, (factor + 0.16) * 1.52))
            lit = lit * lit * (3 - 2 * lit)
            rim = max(0, normal.dot(back)) ** 5
            shine = max(0, normal.dot(key)) ** 19
            ao = 0.0
            if v.index not in self.permanent:
                for direction in dirs:
                    weight = normal.dot(direction)
                    if weight < 0.1:
                        continue
                    dist = bvh.ray_cast(v.co + normal * 0.0025, direction, 0.239)[3]
                    if dist is not None:
                        ao += weight * (1.0 - dist / 0.239)
                dark = min(1.0, ao / 6)
                shade = 0.68 + 0.33 * lit + 0.075 * normal.z
                pigment = tuple(
                    max(
                        0.008,
                        min(
                            1.0,
                            (x * (shade - bias * (1 - lit)) + add * shine + edge * rim)
                            * (1.0 - shadow * dark),
                        ),
                    )
                    for x, bias, add, edge, shadow in zip(
                        rgb, (0.09, 0.06, -0.04), (0.065, 0.055, 0.045), (0.15, 0.2, 0.27), (0.43, 0.48, 0.34)
                    )
                )
            else:
                pigment = rgb
            colors[v.index].color = (*pigment, 1)
        return obj


def animate(m, obj):
    data = bpy.data.armatures.new(m.name)
    rig = bpy.data.objects.new("Pose", data)
    bpy.context.collection.objects.link(rig)
    tools.activate(rig)
    bpy.ops.object.mode_set(mode="EDIT")
    for key, (origin, parent) in m.joints.items():
        b = data.edit_bones.new(key)
        b.head = origin
        b.tail = origin + V((0, 0, 0.12))
        if parent:
            b.parent = data.edit_bones[parent]
    bpy.ops.object.mode_set(mode="OBJECT")
    obj.parent = rig
    obj.modifiers.new("Pose", "ARMATURE").object = rig
    assert all(len(v.groups) == 1 for v in obj.data.vertices)
    assert all(g.name in data.bones for g in obj.vertex_groups)

    def pose(key, x=0, y=0, z=0, lift=0, squeeze=1, parent_rotation=None):
        if key not in rig.pose.bones:
            return
        b = rig.pose.bones[key]
        q = b.bone.matrix_local.to_quaternion()
        r = (
            Quaternion((0, 0, 1), radians(z))
            @ Quaternion((0, 1, 0), radians(y))
            @ Quaternion((1, 0, 0), radians(x))
        )
        if parent_rotation is not None:
            r = parent_rotation.inverted() @ r
        b.rotation_quaternion = q.inverted() @ r @ q
        b.location = q.inverted() @ V((0, 0, lift))
        b.scale = (1, squeeze, 1)
        for prop in ("rotation_quaternion", "location", "scale"):
            b.keyframe_insert(prop)
        return r

    scene = bpy.context.scene
    scene.frame_start = 1
    scene.frame_end = 61
    i = m.i
    action = [
        (-26, 12, 20),
        (-31, 49, 38),
        (-13, 33, 8),
        (-32, 11, 27),
        (-27, 2, 11),
        (-41, 25, 30),
        (-16, 4, 17),
        (-29, 16, 20),
        (-39, 51, 49),
        (-25, 34, 56),
    ][i]
    for frame in range(1, 62):
        scene.frame_set(frame)
        walk = 32 <= frame <= 48
        stride = sin(tau * (frame - 32) / 16) if walk else 0
        idle = sin(tau * (frame - 1) / 30) if frame <= 31 else 0
        wind = sin(pi * (frame - 49) / 6) if 49 <= frame < 55 else 0
        hit = sin(pi * (frame - 54) / 7) if 54 < frame <= 61 else 0
        turn = action[2] * (hit - 0.46 * wind)
        blink = max(0, 1 - abs(frame - (10 + i % 7 * 2)) * 0.65)
        root = pose(
            "Root",
            z=stride * 4,
            lift=0.031 * abs(stride)
            - 0.022 * wind
            + hit * [0.058, 0.014, 0.01, 0.083, 0.008, 0.072, 0.04, 0.061, 0.033, 0.12][i],
        )
        lean = [2, -6, -4, 6, 0, -8, -6, 4, -9, 8][i]
        twist = [-10, 9, -6, 7, -4, -11, 2, -12, -6, 8][i]
        chest = pose(
            "Chest",
            x=5 * walk + wind * 5 + hit * (6 if m.heavy else -4),
            y=lean * (1 - abs(stride) * 0.57),
            z=twist - stride * 7 + 0.8 * idle - turn * 0.62,
            lift=0.013 * idle,
        )
        # Cancel torso roll at the neck, keeping the eye line level while
        # retaining the body lean and the turn into each strike.
        pose(
            "Head",
            x=-4 + 2 * walk + 1.5 * wind + hit * (7 if m.heavy else -3),
            z=CARD_YAW + idle * 1.7 - stride * 2.5 - turn * 0.27,
            parent_rotation=root @ chest,
        )
        pose("Eyes", squeeze=1 - (0.43 if m.name == "slate" else 0.87) * blink - 0.08 * wind)
        pose("Brows", lift=0.007 * idle - 0.018 * wind + 0.019 * hit)
        pose("Jaw", squeeze=1 + 0.18 * hit)
        pose(
            "Item",
            x=hit * [12, 17, 0, 15, -7, 18, 0, 10, 26, 0][i],
            y=action[1] * hit - 10 * wind,
            z=turn * 0.3,
        )
        pose("Flow", y=idle * 3 + wind * 5 + hit * 8, x=stride * 6)
        for s in (-1, 1):
            end = str(s)
            pose("Leg" + end, x=s * stride * 29 - abs(stride) * 6)
            pose("Knee" + end, x=25 * max(0, -s * stride) + 7 * abs(stride))
            arm = action[0] if s == -1 else [9, -8, 6, -19, 3, 5, -6, -17, -5, -14][i]
            pose(
                "Arm" + end,
                x=arm * hit + s * stride * 16 + wind * 12 + idle * s * 2,
                y=-s * hit * 9,
                z=turn * (0.55 if s == -1 else -0.18),
            )
            pose("Elbow" + end, x=wind * -9 - 3 * hit + idle * 1.3)
    scene.frame_set(1)
    bpy.context.view_layer.update()
    return rig


def export(name):
    bpy.ops.export_scene.gltf(
        filepath=str(BASE / "assets" / (name + ".glb")),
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


def illustrate(obj, name):
    """Render transparent contour art from frame one. No independent face textures."""
    scene = bpy.context.scene
    camera = bpy.data.cameras.new("Card")
    cam = bpy.data.objects.new("Card", camera)
    bpy.context.collection.objects.link(cam)
    scene.camera = cam
    camera.type = "ORTHO"
    camera.ortho_scale = 2.96
    cam.location = CARD_CAMERA
    cam.rotation_euler = (V((0, 0, 1.20)) - cam.location).to_track_quat("-Z", "Y").to_euler()
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 4
    scene.cycles.use_denoising = False
    scene.cycles.max_bounces = 0
    scene.render.film_transparent = True
    # Keep machine paths and changing job metadata out of the shipping PNGs.
    for opt in scene.render.bl_rna.properties:
        if opt.identifier.startswith("use_stamp_") and opt.type == "BOOLEAN" and not opt.is_readonly:
            setattr(scene.render, opt.identifier, False)
    scene.render.resolution_x = scene.render.resolution_y = 1024
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.view_settings.view_transform = "Raw"
    scene.render.dither_intensity = 0
    # Ink external contours and occluding edges; avoid the wireframe on low-poly surfaces.
    scene.render.use_freestyle = True
    view = scene.view_layers[0]
    if not view.freestyle_settings.linesets:
        view.freestyle_settings.linesets.new("Ink")
    lines = view.freestyle_settings.linesets[0]
    if lines.linestyle is None:
        lines.linestyle = bpy.data.linestyles.new("Contour")
    lines.select_crease = False
    lines.select_border = False
    lines.select_silhouette = True
    lines.select_external_contour = True
    lines.linestyle.color = (0.069, 0.041, 0.138)
    lines.linestyle.thickness = 5.8
    lines.linestyle.caps = "ROUND"
    mat = obj.data.materials[0]
    nodes = mat.node_tree.nodes
    wires = mat.node_tree.links
    emit = nodes.new("ShaderNodeEmission")
    emit.location = (20, 100)
    rgb = next(n for n in nodes if n.type == "VERTEX_COLOR")
    rgb.location = (-480, 200)
    # A discrete second shadow plane gives the illustration a graphic cut.
    normal = nodes.new("ShaderNodeNewGeometry")
    dot = nodes.new("ShaderNodeVectorMath")
    dot.operation = "DOT_PRODUCT"
    dot.inputs[1].default_value = (-0.46, -0.45, 0.76)
    wires.new(normal.outputs["Normal"], dot.inputs[0])
    cel = nodes.new("ShaderNodeValToRGB")
    ramp = cel.color_ramp
    ramp.interpolation = "CONSTANT"
    ramp.elements[0].color = (0.77, 0.74, 0.91, 1)
    ramp.elements[1].position = 0.21
    ramp.elements[1].color = (1.0, 1.0, 1.0, 1.0)
    wires.new(dot.outputs["Value"], cel.inputs[0])
    mix = nodes.new("ShaderNodeMixRGB")
    mix.blend_type = "MULTIPLY"
    mix.inputs[0].default_value = 1
    wires.new(rgb.outputs["Color"], mix.inputs[1])
    wires.new(cel.outputs[0], mix.inputs[2])
    wires.new(mix.outputs[0], emit.inputs["Color"])
    wires.new(emit.outputs[0], nodes.get("Material Output").inputs["Surface"])
    nodes.remove(nodes.get("Principled BSDF"))
    for j, node in enumerate((normal, dot, cel, mix)):
        node.location = (j * 224 - 880, -140)
    scene.render.filepath = f"//../assets/{name}.png"
    for space in bpy.context.screen.areas:
        if space.type == "VIEW_3D":
            pane = space.spaces.active
            pane.shading.color_type = "VERTEX"
            pane.shading.light = "FLAT"
            pane.overlay.show_overlays = False
            pane.region_3d.view_location = (0, 0, 1.18)
            pane.region_3d.view_distance = 3.85
            pane.region_3d.view_rotation = cam.rotation_euler.to_quaternion()
            pane.region_3d.view_perspective = "ORTHO"
    tools.activate(obj)
    bpy.ops.wm.save_as_mainfile(
        filepath=str(BASE / "art" / (name + ".blend")), compress=True, relative_remap=False
    )
    bpy.ops.render.render(write_still=True)


def create(i):
    import faces
    import wardrobe

    tools.reset()
    m = Actor(i)
    wardrobe.body(m)
    faces.portrait(m)
    wardrobe.item(m)
    obj = m.finish()
    field_rig = animate(m, obj)
    export(m.name)
    # Do not degrade the editable master. Decimate a disposable copy.
    field = obj.copy()
    field.data = obj.data.copy()
    bpy.context.collection.objects.link(field)
    obj.parent = None
    bpy.context.collection.objects.unlink(obj)
    tools.activate(field)
    mod = field.modifiers.new("Handheld", "DECIMATE")
    mod.ratio = min(1.0, 3200 / sum(len(f.vertices) - 2 for f in field.data.polygons))
    bpy.ops.object.modifier_move_to_index(modifier=mod.name, index=0)
    bpy.ops.object.modifier_apply(modifier=mod.name)
    field.data.validate()
    export(m.name + "-field")
    bpy.data.objects.remove(field, do_unlink=True)
    bpy.context.collection.objects.link(obj)
    obj.parent = field_rig
    bpy.context.scene.frame_set(1)
    bpy.context.view_layer.update()
    illustrate(obj, m.name)
