LIM = "1 to 4097 (`MAX_LEN`)"
FIN = "Each value must be finite."
OUTN = ("out", "`&mut [T]`", "see Result", "An empty list that the function fills. Its length n is the number of points.", LIM)
TOL_LEN = lambda n: f"`EmptySlice {{ name: \"{n}\" }}` when `{n}` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries."
BAD = lambda n: f"`InvalidInput {{ name: \"{n}\", .. }}` when `{n}` holds NaN or infinity. Remove the bad number."
MIS = lambda a, b: f"`LengthMismatch {{ name: \"{a}\", .. }}` when `{a}` and `{b}` differ in length. Give both the same length."
SHORT = lambda n, what: f"`SliceTooShort {{ name: \"{n}\", needed, found }}` when `{n}` is shorter than {what}. Give a longer slice."
IV = ("interval", "`Interval<T>`", "unit of t", "The range `[a, b]` of the series. Make it with `Interval::new(a, b)`, which needs `a < b`.", "`a` and `b` finite, `a < b`")
COEFFS = ("coeffs", "`&[T]`", "unit of p", "The series: Chebyshev coefficients `c_0 .. c_{N-1}`.", LIM + ". " + FIN)
XU = ("x", "`T`", "none (unit coordinate)", "The point to read.", "Finite. The result is accurate for -1 to 1.")
TT = ("t", "`T`", "unit of t", "The point to read, in the coordinate of the interval.", "Finite. The result is accurate from `a` to `b`.")
FN = ("f", "`FnMut(T) -> T`", "unit of f", "Your function. The library calls it at points inside the interval.", "Must return a finite number at each point.")
VALS = lambda kind: ("values", "`&[T]`", "unit of f", f"Readings of the function at the {kind}-kind points, in rising order of x.", LIM + ". " + FIN)
SERIES_OUT = lambda n, note: ("out", "`&mut [T]`", "unit of p", note, n)

F = {}
def fn(name, sig, inputs, result, errors):
    F[name] = (sig, inputs, result, errors)

fn("chebyshev_points_first", "pub fn chebyshev_points_first<T: Float>(out: &mut [T]) -> Result<(), Error>",
   [OUTN], "Nothing (`()`). `out` holds the n points `x_j` in rising order, strictly inside (-1, 1). They have no unit.",
   [TOL_LEN("out")])
fn("chebyshev_points_second", "pub fn chebyshev_points_second<T: Float>(out: &mut [T]) -> Result<(), Error>",
   [OUTN], "Nothing (`()`). `out` holds the n points `x_j` in rising order, from -1 to 1. The ends are included. They have no unit.",
   [TOL_LEN("out")])
for nm, kind, what in (("values_to_coeffs", "second", "The cosine transform"), ("values_first_to_coeffs", "first", "The cosine transform")):
    fn(nm, f"pub fn {nm}<T: Float>(values: &[T], coeffs: &mut [T]) -> Result<(), Error>",
       [VALS(kind), ("coeffs", "`&mut [T]`", "unit of f", "An empty list that the function fills.", "Same length as `values`")],
       "Nothing (`()`). `coeffs` holds the n coefficients of the series. They have the unit of the values.",
       [TOL_LEN("values"), BAD("values"), MIS("coeffs", "values")])
for nm, kind in (("coeffs_to_values", "second"), ("coeffs_to_values_first", "first")):
    fn(nm, f"pub fn {nm}<T: Float>(coeffs: &[T], values: &mut [T]) -> Result<(), Error>",
       [COEFFS, ("values", "`&mut [T]`", "unit of p", "An empty list that the function fills.", "Same length as `coeffs`")],
       f"Nothing (`()`). `values` holds the series at the {kind}-kind points, in rising order of x. They have the unit of the coefficients.",
       [TOL_LEN("coeffs"), BAD("coeffs"), MIS("values", "coeffs")])
fn("eval_series", "pub fn eval_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error>",
   [COEFFS, XU], "`T`: the value `p(x)`, in the unit of the coefficients.",
   [TOL_LEN("coeffs"), BAD("coeffs"), BAD("x")])
fn("eval_series_on", "pub fn eval_series_on<T: Float>(interval: Interval<T>, coeffs: &[T], t: T) -> Result<T, Error>",
   [IV, COEFFS, TT], "`T`: the value `p(t)`, in the unit of the coefficients.",
   [TOL_LEN("coeffs"), BAD("coeffs"), BAD("t")])
