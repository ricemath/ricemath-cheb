# Excel XLL

The main page for Excel users is [docs/excel.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md). It has every function in plain words. This page keeps the install steps and the technical text of the XLL.

## Install

This XLL supports 64-bit Excel for Windows only.
The add-in is never code-signed. The built add-in is `target/xll/ricemath_cheb.xll`.

### Install and unblock

1. Copy `ricemath_cheb.xll` to a trusted local folder.
2. For a downloaded file, right-click the XLL and select **Properties**.
   Tick **Unblock**, then select **Apply** and **OK**. Do this before you
   add it to Excel. The Unblock box appears only for a file marked as downloaded.
3. In 64-bit Excel for Windows, select **File > Options > Add-ins**.
   Select **Excel Add-ins** in **Manage**, then select **Go > Browse**.
4. Select the XLL in the trusted folder. Enable its check box and select **OK**.

The add-in is never code-signed. Windows SmartScreen or Excel may warn about an unsigned add-in. Check the file source
before you unblock it. If local policy blocks unsigned add-ins, ask the policy owner. Do these steps by hand on your computer.

## Which route

Use the Office.js add-in where it is available on Excel for the web, Mac, and Windows. It needs its web host. Use the
XLL on Windows desktop for a local add-in with no web server. The XLL can be faster on large sheets. Both routes use the
same names, `CHEB.<ID>`. Load only one route at a time.

## Functions

All numeric inputs and results use `double` (f64). There is no precision selector or other numeric enum argument. First
and second kind have separate function names. Each C function below has the prefix `rm_cheb_`. See the [C API](c-api.md)
for the core input rules.

In this table, `c` is a range of Chebyshev coefficients in ascending degree. `v` is a range of values at points in
rising order. `A` and `B` are coefficient ranges. `P` is a range of monomial coefficients in ascending power. `N` is the
input length. Each range is read row by row. Results that are arrays use one row and spill into adjacent cells. Scalar
results use one cell.

`out` is an integer count of output elements, not a cell range or a byte count. Lengths normally lie in 1 to 4097. `a`,
`b`, `t`, `u`, and `v0` have the same coordinate unit, called U below. Interval ends must be finite with `a < b`. `x` is
a dimensionless unit coordinate on `[-1,1]`. V denotes the unit of the coefficients or sampled values. Counts and
derivative orders are dimensionless integers.

