"""Sculpt continuous heads, hair, eyelids, costumes and hand-held props."""

from math import cos, exp, radians, sin, tau

import bpy
from mathutils import Quaternion
from mathutils import Vector as V

BROW = "38192b"
DARK = "1c162b"
IVORY = "fff5dc"
GOLD = "ffc351"
SKIN = ["ffbe89", "d97b50", "aa603c", "ffbf85"]
HAIR = ["532672", "632033", "f4ebcb", "153b40"]
LIGHT = ["9d58d8", "ec4622", "fffff4", "1ca287"]


def face(m, i, soft, blossom):
    hair, light = HAIR[i], LIGHT[i]
    skin = SKIN[i]
    chin = ["ed7c67", "af4f34", "743531", "ee7a5a"][i]
    wide = [1.0, 1.12, 1.04, 0.98][i]
    m.bone = "Head"
    # Sculpt cheek planes, tapered jaw, brow ridge and bridge on one surface.
    profile = [
        (1.089, 0.113, 0.152, -0.109),
        (1.126, 0.246, 0.254, -0.094),
        (1.197, 0.374, 0.332, -0.085),
        (1.286, 0.454, 0.401, -0.044),
        (1.369, 0.495, 0.437, -0.031),
        (1.455, 0.503, 0.448, -0.014),
        (1.555, 0.491, 0.444, -0.002),
        (1.694, 0.47, 0.441, 0.016),
        (1.814, 0.414, 0.382, 0.031),
        (1.903, 0.261, 0.272, 0.04),
        (1.943, 0.097, 0.124, 0.052),
    ]
    rows = []
    for j, (z, rx, ry, cy) in enumerate(profile):
        row = []
        for b in range(32):
            a = (b - 8) * tau / 32
            x = cos(a) * rx
            front = max(0.0, -sin(a))
            y = cy + sin(a) * ry
            cheeks = exp(-(((abs(x) - 0.266) / 0.14) ** 2) - ((z - 1.346) / 0.093) ** 2)
            sockets = exp(-(((abs(x) - 0.21) / 0.126) ** 2) - ((z - 1.491) / 0.084) ** 2)
            y += front * (
                sockets * 0.042
                - cheeks * 0.042
                - 0.037 * exp(-((x / 0.089) ** 2) - ((z - 1.43) / 0.119) ** 2)
            )
            dye = V(tuple(int(skin[k : k + 2], 16) / 255 for k in (0, 2, 4)))
            dye.y *= 1.0 - cheeks * 0.26 * front
            dye.z *= 1.0 - cheeks * 0.15 * front
            row.append(m.add((x * wide, y, z), dye))
        rows.append(row)
    m.connect(rows, caps=True)
    for s in [-1, 1]:
        # A folded helix with a recessed ear bowl.
        rings = []
        for r, depth, color in [
            (1.0, 0.0, skin),
            (0.88, -0.058, skin),
            (0.51, -0.064, chin),
            (0.18, -0.036, chin),
        ]:
            rings.append(
                [
                    m.add(
                        (
                            s * (0.485 * wide + 0.108 * cos(a) * r),
                            -0.018 + depth + 0.036 * cos(a),
                            1.394 + 0.132 * r * sin(a) + 0.043 * r * cos(a),
                        ),
                        color,
                    )
                    for a in [k * tau / 12 for k in range(12)]
                ]
            )
        m.connect(rings, caps=True)
        if i in (0, 2, 3):
            soft(m, (s * (0.51 * wide), -0.09, 1.263), (0.042, 0.032, 0.056), GOLD, 8, 3)
        x0 = s * 0.209 * wide
        iris = ["693bb5", "bc4221", "136988", "268345"][i]
        # All the eye layers follow the same spherical cap to prevent
        # z-fighting. A dedicated facial bone compresses them for blinks.
        m.bone = "Eyes"

        def eye(u, v, depth, x0=x0):
            x = x0 + u
            return (x, -0.484 + 0.89 * (x / wide) ** 2 + 0.82 * v * v + 0.79 * u * u - depth, 1.482 + v)

        def patch(cx, cy, w, h, depth, color, skew, s=s, eye=eye):
            rings = []
            for r in [1.0, 0.63, 0.15]:
                ring = []
                for k in range(14):
                    a = tau * k / 14
                    u = w * r * cos(a)
                    v = h * r * sin(a)
                    if v > 0 and i in (1, 2):
                        v *= 0.67
                    ring.append(m.add(eye(u + cx, v + cy + skew * s * u, depth), color))
                rings.append(ring)
            # Convex sclera closes inside the head so the lids stay connected
            # when seen edge-on, especially during the blink.
            if depth == 0:
                inset = []
                for k in rings[0]:
                    p = m.points[k].copy()
                    p.y += 0.115
                    inset.append(m.add(p, skin))
                rings.insert(0, inset)
            m.connect(rings, caps=True)

        h = [0.139, 0.133, 0.111, 0.149][i]
        skew = [0.06, 0.23, 0.08, -0.05][i]
        patch(0, 0, 0.156, h, 0.0, DARK, skew)
        patch(0, -0.005, 0.138, h - 0.016, 0.012, IVORY, skew)
        patch(-s * 0.018, -0.006, 0.082, h * 0.76, 0.023, iris, skew)
        patch(-s * 0.018, 0.003, 0.059, h * 0.627, 0.035, DARK, skew)
        patch(-s * 0.018 - 0.023, 0.04, 0.023, 0.026, 0.042, "ffffff", 0)
        if i in (0, 3):
            m.sweep(
                [eye(s * 0.11, 0.065, 0.022), eye(s * 0.147, 0.063, 0.026), eye(s * 0.193, 0.098, 0.017)],
                [0.016, 0.018, 0.002],
                DARK,
                6,
            )
        m.bone = "Brows"

        def brow(x, z, s=s):
            return (s * x * wide, -0.453 + 0.85 * x * x, z)

        up = [0.024, 0.077, 0.038, -0.015][i]
        tilt = 0.041 if (s == 1 and i == 0) or (s == -1 and i == 3) else 0.0
        m.sweep(
            [
                brow(0.071, 1.598 + tilt),
                brow(0.139, 1.627 + tilt),
                brow(0.262, 1.661 + up + tilt),
                brow(0.329, 1.659 + up + tilt),
                brow(0.38, 1.641 + up + tilt),
            ],
            [0.013, 0.036, 0.049 if i == 1 else 0.032, 0.024, 0.005],
            hair if i == 2 else BROW,
            7,
            1.56,
        )
        m.bone = "Head"
    # Lower nasal cartilage and a small upturned tip.
    b = [0.068, 0.102, 0.11, 0.062][i]
    m.loft(
        [
            (0, -0.469, 1.335, b * 0.35, 0.033),
            (0, -0.506, 1.359, b, 0.056),
            (0, -0.523, 1.396, b * 0.92, 0.069),
            (0, -0.486, 1.43, b * 0.68, 0.042),
            (0, -0.46, 1.477, b * 0.36, 0.022),
        ],
        [chin, chin, skin, skin, skin],
        10,
    )
    # Curved lip line, teeth and tongue. The opening widens during a cast.
    m.bone = "Smile"
    grin = [0.049, 0.026, 0.012, 0.088][i]
    width = [0.17, 0.189, 0.135, 0.16][i]
    for layer, (top, bot, color) in enumerate(
        [(0.0, 1.0, "4c1e33"), (0.098, 0.45, IVORY), (0.71, 0.945, "f76b6a")]
    ):
        if i == 2 and layer > 0:
            continue
        row = [[], []]
        for k in range(13):
            u = k / 6.0 - 1.0
            x = width * u
            edge = 1.0 - u * u
            z = 1.268 + 0.032 * u * u + [0.03, -0.021, 0.0, 0.015][i] * u
            for j, f in enumerate([top, bot]):
                depth = -0.459 + 0.85 * x * x - 0.004 * layer + 0.013 * f * edge
                row[j].append(
                    m.add(
                        (x, depth, z + (grin * 0.57 - f * (grin + 0.036)) * edge + (1 - 2 * f) * 0.003),
                        color,
                    )
                )
        m.connect(row[::-1], closed=False)
    m.bone = "Head"
    if i == 2:
        for s in [-1, 1]:
            m.sweep(
                [
                    (0, -0.489, 1.329),
                    (0.096 * s, -0.486, 1.315),
                    (0.201 * s, -0.454, 1.297),
                    (0.344 * s, -0.389, 1.343),
                ],
                [0.019, 0.062, 0.059, 0.006],
                ["d1beac", hair, light, IVORY],
                9,
                0.58,
            )
        m.sweep(
            [(0, -0.338, 1.18), (0, -0.383, 1.111), (0.046, -0.389, 1.002)],
            [0.113, 0.097, 0.009],
            [hair, light, "d8c8aa"],
            9,
            0.5,
        )
    # Continuous hair cap extends down the nape and temple, with a hairline
    # swept above the eyebrows. Locks have broad curved bevels.
    rows = []
    for k in range(8):
        f = k / 7
        ring = []
        for j in range(24):
            a = tau * j / 24
            end = 2.39 - 1.34 * min(1.0, max(0.0, (-sin(a) + 0.055) / 0.703)) ** 2
            angle = 0.075 + f * end
            x = 0.563 * wide * sin(angle) * cos(a)
            y = 0.054 + 0.53 * sin(angle) * sin(a)
            z = 1.516 + 0.53 * cos(angle)
            ring.append(m.add((x, y, z), [light, light, light, light, hair, hair, hair, hair][k]))
        rows.append(ring)
    m.connect(rows)
    if i == 0:
        for s in [-1, 1]:
            # Oversized swept double buns with a ribbon.
            m.sweep(
                [
                    (s * 0.28, 0.162, 1.834),
                    (s * 0.444, 0.167, 1.946),
                    (s * 0.58, 0.189, 2.087),
                    (s * 0.64, 0.222, 2.209),
                    (s * 0.64, 0.223, 2.267),
                ],
                [0.159, 0.256, 0.236, 0.147, 0.04],
                [hair, hair, light, light, "da9bef"],
                12,
                0.94,
            )
            m.sweep([(s * 0.395, 0.15, 1.9), (s * 0.431, 0.15, 1.95)], [0.269, 0.263], GOLD, 12)
            m.sweep(
                [
                    (s * 0.32, -0.326, 1.812),
                    (s * 0.421, -0.267, 1.648),
                    (s * 0.45, -0.254, 1.42),
                    (s * 0.378, -0.293, 1.21),
                ],
                [0.118, 0.11, 0.092, 0.006],
                [light, light, hair, hair],
                9,
                0.84,
            )
        m.sweep(
            [
                (0.384, -0.236, 1.806),
                (0.147, -0.338, 1.967),
                (-0.082, -0.42, 1.902),
                (-0.181, -0.456, 1.817),
                (-0.363, -0.398, 1.756),
            ],
            [0.097, 0.155, 0.155, 0.107, 0.003],
            [hair, light, light, light, hair],
            12,
            0.8,
        )
        m.sweep(
            [
                (0.298 + 0.099 * cos(a), -0.461, 1.84 + 0.101 * sin(a))
                for a in [1.89 + k * 0.495 for k in range(10)]
            ],
            [0.005, 0.019, 0.037, 0.045, 0.049, 0.049, 0.042, 0.029, 0.017, 0.003],
            GOLD,
            7,
        )
    elif i == 1:
        for s in (-1, 1):
            m.sweep(
                [(s * 0.46, -0.101, 1.66), (s * 0.52, -0.142, 1.779), (s * 0.571, -0.14, 1.93)],
                [0.135, 0.081, 0.016],
                ["b94920", GOLD, IVORY],
                9,
            )
        for j in [-1, 0, 1]:
            m.sweep(
                [
                    (j * 0.232, -0.322, 1.77),
                    (j * 0.21, -0.303, 1.946),
                    (j * 0.217, 0.032, 2.16 - abs(j) * 0.04),
                    (j * 0.198, 0.363, 2.195 - abs(j) * 0.081),
                    (j * 0.216, 0.502, 2.238 - abs(j) * 0.144),
                ],
                [0.105, 0.203, 0.179, 0.103, 0.006],
                ["991c2b", "e03326", "fe6631", "ff9c2e", GOLD],
                10,
            )
    elif i == 2:
        m.loft(
            [
                (0, 0.084, 1.849, 0.605, 0.61),
                (0, 0.084, 1.848, 0.807, 0.768),
                (0, 0.084, 1.898, 0.821, 0.769),
                (0, 0.084, 2.07, 0.481, 0.441),
                (0, 0.084, 2.226, 0.2, 0.18),
                (0, 0.084, 2.254, 0.062, 0.051),
            ],
            ["915130", "b5743a", "fab64a", "f3c566", "e8ad4c", IVORY],
            22,
        )
        m.loft(
            [
                (0, 0.084, 2.169, 0.324, 0.294),
                (0, 0.084, 2.251, 0.172, 0.148),
                (0, 0.084, 2.297, 0.07, 0.061),
            ],
            ["143c55", "237f91", GOLD],
            16,
        )
    else:
        for s in [-1, 1]:
            m.sweep(
                [
                    (s * 0.348, -0.233, 1.746),
                    (s * 0.418, -0.244, 1.58),
                    (s * 0.509, -0.213, 1.366),
                    (s * 0.623, -0.095, 1.32),
                ],
                [0.139, 0.147, 0.134, 0.026],
                [light, "138278", hair, light],
                10,
                0.7,
            )
            m.sweep(
                [
                    (0, 0.019, 1.977),
                    (s * 0.122, 0.023, 2.168),
                    (s * 0.287, 0.075, 2.235),
                    (s * 0.482, 0.09, 2.164),
                ],
                [0.047, 0.147, 0.108, 0.007],
                ["376c2c", "8bb831", "b4d332", "daea68"],
                8,
                0.5,
            )
        m.sweep(
            [(0.42, -0.23, 1.77), (0.188, -0.392, 1.912), (0.055, -0.468, 1.844), (-0.094, -0.475, 1.711)],
            [0.07, 0.144, 0.112, 0.004],
            [hair, light, light, hair],
            10,
        )
        blossom(m, (-0.383, -0.382, 1.807), 0.178, "ff5d63")
    m.bone = "Train"
    for s in [-1, 1]:
        m.sweep(
            [
                (0, 0.146, 1.159),
                (s * 0.123, 0.315, 1.11),
                (s * 0.18, 0.482, 0.935),
                (s * 0.31, 0.591, 1.03 + s * 0.114),
            ],
            [0.03, 0.111, 0.088, 0.021],
            [GOLD, "ea4d28", "2cc9c3", "fb6255"][i],
            7,
            0.28,
            (0, 0, 1),
        )


