# cheb, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points.

The Java package `com.ricemath.cheb` calls the C library `ricemath_cheb_capi`. It uses the Foreign Function and Memory API of Java 22 or newer. It needs no JNI and no other package.

## Install

Install the package with Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-cheb</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle (Groovy): `implementation 'com.ricemath:ricemath-cheb:0.1.2'`

Gradle (Kotlin): `implementation("com.ricemath:ricemath-cheb:0.1.2")`

If the registry does not have this version, build it from the source:

Run these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-cheb-capi
mkdir -p target/java/classes
javac --release 22 -d target/java/classes java/src/main/java/com/ricemath/cheb/*.java
jar --create --file target/java/ricemath-cheb.jar -C target/java/classes .
```

Put `target/java/ricemath-cheb.jar` on your class path. Name the C library with the system property `ricemath.cheb.lib`, for example `-Dricemath.cheb.lib=target/release/libricemath_cheb_capi.so`. You can set the environment variable `RICEMATH_CHEB_LIB` instead.


Platforms in the jar (`native/<os>-<arch>/`):

- `linux-x86_64`
- `linux-aarch64`
- `macos-x86_64`
- `macos-aarch64`
- `windows-x86_64`

The loader copies the file of your platform to a private temporary folder, loads it, and removes it when the process ends. On any other platform the error names the platform and the property `ricemath.cheb.lib`; set the property to your own build of the C library.

To build the C library and the package from a checkout instead:

```sh
git clone https://github.com/ricemath/ricemath-cheb
cd ricemath-cheb
cargo build --release -p ricemath-cheb-capi
mkdir -p target/java/classes
javac --release 22 -d target/java/classes java/src/main/java/com/ricemath/cheb/*.java
```

- Java version: 22 or newer. Run your program with `--enable-native-access=ALL-UNNAMED`.
- The package finds the C library in this order: the file named by the system property `ricemath.cheb.lib`, the file named by the environment variable `RICEMATH_CHEB_LIB`, a library packed in the jar, then the system library path. When none works, the error message names the property and the file name, for example `libricemath_cheb_capi.so`.
- Example run: `java --enable-native-access=ALL-UNNAMED -Dricemath.cheb.lib=target/release/libricemath_cheb_capi.so -cp target/java/classes:. Example`

## Quick start

This program builds a series for `exp` on the interval from -1 to 1, reads it at 0.5, and finds the area. It then shows an error.

```java

import com.ricemath.cheb.ChebException;
import com.ricemath.cheb.Cheb;
import com.ricemath.cheb.Interval;

public class Example {
    public static void main(String[] args) {
        double[] coeffs = new double[9];
        Cheb.fromFn(Math::exp, Interval.unit(), coeffs, new double[64]);
        System.out.printf("exp(0.5) = %.12f%n", Cheb.evalSeries(coeffs, 0.5));
        System.out.printf("area under exp from -1 to 1 = %.12f%n", Cheb.definiteIntegral(Interval.unit(), coeffs));
        try {
            Cheb.chebyshevPointsFirst(new double[0]);
        } catch (ChebException e) {
            System.out.println("kind: " + e.kind());
            System.out.println("field: " + e.field());
            System.out.println("message: " + e.getMessage());
        }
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

A method throws `ChebException` (an unchecked exception) when the C library rejects the input. The program goes on; catch the exception where you can fix the input. The exception has these parts:

- `kind()` is an `ErrorKind`: `INVALID_INPUT`, `TOO_LARGE`, `LENGTH_MISMATCH`, `SLICE_TOO_SHORT`, `EMPTY_SLICE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `argumentPosition()` is the zero-based position of the argument at fault, when one applies.
- `field()` and `reason()` are the name of the field and a short text of the library.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` give the numbers that the library sets. Each is empty when the library gives none.

A status number of the C library never reaches your code. When a function that you pass to a method throws an exception, the call stops and the same exception comes out of the method.

## Functions

Every method is a `static` method of the class `Cheb`. Each method has a `double` form and a `float` form. An interval is an `Interval` (or an `IntervalF32` for the `float` form). An array that a method fills is a normal Java array that you create: the method writes the result into it. Length limits: 4097 for a series, 256 for a degree or an order. Each call uses its own memory. The methods are safe to call from more than one thread.

Not in Java: these functions of the C header have no Java method yet, or the package does the work for you:

- `rm_cheb_error_kind`: the package decodes the status number itself and gives `ErrorKind`.
- `rm_cheb_error_kind_name`: `ErrorKind.name()` gives the name of a kind.
- `rm_cheb_eval_series_batch`: this batch call is available in Rust, C and Python. A Java wrapper is open work, tracked in `tools/language_gaps/java.txt`.
- `rm_cheb_eval_series_on_batch`: this batch call is available in Rust, C and Python. A Java wrapper is open work, tracked in `tools/language_gaps/java.txt`.
- `rm_cheb_fast_work_len_f32`: `fastWorkLen` gives the same number for the `float` form, so it has no second method.
- `rm_cheb_status_name`: a status number never reaches the caller, so no name of it is needed.

### `fromFnAdaptive`

```java
public static int fromFnAdaptive(DoubleUnaryOperator f, Interval interval, double tol, double[] coeffs, double[] work)
```

```java
public static int fromFnAdaptive(FloatUnaryOperator f, IntervalF32 interval, float tol, float[] coeffs, float[] work)
```

**In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.

**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `tol`: the error that you accept, a number above 0 and below 1. `coeffs`: an empty list to fill. Its length must be at least 33. `work`: a work slice. It must hold the largest size that fits in `coeffs`. The sizes are 17, 33, 65, and so on, up to 4097.

**Result:** The number of terms that it kept. The coefficients are in the start of `coeffs`.

**It fails when:** `tol` is not finite or not between 0 and 1, `coeffs` or `work` is too short, `f` returns a number that is not finite, or no size is enough for the tolerance.

### `seriesAdd`

```java
public static void seriesAdd(double[] a, double[] b, double[] out)
```

```java
public static void seriesAdd(float[] a, float[] b, float[] out)
```

**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.

**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. The lengths may differ. `out`: an empty list to fill. Its length must equal the longer of the two.

**Result:** The sum series, in `out`.

**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has the wrong length.

### `seriesMultiply`

```java
public static void seriesMultiply(double[] a, double[] b, double[] out)
```

```java
public static void seriesMultiply(float[] a, float[] b, float[] out)
```

**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.

**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. `out`: an empty list to fill. Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost.

**Result:** The product series, in `out`. Terms that do not fit in `out` are dropped.

**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has length 0 or above 4097.

### `barycentricEval`

```java
public static double barycentricEval(double[] values, double x)
```

```java
public static float barycentricEval(float[] values, float x)
```

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.

**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.

**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.

### `barycentricEvalFirst`

```java
public static double barycentricEvalFirst(double[] values, double x)
```

```java
public static float barycentricEvalFirst(float[] values, float x)
```

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.

**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.

**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.

### `barycentricWeightsFirst`

```java
public static void barycentricWeightsFirst(double[] out)
```

```java
public static void barycentricWeightsFirst(float[] out)
```

**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** n weights, one for each point.

**It fails when:** `out` has length 0, or length above 4097.

### `barycentricWeightsSecond`

```java
public static void barycentricWeightsSecond(double[] out)
```

```java
public static void barycentricWeightsSecond(float[] out)
```

**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** n weights, one for each point.

**It fails when:** `out` has length 0, or length above 4097.

### `definiteIntegral`

```java
public static double definiteIntegral(Interval interval, double[] coeffs)
```

```java
public static float definiteIntegral(IntervalF32 interval, float[] coeffs)
```

**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite.

**Result:** The area, in the units of the curve times the units of the interval.

**It fails when:** `coeffs` is empty or longer than 4097, or a coefficient is not finite.

### `derivative`

```java
public static void derivative(Interval interval, double[] coeffs, double[] out)
```

```java
public static void derivative(IntervalF32 interval, float[] coeffs, float[] out)
```

**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. It must have the same length as `coeffs`.

**Result:** The coefficients of the slope series, in `out`. The last one is zero.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has a different length.

### `integral`

```java
public static void integral(Interval interval, double[] coeffs, double[] out)
```

```java
public static void integral(IntervalF32 interval, float[] coeffs, float[] out)
```

**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. Its length must be one more than the length of `coeffs`.

**Result:** The coefficients of the area series, in `out`. The area at the left end is zero.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length.

### `evalSeries`

```java
public static double evalSeries(double[] coeffs, double x)
```

```java
public static float evalSeries(float[] coeffs, float x)
```

**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.

**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `x`: the point. It must be finite. The result is accurate for -1 to 1.

**Result:** The value of the series at `x`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `x` is not finite.

### `evalSeriesOn`

```java
public static double evalSeriesOn(Interval interval, double[] coeffs, double t)
```

```java
public static float evalSeriesOn(IntervalF32 interval, float[] coeffs, float t)
```

**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `t`: the point, in the units of the interval. It must be finite. The result is accurate from `a` to `b`.

**Result:** The value of the series at `t`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite.

### `fromFn`

```java
public static void fromFn(DoubleUnaryOperator f, Interval interval, double[] coeffs, double[] work)
```

```java
public static void fromFn(FloatUnaryOperator f, IntervalF32 interval, float[] coeffs, float[] work)
```

**In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.

**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `coeffs`: an empty list to fill. Its length n is the number of terms. Allowed: 1 to 4097. `work`: a work slice with length at least n.

**Result:** The n coefficients of the series, in `coeffs`.

**It fails when:** `coeffs` is empty or longer than 4097, `work` is shorter than n, or `f` returns a number that is not finite.

### `hessenbergEigenvalues`

```java
public static void hessenbergEigenvalues(double[] h, long n, double[] re, double[] im)
```

```java
public static void hessenbergEigenvalues(float[] h, long n, float[] re, float[] im)
```

**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.

**Inputs:** `h`: the table, as n times n numbers, row by row. The function changes it. Numbers on and above the first lower diagonal must be finite. `n`: the size, from 1 to 256. `re`: an empty list of length n for the real parts. `im`: an empty list of length n for the imaginary parts.

**Result:** The eigenvalues, as real parts in `re` and imaginary parts in `im`.

**It fails when:** `n` is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps.

### `chebyshevPointsFirst`

```java
public static void chebyshevPointsFirst(double[] out)
```

```java
public static void chebyshevPointsFirst(float[] out)
```

**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** The points on the unit interval, from -1 up to 1. The ends are not included.

**It fails when:** `out` has length 0, or length above 4097.

### `chebyshevPointsSecond`

```java
public static void chebyshevPointsSecond(double[] out)
```

```java
public static void chebyshevPointsSecond(float[] out)
```

**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.

**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.

**Result:** The points on the unit interval, from -1 up to 1. The ends are included.

**It fails when:** `out` has length 0, or length above 4097.

### `roots`

```java
public static int roots(Interval interval, double[] coeffs, double[] out, double[] work)
```

```java
public static int roots(IntervalF32 interval, float[] coeffs, float[] out, float[] work)
```

**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.

**Inputs:** `interval`: the range of the series. `coeffs`: the series. Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256. `out`: an empty list to fill. It must hold at least d entries, where d is the degree. `work`: a work slice with at least d times d plus 2 times d entries.

**Result:** The number of real roots found. The roots are in the start of `out`, in rising order, in the units of the interval.

**It fails when:** `coeffs` has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, `out` or `work` is too short, or the eigenvalue step does not finish.

### `coeffsToValues`

```java
public static void coeffsToValues(double[] coeffs, double[] values)
```

```java
public static void coeffsToValues(float[] coeffs, float[] values)
```

**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.

**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.

**Result:** The values at the second-kind points, in `values`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.

### `valuesToCoeffsU`

```java
public static void valuesToCoeffsU(double[] values, double[] stdDev, double[] coeffs, double[] coeffsStd)
```

```java
public static void valuesToCoeffsU(float[] values, float[] stdDev, float[] coeffs, float[] coeffsStd)
```

**In plain words:** Does the work of `valuesToCoeffs` for readings that have an uncertainty. It also gives the standard deviation of each number of the series.

**Inputs:** `values`: the readings at the second-kind points. `stdDev`: the standard deviation of each reading, same length. `coeffs` and `coeffsStd`: empty lists to fill, same length as `values`.

**Result:** The series in `coeffs` and its standard deviations in `coeffsStd`.

**It fails when:** An input is empty, too long, or not finite, a standard deviation is negative, or the lengths differ.

### `coeffsToValuesU`

```java
public static void coeffsToValuesU(double[] coeffs, double[] stdDev, double[] values, double[] valuesStd)
```

```java
public static void coeffsToValuesU(float[] coeffs, float[] stdDev, float[] values, float[] valuesStd)
```

**In plain words:** Does the work of `coeffsToValues` for a series that has an uncertainty. It also gives the standard deviation of each reading.

**Inputs:** `coeffs`: the series. `stdDev`: the standard deviation of each number, same length. `values` and `valuesStd`: empty lists to fill, same length as `coeffs`.

**Result:** The readings in `values` and their standard deviations in `valuesStd`.

**It fails when:** An input is empty, too long, or not finite, a standard deviation is negative, or the lengths differ.

### `evalSeriesU`

```java
public static UncertainValue evalSeriesU(double[] coeffs, double[] stdDev, double x)
```

```java
public static UncertainValueF32 evalSeriesU(float[] coeffs, float[] stdDev, float x)
```

**In plain words:** Does the work of `evalSeries` for a series that has an uncertainty. It gives the value and its standard deviation.

**Inputs:** `coeffs`: the series. `stdDev`: the standard deviation of each number, same length. `x`: the point, from -1 to 1.

**Result:** A record with `value()` and `stdDev()`.

**It fails when:** `coeffs` is empty, a number is not finite, a standard deviation is negative, the lengths differ, or `x` is not finite.

### `coeffsToValuesFirst`

```java
public static void coeffsToValuesFirst(double[] coeffs, double[] values)
```

```java
public static void coeffsToValuesFirst(float[] coeffs, float[] values)
```

**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.

**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.

**Result:** The values at the first-kind points, in `values`.

**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.

### `valuesFirstToCoeffs`

```java
public static void valuesFirstToCoeffs(double[] values, double[] coeffs)
```

```java
public static void valuesFirstToCoeffs(float[] values, float[] coeffs)
```

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.

**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.

**Result:** The coefficients of the series, in `coeffs`.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.

### `valuesToCoeffs`

```java
public static void valuesToCoeffs(double[] values, double[] coeffs)
```

```java
public static void valuesToCoeffs(float[] values, float[] coeffs)
```

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.

**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.

**Result:** The coefficients of the series, in `coeffs`.

**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.

### `barycentricDerivative`

```java
public static double barycentricDerivative(double[] values, double x)
```

```java
public static float barycentricDerivative(float[] values, float x)
```

**In plain words:** Calls the C routine {@code rm_cheb_barycentric_derivative}.

### `barycentricDerivativeFirst`

```java
public static double barycentricDerivativeFirst(double[] values, double x)
```

```java
public static float barycentricDerivativeFirst(float[] values, float x)
```

**In plain words:** Calls the C routine {@code rm_cheb_barycentric_derivative_first}.

### `seriesExtrema`

```java
public static void seriesExtrema(Interval interval, double[] coeffs, double[] out, double[] work)
```

```java
public static void seriesExtrema(IntervalF32 interval, float[] coeffs, float[] out, float[] work)
```

**In plain words:** Calls the C routine {@code rm_cheb_series_extrema}.

### `seriesQuotient`

```java
public static void seriesQuotient(double[] a, double[] b, double[] coeffs, double[] work)
```

```java
public static void seriesQuotient(float[] a, float[] b, float[] coeffs, float[] work)
```

**In plain words:** Calls the C routine {@code rm_cheb_series_quotient}.

### `seriesCompose`

```java
public static void seriesCompose(double[] f, double[] g, double[] coeffs, double[] work)
```

```java
public static void seriesCompose(float[] f, float[] g, float[] coeffs, float[] work)
```

**In plain words:** Calls the C routine {@code rm_cheb_series_compose}.

### `seriesMultiplyX`

```java
public static void seriesMultiplyX(double[] coeffs, double[] out)
```

```java
public static void seriesMultiplyX(float[] coeffs, float[] out)
```

**In plain words:** Calls the C routine {@code rm_cheb_series_multiply_x}.

### `seriesFromMonomial`

```java
public static void seriesFromMonomial(double[] a, double[] out)
```

```java
public static void seriesFromMonomial(float[] a, float[] out)
```

**In plain words:** Calls the C routine {@code rm_cheb_series_from_monomial}.

### `seriesToMonomial`

```java
public static void seriesToMonomial(double[] coeffs, double[] out, double[] work)
```

```java
public static void seriesToMonomial(float[] coeffs, float[] out, float[] work)
```

**In plain words:** Calls the C routine {@code rm_cheb_series_to_monomial}.

### `derivativeAt`

```java
public static double derivativeAt(Interval interval, double[] coeffs, double t)
```

```java
public static float derivativeAt(IntervalF32 interval, float[] coeffs, float t)
```

**In plain words:** Calls the C routine {@code rm_cheb_derivative_at}.

### `derivativeN`

```java
public static void derivativeN(Interval interval, double[] coeffs, long m, double[] out)
```

```java
public static void derivativeN(IntervalF32 interval, float[] coeffs, long m, float[] out)
```

**In plain words:** Calls the C routine {@code rm_cheb_derivative_n}.

### `integralBetween`

```java
public static double integralBetween(Interval interval, double[] coeffs, double u, double v)
```

```java
public static float integralBetween(IntervalF32 interval, float[] coeffs, float u, float v)
```

**In plain words:** Calls the C routine {@code rm_cheb_integral_between}.

### `clenshawCurtisWeights`

```java
public static void clenshawCurtisWeights(double[] out)
```

```java
public static void clenshawCurtisWeights(float[] out)
```

**In plain words:** Calls the C routine {@code rm_cheb_clenshaw_curtis_weights}.

### `fejerWeights`

```java
public static void fejerWeights(double[] out)
```

```java
public static void fejerWeights(float[] out)
```

**In plain words:** Calls the C routine {@code rm_cheb_fejer_weights}.

### `minimax`, `minimaxWeighted`, `minimaxWorkLen`

**In plain words:** `minimax(f, interval, tol, maxIter, coeffs, work)` finds the best polynomial for `f` with the Remez method. `minimaxWeighted` takes a weight `w` for a relative error. `minimaxWorkLen(degree)` gives the length of `work`. The degree is `coeffs.length - 1`, from 0 to 50.

**Result:** A `MinimaxResult` with the levelled error, the largest error, the number of steps and the status. The coefficients are in `coeffs`. There are `float` forms with `MinimaxResultF32`.

**It fails when:** an input is not valid or `work` is too short. An exception in `f` is kept, the C call gets NaN, and the same exception is thrown after the call.

### `valuesToCoeffsFast`

```java
public static void valuesToCoeffsFast(double[] values, double[] coeffs, double[] work)
```

```java
public static void valuesToCoeffsFast(float[] values, float[] coeffs, float[] work)
```

**In plain words:** Turns n readings of a function into the n numbers of its series, with a fast cosine transform. It does the work of `valuesToCoeffs`. Use it for long arrays.

**Inputs:** `values`: the input, 1 to 16777216 finite numbers, in the units of your curve. `coeffs`: the array to fill, with the same length. `work`: a work array with at least `fastWorkLen(n)` numbers, where n is the length of the input (76 for n = 3).

**Result:** The result is in `coeffs`.

**It fails when:** the input is empty or longer than 16777216, a value is not finite, the output has a different length, or `work` is too short. Java throws `ChebException`.

**Example, real output:**

```java
double[] coeffs = new double[3];
Cheb.valuesToCoeffsFast(new double[] {1, 0, 1}, coeffs, new double[Cheb.fastWorkLen(3)]);
System.out.println(java.util.Arrays.toString(coeffs));
```

```text
[0.5, -0.0, 0.5]
```

### `valuesFirstToCoeffsFast`

```java
public static void valuesFirstToCoeffsFast(double[] values, double[] coeffs, double[] work)
```

```java
public static void valuesFirstToCoeffsFast(float[] values, float[] coeffs, float[] work)
```

**In plain words:** Turns n readings at the first-kind points into the n numbers of a series, with a fast cosine transform. It does the work of `valuesFirstToCoeffs`.

**Inputs:** `values`: the input, 1 to 16777216 finite numbers, in the units of your curve. `coeffs`: the array to fill, with the same length. `work`: a work array with at least `fastWorkLen(n)` numbers, where n is the length of the input (76 for n = 3).

**Result:** The result is in `coeffs`.

**It fails when:** the input is empty or longer than 16777216, a value is not finite, the output has a different length, or `work` is too short. Java throws `ChebException`.

**Example, real output:**

```java
double[] coeffs = new double[3];
Cheb.valuesFirstToCoeffsFast(new double[] {1, 0, 1}, coeffs, new double[Cheb.fastWorkLen(3)]);
System.out.printf("%.6f %.6f %.6f%n", coeffs[0], coeffs[1], coeffs[2]);
```

```text
0.666667 -0.000000 0.666667
```

### `coeffsToValuesFast`

```java
public static void coeffsToValuesFast(double[] coeffs, double[] values, double[] work)
```

```java
public static void coeffsToValuesFast(float[] coeffs, float[] values, float[] work)
```

**In plain words:** Turns the numbers of a series back into readings at the second-kind points, with a fast cosine transform. It does the work of `coeffsToValues`.

**Inputs:** `coeffs`: the input, 1 to 16777216 finite numbers, in the units of your curve. `values`: the array to fill, with the same length. `work`: a work array with at least `fastWorkLen(n)` numbers, where n is the length of the input (76 for n = 3).

**Result:** The result is in `values`.

**It fails when:** the input is empty or longer than 16777216, a value is not finite, the output has a different length, or `work` is too short. Java throws `ChebException`.

**Example, real output:**

```java
double[] values = new double[3];
Cheb.coeffsToValuesFast(new double[] {0.5, 0, 0.5}, values, new double[Cheb.fastWorkLen(3)]);
System.out.println(java.util.Arrays.toString(values));
```

```text
[1.0, 0.0, 1.0]
```

### `coeffsToValuesFirstFast`

```java
public static void coeffsToValuesFirstFast(double[] coeffs, double[] values, double[] work)
```

```java
public static void coeffsToValuesFirstFast(float[] coeffs, float[] values, float[] work)
```

**In plain words:** Turns the numbers of a series back into readings at the first-kind points, with a fast cosine transform. It does the work of `coeffsToValuesFirst`.

**Inputs:** `coeffs`: the input, 1 to 16777216 finite numbers, in the units of your curve. `values`: the array to fill, with the same length. `work`: a work array with at least `fastWorkLen(n)` numbers, where n is the length of the input (76 for n = 3).

**Result:** The result is in `values`.

**It fails when:** the input is empty or longer than 16777216, a value is not finite, the output has a different length, or `work` is too short. Java throws `ChebException`.

**Example, real output:**

```java
double[] values = new double[3];
Cheb.coeffsToValuesFirstFast(new double[] {0.5, 0, 0.5}, values, new double[Cheb.fastWorkLen(3)]);
System.out.printf("%.6f %.6f %.6f%n", values[0], values[1], values[2]);
```

```text
0.750000 0.000000 0.750000
```

### `fastWorkLen`

```java
public static int fastWorkLen(long n)
```

```java
public static int fastWorkLen(long n)
```

**In plain words:** Tells you how long the work array of the fast transforms must be. The `float` form uses the same method.

**Inputs:** `n`: the length of the input, 1 to 16777216.

**Result:** The number of work values, as an `int`.

**It fails when:** `n` is 0 or above 16777216. Java throws `ChebException`.

**Example, real output:**

```java
System.out.println(Cheb.fastWorkLen(3));
```

```text
76
```

### `amplitudePhase`

```java
public static AmplitudePhase amplitudePhase(double re, double reStd, double im, double imStd)
```

```java
public static AmplitudePhaseF32 amplitudePhase(float re, float reStd, float im, float imStd)
```

**In plain words:** Turns a real part and an imaginary part, each with a standard deviation, into the size and the angle of the complex number, with their standard deviations. Use it when you read a wave and want its amplitude and phase.

**Inputs:** `re` and `im`: the parts, finite, in the unit of your data. `reStd` and `imStd`: their standard deviations, finite and zero or more. Write the numbers with a decimal point (`3.0`) so that Java picks the `double` form.

**Result:** An `AmplitudePhase` record: `amplitude` (unit of the data), `amplitudeStd`, `phase` (radians, from -pi to pi) and `phaseStd`. The `float` form gives an `AmplitudePhaseF32`.

**It fails when:** a part is not finite, a standard deviation is negative, or the amplitude is not larger than its noise. Java throws `ChebException`.

**Example, real output:**

```java
AmplitudePhase r = Cheb.amplitudePhase(3.0, 0.0, 4.0, 0.0);
System.out.printf("%.6f %.6f%n", r.amplitude(), r.phase());
```

```text
5.000000 0.927295
```

## Number types

- The `double` form uses `double[]` and `Interval`. The `float` form uses `float[]` and `IntervalF32`.
- Counts and orders are `long` in the argument list. A count that a method gives back is an `int`.
- A method with `float` input rounds in `float`.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.d/_frame.md).

- **Not released yet.** The Java package in `java/` has a method for every function of the C library, except the ones listed above. New: `valuesToCoeffsFast`, `valuesFirstToCoeffsFast`, `coeffsToValuesFast`, `coeffsToValuesFirstFast`, `fastWorkLen` and `amplitudePhase`. Build it from a checkout, as the Install section shows.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues). The Java files are at https://github.com/ricemath/ricemath-cheb/tree/main/java .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

- `rm_cheb_barycentric_eval_ratio`: the forms of this language come with its own task.
- `rm_cheb_barycentric_eval_i64`: the forms of this language come with its own task.
- `rm_cheb_barycentric_eval_first_ratio`: the forms of this language come with its own task.
- `rm_cheb_barycentric_eval_first_i64`: the forms of this language come with its own task.
- `rm_cheb_barycentric_derivative_ratio`: the forms of this language come with its own task.
- `rm_cheb_barycentric_derivative_i64`: the forms of this language come with its own task.
- `rm_cheb_barycentric_derivative_first_ratio`: the forms of this language come with its own task.
- `rm_cheb_barycentric_derivative_first_i64`: the forms of this language come with its own task.
- `rm_cheb_definite_integral_ratio`: the forms of this language come with its own task.
- `rm_cheb_definite_integral_i64`: the forms of this language come with its own task.
- `rm_cheb_derivative_at_ratio`: the forms of this language come with its own task.
- `rm_cheb_derivative_at_i64`: the forms of this language come with its own task.
- `rm_cheb_integral_between_ratio`: the forms of this language come with its own task.
- `rm_cheb_integral_between_i64`: the forms of this language come with its own task.
- `rm_cheb_eval_series_ratio`: the forms of this language come with its own task.
- `rm_cheb_eval_series_i64`: the forms of this language come with its own task.
- `rm_cheb_eval_series_on_ratio`: the forms of this language come with its own task.
- `rm_cheb_eval_series_on_i64`: the forms of this language come with its own task.
- `rm_cheb_amplitude_phase_ratio`: the forms of this language come with its own task.
- `rm_cheb_amplitude_phase_i64`: the forms of this language come with its own task.
