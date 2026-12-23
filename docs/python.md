# Python binding

## Status

The package `pyrmathcheb` is in `python/pyrmathcheb/`. It uses the Python standard library only.
Its platform wheels hold the C library in `pyrmathcheb/_lib/`.
`.github/workflows/wheels.yml` builds the wheels.

## Install

```sh
pip install pyrmathcheb
```

```python
import pyrmathcheb
```

The package needs Python 3.11 or later. A wheel has no runtime dependency and needs no compiler.
`.github/workflows/wheels.yml` builds wheels for these platforms:

| System | Processor |
|---|---|
| Linux (manylinux_2_28) | x86_64, aarch64 |
| macOS | x86_64, arm64 |
| Windows | AMD64 |

The installed package loads the C library from `pyrmathcheb/_lib/`.
A source checkout must build the shared C library before import.

### Build from source

You need Python 3.11 or later, a Rust toolchain and maturin 1.7 or later (below 2).
These commands are for Linux. Run them from the repository root:

```sh
cargo build --release --locked -p ricemath-cheb-capi
mkdir -p python/pyrmathcheb/_lib
cp target/release/libricemath_cheb_capi.so python/pyrmathcheb/_lib/
cd python
maturin build --release --locked --out ../wheelhouse
pip install ../wheelhouse/pyrmathcheb-*.whl
```

On macOS, copy `libricemath_cheb_capi.dylib`. On Windows, copy `ricemath_cheb_capi.dll`.

## Why ctypes

`ctypes` calls the shared C library without a Python extension build.
The binding copies Python sequences into C arrays and copies mutable outputs back.
The Rust core supplies all numerical routines. See [the C API](c-api.md).

## Setup

