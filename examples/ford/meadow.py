"""Moonford floodplain. Grow the turf and its underpainting from one colour field."""

from math import cos, sin, tau
from random import Random

import models as tools
from mathutils import Vector as V

from citadel import LIFT, deck, reserved, trail
from lanes import margin


def point(t, w, h=0.0):
    # Basis follows the channel and the lane. Blender Y is runtime -Z.
    return V((0.76 * t + 0.65 * w, 0.76 * w - 0.65 * t, h))


def shore(t):
    # Keep the ford walkable at exactly the same coordinates as nature::water.
    return 66 + 7 * sin(t * 0.023) + 3 * cos(0.047 * t)


def fade(a, b, x):
    f = min(1.0, max(0.0, (x - a) / (b - a)))
    return f * f * (3.0 - 2.0 * f)


def road(w):
    return 10 * sin(0.034 * w)


def width(w):
    return 49 + 4 * sin(w * 0.056) + 2.5 * cos(0.099 * w)


def distance(t, w):
    if abs(w) < 395 and abs(t) < 155:
        return (
            abs(t - road(w)) - width(w) + 3 * sin(t * 0.227 + w * 0.108) + 2.2 * cos(w * 0.258 - t * 0.092)
        )
    return margin(0.76 * t + 0.65 * w, 0.65 * t - 0.76 * w)


def altitude(t, w):
    edge = abs(w) - shore(t)
    cover = fade(-4, 37, distance(t, w))
    mounds = 1.6 + 1.04 * cos(t * 0.067 + w * 0.028) + 0.62 * sin(w * 0.078)
    return -0.78 + fade(0, 11, edge) * (0.28 + cover * mounds)


def wash(x, y):
    # Cross the long colour bands with small islands of light and shade.
    return max(
        0.0,
        min(
            1.0,
            0.43
            + 0.204 * sin(x * 0.042 + y * 0.035 + 1.54 * sin(y * 0.028))
            + 0.182 * cos(y * 0.063 - x * 0.021 + 1.28 * cos(x * 0.057))
            + 0.092 * cos(x * 0.101 + y * 0.117)
            + 0.086 * sin(y * 0.103 - x * 0.15),
        ),
    )


