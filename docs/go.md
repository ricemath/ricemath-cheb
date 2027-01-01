# Pure Go package

The package `cheb` in `go/` ports all 34 public Rust routines. It uses the Go standard library only. It does not call Rust or C.

## Forms with uncertainty that are not in this language yet

| Name | Reason |
| --- | --- |
| `series_add_u` | `SeriesAddU` has no Go form; the Go binding needs its own task. |
| `definite_integral_u` | `DefiniteIntegralU` has no Go form; the Go binding needs its own task. |

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, Float, intervals, errors, fixture reader, gate | done |
| 2 | Points and Clenshaw evaluation | done |
| 3 | Barycentric interpolation and derivatives | done |
| 4 | Calculus and quadrature weights | done |
| 5 | Algebra and monomial conversion | done |
| 6 | Hessenberg eigenvalues, roots, extrema | done |
| 7 | Transforms, adaptive and fixed construction, quotient and composition | done |
| 8 | Document, checked examples, README | done |
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/cheb`; the package name is `cheb`. No third-party Go module is needed.

Install the module from the module proxy:

```sh
go get ricemath.com/cheb@latest
```

See [`go/README.md`](../go/README.md) for a short guide and [`go/INSTALL.md`](../go/INSTALL.md) for more options.

Import `ricemath.com/cheb` as `cheb` in your Go source.

## API

`Float` is the type set `~float32 | ~float64`. Functions accept `float32`, `float64`, and defined types with either underlying type. The type comes from the arguments; use an explicit type argument when needed.

A series is a slice `c` with `p(t) = sum_k c[k] T_k(x)` and `x = (t - mid) / half` on an interval `[a, b]`. The unit coordinate `x` has no physical unit. Let U be the unit of the coefficients or samples, and V the unit of the interval coordinate `t`. Points are in rising order. Lengths and orders count elements, not bytes.

| Rust type, constant, or method | Go name | Meaning and units |
|---|---|---|
| `Float`, `f32`, `f64` | `Float`, `float32`, `float64` | Supported floating-point types |
| `Interval<T>` | `Interval[T]` | Closed interval, ends in V |
| `Interval::new(a, b)` | `NewInterval` | Returns an interval and an error |
| `Interval::unit()` | `IntervalUnit` | Unit interval [-1, 1] |
| `Interval::a()`, `Interval::b()` | `Interval.A`, `Interval.B` | Ends in V |
| `Interval::mid()`, `Interval::half_width()` | `Interval.Mid`, `Interval.HalfWidth` | Midpoint and half-width in V |
| `Interval::from_unit(x)` | `Interval.FromUnit` | Maps unit coordinate to V |
| `Interval::to_unit(t)` | `Interval.ToUnit` | Maps V to unit coordinate |
| `MAX_LEN`, `MAX_ORDER` | No exported constants | Limits 4097 and 256 |
| Crate version | `Version` | Version of the Rust crate being ported |
| `Error` | `error` | Six concrete pointer types and sentinels below |

All numeric routines return an error, with `nil` on success. Check the error before using a result. See the comments in [`go/`](../go/) and the Rust [`spec/`](../spec/) files for input checks and slice lengths.

| Rust function | Go name | Result and units |
|---|---|---|
| `chebyshev_points_first` | `ChebyshevPointsFirst` | Writes n unit coordinates, first kind |
| `chebyshev_points_second` | `ChebyshevPointsSecond` | Writes n unit coordinates, second kind |
| `eval_series` | `EvalSeries` | Value in U at unit coordinate x |
| `eval_series_on` | `EvalSeriesOn` | Value in U at t in V |
| `values_to_coeffs` | `ValuesToCoeffs` | n coefficients in U from second-kind samples |
| `coeffs_to_values` | `CoeffsToValues` | n second-kind values in U |
| `values_first_to_coeffs` | `ValuesFirstToCoeffs` | n coefficients in U from first-kind samples |
| `coeffs_to_values_first` | `CoeffsToValuesFirst` | n first-kind values in U |
| `barycentric_weights_first` | `BarycentricWeightsFirst` | n first-kind weights, no unit |
| `barycentric_weights_second` | `BarycentricWeightsSecond` | n second-kind weights, no unit |
| `barycentric_eval` | `BarycentricEval` | Interpolated second-kind value in U at x |
| `barycentric_eval_first` | `BarycentricEvalFirst` | Interpolated first-kind value in U at x |
| `barycentric_derivative` | `BarycentricDerivative` | Second-kind derivative with respect to unit x, in U |
| `barycentric_derivative_first` | `BarycentricDerivativeFirst` | First-kind derivative with respect to unit x, in U |
| `derivative` | `Derivative` | N coefficients in U/V; last entry zero |
| `integral` | `Integral` | N+1 coefficients in U*V; F(a) = 0 |
| `definite_integral` | `DefiniteIntegral` | Integral over [a, b] in U*V |
| `derivative_at` | `DerivativeAt` | Derivative at t in V, result in U/V |
| `derivative_n` | `DerivativeN` | N coefficients of order m, in U/V^m |
| `integral_between` | `IntegralBetween` | Integral from u to v in V, result in U*V |
| `clenshaw_curtis_weights` | `ClenshawCurtisWeights` | Second-kind integration weights on [-1, 1], no unit |
| `fejer_weights` | `FejerWeights` | First-kind integration weights on [-1, 1], no unit |
| `series_add` | `SeriesAdd` | max(len(a), len(b)) coefficients in their common unit |
| `series_multiply` | `SeriesMultiply` | Truncated product, unit of a times unit of b |
| `series_multiply_x` | `SeriesMultiplyX` | N+1 coefficients of x*p, in U |
| `series_from_monomial` | `SeriesFromMonomial` | N Chebyshev coefficients in U from powers of x |
| `series_to_monomial` | `SeriesToMonomial` | N power coefficients in U; work needs 2*N entries |
| `series_quotient` | `SeriesQuotient` | Interpolant of a/b, unit of a divided by unit of b |
| `series_compose` | `SeriesCompose` | Interpolant of f(g(x)), unit of f; g is a unit coordinate |
| `hessenberg_eigenvalues` | `HessenbergEigenvalues` | n real and n imaginary parts, unit of matrix h |
| `roots` | `Roots` | Count and sorted real roots in V |
| `series_extrema` | `SeriesExtrema` | [t_min, min, t_max, max], units [V, U, V, U] |
| `from_fn` | `FromFn` | N coefficients in U from f(t), t in V |
| `from_fn_adaptive` | `FromFnAdaptive` | Chopped length L and coefficients in U |
| `minimax` | `Minimax` | Best polynomial of a degree for f; `MinimaxResult` holds the levelled error and the largest error in U, the solves and the status |
| `minimax_weighted` | `MinimaxWeighted` | The same for the weighted error w (p - f), with w above 0 |
| `minimax_work_len` | `MinimaxWorkLen` | Scratch count `7 (degree + 2) + 2` for degree 0 to 50 |

The Go port of the Remez method is a native translation of the Rust code. Call `Minimax(f, a, b, degree, DefaultMinimaxOptions[float64](), coeffs, work)`. `coeffs` has `degree + 1` entries and `work` has `MinimaxWorkLen(degree)` entries. `Tol` is relative and `MaxIter` is 1 or more. The result `MinimaxResult` has `LevelledError`, `MaxError`, `Iterations` and `Status` (`MinimaxConverged` or `MinimaxRoundingLimit`). The errors are `TooLargeError` (degree above 50), `InvalidInputError` (a, b, tol, max_iter, f, w), `LengthMismatchError`, `SliceTooShortError` and `NoConvergenceError`. The example `ExampleMinimax` in `remez_test.go` gives the error 0.1250 for `abs` on [-1, 1] with degree 2, and `go test` checks its output.

The fast transforms use an FFT. `ValuesToCoeffsFast` and
`CoeffsToValuesFast` use second-kind nodes. `ValuesFirstToCoeffsFast` and
`CoeffsToValuesFirstFast` use first-kind nodes. Node order, units, and
coefficient normalization match the direct functions.
Call `FastWorkLen` as `FastWorkLen[T](n)` for the scratch count and pass three disjoint slices.
Input and output lengths must match, from 1 through `FastMaxLen` (2^24).
All input entries must be finite. The functions return a length error for an
invalid input size, an input error for a nonfinite value, a length mismatch
for the output, or a short-slice error for work. Errors precede output writes.
The direct functions keep their 4097 limit and their arithmetic.
The FFT uses radix two or Bluestein convolution. It allocates no memory.
The large f64 round trip test uses coefficients in [-0.5,0.5] and an
absolute error bound of 2e-10. Float32 uses single precision arithmetic.
Rust timing samples first show all four fast forms faster at n = 256.
The measured round-trip errors through 2^20, timing method, and limits of
this crossover result are in [fast-transforms.md](fast-transforms.md).

`ValuesToCoeffsU`, `CoeffsToValuesU`, and `EvalSeriesU` return the value
and its standard deviation for independent input errors. Their value results
have the same bits as the direct functions. These forms use second-kind nodes
for the transforms and keep the direct length limit of 4097. Pass one standard
deviation for all inputs, or one for each input. Each must be finite and not
negative. A bad standard deviation or length returns an error named `std_dev`.
The variance is the sum of the squared kernel weights times the input variances.
`AmplitudePhase` converts real and imaginary parts and their standard deviations
to amplitude, phase in radians, and their standard deviations. It returns an
`amplitude` error when the amplitude is no greater than its standard deviation.

## Errors

Use `errors.Is(err, sentinel)` to test the kind, also through wrapped errors. Use `errors.As(err, &detail)` to read fields. The detail variable has a pointer type, for example `var detail *cheb.EmptySliceError`. These six concrete types implement `error` and match their own sentinel. There is no global error state.

| Rust Error variant | Go sentinel | Go concrete type and fields |
|---|---|---|
| `InvalidInput` | `ErrInvalidInput` | `*InvalidInputError`: Name, Reason |
| `TooLarge` | `ErrTooLarge` | `*TooLargeError`: Name, Value, Max |
| `LengthMismatch` | `ErrLengthMismatch` | `*LengthMismatchError`: Name, Expected, Found |
| `SliceTooShort` | `ErrSliceTooShort` | `*SliceTooShortError`: Name, Needed, Found |
| `EmptySlice` | `ErrEmptySlice` | `*EmptySliceError`: Name |
| `NoConvergence` | `ErrNoConvergence` | `*NoConvergenceError`: Reason |

The concrete error texts equal the Rust `Display` texts. Braces below mark field substitutions. They are not printed:

```text
invalid input {name}: {reason}
{name} = {value} is above the limit {max}
slice {name} has length {found}, it must have length {expected}
slice {name} has length {found}, it must have length {needed} or more
slice {name} is empty
no convergence: {reason}
```

## Results and bits

The Go functions take the steps of the Rust code. The transcendental functions in Go's `math` package use different algorithms from `libm`. Go also computes the float32 transcendental functions in float64, then rounds to float32. Go results can differ from Rust results in the last bits; they are not bit-identical to Rust.

The Go tests hold each replayed result within the tolerance of its fixture row, with the same bounds as the Rust tests. These checks cover the fixture inputs. They are not error guarantees for all inputs.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product, so no architecture fuses it into an FMA. This preserves the separate multiplication and addition steps.

## Tests

Tests replay these generated files in `tests/fixtures/`, in both the base and `_f32` forms: `points.tsv`, `eval.tsv`, `coeffs.tsv`, `interp.tsv`, `calculus.tsv`, `algebra.tsv`, `eigen.tsv`, `roots.tsv`, `adaptive.tsv`. They also replay `tests/data/` tables `bary_derivative.tsv`, `calculus2.tsv`, `quad_weights.tsv`, `monomial.tsv`, `quotient_compose.tsv`, and `extrema.tsv`, with their `_f32` forms. Tests include input errors and polynomial identities.

Run the full gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Go steps use the installed tools. They do not download tools or modules. Missing tools produce `SKIPPED` lines. With Go installed, the steps check that `go.sum` and `require` dependencies are absent. They run these commands from `go/` unless the command includes the `go/` path:

```sh
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
go build ./...
go vet ./...
# From the repository root; both commands must print nothing:
gofumpt -l go
goimports -l go
# From go/; golangci-lint reads go/.golangci.yml:
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The gate uses the race detector when a C compiler is installed. Otherwise, it runs the tests and benchmarks with `CGO_ENABLED=0` and no race detector. The cross builds include big-endian linux/s390x.

