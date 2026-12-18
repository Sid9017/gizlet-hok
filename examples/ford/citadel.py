"""Earthen high ground and dry-stacked fieldstone ramparts. Geometry is in Blender XY, with north toward +Y."""

from itertools import pairwise
from math import cos, hypot, sin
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
CORE, WELL = (V((LAYOUT[key][0][0], -LAYOUT[key][0][1], 0)) for key in ("core", "well"))
PATHS = tuple(((p - CORE).normalized(), (p - CORE).length) for p in (*CRESTS, WELL))
STONE = ("928e80", "a3a398", "7e8584", "b5b0a1", "939692", "929183", "868884", "aba894")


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


def trail(x, y):
    """Signed distance to the worn soil, including the three approaches."""
    if x > 0:
        x, y = -x, -y
    dx, dy = x - CORE.x, y - CORE.y
    wear = min(hypot(dx, dy) - 90, hypot(x - WELL.x, y - WELL.y) - 93)
    for i, (axis, length) in enumerate(PATHS):
        t = max(0.0, min(length, dx * axis.x + dy * axis.y))
        across = dx * axis.y - dy * axis.x
        bend = sin(t * 0.029 + i) * 6 + sin(t * 0.071 + i) * 2
        width = 38 + 9 * sin(t * 0.043 + i) + 4 * cos(t * 0.065)
        wear = min(wear, hypot(t - (dx * axis.x + dy * axis.y), across + bend) - width)
    return (
        wear + 5 * sin(x * 0.13 + y * 0.051) + 5 * cos(y * 0.15 - x * 0.039) + 2 * sin(x * 0.28 + y * 0.18)
    )


def soil(plain, x, y, edge):
    t, w = (0.76 * x - 0.65 * y) / 1.0001, (0.65 * x + 0.76 * y) / 1.0001
    root, tip, shade = plain.palette(x, y, t, w)
    turf = root.lerp(tip, 0.17)
    lit = (
        0.53
        + 0.18 * sin(x * 0.072 + y * 0.089)
        + 0.16 * cos(y * 0.051 - x * 0.058)
        + 0.09 * sin(y * 0.317 + x * 0.228)
    )
    earth = tools.tint("a98559").lerp(tools.tint("edd2a0"), lit)
    earth = earth.lerp(tools.tint("384349"), shade * 0.82)
    k = max(0.0, min(1.0, (edge + 19) / 39))
    return earth.lerp(turf, k * k * (3.0 - 2.0 * k))


def court(add, plain, sign):
    # One connected mesh per hill, clipped along the diagonal gate. The
    # staggered interior vertices give the trail a soft, irregular shoulder.
    m = tools.Surface()
    rng = Random(1183)
    bevel = 32
    step = (EAST.x + NORTH.y - MID.x - MID.y) / bevel
    prev = {}
    for i in range(113):
        row = {}
        for j in range(max(0, bevel - i), 113):
            x = EAST.x - step * i
            y = NORTH.y - step * j
            if min(i, j) > 0 and i + j > bevel:
                x += rng.uniform(-2.5, 2.5)
                y += rng.uniform(-2.5, 2.5)
            wear = trail(x, y)
            x, y = x * sign, y * sign
            shade = soil(plain, x, y, wear) * rng.uniform(0.944, 1.055)
            height = (
                LIFT - 0.27 + min(1, max(0, wear / 31)) * (0.76 * sin(x * 0.043) + 0.44 * cos(y * 0.073))
            )
            row[j] = m.add((x, y, height), shade)
            if j in prev and j - 1 in row:
                if j - 1 in prev:
                    m.faces.append((prev[j - 1], row[j - 1], row[j], prev[j]))
                else:
                    m.faces.append((row[j - 1], row[j], prev[j]))
        prev = row
    m.upward.update(range(len(m.points)))
    add(m, "High meadow")


