import re, subprocess, sys, os
ROOT = os.getcwd()
sys.path.insert(0, ROOT + "/tools")
import check_pages as cp
B = cp.B
fm = open("docs/pages/functions.md", encoding="utf-8").read()
secs = {}
for m in re.finditer(r"^### (\w+)\n(.*?)(?=^### |^## |^---)", fm, re.M | re.S):
    secs[m.group(1)] = m.group(2)


def part(name, key):
    m = re.search(r"\*\*" + key + r":\*\*\s*(.*?)\s*(?:  )?\n(?=\*\*|\Z)", secs[name] + "\n", re.S)
    return " ".join(m.group(1).split())


stub = open("python/pyrmathcheb/__init__.pyi", encoding="utf-8").read()
sigs = {}
for m in re.finditer(r"^def (\w+)\((.*?)\) -> (\w+(?:\[[^\]]*\])?(?: \| None)?): \.\.\.", stub, re.M | re.S):
    sigs[m.group(1)] = (m.group(2), m.group(3))


def sig(n):
    a, r = sigs[n]
    a = " ".join(a.split()).rstrip(",")
    return f"def {n}({a}) -> {r}"


def row(n, t, u, m, l):
    return f"| `{n}` | `{t}` | {u} | {m} | {l} |"


IV = row("interval", "tuple[float, float]", "unit of x", "The range `(a, b)` that the series covers.", "Both ends finite. `a < b`.")


def C(n="coeffs", extra=""):
    return row(n, "Sequence[float]", "unit of the curve", "The series. Each number is one Chebyshev coefficient. The first is the term of order 0." + extra, "1 to 4097 numbers. Each finite.")


def O(rule, n="out", lim="Length rule in the meaning."):
    return row(n, "MutableSequence[float]", "unit of the curve", "An empty list that the function fills. " + rule, lim)


def X(n, m, l="Finite. Best accuracy from -1 to 1."):
    return row(n, "float", "none", m, l)


def T(n="t"):
    return row(n, "float", "unit of x", "The point where you read the series.", "Finite. Best accuracy from `a` to `b`.")


def W(rule):
    return row("work", "MutableSequence[float]", "none", "A spare list for the function. " + rule, "Length rule in the meaning.")


F = row("f", "Callable[[float], float]", "unit of the curve", "Your function. The package calls it at each point.", "Must return a finite number at each point.")


def VALS(k):
    return row("values", "Sequence[float]", "unit of the curve", f"Readings of the function at the {k}-kind points, in rising order.", "1 to 4097 numbers. Each finite.")


def EMPTY(x):
    return ("EmptySliceError", "ValueError", f"`{x}` is empty.", f"Give `{x}` at least one number.")


def BIG(x):
    return ("TooLargeError", "ValueError", f"`{x}` has more than 4097 numbers.", f"Give `{x}` at most 4097 numbers.")


def FIN(x):
    return ("InvalidInputError", "ValueError", f"{x} holds a number that is not finite (NaN or infinity).", "Replace it with a finite number.")


def LEN(x, r):
    return ("LengthMismatchError", "ValueError", f"`{x}` has the wrong length ({r}).", f"Make `{x}` the right length.")


def SHORT(x, r):
    return ("SliceTooShortError", "ValueError", f"`{x}` is too short ({r}).", f"Make `{x}` longer.")


IVE = ("InvalidInputError", "ValueError", "The interval has a non-finite end, or `a` is not below `b`.", "Give finite ends with `a < b`.")
PTS_ERR = [EMPTY("out"), BIG("out")]
CE = [EMPTY("coeffs"), BIG("coeffs"), FIN("`coeffs`")]
DEMO = "c = [1.0, 2.0, 3.0]\niv = (0.0, 2.0)\n"
IMP = "import pyrmathcheb as rc\n\n"

FN = []


def add(name, plain, inputs, result, errors, example, method=None):
    FN.append(dict(name=name, plain=plain, inputs=inputs, result=result, errors=errors, example=example, method=method))


def P(n):
    return part(n, "In plain words")


def M(n):
    return part(n, "Method")


