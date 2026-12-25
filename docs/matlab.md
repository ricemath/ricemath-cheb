# ricemath-cheb, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

The package is `ricemath.cheb`. It works in MATLAB and in Octave. This page is complete: it does not send you to another page for a fact.

## Install

The package is in this repository. No package registry holds it. Build it from a checkout.

- **Octave 8 or later:** install `mkoctfile`, a C compiler, Python 3 and Rust. From the repository root, run:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cheb-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cheb_mex.mex
```

- **MATLAB (R2017b or later):** build the Rust library as above. Configure a C compiler in MATLAB. Then run this command from the root:

```sh
mex -R2017b -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -outdir target/matlab -output ricemath_cheb_mex
```

- **Platforms:** the build is tested on Linux with Octave. The MEX file that you build works on the OS and CPU that built it. Build again for another OS or CPU. On Windows, use the Rust `.lib` and the link options of your compiler.
- **Use it:** in Octave or MATLAB, from the repository root, run:

```octave
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'), fullfile(pwd, 'matlab', 'pkg'));
```

- **Octave package (optional):** run `archive = build_pkg(tempname(), which('ricemath_cheb_mex')); pkg('install', '-local', archive);`. In a new session, run `pkg load ricemath-cheb`. To remove it, run `pkg uninstall -local ricemath-cheb`. MATLAB does not use `pkg`.
- **Call:** every function is `ricemath.cheb.<name>(...)`. No import line is needed.

## Quick start

This program gets results. It ends with a call that fails, and shows the error in the second output form.

```matlab
% Chebyshev series use c_0, c_1, ... in rising degree order.
% Copyright (c) 2026 Kevin J. Rice
value = ricemath.cheb.eval_series([1 2 3], 0.5);
fprintf('value: %.12g\n', value);
area = ricemath.cheb.definite_integral([-1 1], [1 0 1]);
fprintf('integral: %.12g\n', area);
points = ricemath.cheb.chebyshev_points_second(3);
fprintf('points: %.12g %.12g %.12g\n', points);
product = ricemath.cheb.series_multiply([0 1], [0 1], 3);
fprintf('product: %.12g %.12g %.12g\n', product);
real_root = ricemath.cheb.roots(single([-1 1]), single([0.25 1]));
fprintf('root: %.12g\n', real_root);
[result, err] = ricemath.cheb.eval_series([], 0);
fprintf('error: %.12g %s %s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
value: 0.5
integral: 1.33333333333
points: -1 0 1
product: 0.5 0 0.5
root: -0.25
error: 261 empty_slice coeffs
```

This program catches a thrown error and prints its identifier.

```matlab
try
    ricemath.cheb.eval_series([], 0);
catch err
    disp(err.identifier)
end
```

```text
ricemath:cheb:empty_slice
```

## Fast transforms and uncertainties

`ricemath.cheb.values_to_coeffs_fast(values)` returns a column in the input units. The gateway supplies scratch storage.

`ricemath.cheb.values_first_to_coeffs_fast(values)` returns a column in the input units. The gateway supplies scratch storage.

`ricemath.cheb.coeffs_to_values_fast(coeffs)` returns a column in the input units. The gateway supplies scratch storage.

`ricemath.cheb.coeffs_to_values_first_fast(coeffs)` returns a column in the input units. The gateway supplies scratch storage.

`ricemath.cheb.values_to_coeffs_u(samples, std_dev)` returns two columns: values and standard uncertainties, in the sample units.

`ricemath.cheb.coeffs_to_values_u(samples, std_dev)` returns two columns: values and standard uncertainties, in the sample units.

`ricemath.cheb.eval_series_u(coeffs, std_dev, x)` returns the value and standard uncertainty at the unit coordinate x.

`ricemath.cheb.amplitude_phase(re, re_std, im, im_std)` returns amplitude, amplitude uncertainty, phase and phase uncertainty. Phase uses radians. The amplitude must exceed its uncertainty.

`ricemath.cheb.fast_work_len(n)` returns a scratch length in elements.

`ricemath.cheb.minimax_work_len(degree)` returns the scratch length in elements that the Remez routine needs for a polynomial of that degree.

`minimax` and `minimax_weighted` are described in their own sections below.

Errors of distinct samples are independent. Each std_dev must be finite and not negative. One value applies to all samples. Linear variances are exact sums of squared kernel terms.


For example, give each of three samples a standard uncertainty of 0.1 in the sample units:

```matlab
out = ricemath.cheb.values_to_coeffs_u([1 0 1], 0.1);
fprintf('value %.6f, standard uncertainty %.6f\n', out(1, 1), out(1, 2));
```


## Functions

There are 43 functions. Each one has a section below. U is the unit of the interval. V is the unit of the function values. A unit of none means a pure number.

| Function | What it does |
|---|---|
| [`chebyshev_points_first`](#chebyshev_points_first) | Gives you the places where you should read a function, when you want n points that stay inside the interval. |
| [`chebyshev_points_second`](#chebyshev_points_second) | Gives you the places where you should read a function, when you want n points that include both ends of the interval. |
| [`values_to_coeffs`](#values_to_coeffs) | Turns n readings of a function into the n numbers of its series. |
| [`coeffs_to_values`](#coeffs_to_values) | Turns the numbers of a series back into readings at the second-kind points. |
| [`values_first_to_coeffs`](#values_first_to_coeffs) | Turns n readings of a function into the n numbers of its series. |
| [`coeffs_to_values_first`](#coeffs_to_values_first) | Turns the numbers of a series back into readings at the first-kind points. |
| [`eval_series`](#eval_series) | Tells you the value of a series at one point, when the series lives on the range -1 to 1. |
| [`eval_series_on`](#eval_series_on) | Tells you the value of a series at one point of your own interval. |
| [`barycentric_weights_second`](#barycentric_weights_second) | Gives you the fixed weights for n second-kind points. |
| [`barycentric_weights_first`](#barycentric_weights_first) | Gives you the fixed weights for n first-kind points. |
| [`barycentric_eval`](#barycentric_eval) | Tells you the value of a curve between its samples, with no series. |
| [`barycentric_eval_first`](#barycentric_eval_first) | Tells you the value of a curve between its samples, with no series. |
| [`barycentric_derivative`](#barycentric_derivative) | Tells you the slope of a curve between its samples, with no series. |
| [`barycentric_derivative_first`](#barycentric_derivative_first) | Tells you the slope of a curve between its samples, with no series. |
| [`from_fn`](#from_fn) | Builds a series from a function that you can call. |
| [`from_fn_adaptive`](#from_fn_adaptive) | Builds a series from a function, and picks the number of terms for you. |
| [`minimax`](#minimax) | Finds the polynomial of a given degree that has the smallest largest error against a function. |
| [`minimax_weighted`](#minimax_weighted) | Does the same for a weighted error, for example a relative error. |
| [`derivative`](#derivative) | Gives you the series of the slope of a curve. |
| [`integral`](#integral) | Gives you the series of the area under a curve, counted from the left end. |
| [`definite_integral`](#definite_integral) | Tells you the total area under a curve from its left end to its right end. |
| [`derivative_at`](#derivative_at) | Tells you the slope of a curve at one point of your own interval. |
| [`derivative_n`](#derivative_n) | Gives you the series of the m-th slope of a curve (the slope of the slope, and so on). |
| [`integral_between`](#integral_between) | Tells you the area under a curve between two points that you choose. |
| [`clenshaw_curtis_weights`](#clenshaw_curtis_weights) | Gives you the fixed weights of the Clenshaw-Curtis area rule for n second-kind points. |
| [`fejer_weights`](#fejer_weights) | Gives you the fixed weights of Fejer's first area rule for n first-kind points. |
| [`series_add`](#series_add) | Adds two series. |
| [`series_multiply`](#series_multiply) | Multiplies two series. |
| [`series_multiply_x`](#series_multiply_x) | Multiplies a series by x. |
| [`series_quotient`](#series_quotient) | Divides one series by another. |
| [`series_compose`](#series_compose) | Puts one series inside another, so that you get f of g of x. |
| [`series_from_monomial`](#series_from_monomial) | Turns the coefficients of an ordinary polynomial (1, x, x squared, and so on) into Chebyshev coefficients. |
| [`series_to_monomial`](#series_to_monomial) | Turns Chebyshev coefficients into the coefficients of an ordinary polynomial (1, x, x squared, and so on). |
| [`roots`](#roots) | Finds the places where a curve equals zero. |
| [`series_extrema`](#series_extrema) | Finds the lowest and highest values of a curve on its interval, and the places where they occur. |
| [`hessenberg_eigenvalues`](#hessenberg_eigenvalues) | Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. |

### `chebyshev_points_first`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `out = ricemath.cheb.chebyshev_points_first(n)` or `[out, err] = ricemath.cheb.chebyshev_points_first(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` real scalar, integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n points on the unit interval, rising, ends not included. Column vector. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the count is 0. Give a count from 1 to 4097.
  - `ricemath:cheb:too_large`: the count is above 4097. Give a count from 1 to 4097.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.chebyshev_points_first(3), 12))
```

```text
[-0.866025403784;0;0.866025403784]
```

- **Method:** It uses the cosine formula for the first-kind points.

### `chebyshev_points_second`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `out = ricemath.cheb.chebyshev_points_second(n)` or `[out, err] = ricemath.cheb.chebyshev_points_second(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` real scalar, integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n points on the unit interval, rising, ends included. Column vector. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the count is 0. Give a count from 1 to 4097.
  - `ricemath:cheb:too_large`: the count is above 4097. Give a count from 1 to 4097.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.chebyshev_points_second(3), 12))