for nm, kind in (("barycentric_weights_second", "second"), ("barycentric_weights_first", "first")):
    fn(nm, f"pub fn {nm}<T: Float>(out: &mut [T]) -> Result<(), Error>",
       [("out", "`&mut [T]`", "none", "An empty list that the function fills. Its length n is the number of points.", LIM)],
       f"Nothing (`()`). `out` holds n weights, one for each {kind}-kind point. They have no unit.", [TOL_LEN("out")])
for nm, kind in (("barycentric_eval", "second"), ("barycentric_eval_first", "first")):
    fn(nm, f"pub fn {nm}<T: Float>(values: &[T], x: T) -> Result<T, Error>",
       [VALS(kind), XU],
       "`T`: the interpolated value at `x`, in the unit of the values. If `x` is one of the points, you get that exact reading.",
       [TOL_LEN("values"), BAD("values"), BAD("x")])
fn("from_fn", "pub fn from_fn<T: Float, F: FnMut(T) -> T>(f: F, interval: Interval<T>, coeffs: &mut [T], work: &mut [T]) -> Result<(), Error>",
   [FN, IV, ("coeffs", "`&mut [T]`", "unit of f", "An empty list that the function fills. Its length n is the number of terms.", LIM),
    ("work", "`&mut [T]`", "unit of f", "A spare list for the function to use.", "Length at least n")],
   "Nothing (`()`). `coeffs` holds the n coefficients of the series. They have the unit of `f`.",
   [TOL_LEN("coeffs"), SHORT("work", "n"), BAD("f") + " (`f` returned NaN or infinity.)"])
fn("from_fn_adaptive", "pub fn from_fn_adaptive<T: Float, F: FnMut(T) -> T>(f: F, interval: Interval<T>, tol: T, coeffs: &mut [T], work: &mut [T]) -> Result<usize, Error>",
   [FN, IV, ("tol", "`T`", "unit of f", "The error that you accept.", "Finite, above 0 and below 1"),
    ("coeffs", "`&mut [T]`", "unit of f", "An empty list that the function fills. It must hold the largest size that you allow: 17, 33, 65, and so on, up to 4097.", "Length at least 33"),
    ("work", "`&mut [T]`", "unit of f", "A spare list for the function to use.", "At least as long as the size that fits in `coeffs`")],
   "`usize`: the number of terms that it kept. The coefficients are in the start of `coeffs`. They have the unit of `f`.",
   ["`InvalidInput { name: \"tol\", .. }` when `tol` is not finite or not between 0 and 1. Give a `tol` in (0, 1).",
    SHORT("coeffs", "33") + " Also `SliceTooShort` for `work`.",
    BAD("f") + " (`f` returned NaN or infinity.)",
    "`NoConvergence { reason }` when no size up to 4097 reaches `tol`. Use a larger `tol`, or use `from_fn` with a fixed size."])
fn("derivative", "pub fn derivative<T: Float>(interval: Interval<T>, coeffs: &[T], out: &mut [T]) -> Result<(), Error>",
   [IV, COEFFS, SERIES_OUT("Same length as `coeffs`", "An empty list that the function fills.")],
   "Nothing (`()`). `out` holds the coefficients of the slope series. The last one is zero. The unit is the unit of p per unit of t.",
   [TOL_LEN("coeffs"), BAD("coeffs"), MIS("out", "coeffs")])
fn("integral", "pub fn integral<T: Float>(interval: Interval<T>, coeffs: &[T], out: &mut [T]) -> Result<(), Error>",
   [IV, COEFFS, SERIES_OUT("Length N + 1, where N is the length of `coeffs`", "An empty list that the function fills.")],
   "Nothing (`()`). `out` holds the coefficients of the area series. The area at the left end is zero. The unit is the unit of p times unit of t.",
   [TOL_LEN("coeffs"), BAD("coeffs"), MIS("out", "coeffs") + " (`out` needs N + 1 entries.)"])
fn("definite_integral", "pub fn definite_integral<T: Float>(interval: Interval<T>, coeffs: &[T]) -> Result<T, Error>",
   [IV, COEFFS], "`T`: the area under p from `a` to `b`, in the unit of p times the unit of t.",
   [TOL_LEN("coeffs"), BAD("coeffs")])