def pts(n, ends, ex):
    add(n, None, [O("Its length n is the number of points.", lim="1 to 4097 numbers.")], f"`None`. The function fills `out` with n points of the unit interval, from -1 up to 1. The ends are {ends}. The points have no unit.", PTS_ERR, ex)


pts("chebyshev_points_first", "not included", IMP + "out = [0.0] * 4\nrc.chebyshev_points_first(out)\nprint(\" \".join(f\"{p:.4f}\" for p in out))\n")
pts("chebyshev_points_second", "included", IMP + "out = [0.0] * 4\nrc.chebyshev_points_second(out)\nprint(\" \".join(f\"{p:.4f}\" for p in out))\n")


def TR(k):
    return [VALS(k), O("Same length as `values`.", "coeffs")]


TE = [EMPTY("values"), BIG("values"), FIN("`values`"), LEN("coeffs", "it must equal the length of `values`")]
add("values_to_coeffs", None, TR("second"), "`None`. The function fills `coeffs` with the series, in the unit of the curve.", TE,
    IMP + "values = [1.0, 0.0, 1.0]  # x * x at the points -1, 0, 1\ncoeffs = [0.0] * 3\nrc.values_to_coeffs(values, coeffs)\nprint(coeffs)\n")
add("values_first_to_coeffs", None, TR("first"), "`None`. The function fills `coeffs` with the series, in the unit of the curve.", TE,
    IMP + "values = [-1.0, 0.0, 1.0]\ncoeffs = [0.0] * 3\nrc.values_first_to_coeffs(values, coeffs)\nprint(\" \".join(f\"{c:.4f}\" for c in coeffs))\n")


def TV():
    return [C(), O("Same length as `coeffs`.", "values")]


TVE = [EMPTY("coeffs"), BIG("coeffs"), FIN("`coeffs`"), LEN("values", "it must equal the length of `coeffs`")]
add("coeffs_to_values", None, TV(), "`None`. The function fills `values` with readings at the second-kind points, in the unit of the curve.", TVE,
    IMP + "coeffs = [0.5, 0.0, 0.5]\nvalues = [0.0] * 3\nrc.coeffs_to_values(coeffs, values)\nprint(values)\n")
add("coeffs_to_values_first", None, TV(), "`None`. The function fills `values` with readings at the first-kind points, in the unit of the curve.", TVE,
    IMP + "coeffs = [0.0, 1.0, 0.0]\nvalues = [0.0] * 3\nrc.coeffs_to_values_first(coeffs, values)\nprint(\" \".join(f\"{v:.4f}\" for v in values))\n")
add("eval_series", None, [C(), X("x", "The point where you read the series.")], "`float`: the value of the series at `x`, in the unit of the curve.", CE + [FIN("`x`")],
    IMP + "print(f\"{rc.eval_series([1.0, 2.0, 3.0], 0.5):.6f}\")\n")
add("eval_series_on", None, [IV, C(), T()], "`float`: the value of the series at `t`, in the unit of the curve.", [IVE] + CE + [FIN("`t`")],
    IMP + "print(f\"{rc.eval_series_on((0.0, 2.0), [1.0, 2.0, 3.0], 1.5):.6f}\")\n")
add("barycentric_weights_second", None, [O("Its length n is the number of points.", lim="1 to 4097 numbers.")], "`None`. The function fills `out` with n weights, one for each second-kind point. The weights have no unit.", PTS_ERR,
    IMP + "out = [0.0] * 4\nrc.barycentric_weights_second(out)\nprint(out)\n")
add("barycentric_weights_first", None, [O("Its length n is the number of points.", lim="1 to 4097 numbers.")], "`None`. The function fills `out` with n weights, one for each first-kind point. The weights have no unit.", PTS_ERR,
    IMP + "out = [0.0] * 3\nrc.barycentric_weights_first(out)\nprint(\" \".join(f\"{w:.4f}\" for w in out))\n")
BE = [EMPTY("values"), BIG("values"), FIN("`values` or `x`")]
add("barycentric_eval", None, [VALS("second"), X("x", "The point to read.")], "`float`: the value of the curve at `x`, in the unit of the curve. At a point, you get that reading.", BE,
    IMP + "print(f\"{rc.barycentric_eval([1.0, 0.0, 1.0], 0.5):.6f}\")\n")
