"""Moonford lotus keep, healing spring and three neutral guardians."""

from math import cos, sin, tau

import models as tools


def build(finish, soft):
    for name in ("lotus", "spring", "rabbit", "stag", "terrapin"):
        tools.reset()
        m = tools.Surface()

        def oval(p, scale, c, m=m):
            soft(m, p, scale, c, 9, 5)

        if name in ("lotus", "spring"):
            keep = name == "lotus"
            m.loft(
                [
                    (0, 0, -0.08, 1.0, 1.0),
                    (0, 0, 0.06, 1.0, 1.0),
                    (0, 0, 0.13, 0.92, 0.92),
                    (0, 0, 0.18, 0.86, 0.86),
                ],
                ["34426a", "97776a", "f5d099", "4badae"],
                16,
            )
            for i in range(12):
                a = tau * i / 12

                def q(d, h, a=a):
                    return (cos(a) * d, sin(a) * d, h)

                h = (1.24 if keep else 0.31) * (1 if i % 2 else 0.74)
                m.sweep(
                    [q(0.25, 0.14), q(0.57, 0.18 + h * 0.13), q(0.8, 0.17 + h * 0.47), q(0.95, 0.17 + h)],
                    [0.09, 0.23, 0.18, 0.01],
                    ["157680", "74cfca", "ffe59d", "ffffea"],
                    7,
                    0.52,
                    (-sin(a), cos(a), 0),
                )
            if keep:
                m.loft(
                    [
                        (0, 0, 0.4, 0.02, 0.02),
                        (0, 0, 1.16, 0.43, 0.43),
                        (0, 0, 1.48, 0.37, 0.37),
                        (0, 0, 2.09, 0.008, 0.008),
                    ],
                    ["e2773a", "ffcb55", "fff5ac", "ffffff"],
                    6,
                )
            else:
                oval((0, 0, 0.16), (0.61, 0.61, 0.045), "82fffa")
        else:
            bunny = name == "rabbit"
            deer = name == "stag"
            fur = "ffd4bd" if bunny else "75afbb" if deer else "64cf97"
            neck = 0.96 if bunny else 1.27 if deer else 0.44
            oval((0, 0.06, 0.45 if not deer else 0.67), (0.48, 0.59, 0.43), fur)
            oval((0, -0.37, neck), (0.44, 0.39, 0.41), fur)
            oval((0, -0.66, neck - 0.10), (0.25, 0.14, 0.135), "ffedcd")
            oval((0, -0.785, neck - 0.04), (0.063, 0.036, 0.05), "502d45")
            for s in (-1, 1):
                oval((0.211 * s, -0.697, neck + 0.044), (0.06, 0.051, 0.088), "302336")
                oval((0.196 * s, -0.743, neck + 0.071), (0.022, 0.013, 0.026), "fffada")
                for y in (-0.25, 0.36):
                    m.sweep(
                        [(0.26 * s, y, 0.03), (0.26 * s, y, 0.17), (0.29 * s, y, 0.58)],
                        [0.11, 0.105, 0.138],
                        ["63456c", fur, fur],
                        7,
                    )
                if bunny:
                    for y, w, c in [(-0.32, 0.141, "fff1e1"), (-0.43, 0.078, "ed6882")]:
                        m.sweep(
                            [(0.18 * s, y, 1.18), (0.27 * s, y, 1.58), (0.37 * s, y, 1.89)],
                            [0.07, w, 0.02],
                            c,
                            8,
                            0.7,
                        )
                    oval((0.29 * s, -0.634, 0.86), (0.077, 0.028, 0.043), "fa7486")
                if deer:
                    m.sweep(
                        [(0.13 * s, -0.3, 1.49), (0.44 * s, -0.33, 1.77), (0.57 * s, -0.28, 2.2)],
                        [0.11, 0.073, 0.015],
                        ["174d64", "4cd9d0", "ffec9b"],
                        7,
                    )
                    m.sweep([(0.4 * s, -0.34, 1.74), (0.24 * s, -0.36, 2.02)], [0.06, 0.005], "fcdc81", 6)
                    m.sweep(
                        [(0.25 * s, -0.32, 1.43), (0.55 * s, -0.36, 1.62), (0.69 * s, -0.33, 1.67)],
                        [0.064, 0.14, 0.01],
                        fur,
                        6,
                    )
            if bunny:
                oval((0, 0.61, 0.58), (0.22, 0.22, 0.22), "fffdfa")
                oval((0, -0.32, 1.37), (0.154, 0.143, 0.131), "eb3f67")
            if deer:
                for i in range(6):
                    oval((0.36 * (-1) ** i, 0.06 + 0.124 * i, 0.83), (0.066, 0.08, 0.06), "ffe8b9")
                oval((0, -0.73, 1.48), (0.07, 0.065, 0.122), "ffe889")
            if name == "terrapin":
                m.loft(
                    [
                        (0, 0.15, 0.28, 0.61, 0.65),
                        (0, 0.15, 0.42, 0.69, 0.69),
                        (0, 0.15, 0.81, 0.54, 0.56),
                        (0, 0.15, 1, 0.21, 0.21),
                    ],
                    ["323b5d", "ecb663", "2c7887", "6dcba5"],
                    12,
                )
                for i in range(9):
                    a = i * tau / 9
                    m.sweep(
                        [
                            (0, 0.15, 0.86),
                            (0.28 * cos(a), 0.15 + 0.28 * sin(a), 1.04),
                            (0.56 * cos(a), 0.15 + 0.56 * sin(a), 1.38),
                        ],
                        [0.05, 0.185, 0.005],
                        ["a52562", "ed6686", "ffe7cd"],
                        7,
                        0.6,
                    )
                oval((0, 0.15, 1.13), (0.22, 0.22, 0.21), "fff082")
        finish(m, name.title())
        tools.save(name)


