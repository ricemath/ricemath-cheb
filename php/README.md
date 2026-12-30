# cheb, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it is zero, and find its slope and its area.

The PHP package `ricemath/cheb` calls the C library `ricemath_cheb_capi` with the FFI extension of PHP. It needs PHP 8.2 or newer, the extension `ffi`, and no other package. Its namespace is `RiceMath\Cheb`. All functions are `static` methods of the class `Cheb`.

## Install

1. Copy the `php/` folder of this repository into your project, for example to `libs/cheb`.
2. Build the C library with cargo:

   ```sh
   git clone https://github.com/ricemath/ricemath-cheb
   cd ricemath-cheb
   cargo build --release -p ricemath-cheb-capi
   ```

   The file is `target/release/libricemath_cheb_capi.so` (`.dylib` on macOS, `ricemath_cheb_capi.dll` on Windows).
3. Tell Composer where the package is. Add a path repository to the `composer.json` of your project, then ask for the package:

   ```json
   {
       "repositories": [{"type": "path", "url": "libs/cheb"}],
       "require": {"ricemath/cheb": "*"}
   }
   ```

   Run `composer update`. Without Composer, use `require 'libs/cheb/src/autoload.php';` instead.
4. Put the built library where the package finds it. The package looks in this order: the file named by the environment variable `RICEMATH_CHEB_LIB`, then the folder `php/lib/` of the package, then the system search of your operating system. When none of them works, the exception `ChebException` (kind `Load`) lists each place that it tried.

### ffi.enable, and a web server

The command line allows FFI by default. A web server does not: its default is `ffi.enable=preload`, which allows FFI only in a script that PHP preloads. This package declares the C functions when your code first calls it, so that default does not work. Use one of these:

- Set `ffi.enable=1` in `php.ini` (or in the pool file of PHP-FPM) for the sites that may use the package. Do this only for code that you trust: FFI code can read and write any memory of the process.
- For a single run on the command line, use `php -d ffi.enable=1 your-script.php`.

You can also list the files of `php/src/` in `opcache.preload` to make a request start faster. Preloading the files does not change the rule for `ffi.enable`. In a web server, set `RICEMATH_CHEB_LIB` in the environment of the pool, or copy the library to `php/lib/`.

## Quick start

Save this program as `example.php`. Run it with `php -d ffi.enable=1 example.php`. It builds a series for `exp(t)` on the interval from -1 to 1, reads it at 0.5, finds the area under it, uses a value with a standard deviation, and shows an error.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Cheb\Cheb;
use RiceMath\Cheb\ChebException;
use RiceMath\Cheb\Interval;

$interval = new Interval(-1.0, 1.0);
$coeffs = Cheb::fromFn(fn (float $t): float => exp($t), $interval, 20);
printf("exp(0.5) = %.12f\n", Cheb::evalSeriesOn($interval, $coeffs, 0.5));
printf("area under exp from -1 to 1 = %.12f\n", Cheb::definiteIntegral($interval, $coeffs));

$u = Cheb::evalSeriesU([1.0, 0.5], [0.1, 0.2], 0.5);
printf("value %.4f, standard deviation %.4f\n", $u->value, $u->stdDev);

try {
    Cheb::chebyshevPointsFirst(0);
} catch (ChebException $e) {
    echo 'kind: ', $e->kind->name, "\n";
    echo 'field: ', $e->field, "\n";
    echo 'message: ', $e->getMessage(), "\n";
}
```

Output:

```text
exp(0.5) = 1.648721270700
area under exp from -1 to 1 = 2.350402387288
value 1.2500, standard deviation 0.1414
kind: EmptySlice
field: out
message: EmptySlice at out (argument 0)
```

## Errors

A function throws `RiceMath\Cheb\ChebException` when the C library rejects an input. The program goes on: catch the exception where you can fix the input. The exception has these parts:

- `kind` is a case of the enum `ErrorKind`: `InvalidInput`, `TooLarge`, `LengthMismatch`, `SliceTooShort`, `EmptySlice`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`. The case `Load` means that the C library did not load.
- `argumentPosition` is the zero-based position of the argument at fault, or `null` when none applies. It counts the output arrays too, so it can differ from the position in your call.
- `field` and `reason` are the name of the field and a short text of the library.
- `expected`, `found`, `index`, `expectedValue` and `foundValue` give the numbers that the library sets. Each is `null` when the library gives none.