def prop(m, i, soft, blossom):
    # Props are authored in the gripping hand's space. The character's
    # forearm joint carries the handle and fingers through the entire gesture.
    m.bone = "Trinket"

    def handle(dx, y, z):
        return (-0.47 + dx, -0.08 + y, 0.625 + z)

    if i == 0:
        m.sweep(
            [handle(-0.11, 0, -0.143), handle(-0.1, 0, 0.07), handle(-0.225, 0.04, 0.242)],
            [0.033, 0.047, 0.039],
            ["762659", GOLD, GOLD],
            7,
        )
        pts = [
            handle(-0.22 + 0.166 * cos(a), 0.061, 0.399 + 0.166 * sin(a))
            for a in [1.82 + 0.48 * k for k in range(10)]
        ]
        m.sweep(
            pts,
            [0.009, 0.036, 0.049, 0.059, 0.062, 0.058, 0.051, 0.038, 0.02, 0.006],
            [IVORY, GOLD, GOLD, GOLD, GOLD, GOLD, GOLD, GOLD, IVORY, IVORY],
            8,
        )
        soft(m, handle(-0.189, 0.06, 0.431), (0.081, 0.079, 0.082), "ff79ca", 9, 5)
    elif i == 1:
        # Lacquered festival drum and padded mallet.
        m.sweep(
            [handle(0.025, 0, -0.139), handle(-0.075, 0, 0.123), handle(-0.157, 0, 0.478)],
            [0.041, 0.036, 0.048],
            "853633",
            8,
        )
        soft(m, handle(-0.157, 0, 0.478), (0.127, 0.102, 0.137), GOLD, 10, 5)
        m.bone = "Forearm+"
        m.sweep(
            [(0.423, y, 0.657) for y in [-0.444, -0.407, -0.326, -0.261, -0.14, 0.004, 0.051]],
            [0.17, 0.238, 0.255, 0.237, 0.247, 0.262, 0.198],
            [IVORY, IVORY, GOLD, "801e28", "ca3122", GOLD, GOLD],
            14,
        )
        soft(m, (0.423, -0.458, 0.657), (0.085, 0.028, 0.087), "f04720", 10, 4)
    elif i == 2:
        # Curved ceramic flask with a rope belt and a stopper.
        m.sweep(
            [handle(-0.05, 0, 0.053), handle(-0.172, 0, 0.28), handle(-0.264, 0, 0.192)],
            [0.042, 0.047, 0.041],
            "693422",
            7,
        )
        m.loft(
            [
                (*handle(-0.231, -0.071, z), w, w)
                for z, w in [
                    (-0.18, 0.095),
                    (-0.13, 0.169),
                    (-0.01, 0.202),
                    (0.11, 0.141),
                    (0.144, 0.074),
                    (0.194, 0.11),
                    (0.26, 0.07),
                    (0.315, 0.06),
                ]
            ],
            ["10426a", "1e849d", "73ead1", "fff2c0", GOLD, "45aead", "3e8085", "843e21"],
            12,
        )
    else:
        m.sweep(
            [handle(0.055, 0, -0.16), handle(-0.044, 0, 0.04), handle(-0.245, 0.034, 0.237)],
            [0.026, 0.037, 0.059],
            "225632",
            7,
        )
        for k in [-1, 0, 1]:
            m.sweep(
                [
                    handle(-0.194, 0, 0.202),
                    handle(-0.31 + k * 0.091, 0.014, 0.283 + k * 0.058),
                    handle(-0.372 + k * 0.138, 0.016, 0.375 + k * 0.14),
                    handle(-0.386 + k * 0.167, 0, 0.456 + k * 0.16),
                ],
                [0.034, 0.11, 0.089, 0.006],
                ["184936", "51ae34", "a1d838", "edff97"],
                7,
                0.34,
            )
        blossom(m, handle(-0.186, -0.066, 0.224), 0.094, "ff7669")
    for s in [-1, 1]:
        m.bone = "Forearm" + ("+" if s > 0 else "-")
        for k in range(3):
            m.sweep(
                [
                    (s * 0.548, -0.079, 0.557 + 0.048 * k),
                    (s * 0.532, -0.166, 0.548 + 0.048 * k),
                    (s * 0.455, -0.187, 0.553 + 0.048 * k),
                ],
                [0.038, 0.036, 0.024],
                ["382135", "523347", "342032"],
                6,
            )
    m.bone = "Chest"
    if i == 1:
        for s in [-1, 1]:
            m.loft(
                [
                    (s * 0.318, -0.007, 0.936, 0.191, 0.199),
                    (s * 0.32, -0.007, 0.986, 0.21, 0.21),
                    (s * 0.305, 0, 1.088, 0.176, 0.169),
                    (s * 0.295, 0.003, 1.144, 0.085, 0.124),
                ],
                ["703239", GOLD, "cf4722", "f76934"],
                9,
            )
    elif i == 2:
        for s in [-1, 1]:
            m.sweep(
                [(s * 0.25, -0.09, 1.027), (s * 0.17, -0.254, 0.914), (-s * 0.06, -0.27, 0.794)],
                [0.074, 0.062, 0.04],
                IVORY,
                7,
                0.55,
            )
    elif i == 3:
        for j in range(9):
            a = j * tau / 9
            m.sweep(
                [
                    (cos(a) * 0.23, sin(a) * 0.21, 0.688),
                    (cos(a) * 0.28, sin(a) * 0.247, 0.56),
                    (cos(a) * 0.398, sin(a) * 0.326, 0.384),
                ],
                [0.064, 0.12, 0.003],
                ["316737", "72b935", "bdde69"],
                7,
                0.56,
            )


