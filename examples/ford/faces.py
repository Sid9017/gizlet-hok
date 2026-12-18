"""Curved facial panels, expressive eyelids and sculpted hairstyles for Moonford."""

from math import cos, sin, sqrt, tau
from typing import NamedTuple

from actors import BONE, INK

# Cheek and jaw profiles are independent of the hairline.
CHIN = [0.39, 0.80, 0.60, 0.29, 0.87, 0.46, 0.56, 0.27, 0.45, 0.47]
CHEEK = [0.90, 1.0, 1.0, 0.88, 0.98, 0.94, 0.89, 0.96, 0.91, 0.94]
WARM = ["7f3528", "682426", "974428", "22534d", "30384f", "ba4931", "1c1b3c", "541934", "251a41", "982744"]
PITCH = "19132d"


# A single profile defines both eyes in head coordinates. Horizontal and
# vertical measurements use the corresponding head radius, except for the
# iris, which is circular in world units and may be occluded by the lids.
class Eye(NamedTuple):
    center: float
    level: float
    width: float
    upper: float
    lower: float
    iris: float
    hue: str
    glint: str
    squareness: float = 2.0
    white: str = "fff7e8"


EYES = {
    "lilac": Eye(0.434, 0.030, 0.268, 0.064, 0.152, 0.157, "65379f", "ce8aff", 2.25),
    "ember": Eye(0.454, 0.054, 0.251, 0.073, 0.123, 0.126, "9c4314", "ffa922", 3.65),
    "tide": Eye(0.481, -0.010, 0.216, 0.050, 0.096, 0.086, "164a68", "64dbe7", 2.50),
    "fern": Eye(0.435, 0.030, 0.278, 0.105, 0.141, 0.146, "116749", "beee2a", 2.0, "ffe497"),
    "swift": Eye(0.429, 0.044, 0.256, 0.170, 0.128, 0.161, "843922", "ffad3e"),
    "wick": Eye(0.353, -0.038, 0.205, 0.038, 0.185, 0, "ffab15", "fff39a", 3.20),
    "silk": Eye(0.441, 0.040, 0.261, 0.043, 0.133, 0.140, "185668", "42e7cb", 2.25),
    "ink": Eye(0.446, 0.028, 0.303, 0.090, 0.166, 0.151, "427b20", "bcff37", 2.65, "ecff9d"),
}