def stone(m, a, b, half, h, base, rng, moss=False):
    """A single block with chipped arrises, splayed sides and a broken crown."""
    axis = (b - a).normalized()
    across = V((-axis.y, axis.x, 0))
    mid = (a + b) * 0.5
    depth = (b - a).length * 0.5
    tint = tools.tint(rng.choice(STONE))
    corners = []
    for x, y in [
        (-1, -0.61),
        (-0.72, -1),
        (0.69, -1),
        (1, -0.66),
        (1, 0.7),
        (0.74, 1),
        (-0.73, 1),
        (-1, 0.68),
    ]:
        corners.append(
            axis * (x * depth * rng.uniform(0.94, 1.035)) + across * (y * half * rng.uniform(0.94, 1.05))
        )
    rings = []
    for z, scale, light in [(0, 0.81, 0.45), (0.16, 1, 0.85), (0.8, 0.99, 0.94), (1, 0.85, 1.12)]:
        row = []
        for corner in corners:
            q = mid + corner * scale + UP * (base + z * h + rng.uniform(-0.06, 0.06) * h)
            dye = tint * (light * rng.uniform(0.92, 1.05))
            if moss and z > 0.72:
                dye = dye.lerp(tools.tint("81965e"), rng.uniform(0.22, 0.77))
            row.append(m.add(q, dye))
        rings.append(row)
    m.connect(rings, caps=True)
    if moss:
        # Shallow offsets and overlapping leaves on the weathered upper lip.
        leaves = Random(int(abs(mid.x) * 73 + abs(mid.y) * 13))
        side = across * (1 if across.y < 0 else -1)
        for _ in range(3):
            start = mid + axis * leaves.uniform(-0.63, 0.63) * depth
            drop = leaves.uniform(8.0, 20.0)
            for n in range(5):
                t = n / 4
                q = (
                    start
                    + side * half * min(1.04, 0.44 + 1.26 * t)
                    + UP * (base + h + 1.7 - drop * max(0, t - 0.34))
                )
                span = axis * leaves.uniform(2.0, 4.7)
                tip = q + axis * leaves.uniform(-3.0, 3.0) + side * 3 - UP * (1.5 + 4 * t)
                idx = m.add(q + span, "54804a")
                m.add(q - span, "658346")
                m.add(q - side * 3 + UP * 2, "91b963")
                m.add(tip, "82a34d")
                m.faces.extend([(idx, idx + 1, idx + 2), (idx, idx + 3, idx + 1)])
                m.upward.update(range(idx, idx + 4))
        # Sparse saxifrage growing out of a few joints.
        for _ in range(rng.randint(4, 8)):
            q = (
                mid
                + axis * (depth * rng.uniform(-0.7, 0.7))
                + across * (half * rng.uniform(-0.73, 0.73))
                + UP * (base + h * 0.91)
            )
            rise = (
                UP * rng.uniform(3.0, 8.0) + across * rng.uniform(-3.0, 3.0) + axis * rng.uniform(-3.0, 3.0)
            )
            i = m.add(q - axis * 1.25, "4c6337")
            m.add(q + axis * 1.25, "829952")
            m.add(q + rise, rng.choice(["b4c477", "dde697", "9fc067"]))
            m.faces.append((i, i + 1, i + 2))
            m.upward.update((i, i + 1, i + 2))


def bedding(m, a, b, half, bottom, top):
    """Recessed dark backing, visible only in the joints."""
    axis = (b - a).normalized()
    n = V((-axis.y, axis.x, 0))
    m.connect(
        [
            [m.add(p + n * (half * s) + UP * z, c) for p, s in [(a, -1), (b, -1), (b, 1), (a, 1)]]
            for z, c in [(bottom, "3a3e37"), (top, "50534b")]
        ],
        caps=True,
    )


def walls(add, plain, sign):
    points = (V((-BOUND[0] - 57, NORTH.y, 0)), *CORNERS, V((EAST.x, -BOUND[1] - 57, 0)))
    rng = Random(361)
    seen = set()
    for j, (a, b) in enumerate(pairwise(points)):
        axis = (b - a).normalized()
        c = CRESTS[j]
        for start, end in [(a, c - axis * HALF), (c + axis * HALF, b)]:
            m = tools.Surface()
            start, end = start * sign, end * sign
            length = (end - start).length
            along = axis * sign
            bedding(m, start, end, RAIL * 0.77, -6, LIFT + 31)
            for i in range(5):
                # Alternate the starting half-stone on successive courses.
                count = max(2, round(length / 43))
                joints = (
                    [0.0]
                    + [
                        (k - (0.48 if i % 2 else 0) + rng.uniform(-0.115, 0.115)) * length / count
                        for k in range(1, count + (i % 2))
                    ]
                    + [length]
                )
                for l, r in pairwise(joints):
                    width = RAIL + rng.uniform(-0.4, 2.6) + (2 if i == 4 else 0)
                    start_z = -6 + i * 16
                    stone(
                        m,
                        start + along * (l + 0.36),
                        start + along * (r - 0.36),
                        width,
                        rng.uniform(15.1, 17.2) if i != 4 else rng.uniform(15.0, 20.0),
                        start_z,
                        rng,
                        i == 4 and rng.random() < 0.4,
                    )
                    if i == 0:
                        mid = start + along * ((l + r) * 0.5)
                        plain.shadow(mid.x + 7, mid.y - 12, 42, 39, 0.79)
            # Wider stone piers reinforce the wall ends at each entrance.
            for q in (start, end):
                key = tuple(q)
                if key in seen:
                    continue
                seen.add(key)
                plain.shadow(q.x + 9, q.y - 14, 46, 40, 0.75)
                bedding(m, q - along * 17, q + along * 17, 17, -4, LIFT + 49)
                for i in range(6):
                    w = 24 if i == 5 else 20
                    stone(m, q - along * w, q + along * w, w, 16.0, i * 15.7 - 5, rng, i == 5)
            add(m, "Dry stone rampart")


