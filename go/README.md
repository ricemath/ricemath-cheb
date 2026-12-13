# cheb, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/cheb.svg)](https://pkg.go.dev/ricemath.com/cheb)

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

The package `cheb` is the Go form of the library `ricemath-cheb`. Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

The package uses the Go standard library only. It needs no cgo and no other module.

## Install

The package is not released yet. `go get ricemath.com/cheb@latest` does not work today. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-cheb
cd ricemath-cheb/go
go test ./...
```

- Go version: 1.24 or newer.
- Platforms: every platform that Go supports. The package is pure Go.
- To use the checkout from your own module, make a Go workspace: run `go work init ./myprogram ./ricemath-cheb/go` in the parent folder.

Import line:

```go
import cheb "ricemath.com/cheb"
```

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

A program that shows an error. It asks for points with an empty slice, then tests the error in three ways:

```go
package main

import (
	"errors"
	"fmt"

	cheb "ricemath.com/cheb"
)

func main() {
	// An empty slice is not a valid output slice.
	err := cheb.ChebyshevPointsFirst([]float64{})
	var empty *cheb.EmptySliceError
	if errors.As(err, &empty) {
		fmt.Println("slice:", empty.Name)
	}
	fmt.Println(errors.Is(err, cheb.ErrEmptySlice))
	fmt.Println(err)
}
```

```text
slice: out
true
slice out is empty
```

## Functions

Each function works on slices that you own. The function writes its result into a slice that you give. A "series" is a slice of Chebyshev coefficients. A "curve" is the function that the series stands for. Each example below is the body of `func main`. The test of this page adds `package main` and the imports `fmt` and `cheb`, runs the body, and compares the printed text with the block after it.

| Name | Meaning |
|---|---|
| [`ChebyshevPointsFirst`](#chebyshevpointsfirst) | Gives you the places where you should read a function, when you want n points that stay inside the interval. |
| [`ChebyshevPointsSecond`](#chebyshevpointssecond) | Gives you the places where you should read a function, when you want n points that include both ends of the interval. |
| [`NewInterval`](#newinterval) | Makes an interval from a left end and a right end. |
| [`IntervalUnit`](#intervalunit) | Makes the interval from -1 to 1. |
| [`Interval.A`](#intervala) | Tells you the left end of an interval. |
| [`Interval.B`](#intervalb) | Tells you the right end of an interval. |
| [`Interval.Mid`](#intervalmid) | Tells you the middle of an interval. |
| [`Interval.HalfWidth`](#intervalhalfwidth) | Tells you half the length of an interval. |
| [`Interval.FromUnit`](#intervalfromunit) | Moves a point from the range -1 to 1 onto your interval. |
| [`Interval.ToUnit`](#intervaltounit) | Moves a point from your interval onto the range -1 to 1. |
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
| [`BarycentricDerivative`](#barycentricderivative) | Tells you the slope of a curve between its samples, with no series. |
| [`BarycentricDerivativeFirst`](#barycentricderivativefirst) | Tells you the slope of a curve between its samples, with no series. |
| [`FromFn`](#fromfn) | Builds a series from a function that you can call. |
| [`FromFnAdaptive`](#fromfnadaptive) | Builds a series from a function, and picks the number of terms for you. |
| [`Derivative`](#derivative) | Gives you the series of the slope of a curve. |
| [`Integral`](#integral) | Gives you the series of the area under a curve, counted from the left end. |
| [`DefiniteIntegral`](#definiteintegral) | Tells you the total area under a curve from its left end to its right end. |
| [`DerivativeAt`](#derivativeat) | Tells you the slope of a curve at one point, with no need to build the slope series first. |
| [`DerivativeN`](#derivativen) | Gives you the series of the m-th slope of a curve. |
| [`IntegralBetween`](#integralbetween) | Tells you the area under a curve between two points that you choose. |
| [`ClenshawCurtisWeights`](#clenshawcurtisweights) | Gives you the fixed numbers for an area rule on n second-kind points. |
| [`FejerWeights`](#fejerweights) | Gives you the fixed numbers for an area rule on n first-kind points. |
| [`SeriesAdd`](#seriesadd) | Adds two series. |
| [`SeriesMultiply`](#seriesmultiply) | Multiplies two series. |
| [`SeriesMultiplyX`](#seriesmultiplyx) | Multiplies a series by the plain variable x. |
| [`SeriesFromMonomial`](#seriesfrommonomial) | Turns a list of plain powers of x (a + b x + c x squared and so on) into a Chebyshev series. |
| [`SeriesToMonomial`](#seriestomonomial) | Turns a Chebyshev series into a list of plain powers of x (a + b x + c x squared and so on). |
| [`SeriesQuotient`](#seriesquotient) | Divides one series by another. |
| [`SeriesCompose`](#seriescompose) | Puts one series inside another, to give f of g of x. |
| [`HessenbergEigenvalues`](#hessenbergeigenvalues) | Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. |
| [`Roots`](#roots) | Finds the places where a curve equals zero. |
| [`SeriesExtrema`](#seriesextrema) | Finds the lowest and the highest value of a curve on its interval, and the places where they happen. |
| [`Version`](#version) | Tells you the version of the Rust library that this package copies. |

### `ChebyshevPointsFirst`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `func ChebyshevPointsFirst[T Float](out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing. The points fill `out`, from -1 up to 1, without the ends. They are unit-interval coordinates (no unit).
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `out` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```go
out := make([]float64, 4)
if err := cheb.ChebyshevPointsFirst(out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[-0.9239 -0.3827 0.3827 0.9239]
```

- **Method:** It uses the cosine formula for the first-kind points.

### `ChebyshevPointsSecond`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `func ChebyshevPointsSecond[T Float](out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing. The points fill `out`, from -1 up to 1, with both ends. They are unit-interval coordinates (no unit).
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `out` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```go
out := make([]float64, 5)
if err := cheb.ChebyshevPointsSecond(out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[-1.0000 -0.7071 0.0000 0.7071 1.0000]
```

- **Method:** It uses the cosine formula for the second-kind points.

### `NewInterval`

- **In plain words:** Makes an interval from a left end and a right end. Use it when your function lives on a range other than -1 to 1.
- **Call:** `func NewInterval[T Float](a, b T) (Interval[T], error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | units of your function | left end | finite |
| `b` | `T` | units of your function | right end | finite, above `a` |

- **Result:** An `Interval[T]` from `a` to `b`, and an error.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `a` or `b` is not finite, `b` is not above `a`, or the half width is zero | Give two finite ends with `a` below `b`. |

- **Example:**

```go
iv, err := cheb.NewInterval(0.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.1f %.1f\n", iv.A(), iv.B())
```

```text
0.0 2.0
```

- **Method:** It checks the two ends and stores them.

### `IntervalUnit`

- **In plain words:** Makes the interval from -1 to 1. Use it when your function already lives on that range.
- **Call:** `func IntervalUnit[T Float]() Interval[T]`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:** none.
- **Result:** The `Interval[T]` from -1 to 1.
- **Errors:** none. This function never fails.
- **Example:**

```go
iv := cheb.IntervalUnit[float64]()
fmt.Printf("%.1f %.1f\n", iv.A(), iv.B())
```

```text
-1.0 1.0
```

- **Method:** It stores -1 and 1.

### `Interval.A`

- **In plain words:** Tells you the left end of an interval.
- **Call:** `func (iv Interval[T]) A() T`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:** none.
- **Result:** The left end, type `T`.
- **Errors:** none. This function never fails.
- **Example:**

```go
iv, err := cheb.NewInterval(2.0, 6.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.1f\n", iv.A())
```

```text
2.0
```

- **Method:** It reads the stored value.

### `Interval.B`

- **In plain words:** Tells you the right end of an interval.
- **Call:** `func (iv Interval[T]) B() T`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:** none.
- **Result:** The right end, type `T`.
- **Errors:** none. This function never fails.
- **Example:**

```go
iv, err := cheb.NewInterval(2.0, 6.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.1f\n", iv.B())
```

```text
6.0
```

- **Method:** It reads the stored value.

### `Interval.Mid`

- **In plain words:** Tells you the middle of an interval.
- **Call:** `func (iv Interval[T]) Mid() T`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:** none.
- **Result:** The middle point, type `T`.
- **Errors:** none. This function never fails.
- **Example:**

```go
iv, err := cheb.NewInterval(2.0, 6.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.1f\n", iv.Mid())
```

```text
4.0
```

- **Method:** It takes half of the sum of the two ends.

### `Interval.HalfWidth`

- **In plain words:** Tells you half the length of an interval.
- **Call:** `func (iv Interval[T]) HalfWidth() T`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:** none.
- **Result:** Half of the width, type `T`.
- **Errors:** none. This function never fails.
- **Example:**

```go
iv, err := cheb.NewInterval(2.0, 6.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.1f\n", iv.HalfWidth())
```

```text
2.0
```

- **Method:** It takes half of the difference of the two ends.

### `Interval.FromUnit`

- **In plain words:** Moves a point from the range -1 to 1 onto your interval. Use it to find where a Chebyshev point lies on your own range.
- **Call:** `func (iv Interval[T]) FromUnit(x T) T`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | a point on the unit interval | no check |

- **Result:** The matching point, type `T`, in the units of the interval.
- **Errors:** none. This function never fails.
- **Example:**

```go
iv, err := cheb.NewInterval(2.0, 6.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.1f\n", iv.FromUnit(0))
```

```text
4.0
```

- **Method:** It scales and shifts the point.

### `Interval.ToUnit`

- **In plain words:** Moves a point from your interval onto the range -1 to 1. Use it before you read a series on the unit interval.
- **Call:** `func (iv Interval[T]) ToUnit(t T) T`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | units of the interval | a point on the interval | no check |

- **Result:** The matching point, type `T`, on the unit interval.
- **Errors:** none. This function never fails.
- **Example:**

```go
iv, err := cheb.NewInterval(2.0, 6.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.1f\n", iv.ToUnit(5))
```

```text
0.5
```

- **Method:** It shifts and scales the point.

### `ValuesToCoeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `func ValuesToCoeffs[T Float](values, coeffs []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the second-kind points, rising order | 1 to 4097 entries, each finite |
| `coeffs` | `[]T` | units of the curve | list to fill | same length as `values` |

- **Result:** Nothing. The answer fills `coeffs`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `values` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `values` is not finite | Give finite numbers. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `coeffs` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```go
values := []float64{1, 0, 1}
coeffs := make([]float64, 3)
if err := cheb.ValuesToCoeffs(values, coeffs); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", coeffs)
```

```text
[0.5000 -0.0000 0.5000]
```

- **Method:** It applies a cosine transform to the values.

### `CoeffsToValues`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `func CoeffsToValues[T Float](coeffs, values []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]T` | units of the curve | the series | 1 to 4097 entries, each finite |
| `values` | `[]T` | units of the curve | list to fill | same length as `coeffs` |

- **Result:** Nothing. The answer fills `values`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `values` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```go
coeffs := []float64{0.5, 0, 0.5}
values := make([]float64, 3)
if err := cheb.CoeffsToValues(coeffs, values); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", values)
```

```text
[1.0000 0.0000 1.0000]
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `ValuesFirstToCoeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `func ValuesFirstToCoeffs[T Float](values, coeffs []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the first-kind points, rising order | 1 to 4097 entries, each finite |
| `coeffs` | `[]T` | units of the curve | list to fill | same length as `values` |

- **Result:** Nothing. The answer fills `coeffs`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `values` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `values` is not finite | Give finite numbers. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `coeffs` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```go
values := []float64{0.75, 0, 0.75}
coeffs := make([]float64, 3)
if err := cheb.ValuesFirstToCoeffs(values, coeffs); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", coeffs)
```

```text
[0.5000 -0.0000 0.5000]
```

- **Method:** It applies a cosine transform for the first-kind points.

### `CoeffsToValuesFirst`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `func CoeffsToValuesFirst[T Float](coeffs, values []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]T` | units of the curve | the series | 1 to 4097 entries, each finite |
| `values` | `[]T` | units of the curve | list to fill | same length as `coeffs` |

- **Result:** Nothing. The answer fills `values`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `values` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```go
coeffs := []float64{0.5, 0, 0.5}
values := make([]float64, 3)
if err := cheb.CoeffsToValuesFirst(coeffs, values); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", values)
```

```text
[0.7500 0.0000 0.7500]
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `EvalSeries`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `func EvalSeries[T Float](coeffs []T, x T) (T, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `x` | `T` | none | the point to read | finite. Best for -1 to 1 |

- **Result:** The value of the series at `x`, type `T`, in the units of the curve.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `x` is not finite | Give a finite `x`. |

- **Example:**

```go
coeffs := []float64{0.5, 0, 0.5}
v, err := cheb.EvalSeries(coeffs, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
0.250000
```

- **Method:** It uses the Clenshaw method.

### `EvalSeriesOn`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `func EvalSeriesOn[T Float](interval Interval[T], coeffs []T, t T) (T, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of t | the range of the series | made by `NewInterval` or `IntervalUnit` |
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `t` | `T` | units of the interval | the point to read | finite. Best from `a` to `b` |

- **Result:** The value of the series at `t`, type `T`, in the units of the curve.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `t` is not finite | Give a finite `t`. |

- **Example:**

```go
iv, err := cheb.NewInterval(0.0, 2.0)
if err != nil {
	panic(err)
}
coeffs := []float64{1.5, 2, 0.5}
v, err := cheb.EvalSeriesOn(iv, coeffs, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
2.250000
```

- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

### `BarycentricWeightsSecond`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `func BarycentricWeightsSecond[T Float](out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing. The n weights for the second-kind points fill `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `out` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```go
out := make([]float64, 4)
if err := cheb.BarycentricWeightsSecond(out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[0.5000 -1.0000 1.0000 -0.5000]
```

- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `BarycentricWeightsFirst`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `func BarycentricWeightsFirst[T Float](out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing. The n weights for the first-kind points fill `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `out` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```go
out := make([]float64, 4)
if err := cheb.BarycentricWeightsFirst(out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[0.3827 -0.9239 0.9239 -0.3827]
```

- **Method:** It uses the closed formula for the first-kind weights.

### `BarycentricEval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `func BarycentricEval[T Float](values []T, x T) (T, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the second-kind points, rising order | 1 to 4097 entries, each finite |
| `x` | `T` | none | the point to read | finite. Best for -1 to 1 |

- **Result:** The value at `x`, type `T`, in the units of the curve.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `values` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A reading is not finite | Give finite numbers. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `x` is not finite | Give a finite `x`. |

- **Example:**

```go
values := []float64{1, 0, 1}
v, err := cheb.BarycentricEval(values, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
0.250000
```

- **Method:** It uses the barycentric formula with the second-kind weights.

### `BarycentricEvalFirst`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `func BarycentricEvalFirst[T Float](values []T, x T) (T, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the first-kind points, rising order | 1 to 4097 entries, each finite |
| `x` | `T` | none | the point to read | finite. Best for -1 to 1 |

- **Result:** The value at `x`, type `T`, in the units of the curve.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `values` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A reading is not finite | Give finite numbers. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `x` is not finite | Give a finite `x`. |

- **Example:**

```go
values := []float64{0.75, 0, 0.75}
v, err := cheb.BarycentricEvalFirst(values, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
0.250000
```

- **Method:** It uses the barycentric formula with the first-kind weights.

### `BarycentricDerivative`

- **In plain words:** Tells you the slope of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `func BarycentricDerivative[T Float](values []T, x T) (T, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the second-kind points, rising order | 1 to 4097 entries, each finite |
| `x` | `T` | none | the point to read | finite. Best for -1 to 1 |

- **Result:** The slope of the curve at `x`, type `T`, in the units of the curve per unit of `x`. One reading gives 0.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `values` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A reading is not finite | Give finite numbers. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `x` is not finite | Give a finite `x`. |

- **Example:**

```go
values := []float64{1, 0, 1}
v, err := cheb.BarycentricDerivative(values, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
1.000000
```

- **Method:** It differentiates the barycentric interpolant with the second-kind weights.

### `BarycentricDerivativeFirst`

- **In plain words:** Tells you the slope of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `func BarycentricDerivativeFirst[T Float](values []T, x T) (T, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | units of the curve | readings at the first-kind points, rising order | 1 to 4097 entries, each finite |
| `x` | `T` | none | the point to read | finite. Best for -1 to 1 |

- **Result:** The slope of the curve at `x`, type `T`, in the units of the curve per unit of `x`. One reading gives 0.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `values` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A reading is not finite | Give finite numbers. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `x` is not finite | Give a finite `x`. |

- **Example:**

```go
values := []float64{0.75, 0, 0.75}
v, err := cheb.BarycentricDerivativeFirst(values, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
1.000000
```

- **Method:** It differentiates the barycentric interpolant with the first-kind weights.

### `FromFn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:** `func FromFn[T Float](f func(T) T, interval Interval[T], coeffs, work []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | units of the curve | your function. It takes a point and returns a number | finite at each point of the interval |
| `interval` | `Interval[T]` | units of t | the range of the series | made by `NewInterval` or `IntervalUnit` |
| `coeffs` | `[]T` | units of the curve | list to fill. Its length n is the number of terms | 1 to 4097 entries |
| `work` | `[]T` | none | spare list | length n or more |

- **Result:** Nothing. The n coefficients fill `coeffs`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.SliceTooShortError`, `errors.Is(err, cheb.ErrSliceTooShort)` | `work` is too short | Make it as long as Inputs says. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `f` returned a number that is not finite | Make `f` return finite numbers on the interval. |

- **Example:**

```go
iv, err := cheb.NewInterval(0.0, 2.0)
if err != nil {
	panic(err)
}
coeffs := make([]float64, 3)
work := make([]float64, 3)
if err := cheb.FromFn(func(t float64) float64 { return t * t }, iv, coeffs, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", coeffs)
```

```text
[1.5000 2.0000 0.5000]
```

- **Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.

### `FromFnAdaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:** `func FromFnAdaptive[T Float](f func(T) T, interval Interval[T], tol T, coeffs, work []T) (int, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | units of the curve | your function. It takes a point and returns a number | finite at each point of the interval |
| `interval` | `Interval[T]` | units of t | the range of the series | made by `NewInterval` or `IntervalUnit` |
| `tol` | `T` | none | the error that you accept, relative to the largest sample | above 0 and below 1 |
| `coeffs` | `[]T` | units of the curve | list to fill | 33 entries or more |
| `work` | `[]T` | none | spare list | as long as the largest size that fits in `coeffs` |

- **Result:** The number of terms kept, type `int`. The coefficients are at the start of `coeffs`. The rest is zero.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `tol` is not finite, or not between 0 and 1 | Give `tol` above 0 and below 1. |
| `*cheb.SliceTooShortError`, `errors.Is(err, cheb.ErrSliceTooShort)` | `coeffs` is too short | Make it as long as Inputs says. |
| `*cheb.SliceTooShortError`, `errors.Is(err, cheb.ErrSliceTooShort)` | `work` is too short | Make it as long as Inputs says. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `f` returned a number that is not finite | Make `f` return finite numbers. |
| `*cheb.NoConvergenceError`, `errors.Is(err, cheb.ErrNoConvergence)` | No size up to 4097 meets `tol` | Raise `tol`, or split the interval. |

- **Example:**

```go
iv, err := cheb.NewInterval(0.0, 2.0)
if err != nil {
	panic(err)
}
coeffs := make([]float64, 33)
work := make([]float64, 33)
n, err := cheb.FromFnAdaptive(func(t float64) float64 { return t * t }, iv, 1e-10, coeffs, work)
if err != nil {
	panic(err)
}
fmt.Printf("%d\n", n)
fmt.Printf("%.4f\n", coeffs[:n])
```

```text
3
[1.5000 2.0000 0.5000]
```

- **Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

### `Derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `func Derivative[T Float](interval Interval[T], coeffs, out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of t | the range of the series | made by `NewInterval` or `IntervalUnit` |
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | `[]T` | units of the curve | list to fill | same length as `coeffs` |

- **Result:** Nothing. The slope series fills `out`. Its last entry is zero. The unit is the curve unit per unit of `t`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `out` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```go
iv, err := cheb.NewInterval(0.0, 2.0)
if err != nil {
	panic(err)
}
coeffs := []float64{1.5, 2, 0.5}
out := make([]float64, 3)
if err := cheb.Derivative(iv, coeffs, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[2.0000 2.0000 0.0000]
```

- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `Integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `func Integral[T Float](interval Interval[T], coeffs, out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of t | the range of the series | made by `NewInterval` or `IntervalUnit` |
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | `[]T` | units of the curve | list to fill | one more than `coeffs` |

- **Result:** Nothing. The area series fills `out`. The area at the left end is zero.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `out` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```go
iv, err := cheb.NewInterval(0.0, 2.0)
if err != nil {
	panic(err)
}
coeffs := []float64{1.5, 2, 0.5}
out := make([]float64, 4)
if err := cheb.Integral(iv, coeffs, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[0.8333 1.2500 0.5000 0.0833]
```

- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `DefiniteIntegral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `func DefiniteIntegral[T Float](interval Interval[T], coeffs []T) (T, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of t | the range of the series | made by `NewInterval` or `IntervalUnit` |
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |

- **Result:** The area from `a` to `b`, type `T`. Its unit is the curve unit times the unit of `t`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |

- **Example:**

```go
iv, err := cheb.NewInterval(0.0, 2.0)
if err != nil {
	panic(err)
}
coeffs := []float64{1.5, 2, 0.5}
v, err := cheb.DefiniteIntegral(iv, coeffs)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
2.666667
```

- **Method:** It adds the known area of each even term and scales by the half width.

### `DerivativeAt`

- **In plain words:** Tells you the slope of a curve at one point, with no need to build the slope series first.
- **Call:** `func DerivativeAt[T Float](interval Interval[T], coeffs []T, t T) (T, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of t | the range of the series | made by `NewInterval` or `IntervalUnit` |
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `t` | `T` | units of the interval | the point to read | finite |

- **Result:** The slope at `t`, type `T`, in the curve unit per unit of `t`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `t` is not finite | Give a finite `t`. |

- **Example:**

```go
iv, err := cheb.NewInterval(0.0, 2.0)
if err != nil {
	panic(err)
}
coeffs := []float64{1.5, 2, 0.5}
v, err := cheb.DerivativeAt(iv, coeffs, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
3.000000
```

- **Method:** It runs a Clenshaw-type loop on the slope series, then divides by the half width.

### `DerivativeN`

- **In plain words:** Gives you the series of the m-th slope of a curve. Use it when you want the rate of change of the rate of change.
- **Call:** `func DerivativeN[T Float](interval Interval[T], coeffs []T, m int, out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of t | the range of the series | made by `NewInterval` or `IntervalUnit` |
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `m` | `int` | none | the order of the derivative | 0 or more |
| `out` | `[]T` | units of the curve | list to fill | same length as `coeffs` |

- **Result:** Nothing. The coefficients of the m-th derivative fill `out`. If `m` is not below the length of `coeffs`, `out` is all zero.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `out` has the wrong length | Make it the length that Inputs gives. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `m` is negative | Give `m` of 0 or more. |

- **Example:**

```go
iv, err := cheb.NewInterval(0.0, 2.0)
if err != nil {
	panic(err)
}
coeffs := []float64{1.5, 2, 0.5}
out := make([]float64, 3)
if err := cheb.DerivativeN(iv, coeffs, 2, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[2.0000 0.0000 0.0000]
```

- **Method:** It applies the recurrence of `derivative` m times.

### `IntegralBetween`

- **In plain words:** Tells you the area under a curve between two points that you choose. Use it when you want the area of a part of the range.
- **Call:** `func IntegralBetween[T Float](interval Interval[T], coeffs []T, u, v T) (T, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of t | the range of the series | made by `NewInterval` or `IntervalUnit` |
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `u` | `T` | units of the interval | start of the range | finite |
| `v` | `T` | units of the interval | end of the range | finite |

- **Result:** The area from `u` to `v`, type `T`. Its unit is the curve unit times the unit of `t`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `u` is not finite | Give a finite `u`. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `v` is not finite | Give a finite `v`. |

- **Example:**

```go
iv, err := cheb.NewInterval(0.0, 2.0)
if err != nil {
	panic(err)
}
coeffs := []float64{1.5, 2, 0.5}
v, err := cheb.IntegralBetween(iv, coeffs, 0, 1)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
0.333333
```

- **Method:** It reads the area series at the two points with a Clenshaw-type loop and subtracts.

### `ClenshawCurtisWeights`

- **In plain words:** Gives you the fixed numbers for an area rule on n second-kind points. Multiply each reading by its weight and add them up to get the area under the curve from -1 to 1.
- **Call:** `func ClenshawCurtisWeights[T Float](out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing. The n weights for the second-kind points fill `out`. They have no unit.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `out` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```go
out := make([]float64, 3)
if err := cheb.ClenshawCurtisWeights(out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[0.3333 1.3333 0.3333]
```

- **Method:** It uses the closed formula of the Clenshaw-Curtis rule.

### `FejerWeights`

- **In plain words:** Gives you the fixed numbers for an area rule on n first-kind points. Multiply each reading by its weight and add them up to get the area under the curve from -1 to 1.
- **Call:** `func FejerWeights[T Float](out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing. The n weights for the first-kind points fill `out`. They have no unit.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `out` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```go
out := make([]float64, 3)
if err := cheb.FejerWeights(out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[0.4444 1.1111 0.4444]
```

- **Method:** It uses the closed formula of the first rule of Fejer.

### `SeriesAdd`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `func SeriesAdd[T Float](a, b, out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `b` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | `[]T` | units of the curve | list to fill | the length of the longer input |

- **Result:** Nothing. The sum fills `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `a` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `a` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `a` is not finite | Give finite numbers. |
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `b` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `b` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `b` is not finite | Give finite numbers. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `out` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```go
a := []float64{1, 2}
b := []float64{0.5, 0.5, 1}
out := make([]float64, 3)
if err := cheb.SeriesAdd(a, b, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[1.5000 2.5000 1.0000]
```

- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `SeriesMultiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `func SeriesMultiply[T Float](a, b, out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `b` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | `[]T` | units of the curve | list to fill | 1 to 4097 entries. Use the length of `a` plus the length of `b` minus 1 to keep every term |

- **Result:** Nothing. The product fills `out`. Terms that do not fit are dropped.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `a` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `a` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `a` is not finite | Give finite numbers. |
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `b` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `b` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `b` is not finite | Give finite numbers. |
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `out` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```go
a := []float64{1, 1}
b := []float64{1, 1}
out := make([]float64, 3)
if err := cheb.SeriesMultiply(a, b, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[1.5000 2.0000 0.5000]
```

- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `SeriesMultiplyX`

- **In plain words:** Multiplies a series by the plain variable x. Use it to shift the terms of a series up by one place.
- **Call:** `func SeriesMultiplyX[T Float](coeffs, out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | `[]T` | units of the curve | list to fill | one more than `coeffs` |

- **Result:** Nothing. The series of `x` times the input fills `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `out` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```go
coeffs := []float64{1, 1}
out := make([]float64, 3)
if err := cheb.SeriesMultiplyX(coeffs, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[0.5000 1.0000 0.5000]
```

- **Method:** It uses the rule that x times a Chebyshev term is half the sum of its two neighbours.

### `SeriesFromMonomial`

- **In plain words:** Turns a list of plain powers of x (a + b x + c x squared and so on) into a Chebyshev series. Large lists can lose accuracy.
- **Call:** `func SeriesFromMonomial[T Float](a, out []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | `[]T` | units of the curve | list to fill | same length as `a` |

- **Result:** Nothing. The Chebyshev coefficients fill `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `a` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `a` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `a` is not finite | Give finite numbers. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `out` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```go
a := []float64{0, 0, 1}
out := make([]float64, 3)
if err := cheb.SeriesFromMonomial(a, out); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[0.5000 0.0000 0.5000]
```

- **Method:** It expands each power of x with the Chebyshev recurrence.

### `SeriesToMonomial`

- **In plain words:** Turns a Chebyshev series into a list of plain powers of x (a + b x + c x squared and so on).
- **Call:** `func SeriesToMonomial[T Float](coeffs, out, work []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | `[]T` | units of the curve | list to fill | same length as `coeffs` |
| `work` | `[]T` | none | spare list | twice the length of `coeffs` or more |

- **Result:** Nothing. The coefficients of the powers of x fill `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `out` has the wrong length | Make it the length that Inputs gives. |
| `*cheb.SliceTooShortError`, `errors.Is(err, cheb.ErrSliceTooShort)` | `work` is too short | Make it as long as Inputs says. |

- **Example:**

```go
coeffs := []float64{0.5, 0, 0.5}
out := make([]float64, 3)
work := make([]float64, 6)
if err := cheb.SeriesToMonomial(coeffs, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", out)
```

```text
[0.0000 0.0000 1.0000]
```

- **Method:** It runs the Chebyshev recurrence and collects the powers of x.

### `SeriesQuotient`

- **In plain words:** Divides one series by another. Use it when you need the curve a divided by the curve b. Both live on -1 to 1.
- **Call:** `func SeriesQuotient[T Float](a, b, coeffs, work []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `b` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `coeffs` | `[]T` | none | list to fill. Its length n is the number of terms | 1 to 4097 entries |
| `work` | `[]T` | none | spare list | twice n or more |

- **Result:** Nothing. The n coefficients fill `coeffs`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `a` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `a` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `a` is not finite | Give finite numbers. |
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `b` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `b` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `b` is not finite | Give finite numbers. |
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.SliceTooShortError`, `errors.Is(err, cheb.ErrSliceTooShort)` | `work` is too short | Make it as long as Inputs says. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `b` is zero at a point, or a quotient is not finite | Give a `b` that has no zero on -1 to 1. |

- **Example:**

```go
a := []float64{0, 1}
b := []float64{2}
coeffs := make([]float64, 3)
work := make([]float64, 6)
if err := cheb.SeriesQuotient(a, b, coeffs, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", coeffs)
```

```text
[0.0000 0.5000 0.0000]
```

- **Method:** It reads a and b at the second-kind points, divides the readings, and converts the result to coefficients.

### `SeriesCompose`

- **In plain words:** Puts one series inside another, to give f of g of x. Use it to chain two curves. The series g must stay between -1 and 1.
- **Call:** `func SeriesCompose[T Float](f, g, coeffs, work []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `g` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `coeffs` | `[]T` | none | list to fill. Its length n is the number of terms | 1 to 4097 entries |
| `work` | `[]T` | none | spare list | twice n or more |

- **Result:** Nothing. The n coefficients fill `coeffs`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `f` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `f` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `f` is not finite | Give finite numbers. |
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `g` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `g` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `g` is not finite | Give finite numbers. |
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.SliceTooShortError`, `errors.Is(err, cheb.ErrSliceTooShort)` | `work` is too short | Make it as long as Inputs says. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | `g` leaves the range -1 to 1, or is not finite | Scale `g` to stay inside -1 to 1. |

- **Example:**

```go
f := []float64{0.5, 0, 0.5}
g := []float64{0, 0.5}
coeffs := make([]float64, 3)
work := make([]float64, 6)
if err := cheb.SeriesCompose(f, g, coeffs, work); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", coeffs)
```

```text
[0.1250 -0.0000 0.1250]
```

- **Method:** It reads f of g at the second-kind points and converts the readings to coefficients.

### `HessenbergEigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `func HessenbergEigenvalues[T Float](h []T, n int, re, im []T) error`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | `[]T` | none | the table, n times n numbers, row by row. The function changes it | finite on and above the first lower diagonal |
| `n` | `int` | none | the size | 1 to 256 |
| `re` | `[]T` | none | list for the real parts | length n |
| `im` | `[]T` | none | list for the imaginary parts | length n |

- **Result:** Nothing. The real parts fill `re`. The imaginary parts fill `im`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `n` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.LengthMismatchError`, `errors.Is(err, cheb.ErrLengthMismatch)` | `h` has the wrong length | Make it the length that Inputs gives. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number is not finite | Give finite numbers. |
| `*cheb.NoConvergenceError`, `errors.Is(err, cheb.ErrNoConvergence)` | The iteration did not finish in 30 times n steps | Check the table. |

- **Example:**

```go
h := []float64{2, 1, 0, 3}
re := make([]float64, 2)
im := make([]float64, 2)
if err := cheb.HessenbergEigenvalues(h, 2, re, im); err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", re)
fmt.Printf("%.4f\n", im)
```

```text
[2.0000 3.0000]
[0.0000 0.0000]
```

- **Method:** It uses the shifted QR method.

### `Roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `func Roots[T Float](interval Interval[T], coeffs, out, work []T) (int, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of t | the range of the series | made by `NewInterval` or `IntervalUnit` |
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | `[]T` | units of the interval | list to fill | d entries or more. d is the degree |
| `work` | `[]T` | none | spare list | d times d plus 2 times d entries or more |

- **Result:** The number of real roots found, type `int`. The roots are at the start of `out`, in rising order, in the units of the interval.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | The degree is above 256 | Cut the series, or split the interval. |
| `*cheb.SliceTooShortError`, `errors.Is(err, cheb.ErrSliceTooShort)` | `out` is too short | Make it as long as Inputs says. |
| `*cheb.SliceTooShortError`, `errors.Is(err, cheb.ErrSliceTooShort)` | `work` is too short | Make it as long as Inputs says. |
| `*cheb.NoConvergenceError`, `errors.Is(err, cheb.ErrNoConvergence)` | The eigenvalue step did not finish | Check the series. |

- **Example:**

```go
coeffs := []float64{0.25, 0, 0.5}
out := make([]float64, 2)
work := make([]float64, 8)
n, err := cheb.Roots(cheb.IntervalUnit[float64](), coeffs, out, work)
if err != nil {
	panic(err)
}
fmt.Printf("%d\n", n)
fmt.Printf("%.4f\n", out[:n])
```

```text
2
[-0.5000 0.5000]
```

- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `SeriesExtrema`

- **In plain words:** Finds the lowest and the highest value of a curve on its interval, and the places where they happen.
- **Call:** `func SeriesExtrema[T Float](interval Interval[T], coeffs, work []T) ([4]T, error)`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `Interval[T]` | units of t | the range of the series | made by `NewInterval` or `IntervalUnit` |
| `coeffs` | `[]T` | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `work` | `[]T` | none | spare list | n plus d times d plus 2 times d entries or more. n is the length of `coeffs`, d the degree |

- **Result:** Four numbers: the place of the smallest value, the smallest value, the place of the largest value, the largest value. Go returns `[4]T`. Perl returns an array reference. When two places give an equal value, the smaller place wins.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `*cheb.EmptySliceError`, `errors.Is(err, cheb.ErrEmptySlice)` | `coeffs` has no entry | Give at least one entry. |
| `*cheb.TooLargeError`, `errors.Is(err, cheb.ErrTooLarge)` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `*cheb.InvalidInputError`, `errors.Is(err, cheb.ErrInvalidInput)` | A number in `coeffs` is not finite | Give finite numbers. |
| `*cheb.SliceTooShortError`, `errors.Is(err, cheb.ErrSliceTooShort)` | `work` is too short | Make it as long as Inputs says. |
| `*cheb.NoConvergenceError`, `errors.Is(err, cheb.ErrNoConvergence)` | The root step did not finish | Check the series. |

- **Example:**

```go
coeffs := []float64{0.5, 0, 0.5}
work := make([]float64, 11)
e, err := cheb.SeriesExtrema(cheb.IntervalUnit[float64](), coeffs, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f\n", e[:])
```

```text
[0.0000 0.0000 -1.0000 1.0000]
```

- **Method:** It compares the values at the two ends and at the real roots of the slope series.

### `Version`

- **In plain words:** Tells you the version of the Rust library that this package copies.
- **Call:** `const Version = "..."`. For single precision, pass `float32` values: Go then picks `T = float32`.
- **Inputs:** none.
- **Result:** The version text of the Rust crate that this package ports. It is a constant of type `string`.
- **Errors:** none. This function never fails.
- **Example:**

```go
fmt.Println(cheb.Version)
```

```text
0.1.1
```

- **Method:** It is a constant.

Not in this language: none.

## Errors

Every numeric function returns an `error`. It is `nil` when the call works. Test the kind with `errors.Is`. Read the fields with `errors.As` and a pointer type.

| Sentinel | Type | Fields |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` |
| `ErrTooLarge` | `*TooLargeError` | `Name`, `Value`, `Max` |
| `ErrLengthMismatch` | `*LengthMismatchError` | `Name`, `Expected`, `Found` |
| `ErrSliceTooShort` | `*SliceTooShortError` | `Name`, `Needed`, `Found` |
| `ErrEmptySlice` | `*EmptySliceError` | `Name` |
| `ErrNoConvergence` | `*NoConvergenceError` | `Reason` |

```go
var empty *cheb.EmptySliceError
if errors.As(err, &empty) {
	fmt.Println(empty.Name)
}
if errors.Is(err, cheb.ErrEmptySlice) {
	// the kind is EmptySlice
}
```

The error text is the same as the Rust text:

```text
invalid input {name}: {reason}
{name} = {value} is above the limit {max}
slice {name} has length {found}, it must have length {expected}
slice {name} has length {found}, it must have length {needed} or more
slice {name} is empty
no convergence: {reason}
```

Braces mark the fields. They are not printed. A function that fails leaves its output slice unchanged.

## Number types

- `Float` is the set of types `float32` and `float64`, and defined types with one of them as base. Every function takes a type parameter `T` of this set. Go infers `T` from the arguments.
- `float64` is double precision. `float32` is single precision. A function works the same way in both, with less precision in `float32`.
- `Interval[T]` is a closed range from `a` to `b`. Make one with `NewInterval` or `IntervalUnit`.
- Lengths are `int`. A series has 1 to 4097 terms. A degree is at most 256.

## Accuracy

The Go functions follow the steps of the Rust code. Go uses other algorithms for the cosine and similar functions, and it computes them in double precision for `float32`. So a Go result can differ from the Rust result in the last bits.
The Go tests replay the reference rows of the Rust validation. Each row compares a Rust result with a value that was calculated at 60 digits. The validation report gives the largest error divided by its bound. A value of at most 1 passes. For the Rust core the largest value is 0.6723. Each Go result stays within the bound of its row.
These checks cover the reference inputs only. They are not error guarantees for all inputs. See the [validation report](https://github.com/ricemath/ricemath-cheb/blob/main/docs/validation-report.json).

## Release notes

Newest first. Only what a Go user can see:

- **Unreleased.** The Go package in `go/` has every routine of the Rust crate. It is in this repository only. `go get` does not work yet.
- **Unreleased.** This page gives a plain-language section for every function.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.md). The Go module has its own [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/go/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

The module path is `ricemath.com/cheb` and the package name is `cheb`. A release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise.

Each function takes the steps of the Rust code. Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product, so no processor fuses it into one step.

Checks in the gate: the tests of this page run every example and compare the printed text with the block after it. The replay tests read the reference rows and check each result against the bound of its row. `go vet` and `golangci-lint` run from `go/`.

The folder `go/cgo` holds a second package that calls the C library. It is separate from the package above.

More: https://pkg.go.dev/ricemath.com/cheb and [docs/go.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/go.md).