class Mask:
    """Lay thin ink meshes along the actual head cross sections, not camera sprites."""

    def __init__(self, m):
        self.m = m
        self.w, self.d, self.h = m.head
        self.z = m.z
        self.e = 0.46 if m.i in (1, 4) else 0.61
        self.rows = [
            (-0.974, CHIN[m.i] * 0.68, 0.39),
            (-0.894, CHIN[m.i], 0.657),
            (-0.615, CHEEK[m.i] * 0.94, 0.887),
            (-0.312, CHEEK[m.i], 0.971),
            (0.0, 1, 1),
            (0.38, 1, 0.953),
            (0.71, 0.847, 0.813),
            (0.945, 0.47, 0.466),
            (0.996, 0.094, 0.139),
        ]
        m.rings(
            [(0, 0, self.z + v * self.h, self.w * w, self.d * d) for v, w, d in self.rows],
            m.skin_tone,
            self.e,
            32,
        )

    def at(self, u, v, bias):
        for (z, a, b), (z1, a1, b1) in zip(self.rows, self.rows[1:]):
            if v <= z1:
                break
        t = min(1, max(0, (v - z) / (z1 - z)))
        w = a + (a1 - a) * t
        d = b + (b1 - b) * t
        return (
            self.w * u,
            -self.d * d * max(0.002, 1 - abs(u / w) ** (2 / self.e)) ** (self.e / 2) - bias,
            self.z + self.h * v,
        )

    def strip(self, color, bias, points):
        # Keep vertical sections at the socket edges so eyelids can blink cleanly.
        m = self.m
        rows = []
        for x, bot, top in points:
            col = []
            for j in range(4):
                m.permanent.add(len(m.points))
                m.panels.add(len(m.points))
                col.append(m.add(self.at(x, bot + max(0.002, top - bot) * j / 3, bias), color))
            rows.append(col)
        m.connect(rows, closed=False)
        if points[-1][0] > points[0][0]:
            for j in range(len(m.faces) - 3 * (len(points) - 1), len(m.faces)):
                m.faces[j] = m.faces[j][::-1]

    def dot(self, x, z, r, h, c, bias):
        rows = []
        for j in range(17):
            t = j / 8 - 1
            y = h * sqrt(max(0.0001, 1 - t * t))
            rows.append((x + r * t, z - y, z + y))
        self.strip(c, bias, rows)

    def eyes(self):
        """Build paired graphic eyes. Expressions live in the brows and lid cuts."""
        m = self.m
        if m.name == "slate":
            m.block((0, -0.382, self.z), (0.43, 0.059, 0.118), "172535", 0.075)
            m.joint("Eyes", (0, -0.45, self.z), "Head")
            for side in (-1, 1):
                x = side * 0.175
                m.fixed(m.block, (x, -0.445, self.z), (0.102, 0.014, 0.055), "00b4bb", 0.027)
                m.fixed(m.block, (x, -0.462, self.z), (0.068, 0.006, 0.039), "91ffec", 0.017)
            return
        if m.name == "koi":
            # A broad laugh pushes both cheeks up into the lower eyelids.
            m.joint("Eyes", (0, -self.d, self.z + 0.052 * self.h), "Head")
            for side in (-1, 1):
                crescent = []
                for j in range(25):
                    t = j / 12 - 1
                    arch = 0.156 * (1 - t * t)
                    crescent.append(
                        (side * 0.425 + 0.251 * t, arch * 0.69 - 0.034, arch + 0.046 * (1 - t * t) - 0.023)
                    )
                self.strip(PITCH, 0.016, crescent)
            return
        style = EYES[m.name]
        m.joint("Eyes", (0, -self.d, self.z + self.h * style.level), "Head")
        for side in (-1, 1):
            self.eye(side, style)

    def eye(self, side, style):
        # The upper and lower lids share a level centre line. Softer lids
        # form an almond, flatter lids form the low, squared fighter gaze.
        cx, cy = side * style.center, style.level
        aspect = self.w / self.h

        def bounds(t):
            cap = sqrt(max(0.0, 1 - abs(t) ** style.squareness))
            if self.m.name in ("ink", "fern"):
                cap = cap**1.66
            lower, upper = -style.lower * cap, style.upper * cap
            if self.m.name == "swift":
                # Smiling cheek rises into the base of the iris.
                lower += 0.075 * (1 - t * t) ** 2
            return cy + lower, cy + upper

        def lid(width, top, bottom, ink, bias):
            pts = []
            for j in range(33):
                t = sin((j / 32 - 0.5) * tau / 2)
                a, b = bounds(t)
                taper = sqrt(max(0.001, 1 - t * t))
                pts.append((cx + width * t, a - bottom * taper, b + top * taper))
            self.strip(ink, bias, pts)

        lid(style.width + 0.031, 0.058, 0.024, PITCH, 0.010)
        if self.m.name in ("silk", "lilac"):
            # A short lash outside the socket preserves a level iris.
            outer = cx + side * style.width
            self.strip(
                PITCH,
                0.013,
                [
                    (outer - side * 0.113, cy + style.upper * 0.94, cy + style.upper + 0.046),
                    (outer, cy - 0.012, cy + 0.077),
                    (outer + side * 0.106, cy + 0.103, cy + 0.111),
                ],
            )
        if self.m.name == "wick":
            # A pair of kiln-yellow lamps inside the dark hood.
            lid(style.width, 0, 0, style.hue, 0.014)
            lid(style.width * 0.76, -0.02, -0.033, style.glint, 0.017)
            return
        lid(style.width, 0, 0, style.white, 0.014)

        def disk(radius, lift, color, depth, dx=0):
            points = []
            for j in range(29):
                t = sin((j / 28 - 0.5) * tau / 2)
                x = dx + radius * t
                r = radius * aspect * sqrt(max(0, 1 - t * t))
                lo, hi = bounds(x / style.width)
                lo = max(lo, cy + lift - r)
                hi = min(hi, cy + lift + r)
                if hi >= lo:
                    points.append((cx + x, lo, hi))
            if len(points) > 1:
                self.strip(color, depth, points)

        # A round pupil inside a two-tone iris, with one catchlight in
        # the same screen quadrant on both sides. Never shear the pupil.
        r = style.iris
        disk(r, 0, PITCH, 0.017)
        disk(r * 0.87, 0, style.hue, 0.020)
        disk(r * 0.66, -r * aspect * 0.202, style.glint, 0.023)
        disk(r * 0.615, 0, "141327", 0.026)
        disk(r * 0.184, min(style.upper * 0.39, r * aspect * 0.28), "fffef3", 0.029, -r * 0.28)

    def brow(self, s, points, color=PITCH):
        self.strip(color, 0.044, [(x * s, z, z + w) for x, z, w in points])

    def mouth(self, kind):
        if kind == 0:
            self.strip(
                "5d202a",
                0.021,
                [
                    (-0.283, -0.466, -0.453),
                    (-0.123, -0.514, -0.454),
                    (0.028, -0.531, -0.461),
                    (0.149, -0.509, -0.447),
                    (0.372, -0.371, -0.368),
                ],
            )
            self.strip(
                "ef7856", 0.024, [(-0.114, -0.516, -0.504), (0.04, -0.552, -0.51), (0.17, -0.499, -0.483)]
            )
        if kind == 1:
            self.strip(
                "461831",
                0.020,
                [
                    (-0.647, -0.611, -0.579),
                    (-0.533, -0.523, -0.30),
                    (-0.33, -0.474, -0.255),
                    (0.09, -0.543, -0.295),
                    (0.4, -0.524, -0.284),
                    (0.568, -0.576, -0.35),
                    (0.616, -0.603, -0.56),
                ],
            )
            self.strip(
                BONE,
                0.025,
                [
                    (-0.563, -0.462, -0.402),
                    (-0.462, -0.431, -0.319),
                    (-0.247, -0.428, -0.307),
                    (0.107, -0.482, -0.352),
                    (0.452, -0.453, -0.344),
                    (0.544, -0.529, -0.41),
                ],
            )
            self.strip(
                WARM[1], 0.027, [(-0.27, -0.435, -0.433), (-0.242, -0.428, -0.347), (-0.22, -0.43, -0.422)]
            )
            self.strip(
                "852637", 0.019, [(-0.49, -0.682, -0.673), (0.0, -0.70, -0.63), (0.42, -0.647, -0.643)]
            )
        if kind == 3:
            self.strip(
                "10243a",
                0.022,
                [
                    (-0.313, -0.572, -0.56),
                    (-0.163, -0.541, -0.458),
                    (0.067, -0.521, -0.433),
                    (0.225, -0.544, -0.48),
                    (0.279, -0.577, -0.569),
                ],
            )
        if kind == 5:
            self.strip(
                "5e1b32",
                0.024,
                [
                    (-0.473, -0.351, -0.331),
                    (-0.235, -0.604, -0.419),
                    (-0.019, -0.692, -0.40),
                    (0.245, -0.61, -0.302),
                    (0.469, -0.199, -0.188),
                ],
            )
            self.strip(
                BONE,
                0.031,
                [
                    (-0.366, -0.444, -0.414),
                    (-0.178, -0.556, -0.476),
                    (0.074, -0.531, -0.423),
                    (0.25, -0.436, -0.349),
                    (0.365, -0.298, -0.284),
                ],
            )
        if kind == 7:
            self.strip(
                "581933",
                0.022,
                [
                    (-0.339, -0.45, -0.445),
                    (-0.079, -0.502, -0.41),
                    (0.036, -0.49, -0.452),
                    (0.116, -0.474, -0.418),
                    (0.31, -0.483, -0.47),
                ],
            )
            self.strip(
                "fd6b70",
                0.024,
                [
                    (-0.2, -0.49, -0.471),
                    (0.02, -0.571, -0.49),
                    (0.145, -0.509, -0.481),
                    (0.27, -0.483, -0.474),
                ],
            )
        if kind == 8:
            self.strip(
                "120d2c",
                0.031,
                [
                    (-0.434, -0.303, -0.297),
                    (-0.224, -0.528, -0.382),
                    (0.0, -0.416, -0.308),
                    (0.169, -0.51, -0.411),
                    (0.409, -0.348, -0.346),
                ],
            )
            self.strip(
                BONE, 0.04, [(0.117, -0.475, -0.466), (0.204, -0.637, -0.467), (0.296, -0.391, -0.387)]
            )
        if kind == 9:
            self.strip(
                "53142b",
                0.021,
                [
                    (-0.536, -0.304, -0.297),
                    (-0.296, -0.678, -0.33),
                    (-0.064, -0.791, -0.344),
                    (0.245, -0.69, -0.292),
                    (0.492, -0.316, -0.19),
                ],
            )
            self.strip(
                BONE,
                0.029,
                [
                    (-0.453, -0.389, -0.346),
                    (-0.204, -0.46, -0.379),
                    (0.127, -0.467, -0.367),
                    (0.375, -0.328, -0.281),
                    (0.445, -0.25, -0.246),
                ],
            )
            self.strip(
                "ff6962",
                0.032,
                [
                    (-0.286, -0.593, -0.59),
                    (-0.046, -0.733, -0.56),
                    (0.105, -0.673, -0.586),
                    (0.225, -0.635, -0.61),
                ],
            )


