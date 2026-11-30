"""The test functions of the fixtures, in one text for every number type.

`value(name, t, exp, sin)` gives f(t); `derivative(name, t, exp, cos)` gives f'(t) (used only for the
scale of the sampling error). With mpmath numbers and mpmath.exp / mpmath.sin they are the route O
values; with numpy float64 or float32 scalars and numpy.exp / numpy.sin they are the straight float
values that set the tolerance factors. tests/common/mod.rs holds the same formulas in Rust
(`common::func`); keep the two texts equal. Every constant is exact in f32.
"""

NAMES = ["const3", "line", "poly5", "exp", "runge", "nearpole", "abs", "osc"]

# Where each function is sampled for coeffs.tsv and adaptive.tsv: (a, b) pairs.
INTERVALS = {
    "const3": [(-1.0, 1.0)],
    "line": [(-1.0, 1.0), (0.0, 4.0)],
    "poly5": [(-1.0, 1.0)],
    "exp": [(-1.0, 1.0), (0.0, 4.0)],
    "runge": [(-1.0, 1.0)],
    "nearpole": [(-1.0, 1.0)],
    "abs": [(-1.0, 1.0)],
    "osc": [(0.0, 2.0), (1000.0, 1001.0)],
}

POLE = 1.0625  # nearpole: 1 / (1.0625 - t), a pole just to the right of [-1, 1]


def value(name, t, exp, sin):
    if name == "const3":
        return t * 0 + 3
    if name == "line":
        return 2 * t - 1
    if name == "poly5":
        return ((t * t - 2) * t * t + 0.5) * t  # t^5 - 2 t^3 + 0.5 t
    if name == "exp":
        return exp(t)
    if name == "runge":
        return 1 / (1 + 25 * t * t)
    if name == "nearpole":
        return 1 / (POLE - t)
    if name == "abs":
        return abs(t)
    if name == "osc":
        return sin(6 * t)
    raise ValueError(name)


def derivative(name, t, exp, cos):
    if name == "const3":
        return t * 0
    if name == "line":
        return t * 0 + 2
    if name == "poly5":
        return (5 * t * t - 6) * t * t + 0.5
    if name == "exp":
        return exp(t)
    if name == "runge":
        d = 1 + 25 * t * t
        return -50 * t / (d * d)
    if name == "nearpole":
        return 1 / ((POLE - t) * (POLE - t))
    if name == "abs":
        return t * 0 + 1
    if name == "osc":
        return 6 * cos(6 * t)
    raise ValueError(name)
