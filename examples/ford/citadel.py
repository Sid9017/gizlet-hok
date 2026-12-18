"""Elevated lotus courts. Geometry is in Blender XY, with north toward +Y."""

from itertools import pairwise
from math import cos, sin, tau
from random import Random

import models as tools
from mathutils import Vector as V

from lanes import LAYOUT

(LIFT, RUN), (HALF, RAIL) = LAYOUT["ramp"]
CRESTS = [V((x, -z, 0)) for x, z in LAYOUT["gates"]]
NORTH, MID, EAST = CRESTS
OUT = (V((0, 1, 0)), V((1, 1, 0)).normalized(), V((1, 0, 0)))
CORNERS = (V((MID.x + MID.y - NORTH.y, NORTH.y, 0)), V((EAST.x, MID.x + MID.y - EAST.x, 0)))
BOUND = LAYOUT["bounds"][0]
UP = V((0, 0, 1))
SAND = "e0c797"
GOLD = "f7ba58"
SLATE = "384766"


def deck(x, z):
    return (x <= EAST.x and -z <= NORTH.y and x - z <= MID.x + MID.y) or (
        -x <= EAST.x and z <= NORTH.y and z - x <= MID.x + MID.y
    )


def reserved(x, z, padding=0):
    if deck(x, z):
        return True
    side = 1 if x < 0 else -1
    for crest, axis in zip(CRESTS, OUT, strict=True):
        px, py = x * side - crest.x, -z * side - crest.y
        if (
            -1 <= px * axis.x + py * axis.y <= RUN + padding
            and abs(px * axis.y - py * axis.x) <= HALF + padding
        ):
            return True
    return False


def face(m, pts, c):
    pts = list(pts)
    if (pts[1] - pts[0]).cross(pts[2] - pts[0]).z < 0:
        pts.reverse()
    # Blender may flip isolated, coplanar islands while recalculating the
    # solid parapets. Pin the decorative faces to the visible side.
    indices = tuple(m.add(p, c) for p in pts)
    m.upward.update(indices)
    m.faces.append(indices)


def block(m, a, b, h0, h1, w, c):
    """A bevelled wall course including its short end caps."""
    v = (b - a).normalized()
    n = V((-v.y, v.x, 0))
    rows = []
    for height, scale, color in [(h0, 0.95, tools.tint(c) * 0.71), (h1 - 1.6, 1, c), (h1, 0.93, c)]:
        rows.append(
            [
                m.add(p + n * (w * scale * s) + UP * height, color)
                for p, s in [(a, -1), (b, -1), (b, 1), (a, 1)]
            ]
        )
    m.connect(rows, caps=True)


def dial(m, p, size, accent, back):
    """Cut sixteen interleaved petals and brass points into a stone plinth."""
    for i in range(16):
        angle = i * tau / 16
        axis = V((cos(angle), sin(angle), 0))
        ortho = V((-axis.y, axis.x, 0))
        d = axis * size
        u = ortho * size
        for lo, hi, c in [
            (0, 0.54, back),
            (0.54, 0.58, GOLD),
            (0.58, 0.94, accent),
            (0.94, 0.977, SAND),
            (0.977, 1, SLATE),
        ]:
            pts = [p + (d + u * (s * 0.19891)) * f for f, s in [(hi, -1), (hi, 1), (lo, 1), (lo, -1)]]
            face(m, pts[:3] if not lo else pts, c)
        q = p + UP * 0.41
        end = 0.90 if i % 2 == 0 else 0.792
        tip = q + d * end
        center = q + d * 0.40
        for s, c in [(1, "fff1be"), (-1, "dfb470")]:
            face(m, [center, tip, q + d * 0.65 + u * (0.085 * s)], c)
        if i % 2 == 0:
            face(
                m,
                [q + d * 0.55 + UP * 0.23, tip - d * 0.06 + UP * 0.23, q + d * 0.68 + u * 0.042 + UP * 0.23],
                back,
            )