| Excel name | Arguments in order (units) | C function | Result and count rule |
|---|---|---|---|
| `CHEB.SERIES_ADD` | `A, B` (same V), `out` (count) | `series_add` | Coefficients (V); out = max input length. |
| `CHEB.SERIES_MULTIPLY` | `A` (V), `B` (W), `out` (count) | `series_multiply` | Product coefficients (V times W); truncated to out. |
| `CHEB.SERIES_MULTIPLY_X` | `c` (V), `out` (count) | `series_multiply_x` | Coefficients (V); out = N + 1, up to 4098. |
| `CHEB.SERIES_FROM_MONOMIAL` | `P` (V), `out` (count) | `series_from_monomial` | Chebyshev coefficients (V); out = N. Powers are of x. |
| `CHEB.SERIES_TO_MONOMIAL` | `c` (V), `out` (count) | `series_to_monomial` | Monomial coefficients (V); out = N. Powers are of x. |
| `CHEB.DERIVATIVE` | `a, b` (U), `c` (V), `out` (count) | `derivative` | Coefficients (V/U); out = N. |
| `CHEB.INTEGRAL` | `a, b` (U), `c` (V), `out` (count) | `integral` | Coefficients (V times U), zero at a; out = N + 1, up to 4098. |
| `CHEB.DEFINITE_INTEGRAL` | `a, b` (U), `c` (V) | `definite_integral` | Integral over [a,b] (V times U). |
| `CHEB.DERIVATIVE_AT` | `a, b` (U), `c` (V), `t` (U) | `derivative_at` | Derivative at t (V/U). |
| `CHEB.DERIVATIVE_N` | `a, b` (U), `c` (V), `m` (order), `out` (count) | `derivative_n` | Coefficients (V/U^m); out = N; 0 <= m <= 4294967295. |
| `CHEB.INTEGRAL_BETWEEN` | `a, b` (U), `c` (V), `u, v0` (U) | `integral_between` | Integral from u to v0 (V times U). |
| `CHEB.CLENSHAW_CURTIS_WEIGHTS` | `out` (count) | `clenshaw_curtis_weights` | Second-kind quadrature weights in unit coordinates. |
| `CHEB.FEJER_WEIGHTS` | `out` (count) | `fejer_weights` | First-kind quadrature weights in unit coordinates. |
| `CHEB.EVAL_SERIES` | `c` (V), `x` (dimensionless) | `eval_series` | Value (V). |
| `CHEB.EVAL_SERIES_ON` | `a, b` (U), `c` (V), `t` (U) | `eval_series_on` | Value (V). |
| `CHEB.HESSENBERG_EIGENVALUES` | `h` (matrix unit), `n` (order) | `hessenberg_eigenvalues` | n real parts then n imaginary parts (matrix unit); h has n*n entries; 1 <= n <= 256. |
| `CHEB.CHEBYSHEV_POINTS_FIRST` | `out` (count) | `chebyshev_points_first` | Rising first-kind points (dimensionless). |
| `CHEB.CHEBYSHEV_POINTS_SECOND` | `out` (count) | `chebyshev_points_second` | Rising second-kind points (dimensionless). |
| `CHEB.BARYCENTRIC_WEIGHTS_SECOND` | `out` (count) | `barycentric_weights_second` | Second-kind interpolation weights (dimensionless). |
| `CHEB.BARYCENTRIC_WEIGHTS_FIRST` | `out` (count) | `barycentric_weights_first` | First-kind interpolation weights (dimensionless). |
| `CHEB.BARYCENTRIC_EVAL` | `v` (V), `x` (dimensionless) | `barycentric_eval` | Second-kind interpolated value (V). |
| `CHEB.BARYCENTRIC_EVAL_FIRST` | `v` (V), `x` (dimensionless) | `barycentric_eval_first` | First-kind interpolated value (V). |
| `CHEB.BARYCENTRIC_DERIVATIVE` | `v` (V), `x` (dimensionless) | `barycentric_derivative` | Slope at x from second-kind samples, in unit coordinates (V per unit of x). Example: `=CHEB.BARYCENTRIC_DERIVATIVE({1,0,1}, 0.5)` gives 1. |
| `CHEB.BARYCENTRIC_DERIVATIVE_FIRST` | `v` (V), `x` (dimensionless) | `barycentric_derivative_first` | Slope at x from first-kind samples, in unit coordinates (V per unit of x). Example: `=CHEB.BARYCENTRIC_DERIVATIVE_FIRST({1,0.5,1}, 0.5)` gives 0.666666666667. |
| `CHEB.ROOTS` | `a, b` (U), `c` (V), `out` (capacity) | `roots` | Real roots (U); capacity >= trimmed degree, degree <= 256; returns only the roots found. |
| `CHEB.VALUES_TO_COEFFS` | `v` (V), `out` (count) | `values_to_coeffs` | Second-kind coefficients (V); out = N. |
| `CHEB.COEFFS_TO_VALUES` | `c` (V), `out` (count) | `coeffs_to_values` | Second-kind values (V); out = N. |
| `CHEB.VALUES_FIRST_TO_COEFFS` | `v` (V), `out` (count) | `values_first_to_coeffs` | First-kind coefficients (V); out = N. |
| `CHEB.COEFFS_TO_VALUES_FIRST` | `c` (V), `out` (count) | `coeffs_to_values_first` | First-kind values (V); out = N. |
| `CHEB.SERIES_EXTREMA` | `a, b` (U), `c` (V) | `series_extrema` | Four numbers: place of the lowest value (U), the lowest value (V), place of the highest value (U), the highest value (V). The degree must be at most 256. |
| `CHEB.SERIES_QUOTIENT` | `A` (V), `B` (W), `out` (count) | `series_quotient` | Coefficients of A divided by B (V per W); out = N. B must not be zero at a sample. |
| `CHEB.SERIES_COMPOSE` | `F` (V), `G` (W), `out` (count) | `series_compose` | Coefficients of F of G (V); out = N. The values of G must stay from -1 to 1. |
| `CHEB.MINIMAX_WORK_LEN` | `degree` (integer, 0 to 50) | `minimax_work_len` | Scratch length in elements. |
| `CHEB.VERSION` | No arguments | `version` | C library version text. |

The wrapper supplies C output buffers and scratch space. It passes null for the C error detail. It copies the matrix for
eigenvalues, so input cells do not change. The XLL does not expose callbacks, f32, or the other C routines. A function that takes a callback (`from_fn`, `from_fn_adaptive`, `minimax`, `minimax_weighted`) cannot be in a worksheet: a worksheet function cannot pass a formula to the C library as a function to call, and an error in such a callback must not cross the C call.

