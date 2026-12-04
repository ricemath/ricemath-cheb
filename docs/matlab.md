# MATLAB and Octave functions

## Status

The namespace is `ricemath.cheb`. It calls the C library through one MEX gateway. The functions and the Octave
package are not published. No File Exchange upload has been made. The package archive contains a MEX binary for
the host that built it. Rebuild it for another operating system, architecture, or incompatible Octave ABI.

## Build with Octave

Use Octave 8 or later, `mkoctfile`, a C compiler, Python 3, and Rust. Python uses the standard library to list
the exports for the package INDEX. Run these commands from the repository root. These are the gate build
commands for a Unix host:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cheb-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cheb_mex.mex
```

In Octave, from the same root, run:

```octave
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'), fullfile(pwd, 'matlab', 'pkg'));
run('matlab/examples/example.m');
archive = build_pkg(tempname(), which('ricemath_cheb_mex'));
pkg('install', '-local', archive);
```

Start a fresh Octave session and run `pkg load ricemath-cheb` to use the installed package. To remove it, run
`pkg uninstall -local ricemath-cheb`. `build_pkg(out_dir, mex_file)` returns the absolute archive path. Use an
output folder outside the checkout. It makes a temporary stage below that folder, copies `matlab/src`, the
generated `+ricemath` namespace, the MEX binary, DESCRIPTION, and both licence files, and writes an INDEX from
the generator's `--list` output. It removes the stage on return. The archive name is
`ricemath-cheb-0.1.0.tar.gz`. It needs no Rust build during installation. The package test sets a temporary
prefix and package lists, installs and loads this archive, calls both precisions, then uninstalls it and removes
the folders.

## Build with MATLAB

Build the Rust static library as above. With a configured C compiler in MATLAB, run this line from the
repository root on a Unix host:

```sh
mex -R2017b -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -outdir target/matlab -output ricemath_cheb_mex
```

`-R2017b` selects the separate complex C API used by the gateway. Use the same absolute `addpath` calls as above
for `matlab/src`, `matlab/generated`, and `target/matlab`. MATLAB does not use Octave's `pkg` command or this
archive. The gate does not run MATLAB. No MATLAB licence is available for that check. MATLAB `checkcode` is an
owner step (D54). The owner must also check the MATLAB MEX build. On Windows, use the Rust `.lib` and the host
compiler's link options.

## API

The table lists every public function. In the C column, each numeric export has the prefix `rm_cheb_`. Each also
has an `_f32` export. For example, `rm_cheb_eval_series` and `rm_cheb_eval_series_f32` both map to
`ricemath.cheb.eval_series(coeffs, x)`. `rm_cheb_version` has no precision suffix. See [the C API](c-api.md) for
numerical limits and input rules.

Inputs must be full real `double` or `single` arrays. If any numeric input is `single`, the gateway converts all
numerical inputs to f32 and returns `single`. Otherwise it returns `double`. There are no MATLAB `_f32` function
names. Lengths and orders are nonnegative integer scalars, stored as `double` or `single`. An interval is `[a
b]`, with finite `a < b`. Coefficients have rising degree order, with the full constant coefficient `c_0`. Value
vectors follow rising points. Vectors can be rows or columns. Vector results are columns. Scalar-result
functions accept arrays for their scalar coordinates. These arrays must have equal element counts; a scalar
coordinate broadcasts. The output takes the shape of the first nonscalar coordinate array. The gateway allocates
output and work buffers and copies input vectors. It does not change the user's arrays.

In the table, `N` is the input vector length. `n` is an explicit output length or matrix order. Input series and
point counts are at most `MAX_LEN = 4097`. An eigenvalue or root problem has order at most `MAX_ORDER = 256`.
Results are arrays unless noted.

| C export (also `_f32`) | MATLAB call and arguments | Result fields or array contents |
|---|---|---|
| `rm_cheb_barycentric_derivative` | `ricemath.cheb.barycentric_derivative(values, x)` | Derivative in unit coordinates; second-kind values; shape of x |
| `rm_cheb_barycentric_derivative_first` | `ricemath.cheb.barycentric_derivative_first(values, x)` | Derivative in unit coordinates; first-kind values; shape of x |
| `rm_cheb_barycentric_eval` | `ricemath.cheb.barycentric_eval(values, x)` | Interpolated values; second-kind values; shape of x |
| `rm_cheb_barycentric_eval_first` | `ricemath.cheb.barycentric_eval_first(values, x)` | Interpolated values; first-kind values; shape of x |
| `rm_cheb_barycentric_weights_first` | `ricemath.cheb.barycentric_weights_first(n)` | n first-kind weights |
| `rm_cheb_barycentric_weights_second` | `ricemath.cheb.barycentric_weights_second(n)` | n second-kind weights |
| `rm_cheb_chebyshev_points_first` | `ricemath.cheb.chebyshev_points_first(n)` | n first-kind points in rising order |
| `rm_cheb_chebyshev_points_second` | `ricemath.cheb.chebyshev_points_second(n)` | n second-kind points in rising order |
| `rm_cheb_clenshaw_curtis_weights` | `ricemath.cheb.clenshaw_curtis_weights(n)` | n second-kind quadrature weights |
| `rm_cheb_coeffs_to_values` | `ricemath.cheb.coeffs_to_values(coeffs)` | N values at second-kind points |
| `rm_cheb_coeffs_to_values_first` | `ricemath.cheb.coeffs_to_values_first(coeffs)` | N values at first-kind points |
| `rm_cheb_definite_integral` | `ricemath.cheb.definite_integral(interval, coeffs)` | Scalar integral over interval |
| `rm_cheb_derivative` | `ricemath.cheb.derivative(interval, coeffs)` | N derivative coefficients in interval coordinates |
| `rm_cheb_derivative_at` | `ricemath.cheb.derivative_at(interval, coeffs, t)` | Derivative values at t; shape of t |
| `rm_cheb_derivative_n` | `ricemath.cheb.derivative_n(interval, coeffs, m)` | N coefficients of the m-th derivative |
| `rm_cheb_eval_series` | `ricemath.cheb.eval_series(coeffs, x)` | Series values at unit x; shape of x |
| `rm_cheb_eval_series_on` | `ricemath.cheb.eval_series_on(interval, coeffs, t)` | Series values at interval t; shape of t |
| `rm_cheb_fejer_weights` | `ricemath.cheb.fejer_weights(n)` | n first-kind quadrature weights |
| `rm_cheb_from_fn` | `ricemath.cheb.from_fn(f, interval, n)` | n coefficients from the scalar callback f(t) |
| `rm_cheb_from_fn_adaptive` | `ricemath.cheb.from_fn_adaptive(f, interval, tol, n)` | Resolved coefficients only; n is capacity, at least 33; 0 < tol < 1 |
| `rm_cheb_hessenberg_eigenvalues` | `ricemath.cheb.hessenberg_eigenvalues(h, n)` | n complex eigenvalues, sorted; h is a row-major vector of n*n elements |
| `rm_cheb_integral` | `ricemath.cheb.integral(interval, coeffs)` | N+1 coefficients; antiderivative zero at the left end |
| `rm_cheb_integral_between` | `ricemath.cheb.integral_between(interval, coeffs, u, v)` | Integral from u to v; coordinate array shape |
| `rm_cheb_roots` | `ricemath.cheb.roots(interval, coeffs)` | Real roots in the interval; only the valid roots, possibly empty |
| `rm_cheb_series_add` | `ricemath.cheb.series_add(a, b)` | max(length(a), length(b)) coefficients |
| `rm_cheb_series_compose` | `ricemath.cheb.series_compose(f, g, n)` | n coefficients of f(g(x)); f and g are coefficient vectors |
| `rm_cheb_series_extrema` | `ricemath.cheb.series_extrema(interval, coeffs)` | Four entries: min location, min value, max location, max value |
| `rm_cheb_series_from_monomial` | `ricemath.cheb.series_from_monomial(a)` | N Chebyshev coefficients; a holds rising monomial powers |
| `rm_cheb_series_multiply` | `ricemath.cheb.series_multiply(a, b, n)` | n product coefficients; truncates the exact product |
| `rm_cheb_series_multiply_x` | `ricemath.cheb.series_multiply_x(coeffs)` | N+1 coefficients of x times the series |
| `rm_cheb_series_quotient` | `ricemath.cheb.series_quotient(a, b, n)` | n quotient coefficients; b must be nonzero at sample points |
| `rm_cheb_series_to_monomial` | `ricemath.cheb.series_to_monomial(coeffs)` | N coefficients of rising monomial powers |
| `rm_cheb_values_first_to_coeffs` | `ricemath.cheb.values_first_to_coeffs(values)` | N coefficients from first-kind values |
| `rm_cheb_values_to_coeffs` | `ricemath.cheb.values_to_coeffs(values)` | N coefficients from second-kind values |
| `rm_cheb_version` | `ricemath.cheb.version()` | Version string; no _f32 export |

`from_fn_adaptive` also accepts a fifth argument, a `double` work length. The normal four-argument form supplies
sufficient work space. Callbacks receive a scalar in the selected precision and must return a full real numeric
scalar. Callback exceptions keep their original identifier after the C call returns. Callbacks can call the
library again. Each call has separate buffers and detail.

### Two output forms and errors

`out = ricemath.cheb.eval_series(coeffs, x)` returns the result on success. On a core error it throws
`ricemath:cheb:<kind_name>` with the core message. `[out, err] = ricemath.cheb.eval_series(coeffs, x)` returns
`err = []` on success. On a core error it returns `out = []` and this error struct:

| Field | Meaning |
|---|---|
| `status`, `code` | Full C error code; `code` is copied from detail |
| `kind_name` | Error kind name from the C library |
| `position` | Zero-based C argument position, or -1 when absent |
| `field`, `reason` | Core field name and reason text |
| `set` | Bit mask of the optional detail fields |
| `expected`, `found`, `index` | Optional uint64 values, present only when set |
| `expected_value`, `found_value` | Optional double values, present only when set |
| `message` | Core error message text |

The kind is `mod(err.status, 256)`. The position counts C arguments, including C output buffers and callback
context; it is not the MATLAB argument position. The C helpers `rm_cheb_status_name`, `rm_cheb_error_kind`, and
`rm_cheb_error_kind_name` have no separate MATLAB wrapper. The struct supplies that information.
`ricemath.cheb.version()` wraps `rm_cheb_version`.

| Kind | Identifier |
|---|---|
| 1 | `ricemath:cheb:invalid_input` |
| 2 | `ricemath:cheb:too_large` |
| 3 | `ricemath:cheb:length_mismatch` |
| 4 | `ricemath:cheb:slice_too_short` |
| 5 | `ricemath:cheb:empty_slice` |
| 6 | `ricemath:cheb:no_convergence` |
| 7 | `ricemath:cheb:null_pointer` |
| 8 | `ricemath:cheb:panic` |
| 9 | `ricemath:cheb:unknown_error` |

Gateway validation errors throw `ricemath:cheb:bad_argument` in both output forms. Unknown gateway names throw
`ricemath:cheb:unknown_function`. Invalid callback result shapes throw `ricemath:cheb:callback` in both forms.
Do not use an output after an error. The gateway returns no partial adaptive coefficients on failure.

## Bits

The MEX gateway calls the same static C library as the C tests. Equal rounded inputs and callback values give
the bits of the Rust core in each precision. Host functions such as `exp` can give different callback bits.
Equal bits require equal callback values. The fixture replay uses native reference callback samples. It checks
every native R record, result bits, status, and error detail fields against the public wrappers. Eigenvalue
results combine the C real and imaginary arrays into a complex column. Transcendental math in the Rust core uses
`libm`.

## Lint and tests

Run `nice -n 10 tools/gate.sh`. A passing run ends with `GATE GREEN`. The gate checks generated files with
`python3 -I tools/matlab/gen_mex.py --check`. It runs `mh_style matlab`, `mh_lint matlab`, and `mh_metric --ci
matlab` when installed. The gateway C checks use strict GCC warnings, clang-tidy, and cppcheck when available.
The Octave step builds the MEX file and native reference records, then runs every `matlab/tests/test_*.m`
through `run_tests`.

For a focused Octave run after the build above:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-cheb-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CHEB_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` checks the example source, each output line, and every name from `--list`. It also changes an
output line in memory and checks the failure line. `test_pkg.m` installs into temporary folders in a separate
Octave process. It checks that the installed functions and MEX file resolve below that prefix. The Octave tests
must finish in less than one minute. A MATLAB lint exception must use `%| pragma Justify(mh_metric, "<metric>",
"<reason>");` or `% mh:ignore_style -- <reason>`. Give a concrete reason.

## Example

Run [the script](../matlab/examples/example.m) after the `addpath` calls above. It evaluates a series,
integrates a series, makes points, multiplies series, finds a single-precision root, and returns an error in the
two-output form.

```matlab
% Chebyshev series use c_0, c_1, ... in rising degree order.
% Copyright (c) 2026 Kevin J. Rice
value = ricemath.cheb.eval_series([1 2 3], 0.5);
fprintf('value: %.12g\n', value);
area = ricemath.cheb.definite_integral([-1 1], [1 0 1]);
fprintf('integral: %.12g\n', area);
points = ricemath.cheb.chebyshev_points_second(3);
fprintf('points: %.12g %.12g %.12g\n', points);
product = ricemath.cheb.series_multiply([0 1], [0 1], 3);
fprintf('product: %.12g %.12g %.12g\n', product);
real_root = ricemath.cheb.roots(single([-1 1]), single([0.25 1]));
fprintf('root: %.12g\n', real_root);
[result, err] = ricemath.cheb.eval_series([], 0);
fprintf('error: %.12g %s %s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
value: 0.5
integral: 1.33333333333
points: -1 0 1
product: 0.5 0 0.5
root: -0.25
error: 261 empty_slice coeffs
```
