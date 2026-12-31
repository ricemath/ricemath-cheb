# cheb, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

A Kotlin program on a desktop or a server with Java 22 or later can call this package. It does not run on Android.

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area.

The Kotlin package `com.ricemath.cheb.kotlin` is a thin layer over the Java package `com.ricemath.cheb`. It adds named arguments, default arguments and Kotlin function types. It does no calculation. The C library `ricemath_cheb_capi` does all the work.

## Install

Install the Java package with Gradle: `implementation("com.ricemath:ricemath-cheb:0.1.2")`. Compile the Kotlin wrapper from this folder. If the registry does not have this version, build it from the source:

Run these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-cheb-capi
mkdir -p target/kotlin/classes
javac --release 22 -d target/kotlin/classes java/src/main/java/com/ricemath/cheb/*.java
kotlinc -jvm-target 22 -cp target/kotlin/classes -d target/kotlin/classes kotlin/src/main/kotlin/com/ricemath/cheb/kotlin/*.kt
```

Put `target/kotlin/classes` and `kotlin-stdlib.jar` on your class path. Name the C library with the system property `ricemath.cheb.lib`, for example `-Dricemath.cheb.lib=target/release/libricemath_cheb_capi.so`. Run Java with `--enable-native-access=ALL-UNNAMED`.

## Quick start

This program builds a series for `exp` on the interval from -1 to 1, reads it at 0.5, and finds the area. It then shows an error.

```kotlin
import com.ricemath.cheb.kotlin.ChebException
import com.ricemath.cheb.kotlin.chebyshevPointsFirst
import com.ricemath.cheb.kotlin.definiteIntegral
import com.ricemath.cheb.kotlin.evalSeries
import com.ricemath.cheb.kotlin.fromFn

fun main() {
    val coeffs = DoubleArray(9)
    fromFn(f = { kotlin.math.exp(it) }, coeffs = coeffs, work = DoubleArray(64))
    println("exp(0.5) = %.12f".format(evalSeries(coeffs, 0.5)))
    println("area under exp from -1 to 1 = %.12f".format(definiteIntegral(coeffs = coeffs)))
    try {
        chebyshevPointsFirst(DoubleArray(0))
    } catch (e: ChebException) {
        println("kind: ${e.kind()}")
        println("field: ${e.field()}")
        println("message: ${e.message}")
    }
}
```

The program prints:

```text
exp(0.5) = 1.648721288080
area under exp from -1 to 1 = 2.350402387267
kind: EMPTY_SLICE
field: out
message: EMPTY_SLICE at out (argument 0)
```

## Errors

A function throws `ChebException` when the C library rejects the input. The program goes on; catch the exception where you can fix the input. The exception has these parts:

- `kind()` is an `ErrorKind`: `INVALID_INPUT`, `TOO_LARGE`, `LENGTH_MISMATCH`, `SLICE_TOO_SHORT`, `EMPTY_SLICE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `argumentPosition()` is the zero-based position of the argument at fault, when one applies.
- `field()` and `reason()` are the name of the field and a short text of the library.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` give the numbers that the library sets. Each is empty when the library gives none.

## Results with a standard deviation

A function with `U` at the end of its name (`evalSeriesU`, `valuesToCoeffsU`, `coeffsToValuesU`) and `amplitudePhase` work with numbers that have a standard deviation. `evalSeriesU` gives an `UncertainValue` with `value()` and `stdDev()`. `amplitudePhase` gives an `AmplitudePhase` with `amplitude()`, `amplitudeStd()`, `phase()` and `phaseStd()`. Each function that fills arrays takes one array for the numbers and one array for their standard deviations. A standard deviation of zero means that the number is exact. The note of each result is in the table below.

## Functions

Each function has a `Double` form and a `Float` form. The `Float` form uses `FloatArray` and `IntervalF32`. An interval defaults to the unit interval from -1 to 1. Length limits: 4097 for a series, 256 for a degree or an order. The table has one line for each function. The page lists the C functions that have no Kotlin function in the file `kotlin/not-in-this-package.tsv`.

Not in this language: rm_cheb_error_kind, rm_cheb_error_kind_name, rm_cheb_status_name

<!-- functions:begin -->
| Function | Inputs, with units | Result, with unit | Forms |
| --- | --- | --- | --- |
| `version` | none | text | one form |
| `chebyshevPointsFirst` | `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `chebyshevPointsSecond` | `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `evalSeries` | `coeffs` (curve unit), `x` (x unit) | number, curve unit | `Double`, `Float` |
| `evalSeriesOn` | `interval` (x unit), `coeffs` (curve unit), `t` (x unit) | number, curve unit | `Double`, `Float` |
| `valuesToCoeffs` | `values` (curve unit), `coeffs` (curve unit) | fills the array arguments | `Double`, `Float` |
| `coeffsToValues` | `coeffs` (curve unit), `values` (curve unit) | fills the array arguments | `Double`, `Float` |
| `valuesToCoeffsU` | `values` (curve unit), `stdDev` (curve unit), `coeffs` (curve unit), `coeffsStd` (number) | fills the array arguments | `Double`, `Float` |
| `coeffsToValuesU` | `coeffs` (curve unit), `stdDev` (curve unit), `values` (curve unit), `valuesStd` (number) | fills the array arguments | `Double`, `Float` |
| `evalSeriesU` | `coeffs` (curve unit), `stdDev` (curve unit), `x` (x unit) | value and standard deviation in curve unit | `Double`, `Float` |
| `valuesFirstToCoeffs` | `values` (curve unit), `coeffs` (curve unit) | fills the array arguments | `Double`, `Float` |
| `coeffsToValuesFirst` | `coeffs` (curve unit), `values` (curve unit) | fills the array arguments | `Double`, `Float` |
| `barycentricWeightsFirst` | `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `barycentricWeightsSecond` | `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `barycentricEval` | `values` (curve unit), `x` (x unit) | number, curve unit | `Double`, `Float` |
| `barycentricEvalFirst` | `values` (curve unit), `x` (x unit) | number, curve unit | `Double`, `Float` |
| `derivative` | `interval` (x unit), `coeffs` (curve unit), `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `integral` | `interval` (x unit), `coeffs` (curve unit), `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `definiteIntegral` | `interval` (x unit), `coeffs` (curve unit) | curve unit times x unit | `Double`, `Float` |
| `seriesAdd` | `a` (curve unit), `b` (curve unit), `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `seriesMultiply` | `a` (curve unit), `b` (curve unit), `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `hessenbergEigenvalues` | `h` (curve unit), `n` (count), `re` (data unit), `im` (data unit) | fills the array arguments | `Double`, `Float` |
| `roots` | `interval` (x unit), `coeffs` (curve unit), `out` (array to fill), `work` (array to fill) | count of roots; the roots are in x unit | `Double`, `Float` |
| `barycentricDerivative` | `values` (curve unit), `x` (x unit) | curve unit per x unit | `Double`, `Float` |
| `barycentricDerivativeFirst` | `values` (curve unit), `x` (x unit) | curve unit per x unit | `Double`, `Float` |
| `seriesExtrema` | `interval` (x unit), `coeffs` (curve unit), `out` (array to fill), `work` (array to fill) | fills the array arguments | `Double`, `Float` |
| `seriesQuotient` | `a` (curve unit), `b` (curve unit), `coeffs` (curve unit), `work` (array to fill) | fills the array arguments | `Double`, `Float` |
| `seriesCompose` | `f` (curve unit), `g` (curve unit), `coeffs` (curve unit), `work` (array to fill) | fills the array arguments | `Double`, `Float` |
| `seriesMultiplyX` | `coeffs` (curve unit), `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `seriesFromMonomial` | `a` (curve unit), `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `seriesToMonomial` | `coeffs` (curve unit), `out` (array to fill), `work` (array to fill) | fills the array arguments | `Double`, `Float` |
| `derivativeAt` | `interval` (x unit), `coeffs` (curve unit), `t` (x unit) | curve unit per x unit | `Double`, `Float` |
| `derivativeN` | `interval` (x unit), `coeffs` (curve unit), `m` (count), `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `integralBetween` | `interval` (x unit), `coeffs` (curve unit), `u` (x unit), `v` (x unit) | curve unit times x unit | `Double`, `Float` |
| `clenshawCurtisWeights` | `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `fejerWeights` | `out` (array to fill) | fills the array arguments | `Double`, `Float` |
| `fromFn` | `f` (curve unit), `interval` (x unit), `coeffs` (curve unit), `work` (array to fill) | fills the array arguments | `Double`, `Float` |
| `fromFnAdaptive` | `f` (curve unit), `interval` (x unit), `tol` (curve unit), `coeffs` (curve unit), `work` (array to fill) | count of terms | `Double`, `Float` |
| `minimax` | `f` (curve unit), `interval` (x unit), `tol` (curve unit), `maxIter` (count), `coeffs` (curve unit), `work` (array to fill) | record with named fields | `Double`, `Float` |
| `minimaxWeighted` | `f` (curve unit), `w` (curve unit), `interval` (x unit), `tol` (curve unit), `maxIter` (count), `coeffs` (curve unit), `work` (array to fill) | record with named fields | `Double`, `Float` |
| `minimaxWorkLen` | `degree` (count) | count | one form |
| `valuesToCoeffsFast` | `values` (curve unit), `coeffs` (curve unit), `work` (array to fill) | fills the array arguments | `Double`, `Float` |
| `valuesFirstToCoeffsFast` | `values` (curve unit), `coeffs` (curve unit), `work` (array to fill) | fills the array arguments | `Double`, `Float` |
| `coeffsToValuesFast` | `coeffs` (curve unit), `values` (curve unit), `work` (array to fill) | fills the array arguments | `Double`, `Float` |
| `coeffsToValuesFirstFast` | `coeffs` (curve unit), `values` (curve unit), `work` (array to fill) | fills the array arguments | `Double`, `Float` |
| `fastWorkLen` | `n` (count) | count | one form |
| `amplitudePhase` | `re` (data unit), `reStd` (data unit), `im` (data unit), `imStd` (data unit) | amplitude in data unit, phase in radians | `Double`, `Float` |

### `version`

```kotlin
fun version(): String
```

**In plain words:** Gives the version text of the C library.

### `chebyshevPointsFirst`

```kotlin
fun chebyshevPointsFirst(out: DoubleArray)
```

```kotlin
fun chebyshevPointsFirst(out: FloatArray)
```

**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.

### `chebyshevPointsSecond`

```kotlin
fun chebyshevPointsSecond(out: DoubleArray)
```

```kotlin
fun chebyshevPointsSecond(out: FloatArray)
```

**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.

### `evalSeries`

```kotlin
fun evalSeries(coeffs: DoubleArray, x: Double): Double
```

```kotlin
fun evalSeries(coeffs: FloatArray, x: Float): Float
```

**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.

### `evalSeriesOn`

```kotlin
fun evalSeriesOn(interval: Interval = Interval.unit(), coeffs: DoubleArray, t: Double): Double
```

```kotlin
fun evalSeriesOn(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, t: Float): Float
```

**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.

### `valuesToCoeffs`

```kotlin
fun valuesToCoeffs(values: DoubleArray, coeffs: DoubleArray)
```

```kotlin
fun valuesToCoeffs(values: FloatArray, coeffs: FloatArray)
```

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.

### `coeffsToValues`

```kotlin
fun coeffsToValues(coeffs: DoubleArray, values: DoubleArray)
```

```kotlin
fun coeffsToValues(coeffs: FloatArray, values: FloatArray)
```

**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.

### `valuesToCoeffsU`

```kotlin
fun valuesToCoeffsU(values: DoubleArray, stdDev: DoubleArray, coeffs: DoubleArray, coeffsStd: DoubleArray)
```

```kotlin
fun valuesToCoeffsU(values: FloatArray, stdDev: FloatArray, coeffs: FloatArray, coeffsStd: FloatArray)
```

**In plain words:** Turns n readings with an uncertainty into the n numbers of a series, each with its standard deviation.

### `coeffsToValuesU`

```kotlin
fun coeffsToValuesU(coeffs: DoubleArray, stdDev: DoubleArray, values: DoubleArray, valuesStd: DoubleArray)
```

```kotlin
fun coeffsToValuesU(coeffs: FloatArray, stdDev: FloatArray, values: FloatArray, valuesStd: FloatArray)
```

**In plain words:** Turns the numbers of a series, each with an uncertainty, back into readings with their standard deviation.

### `evalSeriesU`

```kotlin
fun evalSeriesU(coeffs: DoubleArray, stdDev: DoubleArray, x: Double): UncertainValue
```

```kotlin
fun evalSeriesU(coeffs: FloatArray, stdDev: FloatArray, x: Float): UncertainValueF32
```

**In plain words:** Tells you the value of a series at one point, and the standard deviation of that value, when each number of the series has a standard deviation.

### `valuesFirstToCoeffs`

```kotlin
fun valuesFirstToCoeffs(values: DoubleArray, coeffs: DoubleArray)
```

```kotlin
fun valuesFirstToCoeffs(values: FloatArray, coeffs: FloatArray)
```

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.

### `coeffsToValuesFirst`

```kotlin
fun coeffsToValuesFirst(coeffs: DoubleArray, values: DoubleArray)
```

```kotlin
fun coeffsToValuesFirst(coeffs: FloatArray, values: FloatArray)
```

**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.

### `barycentricWeightsFirst`

```kotlin
fun barycentricWeightsFirst(out: DoubleArray)
```

```kotlin
fun barycentricWeightsFirst(out: FloatArray)
```

**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.

### `barycentricWeightsSecond`

```kotlin
fun barycentricWeightsSecond(out: DoubleArray)
```

```kotlin
fun barycentricWeightsSecond(out: FloatArray)
```

**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.

### `barycentricEval`

```kotlin
fun barycentricEval(values: DoubleArray, x: Double): Double
```

```kotlin
fun barycentricEval(values: FloatArray, x: Float): Float
```

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.

### `barycentricEvalFirst`

```kotlin
fun barycentricEvalFirst(values: DoubleArray, x: Double): Double
```

```kotlin
fun barycentricEvalFirst(values: FloatArray, x: Float): Float
```

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.

### `derivative`

```kotlin
fun derivative(interval: Interval = Interval.unit(), coeffs: DoubleArray, out: DoubleArray)
```

```kotlin
fun derivative(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, out: FloatArray)
```

**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.

### `integral`

```kotlin
fun integral(interval: Interval = Interval.unit(), coeffs: DoubleArray, out: DoubleArray)
```

```kotlin
fun integral(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, out: FloatArray)
```

**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.

### `definiteIntegral`

```kotlin
fun definiteIntegral(interval: Interval = Interval.unit(), coeffs: DoubleArray): Double
```

```kotlin
fun definiteIntegral(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray): Float
```

**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.

### `seriesAdd`

```kotlin
fun seriesAdd(a: DoubleArray, b: DoubleArray, out: DoubleArray)
```

```kotlin
fun seriesAdd(a: FloatArray, b: FloatArray, out: FloatArray)
```

**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.

### `seriesMultiply`

```kotlin
fun seriesMultiply(a: DoubleArray, b: DoubleArray, out: DoubleArray)
```

```kotlin
fun seriesMultiply(a: FloatArray, b: FloatArray, out: FloatArray)
```

**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.

### `hessenbergEigenvalues`

```kotlin
fun hessenbergEigenvalues(h: DoubleArray, n: Long, re: DoubleArray, im: DoubleArray)
```

```kotlin
fun hessenbergEigenvalues(h: FloatArray, n: Long, re: FloatArray, im: FloatArray)
```

**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.

### `roots`

```kotlin
fun roots(interval: Interval = Interval.unit(), coeffs: DoubleArray, out: DoubleArray, work: DoubleArray): Int
```

```kotlin
fun roots(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, out: FloatArray, work: FloatArray): Int
```

**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.

### `barycentricDerivative`

```kotlin
fun barycentricDerivative(values: DoubleArray, x: Double): Double
```

```kotlin
fun barycentricDerivative(values: FloatArray, x: Float): Float
```

**In plain words:** Calls the C routine `rm_cheb_barycentric_derivative`.

### `barycentricDerivativeFirst`

```kotlin
fun barycentricDerivativeFirst(values: DoubleArray, x: Double): Double
```

```kotlin
fun barycentricDerivativeFirst(values: FloatArray, x: Float): Float
```

**In plain words:** Calls the C routine `rm_cheb_barycentric_derivative_first`.

### `seriesExtrema`

```kotlin
fun seriesExtrema(interval: Interval = Interval.unit(), coeffs: DoubleArray, out: DoubleArray, work: DoubleArray)
```

```kotlin
fun seriesExtrema(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, out: FloatArray, work: FloatArray)
```

**In plain words:** Calls the C routine `rm_cheb_series_extrema`.

### `seriesQuotient`

```kotlin
fun seriesQuotient(a: DoubleArray, b: DoubleArray, coeffs: DoubleArray, work: DoubleArray)
```

```kotlin
fun seriesQuotient(a: FloatArray, b: FloatArray, coeffs: FloatArray, work: FloatArray)
```

**In plain words:** Calls the C routine `rm_cheb_series_quotient`.

### `seriesCompose`

```kotlin
fun seriesCompose(f: DoubleArray, g: DoubleArray, coeffs: DoubleArray, work: DoubleArray)
```

```kotlin
fun seriesCompose(f: FloatArray, g: FloatArray, coeffs: FloatArray, work: FloatArray)
```

**In plain words:** Calls the C routine `rm_cheb_series_compose`.

### `seriesMultiplyX`

```kotlin
fun seriesMultiplyX(coeffs: DoubleArray, out: DoubleArray)
```

```kotlin
fun seriesMultiplyX(coeffs: FloatArray, out: FloatArray)
```

**In plain words:** Calls the C routine `rm_cheb_series_multiply_x`.

### `seriesFromMonomial`

```kotlin
fun seriesFromMonomial(a: DoubleArray, out: DoubleArray)
```

```kotlin
fun seriesFromMonomial(a: FloatArray, out: FloatArray)
```

**In plain words:** Calls the C routine `rm_cheb_series_from_monomial`.

### `seriesToMonomial`

```kotlin
fun seriesToMonomial(coeffs: DoubleArray, out: DoubleArray, work: DoubleArray)
```

```kotlin
fun seriesToMonomial(coeffs: FloatArray, out: FloatArray, work: FloatArray)
```

**In plain words:** Calls the C routine `rm_cheb_series_to_monomial`.

### `derivativeAt`

```kotlin
fun derivativeAt(interval: Interval = Interval.unit(), coeffs: DoubleArray, t: Double): Double
```

```kotlin
fun derivativeAt(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, t: Float): Float
```

**In plain words:** Calls the C routine `rm_cheb_derivative_at`.

### `derivativeN`

```kotlin
fun derivativeN(interval: Interval = Interval.unit(), coeffs: DoubleArray, m: Long, out: DoubleArray)
```

```kotlin
fun derivativeN(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, m: Long, out: FloatArray)
```

**In plain words:** Calls the C routine `rm_cheb_derivative_n`.

### `integralBetween`

```kotlin
fun integralBetween(interval: Interval = Interval.unit(), coeffs: DoubleArray, u: Double, v: Double): Double
```

```kotlin
fun integralBetween(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, u: Float, v: Float): Float
```

**In plain words:** Calls the C routine `rm_cheb_integral_between`.

### `clenshawCurtisWeights`

```kotlin
fun clenshawCurtisWeights(out: DoubleArray)
```

```kotlin
fun clenshawCurtisWeights(out: FloatArray)
```

**In plain words:** Calls the C routine `rm_cheb_clenshaw_curtis_weights`.

### `fejerWeights`

```kotlin
fun fejerWeights(out: DoubleArray)
```

```kotlin
fun fejerWeights(out: FloatArray)
```

**In plain words:** Calls the C routine `rm_cheb_fejer_weights`.

### `fromFn`

```kotlin
fun fromFn(f: (Double) -> Double, interval: Interval = Interval.unit(), coeffs: DoubleArray, work: DoubleArray)
```

```kotlin
fun fromFn(f: (Float) -> Float, interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, work: FloatArray)
```

**In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.

### `fromFnAdaptive`

```kotlin
fun fromFnAdaptive(f: (Double) -> Double, interval: Interval = Interval.unit(), tol: Double, coeffs: DoubleArray, work: DoubleArray): Int
```

```kotlin
fun fromFnAdaptive(f: (Float) -> Float, interval: IntervalF32 = IntervalF32.unit(), tol: Float, coeffs: FloatArray, work: FloatArray): Int
```

**In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.

### `minimax`

```kotlin
fun minimax(f: (Double) -> Double, interval: Interval = Interval.unit(), tol: Double, maxIter: Long, coeffs: DoubleArray, work: DoubleArray): MinimaxResult
```

```kotlin
fun minimax(f: (Float) -> Float, interval: IntervalF32 = IntervalF32.unit(), tol: Float, maxIter: Long, coeffs: FloatArray, work: FloatArray): MinimaxResultF32
```

**In plain words:** Finds the polynomial of a given degree that has the smallest possible largest error against a function. Use it when a near-best series is not good enough.

### `minimaxWeighted`

```kotlin
fun minimaxWeighted(f: (Double) -> Double, w: (Double) -> Double, interval: Interval = Interval.unit(), tol: Double, maxIter: Long, coeffs: DoubleArray, work: DoubleArray): MinimaxResult
```

```kotlin
fun minimaxWeighted(f: (Float) -> Float, w: (Float) -> Float, interval: IntervalF32 = IntervalF32.unit(), tol: Float, maxIter: Long, coeffs: FloatArray, work: FloatArray): MinimaxResultF32
```

**In plain words:** Finds the polynomial that makes the largest weighted error `w (p - f)` as small as possible. Use the weight `1 / |f|` for the relative error.

### `minimaxWorkLen`

```kotlin
fun minimaxWorkLen(degree: Long): Int
```

**In plain words:** Gives the length of the `work` list that [minimax](#minimax) needs. Example: for degree 2 it gives 30.

### `valuesToCoeffsFast`

```kotlin
fun valuesToCoeffsFast(values: DoubleArray, coeffs: DoubleArray, work: DoubleArray)
```

```kotlin
fun valuesToCoeffsFast(values: FloatArray, coeffs: FloatArray, work: FloatArray)
```

**In plain words:** Turns n readings of a function into the n numbers of its series, with a fast cosine transform. It does the work of `valuesToCoeffs`. The readings come from the second-kind points.

### `valuesFirstToCoeffsFast`

```kotlin
fun valuesFirstToCoeffsFast(values: DoubleArray, coeffs: DoubleArray, work: DoubleArray)
```

```kotlin
fun valuesFirstToCoeffsFast(values: FloatArray, coeffs: FloatArray, work: FloatArray)
```

**In plain words:** Turns n readings of a function into the n numbers of its series, with a fast cosine transform. It does the work of `valuesFirstToCoeffs`. The readings come from the first-kind points.

### `coeffsToValuesFast`

```kotlin
fun coeffsToValuesFast(coeffs: DoubleArray, values: DoubleArray, work: DoubleArray)
```

```kotlin
fun coeffsToValuesFast(coeffs: FloatArray, values: FloatArray, work: FloatArray)
```

**In plain words:** Turns the numbers of a series back into readings at the second-kind points, with a fast cosine transform. It does the work of `coeffsToValues`.

### `coeffsToValuesFirstFast`

```kotlin
fun coeffsToValuesFirstFast(coeffs: DoubleArray, values: DoubleArray, work: DoubleArray)
```

```kotlin
fun coeffsToValuesFirstFast(coeffs: FloatArray, values: FloatArray, work: FloatArray)
```

**In plain words:** Turns the numbers of a series back into readings at the first-kind points, with a fast cosine transform. It does the work of `coeffsToValuesFirst`.

### `fastWorkLen`

```kotlin
fun fastWorkLen(n: Long): Int
```

**In plain words:** Tells you how long the work array of the fast transforms must be.

### `amplitudePhase`

```kotlin
fun amplitudePhase(re: Double, reStd: Double, im: Double, imStd: Double): AmplitudePhase
```

```kotlin
fun amplitudePhase(re: Float, reStd: Float, im: Float, imStd: Float): AmplitudePhaseF32
```

**In plain words:** Turns a real and an imaginary part, each with a standard deviation, into the size and the angle of the complex number.
<!-- functions:end -->

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.d/_frame.md).

- **Not released yet.** The Kotlin package in `kotlin/` has a function for each function of the Java package. Build it from a checkout, as the Install section shows.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