add("barycentric_eval_first", None, [VALS("first"), X("x", "The point to read.")], "`float`: the value of the curve at `x`, in the unit of the curve. At a point, you get that reading.", BE,
    IMP + "print(f\"{rc.barycentric_eval_first([-1.0, 0.0, 1.0], 0.5):.6f}\")\n")
add("from_fn", None, [F, IV, O("Its length n is the number of terms.", "coeffs", "1 to 4097 numbers."), W("Its length must be at least n.")], "`None`. The function fills `coeffs` with n coefficients, in the unit of the curve.",
    [IVE, EMPTY("coeffs"), BIG("coeffs"), SHORT("work", "its length must be at least the length of `coeffs`"), FIN("the value of `f`"), ("(your own)", "Exception", "`f` raises an exception.", "The package raises it again. Correct `f`.")],
    IMP + "coeffs = [0.0] * 5\nwork = [0.0] * 5\nrc.from_fn(lambda t: t * t, (0.0, 2.0), coeffs, work)\nprint(\" \".join(f\"{c:.4f}\" for c in coeffs))\n")
add("from_fn_adaptive", None, [F, IV, row("tol", "float", "unit of the curve", "The error that you accept.", "Above 0 and below 1."),
                               O("It holds the series. Its length is the largest size that you allow: 17, 33, 65 and so on up to 4097.", "coeffs", "At least 33 numbers."), W("It must be as long as `coeffs`.")],
    "`int`: the number of terms that it kept. The first terms of `coeffs` hold the series, in the unit of the curve.",
    [IVE, FIN("the value of `f`"), ("InvalidInputError", "ValueError", "`tol` is not above 0 and below 1.", "Give a `tol` from 0 to 1, not including the ends."), SHORT("coeffs", "at least 33 numbers"), SHORT("work", "it must hold the largest size that fits in `coeffs`"), ("NoConvergenceError", "ArithmeticError", "No size up to the length of `coeffs` meets `tol`.", "Give a longer `coeffs` and `work`, or a larger `tol`.")],
    IMP + "coeffs = [0.0] * 33\nwork = [0.0] * 33\nn = rc.from_fn_adaptive(lambda t: t * t, (0.0, 2.0), 1e-12, coeffs, work)\nprint(n, f\"{coeffs[0]:.4f}\")\n")
DE = [IVE] + CE
add("derivative", None, [IV, C(), O("Same length as `coeffs`.")], "`None`. The function fills `out` with the series of the slope. The last number is zero. The unit is the curve unit per unit of x.", DE + [LEN("out", "it must equal the length of `coeffs`")],
    IMP + DEMO + "out = [0.0] * 3\nrc.derivative(iv, c, out)\nprint(out)\n")
add("integral", None, [IV, C(), O("One more than the length of `coeffs`.")], "`None`. The function fills `out` with the series of the running area. The area at the left end is zero. The unit is the curve unit times the x unit.", DE + [LEN("out", "it must be one more than the length of `coeffs`")],
    IMP + DEMO + "out = [0.0] * 4\nrc.integral(iv, c, out)\nprint(out)\n")
add("definite_integral", None, [IV, C()], "`float`: the area from `a` to `b`. The unit is the curve unit times the x unit.", DE,
    IMP + DEMO + "print(f\"{rc.definite_integral(iv, c):.6f}\")\n")
add("series_add", None, [C("a"), C("b", " The length may differ from `a`."), O("Its length is the longer length of `a` and `b`.")], "`None`. The function fills `out` with the sum series.",
    [EMPTY("a` or `b"), BIG("a` or `b"), FIN("`a` or `b`"), LEN("out", "it must equal the longer of the two lengths")],
    IMP + "out = [0.0] * 3\nrc.series_add([1.0, 2.0], [0.5, 0.5, 0.5], out)\nprint(out)\n")
add("series_multiply", None, [C("a"), C("b"), O("Its length is 1 to 4097. The product needs `len(a) + len(b) - 1` numbers. The function drops terms that do not fit.", lim="1 to 4097 numbers.")], "`None`. The function fills `out` with the product series.",
    [EMPTY("a`, `b` or `out"), BIG("a`, `b` or `out"), FIN("`a` or `b`")],
    IMP + "out = [0.0] * 3\nrc.series_multiply([1.0, 1.0], [1.0, 1.0], out)\nprint(out)\n")