```

```text
[-1;0;1]
```

- **Method:** It uses the cosine formula for the second-kind points.

### `values_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `out = ricemath.cheb.values_to_coeffs(values)` or `[out, err] = ricemath.cheb.values_to_coeffs(values)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `double` or `single` real vector, row or column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |

- **Result:** The coefficients of the series. Same length as `values`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the list of values is empty. Give at least one value.
  - `ricemath:cheb:invalid_input`: a value is not finite. Replace the value with a finite one.
  - `ricemath:cheb:too_large`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.values_to_coeffs([1 0 1]), 12))
```

```text
[0.5;-0;0.5]
```

- **Method:** It applies a cosine transform to the values.

### `coeffs_to_values`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `out = ricemath.cheb.coeffs_to_values(coeffs)` or `[out, err] = ricemath.cheb.coeffs_to_values(coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** The values at the second-kind points. Same length as `coeffs`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.coeffs_to_values([0.5 0 0.5]), 12))
```

```text
[1;0;1]
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `values_first_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `out = ricemath.cheb.values_first_to_coeffs(values)` or `[out, err] = ricemath.cheb.values_first_to_coeffs(values)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `double` or `single` real vector, row or column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |

- **Result:** The coefficients of the series. Same length as `values`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the list of values is empty. Give at least one value.
  - `ricemath:cheb:invalid_input`: a value is not finite. Replace the value with a finite one.
  - `ricemath:cheb:too_large`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.values_first_to_coeffs([1 0.5 1]), 12))
