# cheb, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

The Go package `cheb` has all 34 routines of the Rust crate `ricemath-cheb`. It needs no cgo and no other module.

## Install

Go has no release yet, so `go get` does not work. Build and test the package from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-cheb
cd ricemath-cheb/go
go test ./...
```

- Go version: 1.24 or newer.
- Platforms: any platform that Go supports. The package needs no C compiler.
- To use the package in your own program, add this line to your `go.mod` and set the path to your checkout:
  `replace ricemath.com/cheb => /path/to/ricemath-cheb/go`
- Import line: `import cheb "ricemath.com/cheb"`

## Quick start

A program that gets a result. It adds two series of one term each:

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

A program that shows an error. An empty slice is not valid input:

```go
package main

import (
	"errors"
	"fmt"

	cheb "ricemath.com/cheb"
)

func main() {
	_, err := cheb.EvalSeries([]float64{}, 0)
	fmt.Printf("empty slice: %t\n", errors.Is(err, cheb.ErrEmptySlice))
	var detail *cheb.EmptySliceError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s\nerror: %s\n", detail.Name, detail)
	}
}
```

```text
empty slice: true
field: coeffs
error: slice coeffs is empty
```

## Functions

Every numeric function takes slices that you create, and returns an `error`. The value `nil` means success. In the examples below, `T` is `float32` or `float64`. Each example is a piece of a program. It uses the imports `fmt` and `cheb "ricemath.com/cheb"`.

An interval comes from `cheb.NewInterval(a, b)` or `cheb.IntervalUnit[T]()`. Length limits: 4097 for a series, 256 for a degree or an order.

| Function | What it does |
|---|---|
| [`ChebyshevPointsFirst`](#chebyshevpointsfirst) | Gives you the places where you should read a function, when you want n points that stay inside the interval. |
| [`ChebyshevPointsSecond`](#chebyshevpointssecond) | Gives you the places where you should read a function, when you want n points that include both ends of the interval. |
| [`ValuesToCoeffs`](#valuestocoeffs) | Turns n readings of a function into the n numbers of its series. |
| [`CoeffsToValues`](#coeffstovalues) | Turns the numbers of a series back into readings at the second-kind points. |
| [`ValuesFirstToCoeffs`](#valuesfirsttocoeffs) | Turns n readings of a function into the n numbers of its series. |
| [`CoeffsToValuesFirst`](#coeffstovaluesfirst) | Turns the numbers of a series back into readings at the first-kind points. |
| [`EvalSeries`](#evalseries) | Tells you the value of a series at one point, when the series lives on the range -1 to 1. |
| [`EvalSeriesOn`](#evalserieson) | Tells you the value of a series at one point of your own interval. |
| [`BarycentricWeightsSecond`](#barycentricweightssecond) | Gives you the fixed weights for n second-kind points. |
| [`BarycentricWeightsFirst`](#barycentricweightsfirst) | Gives you the fixed weights for n first-kind points. |
| [`BarycentricEval`](#barycentriceval) | Tells you the value of a curve between its samples, with no series. |
| [`BarycentricEvalFirst`](#barycentricevalfirst) | Tells you the value of a curve between its samples, with no series. |
| [`BarycentricDerivative`](#barycentricderivative) | Tells you the slope of a curve at one point, from readings at the second-kind points. |
| [`BarycentricDerivativeFirst`](#barycentricderivativefirst) | Tells you the slope of a curve at one point, from readings at the first-kind points. |
| [`FromFn`](#fromfn) | Builds a series from a function that you can call. |
| [`FromFnAdaptive`](#fromfnadaptive) | Builds a series from a function, and picks the number of terms for you. |
| [`Derivative`](#derivative) | Gives you the series of the slope of a curve. |
| [`Integral`](#integral) | Gives you the series of the area under a curve, counted from the left end. |
| [`DefiniteIntegral`](#definiteintegral) | Tells you the total area under a curve from its left end to its right end. |
| [`DerivativeAt`](#derivativeat) | Tells you the slope of a series at one point of your interval. |
| [`DerivativeN`](#derivativen) | Gives you the series of the m-th slope of a curve. |
| [`IntegralBetween`](#integralbetween) | Tells you the area under a curve between two points that you choose. |
| [`ClenshawCurtisWeights`](#clenshawcurtisweights) | Gives you the weights of an area rule for n second-kind points. |
| [`FejerWeights`](#fejerweights) | Gives you the weights of an area rule for n first-kind points. |
| [`SeriesAdd`](#seriesadd) | Adds two series. |
| [`SeriesMultiply`](#seriesmultiply) | Multiplies two series. |
| [`SeriesMultiplyX`](#seriesmultiplyx) | Multiplies a series by the plain variable x. |
| [`SeriesFromMonomial`](#seriesfrommonomial) | Turns a list of powers of x into a Chebyshev series. |
| [`SeriesToMonomial`](#seriestomonomial) | Turns a Chebyshev series into a list of powers of x. |
| [`SeriesQuotient`](#seriesquotient) | Divides one series by another. |
| [`SeriesCompose`](#seriescompose) | Puts one series inside another. |
| [`HessenbergEigenvalues`](#hessenbergeigenvalues) | Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. |
| [`Roots`](#roots) | Finds the places where a curve equals zero. |
| [`SeriesExtrema`](#seriesextrema) | Finds the lowest and the highest value of a curve on its interval. |

#### Points

### `ChebyshevPointsFirst`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `err := cheb.ChebyshevPointsFirst(out)`, with the signature `func ChebyshevPointsFirst[T Float](out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none (unit coordinate) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** no value: the function fills the slice and returns only `error`. The points on the unit interval, from -1 up to 1. The ends are not included.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `out` has length 0, or length above 4097.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```go
out := make([]float64, 3)
err := cheb.ChebyshevPointsFirst(out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[-0.866025 0.000000 0.866025]
```

- **Method:** It uses the cosine formula for the first-kind points.

### `ChebyshevPointsSecond`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `err := cheb.ChebyshevPointsSecond(out)`, with the signature `func ChebyshevPointsSecond[T Float](out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none (unit coordinate) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** no value: the function fills the slice and returns only `error`. The points on the unit interval, from -1 up to 1. The ends are included.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `out` has length 0, or length above 4097.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```go
out := make([]float64, 3)
err := cheb.ChebyshevPointsSecond(out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[-1.000000 0.000000 1.000000]
```

- **Method:** It uses the cosine formula for the second-kind points.

#### Values and coefficients

### `ValuesToCoeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `err := cheb.ValuesToCoeffs(values, coeffs)`, with the signature `func ValuesToCoeffs[T Float](values, coeffs []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the second-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `coeffs` | `[]T` | units of the curve | an empty list to fill. | It must have the same length as `values`. |

- **Result:** no value: the function fills the slice and returns only `error`. The coefficients of the series, in `coeffs`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```go
values := []float64{1, 2, 4}
coeffs := make([]float64, 3)
err := cheb.ValuesToCoeffs(values, coeffs)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", coeffs)
```

```text
[2.250000 1.500000 0.250000]
```

- **Method:** It applies a cosine transform to the values.

### `CoeffsToValues`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `err := cheb.CoeffsToValues(coeffs, values)`, with the signature `func CoeffsToValues[T Float](coeffs, values []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `values` | `[]T` | units of the curve | an empty list to fill. | It must have the same length as `coeffs`. |

- **Result:** no value: the function fills the slice and returns only `error`. The values at the second-kind points, in `values`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```go
coeffs := []float64{2.5, 1.5, 1}
values := make([]float64, 3)
err := cheb.CoeffsToValues(coeffs, values)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", values)
```

```text
[2.000000 1.500000 5.000000]
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `ValuesFirstToCoeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `err := cheb.ValuesFirstToCoeffs(values, coeffs)`, with the signature `func ValuesFirstToCoeffs[T Float](values, coeffs []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the first-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `coeffs` | `[]T` | units of the curve | an empty list to fill. | It must have the same length as `values`. |

- **Result:** no value: the function fills the slice and returns only `error`. The coefficients of the series, in `coeffs`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```go
values := []float64{1, 2, 4}
coeffs := make([]float64, 3)
err := cheb.ValuesFirstToCoeffs(values, coeffs)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", coeffs)
```

```text
[2.333333 1.732051 0.333333]
```

- **Method:** It applies a cosine transform for the first-kind points.

### `CoeffsToValuesFirst`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `err := cheb.CoeffsToValuesFirst(coeffs, values)`, with the signature `func CoeffsToValuesFirst[T Float](coeffs, values []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `values` | `[]T` | units of the curve | an empty list to fill. | It must have the same length as `coeffs`. |

- **Result:** no value: the function fills the slice and returns only `error`. The values at the first-kind points, in `values`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```go
coeffs := []float64{2.5, 1.5, 1}
values := make([]float64, 3)
err := cheb.CoeffsToValuesFirst(coeffs, values)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", values)
```

```text
[1.700962 1.500000 4.299038]
```

- **Method:** It reads the series at each point with the Clenshaw method.

#### Reading a series

### `EvalSeries`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `value, err := cheb.EvalSeries(coeffs, x)`, with the signature `func EvalSeries[T Float](coeffs []T, x T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `x` | `T` | none (unit coordinate) | the point. | It must be finite. The result is accurate for -1 to 1. |

- **Result:** `T` and an `error`. The value of the series at `x`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `x` is not finite.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```go
v, err := cheb.EvalSeries([]float64{1.5, 2, 0.5}, 0.5)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", v)
```

```text
2.250000
```

- **Method:** It uses the Clenshaw method.

### `EvalSeriesOn`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `value, err := cheb.EvalSeriesOn(interval, coeffs, t)`, with the signature `func EvalSeriesOn[T Float](interval Interval[T], coeffs []T, t T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of the interval | the range of the series. | none |
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `t` | `T` | units of the interval | the point, in the units of the interval. | It must be finite. The result is accurate from `a` to `b`. |

- **Result:** `T` and an `error`. The value of the series at `t`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```go
iv, _ := cheb.NewInterval(0.0, 2.0) // 0 is below 2, so there is no error
c := []float64{1.5, 2, 0.5} // the series of t*t on [0, 2]
v, err := cheb.EvalSeriesOn(iv, c, 1.5)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", v)
```

```text
2.250000
```

- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

#### Reading values between points

### `BarycentricWeightsSecond`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `err := cheb.BarycentricWeightsSecond(out)`, with the signature `func BarycentricWeightsSecond[T Float](out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none (weights have no unit) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** no value: the function fills the slice and returns only `error`. n weights, one for each point.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `out` has length 0, or length above 4097.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```go
out := make([]float64, 3)
err := cheb.BarycentricWeightsSecond(out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[0.500000 -1.000000 0.500000]
```

- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `BarycentricWeightsFirst`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `err := cheb.BarycentricWeightsFirst(out)`, with the signature `func BarycentricWeightsFirst[T Float](out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none (weights have no unit) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** no value: the function fills the slice and returns only `error`. n weights, one for each point.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `out` has length 0, or length above 4097.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```go
out := make([]float64, 3)
err := cheb.BarycentricWeightsFirst(out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[0.500000 -1.000000 0.500000]
```

- **Method:** It uses the closed formula for the first-kind weights.

### `BarycentricEval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `value, err := cheb.BarycentricEval(values, x)`, with the signature `func BarycentricEval[T Float](values []T, x T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the second-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `x` | `T` | none (unit coordinate) | the point to read. | It must be finite. The result is accurate for -1 to 1. |

- **Result:** `T` and an `error`. The value at `x`. If `x` is one of the points, you get that exact reading.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```go
v, err := cheb.BarycentricEval([]float64{1, 2, 4}, 0.5)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", v)
```

```text
2.875000
```

- **Method:** It uses the barycentric formula with the second-kind weights.

### `BarycentricEvalFirst`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `value, err := cheb.BarycentricEvalFirst(values, x)`, with the signature `func BarycentricEvalFirst[T Float](values []T, x T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the first-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `x` | `T` | none (unit coordinate) | the point to read. | It must be finite. The result is accurate for -1 to 1. |

- **Result:** `T` and an `error`. The value at `x`. If `x` is one of the points, you get that exact reading.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```go
v, err := cheb.BarycentricEvalFirst([]float64{1, 2, 4}, 0.5)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", v)
```

```text
3.032692
```

- **Method:** It uses the barycentric formula with the first-kind weights.

### `BarycentricDerivative`

- **In plain words:** Tells you the slope of a curve at one point, from readings at the second-kind points. Use it when you have samples and you want the slope, with no series.
- **Call:** `value, err := cheb.BarycentricDerivative(values, x)`, with the signature `func BarycentricDerivative[T Float](values []T, x T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the second-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `x` | `T` | none (unit coordinate) | the point to read, on the unit interval. | It must be finite. |

- **Result:** `T` and an `error`. The slope at `x`, for each unit step of the unit coordinate.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```go
v, err := cheb.BarycentricDerivative([]float64{1, 2, 4}, 0.5)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", v)
```

```text
2.000000
```

- **Method:** It differentiates the barycentric formula with the second-kind weights.

### `BarycentricDerivativeFirst`

- **In plain words:** Tells you the slope of a curve at one point, from readings at the first-kind points. Use it when you have samples and you want the slope, with no series.
- **Call:** `value, err := cheb.BarycentricDerivativeFirst(values, x)`, with the signature `func BarycentricDerivativeFirst[T Float](values []T, x T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the first-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `x` | `T` | none (unit coordinate) | the point to read, on the unit interval. | It must be finite. |

- **Result:** `T` and an `error`. The slope at `x`, for each unit step of the unit coordinate.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```go
v, err := cheb.BarycentricDerivativeFirst([]float64{1, 2, 4}, 0.5)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", v)
```

```text
2.398717
```

- **Method:** It differentiates the barycentric formula with the first-kind weights.

#### Building a series from a function

### `FromFn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:** `err := cheb.FromFn(f, interval, coeffs, work)`, with the signature `func FromFn[T Float](f func(T) T, interval Interval[T], coeffs, work []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | returns units of the curve | your function. | It must return a finite number at each point of the interval. |
| `interval` | `Interval[T]` | units of the interval | the range to cover. | none |
| `coeffs` | `[]T` | units of the curve | an empty list to fill. | Its length n is the number of terms. Allowed: 1 to 4097. |
| `work` | `[]T` | none (spare space) | a work slice with length at least n. | none |

- **Result:** no value: the function fills the slice and returns only `error`. The n coefficients of the series, in `coeffs`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, `work` is shorter than n, or `f` returns a number that is not finite.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrSliceTooShort` (type `*cheb.SliceTooShortError`): see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```go
iv, _ := cheb.NewInterval(0.0, 2.0) // 0 is below 2, so there is no error
f := func(t float64) float64 { return t * t }
coeffs := make([]float64, 3)
work := make([]float64, 3)
err := cheb.FromFn(f, iv, coeffs, work)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", coeffs)
```

```text
[1.500000 2.000000 0.500000]
```

- **Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.

### `FromFnAdaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:** `count, err := cheb.FromFnAdaptive(f, interval, tol, coeffs, work)`, with the signature `func FromFnAdaptive[T Float](f func(T) T, interval Interval[T], tol T, coeffs, work []T) (int, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | returns units of the curve | your function. | It must return a finite number at each point of the interval. |
| `interval` | `Interval[T]` | units of the interval | the range to cover. | none |
| `tol` | `T` | none (a ratio) | the error that you accept, a number above 0 and below 1. | none |
| `coeffs` | `[]T` | units of the curve | an empty list to fill. | Its length must be at least 33. |
| `work` | `[]T` | none (spare space) | a work slice. | It must hold the largest size that fits in `coeffs`. The sizes are 17, 33, 65, and so on, up to 4097. |

- **Result:** `int` and an `error`. The number of terms that it kept. The coefficients are in the start of `coeffs`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `tol` is not finite or not between 0 and 1, `coeffs` or `work` is too short, `f` returns a number that is not finite, or no size is enough for the tolerance.
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrSliceTooShort` (type `*cheb.SliceTooShortError`): see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
  - `cheb.ErrNoConvergence` (type `*cheb.NoConvergenceError`): see the cases above. Correct it: Use a larger tolerance, or check that the input is a smooth curve.
- **Example:**

```go
iv, _ := cheb.NewInterval(0.0, 2.0) // 0 is below 2, so there is no error
f := func(t float64) float64 { return t * t }
coeffs := make([]float64, 33)
work := make([]float64, 33)
n, err := cheb.FromFnAdaptive(f, iv, 1e-9, coeffs, work)
if err != nil {
		panic(err)
	}
fmt.Printf("%d %.6f\n", n, coeffs[:n])
```

```text
3 [1.500000 2.000000 0.500000]
```

- **Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

#### Slope and area

### `Derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `err := cheb.Derivative(interval, coeffs, out)`, with the signature `func Derivative[T Float](interval Interval[T], coeffs, out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of the interval | the range of the series. | none |
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `out` | `[]T` | see Result | an empty list to fill. | It must have the same length as `coeffs`. |

- **Result:** no value: the function fills the slice and returns only `error`. The coefficients of the slope series, in `out`. The last one is zero.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has a different length.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```go
iv, _ := cheb.NewInterval(0.0, 2.0) // 0 is below 2, so there is no error
c := []float64{1.5, 2, 0.5} // the series of t*t on [0, 2]
out := make([]float64, 3)
err := cheb.Derivative(iv, c, out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[2.000000 2.000000 0.000000]
```

- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `Integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `err := cheb.Integral(interval, coeffs, out)`, with the signature `func Integral[T Float](interval Interval[T], coeffs, out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of the interval | the range of the series. | none |
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `out` | `[]T` | see Result | an empty list to fill. | Its length must be one more than the length of `coeffs`. |

- **Result:** no value: the function fills the slice and returns only `error`. The coefficients of the area series, in `out`. The area at the left end is zero.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```go
iv, _ := cheb.NewInterval(0.0, 2.0) // 0 is below 2, so there is no error
c := []float64{1.5, 2, 0.5} // the series of t*t on [0, 2]
out := make([]float64, 4)
err := cheb.Integral(iv, c, out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[0.833333 1.250000 0.500000 0.083333]
```

- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `DefiniteIntegral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `value, err := cheb.DefiniteIntegral(interval, coeffs)`, with the signature `func DefiniteIntegral[T Float](interval Interval[T], coeffs []T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of the interval | the range of the series. | none |
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |

- **Result:** `T` and an `error`. The area, in the units of the curve times the units of the interval.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, or a coefficient is not finite.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```go
iv, _ := cheb.NewInterval(0.0, 2.0) // 0 is below 2, so there is no error
c := []float64{1.5, 2, 0.5} // the series of t*t on [0, 2]
area, err := cheb.DefiniteIntegral(iv, c)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", area)
```

```text
2.666667
```

- **Method:** It adds the known area of each even term and scales by the half width.

### `DerivativeAt`

- **In plain words:** Tells you the slope of a series at one point of your interval. Use it when you want one slope, not a series.
- **Call:** `value, err := cheb.DerivativeAt(interval, coeffs, t)`, with the signature `func DerivativeAt[T Float](interval Interval[T], coeffs []T, t T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of the interval | the range of the series. | none |
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `t` | `T` | units of the interval | the point, in the units of the interval. | It must be finite. |

- **Result:** `T` and an `error`. The slope at `t`, in the units of the curve per unit of the interval.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```go
iv, _ := cheb.NewInterval(0.0, 2.0) // 0 is below 2, so there is no error
c := []float64{1.5, 2, 0.5} // the series of t*t on [0, 2]
slope, err := cheb.DerivativeAt(iv, c, 1.5)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", slope)
```

```text
3.000000
```

- **Method:** It runs a Clenshaw-type recurrence on the derivative series, then divides by the half width.

### `DerivativeN`

- **In plain words:** Gives you the series of the m-th slope of a curve. Use it when you want the slope of the slope, or higher.
- **Call:** `err := cheb.DerivativeN(interval, coeffs, m, out)`, with the signature `func DerivativeN[T Float](interval Interval[T], coeffs []T, m int, out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of the interval | the range of the series. | none |
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `m` | `int` | count | how many times to take the slope. | It must not be negative. |
| `out` | `[]T` | see Result | an empty list to fill. | It must have the same length as `coeffs`. |

- **Result:** no value: the function fills the slice and returns only `error`. The coefficients of the m-th slope series, in `out`. If `m` is not below the length of `coeffs`, all of them are zero.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, `m` is negative, or `out` has a different length.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```go
iv, _ := cheb.NewInterval(0.0, 2.0) // 0 is below 2, so there is no error
c := []float64{1.5, 2, 0.5} // the series of t*t on [0, 2]
out := make([]float64, 3)
err := cheb.DerivativeN(iv, c, 2, out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[2.000000 0.000000 0.000000]
```

- **Method:** It applies the recurrence for the coefficients of a derivative m times, then scales by the half width.

### `IntegralBetween`

- **In plain words:** Tells you the area under a curve between two points that you choose. Use it when you want the area of a part of the interval.
- **Call:** `value, err := cheb.IntegralBetween(interval, coeffs, u, v)`, with the signature `func IntegralBetween[T Float](interval Interval[T], coeffs []T, u, v T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of the interval | the range of the series. | none |
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `u` | `T` | units of the interval | the start point, in the units of the interval. | It must be finite. |
| `v` | `T` | units of the interval | the end point, in the same units. | It must be finite. |

- **Result:** `T` and an `error`. The area from `u` to `v`, in the units of the curve times the units of the interval. It is negative when `v` is below `u`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `u` or `v` is not finite.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```go
iv, _ := cheb.NewInterval(0.0, 2.0) // 0 is below 2, so there is no error
c := []float64{1.5, 2, 0.5} // the series of t*t on [0, 2]
area, err := cheb.IntegralBetween(iv, c, 0, 1)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", area)
```

```text
0.333333
```

- **Method:** It reads the area series at `v` and at `u` with a Clenshaw-type recurrence, subtracts, and scales by the half width.

### `ClenshawCurtisWeights`

- **In plain words:** Gives you the weights of an area rule for n second-kind points. Multiply each weight by the reading at its point and add them up to get the area on the range -1 to 1.
- **Call:** `err := cheb.ClenshawCurtisWeights(out)`, with the signature `func ClenshawCurtisWeights[T Float](out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none (weights have no unit) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** no value: the function fills the slice and returns only `error`. n weights, one for each second-kind point. They have no unit.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `out` has length 0, or length above 4097.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```go
out := make([]float64, 3)
err := cheb.ClenshawCurtisWeights(out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[0.333333 1.333333 0.333333]
```

- **Method:** It uses the Clenshaw-Curtis formula.

### `FejerWeights`

- **In plain words:** Gives you the weights of an area rule for n first-kind points. Multiply each weight by the reading at its point and add them up to get the area on the range -1 to 1.
- **Call:** `err := cheb.FejerWeights(out)`, with the signature `func FejerWeights[T Float](out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none (weights have no unit) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** no value: the function fills the slice and returns only `error`. n weights, one for each first-kind point. They have no unit.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `out` has length 0, or length above 4097.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```go
out := make([]float64, 3)
err := cheb.FejerWeights(out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[0.444444 1.111111 0.444444]
```

- **Method:** It uses the first rule of Fejer.

#### Adding and multiplying series

### `SeriesAdd`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `err := cheb.SeriesAdd(a, b, out)`, with the signature `func SeriesAdd[T Float](a, b, out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | units of the curve | the first series. | Length 1 to 4097. Each must be finite. |
| `b` | `[]T` | units of the curve | the second series, with the same rules. | The lengths may differ. |
| `out` | `[]T` | see Result | an empty list to fill. | Its length must equal the longer of the two. |

- **Result:** no value: the function fills the slice and returns only `error`. The sum series, in `out`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has the wrong length.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```go
a, b := []float64{1, 2}, []float64{0.5, 0.5, 0.25}
out := make([]float64, 3)
err := cheb.SeriesAdd(a, b, out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[1.500000 2.500000 0.250000]
```

- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `SeriesMultiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `err := cheb.SeriesMultiply(a, b, out)`, with the signature `func SeriesMultiply[T Float](a, b, out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | units of the curve | the first series. | Length 1 to 4097. Each must be finite. |
| `b` | `[]T` | units of the curve | the second series, with the same rules. | none |
| `out` | `[]T` | see Result | an empty list to fill. | Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost. |

- **Result:** no value: the function fills the slice and returns only `error`. The product series, in `out`. Terms that do not fit in `out` are dropped.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has length 0 or above 4097.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```go
a, b := []float64{1, 1}, []float64{1, 1}
out := make([]float64, 3)
err := cheb.SeriesMultiply(a, b, out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[1.500000 2.000000 0.500000]
```

- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `SeriesMultiplyX`

- **In plain words:** Multiplies a series by the plain variable x. Use it to build a curve step by step.
- **Call:** `err := cheb.SeriesMultiplyX(coeffs, out)`, with the signature `func SeriesMultiplyX[T Float](coeffs, out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `out` | `[]T` | see Result | an empty list to fill. | Its length must be one more than the length of `coeffs`. |

- **Result:** no value: the function fills the slice and returns only `error`. The coefficients of x times the series, in `out`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```go
out := make([]float64, 3)
err := cheb.SeriesMultiplyX([]float64{1, 2}, out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[1.000000 1.000000 1.000000]
```

- **Method:** It uses the rule that x times a Chebyshev term is half the sum of the two next terms.

#### Changing the basis

### `SeriesFromMonomial`

- **In plain words:** Turns a list of powers of x into a Chebyshev series. Use it when your curve comes as a plain polynomial.
- **Call:** `err := cheb.SeriesFromMonomial(a, out)`, with the signature `func SeriesFromMonomial[T Float](a, out []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | units of the curve | the coefficients of 1, x, x squared, and so on. | Length 1 to 4097. Each must be finite. |
| `out` | `[]T` | see Result | an empty list to fill. | It must have the same length as `a`. |

- **Result:** no value: the function fills the slice and returns only `error`. The Chebyshev coefficients, in `out`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `a` is empty or longer than 4097, a number is not finite, or `out` has a different length.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```go
out := make([]float64, 3)
err := cheb.SeriesFromMonomial([]float64{1, 2, 3}, out)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[2.500000 2.000000 1.500000]
```

- **Method:** It converts each power of x with the Chebyshev recurrence. Large lengths can lose accuracy.

### `SeriesToMonomial`

- **In plain words:** Turns a Chebyshev series into a list of powers of x. Use it when you need a plain polynomial.
- **Call:** `err := cheb.SeriesToMonomial(coeffs, out, work)`, with the signature `func SeriesToMonomial[T Float](coeffs, out, work []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]T` | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `out` | `[]T` | see Result | an empty list to fill. | It must have the same length as `coeffs`. |
| `work` | `[]T` | none (spare space) | a work slice with at least 2 times n entries, where n is the length of `coeffs`. | none |

- **Result:** no value: the function fills the slice and returns only `error`. The coefficients of 1, x, x squared, and so on, in `out`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, `out` has a different length, or `work` is too short.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
  - `cheb.ErrSliceTooShort` (type `*cheb.SliceTooShortError`): see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```go
out := make([]float64, 3)
work := make([]float64, 6)
err := cheb.SeriesToMonomial([]float64{2.5, 2, 1.5}, out, work)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", out)
```

```text
[1.000000 2.000000 3.000000]
```

- **Method:** It builds each Chebyshev term from the recurrence and adds them up.

#### Dividing and composing series

### `SeriesQuotient`

- **In plain words:** Divides one series by another. Use it when you divide two curves on the interval from -1 to 1.
- **Call:** `err := cheb.SeriesQuotient(a, b, coeffs, work)`, with the signature `func SeriesQuotient[T Float](a, b, coeffs, work []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | units of the curve | the top series. | none |
| `b` | `[]T` | units of the curve | the bottom series. | It must not be zero anywhere on the interval. Length 1 to 4097, each must be finite. |
| `coeffs` | `[]T` | units of the curve | an empty list to fill. | Its length n is the number of terms of the answer. |
| `work` | `[]T` | none (spare space) | a work slice with at least 2 times n entries. | none |

- **Result:** no value: the function fills the slice and returns only `error`. The coefficients of the quotient, in `coeffs`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `a`, `b` or `coeffs` is empty, longer than 4097, or holds a number that is not finite, `work` is too short, or `b` is zero or gives a quotient that is not finite.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrSliceTooShort` (type `*cheb.SliceTooShortError`): see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```go
coeffs := make([]float64, 4)
work := make([]float64, 8)
err := cheb.SeriesQuotient([]float64{1}, []float64{2, 0.5}, coeffs, work)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", coeffs)
```

```text
[0.516402 -0.131217 0.016931 -0.002116]
```

- **Method:** It reads both series at the second-kind points, divides, and converts the result to coefficients.

### `SeriesCompose`

- **In plain words:** Puts one series inside another. Use it to get f of g of x.
- **Call:** `err := cheb.SeriesCompose(f, g, coeffs, work)`, with the signature `func SeriesCompose[T Float](f, g, coeffs, work []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `[]T` | returns units of the curve | the outer series. | none |
| `g` | `[]T` | none (unit coordinate) | the inner series. | Its values must stay between -1 and 1. Length 1 to 4097, each must be finite. |
| `coeffs` | `[]T` | units of the curve | an empty list to fill. | Its length n is the number of terms of the answer. |
| `work` | `[]T` | none (spare space) | a work slice with at least 2 times n entries. | none |

- **Result:** no value: the function fills the slice and returns only `error`. The coefficients of f of g, in `coeffs`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `f`, `g` or `coeffs` is empty, longer than 4097, or holds a number that is not finite, `work` is too short, or `g` leaves the range -1 to 1.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrSliceTooShort` (type `*cheb.SliceTooShortError`): see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```go
coeffs := make([]float64, 2)
work := make([]float64, 4)
err := cheb.SeriesCompose([]float64{1, 1}, []float64{0.5, 0.25}, coeffs, work)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", coeffs)
```

```text
[1.500000 0.250000]
```

- **Method:** It reads g at the second-kind points, reads f at those values, and converts the result to coefficients.

#### Roots, extrema and eigenvalues

### `HessenbergEigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `err := cheb.HessenbergEigenvalues(h, n, re, im)`, with the signature `func HessenbergEigenvalues[T Float](h []T, n int, re, im []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | `[]T` | units of the table | the table, as n times n numbers, row by row. | The function changes it. Numbers on and above the first lower diagonal must be finite. |
| `n` | `int` | count | the size, from 1 to 256. | none |
| `re` | `[]T` | units of the eigenvalues | an empty list of length n for the real parts. | none |
| `im` | `[]T` | units of the eigenvalues | an empty list of length n for the imaginary parts. | none |

- **Result:** no value: the function fills the slice and returns only `error`. The eigenvalues, as real parts in `re` and imaginary parts in `im`.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `n` is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrLengthMismatch` (type `*cheb.LengthMismatchError`): see the cases above. Correct it: Give `out` the length that the Inputs table states.
  - `cheb.ErrNoConvergence` (type `*cheb.NoConvergenceError`): see the cases above. Correct it: Use a larger tolerance, or check that the input is a smooth curve.
- **Example:**

```go
h := []float64{2, 1, 1, 2} // a 2 by 2 table, row by row
re, im := make([]float64, 2), make([]float64, 2)
err := cheb.HessenbergEigenvalues(h, 2, re, im)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f %.6f\n", re, im)
```

```text
[1.000000 3.000000] [0.000000 0.000000]
```

- **Method:** It uses the shifted QR method. ---

### `Roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `count, err := cheb.Roots(interval, coeffs, out, work)`, with the signature `func Roots[T Float](interval Interval[T], coeffs, out, work []T) (int, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of the interval | the range of the series. | none |
| `coeffs` | `[]T` | units of the curve | the series. | Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256. |
| `out` | `[]T` | see Result | an empty list to fill. | It must hold at least d entries, where d is the degree. |
| `work` | `[]T` | none (spare space) | a work slice with at least d times d plus 2 times d entries. | none |

- **Result:** `int` and an `error`. The number of real roots found. The roots are in the start of `out`, in rising order, in the units of the interval.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, `out` or `work` is too short, or the eigenvalue step does not finish.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrSliceTooShort` (type `*cheb.SliceTooShortError`): see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
  - `cheb.ErrNoConvergence` (type `*cheb.NoConvergenceError`): see the cases above. Correct it: Use a larger tolerance, or check that the input is a smooth curve.
- **Example:**

```go
unit := cheb.IntervalUnit[float64]()
out := make([]float64, 1)
work := make([]float64, 3)
n, err := cheb.Roots(unit, []float64{0.25, 1}, out, work)
if err != nil {
		panic(err)
	}
fmt.Printf("%d %.6f\n", n, out[:n])
```

```text
1 [-0.250000]
```

- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `SeriesExtrema`

- **In plain words:** Finds the lowest and the highest value of a curve on its interval. Use it when you want to know the range of a curve.
- **Call:** `extrema, err := cheb.SeriesExtrema(interval, coeffs, work)`, with the signature `func SeriesExtrema[T Float](interval Interval[T], coeffs, work []T) ([4]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of the interval | the range of the series. | none |
| `coeffs` | `[]T` | units of the curve | the series. | Each must be finite. The degree must be at most 256. |
| `work` | `[]T` | none (spare space) | a work slice with at least n plus d times d plus 2 times d entries, where n is the length of `coeffs` and d is the degree. | none |

- **Result:** `[4]T` and an `error`. Four numbers: the place of the lowest value, the lowest value, the place of the highest value, and the highest value. When values tie, the smallest place wins.
- **Single precision:** use `float32` slices and values. The call is the same, and the result is rounded in `float32`.
- **Errors:** `coeffs` has a number that is not finite, is empty, or is longer than 4097. It also fails when the degree is above 256, `work` is too short, or the eigenvalue step does not finish.
  - `cheb.ErrEmptySlice` (type `*cheb.EmptySliceError`): see the cases above. Correct it: Pass at least one number.
  - `cheb.ErrTooLarge` (type `*cheb.TooLargeError`): see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `cheb.ErrInvalidInput` (type `*cheb.InvalidInputError`): see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `cheb.ErrSliceTooShort` (type `*cheb.SliceTooShortError`): see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
  - `cheb.ErrNoConvergence` (type `*cheb.NoConvergenceError`): see the cases above. Correct it: Use a larger tolerance, or check that the input is a smooth curve.
- **Example:**

```go
iv, _ := cheb.NewInterval(0.0, 2.0) // 0 is below 2, so there is no error
c := []float64{1.5, 0, 0.5} // the series of 1 + (t-1)*(t-1) on [0, 2]
work := make([]float64, 12)
ext, err := cheb.SeriesExtrema(iv, c, work)
if err != nil {
		panic(err)
	}
fmt.Printf("%.6f\n", ext)
```

```text
[1.000000 1.000000 0.000000 2.000000]
```

- **Method:** It checks the ends and the roots of the derivative series.

## Errors

Every numeric function returns an `error`. Test the kind with `errors.Is`. Read the fields with `errors.As` and a pointer type.

| Sentinel for `errors.Is` | Type for `errors.As` | Fields | Meaning |
|---|---|---|---|
| `cheb.ErrInvalidInput` | `*cheb.InvalidInputError` | `Name`, `Reason` | A number is outside its range, or not finite |
| `cheb.ErrTooLarge` | `*cheb.TooLargeError` | `Name`, `Value`, `Max` | A length or an order is above its limit |
| `cheb.ErrLengthMismatch` | `*cheb.LengthMismatchError` | `Name`, `Expected`, `Found` | A slice has the wrong length |
| `cheb.ErrSliceTooShort` | `*cheb.SliceTooShortError` | `Name`, `Needed`, `Found` | An output or work slice is too short |
| `cheb.ErrEmptySlice` | `*cheb.EmptySliceError` | `Name` | A slice has no elements |
| `cheb.ErrNoConvergence` | `*cheb.NoConvergenceError` | `Reason` | The method did not finish |

The error texts equal the `Display` texts of the Rust crate. The Quick start shows both tests.

## Number types

- `cheb.Float` is the type set `~float32 | ~float64`. Each function works with `float32`, `float64`, and defined types that have one of them as underlying type.
- The type `T` comes from the arguments. Give an explicit type argument when Go cannot infer it, for example `cheb.IntervalUnit[float64]()`.
- Counts and orders (`m`, `n`) are `int`.
- A function with `float32` input rounds in `float32`. Go computes the `float32` transcendental functions in `float64`, then rounds.

## Accuracy

The tests replay results of the Rust crate for a set of inputs, in `float64` and in `float32`. Each Go result must stay within the tolerance of its reference row. Go results can differ from Rust results in the last bits, because the transcendental functions of Go's `math` package use other algorithms than the C library. The tests give no single largest error for all inputs. They are not an error guarantee for other inputs.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.md).

- **Not released yet.** `go get` does not work yet. Build the package from a checkout, as the Install section shows.
- The Go package in `go/` has all 34 routines of the Rust crate, the `Float` type set, `Interval`, and six error types with sentinels.
- Rust crate `ricemath-cheb` 0.1.1 (2026-12-08): the routines that this page uses have the same behaviour as in 0.1.0.
- Rust crate `ricemath-cheb` 0.1.0 (2026-12-07): first release of the routines that this page describes.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

## Technical notes

This section is for maintainers.

- The package `cheb` is a pure Go port of the Rust crate. It uses the Go standard library only and calls no C or Rust code.
- The folder `go/cgo` holds a second package that calls the Rust C library. It needs cgo and the build tag `ricemath_capi`.
- Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- The tests replay Rust results from reference tables in `go/testdata`. Run `go test ./...` in `go/`. The tests that need the repository run only in a clone.
- The test `TestReadmeExamplesRun` in `go/docs_test.go` runs each Go example of this page and compares its output with the text block after it.
- More notes: [docs/go.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/go.md), [go/INSTALL.md](https://github.com/ricemath/ricemath-cheb/blob/main/go/INSTALL.md), and [go/CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/go/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
