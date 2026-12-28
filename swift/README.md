# cheb, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points.

The Swift package `RiceMathCheb` calls the C library `ricemath_cheb_capi`. It is for Swift 6 on Linux. It has no other dependency. The parts for iPhone and Mac are not in this release.

## Install

The package is not in a package index. Build the C library with cargo, then use a path dependency on the `swift/` folder. Run these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-cheb-capi
```

In the `Package.swift` of your program, add the package by its path and name the library:

```swift
dependencies: [.package(path: "path/to/ricemath-cheb/swift")],
targets: [.executableTarget(name: "MyProgram", dependencies: [.product(name: "RiceMathCheb", package: "swift")])]
```

Tell the linker where the C library is, and where to find it when the program runs. Use the folder `target/release` of the copy:

```sh
swift build -Xlinker -L/path/to/ricemath-cheb/target/release -Xlinker -rpath -Xlinker /path/to/ricemath-cheb/target/release
```

## Quick start

This program builds a series for `exp` on the interval from -1 to 1, reads it at 0.5, and finds the area. It then shows an error.

```swift
import Foundation
import RiceMathCheb

var coeffs = [Double](repeating: 0, count: 9)
var work = [Double](repeating: 0, count: 64)
do {
    try Cheb.fromFn({ exp($0) }, Interval.unit, &coeffs, &work)
    let value = try Cheb.evalSeries(coeffs, 0.5)
    let area = try Cheb.definiteIntegral(Interval.unit, coeffs)
    print(String(format: "exp(0.5) = %.12f", value))
    print(String(format: "area under exp from -1 to 1 = %.12f", area))
    var points = [Double]()
    try Cheb.chebyshevPointsFirst(&points)
} catch let error as ChebError {
    print("kind: \(error.kindName)")
    print("field: \(error.field)")
    print("message: \(error)")
}
```

The program prints:

```text
exp(0.5) = 1.648721288080
area under exp from -1 to 1 = 2.350402387267
kind: empty_slice
field: out
message: empty_slice at out (argument 0)
```

## Errors

A function throws `ChebError` when the C library rejects the input. Catch it where you can fix the input. It has these parts:

- `kind` is a `ChebErrorKind`: `invalidInput`, `tooLarge`, `lengthMismatch`, `sliceTooShort`, `emptySlice`, `noConvergence`, `nullPointer`, `panic` or `unknownError`. `kindName` is the name that the C library gives, for example `empty_slice`.
- `argumentPosition` is the zero-based position of the argument at fault, when one applies.
- `field` and `reason` are the name of the field and a short text of the library.
- `expected`, `found`, `index`, `expectedValue` and `foundValue` give the numbers that the library sets. Each is `nil` when the library gives none.

A status number of the C library never reaches your code.

## Results with a standard deviation

Some functions have a form with the letter `U` at the end, for example `evalSeriesU`. They take a standard deviation (the usual size of the error) for each input number. A function that gives one number returns an `UncertainValue` with `value` and `stdDev`. A function that fills an array also fills a second array with the standard deviations. Read the result as `value` plus or minus `stdDev`. The `Float` form returns an `UncertainValueF32`. A standard deviation of zero gives the same value as the plain function and a deviation of zero.

## Functions

Every function is a `static` function of the enum `Cheb`. Each function has a `Double` form and a `Float` form. The `Float` form has the same name and takes `Float` numbers and an `IntervalF32`. When both forms would take the same types, the `Float` form has the name of the other form and the suffix `F32`, for example `fastWorkLenF32`. An interval is an `Interval`. An array that a function fills is a Swift array that you pass with `&`: the function writes the result into it. Length limits: 4097 for a series, 256 for a degree or an order. Each call uses its own memory. The functions are safe to call from more than one thread.

A value of a function has the unit of your function (f unit). A point has the unit of the interval (x unit). A count has no unit.

<!-- functions-table:begin -->
| Function (`Double` and `Float` forms) | Inputs (unit) | Result (unit) |
|---|---|---|
| `chebyshevPointsFirst` | `out` (f unit) | nothing; fills `out` |
| `chebyshevPointsSecond` | `out` (f unit) | nothing; fills `out` |
| `evalSeries`, `evalSeriesU` | `coeffs` (f unit), `x` (x unit) | `Double` (f unit) |
| `evalSeriesOn` | `interval` (x unit), `coeffs` (f unit), `t` (x unit) | `Double` (f unit) |
| `valuesToCoeffs`, `valuesToCoeffsU` | `values` (f unit), `coeffs` (f unit) | nothing; fills `coeffs` |
| `coeffsToValues`, `coeffsToValuesU` | `coeffs` (f unit), `values` (f unit) | nothing; fills `values` |
| `valuesFirstToCoeffs` | `values` (f unit), `coeffs` (f unit) | nothing; fills `coeffs` |
| `coeffsToValuesFirst` | `coeffs` (f unit), `values` (f unit) | nothing; fills `values` |
| `barycentricWeightsFirst` | `out` (f unit) | nothing; fills `out` |
| `barycentricWeightsSecond` | `out` (f unit) | nothing; fills `out` |
| `barycentricEval` | `values` (f unit), `x` (x unit) | `Double` (f unit) |
| `barycentricEvalFirst` | `values` (f unit), `x` (x unit) | `Double` (f unit) |
| `derivative` | `interval` (x unit), `coeffs` (f unit), `out` (f unit) | nothing; fills `out` |
| `integral` | `interval` (x unit), `coeffs` (f unit), `out` (f unit) | nothing; fills `out` |
| `definiteIntegral` | `interval` (x unit), `coeffs` (f unit) | `Double` (f unit times x unit) |
| `seriesAdd` | `a` (f unit), `b` (f unit), `out` (f unit) | nothing; fills `out` |
| `seriesMultiply` | `a` (f unit), `b` (f unit), `out` (f unit) | nothing; fills `out` |
| `hessenbergEigenvalues` | `h` (f unit), `n` (count), `re` (f unit), `im` (f unit) | nothing; fills `h`, `re`, `im` |
| `valuesToCoeffsFast` | `values` (f unit), `coeffs` (f unit), `work` (f unit) | nothing; fills `coeffs`, `work` |
| `valuesFirstToCoeffsFast` | `values` (f unit), `coeffs` (f unit), `work` (f unit) | nothing; fills `coeffs`, `work` |
| `coeffsToValuesFast` | `coeffs` (f unit), `values` (f unit), `work` (f unit) | nothing; fills `values`, `work` |
| `coeffsToValuesFirstFast` | `coeffs` (f unit), `values` (f unit), `work` (f unit) | nothing; fills `values`, `work` |
| `amplitudePhase` | `re` (f unit), `reStd` (f unit), `im` (f unit), `imStd` (f unit), `out` (f unit) | nothing; fills `out` |
| `fastWorkLen`, `fastWorkLenF32` | `n` (count) | `Int` (no unit) |
| `roots` | `interval` (x unit), `coeffs` (f unit), `out` (f unit), `work` (f unit) | `Int` (x unit); fills `out`, `work` |
| `barycentricDerivative` | `values` (f unit), `x` (x unit) | `Double` (f unit per x unit) |
| `barycentricDerivativeFirst` | `values` (f unit), `x` (x unit) | `Double` (f unit per x unit) |
| `seriesExtrema` | `interval` (x unit), `coeffs` (f unit), `out` (f unit), `work` (f unit) | nothing; fills `out`, `work` |
| `seriesQuotient` | `a` (f unit), `b` (f unit), `coeffs` (f unit), `work` (f unit) | nothing; fills `coeffs`, `work` |
| `seriesCompose` | `f` (f unit), `g` (f unit), `coeffs` (f unit), `work` (f unit) | nothing; fills `coeffs`, `work` |
| `seriesMultiplyX` | `coeffs` (f unit), `out` (f unit) | nothing; fills `out` |
| `seriesFromMonomial` | `a` (f unit), `out` (f unit) | nothing; fills `out` |
| `seriesToMonomial` | `coeffs` (f unit), `out` (f unit), `work` (f unit) | nothing; fills `out`, `work` |
| `derivativeAt` | `interval` (x unit), `coeffs` (f unit), `t` (x unit) | `Double` (f unit per x unit) |
| `derivativeN` | `interval` (x unit), `coeffs` (f unit), `m` (count), `out` (f unit) | nothing; fills `out` |
| `integralBetween` | `interval` (x unit), `coeffs` (f unit), `u` (x unit), `v` (x unit) | `Double` (f unit times x unit) |
| `clenshawCurtisWeights` | `out` (f unit) | nothing; fills `out` |
| `fejerWeights` | `out` (f unit) | nothing; fills `out` |
| `fromFn` | `f` (f unit), `interval` (x unit), `coeffs` (f unit), `work` (f unit) | nothing; fills `coeffs`, `work` |
| `fromFnAdaptive` | `f` (f unit), `interval` (x unit), `tol` (f unit), `coeffs` (f unit), `work` (f unit) | `Int` (f unit); fills `coeffs`, `work` |
| `minimaxWorkLen` | `degree` (count) | `Int` (no unit) |
| `minimax` | `f` (f unit), `interval` (x unit), `tol` (f unit), `maxIter` (count), `coeffs` (f unit), `work` (f unit) | `MinimaxResult` (f unit); fills `coeffs`, `work` |
| `minimaxWeighted` | `f` (f unit), `w` (f unit), `interval` (x unit), `tol` (f unit), `maxIter` (count), `coeffs` (f unit), `work` (f unit) | `MinimaxResult` (f unit); fills `coeffs`, `work` |
<!-- functions-table:end -->

Not in Swift: `rm_cheb_error_kind` and `rm_cheb_error_kind_name` are used by the package to give `ChebErrorKind`. `Cheb.version()` and `Cheb.statusName(_:)` call `rm_cheb_version` and `rm_cheb_status_name`.

<!-- functions-sections:begin -->
### `fromFnAdaptive`

```swift
Cheb.fromFnAdaptive
public static func fromFnAdaptive(_ f: @escaping (Double) -> Double, _ interval: Interval, _ tol: Double, _ coeffs: inout [Double], _ work: inout [Double]) throws -> Int
public static func fromFnAdaptive(_ f: @escaping (Float) -> Float, _ interval: IntervalF32, _ tol: Float, _ coeffs: inout [Float], _ work: inout [Float]) throws -> Int
```

**In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.  
**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `tol`: the error that you accept, a number above 0 and below 1. `coeffs`: an empty list to fill. Its length must be at least 33. `work`: a work slice. It must hold the largest size that fits in `coeffs`. The sizes are 17, 33, 65, and so on, up to 4097.  
**Result:** The number of terms that it kept. The coefficients are in the start of `coeffs`.  
**It fails when:** `tol` is not finite or not between 0 and 1, `coeffs` or `work` is too short, `f` returns a number that is not finite, or no size is enough for the tolerance.  

### `seriesAdd`

```swift
Cheb.seriesAdd
public static func seriesAdd(_ a: [Double], _ b: [Double], _ out: inout [Double]) throws
public static func seriesAdd(_ a: [Float], _ b: [Float], _ out: inout [Float]) throws
```

**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.  
**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. The lengths may differ. `out`: an empty list to fill. Its length must equal the longer of the two.  
**Result:** The sum series, in `out`.  
**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has the wrong length.  

### `seriesMultiply`

```swift
Cheb.seriesMultiply
public static func seriesMultiply(_ a: [Double], _ b: [Double], _ out: inout [Double]) throws
public static func seriesMultiply(_ a: [Float], _ b: [Float], _ out: inout [Float]) throws
```

**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.  
**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. `out`: an empty list to fill. Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost.  
**Result:** The product series, in `out`. Terms that do not fit in `out` are dropped.  
**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has length 0 or above 4097.  

### `barycentricEval`

```swift
Cheb.barycentricEval
public static func barycentricEval(_ values: [Double], _ x: Double) throws -> Double
public static func barycentricEval(_ values: [Float], _ x: Float) throws -> Float
```

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.  
**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.  

### `barycentricEvalFirst`

```swift
Cheb.barycentricEvalFirst
public static func barycentricEvalFirst(_ values: [Double], _ x: Double) throws -> Double
public static func barycentricEvalFirst(_ values: [Float], _ x: Float) throws -> Float
```

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.  
**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.  

### `barycentricWeightsFirst`

```swift
Cheb.barycentricWeightsFirst
public static func barycentricWeightsFirst(_ out: inout [Double]) throws
public static func barycentricWeightsFirst(_ out: inout [Float]) throws
```

**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** n weights, one for each point.  
**It fails when:** `out` has length 0, or length above 4097.  

### `barycentricWeightsSecond`

```swift
Cheb.barycentricWeightsSecond
public static func barycentricWeightsSecond(_ out: inout [Double]) throws
public static func barycentricWeightsSecond(_ out: inout [Float]) throws
```

**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** n weights, one for each point.  
**It fails when:** `out` has length 0, or length above 4097.  

### `definiteIntegral`

```swift
Cheb.definiteIntegral
public static func definiteIntegral(_ interval: Interval, _ coeffs: [Double]) throws -> Double
public static func definiteIntegral(_ interval: IntervalF32, _ coeffs: [Float]) throws -> Float
```

**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite.  
**Result:** The area, in the units of the curve times the units of the interval.  
**It fails when:** `coeffs` is empty or longer than 4097, or a coefficient is not finite.  

### `derivative`

```swift
Cheb.derivative
public static func derivative(_ interval: Interval, _ coeffs: [Double], _ out: inout [Double]) throws
public static func derivative(_ interval: IntervalF32, _ coeffs: [Float], _ out: inout [Float]) throws
```

**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The coefficients of the slope series, in `out`. The last one is zero.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has a different length.  

### `integral`

```swift
Cheb.integral
public static func integral(_ interval: Interval, _ coeffs: [Double], _ out: inout [Double]) throws
public static func integral(_ interval: IntervalF32, _ coeffs: [Float], _ out: inout [Float]) throws
```

**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. Its length must be one more than the length of `coeffs`.  
**Result:** The coefficients of the area series, in `out`. The area at the left end is zero.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length.  

### `evalSeries`

```swift
Cheb.evalSeries
public static func evalSeries(_ coeffs: [Double], _ x: Double) throws -> Double
public static func evalSeries(_ coeffs: [Float], _ x: Float) throws -> Float
```

**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `x`: the point. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value of the series at `x`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `x` is not finite.  

### `evalSeriesOn`

```swift
Cheb.evalSeriesOn
public static func evalSeriesOn(_ interval: Interval, _ coeffs: [Double], _ t: Double) throws -> Double
public static func evalSeriesOn(_ interval: IntervalF32, _ coeffs: [Float], _ t: Float) throws -> Float
```

**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `t`: the point, in the units of the interval. It must be finite. The result is accurate from `a` to `b`.  
**Result:** The value of the series at `t`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite.  

### `fromFn`

```swift
Cheb.fromFn
public static func fromFn(_ f: @escaping (Double) -> Double, _ interval: Interval, _ coeffs: inout [Double], _ work: inout [Double]) throws
public static func fromFn(_ f: @escaping (Float) -> Float, _ interval: IntervalF32, _ coeffs: inout [Float], _ work: inout [Float]) throws
```

**In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.  
**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `coeffs`: an empty list to fill. Its length n is the number of terms. Allowed: 1 to 4097. `work`: a work slice with length at least n.  
**Result:** The n coefficients of the series, in `coeffs`.  
**It fails when:** `coeffs` is empty or longer than 4097, `work` is shorter than n, or `f` returns a number that is not finite.  

### `hessenbergEigenvalues`

```swift
Cheb.hessenbergEigenvalues
public static func hessenbergEigenvalues(_ h: inout [Double], _ n: Int, _ re: inout [Double], _ im: inout [Double]) throws
public static func hessenbergEigenvalues(_ h: inout [Float], _ n: Int, _ re: inout [Float], _ im: inout [Float]) throws
```

**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.  
**Inputs:** `h`: the table, as n times n numbers, row by row. The function changes it. Numbers on and above the first lower diagonal must be finite. `n`: the size, from 1 to 256. `re`: an empty list of length n for the real parts. `im`: an empty list of length n for the imaginary parts.  
**Result:** The eigenvalues, as real parts in `re` and imaginary parts in `im`.  
**It fails when:** `n` is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps.  

### `chebyshevPointsFirst`

```swift
Cheb.chebyshevPointsFirst
public static func chebyshevPointsFirst(_ out: inout [Double]) throws
public static func chebyshevPointsFirst(_ out: inout [Float]) throws
```

**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** The points on the unit interval, from -1 up to 1. The ends are not included.  
**It fails when:** `out` has length 0, or length above 4097.  

### `chebyshevPointsSecond`

```swift
Cheb.chebyshevPointsSecond
public static func chebyshevPointsSecond(_ out: inout [Double]) throws
public static func chebyshevPointsSecond(_ out: inout [Float]) throws
```

**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** The points on the unit interval, from -1 up to 1. The ends are included.  
**It fails when:** `out` has length 0, or length above 4097.  

### `roots`

```swift
Cheb.roots
public static func roots(_ interval: Interval, _ coeffs: [Double], _ out: inout [Double], _ work: inout [Double]) throws -> Int
public static func roots(_ interval: IntervalF32, _ coeffs: [Float], _ out: inout [Float], _ work: inout [Float]) throws -> Int
```

**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256. `out`: an empty list to fill. It must hold at least d entries, where d is the degree. `work`: a work slice with at least d times d plus 2 times d entries.  
**Result:** The number of real roots found. The roots are in the start of `out`, in rising order, in the units of the interval.  
**It fails when:** `coeffs` has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, `out` or `work` is too short, or the eigenvalue step does not finish.  

### `coeffsToValues`

```swift
Cheb.coeffsToValues
public static func coeffsToValues(_ coeffs: [Double], _ values: inout [Double]) throws
public static func coeffsToValues(_ coeffs: [Float], _ values: inout [Float]) throws
```

**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The values at the second-kind points, in `values`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.  

### `coeffsToValuesFirst`

```swift
Cheb.coeffsToValuesFirst
public static func coeffsToValuesFirst(_ coeffs: [Double], _ values: inout [Double]) throws
public static func coeffsToValuesFirst(_ coeffs: [Float], _ values: inout [Float]) throws
```

**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The values at the first-kind points, in `values`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.  

### `valuesFirstToCoeffs`

```swift
Cheb.valuesFirstToCoeffs
public static func valuesFirstToCoeffs(_ values: [Double], _ coeffs: inout [Double]) throws
public static func valuesFirstToCoeffs(_ values: [Float], _ coeffs: inout [Float]) throws
```

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.  
**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.  
**Result:** The coefficients of the series, in `coeffs`.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.  

### `valuesToCoeffs`

```swift
Cheb.valuesToCoeffs
public static func valuesToCoeffs(_ values: [Double], _ coeffs: inout [Double]) throws
public static func valuesToCoeffs(_ values: [Float], _ coeffs: inout [Float]) throws
```

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.  
**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.  
**Result:** The coefficients of the series, in `coeffs`.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.  
<!-- functions-sections:end -->

## Release notes

- Release 0.1.2: the first Swift package, for Swift 6 on Linux. It has `Double` and `Float` forms, `bulk` and `batch` calls where the library has them, and errors that throw. The parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