```

```text
[0.833333333333;-0;0.333333333333]
```

- **Method:** It applies a cosine transform for the first-kind points.

### `coeffs_to_values_first`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `out = ricemath.cheb.coeffs_to_values_first(coeffs)` or `[out, err] = ricemath.cheb.coeffs_to_values_first(coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** The values at the first-kind points. Same length as `coeffs`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.coeffs_to_values_first([0.5 0 0.5]), 12))
```

```text
[0.75;0;0.75]
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `eval_series`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `out = ricemath.cheb.eval_series(coeffs, x)` or `[out, err] = ricemath.cheb.eval_series(coeffs, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `x` | `double` or `single` real scalar (arrays allowed in MATLAB) | none (unit coordinate) | The point to read, on the unit interval. | finite; accurate for -1 to 1 |

- **Result:** The value of the series at `x`. In MATLAB it has the shape of `x`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:invalid_input`: the point is not finite. Give a finite point.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.eval_series([1 2 3], 0.5), 12))
```

```text
0.5
```

- **Method:** It uses the Clenshaw method.

### `eval_series_on`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `out = ricemath.cheb.eval_series_on(interval, coeffs, t)` or `[out, err] = ricemath.cheb.eval_series_on(interval, coeffs, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `double` or `single` real vector, row or column, 2 elements | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `t` | `double` or `single` real scalar (arrays allowed) | U | The point to read, in the units of the interval. | finite |

- **Result:** The value of the series at `t`. In MATLAB it has the shape of `t`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:invalid_input`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:invalid_input`: the point is not finite. Give a finite point.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.eval_series_on([0 2], [1.5 2 0.5], 1.5), 12))
```

```text
2.25
```

- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

### `barycentric_weights_second`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `out = ricemath.cheb.barycentric_weights_second(n)` or `[out, err] = ricemath.cheb.barycentric_weights_second(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` real scalar, integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n weights, one for each second-kind point. Column vector. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the count is 0. Give a count from 1 to 4097.
  - `ricemath:cheb:too_large`: the count is above 4097. Give a count from 1 to 4097.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.barycentric_weights_second(3), 12))
```

```text
[0.5;-1;0.5]
```

- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `barycentric_weights_first`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `out = ricemath.cheb.barycentric_weights_first(n)` or `[out, err] = ricemath.cheb.barycentric_weights_first(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` real scalar, integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n weights, one for each first-kind point. Column vector. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the count is 0. Give a count from 1 to 4097.
  - `ricemath:cheb:too_large`: the count is above 4097. Give a count from 1 to 4097.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.barycentric_weights_first(3), 12))
```

```text
[0.5;-1;0.5]
```

- **Method:** It uses the closed formula for the first-kind weights.

### `barycentric_eval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `out = ricemath.cheb.barycentric_eval(values, x)` or `[out, err] = ricemath.cheb.barycentric_eval(values, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `double` or `single` real vector, row or column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |
| `x` | `double` or `single` real scalar (arrays allowed in MATLAB) | none (unit coordinate) | The point to read, on the unit interval. | finite; accurate for -1 to 1 |

- **Result:** The value at `x`. In MATLAB it has the shape of `x`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the list of values is empty. Give at least one value.
  - `ricemath:cheb:invalid_input`: a value is not finite. Replace the value with a finite one.
  - `ricemath:cheb:too_large`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `ricemath:cheb:invalid_input`: the point is not finite. Give a finite point.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.barycentric_eval([1 0 1], 0.5), 12))
```

```text
0.25
```

- **Method:** It uses the barycentric formula with the second-kind weights.

### `barycentric_eval_first`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `out = ricemath.cheb.barycentric_eval_first(values, x)` or `[out, err] = ricemath.cheb.barycentric_eval_first(values, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `double` or `single` real vector, row or column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |
| `x` | `double` or `single` real scalar (arrays allowed in MATLAB) | none (unit coordinate) | The point to read, on the unit interval. | finite; accurate for -1 to 1 |

- **Result:** The value at `x`. In MATLAB it has the shape of `x`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the list of values is empty. Give at least one value.
  - `ricemath:cheb:invalid_input`: a value is not finite. Replace the value with a finite one.
  - `ricemath:cheb:too_large`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `ricemath:cheb:invalid_input`: the point is not finite. Give a finite point.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.barycentric_eval_first([1 0.5 1], 0.5), 12))
