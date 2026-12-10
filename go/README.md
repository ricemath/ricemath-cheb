# cheb

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/cheb.svg)](https://pkg.go.dev/ricemath.com/cheb)

The package `cheb` calculates with Chebyshev series on an interval. It gives Chebyshev points, coefficients from function values, Clenshaw evaluation, barycentric interpolation, adaptive approximation, derivatives, integrals, series algebra, and real roots. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/cheb@latest
```

Use Go 1.24 or newer. The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	cheb "ricemath.com/cheb"
)

func main() {
	// Add two constant series. The caller supplies the output slice.
	a, b := []float64{-0.5}, []float64{1}
	out := make([]float64, 1)
	if err := cheb.SeriesAdd(a, b, out); err != nil {
		panic(err)
	}
	fmt.Printf("sum: %.10g\n", out[0])
}
```

```text
sum: 0.5
```

## Functions

| Name | Meaning |
|---|---|
| `Float` | Type set of `float32` and `float64` |
| `Interval`, `NewInterval`, `IntervalUnit` | Closed interval and its constructors |
| `Version` | Version of the Rust crate that this module ports |
| `ChebyshevPointsFirst`, `ChebyshevPointsSecond` | Unit coordinates of both kinds |
| `EvalSeries`, `EvalSeriesOn` | Clenshaw evaluation at x or at t |
| `ValuesToCoeffs`, `CoeffsToValues` | Second-kind samples and coefficients |
| `ValuesFirstToCoeffs`, `CoeffsToValuesFirst` | First-kind samples and coefficients |
| `BarycentricWeightsFirst`, `BarycentricWeightsSecond` | Barycentric weights |
| `BarycentricEval`, `BarycentricEvalFirst` | Barycentric interpolation |
| `BarycentricDerivative`, `BarycentricDerivativeFirst` | Barycentric derivative |
| `Derivative`, `DerivativeAt`, `DerivativeN` | Series derivatives |
| `Integral`, `DefiniteIntegral`, `IntegralBetween` | Series integrals |
| `ClenshawCurtisWeights`, `FejerWeights` | Quadrature weights |
| `SeriesAdd`, `SeriesMultiply`, `SeriesMultiplyX` | Sum and products |
| `SeriesFromMonomial`, `SeriesToMonomial` | Power-basis conversion |
| `SeriesQuotient`, `SeriesCompose` | Quotient and composition |
| `HessenbergEigenvalues` | Eigenvalues of a Hessenberg matrix |
| `Roots`, `SeriesExtrema` | Real roots and extrema |
| `FromFn`, `FromFnAdaptive` | Construction from a function |

## Errors

Every numeric function returns an error. Use `errors.Is(err, cheb.ErrEmptySlice)` to test the kind. The sentinels are `ErrInvalidInput`, `ErrTooLarge`, `ErrLengthMismatch`, `ErrSliceTooShort`, `ErrEmptySlice`, and `ErrNoConvergence`. Use `errors.As` with a pointer type, for example `*cheb.EmptySliceError`, to read the fields. The error texts equal the Rust `Display` texts.

## Accuracy

The Go functions take the steps of the Rust code. The transcendental functions of Go's `math` package use other algorithms than `libm`. Go computes the float32 transcendental functions in float64. Go results can differ from Rust results in the last bits. The tests hold each replayed result within the tolerance of its fixture row. These checks cover the fixture inputs. They are not error guarantees for all inputs.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/cheb
- https://github.com/ricemath/ricemath-cheb/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
