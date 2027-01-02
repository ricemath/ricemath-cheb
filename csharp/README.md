# cheb, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, take its slope, and find the area under it.

The assembly `RiceMath.Cheb` (target `net10.0`) calls the C library `ricemath_cheb_capi`. It needs no other package.

## Install

Install the package with this command. You set no library variable:

```sh
dotnet add package RiceMath.Cheb
```

The package carries the C library for these platforms: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`, under `runtimes/<rid>/native/`. The loader finds the file with no setting. The example in "Quick start" below is run by a test.

If the registry does not have this version, build it from the source:

Run these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-cheb-capi
dotnet build csharp/src/RiceMath.Cheb.csproj -c Release
dotnet add reference /path/to/ricemath-cheb/csharp/src/RiceMath.Cheb.csproj
export RICEMATH_CHEB_LIB=/path/to/ricemath-cheb/target/release/libricemath_cheb_capi.so
```

Run `dotnet add reference` in the folder of your own project. Set `RICEMATH_CHEB_LIB` to the full path of the C library (`libricemath_cheb_capi.dylib` on macOS, `ricemath_cheb_capi.dll` on Windows).


The package holds the C library. You install no other file. The package has no dependency.

The package holds the C library for these platforms:

- `linux-x64`
- `linux-arm64`
- `osx-x64`
- `osx-arm64`
- `win-x64`

The package has no library for `win-arm64`, because the release workflows do not build that platform. On that platform, build the C library yourself and set the environment variable `RICEMATH_CHEB_LIB`.

To use your own build, build the C library (`cargo build --release -p ricemath-cheb-capi`) and set `RICEMATH_CHEB_LIB` to the full path of the file (`libricemath_cheb_capi.so` on Linux, `libricemath_cheb_capi.dylib` on macOS, `ricemath_cheb_capi.dll` on Windows). The variable has priority. If the variable is not set, the assembly looks for the library of the package, then in the system search path. If none works, the error message names the variable and the file name.

## Quick start

```csharp
using RiceMath.Cheb;

// The series 1 + 2 T1(x) + 3 T2(x), read at x = 0.5.
double[] coeffs = { 1.0, 2.0, 3.0 };
double value = Cheb.EvalSeries(coeffs, 0.5);
Console.WriteLine(value);
```

Output:

```text
0.5
```

## Errors