```

```text
0.666666666667
```

- **Method:** It uses the barycentric formula with the first-kind weights.

### `barycentric_derivative`

- **In plain words:** Tells you the slope of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `out = ricemath.cheb.barycentric_derivative(values, x)` or `[out, err] = ricemath.cheb.barycentric_derivative(values, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `double` or `single` real vector, row or column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |
| `x` | `double` or `single` real scalar (arrays allowed in MATLAB) | none (unit coordinate) | The point to read, on the unit interval. | finite; accurate for -1 to 1 |

- **Result:** The slope at `x`, in unit coordinates (V per unit of x). In MATLAB it has the shape of `x`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the list of values is empty. Give at least one value.
  - `ricemath:cheb:invalid_input`: a value is not finite. Replace the value with a finite one.
  - `ricemath:cheb:too_large`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `ricemath:cheb:invalid_input`: the point is not finite. Give a finite point.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.barycentric_derivative([1 0 1], 0.5), 12))
```

```text
1
```

- **Method:** It differentiates the barycentric formula with the second-kind weights.

### `barycentric_derivative_first`

- **In plain words:** Tells you the slope of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `out = ricemath.cheb.barycentric_derivative_first(values, x)` or `[out, err] = ricemath.cheb.barycentric_derivative_first(values, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `double` or `single` real vector, row or column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |
| `x` | `double` or `single` real scalar (arrays allowed in MATLAB) | none (unit coordinate) | The point to read, on the unit interval. | finite; accurate for -1 to 1 |

- **Result:** The slope at `x`, in unit coordinates (V per unit of x). In MATLAB it has the shape of `x`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the list of values is empty. Give at least one value.
  - `ricemath:cheb:invalid_input`: a value is not finite. Replace the value with a finite one.
  - `ricemath:cheb:too_large`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `ricemath:cheb:invalid_input`: the point is not finite. Give a finite point.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.barycentric_derivative_first([1 0.5 1], 0.5), 12))
```

```text
0.666666666667
```

- **Method:** It differentiates the barycentric formula with the first-kind weights.

### `from_fn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:** `out = ricemath.cheb.from_fn(f, interval, n)` or `[out, err] = ricemath.cheb.from_fn(f, interval, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | function handle | V | Your function of one real scalar. It returns one finite real scalar. | finite result at each point |
| `interval` | `double` or `single` real vector, row or column, 2 elements | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `n` | `double` or `single` real scalar, integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** The n coefficients of the series. Column vector. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:invalid_input`: the function returns a value that is not finite. Make the function return a finite number at every point.
  - `ricemath:cheb:invalid_input`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `ricemath:cheb:empty_slice`: the count is 0. Give a count from 1 to 4097.
  - `ricemath:cheb:too_large`: the count is above 4097. Give a count from 1 to 4097.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.from_fn(@(t) t.^2, [-1 1], 3), 12))
```

```text
[0.5;-0;0.5]
```

- **Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.

### `from_fn_adaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:** `out = ricemath.cheb.from_fn_adaptive(f, interval, tol, n)` or `[out, err] = ricemath.cheb.from_fn_adaptive(f, interval, tol, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | function handle | V | Your function of one real scalar. It returns one finite real scalar. | finite result at each point |
| `interval` | `double` or `single` real vector, row or column, 2 elements | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `tol` | `double` or `single` real scalar | same as V | The error that you accept. | 0 < tol < 1 |
| `n` | `double` or `single` real scalar, integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** The coefficients that the function kept, as a column vector. `n` is the most that it can hold. MATLAB takes an optional fifth argument, the work length. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:invalid_input`: the function returns a value that is not finite. Make the function return a finite number at every point.
  - `ricemath:cheb:invalid_input`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `ricemath:cheb:invalid_input`: the point is not finite. Give a finite point.
  - `ricemath:cheb:empty_slice`: the count is 0. Give a count from 1 to 4097.
  - `ricemath:cheb:too_large`: the count is above 4097. Give a count from 1 to 4097.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.from_fn_adaptive(@(t) 0*t + 1, [-1 1], 1e-3, 33), 12))
```

```text
1
```

- **Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

### `minimax`

- **In plain words:** Finds the polynomial of a given degree that has the smallest largest error against a function on an interval (the Remez method). Use it when you want the best fit, not an interpolant.
- **Call:** `out = ricemath.cheb.minimax(f, interval, tol, max_iter, degree)` or `[out, err] = ricemath.cheb.minimax(f, interval, tol, max_iter, degree)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | function handle | V | Your function of one real scalar. It returns one finite real scalar. | finite result at each point |
| `interval` | `double` or `single` real vector, 2 elements | U | The ends `[a b]` of the range. | finite; a < b |
| `tol` | `double` or `single` real scalar | none | Stop when the largest error is this close, as a fraction, to the levelled error. | above 0 |
| `max_iter` | `double` or `single` real scalar, integer | none | The most exchange steps. | 1 or more |
| `degree` | `double` or `single` real scalar, integer | none | The degree of the polynomial. | 0 to 50 |