add("roots", None, [IV, C(extra=" Not all zero. The degree must be at most 256."), O("It must hold at least d numbers, where d is the degree of the series."), W("It must hold at least `d * d + 2 * d` numbers.")],
    "`int`: the number of real roots found. The first numbers of `out` hold the roots, in rising order, in the unit of x.",
    [IVE] + CE + [("InvalidInputError", "ValueError", "All numbers of `coeffs` are zero.", "Give a series that is not zero."), ("TooLargeError", "ValueError", "The degree is above 256.", "Give a series of lower degree."), SHORT("out", "it must hold d numbers"), SHORT("work", "it must hold `d * d + 2 * d` numbers"), ("NoConvergenceError", "ArithmeticError", "The eigenvalue step did not finish.", "Check the series. Try a smaller interval.")],
    IMP + "# The series is x * x - 0.25 on [-1, 1].\nout = [0.0] * 2\nwork = [0.0] * 8\nn = rc.roots((-1.0, 1.0), [0.25, 0.0, 0.5], out, work)\nprint(n, [f\"{r:.4f}\" for r in out[:n]])\n")
add("hessenberg_eigenvalues", None, [row("h", "MutableSequence[float]", "none", "The table, row by row, as n times n numbers. The function changes it.", "Length `n * n`. Numbers on and above the first lower diagonal are finite."), row("n", "int", "none", "The size of the table.", "1 to 256."), O("Length n. It gets the real parts.", "re"), O("Length n. It gets the imaginary parts.", "im")],
    "`None`. The function fills `re` and `im` with the eigenvalues. It changes `h`.",
    [EMPTY("h"), ("TooLargeError", "ValueError", "`n` is above 256.", "Give `n` of at most 256."), LEN("h` or `re` or `im", "`h` needs `n * n` numbers, `re` and `im` need `n`"), FIN("`h`"), ("NoConvergenceError", "ArithmeticError", "The iteration did not finish in 30 times `n` steps.", "Check the table.")],
    IMP + "h = [2.0, 0.0, 0.0, 3.0]\nre = [0.0] * 2\nim = [0.0] * 2\nrc.hessenberg_eigenvalues(h, 2, re, im)\nprint(sorted(re), im)\n")
# functions that are not in docs/pages/functions.md
add("series_multiply_x", "Multiplies a series by x. Use it when you build a series one term at a time.", [C(), O("One more than the length of `coeffs`.")], "`None`. The function fills `out` with the series of `x` times the curve.", [EMPTY("coeffs"), BIG("coeffs"), FIN("`coeffs`"), LEN("out", "it must be one more than the length of `coeffs`")],
    IMP + "out = [0.0] * 3\nrc.series_multiply_x([1.0, 2.0], out)\nprint(out)\n", "It uses the rule that x times a Chebyshev term is half the sum of two neighbour terms.")
add("series_from_monomial", "Turns a polynomial in powers of x into a Chebyshev series. Use it when you have the usual coefficients `a0 + a1 x + a2 x^2`.", [row("a", "Sequence[float]", "unit of the curve", "The coefficients of the powers of x, from the power 0 up.", "1 to 4097 numbers. Each finite."), O("Same length as `a`.")], "`None`. The function fills `out` with the Chebyshev coefficients.", [EMPTY("a"), BIG("a"), FIN("`a`"), LEN("out", "it must equal the length of `a`")],
    IMP + "out = [0.0] * 3\nrc.series_from_monomial([0.0, 0.0, 1.0], out)  # x * x\nprint(out)\n", "It writes each power of x as a Chebyshev series and adds them.")
add("series_to_monomial", "Turns a Chebyshev series into a polynomial in powers of x. Use it when you need the usual coefficients `a0 + a1 x + a2 x^2`.", [C(), O("Same length as `coeffs`."), W("It must hold at least `2 * len(coeffs)` numbers.")], "`None`. The function fills `out` with the coefficients of the powers of x, from the power 0 up.", [EMPTY("coeffs"), BIG("coeffs"), FIN("`coeffs`"), LEN("out", "it must equal the length of `coeffs`"), SHORT("work", "it must hold `2 * len(coeffs)` numbers")],
    IMP + "out = [0.0] * 3\nwork = [0.0] * 6\nrc.series_to_monomial([0.5, 0.0, 0.5], out, work)\nprint(out)\n", "It writes each Chebyshev term as a power series with the recurrence of the Chebyshev polynomials and adds them.")
