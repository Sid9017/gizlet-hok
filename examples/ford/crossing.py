"""Hand-set crossing stones, flowers, shrine lintels and stone lanterns."""

from math import cos, sin, tau
from random import Random

import models as tools
from mathutils import Vector as V

from meadow import point, road, shore

LAMPS = [(-249, -12), (65, 224), (268, -50), (-117, -264)]


def slab(m, p, rx, ry, a, height, hue, rng, sides=7, base=-2.4):
    # Offset the upper ring towards the sun and vary the break line.
    u = V((cos(a), sin(a), 0))
    v = V((-sin(a), cos(a), 0))
    rim = []
    offset = rng.uniform(-0.38, 0.38)
    for j in range(sides):
        t = (j + offset + rng.uniform(-0.18, 0.18)) * tau / sides
        rim.append(u * (cos(t) * rx * rng.uniform(0.83, 1.13)) + v * (sin(t) * ry * rng.uniform(0.83, 1.13)))
    rows = []
    stone = tools.tint(hue)
    for h, r, c in [
        (base, 0.92, stone * 0.48),
        (0.13, 1.0, stone * 0.58),
        (0.73 * height, 0.94, stone * 0.68),
        (0.86 * height, 0.90, stone * 0.96),
        (height, 0.76, stone),
    ]:
        row = []
        for q in rim:
            row.append(m.add(p + q * r + V((-0.28, 0, h)), c * rng.uniform(0.918, 1.045)))
        rows.append(row)
    m.connect(rows, caps=True)


def pave(add, plain):
    def place(m, p, rx, ry, *rest):
        if rx >= 4:
            plain.reserve(p.x, p.y, max(rx, ry) * 0.99)
        slab(m, p, rx, ry, *rest)

    rng = Random(661)
    # Broken courses of sandstone follow the turn of the lane. The
    # exposed centres are flush, leaving the movement surface continuous.
    for sign in (-1, 1):
        m = tools.Surface()
        for row in range(19):
            w = (75 + row * 22.8) * sign
            mid = road(w)
            for col in (-1, 0, 1):
                if col and rng.random() < 0.39:
                    continue
                if not col and rng.random() < 0.12:
                    continue
                t = mid + col * 29 + rng.uniform(-4.0, 4.0)
                ww = w + sign * (rng.uniform(-5, 5) + col * 5.2)
                at = point(t, ww)
                if abs(at.x) > 422 or abs(at.y) > 411:
                    continue
                r = rng.uniform(12, 19) * (1 if col == 0 else 0.78)
                pigment = rng.choice(["e3ca9f", "d5ba8b", "dac295", "f2dbaf", "b7b89a", "eed4a9"])
                place(
                    m,
                    at,
                    r,
                    r * rng.uniform(0.54, 0.81),
                    -0.71 + rng.uniform(-0.4, 0.4),
                    rng.uniform(1.1, 2.1),
                    pigment,
                    rng,
                )
            for j in range(7):
                t = mid + rng.choice([-1, 1]) * rng.uniform(27, 55)
                p = point(t, w + rng.uniform(-11, 11))
                r = rng.uniform(1.2, 5.6)
                place(
                    m,
                    p,
                    r,
                    r * 0.65,
                    rng.random() * tau,
                    0.56,
                    rng.choice(["ccb783", "ead2aa", "b09975"]),
                    rng,
                    5,
                )
        add(m, "Lane flags")
    # A loose rhythm through the ford preserves open water in the middle.
    m = tools.Surface()
    for j in range(-3, 4):
        if j == 0:
            continue
        at = point(10 * sin(j * 1.83) + rng.uniform(-4, 4), j * 19)
        r = rng.uniform(8, 12)
        place(m, at, r, 9.0, -0.69 + rng.uniform(-0.38, 0.38), 0.77, "85b9ae", rng)
    add(m, "Ford pebble")

    for sign in (-1, 1):
        m = tools.Surface()
        for j in range(27):
            t = rng.uniform(-541, 541)
            if abs(t) < 43:
                continue
            for k in range(rng.randint(3, 7)):
                u = t + rng.uniform(-21, 21)
                p = point(u, sign * (shore(u) + rng.uniform(-5.0, 8.0)))
                r = rng.uniform(1.6, 7.7)
                if k == 0 and abs(t) > 102:
                    r = rng.uniform(9, 14)
                place(
                    m,
                    p,
                    r,
                    r * rng.uniform(0.52, 1.0),
                    rng.random() * tau,
                    r * 0.49,
                    rng.choice(["899991", "789080", "879890", "b7b88c", "62797d"]),
                    rng,
                    6,
                )
        add(m, "Ford pebble")
        # Small water lilies are clustered away from the combat line.
        m = tools.Surface()
        for centre in [-298, -187, 161, 262, 391]:
            for j in range(rng.randint(5, 8)):
                t = centre + rng.uniform(-22, 22)
                root = point(t, sign * (shore(t) - rng.uniform(10, 28)), 0.06 + rng.uniform(0, 0.36))
                r = rng.uniform(2.7, 6.2)
                a = rng.uniform(-2, 2)
                k = m.add(root, "3b8362")
                tone = rng.choice(["a4ca52", "5dc472", "73bc65"])
                for n in range(10):
                    phase = a + 0.611 * n
                    m.add(root + V((r * cos(phase), r * sin(phase), 0.13 + 0.22 * cos(phase * 2))), tone)
                    if n:
                        m.faces.append((k, k + n, k + n + 1))
                if j == 0:
                    for n in range(7):
                        phase = n * tau / 7
                        u = V((cos(phase), sin(phase), 0))
                        m.sweep(
                            [root, root + u * 1.7 + V((0, 0, 1.5)), root + u * 3.5 + V((0, 0, 3.4))],
                            [0.45, 1.42, 0.09],
                            ["e65278", "ff9aba", "fff5ea"],
                            5,
                            0.4,
                        )
        add(m, "Lily rafts")