- **Result:** A struct with `coeffs` (a column of `degree + 1` Chebyshev coefficients on the interval), `levelled_error`, `max_error`, `iterations` and `status` (0 converged, 1 rounding limit). With any `single` input, the numbers are `single`. The gateway sets the work length for you.
- **Errors:**
  - `invalid_input`: a bad interval or `tol`, or `f` returns a value that is not finite.
  - `too_large`: `degree` is above 50.
  - `no_convergence`: the exchange finds too few extreme points, for example at a jump.
  - An exception that `f` throws does not cross the C call. It comes back after the call, with its own identifier.
- **Example:**

```matlab
r = ricemath.cheb.minimax(@exp, [-1 1], 1e-8, 60, 1);
disp(mat2str(r.coeffs, 6))
```

```text
[1.26428;1.1752]
```

- **Method:** It starts from Chebyshev extreme points, solves for the levelled error, and moves the points to the extremes of the error until they stop moving.

### `minimax_weighted`

- **In plain words:** Like `minimax`, but it minimises the largest value of `w(t) * (p(t) - f(t))`. Use `w = 1 ./ f` for a relative error.
- **Call:** `out = ricemath.cheb.minimax_weighted(f, w, interval, tol, max_iter, degree)` or `[out, err] = ricemath.cheb.minimax_weighted(f, w, interval, tol, max_iter, degree)`
- **Inputs:** The same as `minimax`, with a second function handle `w` after `f`. `w` returns a finite real scalar above 0 at each point.
- **Result:** The same as `minimax`, in the units of `w f`.
- **Errors:** The same as `minimax`, and `invalid_input` when `w` is not finite or not above 0.
- **Example:**

```matlab
r = ricemath.cheb.minimax_weighted(@exp, @(t) exp(-t), [0 1], 1e-8, 60, 1);
disp(mat2str(r.levelled_error, 6))
```

```text
0.0615728
```

- **Method:** The same as `minimax`.

### `derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `out = ricemath.cheb.derivative(interval, coeffs)` or `[out, err] = ricemath.cheb.derivative(interval, coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `double` or `single` real vector, row or column, 2 elements | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** The coefficients of the slope series, in units of V per U. Same length as `coeffs`. The last one is zero. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:invalid_input`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.derivative([-1 1], [0 0 1]), 12))
```

```text
[0;4;0]
```

- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `out = ricemath.cheb.integral(interval, coeffs)` or `[out, err] = ricemath.cheb.integral(interval, coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `double` or `single` real vector, row or column, 2 elements | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** The coefficients of the area series, in units of V times U. One more than the length of `coeffs`. The area at the left end is zero. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:invalid_input`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.integral([-1 1], [1 0 1]), 12))
```

```text
[0.666666666667;0.5;0;0.166666666667]
```

- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `definite_integral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `out = ricemath.cheb.definite_integral(interval, coeffs)` or `[out, err] = ricemath.cheb.definite_integral(interval, coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `double` or `single` real vector, row or column, 2 elements | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** The area, in units of V times U. One scalar. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:invalid_input`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.definite_integral([-1 1], [1 0 1]), 12))
```

```text
1.33333333333
```

- **Method:** It adds the known area of each even term and scales by the half width.

### `derivative_at`

- **In plain words:** Tells you the slope of a curve at one point of your own interval. Use it when you want one number, not a series.
- **Call:** `out = ricemath.cheb.derivative_at(interval, coeffs, t)` or `[out, err] = ricemath.cheb.derivative_at(interval, coeffs, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `double` or `single` real vector, row or column, 2 elements | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `t` | `double` or `single` real scalar (arrays allowed) | U | The point to read, in the units of the interval. | finite |

- **Result:** The slope at `t`, in units of V per U. In MATLAB it has the shape of `t`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:invalid_input`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:invalid_input`: the point is not finite. Give a finite point.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.derivative_at([0 2], [1.5 2 0.5], 1.5), 12))
```

```text
3
```

- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `derivative_n`

- **In plain words:** Gives you the series of the m-th slope of a curve (the slope of the slope, and so on). Use it for curvature and higher orders.
- **Call:** `out = ricemath.cheb.derivative_n(interval, coeffs, m)` or `[out, err] = ricemath.cheb.derivative_n(interval, coeffs, m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `double` or `single` real vector, row or column, 2 elements | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `m` | `double` or `single` real scalar, integer | none | The order of the derivative. | 0 to 16777216 |

- **Result:** The coefficients of the m-th derivative series. Same length as `coeffs`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:invalid_input`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:bad_argument`: the order is not an integer from 0 to 16777216. Give an integer order in range.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.derivative_n([-1 1], [0 0 1], 2), 12))
```

```text
[4;0;0]
```

- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `integral_between`

- **In plain words:** Tells you the area under a curve between two points that you choose. Use it when you do not want the whole interval.
- **Call:** `out = ricemath.cheb.integral_between(interval, coeffs, u, v)` or `[out, err] = ricemath.cheb.integral_between(interval, coeffs, u, v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `double` or `single` real vector, row or column, 2 elements | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `u` | `double` or `single` real scalar (arrays allowed) | U | The start of the range of the area. | finite |
| `v` | `double` or `single` real scalar (arrays allowed) | U | The end of the range of the area. | finite |

- **Result:** The area from `u` to `v`, in units of V times U. The area from `v` to `u` is the negative. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:invalid_input`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:invalid_input`: the point is not finite. Give a finite point.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.integral_between([-1 1], [1 0 1], 0, 1), 12))
```

```text
0.666666666667
```

- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `clenshaw_curtis_weights`

- **In plain words:** Gives you the fixed weights of the Clenshaw-Curtis area rule for n second-kind points. Multiply them with the values and add to get the area.
- **Call:** `out = ricemath.cheb.clenshaw_curtis_weights(n)` or `[out, err] = ricemath.cheb.clenshaw_curtis_weights(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` real scalar, integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n second-kind quadrature weights on the unit interval. Column vector. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the count is 0. Give a count from 1 to 4097.
  - `ricemath:cheb:too_large`: the count is above 4097. Give a count from 1 to 4097.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.clenshaw_curtis_weights(3), 12))