When a PHP function that you pass to `fromFn`, `fromFnAdaptive`, `minimax` or `minimaxWeighted` throws an exception, the call stops and the same exception comes out of the method.

## A result with a standard deviation

The functions `valuesToCoeffsU`, `coeffsToValuesU`, `evalSeriesU` and `amplitudePhase` take the standard deviation of each input number and give the standard deviation of each result number.

- `evalSeriesU` gives an `Uncertain` object with `value` and `stdDev`, both in the unit of the curve.
- `valuesToCoeffsU` and `coeffsToValuesU` give an `UncertainSeries` object with the lists `values` and `stdDev`. The list `stdDev` has the same length as the list `values`.
- `amplitudePhase` gives an `AmplitudePhase` object: `amplitude`, `amplitudeStd`, `phase` (radians) and `phaseStd`.

Note: the library treats the errors of the input numbers as independent of each other. It adds the squares of the contributions. A deviation must be finite and zero or more. In the example above, `0.1` and `0.2` give `0.1414`, the square root of `0.1 * 0.1 * 1 + 0.2 * 0.2 * 0.25`. When you know that your errors depend on each other, this number is not a good estimate.

## Functions

Every function is a `static` method of the class `Cheb`. A PHP array of numbers is a list of readings or coefficients. An interval is an `Interval` object (`new Interval(-1.0, 1.0)`). A method gives its result back as a PHP value: you do not make an array to fill. Each function has a `double` form and a `float` form. The `float` form has the suffix `F32`, for example `evalSeriesF32`. It rounds in `float`, and gives a PHP `float`. Length limits: 4097 for a series, 256 for a degree or an order. The library keeps no state, so each call is independent. `Cheb::version()` gives the version text of the library.

This library has no `bulk` or `batch` call. Every function below takes one series or one point.

Not in PHP: these functions of the C header have no PHP method, because the package does the work for you. The file `php/not-in-this-package.tsv` lists them.

- `rm_cheb_error_kind`: the package decodes the status number itself and gives `ErrorKind`.
- `rm_cheb_error_kind_name`: the name of the case of `ErrorKind` is the name of the kind.
- `rm_cheb_status_name`: `MinimaxResult` carries `statusName`.

The table has one line for each function. The `float` form shares the line.