def portrait(m):
    i = m.i
    z = m.z
    w, d, h = m.head
    main = m.skin_tone
    m.joint("Head", (0, 0.014, z - h * 0.82), "Chest")
    f = Mask(m)
    if i not in (4, 6, 8):
        for s in (-1, 1):
            if i == 3:
                m.curve(
                    [
                        (s * w * 0.8, 0.02, z - 0.053),
                        (s * w * 1.12, 0.022, z + 0.012),
                        (s * 0.586, 0.109, z + 0.256),
                    ],
                    [0.087, 0.092, 0.004],
                    main,
                    0.632,
                )
                m.curve(
                    [
                        (s * w * 0.88, -0.051, z - 0.034),
                        (s * 0.411, -0.044, z + 0.038),
                        (s * 0.525, 0.028, z + 0.177),
                    ],
                    [0.023, 0.035, 0.002],
                    WARM[i],
                    0.421,
                )
            elif i == 9:
                for j in range(3):
                    m.curve(
                        [
                            (s * 0.308, 0.0, z),
                            (s * 0.429, 0.02, z - 0.062 + j * 0.072),
                            (s * (0.439 + 0.051 * j), 0.054, z - 0.112 + j * 0.147),
                        ],
                        [0.032, 0.056, 0.003],
                        [m.hair, m.light, m.accent][j],
                        0.58,
                    )
            else:
                m.ball((s * w * 0.966, 0.0, z - 0.067), (0.083, 0.079, 0.116), main, angle=s * 19)
                m.ball((s * w, -0.068, z - 0.052), (0.043, 0.023, 0.062), WARM[i], angle=s * 21)
        a, b, c = [
            (0.057, 0.055, 0.061),
            (0.116, 0.085, 0.064),
            (0.121, 0.111, 0.091),
            (0.044, 0.043, 0.059),
            (0, 0, 0),
            (0.054, 0.054, 0.046),
            (0, 0, 0),
            (0.06, 0.061, 0.063),
            (0, 0, 0),
            (0.049, 0.052, 0.044),
        ][i]
        m.ball((0, -d + 0.002, z - 0.196 * h), (a, b, c), main, 10, 6, 0.70)
    if i == 5:
        for s in (-1, 1):
            for x, v in [(0.488, -0.213), (0.591, -0.165), (0.654, -0.252)]:
                f.dot(x * s, v, 0.022, 0.022, "a54b32", 0.022)
    if i == 7:
        f.dot(0.522, -0.201, 0.033, 0.034, INK, 0.017)
    if i == 8:
        for s in (-1, 1):
            f.dot(s * 0.172, -0.331, 0.222, 0.165, "9582ad", 0.017)
        f.strip(
            "e4729a",
            0.042,
            [
                (-0.126, -0.208, -0.179),
                (-0.022, -0.32, -0.151),
                (0.038, -0.319, -0.157),
                (0.123, -0.204, -0.184),
            ],
        )
    f.eyes()
    m.joint("Brows", (0, -d, z + 0.118), "Head")
    for s in [-1, 1]:
        if i == 0:
            f.brow(
                s,
                [
                    (0.117, 0.211, 0.081),
                    (0.453, 0.362 + 0.065 * s, 0.091),
                    (0.664, 0.373 + 0.076 * s, 0.054),
                    (0.789, 0.323, 0.004),
                ],
                m.hair,
            )
        if i == 1:
            f.brow(
                s,
                [(0.047, 0.131, 0.194), (0.168, 0.123, 0.217), (0.674, 0.293, 0.172), (0.894, 0.543, 0.004)],
            )
        if i == 2:
            m.curve(
                [
                    (s * 0.043, -0.39, z + 0.064),
                    (s * 0.143, -0.411, z + 0.102),
                    (s * 0.26, -0.392, z + 0.079),
                    (s * 0.392, -0.325, z + 0.128),
                ],
                [0.04, 0.061, 0.038, 0.004],
                BONE,
                0.48,
            )
        if i == 3:
            f.brow(
                s,
                [(0.063, 0.17, 0.037), (0.278, 0.194, 0.151), (0.644, 0.374, 0.081), (0.874, 0.672, 0.003)],
                m.hair,
            )
        if i == 4:
            m.slab(
                [
                    (s * 0.038, z + 0.064),
                    (s * 0.431, z + 0.107),
                    (s * 0.465, z + 0.258),
                    (s * 0.044, z + 0.24),
                ],
                -0.389,
                0.082,
                "829698",
                0.02,
            )
        if i == 5:
            f.brow(
                s,
                [
                    (0.101, 0.322, 0.02),
                    (0.306, 0.382 - 0.052 * s, 0.151),
                    (0.595, 0.421 - 0.052 * s, 0.088),
                    (0.81, 0.328 - 0.046 * s, 0.001),
                ],
                m.hair,
            )
        if i == 7:
            f.brow(
                s,
                [
                    (0.137, 0.241, 0.044),
                    (0.35, 0.305 + 0.042 * s, 0.061),
                    (0.552, 0.326 + 0.054 * s, 0.047),
                    (0.742, 0.301, 0.004),
                ],
                "fdd0c7",
            )
        if i == 8:
            f.brow(
                s, [(0.115, 0.173, 0.038), (0.397, 0.274 + 0.026 * s, 0.103), (0.819, 0.511, 0.003)], "8467ce"
            )
        if i == 9:
            f.brow(
                s,
                [(0.092, 0.261, 0.106), (0.251, 0.277, 0.17), (0.625, 0.495, 0.07), (0.778, 0.59, 0.005)],
                "7b142b",
            )
    m.joint("Jaw", (0, -d, z - 0.46 * h), "Head")
    f.mouth(i)
    m.bone = "Head"
    hair(m)