```

```text
[0.333333333333;1.33333333333;0.333333333333]
```

- **Method:** It uses the closed formula for the Clenshaw-Curtis weights.

### `fejer_weights`

- **In plain words:** Gives you the fixed weights of Fejer's first area rule for n first-kind points. Multiply them with the values and add to get the area.
- **Call:** `out = ricemath.cheb.fejer_weights(n)` or `[out, err] = ricemath.cheb.fejer_weights(n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` real scalar, integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n first-kind quadrature weights on the unit interval. Column vector. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the count is 0. Give a count from 1 to 4097.
  - `ricemath:cheb:too_large`: the count is above 4097. Give a count from 1 to 4097.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.fejer_weights(3), 12))
```

```text
[0.444444444444;1.11111111111;0.444444444444]
```

- **Method:** It uses the closed formula for the Fejer first-rule weights.

### `series_add`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `out = ricemath.cheb.series_add(a, b)` or `[out, err] = ricemath.cheb.series_add(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` real vector, row or column | V | The first series. | 1 to 4097 numbers; all finite |
| `b` | `double` or `single` real vector, row or column | V (or W) | The second series. | 1 to 4097 numbers; all finite |

- **Result:** The sum series. Its length is the longer of the two inputs. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: a series is empty. Give at least one coefficient in each series.
  - `ricemath:cheb:invalid_input`: a number of a series is not finite. Replace the number with a finite one.
  - `ricemath:cheb:too_large`: a series has more than 4097 numbers. Use at most 4097 numbers in each series.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.series_add([1 2], [3 4 5]), 12))
```

```text
[4;6;5]
```

- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `series_multiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `out = ricemath.cheb.series_multiply(a, b, n)` or `[out, err] = ricemath.cheb.series_multiply(a, b, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` real vector, row or column | V | The first series. | 1 to 4097 numbers; all finite |
| `b` | `double` or `single` real vector, row or column | V (or W) | The second series. | 1 to 4097 numbers; all finite |
| `n` | `double` or `single` real scalar, integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** The product series, n coefficients. Terms that do not fit are dropped. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: a series is empty. Give at least one coefficient in each series.
  - `ricemath:cheb:invalid_input`: a number of a series is not finite. Replace the number with a finite one.
  - `ricemath:cheb:too_large`: a series has more than 4097 numbers. Use at most 4097 numbers in each series.
  - `ricemath:cheb:empty_slice`: the count is 0. Give a count from 1 to 4097.
  - `ricemath:cheb:too_large`: the count is above 4097. Give a count from 1 to 4097.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.series_multiply([0 1], [0 1], 3), 12))
```

```text
[0.5;0;0.5]
```

- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `series_multiply_x`

- **In plain words:** Multiplies a series by x. Use it to shift each term up by one order.
- **Call:** `out = ricemath.cheb.series_multiply_x(coeffs)` or `[out, err] = ricemath.cheb.series_multiply_x(coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** The coefficients of x times the series. One more than the length of `coeffs`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.series_multiply_x([1 2 3]), 12))
```

```text
[1;2.5;1;1.5]
```

- **Method:** It uses the rule that x times a Chebyshev term is half the sum of the next term and the one before.

### `series_quotient`

- **In plain words:** Divides one series by another. Use it when you divide two curves that live on the same interval. The divisor must not be zero at the sample points.
- **Call:** `out = ricemath.cheb.series_quotient(a, b, n)` or `[out, err] = ricemath.cheb.series_quotient(a, b, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` real vector, row or column | V | The first series. | 1 to 4097 numbers; all finite |
| `b` | `double` or `single` real vector, row or column | V (or W) | The second series. | 1 to 4097 numbers; all finite |
| `n` | `double` or `single` real scalar, integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** The quotient series, n coefficients. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: a series is empty. Give at least one coefficient in each series.
  - `ricemath:cheb:invalid_input`: a number of a series is not finite. Replace the number with a finite one.
  - `ricemath:cheb:too_large`: a series has more than 4097 numbers. Use at most 4097 numbers in each series.
  - `ricemath:cheb:empty_slice`: the count is 0. Give a count from 1 to 4097.
  - `ricemath:cheb:too_large`: the count is above 4097. Give a count from 1 to 4097.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.series_quotient([2 0 2], [2], 3), 12))
```

```text
[1;-0;1]
```

- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `series_compose`

- **In plain words:** Puts one series inside another, so that you get f of g of x. The inner series must stay between -1 and 1.
- **Call:** `out = ricemath.cheb.series_compose(coeffs, g, n)` or `[out, err] = ricemath.cheb.series_compose(coeffs, g, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `g` | `double` or `single` real vector, row or column | none | The inner series. Its values must lie in -1 to 1. | 1 to 4097 numbers; all finite |
| `n` | `double` or `single` real scalar, integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** The n coefficients of f(g(x)). Here `f` is the series in `coeffs`. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:empty_slice`: the inner series is empty or not finite. Give a finite inner series.
  - `ricemath:cheb:empty_slice`: the count is 0. Give a count from 1 to 4097.
  - `ricemath:cheb:too_large`: the count is above 4097. Give a count from 1 to 4097.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.series_compose([2], [0 1], 3), 12))