def lanterns(add):
    rng = Random(299)
    for x, y in LAMPS:
        add(lantern(x, y, rng.uniform(-0.86, 0.67)), "Stone lantern")


def lantern(x, y, angle):
    m = tools.Surface()

    def pos(a, b, h):
        return V((x + a * cos(angle) - b * sin(angle), y + a * sin(angle) + b * cos(angle), h))

    def tier(n, zones):
        rows = []
        for z, r, c in zones:
            row = []
            for j in range(n):
                a = (j + 0.5) * tau / n
                row.append(m.add(pos(cos(a) * r, sin(a) * r, z), c))
            rows.append(row)
        m.connect(rows, caps=True)

    tier(
        8,
        [
            (-3, 13, "444d51"),
            (3, 14, "6b756c"),
            (6, 12, "a7a280"),
            (8, 7, "bdb590"),
            (23, 5, "787867"),
            (26, 8, "acaa86"),
            (29, 11, "747566"),
            (32, 12, "c9bf98"),
            (34, 10, "403f43"),
        ],
    )
    tier(4, [(33, 10.7, "ec7426"), (37, 10.7, "ffbe43"), (45, 10.7, "fff0a5")])
    for a in (-7.25, 7.25):
        for b in (-7.25, 7.25):
            m.sweep([pos(a, b, 32), pos(a, b, 46)], [1.73, 1.69], "3a3d46", 5)
    tier(
        6,
        [
            (44, 10, "292f45"),
            (46, 16.8, "354252"),
            (48, 15.6, "627473"),
            (54, 7, "88948a"),
            (54.5, 4.1, "c2b79b"),
            (57, 3, "3c4c51"),
            (59.5, 4.6, "748582"),
            (64, 1, "c9c09e"),
        ],
    )
    return m


def gate(add):
    m = tools.Surface()
    theta = 0.188

    def at(d, z, b=0):
        return V((d * cos(theta) - b * sin(theta), 199 + d * sin(theta) + b * cos(theta), z))

    def board(x0, x1, h, thick, deep, tint, arch=0):
        rows = []
        for t in [0, 0.09, 0.19, 0.31, 0.5, 0.69, 0.81, 0.91, 1]:
            d = x0 + (x1 - x0) * t
            z = h + arch * abs(t * 2 - 1) ** 2.7
            rows.append(
                [
                    m.add(at(d, z + dy, b), c)
                    for b, dy, c in [
                        (-deep, -thick, tint[0]),
                        (deep, -thick, tint[0]),
                        (deep, thick, tint[1]),
                        (-deep, thick, tint[1]),
                    ]
                ]
            )
        m.connect(rows, caps=True)

    for d in (-37, 37):
        post = at(d, 0)
        m.loft(
            [
                (post.x, post.y, z, r, r)
                for z, r in [
                    (-3, 11),
                    (3, 12),
                    (6, 10),
                    (7, 8),
                    (22, 7.5),
                    (23, 7.5),
                    (25, 6.7),
                    (72, 6.1),
                    (76, 8.1),
                    (79, 8.2),
                ]
            ],
            [
                "464552",
                "777c7c",
                "aaa897",
                "272c37",
                "23334a",
                "eab354",
                "5d3e2e",
                "916440",
                "362f2a",
                "ae865b",
            ],
            12,
        )
    board(-51, 51, 62, 3.6, 3.7, ("5c3d29", "9c7049"))
    board(-64, 64, 78, 3.4, 6.5, ("684831", "986b44"), 6.0)
    board(-66, 66, 83, 2.1, 8, ("49382c", "765539"), 7.0)
    board(-69, 69, 87, 3.1, 10, ("2a3031", "485351"), 8.0)
    board(-69, 69, 90, 1.2, 10, ("393f42", "717c76"), 8.0)
    m.sweep([at(0, 62, -3), at(0, 76, -3)], [8, 8], ["df8c27", "ffe3a3"], 4, 0.57)
    m.sweep([at(0, 64, -5), at(0, 75, -5)], [5.8, 5.8], "25354e", 4, 0.42)

    # Braided rice-straw cord and four hanging folded papers.
    def sag(x):
        return 54 + 7 * (x / 37) ** 2

    for strand in range(2):
        pts = [
            at(d, sag(d) + 0.55 * cos(d * 1.4 + strand * 3.14), -6 - 0.55 * sin(d * 1.4 + strand * 3.14))
            for d in range(-36, 37, 2)
        ]
        m.sweep(pts, [0.96] * len(pts), ["df9c42", "ffdb79"][strand], 5)
    for d in (-24, -9, 9, 24):
        z = sag(d)
        m.sweep(
            [at(d + dx, z - h, -6.5) for dx, h in [(0, 0.2), (-1, 4), (1.6, 5), (-0.3, 10)]],
            [1.86, 1.77, 1.67, 1.3],
            ["fdf8db", "f1d6a6", "fffcf2", "fff6dd"],
            4,
            0.26,
        )
    add(m, "Valley gate")