fn("series_add", "pub fn series_add<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>",
   [("a", "`&[T]`", "unit of p", "The first series.", LIM + ". " + FIN),
    ("b", "`&[T]`", "same as `a`", "The second series. Its length may differ from `a`.", LIM + ". " + FIN),
    SERIES_OUT("Length equal to the longer of `a` and `b`", "An empty list that the function fills.")],
   "Nothing (`()`). `out` holds the sum series. A missing coefficient counts as zero.",
   [TOL_LEN("a") + " The same holds for `b`.", BAD("a") + " The same holds for `b`.", MIS("out", "the longer input")])
fn("series_multiply", "pub fn series_multiply<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>",
   [("a", "`&[T]`", "unit of a", "The first series.", LIM + ". " + FIN),
    ("b", "`&[T]`", "unit of b", "The second series.", LIM + ". " + FIN),
    SERIES_OUT(LIM, "An empty list that the function fills. Make it long enough for the product, or its end is lost.")],
   "Nothing (`()`). `out` holds the product series. Its unit is the unit of a times the unit of b. Terms that do not fit in `out` are dropped.",
   [TOL_LEN("a") + " The same holds for `b` and `out`.", BAD("a") + " The same holds for `b`."])
fn("hessenberg_eigenvalues", "pub fn hessenberg_eigenvalues<T: Float>(h: &mut [T], n: usize, re: &mut [T], im: &mut [T]) -> Result<(), Error>",
   [("h", "`&mut [T]`", "matrix unit", "The square table, as n times n numbers, row by row. The function changes it.", "Length n * n. The numbers on and above the first lower diagonal must be finite."),
    ("n", "`usize`", "count", "The size of the table.", "1 to 256 (`MAX_ORDER`)"),
    ("re", "`&mut [T]`", "unit of h", "An empty list for the real parts.", "Length n"),
    ("im", "`&mut [T]`", "unit of h", "An empty list for the imaginary parts.", "Length n")],
   "Nothing (`()`). `re` holds the real parts and `im` holds the imaginary parts of the n eigenvalues.",
   ["`EmptySlice { name: \"h\" }` when `n` is 0. `TooLarge { name: \"n\", .. }` when `n` is above 256. Use 1 to 256.",
    "`LengthMismatch` when `h`, `re` or `im` has the wrong length. Give the lengths n * n, n and n.",
    BAD("h"),
    "`NoConvergence { reason }` when the iteration does not finish in 30 times n steps."])
fn("roots", "pub fn roots<T: Float>(interval: Interval<T>, coeffs: &[T], out: &mut [T], work: &mut [T]) -> Result<usize, Error>",
   [IV, ("coeffs", "`&[T]`", "unit of p", "The series. The degree d is the position of the last coefficient that is not tiny.", LIM + ". " + FIN + " Not all zero. d at most 256 (`MAX_ORDER`)."),
    ("out", "`&mut [T]`", "unit of t", "An empty list that the function fills with the roots.", "Length at least d"),
    ("work", "`&mut [T]`", "unit of p", "A spare list for the function to use.", "Length at least d * d + 2 * d")],
   "`usize`: the number of real roots found. The roots are in the start of `out`, in rising order, in the unit of t. A double root may be missed or found twice.",
   [TOL_LEN("coeffs"), BAD("coeffs") + " Also `InvalidInput` when all coefficients are zero.",
    "`TooLarge { name: \"coeffs\", .. }` when the degree is above 256. Cut the series.",
    SHORT("out", "d") + " Also `SliceTooShort` for `work`.",
    "`NoConvergence { reason }` when the eigenvalue step does not finish."])

ORDER = [n for n in NAMES if not n.startswith("quick_")]
GUIDES = [("Chebyshev points of the first and second kind", "chebyshev-points"),
          ("Chebyshev coefficients from function values, and back", "chebyshev-coefficients-from-values"),
          ("Evaluate a Chebyshev series (Clenshaw)", "evaluate-chebyshev-series-clenshaw"),
          ("Interpolate values at Chebyshev points (barycentric)", "barycentric-interpolation"),
          ("Approximate a function to a tolerance", "approximate-function-adaptive"),
          ("Derivative and integral of a series", "derivative-and-integral-of-series"),
          ("Add and multiply series", "add-and-multiply-series"),
          ("Find real roots of a series", "real-roots-of-series")]