When the C library rejects an input, the method throws a `ChebException`. A status number of the C library never reaches you. The exception has `Kind` (an `ErrorKind`: `InvalidInput`, `TooLarge`, `LengthMismatch`, `SliceTooShort`, `EmptySlice`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`), `ArgumentPosition`, `Field`, `Reason`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. A field that the library does not set is `null` (or an empty text). The process does not stop.

```csharp
try
{
    Cheb.EvalSeries(ReadOnlySpan<double>.Empty, 0.5);
}
catch (ChebException e)
{
    Console.WriteLine(e.Kind);
}
```

Output:

```text
EmptySlice
```

## Functions

Every method is a `static` method of the class `Cheb`. Each method has a `double` form and, where the C library has one, a `float` form. An interval is an `Interval` (or an `IntervalF32`). A span that a method fills is one that you create: the method writes the result into it. A function that you pass (`FromFn`, `FromFnAdaptive`) is a `Func`. If it throws, the solve stops and the same exception comes out of the method. Each call uses its own memory, so you can call the methods from many threads.

Not in this language: rm_cheb_error_kind, rm_cheb_error_kind_name, rm_cheb_status_name

Not in C#: these functions of the C header have no C# method.

- `rm_cheb_eval_series_batch`: Rust, C and Python provide this batch call. The C# wrapper is open work in `tools/language_gaps/csharp.txt`.
- `rm_cheb_eval_series_on_batch`: Rust, C and Python provide this batch call. The C# wrapper is open work in `tools/language_gaps/csharp.txt`.

- `rm_cheb_error_kind`: the assembly turns the status number into `ErrorKind` for you.
- `rm_cheb_error_kind_name`: `ErrorKind.ToString()` gives the name of a kind.
- `rm_cheb_status_name`: a status number never reaches you, so you need no name for it.

Not in C#: the forms of this language come with its own task.

- `rm_cheb_barycentric_eval_ratio`
- `rm_cheb_barycentric_eval_i64`
- `rm_cheb_barycentric_eval_first_ratio`
- `rm_cheb_barycentric_eval_first_i64`
- `rm_cheb_barycentric_derivative_ratio`
- `rm_cheb_barycentric_derivative_i64`
- `rm_cheb_barycentric_derivative_first_ratio`
- `rm_cheb_barycentric_derivative_first_i64`
- `rm_cheb_definite_integral_ratio`
- `rm_cheb_definite_integral_i64`
- `rm_cheb_derivative_at_ratio`
- `rm_cheb_derivative_at_i64`
- `rm_cheb_integral_between_ratio`
- `rm_cheb_integral_between_i64`
- `rm_cheb_eval_series_ratio`
- `rm_cheb_eval_series_i64`
- `rm_cheb_eval_series_on_ratio`
- `rm_cheb_eval_series_on_i64`
- `rm_cheb_amplitude_phase_ratio`
- `rm_cheb_amplitude_phase_i64`

### `ChebyshevPointsFirst`

```csharp
public static void ChebyshevPointsFirst(Span<double> output)
public static void ChebyshevPointsFirst(Span<float> output)
```

**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** The points on the unit interval, from -1 up to 1. The ends are not included.

**It fails when:** `out` has length 0, or length above 4097.

### `ChebyshevPointsSecond`

```csharp
public static void ChebyshevPointsSecond(Span<double> output)
public static void ChebyshevPointsSecond(Span<float> output)
```

**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** The points on the unit interval, from -1 up to 1. The ends are included.

**It fails when:** `out` has length 0, or length above 4097.

### `EvalSeries`

```csharp
public static double EvalSeries(ReadOnlySpan<double> coeffs, double x)
public static float EvalSeries(ReadOnlySpan<float> coeffs, float x)
```

**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.

**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `x`: the point. It must be finite. The result is accurate for -1 to 1.

**Result:** The value of the series at `x`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `x` is not finite.

### `EvalSeriesOn`

```csharp
public static double EvalSeriesOn(Interval interval, ReadOnlySpan<double> coeffs, double t)
public static float EvalSeriesOn(IntervalF32 interval, ReadOnlySpan<float> coeffs, float t)
```

**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `t`: the point, in the units of the interval. It must be finite. The result is accurate from `a` to `b`.

**Result:** The value of the series at `t`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite.

### `ValuesToCoeffs`

```csharp
public static void ValuesToCoeffs(ReadOnlySpan<double> values, Span<double> coeffs)
public static void ValuesToCoeffs(ReadOnlySpan<float> values, Span<float> coeffs)
```

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.

**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.

**Result:** The coefficients of the series, in `coeffs`.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.

### `CoeffsToValues`

```csharp
public static void CoeffsToValues(ReadOnlySpan<double> coeffs, Span<double> values)
public static void CoeffsToValues(ReadOnlySpan<float> coeffs, Span<float> values)
```

**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.

**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.

**Result:** The values at the second-kind points, in `values`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.

### `ValuesFirstToCoeffs`

```csharp
public static void ValuesFirstToCoeffs(ReadOnlySpan<double> values, Span<double> coeffs)
public static void ValuesFirstToCoeffs(ReadOnlySpan<float> values, Span<float> coeffs)
```

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.

**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.

**Result:** The coefficients of the series, in `coeffs`.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.

### `CoeffsToValuesFirst`

```csharp
public static void CoeffsToValuesFirst(ReadOnlySpan<double> coeffs, Span<double> values)
public static void CoeffsToValuesFirst(ReadOnlySpan<float> coeffs, Span<float> values)
```

**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.

**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.

**Result:** The values at the first-kind points, in `values`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.

### `BarycentricWeightsFirst`

```csharp
public static void BarycentricWeightsFirst(Span<double> output)
public static void BarycentricWeightsFirst(Span<float> output)
```

**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** n weights, one for each point.

**It fails when:** `out` has length 0, or length above 4097.

### `BarycentricWeightsSecond`

```csharp
public static void BarycentricWeightsSecond(Span<double> output)
public static void BarycentricWeightsSecond(Span<float> output)
```

**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** n weights, one for each point.

**It fails when:** `out` has length 0, or length above 4097.

### `BarycentricEval`

```csharp
public static double BarycentricEval(ReadOnlySpan<double> values, double x)
public static float BarycentricEval(ReadOnlySpan<float> values, float x)
```

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.

**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.

**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.

### `BarycentricEvalFirst`

```csharp
public static double BarycentricEvalFirst(ReadOnlySpan<double> values, double x)
public static float BarycentricEvalFirst(ReadOnlySpan<float> values, float x)
```

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.

**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.

**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.

### `Derivative`

```csharp
public static void Derivative(Interval interval, ReadOnlySpan<double> coeffs, Span<double> output)
public static void Derivative(IntervalF32 interval, ReadOnlySpan<float> coeffs, Span<float> output)
```

**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. It must have the same length as `coeffs`.

**Result:** The coefficients of the slope series, in `out`. The last one is zero.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has a different length.

### `Integral`

```csharp
public static void Integral(Interval interval, ReadOnlySpan<double> coeffs, Span<double> output)
public static void Integral(IntervalF32 interval, ReadOnlySpan<float> coeffs, Span<float> output)
```

**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. Its length must be one more than the length of `coeffs`.

**Result:** The coefficients of the area series, in `out`. The area at the left end is zero.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length.

### `DefiniteIntegral`

```csharp
public static double DefiniteIntegral(Interval interval, ReadOnlySpan<double> coeffs)
public static float DefiniteIntegral(IntervalF32 interval, ReadOnlySpan<float> coeffs)
```

**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite.

**Result:** The area, in the units of the curve times the units of the interval.

**It fails when:** `coeffs` is empty or longer than 4097, or a coefficient is not finite.

### `SeriesAdd`

```csharp
public static void SeriesAdd(ReadOnlySpan<double> a, ReadOnlySpan<double> b, Span<double> output)
public static void SeriesAdd(ReadOnlySpan<float> a, ReadOnlySpan<float> b, Span<float> output)
```

**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.

**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. The lengths may differ. `out`: an empty list to fill. Its length must equal the longer of the two.

**Result:** The sum series, in `out`.

**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has the wrong length.

### `SeriesMultiply`

```csharp
public static void SeriesMultiply(ReadOnlySpan<double> a, ReadOnlySpan<double> b, Span<double> output)
public static void SeriesMultiply(ReadOnlySpan<float> a, ReadOnlySpan<float> b, Span<float> output)
```

**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.

**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. `out`: an empty list to fill. Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost.

**Result:** The product series, in `out`. Terms that do not fit in `out` are dropped.

**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has length 0 or above 4097.

### `HessenbergEigenvalues`

```csharp
public static void HessenbergEigenvalues(Span<double> h, long n, Span<double> re, Span<double> im)
public static void HessenbergEigenvalues(Span<float> h, long n, Span<float> re, Span<float> im)
```

**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.

**Inputs:** `h`: the table, as n times n numbers, row by row. The function changes it. Numbers on and above the first lower diagonal must be finite. `n`: the size, from 1 to 256. `re`: an empty list of length n for the real parts. `im`: an empty list of length n for the imaginary parts.

**Result:** The eigenvalues, as real parts in `re` and imaginary parts in `im`.

**It fails when:** `n` is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps.

### `ValuesToCoeffsFast`

```csharp
public static void ValuesToCoeffsFast(ReadOnlySpan<double> values, Span<double> coeffs, Span<double> work)
public static void ValuesToCoeffsFast(ReadOnlySpan<float> values, Span<float> coeffs, Span<float> work)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `ValuesFirstToCoeffsFast`

```csharp
public static void ValuesFirstToCoeffsFast(ReadOnlySpan<double> values, Span<double> coeffs, Span<double> work)
public static void ValuesFirstToCoeffsFast(ReadOnlySpan<float> values, Span<float> coeffs, Span<float> work)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `CoeffsToValuesFast`

```csharp
public static void CoeffsToValuesFast(ReadOnlySpan<double> coeffs, Span<double> values, Span<double> work)
public static void CoeffsToValuesFast(ReadOnlySpan<float> coeffs, Span<float> values, Span<float> work)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `CoeffsToValuesFirstFast`

```csharp
public static void CoeffsToValuesFirstFast(ReadOnlySpan<double> coeffs, Span<double> values, Span<double> work)
public static void CoeffsToValuesFirstFast(ReadOnlySpan<float> coeffs, Span<float> values, Span<float> work)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `ValuesToCoeffsU`

```csharp
public static void ValuesToCoeffsU(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDev, Span<double> coeffs, Span<double> coeffsStd)
public static void ValuesToCoeffsU(ReadOnlySpan<float> values, ReadOnlySpan<float> stdDev, Span<float> coeffs, Span<float> coeffsStd)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `CoeffsToValuesU`

```csharp
public static void CoeffsToValuesU(ReadOnlySpan<double> coeffs, ReadOnlySpan<double> stdDev, Span<double> values, Span<double> valuesStd)
public static void CoeffsToValuesU(ReadOnlySpan<float> coeffs, ReadOnlySpan<float> stdDev, Span<float> values, Span<float> valuesStd)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `EvalSeriesU`

```csharp
public static UncertainValue EvalSeriesU(ReadOnlySpan<double> coeffs, ReadOnlySpan<double> stdDev, double x)
public static UncertainValueF32 EvalSeriesU(ReadOnlySpan<float> coeffs, ReadOnlySpan<float> stdDev, float x)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `AmplitudePhase`

```csharp
public static void AmplitudePhase(double re, double reStd, double im, double imStd, Span<double> output)
public static void AmplitudePhase(float re, float reStd, float im, float imStd, Span<float> output)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `FastWorkLen`

```csharp
public static int FastWorkLen(long n)
```

**In plain words:** Tells how long the work span of the fast methods must be for `n` points.

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `FastWorkLenF32`

```csharp
public static int FastWorkLenF32(long n)
```

**In plain words:** Tells how long the work span of the `float` fast methods must be for `n` points.

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `Roots`

```csharp
public static int Roots(Interval interval, ReadOnlySpan<double> coeffs, Span<double> output, Span<double> work)
public static int Roots(IntervalF32 interval, ReadOnlySpan<float> coeffs, Span<float> output, Span<float> work)
```

**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256. `out`: an empty list to fill. It must hold at least d entries, where d is the degree. `work`: a work slice with at least d times d plus 2 times d entries.

**Result:** The number of real roots found. The roots are in the start of `out`, in rising order, in the units of the interval.

**It fails when:** `coeffs` has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, `out` or `work` is too short, or the eigenvalue step does not finish.

### `BarycentricDerivative`

```csharp
public static double BarycentricDerivative(ReadOnlySpan<double> values, double x)
public static float BarycentricDerivative(ReadOnlySpan<float> values, float x)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `BarycentricDerivativeFirst`

```csharp
public static double BarycentricDerivativeFirst(ReadOnlySpan<double> values, double x)
public static float BarycentricDerivativeFirst(ReadOnlySpan<float> values, float x)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesExtrema`

```csharp
public static void SeriesExtrema(Interval interval, ReadOnlySpan<double> coeffs, Span<double> output, Span<double> work)
public static void SeriesExtrema(IntervalF32 interval, ReadOnlySpan<float> coeffs, Span<float> output, Span<float> work)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesQuotient`

```csharp
public static void SeriesQuotient(ReadOnlySpan<double> a, ReadOnlySpan<double> b, Span<double> coeffs, Span<double> work)
public static void SeriesQuotient(ReadOnlySpan<float> a, ReadOnlySpan<float> b, Span<float> coeffs, Span<float> work)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesCompose`

```csharp
public static void SeriesCompose(ReadOnlySpan<double> f, ReadOnlySpan<double> g, Span<double> coeffs, Span<double> work)
public static void SeriesCompose(ReadOnlySpan<float> f, ReadOnlySpan<float> g, Span<float> coeffs, Span<float> work)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesMultiplyX`

```csharp
public static void SeriesMultiplyX(ReadOnlySpan<double> coeffs, Span<double> output)
public static void SeriesMultiplyX(ReadOnlySpan<float> coeffs, Span<float> output)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesFromMonomial`

```csharp
public static void SeriesFromMonomial(ReadOnlySpan<double> a, Span<double> output)
public static void SeriesFromMonomial(ReadOnlySpan<float> a, Span<float> output)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `SeriesToMonomial`

```csharp
public static void SeriesToMonomial(ReadOnlySpan<double> coeffs, Span<double> output, Span<double> work)
public static void SeriesToMonomial(ReadOnlySpan<float> coeffs, Span<float> output, Span<float> work)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `DerivativeAt`

```csharp
public static double DerivativeAt(Interval interval, ReadOnlySpan<double> coeffs, double t)
public static float DerivativeAt(IntervalF32 interval, ReadOnlySpan<float> coeffs, float t)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `DerivativeN`

```csharp
public static void DerivativeN(Interval interval, ReadOnlySpan<double> coeffs, long m, Span<double> output)
public static void DerivativeN(IntervalF32 interval, ReadOnlySpan<float> coeffs, long m, Span<float> output)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `IntegralBetween`

```csharp
public static double IntegralBetween(Interval interval, ReadOnlySpan<double> coeffs, double u, double v)
public static float IntegralBetween(IntervalF32 interval, ReadOnlySpan<float> coeffs, float u, float v)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `ClenshawCurtisWeights`

```csharp
public static void ClenshawCurtisWeights(Span<double> output)
public static void ClenshawCurtisWeights(Span<float> output)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `FejerWeights`

```csharp
public static void FejerWeights(Span<double> output)
public static void FejerWeights(Span<float> output)
```

**In plain words:** See the C page for this function: https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md .

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `FromFn`

```csharp
public static void FromFn(Func<double, double> f, Interval interval, Span<double> coeffs, Span<double> work)
public static void FromFn(Func<float, float> f, IntervalF32 interval, Span<float> coeffs, Span<float> work)
```

**In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.

**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `coeffs`: an empty list to fill. Its length n is the number of terms. Allowed: 1 to 4097. `work`: a work slice with length at least n.

**Result:** The n coefficients of the series, in `coeffs`.

**It fails when:** `coeffs` is empty or longer than 4097, `work` is shorter than n, or `f` returns a number that is not finite.

### `FromFnAdaptive`

```csharp
public static int FromFnAdaptive(Func<double, double> f, Interval interval, double tol, Span<double> coeffs, Span<double> work)
public static int FromFnAdaptive(Func<float, float> f, IntervalF32 interval, float tol, Span<float> coeffs, Span<float> work)
```

**In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.

**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `tol`: the error that you accept, a number above 0 and below 1. `coeffs`: an empty list to fill. Its length must be at least 33. `work`: a work slice. It must hold the largest size that fits in `coeffs`. The sizes are 17, 33, 65, and so on, up to 4097.

**Result:** The number of terms that it kept. The coefficients are in the start of `coeffs`.

**It fails when:** `tol` is not finite or not between 0 and 1, `coeffs` or `work` is too short, `f` returns a number that is not finite, or no size is enough for the tolerance.

### `Version`

```csharp
public static string Version()
```

**In plain words:** Tells the version of the C library.

**Inputs:** The arguments in the signature. A span that a method fills is one that you create.

**Result:** The value, or the filled span.

**It fails when:** The C library rejects an input. A `ChebException` tells the kind.

### `Minimax`, `MinimaxWeighted`, `MinimaxWorkLen`

**In plain words:** `Cheb.Minimax(f, interval, tol, maxIter, coeffs, work)` finds the best polynomial for `f` with the Remez method. `MinimaxWeighted` takes a weight `w`. `MinimaxWorkLen(degree)` gives the length of `work`. The degree is `coeffs.Length - 1`, from 0 to 50.

**Result:** A `MinimaxResult` with the levelled error, the largest error, the number of steps and the status. There are `float` forms. The C# build was not run in the offline session that wrote this page.

**It fails when:** an input is not valid or `work` is too short. An exception in `f` does not cross the C call.

## From F# and Visual Basic

F# calls the same assembly:

```fsharp
open RiceMath.Cheb

let value = Cheb.EvalSeries([| 1.0; 2.0; 3.0 |], 0.5)
printfn "%g" value
```

Output: `0.5`

Visual Basic calls it the same way:

```vb
Imports RiceMath.Cheb

Module Demo
    Sub Main()
        Dim coeffs As Double() = {1.0, 2.0, 3.0}
        Console.WriteLine(Cheb.EvalSeries(coeffs, 0.5))
    End Sub
End Module
```

Output: `0.5`

## Release notes

- First release: a method for every function of the C library that works on numbers, with `double` and `float` forms, one exception class, and the loader.

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues). The C# files are at https://github.com/ricemath/ricemath-cheb/tree/main/csharp .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