add("derivative_at", "Tells you the slope of a curve at one point. Use it when you need the slope at `t` and not the whole slope series.", [IV, C(), T()], "`float`: the slope at `t`. The unit is the curve unit per unit of x.", [IVE] + CE + [FIN("`t`")],
    IMP + "print(f\"{rc.derivative_at((0.0, 2.0), [1.0, 2.0, 3.0], 1.0):.6f}\")\n", "It builds the slope series, then reads it at `t` with the Clenshaw method.")
add("derivative_n", "Gives you the series of the m-th slope of a curve. Use it for the second slope (m = 2), the third slope (m = 3) and so on.", [IV, C(), row("m", "int", "none", "The order of the derivative.", "From 0 up. The largest order is 256."), O("Same length as `coeffs`.")], "`None`. The function fills `out` with the series of the m-th derivative.", DE + [("TooLargeError", "ValueError", "`m` is above 256.", "Give `m` of at most 256."), LEN("out", "it must equal the length of `coeffs`")],
    IMP + DEMO + "out = [0.0] * 3\nrc.derivative_n(iv, c, 2, out)\nprint(out)\n", "It applies the derivative recurrence m times.")
add("integral_between", "Tells you the area under a curve between two points `u` and `v`. Use it when you need the area of a part of the interval.", [IV, C(), X("u", "The start of the part.", "Finite. Best from `a` to `b`."), X("v", "The end of the part.", "Finite. Best from `a` to `b`.")], "`float`: the area from `u` to `v`. The unit is the curve unit times the x unit.", [IVE] + CE + [FIN("`u` or `v`")],
    IMP + "print(f\"{rc.integral_between((0.0, 2.0), [1.0, 2.0, 3.0], 0.5, 1.5):.6f}\")\n", "It builds the area series, then subtracts its value at `u` from its value at `v`.")
add("clenshaw_curtis_weights", "Gives you the weights of the Clenshaw-Curtis rule for n second-kind points. Multiply each weight by the reading at its point and add. The sum is the area.", [O("Its length n is the number of points.", lim="1 to 4097 numbers.")], "`None`. The function fills `out` with n weights. They add up to 2, the length of the unit interval.", PTS_ERR,
    IMP + "out = [0.0] * 3\nrc.clenshaw_curtis_weights(out)\nprint(\" \".join(f\"{w:.4f}\" for w in out))\n", "It uses the closed formula for the weights of the Clenshaw-Curtis rule.")
add("fejer_weights", "Gives you the weights of the Fejer rule for n first-kind points. Multiply each weight by the reading at its point and add. The sum is the area.", [O("Its length n is the number of points.", lim="1 to 4097 numbers.")], "`None`. The function fills `out` with n weights. They add up to 2, the length of the unit interval.", PTS_ERR,
    IMP + "out = [0.0] * 3\nrc.fejer_weights(out)\nprint(\" \".join(f\"{w:.4f}\" for w in out))\n", "It uses the closed formula for the weights of the first Fejer rule.")

GROUPS = [("Chebyshev points of the first and second kind", ["chebyshev_points_first", "chebyshev_points_second"]),
          ("Coefficients from values, and back", ["values_to_coeffs", "coeffs_to_values", "values_first_to_coeffs", "coeffs_to_values_first"]),
          ("Approximation of a Python function", ["from_fn", "from_fn_adaptive"]),
          ("Series evaluation", ["eval_series", "eval_series_on"]),
          ("Barycentric interpolation", ["barycentric_weights_first", "barycentric_weights_second", "barycentric_eval", "barycentric_eval_first"]),
          ("Derivatives", ["derivative", "derivative_at", "derivative_n"]),
          ("Integrals", ["integral", "definite_integral", "integral_between"]),
          ("Quadrature weights", ["clenshaw_curtis_weights", "fejer_weights"]),
          ("Series sums and products", ["series_add", "series_multiply", "series_multiply_x"]),
          ("Conversion to and from powers of x", ["series_from_monomial", "series_to_monomial"]),
          ("Real roots and eigenvalues", ["roots", "hessenberg_eigenvalues"])]