<!-- functions-table:begin -->
| Function | Inputs | Result |
| --- | --- | --- |
| `version` | none | The version text of the C library (text). |
| `chebyshevPointsFirst` and `chebyshevPointsFirstF32` | `n`: how many points, 1 to 4097 (no unit). | List of n points in [-1, 1] (no unit). |
| `chebyshevPointsSecond` and `chebyshevPointsSecondF32` | `n`: how many points, 1 to 4097 (no unit). | List of n points in [-1, 1] (no unit). |
| `evalSeries` and `evalSeriesF32` | `coeffs`: the series, 1 to 4097 numbers (unit of the curve). `x`: the point (no unit). | One number (unit of the curve). |
| `evalSeriesOn` and `evalSeriesOnF32` | `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve). `t`: the point (unit of the x axis). | One number (unit of the curve). |
| `valuesToCoeffs` and `valuesToCoeffsF32` | `values`: 1 to 4097 readings (unit of the curve). | List of coefficients, same length (unit of the curve). |
| `coeffsToValues` and `coeffsToValuesF32` | `coeffs`: the series, 1 to 4097 numbers (unit of the curve). | List of values, same length (unit of the curve). |
| `valuesFirstToCoeffs` and `valuesFirstToCoeffsF32` | `values`: 1 to 4097 readings (unit of the curve). | List of coefficients, same length (unit of the curve). |
| `coeffsToValuesFirst` and `coeffsToValuesFirstF32` | `coeffs`: the series (unit of the curve). | List of values, same length (unit of the curve). |
| `barycentricWeightsFirst` and `barycentricWeightsFirstF32` | `n`: how many weights, 1 to 4097 (no unit). | List of n weights (no unit). |
| `barycentricWeightsSecond` and `barycentricWeightsSecondF32` | `n`: how many weights, 1 to 4097 (no unit). | List of n weights (no unit). |
| `barycentricEval` and `barycentricEvalF32` | `values`: readings (unit of the curve). `x`: the point from -1 to 1 (no unit). | One number (unit of the curve). |
| `barycentricEvalFirst` and `barycentricEvalFirstF32` | `values`: readings (unit of the curve). `x`: the point from -1 to 1 (no unit). | One number (unit of the curve). |
| `derivative` and `derivativeF32` | `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve). | List of coefficients, same length (unit of the curve per unit of the x axis). |
| `integral` and `integralF32` | `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve). | List of coefficients, one more than the input (unit of the curve times unit of the x axis). |
| `definiteIntegral` and `definiteIntegralF32` | `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve). | One number (unit of the curve times unit of the x axis). |
| `seriesAdd` and `seriesAddF32` | `a`, `b`: series (unit of the curve). | List of coefficients, as long as the longer input (unit of the curve). |
| `seriesMultiply` and `seriesMultiplyF32` | `a`, `b`: series on the same interval (unit of the curve). | List of coefficients (unit of a times unit of b). |
| `hessenbergEigenvalues` and `hessenbergEigenvaluesF32` | `h`: n times n numbers, row by row. `n`: the order, 1 to 256. | `Eigenvalues` with the real parts `re` and the imaginary parts `im` (unit of the matrix). |
| `valuesToCoeffsFast` and `valuesToCoeffsFastF32` | `values`: readings (unit of the curve). | List of coefficients, same length (unit of the curve). |
| `valuesFirstToCoeffsFast` and `valuesFirstToCoeffsFastF32` | `values`: readings (unit of the curve). | List of coefficients, same length (unit of the curve). |
| `coeffsToValuesFast` and `coeffsToValuesFastF32` | `coeffs`: the series (unit of the curve). | List of values, same length (unit of the curve). |
| `coeffsToValuesFirstFast` and `coeffsToValuesFirstFastF32` | `coeffs`: the series (unit of the curve). | List of values, same length (unit of the curve). |
| `valuesToCoeffsU` and `valuesToCoeffsUF32` | `values`: readings (unit of the curve). `stdDev`: one standard deviation for each reading (same unit). | `UncertainSeries` with `values` and `stdDev` of the coefficients (unit of the curve). |
| `coeffsToValuesU` and `coeffsToValuesUF32` | `coeffs`: the series (unit of the curve). `stdDev`: one standard deviation for each coefficient (same unit). | `UncertainSeries` with `values` and `stdDev` (unit of the curve). |
| `evalSeriesU` and `evalSeriesUF32` | `coeffs`: the series (unit of the curve). `stdDev`: one standard deviation for each coefficient (same unit). `x`: the point (no unit). | `Uncertain` with `value` and `stdDev` (unit of the curve). |
| `amplitudePhase` and `amplitudePhaseF32` | `re`, `im`: the parts (unit of your data). `reStd`, `imStd`: their standard deviations, zero or more (same unit). | `AmplitudePhase` with `amplitude` (unit of your data), `amplitudeStd`, `phase` (radians) and `phaseStd` (radians). |
| `fastWorkLen` and `fastWorkLenF32` | `n`: the number of values (no unit). | One whole number (count of numbers). |
| `roots` and `rootsF32` | `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve). | List of the roots inside the interval (unit of the x axis). |
| `barycentricDerivative` and `barycentricDerivativeF32` | `values`: readings (unit of the curve). `x`: the point from -1 to 1 (no unit). | One number (unit of the curve, per unit of the unit coordinate). |
| `barycentricDerivativeFirst` and `barycentricDerivativeFirstF32` | `values`: readings (unit of the curve). `x`: the point from -1 to 1 (no unit). | One number (unit of the curve, per unit of the unit coordinate). |
| `seriesExtrema` and `seriesExtremaF32` | `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve). | `Extrema` with `minLocation`, `maxLocation` (unit of the x axis) and `minValue`, `maxValue` (unit of the curve). |
| `seriesQuotient` and `seriesQuotientF32` | `a`, `b`: series (unit of the curve). The result length is the longer of the two. | List of coefficients (unit of a per unit of b). |
| `seriesCompose` and `seriesComposeF32` | `f`, `g`: series. The values of g are in [-1, 1]. | List of coefficients (unit of f). |
| `seriesMultiplyX` and `seriesMultiplyXF32` | `coeffs`: the series (unit of the curve). | List of coefficients, one more than the input (unit of the curve). |
| `seriesFromMonomial` and `seriesFromMonomialF32` | `a`: coefficients of 1, x, x squared and so on (unit of the curve). | List of coefficients, same length (unit of the curve). |
| `seriesToMonomial` and `seriesToMonomialF32` | `coeffs`: the series (unit of the curve). | List of coefficients, same length (unit of the curve). |
| `derivativeAt` and `derivativeAtF32` | `interval`: the range (unit of the x axis). `coeffs`: the series. `t`: the point (unit of the x axis). | One number (unit of the curve per unit of the x axis). |
| `derivativeN` and `derivativeNF32` | `interval`: the range (unit of the x axis). `coeffs`: the series. `m`: the order, 0 or more. | List of coefficients, same length (unit of the curve per unit of the x axis, m times). |
| `integralBetween` and `integralBetweenF32` | `interval`: the range. `coeffs`: the series. `u`, `v`: the two points (unit of the x axis). | One number (unit of the curve times unit of the x axis). |
| `clenshawCurtisWeights` and `clenshawCurtisWeightsF32` | `n`: how many weights, 1 to 4097 (no unit). | List of n weights (no unit). |
| `fejerWeights` and `fejerWeightsF32` | `n`: how many weights, 1 to 4097 (no unit). | List of n weights (no unit). |
| `fromFn` and `fromFnF32` | `f`: your function; it must return a finite number. `interval`: the range (unit of the x axis). `n`: the number of terms, 1 to 4097. | List of n coefficients (unit of the value of f). |
| `fromFnAdaptive` and `fromFnAdaptiveF32` | `f`: your function. `interval`: the range (unit of the x axis). `tol`: the error that you accept, above 0 and below 1. `capacity`: the most terms to try, at least 33 (default 129). | List of coefficients, as long as the terms that it kept (unit of the value of f). |
| `minimaxWorkLen` | `degree`: 0 to 50 (no unit). | One whole number (count of numbers). |
| `minimax` and `minimaxF32` | `f`: your function. `interval`: the range. `tol`: stop when the largest error is this near the levelled error, above 0. `maxIter`: the most steps, 1 or more. `degree`: 0 to 50. | `MinimaxResult` with `coefficients`, `levelledError`, `maxError` (unit of the value of f), `iterations` and `status`. |
| `minimaxWeighted` and `minimaxWeightedF32` | `f`: your function. `w`: the weight; it must be finite and above 0. The other inputs are those of `minimax`. | `MinimaxResult`, as for `minimax` (errors weighted by w). |
<!-- functions-table:end -->

