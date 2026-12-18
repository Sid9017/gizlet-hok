"""Common road layout for the ground meshes and the Rust lane simulation."""

from itertools import pairwise
from math import atan2, cos, hypot, sin, sqrt
from pathlib import Path
from random import Random

import models as tools
from mathutils import Vector as V

LAYOUT = {}
for line in Path(__file__).with_name("battlefield.txt").read_text().splitlines():
    if line and not line.startswith("#"):
        name, *values = line.split()
        it = map(float, values)
        LAYOUT.setdefault(name, []).extend(zip(it, it, strict=True))

# Bin the two side roads so generating individual grass blades stays cheap.
SECTIONS = {}
for name in ("top", "bot", "mid"):
    for (x, z), (u, v) in pairwise(LAYOUT[name]):
        a, b = u - x, v - z
        length = hypot(a, b)
        for i in range(int((min(x, u) - 115) // 140), int((max(x, u) + 115) // 140) + 1):
            for j in range(int((min(z, v) - 115) // 140), int((max(z, v) + 115) // 140) + 1):
                SECTIONS.setdefault((i, j), []).append((x, z, a / length, b / length, length))


def margin(x, z):
    best = 150**2
    for u, v, a, b, length in SECTIONS.get((x // 140, z // 140), ()):
        d = min(length, max(0, (x - u) * a + (z - v) * b))
        best = min(best, (x - u - a * d) ** 2 + (z - v - b * d) ** 2)
    return sqrt(best) - 54 + 3.4 * sin(x * 0.078 + z * 0.055) + 2 * cos(x * 0.16 - z * 0.08)


def outskirts(add, plain):
    from citadel import reserved
    from crossing import slab

    rng = Random(1532)
    for name in ("top", "bot", "mid"):
        for (x, z), (u, v) in pairwise(LAYOUT[name]):
            length = hypot(u - x, v - z)
            angle = atan2(z - v, u - x)
            a, b = cos(angle), sin(angle)
            m = tools.Surface()
            for i in range(round(length / 24)):
                d = (i + 0.5) * length / round(length / 24)
                px, py = x + d * a, -z + d * b
                if reserved(px, -py, 9) or (name == "mid" and hypot(px, py) < 491):
                    continue
                if abs(px * 0.65 + py * 0.76) < 89:
                    continue
                for col in (-1, 0, 1):
                    if col and rng.random() < 0.42:
                        continue
                    offset = col * 29 + rng.uniform(-4, 4)
                    p = V((px - b * offset, py + a * offset, 0))
                    size = rng.uniform(12, 19) * (1 if not col else 0.77)
                    hue = rng.choice(["e3ca9f", "d5ba8b", "dac295", "f2dbaf", "b7b89a", "eed4a9"])
                    plain.reserve(*p[:2], size)
                    slab(
                        m,
                        p,
                        size,
                        size * 0.76,
                        angle + rng.uniform(-0.36, 0.36),
                        rng.uniform(1.0, 2.0),
                        hue,
                        rng,
                        6,
                    )
            if m.points:
                add(m, "Lane flags")
    for side in (-1, 1):
        m = tools.Surface()
        for row in range(-6, 7):
            # Low stone bridges with a painted vermilion rail and gilded finials.
            t, w = side * LAYOUT["bridge"][0][0], row * 16
            p = V((0.76 * t + 0.65 * w, -0.65 * t + 0.76 * w, 0))
            u = V((0.76, -0.65, 0))
            axis = V((0.65, 0.76, 0))
            for k in (-1, 0, 1):
                slab(
                    m,
                    p + u * (k * 39),
                    26,
                    13,
                    -0.707,
                    2.2,
                    rng.choice(["ead8af", "ddbf90", "c5af8a"]),
                    rng,
                    8,
                    base=-8,
                )
            if row % 3 == 0:
                for k in (-1, 1):
                    q = p + u * (k * 66)
                    m.sweep(
                        [q + V((0, 0, h)) for h in (-5, 5, 26, 30)],
                        [6, 5, 4, 2],
                        ["4c4857", "ca4631", "e75b32", "ffbf51"],
                        7,
                    )
                    if row != 6:
                        q += V((0, 0, 18))
                        m.sweep([q, q + axis * 48], [2.7, 2.7], "e45137", 6)
        add(m, "Lane flags")
    for kind in ("well", "core", "towers", "camps"):
        for x, z in LAYOUT[kind]:
            radius = {"well": 92, "core": 62, "towers": 38, "camps": 53}[kind]
            plain.reserve(x, -z, radius)
            plain.shadow(x + 6, -z - 9, radius * 1.23, radius, 0.48)
            if kind == "camps" or reserved(x, z):
                continue
            m = tools.Surface()
            for k in range(12):
                a = k * 0.523599
                q = V((x + cos(a) * radius * 0.84, -z + sin(a) * radius * 0.84, 0))
                slab(
                    m,
                    q,
                    radius * 0.255,
                    radius * 0.207,
                    a + 1.57,
                    2.1,
                    ("c3ad93", "d9c7aa", "afaa9f")[k % 3],
                    rng,
                    6,
                )
            add(m, "Lane flags")