def hair(m):
    i, z = m.i, m.z
    w, d, h = m.head
    base, top = m.hair, m.light

    def curl(points, widths, c, flat=0.75):
        m.curve([(x, y, z + v) for x, y, v in points], widths, c, flat, 12)

    def blob(x, y, v, a, b, c, dye, angle=0, shape=0.9):
        m.ball((x, y, z + v), (a, b, c), dye, 16, 10, shape, angle)

    if i not in (4, 6):
        blob(0, 0.087, 0.122, w * 1.081, d * 1.088, h * 0.928, base)
    if i == 0:
        blob(-0.029, 0.062, 0.015, 0.386, 0.356, 0.407, base)
        curl(
            [
                (0.04, 0.144, 0.279),
                (0.383, 0.145, 0.346),
                (0.691, 0.125, 0.242),
                (0.755, 0.166, 0.028),
                (0.624, 0.199, -0.137),
            ],
            [0.134, 0.185, 0.149, 0.071, 0.004],
            "7942ce",
        )
        curl(
            [
                (0.335, 0.047, 0.189),
                (0.266, -0.229, 0.328),
                (-0.055, -0.325, 0.342),
                (-0.359, -0.265, 0.156),
                (-0.448, -0.23, -0.047),
            ],
            [0.106, 0.158, 0.161, 0.115, 0.004],
            "7132bc",
        )
        curl(
            [
                (0.177, -0.351, 0.405),
                (-0.045, -0.451, 0.365),
                (-0.236, -0.391, 0.257),
                (-0.374, -0.344, 0.115),
            ],
            [0.006, 0.061, 0.056, 0.002],
            top,
        )
        curl(
            [
                (-0.274, -0.175, 0.218),
                (-0.352, -0.221, 0.081),
                (-0.33, -0.24, -0.137),
                (-0.246, -0.231, -0.295),
            ],
            [0.062, 0.079, 0.062, 0.002],
            base,
        )
        curl(
            [(0.28, -0.048, 0.219), (0.351, -0.156, 0.079), (0.375, -0.142, -0.112), (0.279, -0.201, -0.187)],
            [0.075, 0.079, 0.038, 0.002],
            base,
        )
    if i == 1:
        for s in (-1, 1):
            blob(s * 0.353, 0.027, 0.154, 0.135, 0.285, 0.178, base, s * 9)
            curl(
                [(s * 0.411, -0.168, 0.168), (s * 0.436, -0.161, 0.035), (s * 0.431, -0.163, -0.12)],
                [0.096, 0.077, 0.038],
                base,
            )
        for j in [-1, 0, 1]:
            x = 0.141 * j
            curl(
                [
                    (x, 0.181, 0.246),
                    (x, -0.152, 0.32),
                    (x + 0.041, -0.192, 0.477 - 0.1 * abs(j)),
                    (x + 0.167, -0.092, 0.709 - 0.113 * abs(j)),
                ],
                [0.124, 0.164, 0.133, 0.01],
                top if j == 0 else "d72a18",
                1.21,
            )
        curl(
            [
                (-0.159, -0.318, 0.257),
                (-0.093, -0.382, 0.351),
                (0.046, -0.331, 0.483),
                (0.058, -0.269, 0.566),
            ],
            [0.006, 0.066, 0.061, 0.003],
            "ffa019",
            0.51,
        )
        blob(0, -0.125, -0.324, 0.223, 0.143, 0.093, base, 0, 0.63)
    if i == 2:
        # Ferryman's rain hat and a forked, swept moustache.
        m.rings(
            [
                (0, 0, z + 0.169, 0.689, 0.647),
                (0, 0, z + 0.212, 0.696, 0.655),
                (0, 0, z + 0.315, 0.51, 0.48),
                (0, 0, z + 0.515, 0.146, 0.151),
                (0, 0, z + 0.535, 0.063, 0.075),
            ],
            ["8e4831", "ffb622", "ffcf45", "de8320", "904829"],
            1,
            24,
        )
        blob(0, -0.292, -0.227, 0.325, 0.144, 0.158, base)
        for s in (-1, 1):
            curl(
                [
                    (s * 0.017, -0.412, -0.111),
                    (s * 0.147, -0.453, -0.143),
                    (s * 0.324, -0.398, -0.159),
                    (s * 0.479, -0.317, -0.031),
                ],
                [0.04, 0.085, 0.061, 0.005],
                top,
            )
        curl(
            [(0, -0.299, -0.237), (0, -0.317, -0.347), (0.096, -0.28, -0.521)],
            [0.18, 0.137, 0.005],
            base,
            0.652,
        )
    if i == 3:
        for j in range(5):
            a = j - 2
            curl(
                [
                    (a * 0.092, 0.032, 0.167),
                    (a * 0.129, -0.044, 0.327),
                    (a * 0.176 + 0.085, 0.011, 0.511 - 0.064 * abs(a)),
                    (a * 0.235 + 0.202, 0.068, 0.711 - 0.137 * abs(a)),
                ],
                [0.123, 0.137, 0.103, 0.004],
                [base, "1a9f72", top, "17845e", base][j],
            )
        curl(
            [(0.216, -0.216, 0.231), (0.05, -0.314, 0.3), (-0.136, -0.323, 0.263), (-0.296, -0.346, 0.133)],
            [0.068, 0.119, 0.076, 0.003],
            "008463",
        )
        curl(
            [(0.138, -0.405, 0.29), (-0.048, -0.425, 0.251), (-0.125, -0.385, 0.203)],
            [0.005, 0.042, 0.003],
            m.accent,
        )
    if i == 4:
        m.block((0, 0.01, z + 0.25), (0.473, 0.376, 0.156), "617c86", 0.087)
        m.block((0, -0.26, z - 0.211), (0.32, 0.156, 0.109), "526577", 0.072)
        m.block((0, -0.411, z - 0.171), (0.131, 0.012, 0.018), m.dark, 0.011)
        for s in (-1, 1):
            m.block((s * 0.42, -0.01, z - 0.057), (0.097, 0.365, 0.236), "506471", 0.071)
    if i == 5:
        curl(
            [
                (0.051, 0.098, 0.329),
                (0.287, 0.134, 0.537),
                (0.547, 0.173, 0.518),
                (0.739, 0.19, 0.376),
                (0.79, 0.194, 0.149),
            ],
            [0.071, 0.193, 0.193, 0.125, 0.008],
            top,
        )
        curl([(0.304, 0.18, 0.45), (0.449, 0.241, 0.296), (0.581, 0.248, 0.078)], [0.143, 0.106, 0.003], base)
        curl(
            [
                (-0.313, -0.162, 0.168),
                (-0.193, -0.286, 0.303),
                (0.119, -0.309, 0.329),
                (0.403, -0.196, 0.173),
            ],
            [0.067, 0.177, 0.138, 0.006],
            top,
        )
        curl(
            [(-0.274, -0.19, 0.234), (-0.377, -0.166, 0.077), (-0.328, -0.187, -0.121)],
            [0.081, 0.072, 0.002],
            base,
        )
        curl(
            [(-0.223, -0.397, 0.33), (-0.054, -0.464, 0.347), (0.053, -0.436, 0.343)],
            [0.011, 0.041, 0.002],
            "ffa22d",
        )
    if i == 6:
        blob(0, 0.14, 0.003, 0.494, 0.394, 0.506, base)
        m.curve(
            [(0.458 * cos(tau * j / 24), -0.254, z + 0.464 * sin(tau * j / 24)) for j in range(25)],
            [0.093] * 25,
            m.cloth,
            0.97,
            10,
            1,
        )
        curl(
            [(-0.482, -0.177, 0.226), (-0.195, -0.21, 0.394), (0.164, -0.194, 0.422), (0.493, -0.114, 0.212)],
            [0.088, 0.123, 0.152, 0.073],
            "443783",
        )
        for s in (-1, 1):
            curl(
                [
                    (s * 0.118, -0.089, 0.403),
                    (s * 0.182, -0.099, 0.619),
                    (s * 0.33, -0.152, 0.691 + s * 0.048),
                ],
                [0.037, 0.026, 0.031],
                m.dark,
            )
            m.fixed(m.ball, (s * 0.33, -0.152, z + 0.691 + s * 0.048), (0.064, 0.062, 0.067), "ffe335")
        blob(0, -0.235, -0.331, 0.421, 0.151, 0.139, m.light, 0, 0.72)
    if i == 7:
        blob(0.243, 0.196, 0.115, 0.316, 0.269, 0.355, base)
        curl(
            [
                (0.344, -0.124, 0.066),
                (0.24, -0.194, 0.282),
                (-0.064, -0.305, 0.32),
                (-0.261, -0.29, 0.215),
                (-0.413, -0.18, 0.042),
            ],
            [0.098, 0.141, 0.139, 0.097, 0.007],
            top,
        )
        curl(
            [
                (-0.315, -0.126, 0.19),
                (-0.344, -0.172, 0.018),
                (-0.308, -0.205, -0.184),
                (-0.348, -0.22, -0.325),
            ],
            [0.076, 0.061, 0.037, 0.002],
            base,
        )
        curl(
            [
                (0.237, 0.087, 0.181),
                (0.487, 0.181, 0.114),
                (0.541, 0.206, -0.139),
                (0.437, 0.176, -0.335),
                (0.287, 0.142, -0.527),
            ],
            [0.106, 0.164, 0.17, 0.118, 0.001],
            top,
        )
    if i == 8:
        for s in (-1, 1):
            m.slab(
                [(s * 0.112, z + 0.229), (s * 0.46, z + 0.641), (s * 0.435, z + 0.134)],
                -0.019,
                0.147,
                base,
                0.045,
            )
            m.slab(
                [(s * 0.199, z + 0.244), (s * 0.431, z + 0.541), (s * 0.384, z + 0.23)],
                -0.173,
                0.016,
                "cc5488",
            )
            for j in range(2):
                curl(
                    [
                        (s * 0.329, -0.021, 0.08 - j * 0.103),
                        (s * 0.421, -0.049, -0.008 - j * 0.083),
                        (s * (0.592 - 0.064 * j), -0.034, -0.029 - 0.142 * j),
                    ],
                    [0.091, 0.101, 0.004],
                    m.skin_tone,
                )
        curl(
            [(-0.155, -0.178, 0.215), (0.0, -0.268, 0.282), (0.216, -0.179, 0.409)],
            [0.094, 0.11, 0.004],
            "674799",
        )
    if i == 9:
        for j in range(3):
            curl(
                [
                    (0.09, 0.084, 0.176 - j * 0.109),
                    (0.365, 0.109, 0.394 - j * 0.186),
                    (0.569, 0.137, 0.407 - j * 0.181),
                    (0.727 - 0.055 * j, 0.167, 0.584 - j * 0.341),
                ],
                [0.116, 0.189, 0.13, 0.004],
                [m.light, "e22632", base][j],
            )
        curl(
            [
                (-0.382, -0.112, 0.077),
                (-0.26, -0.25, 0.243),
                (0.031, -0.283, 0.318),
                (0.254, -0.174, 0.256),
                (0.466, -0.085, 0.359),
            ],
            [0.014, 0.127, 0.134, 0.119, 0.009],
            m.light,
        )
        curl(
            [(-0.193, -0.351, 0.327), (-0.059, -0.413, 0.376), (0.174, -0.368, 0.331)],
            [0.004, 0.048, 0.002],
            "ffac3d",
        )