Run from the repository root with Python 3.10 or later and a Rust toolchain:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-cheb-capi
PYTHONPATH=python python3 python/examples/example.py
```

The package looks for the library in this order: the full path in `RICEMATH_CHEB_LIB`,
`_lib/` next to `_native.py` (an installed wheel), then `target/release/`.
The checkout library is in `target/release/`: `libricemath_cheb_capi.so` on Linux,
`libricemath_cheb_capi.dylib` on macOS, or `ricemath_cheb_capi.dll` on Windows.
To select another shared library, set `RICEMATH_CHEB_LIB` to its full path before import.
`PYTHONPATH=python` makes the source package available. Set it even when
`RICEMATH_CHEB_LIB` selects a library outside this checkout.
On Windows, use the environment variable syntax of your shell.

## API

Import with `import pyrmathcheb as rc`. Unqualified functions use f64.
Each `_f32` function rounds inputs to f32 and returns Python floats with those f32 values.
An interval is a tuple `(a, b)`, with finite ends and `a < b`.
Input arrays accept float sequences. Output and work arrays must be mutable sequences,
such as lists. The caller supplies their sizes. Functions copy outputs back in place.
For size limits and work lengths, see [the C routine table](c-api.md#routines).
`hessenberg_eigenvalues` also changes its matrix argument `h`.
`roots` and `from_fn_adaptive` return the number of valid leading output elements.
Construction functions accept a Python callable `f(t)`. If it raises, the binding
raises the saved exception after the C call returns.

Every public export is in the tables below. C names include the precision suffix.
`None` means that the result is written to the supplied output arrays.

| Python function | C function | Python return type |
|---|---|---|
| `chebyshev_points_first` | `rm_cheb_chebyshev_points_first` | `None` |
| `chebyshev_points_first_f32` | `rm_cheb_chebyshev_points_first_f32` | `None` |
| `chebyshev_points_second` | `rm_cheb_chebyshev_points_second` | `None` |
| `chebyshev_points_second_f32` | `rm_cheb_chebyshev_points_second_f32` | `None` |
| `eval_series` | `rm_cheb_eval_series` | `float` |
| `eval_series_f32` | `rm_cheb_eval_series_f32` | `float` |
| `eval_series_on` | `rm_cheb_eval_series_on` | `float` |
| `eval_series_on_f32` | `rm_cheb_eval_series_on_f32` | `float` |
| `derivative` | `rm_cheb_derivative` | `None` |
| `derivative_f32` | `rm_cheb_derivative_f32` | `None` |
| `integral` | `rm_cheb_integral` | `None` |
| `integral_f32` | `rm_cheb_integral_f32` | `None` |
| `definite_integral` | `rm_cheb_definite_integral` | `float` |
| `definite_integral_f32` | `rm_cheb_definite_integral_f32` | `float` |
| `series_add` | `rm_cheb_series_add` | `None` |
| `series_add_f32` | `rm_cheb_series_add_f32` | `None` |
| `series_multiply` | `rm_cheb_series_multiply` | `None` |
| `series_multiply_f32` | `rm_cheb_series_multiply_f32` | `None` |
| `hessenberg_eigenvalues` | `rm_cheb_hessenberg_eigenvalues` | `None` |
| `hessenberg_eigenvalues_f32` | `rm_cheb_hessenberg_eigenvalues_f32` | `None` |
| `values_to_coeffs` | `rm_cheb_values_to_coeffs` | `None` |
| `values_to_coeffs_f32` | `rm_cheb_values_to_coeffs_f32` | `None` |
| `coeffs_to_values` | `rm_cheb_coeffs_to_values` | `None` |
| `coeffs_to_values_f32` | `rm_cheb_coeffs_to_values_f32` | `None` |
| `values_first_to_coeffs` | `rm_cheb_values_first_to_coeffs` | `None` |
| `values_first_to_coeffs_f32` | `rm_cheb_values_first_to_coeffs_f32` | `None` |
| `coeffs_to_values_first` | `rm_cheb_coeffs_to_values_first` | `None` |
| `coeffs_to_values_first_f32` | `rm_cheb_coeffs_to_values_first_f32` | `None` |
| `barycentric_weights_first` | `rm_cheb_barycentric_weights_first` | `None` |
| `barycentric_weights_first_f32` | `rm_cheb_barycentric_weights_first_f32` | `None` |
| `barycentric_weights_second` | `rm_cheb_barycentric_weights_second` | `None` |
| `barycentric_weights_second_f32` | `rm_cheb_barycentric_weights_second_f32` | `None` |
| `barycentric_eval` | `rm_cheb_barycentric_eval` | `float` |
| `barycentric_eval_f32` | `rm_cheb_barycentric_eval_f32` | `float` |
| `barycentric_eval_first` | `rm_cheb_barycentric_eval_first` | `float` |
| `barycentric_eval_first_f32` | `rm_cheb_barycentric_eval_first_f32` | `float` |
| `roots` | `rm_cheb_roots` | `int` |
| `roots_f32` | `rm_cheb_roots_f32` | `int` |
| `series_multiply_x` | `rm_cheb_series_multiply_x` | `None` |
| `series_multiply_x_f32` | `rm_cheb_series_multiply_x_f32` | `None` |
| `series_from_monomial` | `rm_cheb_series_from_monomial` | `None` |
| `series_from_monomial_f32` | `rm_cheb_series_from_monomial_f32` | `None` |
| `series_to_monomial` | `rm_cheb_series_to_monomial` | `None` |
| `series_to_monomial_f32` | `rm_cheb_series_to_monomial_f32` | `None` |
| `derivative_at` | `rm_cheb_derivative_at` | `float` |
| `derivative_at_f32` | `rm_cheb_derivative_at_f32` | `float` |
| `derivative_n` | `rm_cheb_derivative_n` | `None` |
| `derivative_n_f32` | `rm_cheb_derivative_n_f32` | `None` |
| `integral_between` | `rm_cheb_integral_between` | `float` |
| `integral_between_f32` | `rm_cheb_integral_between_f32` | `float` |
| `clenshaw_curtis_weights` | `rm_cheb_clenshaw_curtis_weights` | `None` |
| `clenshaw_curtis_weights_f32` | `rm_cheb_clenshaw_curtis_weights_f32` | `None` |
| `fejer_weights` | `rm_cheb_fejer_weights` | `None` |
| `fejer_weights_f32` | `rm_cheb_fejer_weights_f32` | `None` |
| `from_fn` | `rm_cheb_from_fn` | `None` |
| `from_fn_f32` | `rm_cheb_from_fn_f32` | `None` |
| `from_fn_adaptive` | `rm_cheb_from_fn_adaptive` | `int` |
| `from_fn_adaptive_f32` | `rm_cheb_from_fn_adaptive_f32` | `int` |

Error exports have these meanings. `ChebError` is the base of all numeric errors.
The input error classes also inherit `ValueError`. `NoConvergenceError` also inherits
`ArithmeticError`. `LibraryNotFoundError` inherits `OSError` and occurs during import.

| Python export | C source or kind | Meaning |
|---|---|---|
| `ChebError` | Nonzero numeric status | Base numeric error |
| `Kind` | `rm_cheb_error_kind` | Integer enum, OK = 0 and error kinds 1 to 9 |
| `InvalidInputError` | 1 | Invalid input value |
| `TooLargeError` | 2 | Length or order exceeds a limit |
| `LengthMismatchError` | 3 | Lengths differ |
| `SliceTooShortError` | 4 | Array is too short |
| `EmptySliceError` | 5 | Empty array |
| `NoConvergenceError` | 6 | Method did not converge |
| `NullPointerError` | 7 | Null pointer with a positive length |
| `PanicError` | 8 | C library caught a Rust panic |
| `UnknownError` | 9 or unrecognized kind | Unknown error kind |
| `LibraryNotFoundError` | No C call | Shared library not found |

Each `ChebError` has these fields:

| Field | Type | Meaning |
|---|---|---|
| `status` | `int` | Full C status, including argument position |
| `kind` | `int` | C error kind |
| `kind_name` | `str` | C error kind name, such as `empty_slice` |
| `position` | `int` or `None` | Zero-based C argument position, if present |
| `name` | `str` | Core field name from the detail struct |
| `reason` | `str` | Core reason text |
| `expected`, `found`, `index` | `int` or `None` | Detail numbers marked as present |
| `expected_value`, `found_value` | `float` or `None` | Detail values marked as present |

The package also supplies `__version__`, read from `rm_cheb_version`.

## Threads

The C library has no state. Each Python call creates its own detail struct,
C arrays, scalar results, and callback storage. `ctypes.CDLL` releases the Python
interpreter lock during a C call. Python callbacks acquire the lock again.
Use separate mutable outputs and work arrays for calls in progress.
Do not change an input sequence while another thread copies it.
`python/tests/test_threads.py` uses eight workers. Each R record runs four times.
Results match serial bits, and errors match class, status, and name.
For the eight routines added after the reference emitter, the test reuses
derivative R arguments and also checks empty coefficient arrays in both precisions.
The test must finish in less than 20 seconds.

## Equal bits

The binding calls the same C routines as the C example. For the same rounded inputs
and callback values, results have the bits of the Rust core.
`python/tests/test_replay.py` reads the R records from `RICEMATH_CHEB_RESULTS` and
checks result bits, error kinds, and field names in both precisions.
The fixture callbacks use the native reference library, so host math functions
cannot change their bits. Python callbacks that use other math libraries can return
different bits. Equal bits require equal callback values.

To build the reference libraries and run the Python tests:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-cheb-capi -p ricemath-cheb-wasm
cargo run --offline --locked -j 2 --quiet --release -p ricemath-cheb-wasm --example fixture_results > target/fixture_results.tsv
PYTHONPATH=python RICEMATH_CHEB_RESULTS=target/fixture_results.tsv python3 -m pytest -q python/tests
```