def ramps(add, plain, sign):
    rng = Random(833)
    for p, d in zip(CRESTS, OUT, strict=True):
        edge = V((d.y, -d.x, 0))

        def at(t, s, p=p, d=d, edge=edge):
            return (p + d * (t * RUN) + edge * s) * sign + UP * (LIFT * (1 - t) - 0.27)

        m = tools.Surface()
        rows = []
        for j in range(21):
            t = j / 20
            row = []
            for i in range(-16, 17):
                s = HALF * i / 16
                q = at(t, s)
                wear = abs(s + sin(t * 8) * 4) - 46 + 5 * sin(s * 0.32 + t * 10) + 3 * cos(t * 25)
                # Match both adjoining surfaces exactly at the ends of the slope.
                if t < 0.4:
                    wear += (trail(q.x, q.y) - wear) * (1.0 - t / 0.4)
                dye = soil(plain, q.x, q.y, wear) * rng.uniform(0.956, 1.044)
                if t > 0.56:
                    u, v = (0.76 * q.x - 0.65 * q.y) / 1.0001, (0.65 * q.x + 0.76 * q.y) / 1.0001
                    dye = dye.lerp(plain.bank_soil(q.x, q.y, u, v), (t - 0.56) / 0.44)
                if abs(s) > 89:
                    dye *= max(0.5, 1 - (abs(s) - 89) * 0.021)
                row.append(m.add(q, dye))
            rows.append(row)
        m.connect(rows, closed=False)
        m.upward.update(range(len(m.points)))
        add(m, "Earth approach")
        m = tools.Surface()
        # Break the soil edge with little clumps of grass at the stone footings.
        weeds = Random(635)
        for side in (-1, 1):
            for _ in range(33):
                t = weeds.random()
                center = at(t, side * weeds.uniform(70, 107)) - UP * 1.3
                for _ in range(5):
                    q = center + edge * weeds.uniform(-3, 3)
                    blade = (
                        UP * weeds.uniform(5, 14) + edge * weeds.uniform(-6, 6) + d * weeds.uniform(-3, 3)
                    )
                    k = m.add(q - edge * 0.85, "486546")
                    m.add(q + edge * 0.85, "629852")
                    m.add(q + blade, weeds.choice(["add872", "e1df80", "9dd9a3"]))
                    m.faces.append((k, k + 1, k + 2))
                    m.upward.update((k, k + 1, k + 2))
        for s in (-1, 1):
            for row in range(2):
                count = 5
                joins = (
                    [0.0]
                    + [(i - row * 0.5 + rng.uniform(-0.06, 0.06)) / count for i in range(1, count + row)]
                    + [1.0]
                )
                for lo, hi in pairwise(joins):
                    a, b = at(lo, s * 119), at(hi, s * 119)
                    stone(m, a, b, 11.6, 11.8, -4 + row * 11.2, rng, row == 1 and rng.random() < 0.55)
            q = at(1, s * 119)
            for k in range(3):
                stone(m, q - edge * 14, q + edge * 14, 13, 12.5, -4 + k * 12.0, rng, k == 2)
        add(m, "Fieldstone kerbs")


def build(add, plain):
    for sign in (-1, 1):
        walls(add, plain, sign)
        court(add, plain, sign)
        ramps(add, plain, sign)