byname = {f["name"]: f for f in FN}
assert set(byname) == {n for _, g in GROUPS for n in g} == {n for n in sigs if not n.endswith("_f32")}, set(sigs) ^ set(byname)


def run(code):
    r = subprocess.run([sys.executable, "-c", code], env=os.environ | {"PYTHONPATH": ROOT + "/python"}, capture_output=True, text=True, timeout=30)
    assert r.returncode == 0, (code, r.stderr)
    return r.stdout


out = []
w = out.append
w("# pyrmathcheb\n")
w(cp.LANGUAGES + "\n")
intro = re.search(r"^## In plain words\n\n(.*?)\n\n## ", fm, re.M | re.S).group(1)
w(intro + "\n")
w("`pyrmathcheb` is the Python package of this library. You do not need to know Rust.\n")
w("## Install\n")
w("```sh\npip install pyrmathcheb\n```\n")
w("The package needs Python 3.11 or later. A wheel has no runtime dependency and needs no compiler.\n")
w("We build wheels for these platforms:\n\n- Linux (manylinux_2_28): x86_64 and aarch64.\n- macOS: x86_64 and arm64.\n- Windows: AMD64.\n")
w(f"For a build from source, read the [install instructions]({B}docs/python.md#install). The page [docs/python.md]({B}docs/python.md) also holds the technical notes for the package. Read also the [install guide]({B}docs/python-install.md), the [wheel notes]({B}docs/python-wheels.md) and the [notes for Python users]({B}docs/python-notes.md).\n")
w("Import the package like this:\n\n```python\nimport pyrmathcheb as rc\n```\n")
w("## Quick start\n")
w("This program approximates `t * t` on the interval `[0, 2]`. Then it reads and integrates the series.\n")
q1 = "import pyrmathcheb as rc\n\ninterval = (0.0, 2.0)\ncoeffs = [0.0] * 33\nwork = [0.0] * 33\nlength = rc.from_fn_adaptive(lambda t: t * t, interval, 1e-12, coeffs, work)\nseries = coeffs[:length]\nprint(f\"value at 1.5: {rc.eval_series_on(interval, series, 1.5):.6f}\")\nprint(f\"integral: {rc.definite_integral(interval, series):.6f}\")\n"
w(f"```python\n{q1}```\n")
w(f"The program prints this output:\n\n```text\n{run(q1)}```\n")
w("This program shows an error. An empty list is not a series, so the function raises `EmptySliceError`.\n")
q2 = "import pyrmathcheb as rc\n\ntry:\n    rc.eval_series([], 0.5)\nexcept rc.EmptySliceError as error:\n    print(f\"{type(error).__name__}: {error.name}\")\n"
w(f"```python\n{q2}```\n")
w(f"The program prints this output:\n\n```text\n{run(q2)}```\n")
w("## Functions\n")
w("Each function below uses `float` (64 bits). Each function also has a 32-bit form with the suffix `_f32`. The `_f32` form has the same call and rounds its inputs to 32 bits. Section [Number types](#number-types) tells more.\n")
w("Words to know: the **interval** is the range of inputs, from `a` to `b`. A **series** is a list of numbers (coefficients) that stands for a curve. **Chebyshev points** are places on the interval where you read the curve. A **work list** is a spare list that you give to a function for its own use.\n")
w("| Group | Functions |\n|---|---|")
for g, ns in GROUPS:
    w(f"| {g} | " + ", ".join(f"[`{n}`](#{n})" for n in ns) + " |")