def walls(add, plain, sign, accent, back):
    points = (V((-BOUND[0] - 57, NORTH.y, 0)), *CORNERS, V((EAST.x, -BOUND[1] - 57, 0)))
    m = tools.Surface()
    posts = set()
    for j, (a, b) in enumerate(pairwise(points)):
        axis = (b - a).normalized()
        c = CRESTS[j]
        for start, end in [(a, c - axis * HALF), (c + axis * HALF, b)]:
            length = (end - start).length
            n = max(1, round(length / 93))
            for k in range(n):
                left = start.lerp(end, k / n) * sign
                right = start.lerp(end, (k + 1) / n) * sign
                for low, high, width, hue in [
                    (-4, LIFT + 3, RAIL + 1, "70666b"),
                    (LIFT, LIFT + 9, RAIL + 2, "bc9876"),
                    (LIFT + 8, LIFT + 27, RAIL - 2, "f1d6aa"),
                    (LIFT + 27, LIFT + 32, RAIL, back),
                    (LIFT + 32, LIFT + 36, RAIL + 5, SLATE),
                    (LIFT + 36, LIFT + 39, RAIL + 2, accent),
                    (LIFT + 39, LIFT + 43, RAIL - 6, "798c9e"),
                ]:
                    block(m, left, right, low, high, width, hue)
                for t in (0.16, 0.38, 0.60, 0.82):
                    q = left.lerp(right, t) + OUT[j] * sign * RAIL
                    block(m, q - axis * 7, q + axis * 7, 3, LIFT - 3, 1.8, "998674")
                # Glazed coping ribs and a small brass strap over each joint.
                for step in range(7):
                    q = left.lerp(right, step / 7) + UP * (LIFT + 43)
                    out = OUT[j] * sign
                    m.sweep(
                        [q + out * t + UP * h for t, h in [(-22, -6), (0, 1), (22, -6)]],
                        [1.35, 2.1, 1.35],
                        ["42546e", "acc8c8", "466070"],
                        5,
                    )
                block(m, left - axis * 2, left + axis * 2, LIFT + 33, LIFT + 45, 23, GOLD)
            for q in (start * sign, end * sign):
                key = tuple(q)
                if key in posts:
                    continue
                posts.add(key)
                plain.shadow(q.x + 7, q.y - 14, 43, 32, 0.68)
                x, y = q.x, q.y
                m.loft(
                    [
                        (x, y, z, w, w)
                        for z, w in [
                            (-4, 24),
                            (LIFT + 9, 23),
                            (LIFT + 14, 18),
                            (LIFT + 48, 17),
                            (LIFT + 51, 24),
                            (LIFT + 57, 24),
                            (LIFT + 64, 13),
                            (LIFT + 66, 7),
                        ]
                    ],
                    ["454360", "c6b590", back, accent, SLATE, accent, "98b1ae", GOLD],
                    8,
                )
                m.loft(
                    [(x, y, LIFT + 66, 6, 6), (x, y, LIFT + 73, 9, 9), (x, y, LIFT + 84, 1, 1)],
                    ["bc7846", "fff4ac", GOLD],
                    6,
                )
                m.loft(
                    [(x, y, LIFT + h, w, w) for h, w in [(64, 12), (67, 14), (70, 11)]],
                    [SLATE, GOLD, back],
                    8,
                )
    add(m, "Glazed parapets and gate lanterns")


def ramps(add, sign, accent, back):
    for p, d in zip(CRESTS, OUT, strict=True):
        m = tools.Surface()
        edge = V((d.y, -d.x, 0))

        def at(t, s, h=0.0, p=p, d=d, edge=edge):
            return (p + d * (t * RUN) + edge * s) * sign + UP * (LIFT * (1 - t) + h)

        # The continuous inclined slab also closes both vertical cheek faces.
        m.connect(
            [
                [
                    m.add(v, c)
                    for v in [
                        at(t, -HALF, -LIFT * (1 - t) - 4),
                        at(t, HALF, -LIFT * (1 - t) - 4),
                        at(t, HALF),
                        at(t, -HALF),
                    ]
                ]
                for t, c in [(1.0, "898278"), (0.0, "cda97c")]
            ],
            caps=True,
        )
        for k in range(9):
            lo, hi = k / 9, (k + 1) / 9
            for l, r, c in [
                (-HALF, HALF, "9a8161"),
                (-102, 102, SAND if k % 2 else "ecd6b0"),
                (-9, 9, accent),
            ]:
                h = 0.2 if r == HALF else 0.5 if r == 102 else 0.8
                face(m, [at(lo, l, h), at(lo, r, h), at(hi - 0.007, r, h), at(hi - 0.007, l, h)], c)
            for s in (-1, 1):
                face(
                    m,
                    [
                        at(lo, 95 * s, 0.76),
                        at(lo, 101 * s, 0.76),
                        at(hi, 101 * s, 0.76),
                        at(hi, 95 * s, 0.76),
                    ],
                    GOLD,
                )
                a, b = at(lo, s * 119), at(hi, s * 119)
                block(m, a, b, -4, 11, 10, SLATE)
                block(m, a, b, 10, 14, 11, accent)
        for s in (-1, 1):
            tip = at(1, s * 119)
            m.loft(
                [
                    (tip.x, tip.y, z, w, w)
                    for z, w in [(-3, 14), (6, 14), (11, 10), (24, 9), (27, 13), (31, 10)]
                ],
                [SLATE, back, accent, accent, GOLD, SLATE],
                8,
            )
            m.loft(
                [(tip.x, tip.y, z, w, w) for z, w in [(30, 6), (37, 7), (43, 1)]],
                ["efa84f", "fff2bd", GOLD],
                6,
            )
            for j in (0, 3, 6):
                a, b = at(j / 9, s * 119), at((j + 0.22) / 9, s * 119)
                block(m, a, b, 7, 16, 12, GOLD)
        for k in (2, 5, 8):
            for s in (-1, 1):
                face(m, [at(k / 9, 0, 1.1), at((k + 1) / 9, s * 35, 1.1), at((k + 0.56) / 9, 0, 1.1)], back)
        add(m, "Carved ramp")