def joints(rig):
    prop = rig.data.edit_bones.new("Trinket")
    prop.head = (-0.47, -0.08, 0.625)
    prop.tail = (-0.47, -0.08, 0.85)
    prop.parent = rig.data.edit_bones["Forearm-"]
    for name, h in [("Eyes", 1.486), ("Smile", 1.265), ("Brows", 1.65)]:
        bone = rig.data.edit_bones.new(name)
        bone.head = (0, -0.48, h)
        bone.tail = (0, -0.48, h + 0.06)
        bone.parent = rig.data.edit_bones["Head"]


def motion(rig, i):
    # Add separate gesture tracks on top of the base walk. Brows lift,
    # eyelids blink and mouths open during the active part of each cast.
    scene = bpy.context.scene

    def animate(name, rx=0.0, ry=0.0, rz=0.0, jump=0.0, scale=1.0):
        b = rig.pose.bones[name]
        q = b.bone.matrix_local.to_quaternion()
        delta = (
            Quaternion((0, 0, 1), radians(rz))
            @ Quaternion((0, 1, 0), radians(ry))
            @ Quaternion((1, 0, 0), radians(rx))
        )
        b.rotation_quaternion = q.inverted() @ delta @ q
        b.location = q.inverted() @ V((0, 0, jump))
        b.scale = (1.0, scale, 1.0)
        for attr in ["rotation_quaternion", "location", "scale"]:
            b.keyframe_insert(attr)

    for frame in range(1, 62):
        scene.frame_set(frame)
        walk = 32 <= frame <= 48
        swing = sin(tau * (frame - 32) / 16) if walk else 0
        idle = sin(tau * (frame - 1) / 30 + i * 0.83)
        anticipation = sin(tau * 0.5 * (frame - 49) / 4) if 49 <= frame <= 53 else 0
        cast = sin(tau * 0.5 * (frame - 53) / 8) if frame >= 53 else 0
        blink = max(0.0, 1.0 - abs(frame - (14 + i * 3)) * 0.69)
        animate("Eyes", scale=1.0 - 0.92 * blink - 0.13 * anticipation)
        animate("Smile", scale=1.0 + cast * 1.29 + 0.06 * idle)
        animate("Brows", jump=0.008 * idle + 0.053 * cast - 0.016 * anticipation)
        animate(
            "Trinket",
            rx=28 + cast * [66, 35, 83, 56][i] + anticipation * 9,
            ry=cast * [-14, 90, 4, -16][i],
            rz=cast * [1, 22, -8, -17][i],
        )
        animate(
            "Head",
            rx=-10 - 7 * walk + [8, 14, -12, 4][i] * cast,
            ry=idle * [4.0, 1.0, -3.0, 6.0][i],
            rz=-9 + idle * 4 + cast * [21, 19, -14, -22][i],
        )
        animate(
            "Chest",
            rx=3 + 9 * walk + anticipation * 8 + cast * [-5, 14, -6, -7][i],
            rz=11 + idle * 3 + anticipation * 21 + cast * [-34, -14, 22, 44][i] - 5 * swing,
        )
        animate(
            "Pelvis",
            rz=-5 + 4 * swing,
            jump=0.043 * abs(swing)
            + 0.011 * idle
            - 0.014
            + cast * [0.075, 0.018, 0.012, 0.15][i]
            - 0.042 * anticipation,
        )
        for s in [-1, 1]:
            suffix = "+" if s > 0 else "-"
            # Moon flourish, drum strike, lifting the flask, and fan dance.
            raise_arm = [-42, -34, -54, -35][i] if s == -1 else [-13, -15, -31, -58][i]
            spread = [20, 2, 6, 30][i]
            animate(
                "Arm" + suffix,
                rx=-8 + idle * (4 + i) - s * swing * 23 + cast * raise_arm + anticipation * 19,
                ry=s * (8 + spread * cast),
                rz=s * 8 + cast * [-6, 48, 7, 10][i],
            )
            animate(
                "Forearm" + suffix,
                rx=-24 + idle * 4 - 11 * walk + cast * [-13, 15, -28, 11][i],
                rz=-s * (7 + 4 * idle),
            )
        if i == 1:
            # Bring the padded tip to the moving drumhead on the downbeat.
            bpy.context.view_layer.update()
            part = rig.pose.bones["Trinket"]
            hand = rig.pose.bones["Forearm+"]
            at = hand.matrix @ hand.bone.matrix_local.inverted() @ V((0.423, -0.48, 0.657))
            direction = (at - part.head).normalized()
            tip = part.matrix @ part.bone.matrix_local.inverted() @ V((-0.627, -0.08, 1.103))
            correction = (tip - part.head).rotation_difference(direction)
            local = part.matrix.to_quaternion()
            delta = Quaternion().slerp(correction, cast * cast)
            part.rotation_quaternion = part.rotation_quaternion @ local.inverted() @ delta @ local
            part.keyframe_insert("rotation_quaternion")
    scene.frame_set(1)