class Floodplain:
    def __init__(self, sites, lamps):
        self.footprints = {}
        self.shade = {}
        for _, x, z, s in sites:
            self.shadow(x, -z, 26 * s, 23 * s, 0.65)
            self.shadow(x + 25 * s, -z - 17 * s, 69 * s, 57 * s, 0.54)
        for x, y in lamps:
            self.reserve(x, y, 14.0)
            self.shadow(x, y, 22, 20, 0.79)
            self.shadow(x + 17, y - 11, 30, 16, 0.52)
        for x, y in [(-34, 190), (34, 201)]:
            self.shadow(x, y, 16, 13, 0.68)
            self.shadow(x + 14, y - 10, 25, 12, 0.53)
        for j in range(7):
            self.shadow(-24 + j * 17, 177 + j * 3, 22, 12, 0.49)

    def reserve(self, x, y, radius):
        # Local occupancy bins prevent blades poking through stone tops.
        radius += 1.1
        for i in range(int((x - radius) // 24), int((x + radius) // 24) + 1):
            for j in range(int((y - radius) // 24), int((y + radius) // 24) + 1):
                self.footprints.setdefault((i, j), []).append((x, y, radius * radius))

    def occupied(self, x, y):
        return any(
            (x - u) ** 2 + (y - v) ** 2 < r2 for u, v, r2 in self.footprints.get((x // 24, y // 24), ())
        )

    def shadow(self, x, y, rx, ry, amount):
        for i in range(int((x - rx) // 100), int((x + rx) // 100) + 1):
            for j in range(int((y - ry) // 100), int((y + ry) // 100) + 1):
                self.shade.setdefault((i, j), []).append((x, y, 1 / rx, 1 / ry, amount))

    def light(self, x, y):
        occlusion = 0.0
        for a, b, inv_x, inv_y, strength in self.shade.get((x // 100, y // 100), ()):
            u = (x - a) * inv_x
            if abs(u) > 1.0:
                continue
            falloff = 1 - u * u - ((y - b) * inv_y) ** 2
            if falloff > 0:
                occlusion = max(occlusion, strength * min(1.0, falloff * 1.47))
        return occlusion

    def palette(self, x, y, t, w):
        moisture = fade(1, 40, abs(w) - shore(t))
        dry = wash(x, y) * (0.45 + 0.55 * moisture)
        root = tools.tint("156765").lerp(tools.tint("9ebc43"), dry)
        tip = tools.tint("66dca5").lerp(tools.tint("ffec78"), fade(0.06, 0.92, dry))
        shadow = self.light(x, y)
        cool = tools.tint("143c51")
        root = root.lerp(cool, shadow)
        tip = tip.lerp(cool, shadow * 0.63)
        return root, tip, shadow

    def bank_soil(self, x, y, t, w):
        root, tip, shade = self.palette(x, y, t, w)
        margin = distance(t, w)
        turf = root.lerp(tip, 0.14)
        earth = tools.tint("b09a68").lerp(tools.tint("e6c89a"), fade(9, -22, margin))
        earth = earth.lerp(tools.tint("394754"), shade * 0.87)
        return earth.lerp(turf, fade(-11, 13, margin))

    def banks(self, add):
        # Short transverse sections preserve the narrow wet margin and worn
        # edge of the path without a second nearly coplanar road surface.
        steps = [0, 2.8, 5, 8, 12, 17, 24] + list(range(32, 1850, 16)) + [1900, 2000, 2120, 2320]
        for sign in (-1, 1):
            m = tools.Surface()
            rows = []
            for j in range(-189, 190):
                t = j * 12.0
                row = []
                for gap in steps:
                    w = sign * (shore(t) + gap)
                    x, y, h = point(t, w, altitude(t, w))
                    soil = self.bank_soil(x, y, t, w)
                    wet = tools.tint("83aca0").lerp(tools.tint("d6c589"), fade(0, 6, gap))
                    pigment = wet.lerp(soil, fade(0.7, 12, gap))
                    row.append(m.add((x, y, h), pigment))
                rows.append(row)
            m.connect(rows, closed=False)
            add(m, "Meadow")

    def grasses(self, add, anchors):
        rng = Random(24891)
        # Independent bend cells, grouped into meshes below the 16-bit GLB
        # index limit. Each tile remains separately selectable in Blender.
        for ix in range(-7, 7):
            for iy in range(-7, 7):
                m = tools.Surface()
                uv = []
                n = 10 if max(abs(ix + 0.5), abs(iy + 0.5)) < 2 else 5
                pitch = 210 / n
                for a in range(n):
                    for b in range(n):
                        cx = ix * 210 + pitch * (a + 0.5) + rng.uniform(-2, 2)
                        cy = iy * 210 + pitch * (b + 0.5) + rng.uniform(-2, 2)
                        t = (0.76 * cx - 0.65 * cy) / 1.0001
                        w = (0.65 * cx + 0.76 * cy) / 1.0001
                        highland = deck(cx, -cy)
                        margin = trail(cx, cy) if highland else distance(t, w)
                        if (
                            (not highland and reserved(cx, -cy, 14))
                            or abs(w) < shore(t) - 11
                            or margin < -29
                        ):
                            continue
                        edge = fade(-16, 21, margin)
                        start = len(m.points)
                        key = len(anchors)
                        # Tips share the direction of a prevailing gust. The three
                        # sections bend by progressively different amounts.
                        breeze = 0.45 * sin(cx * 0.025 + cy * 0.04) + 0.39 * cos(cy * 0.073)
                        for seed in range(16 if n == 10 else 8):
                            # Jitter the root inside a stratum. Large gaps read as
                            # bald spots when the camera shows the bank close up.
                            x = cx + (seed % 4 - 1.5) * pitch / 4 + rng.uniform(-3.55, 3.55)
                            y = (
                                cy
                                + (seed // 4 - (1.5 if n == 10 else 0.5)) * pitch / (4 if n == 10 else 2)
                                + rng.uniform(-3.55, 3.55)
                            )
                            u = (0.76 * x - 0.65 * y) / 1.0001
                            v = (0.65 * x + 0.76 * y) / 1.0001
                            gap = abs(v) - shore(u)
                            if deck(x, -y) != highland:
                                continue
                            dist = trail(x, y) if highland else distance(u, v)
                            if gap < 2.1 or dist < rng.uniform(-15, 9):
                                continue
                            if min((x - 211) ** 2 + (y - 166) ** 2, (x + 211) ** 2 + (y + 166) ** 2) < 38**2:
                                continue
                            if self.occupied(x, y):
                                continue
                            low, high, shade = self.palette(x, y, u, v)
                            coverage = fade(-14, 15, dist)
                            lush = (
                                (0.35 + 0.65 * coverage)
                                * (0.77 + 0.27 * wash(x + 9, y + 23))
                                * (1 - 0.26 * shade)
                            )
                            h = rng.uniform(10.6, 20.0) * lush
                            lean = h * (breeze * 0.53 - 0.34 + rng.uniform(-0.18, 0.19))
                            for _ in range(rng.randint(3, 4) if n == 10 else 3):
                                dx, dy = rng.uniform(-3.2, 3.2), rng.uniform(-2.9, 2.9)
                                foot = V(
                                    (x + dx, y + dy, (LIFT - 0.65 if highland else altitude(u, v)) - 0.58)
                                )
                                height = h * rng.uniform(0.61, 1.17)
                                rise = V((lean + dx * 0.95, dy * 1.11 + 1.2, height))
                                mid = foot + rise * 0.52 + V((1.12, 0.39, 0.412))
                                across = V(
                                    (
                                        rng.uniform(0.73, 1.47) * (0.59 + lush * 0.41),
                                        rng.uniform(-0.84, 0.84),
                                        0,
                                    )
                                )
                                hue = rng.uniform(0.86, 1.09)
                                pigment = low * 0.91
                                fresh = low.lerp(high, 0.53)
                                k = len(m.points)
                                for pt, col, flex in [
                                    (foot - across, pigment, 0),
                                    (foot + across, pigment, 0),
                                    (mid - across * 0.47, fresh, 0.32),
                                    (mid + across * 0.47, fresh, 0.32),
                                    (foot + rise, low.lerp(high, 0.89), 1.0),
                                ]:
                                    m.add(pt, col * hue)
                                    uv.append((flex * lush, key + 0.5))
                                m.faces.extend(((k, k + 1, k + 3, k + 2), (k + 2, k + 3, k + 4)))
                        if edge > 0.25 and abs(w) > shore(t) + 12 and rng.random() < 0.206:
                            petal = rng.choice(["fffcee", "fff7d0", "fffef4", "ffcb32", "fca62d", "b5cfff"])
                            for _ in range(rng.randint(4, 11)):
                                x = cx + rng.uniform(-16, 16)
                                y = cy + rng.uniform(-14, 14)
                                u, v = (0.76 * x - 0.65 * y) / 1.0001, (0.65 * x + 0.76 * y) / 1.0001
                                if deck(x, -y) != highland:
                                    continue
                                if (trail(x, y) if highland else distance(u, v)) < -3 or abs(v) < shore(
                                    u
                                ) + 8:
                                    continue
                                if (
                                    min((x - 211) ** 2 + (y - 166) ** 2, (x + 211) ** 2 + (y + 166) ** 2)
                                    < 40**2
                                ):
                                    continue
                                if self.occupied(x, y):
                                    continue
                                foot = V((x, y, (LIFT - 0.42 if highland else altitude(u, v)) - 0.28))
                                self.flower(m, uv, key, foot, petal, rng, 1.0 - self.light(x, y) * 0.58)
                        if len(m.points) > start:
                            anchors.append((cx, -cy, 0))
                if m.points:
                    assert len(m.points) < 60000
                    add(m, f"Wind grass {ix:+d} {iy:+d}", "rushes", motion=uv)

    @staticmethod
    def flower(m, uv, key, foot, petal, rng, intensity):
        blossom = foot + V((rng.uniform(-3, 2), rng.uniform(-2, 2), rng.uniform(12, 20)))
        start = len(m.points)
        for p in (foot, foot + V((0.81, 0, 0)), blossom):
            m.add(p, "65a340")
        m.faces.append((start, start + 1, start + 2))
        uv.extend([(0, key + 0.5), (0, key + 0.5), (0.73, key + 0.5)])
        angle = rng.random() * tau
        size = rng.uniform(2.02, 3.53)
        center = m.add(blossom, "ffa41b")
        uv.append((0.73, key + 0.5))
        for j in range(5):
            a = angle + j * tau / 5
            u = V((cos(a), 0.84 * sin(a), 0.22 + 0.34 * sin(a))) * size
            v = V((-0.41 * sin(a), 0.38 * cos(a), 0.18 * cos(a))) * size
            k = len(m.points)
            for dp in (u * 0.52 - v, u - v * 0.56, u + v * 0.56, u * 0.52 + v):
                m.add(blossom + dp, tools.tint(petal) * intensity)
                uv.append((0.73, key + 0.5))
            m.faces.extend(((center, k, k + 1), (center, k + 1, k + 2), (center, k + 2, k + 3)))