## Example

[`go/example_test.go`](../go/example_test.go) contains five checked examples: `ExampleSeriesAdd`, `ExampleDerivative`, `ExampleHessenbergEigenvalues`, `ExampleChebyshevPointsFirst`, and `Example_errors`. Each uses `fmt.Printf` and an `Output` comment that `go test` checks, with 10 significant digits for numeric values.

`interp.tsv` holds only barycentric interpolation rows. These examples use the first good row for their routine in `algebra.tsv`, `calculus.tsv`, `eigen.tsv`, and `points.tsv`. The error example uses an empty coefficient slice, which Rust also rejects.

Import `fmt`, `errors`, and `cheb` as shown above. The following snippets are function bodies. `TestDocsGoHoldsTheExample` keeps both marked snippets and their combined output equal to this document. `TestDocsGoNamesEveryFunction` checks that this document names all 34 Go ports.

```go
// Add two constant series. The caller supplies the output slice.
a, b := []float64{-0.5}, []float64{1}
out := make([]float64, 1)
if err := cheb.SeriesAdd(a, b, out); err != nil {
	panic(err)
}
fmt.Printf("sum: %.10g\n", out[0])
```

```go
// An empty coefficient slice is also invalid in Rust.
_, err := cheb.EvalSeries([]float64{}, 0)
fmt.Printf("empty slice: %t\n", errors.Is(err, cheb.ErrEmptySlice))
var detail *cheb.EmptySliceError
if errors.As(err, &detail) {
	fmt.Printf("field: %s\nerror: %s\n", detail.Name, detail)
}
```