def build(add, plain):
    for sign, accent, back in [(1, "278f94", "19445b"), (-1, "cb5841", "6d3446")]:
        p = V((LAYOUT["core"][0][0], -LAYOUT["core"][0][1], 0))
        q = V((LAYOUT["well"][0][0], -LAYOUT["well"][0][1], 0))
        x0, y0 = -BOUND[0] - 212, -BOUND[1] - 222
        perimeter = [V((x0, NORTH.y, 0)), *CORNERS, V((EAST.x, y0, 0)), V((x0, y0, 0))]
        m = tools.Surface()
        face(m, [v * sign + UP * (LIFT - 0.6) for v in perimeter], "ad987b")
        rng = Random(731)
        # Paving blocks clipped against the diagonal approach. The stone joints
        # follow courses leading from the fountain to the middle gate.
        tile = 52
        for i in range(20):
            for j in range(20):
                x = EAST.x - i * tile
                y = NORTH.y - j * tile
                pts = [
                    V((x - dx, y - dy, 0))
                    for dx, dy in [
                        (0.5, 0.5),
                        (tile - 0.5, 0.5),
                        (tile - 0.5, tile - 0.5),
                        (0.5, tile - 0.5),
                    ]
                ]
                clipped = []
                for a, b in pairwise(pts + pts[:1]):
                    u = a.x + a.y - MID.x - MID.y
                    v = b.x + b.y - MID.x - MID.y
                    if u <= 0:
                        clipped.append(a)
                    if u * v < 0:
                        clipped.append(a.lerp(b, u / (u - v)))
                if len(clipped) < 3:
                    continue
                hue = rng.choice(["cfc3a5", "e4d5b7", "dccbad", "ddcead", "d4c6aa", "d9c7a9"])
                face(m, [v * sign + UP * LIFT for v in clipped], hue)
                if len(clipped) == 4 and (i + j) % 2 == 1:
                    center = V((x - 26, y - 26, 0))
                    face(
                        m,
                        [
                            (center + V((dx, dy, 0))) * sign + UP * (LIFT + 0.15)
                            for dx, dy in [(0, 5), (5, 0), (0, -5), (-5, 0)]
                        ],
                        "bda787",
                    )
        for dest in [*CRESTS, q]:
            line = (dest - p).normalized()
            left = V((-line.y, line.x, 0))
            for s in (-1, 1):
                for a, b, c, h in [(34, 53, back, 0.26), (36, 51, accent, 0.42), (28, 32, "f7d588", 0.3)]:
                    face(
                        m,
                        [
                            (k + left * (s * w)) * sign + UP * (LIFT + h)
                            for k, w in [(p, a), (p, b), (dest, b), (dest, a)]
                        ],
                        c,
                    )
        # Set back the paving trim from the path and continue it around the
        # spring so that the rear edge of the courtyard reads at handheld scale.
        for a, b in [
            (V((-BOUND[0] + 16, NORTH.y, 0)), V((-BOUND[0] + 16, -BOUND[1] + 16, 0))),
            (V((-BOUND[0] + 16, -BOUND[1] + 16, 0)), V((EAST.x, -BOUND[1] + 16, 0))),
        ]:
            v = (b - a).normalized()
            inward = V((-v.y, v.x, 0))
            for lo, hi, hue in [(0, 24, back), (24, 35, accent), (35, 40, GOLD)]:
                face(
                    m,
                    [
                        (pt + inward * w) * sign + UP * (LIFT + 0.4)
                        for pt, w in [(a, lo), (a, hi), (b, hi), (b, lo)]
                    ],
                    hue,
                )
            for i in range(1, 16):
                pos = a.lerp(b, i / 16) + inward * 12
                face(
                    m,
                    [
                        (pos + v * u + inward * w) * sign + UP * (LIFT + 0.65)
                        for u, w in [(0, 7), (10, 0), (0, -7), (-10, 0)]
                    ],
                    GOLD,
                )
        dial(m, p * sign + UP * (LIFT + 0.8), 174, accent, back)
        dial(m, q * sign + UP * (LIFT + 0.8), 116, accent, back)
        for pos in LAYOUT["towers"][4::6]:
            dial(m, V((pos[0] * sign, -pos[1] * sign, LIFT + 0.9)), 53, accent, back)
        add(m, "Lotus court inlay")
        walls(add, plain, sign, accent, back)
        ramps(add, sign, accent, back)