lang = re.search(r"^\*\*Languages:\*\*.*$", fm, re.M).group(0)
footer = fm[fm.index("---\n**[justanyone.com]"):].rstrip("\n")
# the old index table rows, with a link on each name
import subprocess
old = subprocess.run(["git", "show", "5e45c265:README.md"], capture_output=True, text=True, check=True).stdout
rows = {}
for line in old.splitlines():
    m = re.match(r"\| `(\w+)` \|(.*)", line)
    if m:
        rows[m.group(1)] = line
table = ["| Function | Returns (units) | Main inputs (units) | Note |", "|---|---|---|---|"]
for n in ORDER:
    table.append(rows[n].replace(f"| `{n}` |", f"| [`{n}`](#{n}) |", 1))

def section(n):
    sig, inputs, result, errors = F[n]
    t = [f"### `{n}`", "", f"- **In plain words:** {plainw(n)}", "- **Call:**", "", "  ```rust", f"  {sig}", "  ```", "",
         "- **Inputs:**", "", "  | Name | Type | Unit | Meaning | Limits |", "  |---|---|---|---|---|"]
    t += [f"  | `{a}` | {b} | {c} | {d} | {e} |" for a, b, c, d, e in inputs]
    t += ["", f"- **Result:** {result}", "- **Errors:**"]
    t += [f"  - {e}" for e in errors]
    t += ["- **Example:**", ""]
    t += ["  " + l if l else "" for l in exblock(n).splitlines()]
    t += ["", f"- **Method:** {methodw(n)}", ""]
    return "\n".join(t)