<!-- expected output of go/example_test.go -->
```text
sum: 0.5
empty slice: true
field: coeffs
error: slice coeffs is empty
```

## cgo package

Import `ricemath.com/cheb/cgo` as `chebcgo`.
Build the static library from the repository root first:

```sh
cargo build --release -p ricemath-cheb-capi
```

The package needs cgo and a C compiler. It returns the Rust results through
the C library. It covers the 21 numeric C routines in both precisions.
Use the pure Go interval and error types. The float64 names match `cheb`;
the float32 names have the `F32` suffix. See the package comment for the
13 routines that have no C entry point. Slices in one call must not overlap.
Callback panics return through C first, then panic again in Go.
With `CGO_ENABLED=0`, this package builds its package comment only.

One run used the first good row of `interp.tsv` (one sample) for each
benchmark. The command was `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/`.
The CPU model was Intel Xeon E5-2650 v4 @ 2.20GHz.

| Benchmark | ns/op |
|---|---:|
| ValuesToCoeffsGo | 978 |
| ValuesToCoeffsCgo | 36063 |
| SeriesAddGo | 1491 |
| SeriesAddCgo | 9169 |

A single iteration includes cold-call costs. These results do not predict
throughput for larger arrays. Choose `cheb` by default for simple builds,
all 34 routines, and cross builds without C. Choose `chebcgo` when results
must use the Rust implementation and its `libm` operations. A callback still
computes its own sample values in Go.