def vanguard(finish, soft):
    """A broad-shouldered captain with a crested helmet and two banner tails."""
    tools.reset()
    m = tools.Surface()
    gilt = "ffca64"
    dark = "253052"
    for s in (-1, 1):
        m.loft(
            [
                (s * 0.21, 0, 0, 0.205, 0.256),
                (s * 0.21, 0, 0.21, 0.188, 0.201),
                (s * 0.18, 0, 0.55, 0.132, 0.15),
            ],
            [dark, "655153", dark],
            7,
        )
        m.sweep(
            [(s * 0.32, 0.19, 0.56), (s * 0.57, 0.34, 1.2), (s * 0.77, 0.48, 1.45)],
            [0.055, 0.16, 0.008],
            [dark, "ffecbe", gilt],
            6,
            0.43,
        )
    m.loft(
        [
            (0, 0, 0.32, 0.49, 0.38),
            (0, 0, 0.48, 0.54, 0.41),
            (0, 0, 0.81, 0.41, 0.3),
            (0, 0, 0.94, 0.35, 0.32),
        ],
        [gilt, "f2f7ff", "b4c6d1", gilt],
        8,
    )
    for s in (-1, 1):
        soft(m, (s * 0.47, -0.01, 0.71), (0.245, 0.258, 0.245), gilt, 8, 4)
        soft(m, (s * 0.48, -0.16, 0.53), (0.16, 0.186, 0.187), dark, 7, 4)
        m.sweep(
            [(s * 0.35, -0.26, 0.88), (s * 0.08, -0.415, 0.67), (0, -0.423, 0.54)],
            [0.048, 0.065, 0.01],
            gilt,
            6,
        )
    soft(m, (0, -0.045, 1.14), (0.416, 0.40, 0.378), dark, 10, 5)
    for s in (-1, 1):
        soft(m, (s * 0.157, -0.416, 1.12), (0.064, 0.046, 0.085), "fff7be", 6, 4)
    m.loft(
        [
            (0, 0, 1.21, 0.526, 0.537),
            (0, 0, 1.29, 0.556, 0.545),
            (0, 0, 1.475, 0.285, 0.263),
            (0, 0, 1.54, 0.16, 0.159),
        ],
        [dark, gilt, "f6ffff", gilt],
        10,
    )
    for s in (-1, 1):
        m.sweep(
            [(0, -0.46, 1.31), (s * 0.245, -0.36, 1.54), (s * 0.387, -0.295, 1.79)],
            [0.086, 0.101, 0.012],
            ["b57533", gilt, "fff1a6"],
            6,
            0.42,
        )
    finish(m, "Gate captain")
    tools.save("vanguard")
