# cheb, for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area.

This page is for VB.NET on .NET 10 or newer. A Visual Basic program calls the assembly `RiceMath.Cheb` (the C# package of this library). The assembly calls the C library `ricemath_cheb_capi`. The page [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) describes the same assembly. VBA in Office (the macro language of Excel) is not covered here. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md).

## Install

Install the C# package with `dotnet add package RiceMath.Cheb`. If the registry does not have this version, build it from the source:

Run these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-cheb-capi
dotnet build csharp/src/RiceMath.Cheb.csproj -c Release
export RICEMATH_CHEB_LIB=/path/to/ricemath-cheb/target/release/libricemath_cheb_capi.so
```

Then add a project reference to `csharp/src/RiceMath.Cheb.csproj` in your own `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="/path/to/ricemath-cheb/csharp/src/RiceMath.Cheb.csproj" />
</ItemGroup>
```

Set `RICEMATH_CHEB_LIB` to the full path of the C library (`libricemath_cheb_capi.dylib` on macOS, `ricemath_cheb_capi.dll` on Windows). The assembly needs no other package.

## Quick start

```vb
Imports RiceMath.Cheb

Module Program
    Sub Main()
        ' The series 1 + 2 T1(x) + 3 T2(x), read at x = 0.5.
        Dim coeffs() As Double = {1.0, 2.0, 3.0}
        Dim value As Double = Cheb.EvalSeries(coeffs, 0.5)
        Console.WriteLine(value)

        ' A rejected input: an empty series.
        Try
            Cheb.EvalSeries(New Double() {}, 0.5)
        Catch e As ChebException
            Console.WriteLine(e.Kind.ToString())
        End Try
    End Sub
End Module
```

Output:

```text
0.5
EmptySlice
```

## Errors

When the C library rejects an input, the function throws a `ChebException`. The program goes on: catch the exception where you can fix the input. The exception has these parts:

- `Kind` is an `ErrorKind`: `InvalidInput`, `TooLarge`, `LengthMismatch`, `SliceTooShort`, `EmptySlice`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`. Write `e.Kind.ToString()` to print the name.
- `ArgumentPosition` is the zero-based position of the argument at fault. It is `Nothing` when none applies.
- `Field` and `Reason` are the name of the field and a short text.
- `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` are the numbers that the library sets. Each is `Nothing` when the library gives none.

## Results with a standard deviation

A function with `U` at the end of its name (`EvalSeriesU`, `ValuesToCoeffsU`, `CoeffsToValuesU`) and `AmplitudePhase` work with numbers that have a standard deviation. `EvalSeriesU` gives an `UncertainValue` with `Value` and `StdDev`. `AmplitudePhase` fills an array with the amplitude, its standard deviation, the phase and its standard deviation. A function that fills arrays takes one array for the numbers and one array for their standard deviations. A standard deviation of zero means that the number is exact. The note of each result is in the section of the function.

## Functions

Each function is a `Shared` member of the class `Cheb`. It has a `Double` form and, where the C library has one, a `Single` form. An interval is an `Interval` (or an `IntervalF32`). An array that a function fills is one that you create: the function writes the result into it. A series has at most 4097 numbers.

Not in this language: rm_cheb_error_kind, rm_cheb_error_kind_name, rm_cheb_status_name

The C library has three more functions that the assembly does not show: the assembly turns a status number into an `ErrorKind` for you, so you need no function for it.

| Function | What it does |
| --- | --- |
| [ChebyshevPointsFirst](#chebyshevpointsfirst) | Gives you the places where you should read a function, when you want n points that stay inside the interval. |
| [ChebyshevPointsSecond](#chebyshevpointssecond) | Gives you the places where you should read a function, when you want n points that include both ends of the interval. |
| [EvalSeries](#evalseries) | Tells you the value of a series at one point, when the series lives on the range -1 to 1. |
| [EvalSeriesOn](#evalserieson) | Tells you the value of a series at one point of your own interval. |
| [ValuesToCoeffs](#valuestocoeffs) | Turns n readings of a function into the n numbers of its series. |
| [CoeffsToValues](#coeffstovalues) | Turns the numbers of a series back into readings at the second-kind points. |
| [ValuesFirstToCoeffs](#valuesfirsttocoeffs) | Turns n readings of a function into the n numbers of its series. |
| [CoeffsToValuesFirst](#coeffstovaluesfirst) | Turns the numbers of a series back into readings at the first-kind points. |
| [BarycentricWeightsFirst](#barycentricweightsfirst) | Gives you the fixed weights for n first-kind points. |
| [BarycentricWeightsSecond](#barycentricweightssecond) | Gives you the fixed weights for n second-kind points. |
| [BarycentricEval](#barycentriceval) | Tells you the value of a curve between its samples, with no series. |
| [BarycentricEvalFirst](#barycentricevalfirst) | Tells you the value of a curve between its samples, with no series. |
| [Derivative](#derivative) | Gives you the series of the slope of a curve. |
| [Integral](#integral) | Gives you the series of the area under a curve, counted from the left end. |
| [DefiniteIntegral](#definiteintegral) | Tells you the total area under a curve from its left end to its right end. |
| [SeriesAdd](#seriesadd) | Adds two series. |
| [SeriesMultiply](#seriesmultiply) | Multiplies two series. |
| [HessenbergEigenvalues](#hessenbergeigenvalues) | Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. |
| [ValuesToCoeffsFast](#valuestocoeffsfast) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [ValuesFirstToCoeffsFast](#valuesfirsttocoeffsfast) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [CoeffsToValuesFast](#coeffstovaluesfast) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [CoeffsToValuesFirstFast](#coeffstovaluesfirstfast) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [ValuesToCoeffsU](#valuestocoeffsu) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [CoeffsToValuesU](#coeffstovaluesu) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [EvalSeriesU](#evalseriesu) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [AmplitudePhase](#amplitudephase) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [FastWorkLen](#fastworklen) | Tells how long the work span of the fast methods must be for `n` points. |
| [FastWorkLenF32](#fastworklenf32) | Tells how long the work span of the `Single` fast methods must be for `n` points. |
| [Roots](#roots) | Finds the places where a curve equals zero. |
| [BarycentricDerivative](#barycentricderivative) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [BarycentricDerivativeFirst](#barycentricderivativefirst) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [SeriesExtrema](#seriesextrema) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [SeriesQuotient](#seriesquotient) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [SeriesCompose](#seriescompose) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [SeriesMultiplyX](#seriesmultiplyx) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [SeriesFromMonomial](#seriesfrommonomial) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [SeriesToMonomial](#seriestomonomial) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [DerivativeAt](#derivativeat) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [DerivativeN](#derivativen) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [IntegralBetween](#integralbetween) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [ClenshawCurtisWeights](#clenshawcurtisweights) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [FejerWeights](#fejerweights) | See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md . |
| [FromFn](#fromfn) | Builds a series from a function that you can call. |
| [FromFnAdaptive](#fromfnadaptive) | Builds a series from a function, and picks the number of terms for you. |
| [Version](#version) | Tells the version of the C library. |
| [Minimax, MinimaxWeighted, MinimaxWorkLen](#minimax-minimaxweighted-minimaxworklen) | `Cheb.Minimax(f, interval, tol, maxIter, coeffs, work)` finds the best polynomial for `f` with the Remez method. |

### `ChebyshevPointsFirst`

**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** The points on the unit interval, from -1 up to 1. The ends are not included.

**It fails when:** `out` has length 0, or length above 4097.

### `ChebyshevPointsSecond`

**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** The points on the unit interval, from -1 up to 1. The ends are included.

**It fails when:** `out` has length 0, or length above 4097.

### `EvalSeries`

**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.

**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `x`: the point. It must be finite. The result is accurate for -1 to 1.

**Result:** The value of the series at `x`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `x` is not finite.

### `EvalSeriesOn`

**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `t`: the point, in the units of the interval. It must be finite. The result is accurate from `a` to `b`.

**Result:** The value of the series at `t`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite.

### `ValuesToCoeffs`

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.

**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.

**Result:** The coefficients of the series, in `coeffs`.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.

### `CoeffsToValues`

**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.

**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.

**Result:** The values at the second-kind points, in `values`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.

### `ValuesFirstToCoeffs`

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.

**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.

**Result:** The coefficients of the series, in `coeffs`.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.

### `CoeffsToValuesFirst`

**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.

**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.

**Result:** The values at the first-kind points, in `values`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.

### `BarycentricWeightsFirst`

**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** n weights, one for each point.

**It fails when:** `out` has length 0, or length above 4097.

### `BarycentricWeightsSecond`

**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** n weights, one for each point.

**It fails when:** `out` has length 0, or length above 4097.

### `BarycentricEval`

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.

**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.

**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.

### `BarycentricEvalFirst`

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.

**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.

**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.

### `Derivative`

**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. It must have the same length as `coeffs`.

**Result:** The coefficients of the slope series, in `out`. The last one is zero.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has a different length.

### `Integral`

**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. Its length must be one more than the length of `coeffs`.

**Result:** The coefficients of the area series, in `out`. The area at the left end is zero.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length.

### `DefiniteIntegral`

**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite.

**Result:** The area, in the units of the curve times the units of the interval.

**It fails when:** `coeffs` is empty or longer than 4097, or a coefficient is not finite.

### `SeriesAdd`

**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.

**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. The lengths may differ. `out`: an empty list to fill. Its length must equal the longer of the two.

**Result:** The sum series, in `out`.

**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has the wrong length.

### `SeriesMultiply`

**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.

**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. `out`: an empty list to fill. Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost.

**Result:** The product series, in `out`. Terms that do not fit in `out` are dropped.

**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has length 0 or above 4097.

### `HessenbergEigenvalues`

**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.

**Inputs:** `h`: the table, as n times n numbers, row by row. The function changes it. Numbers on and above the first lower diagonal must be finite. `n`: the size, from 1 to 256. `re`: an empty list of length n for the real parts. `im`: an empty list of length n for the imaginary parts.

**Result:** The eigenvalues, as real parts in `re` and imaginary parts in `im`.

**It fails when:** `n` is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps.

### `ValuesToCoeffsFast`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `ValuesFirstToCoeffsFast`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `CoeffsToValuesFast`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `CoeffsToValuesFirstFast`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `ValuesToCoeffsU`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `CoeffsToValuesU`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `EvalSeriesU`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `AmplitudePhase`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `FastWorkLen`

**In plain words:** Tells how long the work span of the fast methods must be for `n` points.

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `FastWorkLenF32`

**In plain words:** Tells how long the work span of the `Single` fast methods must be for `n` points.

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `Roots`

**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256. `out`: an empty list to fill. It must hold at least d entries, where d is the degree. `work`: a work slice with at least d times d plus 2 times d entries.

**Result:** The number of real roots found. The roots are in the start of `out`, in rising order, in the units of the interval.

**It fails when:** `coeffs` has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, `out` or `work` is too short, or the eigenvalue step does not finish.

### `BarycentricDerivative`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `BarycentricDerivativeFirst`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesExtrema`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesQuotient`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesCompose`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesMultiplyX`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesFromMonomial`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesToMonomial`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `DerivativeAt`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `DerivativeN`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `IntegralBetween`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `ClenshawCurtisWeights`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `FejerWeights`

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `FromFn`

**In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.

**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `coeffs`: an empty list to fill. Its length n is the number of terms. Allowed: 1 to 4097. `work`: a work slice with length at least n.

**Result:** The n coefficients of the series, in `coeffs`.

**It fails when:** `coeffs` is empty or longer than 4097, `work` is shorter than n, or `f` returns a number that is not finite.

### `FromFnAdaptive`

**In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.

**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `tol`: the error that you accept, a number above 0 and below 1. `coeffs`: an empty list to fill. Its length must be at least 33. `work`: a work slice. It must hold the largest size that fits in `coeffs`. The sizes are 17, 33, 65, and so on, up to 4097.

**Result:** The number of terms that it kept. The coefficients are in the start of `coeffs`.

**It fails when:** `tol` is not finite or not between 0 and 1, `coeffs` or `work` is too short, `f` returns a number that is not finite, or no size is enough for the tolerance.

### `Version`

**In plain words:** Tells the version of the C library.

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `Minimax`, `MinimaxWeighted`, `MinimaxWorkLen`

**In plain words:** `Cheb.Minimax(f, interval, tol, maxIter, coeffs, work)` finds the best polynomial for `f` with the Remez method. `MinimaxWeighted` takes a weight `w`. `MinimaxWorkLen(degree)` gives the length of `work`. The degree is `coeffs.Length - 1`, from 0 to 50.

**Result:** A `MinimaxResult` with the levelled error, the largest error, the number of steps and the status. There are `Single` forms. 

**It fails when:** an input is not valid or `work` is too short. An exception in `f` does not cross the C call.

## Release notes

No release yet. This package is in the source tree only.

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues). The Visual Basic files are at https://github.com/ricemath/ricemath-cheb/tree/main/vb .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