The reference file is generated test output. It is not a hand-written fixture.

## Example

Run [the example](../python/examples/example.py) with the Setup command above.
It constructs an approximation of `exp(t)` on `[0, 1]`, evaluates and integrates it,
finds two roots, makes five f32 points, and decodes an error.
The callback evaluates the exponential power series with integer arithmetic, then
rounds once to a Python float. It is intended only for this example interval.
The script imports only the package and `sys`.
`python/tests/test_example.py` checks this output against both this block and
[the C example block](c-api.md#example). It also checks every public export in the API tables.

<!-- expected output of python/examples/example.py -->
```text
adaptive: 0 11
value: 1.6487212707001275
integral: 1.7182818284590451
roots: 2 -0.86602540378443871 0.8660254037844386
points: -1 -0.707106769 0 0.707106769 1
error: 261 empty_slice 0 (kind 5)
field: coeffs
```

## Compiled module and ctypes layer

The wheel is built with maturin. It holds the compiled module `pyrmathcheb._native_pyo3` (pyo3, abi3,
Python 3.11 and later) and the ctypes layer with the C library in `pyrmathcheb/_lib/`.
`import pyrmathcheb` uses `pyrmathcheb._native_pyo3` when it is present. Else it uses the ctypes layer.
The public names, signatures, error classes and messages are the same in the two layers, and the
fixture replay gives equal bits for f64 and f32 through each layer.

Call overhead: a ctypes call converts each Python list to a C array in Python code and then crosses
the C boundary. The pyo3 module does the conversion in Rust. Thus the pyo3 call overhead is smaller,
most for short series. The gate step "Python: maturin wheel build" prints the time of one
`eval_series` call through each layer (lines `overhead: ...`).

## Fast transforms and uncertainties

The f32 forms add `_f32` to each name. Inputs and mutable outputs use sample units.

| Function | Inputs | Result |
|---|---|---|
| `values_to_coeffs_fast` | values, coeffs, work | Fills second-kind coefficients. |
| `values_first_to_coeffs_fast` | values, coeffs, work | Fills first-kind coefficients. |
| `coeffs_to_values_fast` | coeffs, values, work | Fills second-kind values. |
| `coeffs_to_values_first_fast` | coeffs, values, work | Fills first-kind values. |
| `fast_work_len` | n | Work length in elements. |
| `values_to_coeffs_u` | values, std_dev, coeffs, coeffs_std | Fills values and standard uncertainties. |
| `coeffs_to_values_u` | coeffs, std_dev, values, values_std | Fills values and standard uncertainties. |
| `eval_series_u` | coeffs, std_dev, x | Value and standard uncertainty. |
| `amplitude_phase` | re, re_std, im, im_std, out | Fills amplitude, its uncertainty, phase and its uncertainty. |

`values_to_coeffs` and `coeffs_to_values` also accept `std_dev=None`.
With uncertainties, they fill the existing output and return a list of standard uncertainties.
`eval_series` also accepts `std_dev=None`. With uncertainties, it returns a value and a standard uncertainty.
Each std_dev is finite and not negative. One value applies to every sample.
Errors of distinct samples are independent. Linear variances are exact sums of squared kernel terms.
Phase uses radians. Amplitude and standard uncertainty use sample units.
The amplitude helper uses first derivatives and rejects an amplitude within its uncertainty.

```python
import pyrmathcheb as cheb
coeffs = [0.0] * 3
std = cheb.values_to_coeffs([1.0, 0.0, 1.0], coeffs, std_dev=0.1)
print(coeffs[0], std[0])
```