README_TEXT = f"""# ricemath-cheb

{lang}

{intro}

This crate calculates with Chebyshev series and Chebyshev interpolation in Rust. It gives Chebyshev points, coefficients from function values, Clenshaw evaluation, barycentric interpolation, adaptive approximation, derivatives, integrals, series sum and product, and real roots. The roots come from the colleague matrix (Good 1961).

- `no_std` (turn off the default `std` feature).
- No allocation.
- No `unsafe` code.
- Every function takes `f32` or `f64`.
- The same bits on every platform: all transcendental math goes through `libm`.

## Install

```sh
cargo add ricemath-cheb
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-cheb = "0.1"
```

For `no_std`, use `ricemath-cheb = {{ version = "0.1", default-features = false }}`.
The library name is `ricemath_cheb`. Import what you need:

```rust,ignore
use ricemath_cheb::{{Interval, eval_series_on, from_fn_adaptive}};
```

- **Rust version:** 1.85 or newer (edition 2024).
- **Platforms:** the code is plain Rust and has no platform code. The release tests run on Linux (x86_64 and aarch64), macOS (Apple arm64) and Windows (x86_64). They also run on big-endian s390x and on riscv64 under emulation. The `no_std` build is checked for `thumbv7em-none-eabihf`.
- **Other languages:** the same routines exist for other languages. See the Languages line at the top of this page.

## Quick start

A complete program that gets a result. It fits a function, reads it at one point and finds the area under it:

{exblock("quick_ok", True)}
A complete program that shows an error. A tolerance must be above 0 and below 1. The call fails and the program prints the error:

{exblock("quick_error", True)}
## Functions

A series is a slice of Chebyshev coefficients `c_0..c_{{N-1}}`. On `[a, b]` it is
`p(t) = sum_k c_k T_k(x)`, `x = (t - mid) / half`. Every function is generic over `f32` and `f64`.
`n` and `N` are slice lengths. "Unit" means the interval `[-1, 1]`. Limits: `MAX_LEN = 4097`, `MAX_ORDER = 256`.
A function writes its result into a slice that you give. The library never allocates.

Guides with a worked page for each task:

""" + "\n".join(f"- [{t}]({B}docs/guide/{s}.md)" for t, s in GUIDES) + """

Index of the functions:

""" + "\n".join(table) + """

Each section below covers the `f32` and the `f64` version together. `T` stands for `f32` or `f64`. The type comes from the arguments.
Three public types appear in the signatures:

- `Interval<T>`: a range `[a, b]` with `a < b`. `Interval::new(a, b)` makes it and gives `InvalidInput` when a bound is not finite or `a` is not below `b`. `a()`, `b()`, `mid()` and `half_width()` read it. `from_unit(x)` maps a point of `[-1, 1]` to the interval. `to_unit(t)` maps back. `Interval::unit()` is `[-1, 1]`.
- `Error`: the error enum. Its variants are in the Errors section.
- `Float`: the trait that `f32` and `f64` implement. You do not implement it.

""" + "\n".join(section(n) for n in ORDER) + """
## Errors

Every function returns `Result<_, Error>`. The `Error` enum is `#[non_exhaustive]`, so a `match` needs a `_` arm. It has these variants:

- `InvalidInput { name, reason }`: an input is NaN, infinite or out of domain (for example `tol` not in (0, 1)), or `f` returned a value that is not finite.
- `TooLarge { name, value, max }`: a length is above `MAX_LEN` (4097), or an order is above `MAX_ORDER` (256).
- `LengthMismatch { name, expected, found }`: a slice length does not match the other lengths.
- `SliceTooShort { name, needed, found }`: an output or work slice is too short.
- `EmptySlice { name }`: a slice has length 0.
- `NoConvergence { reason }`: an iteration did not stop within its limit.

`name` tells you which input to correct. The quick start above shows the printed form of an error.

## Number types

Use `f32` or `f64` for every function. The type comes from the arguments. Do not mix the two in one call.
The `f64` results have about 15 digits. The `f32` results have about 6 digits.
The crate allocates nothing, with or without the `std` feature.

## Accuracy

The crate was tested on 21 routines, each in `f64` and `f32`. That makes 42 entries and 3047 test cases.
Each case compares the result with a value that mpmath calculates at 60 digits.
Each entry has a bound for the error. The report gives the largest error divided by its bound. A value of at most 1 passes.
The largest value is 0.6723. The tests also use a second exact calculation (sympy) and numpy in `float64`.
These are measured results. They are not error guarantees for all inputs.
The full report is [docs/validation-report.json](""" + B + """docs/validation-report.json). The ranges for each routine are in the `spec/` folder of the repository.

## Sources

The code is new. The authors wrote it from the mathematical definition of the Chebyshev polynomials.
The methods are:

- Clenshaw summation to evaluate a series (Clenshaw 1955).
- Barycentric Lagrange interpolation (Berrut and Trefethen 2004, Higham 2004).
- The colleague matrix for the roots (Good 1961), with the shifted QR method for its eigenvalues (Francis 1961, 1962).
- A cut of the series tail for the adaptive fit (Aurentz and Trefethen 2017).
- Books on Chebyshev series (Trefethen, Mason and Handscomb, Golub and Van Loan).

The authors did not read these books and papers. The table in [PROVENANCE.md](""" + B + """PROVENANCE.md) lists each source and its read state. The checks use mpmath, sympy and numpy for reference values. The authors did not read or copy the code of any other numerical library.
The licence is MIT OR Apache-2.0. The file [NOTICE](""" + B + """NOTICE) names the third-party material used to design and check the crate.

## Release notes

Newest first. The full list is in [CHANGELOG.md](""" + B + """CHANGELOG.md).

### 0.1.1 (2026-12-08)

- A new README for users, with install steps and an example.
- The routines are the same as in 0.1.0.

### 0.1.0 (2026-12-07)

First release on crates.io.

- Shared types: `Float` (for `f32` and `f64`), `Error`, `Interval`, `MAX_LEN` and `MAX_ORDER`.
- Points: `chebyshev_points_first`, `chebyshev_points_second`.
- Transforms: `values_to_coeffs`, `coeffs_to_values`, `values_first_to_coeffs`, `coeffs_to_values_first`.
- Series evaluation with the Clenshaw method: `eval_series`, `eval_series_on`.
- Barycentric interpolation: `barycentric_weights_second`, `barycentric_weights_first`, `barycentric_eval`, `barycentric_eval_first`.
- Series from a function: `from_fn`, `from_fn_adaptive`.
- Calculus: `derivative`, `integral`, `definite_integral`.
- Algebra: `series_add`, `series_multiply`.
- Eigenvalues and roots: `hessenberg_eigenvalues`, `roots`.
- All 21 routines are in their modules and at the crate root.
- The crate supports `no_std`, does not allocate memory and uses `libm` for transcendental math.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

""" + footer + "\n"