| `CHEB.VALUES_TO_COEFFS_FAST` | Samples or coefficients, output length | Fast transform; input units. |
| `CHEB.VALUES_FIRST_TO_COEFFS_FAST` | Samples or coefficients, output length | Fast transform; input units. |
| `CHEB.COEFFS_TO_VALUES_FAST` | Samples or coefficients, output length | Fast transform; input units. |
| `CHEB.COEFFS_TO_VALUES_FIRST_FAST` | Samples or coefficients, output length | Fast transform; input units. |
| `CHEB.VALUES_TO_COEFFS_U` | Samples or coefficients, std_dev, output length or x | Values then standard uncertainties; input units. |
| `CHEB.COEFFS_TO_VALUES_U` | Samples or coefficients, std_dev, output length or x | Values then standard uncertainties; input units. |
| `CHEB.EVAL_SERIES_U` | Samples or coefficients, std_dev, output length or x | Values then standard uncertainties; input units. |
| `CHEB.AMPLITUDE_PHASE` | re, re_std, im, im_std | Amplitude and standard uncertainty in input units, phase and standard uncertainty in radians. |
| `CHEB.FAST_WORK_LEN` | n | Scratch length in elements. |

Errors of distinct samples are independent. Each std_dev must be finite and not negative.
A scalar uncertainty applies to every sample. Values keep the bits of the direct function.

## Errors

`#NUM!` is Excel error enum 36. It covers invalid numeric inputs, nonfinite values, invalid intervals, invalid counts,
length errors, and failure to converge (C error kinds 1 to 6). `#VALUE!` is Excel error enum 15. It covers cells that
are not numeric, range coercion failure, and other C errors (including a caught panic). Use numeric cells for every
element of an input range.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own declarations of the public Excel C interface. They are own text
from the public reference, not Microsoft SDK text. No Microsoft SDK file is in the tree or fetched by the build. The
declarations have the project licence, MIT OR Apache-2.0. The file defines only the ABI parts used by this XLL.

Compile-time size checks pin XCHAR to 2 bytes, pointers to 8 bytes, XLOPER12 to 32 bytes, and the type field offset to
24 bytes. The Windows headers come from mingw-w64. They are not Excel SDK headers.

## Example

These calls use three modules: Clenshaw evaluation, calculus, and algebra. The coefficients `{1.5,2,0.5}` describe t
squared on [0,2]. In unit coordinates, x = 0.5 corresponds to t = 1.5. Monomial input `{1,2,3}` means 1 + 2x + 3x
squared. The final call requests zero points and gives `#NUM!`. In a worksheet, put `=` before each formula.

<!-- expected output of the XLL harness example -->
```text
CHEB.EVAL_SERIES({1.5,2,0.5},0.5) = 2.25
CHEB.DEFINITE_INTEGRAL(0,2,{1.5,2,0.5}) = 2.66666666667
CHEB.SERIES_FROM_MONOMIAL({1,2,3},3) = 2.5 2 1.5
CHEB.CHEBYSHEV_POINTS_FIRST(0) = #NUM!
```

## Technical notes

### Build

Run from the repository root. Install mingw-w64, the Rust target `x86_64-pc-windows-gnu`, and Wine before the XLL gate
steps. The gate uses offline, locked Cargo builds with two jobs.

```sh
nice -n 10 tools/gate.sh
```

The XLL steps build the C static library and the add-in, run the C lint, and run the harness under Wine. The output is
`target/xll/ricemath_cheb.xll`. The compiler is `x86_64-w64-mingw32-gcc`. The gate uses the native link libraries
reported by `cargo rustc` and `-static-libgcc`, so no compiler DLL is needed at load time. There is no signing step and
no certificate placeholder in the build.

### Lint and tests

The harness
prints numbers with `%.12g` (12 significant digits, with trailing zeros omitted).

The gate uses GCC with `-std=c11 -O2`, these warning flags, and `-Werror`:

```text
-Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla
```

It runs clang-tidy with `excel-xll/.clang-tidy` and the Windows GNU target. It runs cppcheck with `--platform=win64`,
C11, and the warning, style, performance, and portability checks. A lint exception must use `// NOLINT(<check>):
<reason>` or `// cppcheck-suppress <id> ; <reason>`. The project lint baseline checks exception counts.

The harness supplies the Excel callback, loads the XLL, and checks all 43 registrations, UDF results against the C
library, invalid inputs, and fixture replay. `excel-xll/tests/docs.c` checks that each registered Excel id has one
function table row. It calls the exported UDFs for the example below and prints the first differing example line. The
gate compiles only the harness translation unit; it includes the document check.

The gate creates its Wine prefix at `target/xll/wine` and uses `WINEDEBUG=-all` and `WINEDLLOVERRIDES="mscoree,mshtml="`
to disable those DLLs. Run its harness step from the repository root after the build:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-cheb-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_cheb.xll target/xll/fixture_results.tsv tests/fixtures
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

- `rm_cheb_eval_series_batch`: the other languages get the batch calls with a later task.

- `rm_cheb_eval_series_on_batch`: the other languages get the batch calls with a later task.