```

```text
[2;-2.22044604925e-16;0]
```

- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `series_from_monomial`

- **In plain words:** Turns the coefficients of an ordinary polynomial (1, x, x squared, and so on) into Chebyshev coefficients.
- **Call:** `out = ricemath.cheb.series_from_monomial(a)` or `[out, err] = ricemath.cheb.series_from_monomial(a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` real vector, row or column | V | Monomial coefficients, lowest power first. | 1 to 4097 numbers; all finite |

- **Result:** The Chebyshev coefficients. Same length as the input. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.series_from_monomial([1 2 3]), 12))
```

```text
[2.5;2;1.5]
```

- **Method:** It expands each power of x in Chebyshev terms and adds them.

### `series_to_monomial`

- **In plain words:** Turns Chebyshev coefficients into the coefficients of an ordinary polynomial (1, x, x squared, and so on).
- **Call:** `out = ricemath.cheb.series_to_monomial(coeffs)` or `[out, err] = ricemath.cheb.series_to_monomial(coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** The monomial coefficients, lowest power first. Same length as the input. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.series_to_monomial([2.5 2 1.5]), 12))
```

```text
[1;2;3]
```

- **Method:** It expands each Chebyshev term in powers of x and adds them.

### `roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `out = ricemath.cheb.roots(interval, coeffs)` or `[out, err] = ricemath.cheb.roots(interval, coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `double` or `single` real vector, row or column, 2 elements | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** The real roots inside the interval, rising, in units of U. Column vector. It can be empty. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:invalid_input`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:too_large`: the degree of the series is above 256. Use a series with a degree of at most 256.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.roots([0 2], [0.5 1]), 12))
```

```text
0.5
```

- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `series_extrema`

- **In plain words:** Finds the lowest and highest values of a curve on its interval, and the places where they occur.
- **Call:** `out = ricemath.cheb.series_extrema(interval, coeffs)` or `[out, err] = ricemath.cheb.series_extrema(interval, coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `double` or `single` real vector, row or column, 2 elements | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | `double` or `single` real vector, row or column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** Four numbers: where the minimum is, the minimum value, where the maximum is, the maximum value. The places are in units of U, the values in units of V. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:invalid_input`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `ricemath:cheb:empty_slice`: the series is empty. Give at least one coefficient.
  - `ricemath:cheb:invalid_input`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `ricemath:cheb:too_large`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `ricemath:cheb:too_large`: the degree of the series is above 256. Use a series with a degree of at most 256.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.series_extrema([-1 1], [0 0 1]), 12))
```

```text
[0;-1;-1;1]
```

- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `hessenberg_eigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `out = ricemath.cheb.hessenberg_eigenvalues(h, n)` or `[out, err] = ricemath.cheb.hessenberg_eigenvalues(h, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | `double` or `single` real vector, row or column | matrix unit | The square table. In MATLAB give its n*n numbers row by row. | n*n numbers; finite on and above the first lower diagonal |
| `n` | `double` or `single` real scalar, integer | none | The size of the table. | 1 to 256 |

- **Result:** The n eigenvalues. MATLAB: a complex column. Excel: n rows of two cells, real part then imaginary part. With any `single` input, the result is `single`.
- **Errors:**
  - `ricemath:cheb:empty_slice`: the size n is 0 or above 256. Give a size from 1 to 256.
  - `ricemath:cheb:invalid_input`: a number of the table is not finite. Replace the number with a finite one.
  - `ricemath:cheb:bad_argument`: an input has the wrong class, size or shape. Check the Inputs table.
- **Example:**

```matlab
disp(mat2str(ricemath.cheb.hessenberg_eigenvalues([2 1 1 3], 2), 12))
```

```text
[1.38196601125;3.61803398875]
```

- **Method:** It uses the shifted QR method.

## Errors

There are two forms.

- `out = ricemath.cheb.eval_series(coeffs, x)` returns the result. On a core error it throws an error with the identifier `ricemath:cheb:<kind>` and the core message. Catch it with `try` and `catch err`, then read `err.identifier`.
- `[out, err] = ricemath.cheb.eval_series(coeffs, x)` does not throw a core error. On success `err` is `[]`. On a core error `out` is `[]` and `err` is a struct.

The core kinds, in order 1 to 9: `invalid_input`, `too_large`, `length_mismatch`, `slice_too_short`, `empty_slice`, `no_convergence`, `null_pointer`, `panic`, `unknown_error`.

Three more identifiers come from the MATLAB layer, in both forms: `ricemath:cheb:bad_argument` (wrong class, size or shape of an input), `ricemath:cheb:unknown_function` and `ricemath:cheb:callback` (a callback result of the wrong shape). An exception that a callback throws keeps its own identifier. Do not use `out` after an error.

| Field of `err` | Meaning |
|---|---|
| `status`, `code` | The full error code. |
| `kind_name` | The name of the error kind. |
| `position` | The zero-based position of the argument in the C call, or -1. |
| `field`, `reason` | The name of the input and the reason text. |
| `set` | A bit mask of the optional fields. |
| `expected`, `found`, `index` | Optional `uint64` values; present only when set. |
| `expected_value`, `found_value` | Optional `double` values; present only when set. |
| `message` | The error message. |

## Number types

- Inputs are full real `double` or `single` arrays. Complex, sparse and integer arrays are not allowed.
- If any input is `single`, the call works in single precision and the result is `single`. Otherwise it works in `double`.
- Lengths and orders are nonnegative integer scalars. An interval is `[a b]`, with finite `a < b`.
- Coefficients go in rising degree order, with the full `c_0`. Values follow rising points.
- Vectors can be rows or columns. Vector results are columns.
- Scalar points accept arrays of equal size, or a scalar. The result has the shape of the first array.
- Limits: 4097 for the length of a series or a list of points; 256 for the degree of a root problem and for the size of an eigenvalue table.
- `from_fn`, `from_fn_adaptive`, `minimax` and `minimax_weighted` take a function handle. It takes one scalar in the selected precision and returns one real scalar.
- Differences between MATLAB and Octave: the build commands (`mkoctfile` for Octave, `mex -R2017b` for MATLAB), and the package step (`pkg` is Octave only). The calls and results are the same. The gate checks only Octave. A MATLAB build is an owner check.

## Accuracy

The test compared the results of this package with the results of the Rust core for the same inputs, record by record. The largest difference is 0 bits: the results are the same bits for equal inputs. The one exception is a callback that calls the host `exp`: the host can round it in another way. Eigenvalues join the real and imaginary arrays into one complex column.

## Release notes

### Unreleased

- The `ricemath.cheb` package for MATLAB and Octave is in this repository. No package registry holds it. Build it from a checkout.
- It has 36 functions. Every function works in `double` and in `single`.
- The Octave archive `ricemath-cheb-0.1.2.tar.gz` installs with `pkg install`.

The Rust, Python and JavaScript releases of this library are separate. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

## Technical notes

These notes are for people who maintain the binding.

### Build with Octave

Use Octave 8 or later, `mkoctfile`, a C compiler, Python 3 (standard library only), and Rust.
From the repository root, run the gate's Unix build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cheb-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cheb_mex.mex
```

In Octave, from the same root, run:

```octave
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'), fullfile(pwd, 'matlab', 'pkg'));
run('matlab/examples/example.m');
archive = build_pkg(tempname(), which('ricemath_cheb_mex'));
pkg('install', '-local', archive);
```

In a fresh session, use `pkg load ricemath-cheb`; remove with `pkg uninstall -local ricemath-cheb`.
`build_pkg(out_dir, mex_file)` returns the absolute path to `ricemath-cheb-0.1.2.tar.gz`.
Use an output folder outside the checkout. The temporary stage holds `matlab/src`, generated `+ricemath`,
the MEX binary, DESCRIPTION, both licences, and an INDEX from `--list`. The stage is removed on return.
Installation needs no Rust build. The package test checks both precisions in a temporary prefix, then removes it.

### Build with MATLAB

Build the Rust library as above. In MATLAB, configure a C compiler and run this Unix command from the root:

```sh
mex -R2017b -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -outdir target/matlab -output ricemath_cheb_mex
```

`-R2017b` selects the separate complex C API. Add the same three source and MEX paths; MATLAB does not use `pkg`.
The gate has no MATLAB licence. The MEX build and `checkcode` are owner checks (D54).
On Windows, use the Rust `.lib` and the host compiler's link options.

### Bits

The static C library gives Rust core bits for equal rounded inputs and callbacks; host `exp` bits can differ.
Replay uses native reference callback samples and checks every R record's result bits, status, and detail.
Eigenvalues combine C real and imaginary arrays into a complex column. Core transcendental math uses `libm`.

### Lint and tests

Run `nice -n 10 tools/gate.sh`. A passing run ends with `GATE GREEN`. The gate checks generated files with
`python3 -I tools/matlab/gen_mex.py --check`. It runs `mh_style matlab`, `mh_lint matlab`, and `mh_metric --ci
matlab` when installed. The gateway C checks use strict GCC warnings, clang-tidy, and cppcheck when available.
The Octave step builds the MEX file and native reference records, then runs every `matlab/tests/test_*.m`
through `run_tests`.

`test_docs.m` checks the script, output lines, API names, and a changed output line.
`test_pkg.m` checks installation and function paths in a separate process with temporary folders.
The Octave tests must finish in under one minute. Use these lint exception forms with a concrete reason:
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