w("")
for g, ns in GROUPS:
    for n in ns:
        f = byname[n]
        w(f"### `{n}`\n")
        w(f"- **In plain words:** {f['plain'] or P(n)}")
        w(f"- **Call:** `{sig(n)}`; the 32-bit form is `{n}_f32`.")
        w("- **Inputs:**\n")
        w("  | Name | Type | Unit | Meaning | Limits |\n  |---|---|---|---|---|")
        for r_ in f["inputs"]:
            w("  " + r_)
        w("")
        w(f"- **Result:** {f['result']}")
        w("- **Errors:**")
        for cls, base, cause, fixit in f["errors"]:
            who = "Your own exception class" if cls == "(your own)" else f"`{cls}` (also `{base}`)"
            w(f"  - {who}: {cause} {fixit}")
        w("- **Example:**\n")
        code = f["example"]
        w("  ```python\n" + "".join(("  " + l if l else "") + "\n" for l in code.splitlines()) + "  ```\n")
        w("  Output:\n\n  ```text\n" + "".join("  " + l + "\n" for l in run(code).splitlines()) + "  ```\n")
        w(f"- **Method:** {f['method'] or M(n)}\n")
w("## Errors\n")
w("`ChebError` is the base class of all numeric errors. Each error class is also a built-in class, so `except ValueError` catches most of them. The table gives the class, its meaning and its built-in base class.\n")
w("| Exception | Meaning | Also a subclass of |\n|---|---|---|")
for a in ["| `InvalidInputError` | An input value is not valid. | `ValueError` |", "| `TooLargeError` | A length or order exceeds a limit. | `ValueError` |", "| `LengthMismatchError` | Lengths differ. | `ValueError` |", "| `SliceTooShortError` | An array is too short. | `ValueError` |", "| `EmptySliceError` | An array is empty. | `ValueError` |", "| `NoConvergenceError` | A method did not converge. | `ArithmeticError` |", "| `NullPointerError` | A null pointer has a positive length. | `ValueError` |", "| `PanicError` | The C library caught a Rust panic. | |", "| `UnknownError` | The error kind is unknown. | |"]:
    w(a)
w("")
w("Each error has these attributes: `kind_name` (the kind as text), `name` (the argument that is wrong), `reason` (a sentence), and `position`, `expected`, `found`, `index`, `expected_value`, `found_value` (each a number or `None`).\n")
e3 = "import pyrmathcheb as rc\n\ntry:\n    rc.derivative((0.0, 1.0), [1.0, 2.0], [0.0])\nexcept rc.ChebError as error:\n    print(type(error).__name__, error.kind_name, error.name)\n    print(isinstance(error, ValueError))\n    print(error.expected, error.found)\n"
w(f"```python\n{e3}```\n")
w(f"The program prints this output:\n\n```text\n{run(e3)}```\n")
w("If your Python function raises an exception, the package raises that exception again. The import raises `LibraryNotFoundError`, a subclass of `OSError`, if the C library is missing.\n")
w("## Number types\n")
w("- An interval is a tuple `(a, b)` with finite ends and `a < b`.\n- Input arrays accept any sequence of floats.\n- Output and work arrays must be mutable sequences, such as lists. You supply the size of each one.\n- Each function has a 32-bit form with the suffix `_f32`. It rounds its inputs to 32 bits and returns Python floats that hold the 32-bit values.\n- The largest array length is 4097. The largest order is 256.\n")
w("## Accuracy\n")
w("We compared 42 entries: 21 routines, each in 64 bits and in 32 bits. The comparison used 3047 test rows. Each row compares a result of the Rust core with a value that mpmath calculates at 60 digits. For each entry, the report gives the largest error divided by its bound. A value of at most 1 passes. The largest value is 0.6723. Other checks use exact sympy calculations and numpy in 64 bits. These are measured results. They are not error guarantees for all inputs. Read the "
  f"[validation report]({B}docs/validation-report.json).\n")
w("## Release notes\n")
w(f"Newest first. The [full change log]({B}CHANGELOG.md) has every release.\n")
w(f"### 0.1.1 (2026-12-11)\n\n- First release on PyPI.\n- A Python package that calls the C library through `ctypes`.\n- A checked example and notes in [docs/python.md]({B}docs/python.md).\n")
w("The Rust core came first: `ricemath-cheb` 0.1.0 (2026-12-07) and 0.1.1 (2026-12-08) on crates.io.\n")
w("## Help\n")
w("Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).\n")
w(cp.FOOTER)
open("python/README.md", "w", encoding="utf-8").write("\n".join(out) + "\n")