<!-- functions-sections:begin -->

### `chebyshevPointsFirst`

```php
Cheb::chebyshevPointsFirst(int $n): array
```

**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.

**Inputs:** `n`: how many points, 1 to 4097 (no unit).

**Result:** List of n points in [-1, 1] (no unit).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `chebyshevPointsSecond`

```php
Cheb::chebyshevPointsSecond(int $n): array
```

**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.

**Inputs:** `n`: how many points, 1 to 4097 (no unit).

**Result:** List of n points in [-1, 1] (no unit).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `evalSeries`

```php
Cheb::evalSeries(array $coeffs, float $x): float
```

**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.

**Inputs:** `coeffs`: the series, 1 to 4097 numbers (unit of the curve). `x`: the point (no unit).

**Result:** One number (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `evalSeriesOn`

```php
Cheb::evalSeriesOn(Interval $interval, array $coeffs, float $t): float
```

**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.

**Inputs:** `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve). `t`: the point (unit of the x axis).

**Result:** One number (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `valuesToCoeffs`

```php
Cheb::valuesToCoeffs(array $values): array
```

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.

**Inputs:** `values`: 1 to 4097 readings (unit of the curve).

**Result:** List of coefficients, same length (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `coeffsToValues`

```php
Cheb::coeffsToValues(array $coeffs): array
```

**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.

**Inputs:** `coeffs`: the series, 1 to 4097 numbers (unit of the curve).

**Result:** List of values, same length (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `valuesFirstToCoeffs`

```php
Cheb::valuesFirstToCoeffs(array $values): array
```

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.

**Inputs:** `values`: 1 to 4097 readings (unit of the curve).

**Result:** List of coefficients, same length (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `coeffsToValuesFirst`

```php
Cheb::coeffsToValuesFirst(array $coeffs): array
```

**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.

**Inputs:** `coeffs`: the series (unit of the curve).

**Result:** List of values, same length (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `barycentricWeightsFirst`

```php
Cheb::barycentricWeightsFirst(int $n): array
```

**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.

**Inputs:** `n`: how many weights, 1 to 4097 (no unit).

**Result:** List of n weights (no unit).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `barycentricWeightsSecond`

```php
Cheb::barycentricWeightsSecond(int $n): array
```

**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.

**Inputs:** `n`: how many weights, 1 to 4097 (no unit).

**Result:** List of n weights (no unit).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `barycentricEval`

```php
Cheb::barycentricEval(array $values, float $x): float
```

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.

**Inputs:** `values`: readings (unit of the curve). `x`: the point from -1 to 1 (no unit).

**Result:** One number (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `barycentricEvalFirst`

```php
Cheb::barycentricEvalFirst(array $values, float $x): float
```

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.

**Inputs:** `values`: readings (unit of the curve). `x`: the point from -1 to 1 (no unit).

**Result:** One number (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `derivative`

```php
Cheb::derivative(Interval $interval, array $coeffs): array
```

**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.

**Inputs:** `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve).

