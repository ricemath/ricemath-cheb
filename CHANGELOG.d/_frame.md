# Release notes

## Unreleased

<!-- parts -->
- GitHub check: the gate runs with corrected tool versions from the updated shared image.

Changes after the last release. These tools are in this repository. No package registry holds them.
- NuGet package: `bash csharp/pack.sh` builds `RiceMath.Cheb`, checks its metadata and runs the C# fixture replay against it. `nuget.yml` builds and tests the package and uploads the artifact `nuget-package`. It publishes nothing.


- COBOL page: the example is the whole program, from IDENTIFICATION DIVISION to END PROGRAM. `cobol/tools/check.sh` compiles the first program block of the page, runs it and compares its output with the output block.
- Pages for Kotlin, PHP, Swift and Visual Basic say that each package is in preparation. The Languages line links to them. The gate runs `gate.sh` of each of these folders when it exists.

- C library: the shared library no longer names its build folder. A program that links with it finds it in the folder where it is installed, on Linux and macOS.

- Source package: `tools/python/build_sdist.sh OUT_FOLDER` builds the Python source package in the gate and in `wheels.yml`. It moves the licence copies out of `python/` for the build and puts them back at exit, because maturin refuses a second copy of the root licence files. The workflow no longer copies them.

- NOTICE now holds the licence texts of the crates that compiled packages contain (tools/third_party_notices.py, checked by the gate). libm is MIT only. The Python package carries NOTICE.

- Package tests: the gate and `release-ci.yml` unpack the crate package and run `cargo test` there; tests that read files outside the package or start python3 (`ada_coverage`, `fn_docs`, `oracle_density`, `readme_links_repo`, `refactory6`, `refactory8`, `replay_guard`) are left out of the package and still run in the gate.

- Gate workflow: `ci.yml` runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are gated on the developer's computer before the merge.

- Gate: the Ada gnatcheck step puts `$HOME/.local/opt/gnatcheck/gate-bin` first on PATH when it exists, reads `ada/gnatcheck.rules` by absolute path, and uses the rule name `Metrics_Cyclomatic_Complexity:20`. Three subprograms above 20 are split into private helpers (`Eigen`, `Fast`, `Remez`) with no change of result.
- Go, Ada, WebAssembly and JavaScript: `minimax`, `minimax_weighted` and `minimax_work_len` (Go and Ada are native ports of `src/remez.rs`; all are replayed on `tests/data/remez.tsv`); the Excel add-in names them as not offered, because a worksheet cannot pass a callback.
- Gate: when the Ada gnatcheck step fails, it prints the file, line, column and rule of each finding from `gnatcheck.out`, and it deletes an old `gnatcheck.out` before it runs.
- Java, Fortran, COBOL and Excel XLL: the `_u` forms of `values_to_coeffs`, `coeffs_to_values` and `eval_series` (Excel XLL: also `series_extrema`, `series_quotient`, `series_compose`); the coverage tests of the four folders read the C header.

- R and Perl: `values_to_coeffs_u`, `coeffs_to_values_u`, `eval_series_u` and `amplitude_phase`. Ada: the `_u` forms and the barycentric eval and derivative routines. Excel: header coverage test; `eval_series_u` is the `std_dev` option of `EVAL_SERIES`. Ada: `Roots`, `Series_Extrema` and the four fast transforms with `Work_Length` (packages `Roots` and `Fast`), each replayed on the reference data; a test reads the C header and fails when a function is not in the Ada specs.
- Fortran, COBOL and Excel XLL: Fortran has the minimax functions; the COBOL and Excel XLL pages name them as not offered, because they take callbacks.
- C library, Python (ctypes), R, Perl and Fortran: `minimax`, `minimax_weighted` and `minimax_work_len` (`rm_cheb_minimax*` in C); a callback error does not cross the C call.
- Python: the workflow `wheels.yml` builds a source package (`extra-sdist`) and wheels for free-threaded Python 3.14t (`extra-freethreaded-*`); `publish` does not take them; see [docs/python-notes.md](docs/python-notes.md).
- Rust: `minimax`, `minimax_weighted` and `minimax_work_len` find the best polynomial of degree 0 to 50 for a function (Remez method); see [docs/expansion/remez-minimax.md](docs/expansion/remez-minimax.md).
- C release archives for Windows on ARM64 and for the levels x86-64-v3 and x86-64-v4 (Linux and Windows x86-64), each replayed against the baseline results; see [docs/c-api.md](docs/c-api.md).
- C# package `RiceMath.Cheb` in `csharp/`, with the C library for five platforms. The workflow `.github/workflows/nuget.yml` builds it. Nothing is published yet; see [csharp/README.md](csharp/README.md).
- C library in `capi/`: a static and a shared library with the header `capi/include/ricemath_cheb.h`. Every routine works in `f64` and `f32`. Build it from a checkout; see [docs/c-api.md](docs/c-api.md).
- Go package in `go/`. `go get` does not work yet. Build it from a checkout; see [docs/go.md](docs/go.md).
- Perl, MATLAB and Octave, and Excel wrappers. Build them from a checkout; see [docs/perl.md](docs/perl.md), [docs/matlab.md](docs/matlab.md) and [docs/excel-xll.md](docs/excel-xll.md).
- Rust and Go: four FFT transforms for first-kind and second-kind nodes, with a
  `2^24` input limit and caller scratch space. Direct transforms keep their 4097 limit.
- Rust and Go: uncertainty (`_u`) forms of the second-kind direct transforms and
  series evaluation. Independent input errors propagate as sums of squared weights.
  Value results keep the bits of the direct functions. An amplitude and phase helper
  returns standard deviations and rejects amplitude no greater than its uncertainty.
- Measured transform crossover lengths and error growth through `2^20` are in
  [docs/fast-transforms.md](docs/fast-transforms.md).
- R, Perl and Java: `amplitude_phase` and the four fast transforms of the C library; Excel XLL: `CHEB.BARYCENTRIC_DERIVATIVE` and `CHEB.BARYCENTRIC_DERIVATIVE_FIRST`. `from_fn_adaptive` cannot be an XLL function (it needs a callback); see [docs/excel-xll.md](docs/excel-xll.md). R has a user page, [r/README.md](r/README.md).
- Ada: `Series_Quotient`, `Series_Compose` (package `Construct`) and `Amplitude_Phase` (package `Uncertainty`), tested against `tests/data/quotient_compose*.tsv`. `series_extrema` and the fast transforms are added later in this list. The barycentric evaluation and derivative routines are in Ada (see the first item above).
- Fortran and COBOL: the four fast transforms, `fast_work_len` and `amplitude_phase` of the C library, tested against the reference data. `from_fn_adaptive` stays out of COBOL (a callback cannot be a COBOL program).
- Plain-language pages for every function in [docs/pages/functions.md](docs/pages/functions.md).

## Python: `pyrmathcheb` 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Rust: `ricemath-cheb` 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## JavaScript and TypeScript: `@ricemath/cheb` 0.1.1 (2026-12-12)

- First release on npm.
- A WebAssembly module with a JavaScript wrapper. Every routine of the Rust crate is available.
- The results have the same bits as the Rust build.

## Python: `pyrmathcheb` 0.1.1 (2026-12-11)

- First release on PyPI.
- A Python package that calls the C library through `ctypes`.
- A checked example and notes in [docs/python.md](docs/python.md).

## Rust: `ricemath-cheb` 0.1.1 (2026-12-08)

- A new README for users, with install steps and an example.
- The package on crates.io has the same routines as 0.1.0.

## Rust: `ricemath-cheb` 0.1.0 (2026-12-07)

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