**Result:** List of coefficients, same length (unit of the curve per unit of the x axis).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `integral`

```php
Cheb::integral(Interval $interval, array $coeffs): array
```

**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.

**Inputs:** `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve).

**Result:** List of coefficients, one more than the input (unit of the curve times unit of the x axis).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `definiteIntegral`

```php
Cheb::definiteIntegral(Interval $interval, array $coeffs): float
```

**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.

**Inputs:** `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve).

**Result:** One number (unit of the curve times unit of the x axis).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `seriesAdd`

```php
Cheb::seriesAdd(array $a, array $b): array
```

**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.

**Inputs:** `a`, `b`: series (unit of the curve).

**Result:** List of coefficients, as long as the longer input (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `seriesMultiply`

```php
Cheb::seriesMultiply(array $a, array $b): array
```

**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.

**Inputs:** `a`, `b`: series on the same interval (unit of the curve).

**Result:** List of coefficients (unit of a times unit of b).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `hessenbergEigenvalues`

```php
Cheb::hessenbergEigenvalues(array $h, int $n): Eigenvalues
```

**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.

**Inputs:** `h`: n times n numbers, row by row. `n`: the order, 1 to 256.

**Result:** `Eigenvalues` with the real parts `re` and the imaginary parts `im` (unit of the matrix).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `valuesToCoeffsFast`

```php
Cheb::valuesToCoeffsFast(array $values): array
```

**In plain words:** Turns readings into the numbers of a series with a fast cosine transform. Use it for long lists.

**Inputs:** `values`: readings (unit of the curve).

**Result:** List of coefficients, same length (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `valuesFirstToCoeffsFast`

```php
Cheb::valuesFirstToCoeffsFast(array $values): array
```

**In plain words:** Turns readings at the points of the first kind into the numbers of a series, with a fast transform.

**Inputs:** `values`: readings (unit of the curve).

**Result:** List of coefficients, same length (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `coeffsToValuesFast`

```php
Cheb::coeffsToValuesFast(array $coeffs): array
```

**In plain words:** Turns the numbers of a series into readings, with a fast transform.

**Inputs:** `coeffs`: the series (unit of the curve).

**Result:** List of values, same length (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `coeffsToValuesFirstFast`

```php
Cheb::coeffsToValuesFirstFast(array $coeffs): array
```

**In plain words:** Turns the numbers of a series into readings at the points of the first kind, with a fast transform.

**Inputs:** `coeffs`: the series (unit of the curve).

**Result:** List of values, same length (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `valuesToCoeffsU`

```php
Cheb::valuesToCoeffsU(array $values, array $stdDev): UncertainSeries
```

**In plain words:** Does the work of `valuesToCoeffs` and carries the standard deviation of each reading to the result.

**Inputs:** `values`: readings (unit of the curve). `stdDev`: one standard deviation for each reading (same unit).

**Result:** `UncertainSeries` with `values` and `stdDev` of the coefficients (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `coeffsToValuesU`

```php
Cheb::coeffsToValuesU(array $coeffs, array $stdDev): UncertainSeries
```

**In plain words:** Does the work of `coeffsToValues` and carries the standard deviation of each coefficient to the result.

**Inputs:** `coeffs`: the series (unit of the curve). `stdDev`: one standard deviation for each coefficient (same unit).

**Result:** `UncertainSeries` with `values` and `stdDev` (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `evalSeriesU`

```php
Cheb::evalSeriesU(array $coeffs, array $stdDev, float $x): Uncertain
```

**In plain words:** Does the work of `evalSeries` and carries the standard deviation of each coefficient to the result.

**Inputs:** `coeffs`: the series (unit of the curve). `stdDev`: one standard deviation for each coefficient (same unit). `x`: the point (no unit).

**Result:** `Uncertain` with `value` and `stdDev` (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `amplitudePhase`

```php
Cheb::amplitudePhase(float $re, float $reStd, float $im, float $imStd): AmplitudePhase
```

**In plain words:** Turns a real part and an imaginary part, each with a standard deviation, into the size and the angle of the complex number.

**Inputs:** `re`, `im`: the parts (unit of your data). `reStd`, `imStd`: their standard deviations, zero or more (same unit).

**Result:** `AmplitudePhase` with `amplitude` (unit of your data), `amplitudeStd`, `phase` (radians) and `phaseStd` (radians).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `fastWorkLen`

```php
Cheb::fastWorkLen(int $n): int
```

**In plain words:** Gives the length of the work area that the fast transforms need for n values.

**Inputs:** `n`: the number of values (no unit).

**Result:** One whole number (count of numbers).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `roots`

```php
Cheb::roots(Interval $interval, array $coeffs): array
```

**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.

**Inputs:** `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve).

**Result:** List of the roots inside the interval (unit of the x axis).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `barycentricDerivative`

```php
Cheb::barycentricDerivative(array $values, float $x): float
```

**In plain words:** Reads the slope of the curve at one point x, from readings at the points of the second kind.

**Inputs:** `values`: readings (unit of the curve). `x`: the point from -1 to 1 (no unit).

**Result:** One number (unit of the curve, per unit of the unit coordinate).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `barycentricDerivativeFirst`

```php
Cheb::barycentricDerivativeFirst(array $values, float $x): float
```

**In plain words:** Reads the slope of the curve at one point x, from readings at the points of the first kind.

**Inputs:** `values`: readings (unit of the curve). `x`: the point from -1 to 1 (no unit).

**Result:** One number (unit of the curve, per unit of the unit coordinate).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `seriesExtrema`

```php
Cheb::seriesExtrema(Interval $interval, array $coeffs): Extrema
```

**In plain words:** Finds the smallest and the largest value of a curve on its interval, and where they are.

**Inputs:** `interval`: the range (unit of the x axis). `coeffs`: the series (unit of the curve).

**Result:** `Extrema` with `minLocation`, `maxLocation` (unit of the x axis) and `minValue`, `maxValue` (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `seriesQuotient`

```php
Cheb::seriesQuotient(array $a, array $b): array
```

**In plain words:** Divides one series by another. The second series must not be zero at the sample points.

**Inputs:** `a`, `b`: series (unit of the curve). The result length is the longer of the two.

**Result:** List of coefficients (unit of a per unit of b).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `seriesCompose`

```php
Cheb::seriesCompose(array $f, array $g): array
```

**In plain words:** Puts one series into another: f of g. The series g must stay between -1 and 1.

**Inputs:** `f`, `g`: series. The values of g are in [-1, 1].

**Result:** List of coefficients (unit of f).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `seriesMultiplyX`

```php
Cheb::seriesMultiplyX(array $coeffs): array
```

**In plain words:** Multiplies a series by the variable x.

**Inputs:** `coeffs`: the series (unit of the curve).

**Result:** List of coefficients, one more than the input (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `seriesFromMonomial`

```php
Cheb::seriesFromMonomial(array $a): array
```

**In plain words:** Turns the numbers of a plain polynomial (powers of x) into a Chebyshev series.

**Inputs:** `a`: coefficients of 1, x, x squared and so on (unit of the curve).

**Result:** List of coefficients, same length (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `seriesToMonomial`

```php
Cheb::seriesToMonomial(array $coeffs): array
```

**In plain words:** Turns a Chebyshev series into the numbers of a plain polynomial (powers of x).

**Inputs:** `coeffs`: the series (unit of the curve).

**Result:** List of coefficients, same length (unit of the curve).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `derivativeAt`

```php
Cheb::derivativeAt(Interval $interval, array $coeffs, float $t): float
```

**In plain words:** Reads the slope of a curve at one point of its interval.

**Inputs:** `interval`: the range (unit of the x axis). `coeffs`: the series. `t`: the point (unit of the x axis).

**Result:** One number (unit of the curve per unit of the x axis).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `derivativeN`

```php
Cheb::derivativeN(Interval $interval, array $coeffs, int $m): array
```

**In plain words:** Gives the series of the m-th slope of a curve.

**Inputs:** `interval`: the range (unit of the x axis). `coeffs`: the series. `m`: the order, 0 or more.

**Result:** List of coefficients, same length (unit of the curve per unit of the x axis, m times).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `integralBetween`

```php
Cheb::integralBetween(Interval $interval, array $coeffs, float $u, float $v): float
```

**In plain words:** Tells you the area under a curve between two points of its interval.

**Inputs:** `interval`: the range. `coeffs`: the series. `u`, `v`: the two points (unit of the x axis).

**Result:** One number (unit of the curve times unit of the x axis).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `clenshawCurtisWeights`

```php
Cheb::clenshawCurtisWeights(int $n): array
```

**In plain words:** Gives the weights of the Clenshaw-Curtis rule for n points.

**Inputs:** `n`: how many weights, 1 to 4097 (no unit).

**Result:** List of n weights (no unit).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `fejerWeights`

```php
Cheb::fejerWeights(int $n): array
```

**In plain words:** Gives the weights of the Fejer rule for n points.

**Inputs:** `n`: how many weights, 1 to 4097 (no unit).

**Result:** List of n weights (no unit).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `fromFn`

```php
Cheb::fromFn(callable $f, Interval $interval, int $n): array
```

**In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.

**Inputs:** `f`: your function; it must return a finite number. `interval`: the range (unit of the x axis). `n`: the number of terms, 1 to 4097.

**Result:** List of n coefficients (unit of the value of f).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `fromFnAdaptive`

```php
Cheb::fromFnAdaptive(callable $f, Interval $interval, float $tol, int $capacity = 129): array
```

**In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.

**Inputs:** `f`: your function. `interval`: the range (unit of the x axis). `tol`: the error that you accept, above 0 and below 1. `capacity`: the most terms to try, at least 33 (default 129).

**Result:** List of coefficients, as long as the terms that it kept (unit of the value of f).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `minimaxWorkLen`

```php
Cheb::minimaxWorkLen(int $degree): int
```

**In plain words:** Gives the length of the `work` list that [minimax](#minimax) needs. Example: for degree 2 it gives 30.

**Inputs:** `degree`: 0 to 50 (no unit).

**Result:** One whole number (count of numbers).

**It fails when:** an input is not valid. `ChebException` names the argument.

### `minimax`

```php
Cheb::minimax(callable $f, Interval $interval, float $tol, int $maxIter, int $degree): MinimaxResult
```

**In plain words:** Finds the polynomial of a given degree that has the smallest possible largest error against a function. Use it when a near-best series is not good enough.

**Inputs:** `f`: your function. `interval`: the range. `tol`: stop when the largest error is this near the levelled error, above 0. `maxIter`: the most steps, 1 or more. `degree`: 0 to 50.

**Result:** `MinimaxResult` with `coefficients`, `levelledError`, `maxError` (unit of the value of f), `iterations` and `status`.

**It fails when:** an input is not valid. `ChebException` names the argument.

### `minimaxWeighted`

```php
Cheb::minimaxWeighted(callable $f, callable $w, Interval $interval, float $tol, int $maxIter, int $degree): MinimaxResult
```

**In plain words:** Finds the polynomial that makes the largest weighted error `w (p - f)` as small as possible. Use the weight `1 / |f|` for the relative error.

**Inputs:** `f`: your function. `w`: the weight; it must be finite and above 0. The other inputs are those of `minimax`.

**Result:** `MinimaxResult`, as for `minimax` (errors weighted by w).

**It fails when:** an input is not valid. `ChebException` names the argument.

<!-- functions-sections:end -->

## Number types

- PHP `float` is a 64 bit number. The `double` form uses it as it is. The `F32` form rounds the input to 32 bits, calculates in 32 bits, and gives the result as a PHP `float`.
- Counts and orders are PHP `int`. A length that the library gives back is an `int`.
- Write a number with a decimal point (`3.0`) when you want to be clear; PHP converts a whole `int` to `float` for a `float` argument.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.d/_frame.md).

- **Not released yet.** The PHP package in `php/` has a method for every function of the C library, except the three that are listed above. Build it from a checkout, as the Install section shows.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
