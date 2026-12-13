# ricemath.cheb, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

`ricemath.cheb` is the MATLAB and Octave package of the library. It calls the C library through one MEX gateway (a compiled file that MATLAB and Octave load). The package works on `double` and on `single` arrays.

## Install

The package is in this repository. No package registry holds it yet. Build it from a checkout. You need the Rust toolchain, a C compiler, and Octave 8 or later (with `mkoctfile`) or MATLAB (with a configured C compiler). Python 3 (standard library only) is needed for the checks. The Octave archive holds a MEX binary for the OS and the architecture where you build it. Build again for another OS, architecture, or ABI.

### Octave

From the repository root, run the build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cheb-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cheb_mex.mex
```

In Octave, from the same root, run:

```octave
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'), fullfile(pwd, 'matlab', 'pkg'));
archive = build_pkg(tempname(), which('ricemath_cheb_mex'));
pkg('install', '-local', archive);
```

`build_pkg(out_dir, mex_file)` returns the full path of `ricemath-cheb-0.1.1.tar.gz`. Use an output folder outside the checkout. In a new session, load the package with `pkg load ricemath-cheb`. Remove it with `pkg uninstall -local ricemath-cheb`.

### MATLAB

Build the Rust library as above. Configure a C compiler in MATLAB. Then run this Unix command from the repository root:

```sh
mex -R2017b -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -outdir target/matlab -output ricemath_cheb_mex
```

`-R2017b` selects the separate complex API. On Windows, link the Rust `.lib` file with the options of your compiler. In MATLAB, use `addpath` for `matlab/src`, `matlab/generated`, and `target/matlab`. MATLAB does not use `pkg`.

### What differs between MATLAB and Octave

- **Install:** Octave installs an archive with `pkg`. MATLAB uses `addpath`.
- **Build tool:** Octave uses `mkoctfile --mex`. MATLAB uses `mex -R2017b`.
- **Checks:** This repository tests the package with Octave. The MATLAB build is not tested here, because the test machine has no MATLAB licence.
- **Calls:** The calls, the inputs, the results and the error identifiers are the same in both.

### Import line

Call every function with the prefix `ricemath.cheb.`, for example `ricemath.cheb.version()`. No `import` is needed.

## Quick start

This program gets four results and one error. Run it after the `addpath` calls above. The script is [matlab/examples/example.m](https://github.com/ricemath/ricemath-cheb/blob/main/matlab/examples/example.m).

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

This second program shows how to catch an error. Each core error has an identifier that starts with `ricemath:cheb:`.

```matlab
try
  ricemath.cheb.eval_series([], 0);
catch err
  fprintf('%s\n', err.identifier);
end
```
```text
ricemath:cheb:empty_slice
```

## Functions

### Words to know

- **Interval:** the range of inputs, from a left end `a` to a right end `b`. The unit interval runs from -1 to 1.
- **Chebyshev points:** special places on the interval where you read the function. They are close together near the ends and far apart in the middle. This spacing keeps errors small.
- **Points of the first kind:** n Chebyshev points that do not include the two ends.
- **Points of the second kind:** n Chebyshev points that include both ends.
- **Chebyshev series:** a sum of simple wave-shaped terms, written as a list of numbers.
- **Coefficient:** one number in the list of a series. The first coefficient is the term of order 0.
- **Value:** the reading of the function at one Chebyshev point.
- **Clenshaw method:** a short loop that reads a series at one point. It uses only adds and multiplies.
- **Barycentric interpolation:** a way to read the curve between points directly from the values, with no series.
- **Weights:** fixed numbers that barycentric interpolation and area rules multiply with the values.
- **Derivative:** the slope of the curve at a point.
- **Integral:** the area under the curve.
- **Root:** a place where the curve equals zero.
- **Tolerance:** the error that you accept.
- **Eigenvalue:** a number that describes a square table of numbers. Roots of a series are eigenvalues of a table that the library builds.
- **Hessenberg matrix:** a square table of numbers with zeros below the first diagonal under the main one.

### How to call a function

- **Classes:** An input is a full real `double` or `single` array. A `single` input selects `single` arithmetic and a `single` result. Otherwise the result is `double`.
- **Sizes:** Lengths and orders are whole numbers of size 1 by 1. An interval is `[a b]` with finite `a < b`. Vectors can be rows or columns. Vector results are columns.
- **Order:** Coefficients are in rising degree, with `c_0` first. Values follow the rising points.
- **Limits:** A series or a list of points has 1 to 4097 entries. The degree for roots and eigenvalues is at most 256.
- **Two forms:** `out = ricemath.cheb.NAME(...)` throws an error. `[out, err] = ricemath.cheb.NAME(...)` returns the error as a struct. See [Errors](#errors).
- **Version:** `ricemath.cheb.version()` returns the version string of the C library.

| Function | Result |
|---|---|
| [`barycentric_derivative`](#barycentric_derivative) | The slope of the interpolating polynomial at x. |
| [`barycentric_derivative_first`](#barycentric_derivative_first) | The slope of the interpolating polynomial at x. |
| [`barycentric_eval`](#barycentric_eval) | The interpolated value at x. |
| [`barycentric_eval_first`](#barycentric_eval_first) | The interpolated value at x. |
| [`barycentric_weights_first`](#barycentric_weights_first) | The first-kind weights, one for each point. |
| [`barycentric_weights_second`](#barycentric_weights_second) | The second-kind weights, one for each point. |
| [`chebyshev_points_first`](#chebyshev_points_first) | The first-kind points, in rising order. |
| [`chebyshev_points_second`](#chebyshev_points_second) | The second-kind points, in rising order. |
| [`clenshaw_curtis_weights`](#clenshaw_curtis_weights) | The second-kind quadrature weights on [-1, 1]. |
| [`coeffs_to_values`](#coeffs_to_values) | The values at the second-kind points. |
| [`coeffs_to_values_first`](#coeffs_to_values_first) | The values at the first-kind points. |
| [`definite_integral`](#definite_integral) | The area under the curve over the whole interval. |
| [`derivative`](#derivative) | The coefficients of the slope series, in interval coordinates. |
| [`derivative_at`](#derivative_at) | The slope of the curve at t. |
| [`derivative_n`](#derivative_n) | The coefficients of the m-th derivative series. |
| [`eval_series`](#eval_series) | The value of the series at x. |
| [`eval_series_on`](#eval_series_on) | The value of the series at t. |
| [`fejer_weights`](#fejer_weights) | The first-kind quadrature weights on [-1, 1]. |
| [`from_fn`](#from_fn) | The coefficients of the series that fits f on the interval. |
| [`from_fn_adaptive`](#from_fn_adaptive) | The coefficients that the method resolved; trailing coefficients below the tolerance are dropped. |
| [`hessenberg_eigenvalues`](#hessenberg_eigenvalues) | The eigenvalues, sorted. |
| [`integral`](#integral) | The coefficients of the antiderivative, zero at the left end. It has one more coefficient than the input. |
| [`integral_between`](#integral_between) | The area under the curve from u to v. |
| [`roots`](#roots) | The real roots in the interval, in rising order. The result can be empty. |
| [`series_add`](#series_add) | The coefficients of the sum. |
| [`series_compose`](#series_compose) | The coefficients of f(g(x)). |
| [`series_extrema`](#series_extrema) | Four entries: the place of the lowest value, the lowest value, the place of the highest value, the highest value. |
| [`series_from_monomial`](#series_from_monomial) | The Chebyshev coefficients of the same polynomial. |
| [`series_multiply`](#series_multiply) | The coefficients of the product, cut to out terms. |
| [`series_multiply_x`](#series_multiply_x) | The coefficients of x times the series. It has one more coefficient than the input. |
| [`series_quotient`](#series_quotient) | The coefficients of a divided by b. |
| [`series_to_monomial`](#series_to_monomial) | The coefficients of the same polynomial in powers of x. |
| [`values_first_to_coeffs`](#values_first_to_coeffs) | The coefficients of the series. |
| [`values_to_coeffs`](#values_to_coeffs) | The coefficients of the series. |

### `barycentric_derivative`

- **In plain words:** Tells you the slope of the curve at a point, from second-kind values, with no series. Use it when you have samples and you want the slope.
- **Call:** `result = ricemath.cheb.barycentric_derivative(values, x)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | double or single vector | V | Samples at rising Chebyshev points | 1 to 4097 finite values |
| `x` | double or single scalar | none | Unit coordinate | finite; accurate on [-1, 1] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** `double` scalar (`single` when an input is `single`). Unit: V per unit of x. The slope of the interpolating polynomial at x.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `values` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when `x` is not finite or is out of its limits. Give a finite number.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.barycentric_derivative([1 0 1], 0.5);
disp(mat2str(result, 12))
```
```text
1
```
- **Method:** It differentiates the barycentric interpolation formula for second-kind points.

### `barycentric_derivative_first`

- **In plain words:** Tells you the slope of the curve at a point, from first-kind values, with no series. Use it when you have samples and you want the slope.
- **Call:** `result = ricemath.cheb.barycentric_derivative_first(values, x)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | double or single vector | V | Samples at rising Chebyshev points | 1 to 4097 finite values |
| `x` | double or single scalar | none | Unit coordinate | finite; accurate on [-1, 1] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** `double` scalar (`single` when an input is `single`). Unit: V per unit of x. The slope of the interpolating polynomial at x.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `values` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when `x` is not finite or is out of its limits. Give a finite number.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.barycentric_derivative_first([0.75 0 0.75], 0.5);
disp(mat2str(result, 12))
```
```text
1
```
- **Method:** It differentiates the barycentric interpolation formula for first-kind points.

### `barycentric_eval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `result = ricemath.cheb.barycentric_eval(values, x)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | double or single vector | V | Samples at rising Chebyshev points | 1 to 4097 finite values |
| `x` | double or single scalar | none | Unit coordinate | finite; accurate on [-1, 1] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** `double` scalar (`single` when an input is `single`). Unit: V. The interpolated value at x.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `values` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when `x` is not finite or is out of its limits. Give a finite number.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.barycentric_eval([1 0 1], 0.5);
disp(mat2str(result, 12))
```
```text
0.25
```
- **Method:** It uses the barycentric formula with the second-kind weights.

### `barycentric_eval_first`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `result = ricemath.cheb.barycentric_eval_first(values, x)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | double or single vector | V | Samples at rising Chebyshev points | 1 to 4097 finite values |
| `x` | double or single scalar | none | Unit coordinate | finite; accurate on [-1, 1] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** `double` scalar (`single` when an input is `single`). Unit: V. The interpolated value at x.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `values` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when `x` is not finite or is out of its limits. Give a finite number.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.barycentric_eval_first([0.75 0 0.75], 0.5);
disp(mat2str(result, 12))
```
```text
0.25
```
- **Method:** It uses the barycentric formula with the first-kind weights.

### `barycentric_weights_first`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `result = ricemath.cheb.barycentric_weights_first(n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single scalar | count | Number of points, weights or coefficients | whole number, 1 to 4097 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: none. The first-kind weights, one for each point.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `n` is 0. `ricemath:cheb:too_large` when `n` is above 4097. Use a whole number from 1 to 4097.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.barycentric_weights_first(3);
disp(mat2str(result, 12))
```
```text
[0.5;-1;0.5]
```
- **Method:** It uses the closed formula for the first-kind weights.

### `barycentric_weights_second`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `result = ricemath.cheb.barycentric_weights_second(n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single scalar | count | Number of points, weights or coefficients | whole number, 1 to 4097 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: none. The second-kind weights, one for each point.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `n` is 0. `ricemath:cheb:too_large` when `n` is above 4097. Use a whole number from 1 to 4097.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.barycentric_weights_second(3);
disp(mat2str(result, 12))
```
```text
[0.5;-1;0.5]
```
- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `chebyshev_points_first`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `result = ricemath.cheb.chebyshev_points_first(n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single scalar | count | Number of points, weights or coefficients | whole number, 1 to 4097 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: none. The first-kind points, in rising order.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `n` is 0. `ricemath:cheb:too_large` when `n` is above 4097. Use a whole number from 1 to 4097.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.chebyshev_points_first(3);
disp(mat2str(result, 12))
```
```text
[-0.866025403784;0;0.866025403784]
```
- **Method:** It uses the cosine formula for the first-kind points.

### `chebyshev_points_second`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `result = ricemath.cheb.chebyshev_points_second(n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single scalar | count | Number of points, weights or coefficients | whole number, 1 to 4097 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: none. The second-kind points, in rising order.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `n` is 0. `ricemath:cheb:too_large` when `n` is above 4097. Use a whole number from 1 to 4097.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.chebyshev_points_second(3);
disp(mat2str(result, 12))
```
```text
[-1;0;1]
```
- **Method:** It uses the cosine formula for the second-kind points.

### `clenshaw_curtis_weights`

- **In plain words:** Gives you the weights that turn second-kind values into an area. Use it when you want the area under a sampled curve on [-1, 1].
- **Call:** `result = ricemath.cheb.clenshaw_curtis_weights(n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single scalar | count | Number of points, weights or coefficients | whole number, 1 to 4097 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: none. The second-kind quadrature weights on [-1, 1].
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `n` is 0. `ricemath:cheb:too_large` when `n` is above 4097. Use a whole number from 1 to 4097.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.clenshaw_curtis_weights(3);
disp(mat2str(result, 12))
```
```text
[0.333333333333;1.33333333333;0.333333333333]
```
- **Method:** It computes the Clenshaw-Curtis weights with a cosine sum.

### `coeffs_to_values`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `result = ricemath.cheb.coeffs_to_values(coeffs)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The values at the second-kind points.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.coeffs_to_values([1 2 3]);
disp(mat2str(result, 12))
```
```text
[2;-2;6]
```
- **Method:** It reads the series at each point with the Clenshaw method.

### `coeffs_to_values_first`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `result = ricemath.cheb.coeffs_to_values_first(coeffs)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The values at the first-kind points.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.coeffs_to_values_first([1 2 3]);
disp(mat2str(result, 12))
```
```text
[0.767949192431;-2;4.23205080757]
```
- **Method:** It reads the series at each point with the Clenshaw method.

### `definite_integral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `result = ricemath.cheb.definite_integral(interval, coeffs)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | double or single vector [a b] | U | Left end a and right end b | finite, a < b |
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** `double` scalar (`single` when an input is `single`). Unit: V times U. The area under the curve over the whole interval.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.definite_integral([-1 1], [1 0 1]);
disp(mat2str(result, 12))
```
```text
1.33333333333
```
- **Method:** It adds the known area of each even term and scales by the half width.

### `derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `result = ricemath.cheb.derivative(interval, coeffs)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | double or single vector [a b] | U | Left end a and right end b | finite, a < b |
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V per U. The coefficients of the slope series, in interval coordinates.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.derivative([-1 1], [1 2 3]);
disp(mat2str(result, 12))
```
```text
[2;12;0]
```
- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `derivative_at`

- **In plain words:** Tells you the slope of a curve at one point. Use it when you need the slope at a place and no series of slopes.
- **Call:** `result = ricemath.cheb.derivative_at(interval, coeffs, t)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | double or single vector [a b] | U | Left end a and right end b | finite, a < b |
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `t` | double or single scalar | U | A point on the interval | finite; accurate on [a, b] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** `double` scalar (`single` when an input is `single`). Unit: V per U. The slope of the curve at t.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `ricemath:cheb:invalid_input` when `t` is not finite or is out of its limits. Give a finite number.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.derivative_at([-1 1], [1 2 3], 0.5);
disp(mat2str(result, 12))
```
```text
8
```
- **Method:** It builds the derivative series and reads it at t with the Clenshaw method.

### `derivative_n`

- **In plain words:** Gives you the series of the slope of the slope, and so on, to the order that you choose. Use it for the second or higher derivative.
- **Call:** `result = ricemath.cheb.derivative_n(interval, coeffs, m)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | double or single vector [a b] | U | Left end a and right end b | finite, a < b |
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `m` | double or single scalar | none | Order of the derivative | whole number, 0 to 4294967295 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V per U^m. The coefficients of the m-th derivative series.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `ricemath:cheb:invalid_input` when `m` is not finite or is out of its limits. Give a finite number.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.derivative_n([-1 1], [1 2 3], 1);
disp(mat2str(result, 12))
```
```text
[2;12;0]
```
- **Method:** It applies the derivative recurrence m times.

### `eval_series`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `result = ricemath.cheb.eval_series(coeffs, x)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `x` | double or single scalar | none | Unit coordinate | finite; accurate on [-1, 1] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** `double` scalar (`single` when an input is `single`). Unit: V. The value of the series at x.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when `x` is not finite or is out of its limits. Give a finite number.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.eval_series([1 2 3], 0.5);
disp(mat2str(result, 12))
```
```text
0.5
```
- **Method:** It uses the Clenshaw method.

### `eval_series_on`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `result = ricemath.cheb.eval_series_on(interval, coeffs, t)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | double or single vector [a b] | U | Left end a and right end b | finite, a < b |
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `t` | double or single scalar | U | A point on the interval | finite; accurate on [a, b] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** `double` scalar (`single` when an input is `single`). Unit: V. The value of the series at t.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `ricemath:cheb:invalid_input` when `t` is not finite or is out of its limits. Give a finite number.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.eval_series_on([0 2], [1.5 2 0.5], 1.5);
disp(mat2str(result, 12))
```
```text
2.25
```
- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

### `fejer_weights`

- **In plain words:** Gives you the weights that turn first-kind values into an area. Use it when you want the area under a sampled curve on [-1, 1].
- **Call:** `result = ricemath.cheb.fejer_weights(n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | double or single scalar | count | Number of points, weights or coefficients | whole number, 1 to 4097 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: none. The first-kind quadrature weights on [-1, 1].
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `n` is 0. `ricemath:cheb:too_large` when `n` is above 4097. Use a whole number from 1 to 4097.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.fejer_weights(3);
disp(mat2str(result, 12))
```
```text
[0.444444444444;1.11111111111;0.444444444444]
```
- **Method:** It computes the Fejer weights with a cosine sum.

### `from_fn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:** `result = ricemath.cheb.from_fn(f, interval, n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | function handle | none | Function of one real number that returns one real number | scalar in, scalar out |
| `interval` | double or single vector [a b] | U | Left end a and right end b | finite, a < b |
| `n` | double or single scalar | count | Number of points, weights or coefficients | whole number, 1 to 4097 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The coefficients of the series that fits f on the interval.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `f` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `ricemath:cheb:empty_slice` when `n` is 0. `ricemath:cheb:too_large` when `n` is above 4097. Use a whole number from 1 to 4097.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
  - `ricemath:cheb:callback` when `f` returns a value that is not one real scalar. An error that `f` throws keeps its own identifier.
- **Example:**

```matlab
result = ricemath.cheb.from_fn(@(t) t.^2, [-1 1], 3);
disp(mat2str(result, 12))
```
```text
[0.5;-0;0.5]
```
- **Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.

### `from_fn_adaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:** `result = ricemath.cheb.from_fn_adaptive(f, interval, tol, n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | function handle | none | Function of one real number that returns one real number | scalar in, scalar out |
| `interval` | double or single vector [a b] | U | Left end a and right end b | finite, a < b |
| `tol` | double or single scalar | V | Largest error that you accept | 0 < tol < 1 |
| `n` | double or single scalar | count | Number of points, weights or coefficients | whole number, 1 to 4097 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The coefficients that the method resolved; trailing coefficients below the tolerance are dropped. The fifth argument is an optional work length.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `f` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `ricemath:cheb:invalid_input` when `tol` is not finite or is out of its limits. Give a finite number.
  - `ricemath:cheb:empty_slice` when `n` is 0. `ricemath:cheb:too_large` when `n` is above 4097. Use a whole number from 1 to 4097.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
  - `ricemath:cheb:no_convergence` when the method does not converge. Lower the degree or relax the tolerance.
  - `ricemath:cheb:callback` when `f` returns a value that is not one real scalar. An error that `f` throws keeps its own identifier.
- **Example:**

```matlab
result = ricemath.cheb.from_fn_adaptive(@(t) 1 + 2*t, [-1 1], 1e-12, 33);
disp(mat2str(result, 12))
```
```text
[1;2]
```
- **Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

### `hessenberg_eigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `result = ricemath.cheb.hessenberg_eigenvalues(h, n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | double or single vector | matrix unit | Square table, row by row, with n*n entries and zeros below the first lower diagonal | finite; n*n entries |
| `n` | double or single scalar | none | Matrix order n | whole number, 1 to 256 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** complex column vector. Unit: unit of h. The eigenvalues, sorted.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `h` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:length_mismatch` when `h` does not have n*n entries. `ricemath:cheb:invalid_input` when `n` is 0 or above 256. Give a table that matches `n`.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
  - `ricemath:cheb:no_convergence` when the method does not converge. Lower the degree or relax the tolerance.
- **Example:**

```matlab
result = ricemath.cheb.hessenberg_eigenvalues([2 1 0 3], 2);
disp(mat2str(result, 12))
```
```text
[2;3]
```
- **Method:** It uses the shifted QR method.

### `integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `result = ricemath.cheb.integral(interval, coeffs)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | double or single vector [a b] | U | Left end a and right end b | finite, a < b |
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V times U. The coefficients of the antiderivative, zero at the left end. It has one more coefficient than the input.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.integral([-1 1], [1 2 3]);
disp(mat2str(result, 12))
```
```text
[-0.5;-0.5;0.5;0.5]
```
- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `integral_between`

- **In plain words:** Tells you the area under a curve between two points that you choose. Use it when you do not need the whole interval.
- **Call:** `result = ricemath.cheb.integral_between(interval, coeffs, u, v)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | double or single vector [a b] | U | Left end a and right end b | finite, a < b |
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `u` | double or single scalar | U | Start of the integral | finite |
| `v` | double or single scalar | U | End of the integral | finite |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** `double` scalar (`single` when an input is `single`). Unit: V times U. The area under the curve from u to v.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `ricemath:cheb:invalid_input` when `u`, `v` is not finite or is out of its limits. Give a finite number.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.integral_between([-1 1], [1 0 1], 0, 1);
disp(mat2str(result, 12))
```
```text
0.666666666667
```
- **Method:** It builds the integral series and subtracts its values at u and v.

### `roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `result = ricemath.cheb.roots(interval, coeffs)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | double or single vector [a b] | U | Left end a and right end b | finite, a < b |
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: U. The real roots in the interval, in rising order. The result can be empty.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
  - `ricemath:cheb:no_convergence` when the method does not converge. Lower the degree or relax the tolerance.
- **Example:**

```matlab
result = ricemath.cheb.roots([-1 1], [-0.25 0 0.5]);
disp(mat2str(result, 12))
```
```text
[-0.866025403784;0.866025403784]
```
- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `series_add`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `result = ricemath.cheb.series_add(a, b)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | double or single vector | V | Coefficients of the first series | 1 to 4097 finite values |
| `b` | double or single vector | V | Coefficients of the second series | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The coefficients of the sum.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `a`, `b` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.series_add([1 2 3], [4 5]);
disp(mat2str(result, 12))
```
```text
[5;7;3]
```
- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `series_compose`

- **In plain words:** Builds the series of one curve placed inside another curve. Use it when you need f of g of x. The inner curve must stay inside -1 to 1.
- **Call:** `result = ricemath.cheb.series_compose(f, g, n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | double or single vector | V | Coefficients of the outer series | 1 to 4097 finite values |
| `g` | double or single vector | none | Coefficients of the inner series; g must stay in [-1, 1] | 1 to 4097 finite values |
| `n` | double or single scalar | count | Number of points, weights or coefficients | whole number, 1 to 4097 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The coefficients of f(g(x)).
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `f`, `g` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:empty_slice` when `n` is 0. `ricemath:cheb:too_large` when `n` is above 4097. Use a whole number from 1 to 4097.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.series_compose([1 1], [0 0.5], 2);
disp(mat2str(result, 12))
```
```text
[1;0.5]
```
- **Method:** It reads f(g(x)) at the second-kind points and converts the values to coefficients.

### `series_extrema`

- **In plain words:** Finds the lowest and the highest value of a curve on its interval. Use it to find the range of a curve.
- **Call:** `result = ricemath.cheb.series_extrema(interval, coeffs)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | double or single vector [a b] | U | Left end a and right end b | finite, a < b |
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: U and V. Four entries: the place of the lowest value, the lowest value, the place of the highest value, the highest value.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:invalid_input` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
  - `ricemath:cheb:no_convergence` when the method does not converge. Lower the degree or relax the tolerance.
- **Example:**

```matlab
result = ricemath.cheb.series_extrema([-1 1], [0 0 1]);
disp(mat2str(result, 12))
```
```text
[0;-1;-1;1]
```
- **Method:** It compares the end values with the values at the roots of the derivative.

### `series_from_monomial`

- **In plain words:** Turns a polynomial written in plain powers of x into a Chebyshev series. Use it when you start from the usual polynomial form.
- **Call:** `result = ricemath.cheb.series_from_monomial(a)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | double or single vector | V | Coefficients of the first series | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The Chebyshev coefficients of the same polynomial.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `a` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.series_from_monomial([1 2 3]);
disp(mat2str(result, 12))
```
```text
[2.5;2;1.5]
```
- **Method:** It converts the power basis to the Chebyshev basis with the recurrence for the products of x.

### `series_multiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `result = ricemath.cheb.series_multiply(a, b, n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | double or single vector | V | Coefficients of the first series | 1 to 4097 finite values |
| `b` | double or single vector | V | Coefficients of the second series | 1 to 4097 finite values |
| `n` | double or single scalar | count | Number of points, weights or coefficients | whole number, 1 to 4097 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V times W. The coefficients of the product, cut to out terms.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `a`, `b` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:empty_slice` when `n` is 0. `ricemath:cheb:too_large` when `n` is above 4097. Use a whole number from 1 to 4097.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.series_multiply([0 1], [0 1], 3);
disp(mat2str(result, 12))
```
```text
[0.5;0;0.5]
```
- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `series_multiply_x`

- **In plain words:** Multiplies a series by x. Use it as a building block for products with a simple factor.
- **Call:** `result = ricemath.cheb.series_multiply_x(coeffs)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The coefficients of x times the series. It has one more coefficient than the input.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.series_multiply_x([1 2 3]);
disp(mat2str(result, 12))
```
```text
[1;2.5;1;1.5]
```
- **Method:** It uses the rule that x times a Chebyshev term is half the sum of two terms.

### `series_quotient`

- **In plain words:** Divides one series by another. Use it when you need the ratio of two curves. The lower curve must never equal zero.
- **Call:** `result = ricemath.cheb.series_quotient(a, b, n)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | double or single vector | V | Coefficients of the first series | 1 to 4097 finite values |
| `b` | double or single vector | V | Coefficients of the second series | 1 to 4097 finite values |
| `n` | double or single scalar | count | Number of points, weights or coefficients | whole number, 1 to 4097 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The coefficients of a divided by b.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `a`, `b` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:empty_slice` when `n` is 0. `ricemath:cheb:too_large` when `n` is above 4097. Use a whole number from 1 to 4097.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.series_quotient([1 0 1], [3 1], 5);
disp(mat2str(result, 12))
```
```text
[0.363970588235;-0.183823529412;0.375;-0.0661764705882;0.0110294117647]
```
- **Method:** It reads a and b at the second-kind points, divides the values, and converts them to coefficients.

### `series_to_monomial`

- **In plain words:** Turns a Chebyshev series into a polynomial in plain powers of x. Use it only for low degrees. The result loses accuracy at high degree.
- **Call:** `result = ricemath.cheb.series_to_monomial(coeffs)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | double or single vector | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The coefficients of the same polynomial in powers of x.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `coeffs` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.series_to_monomial([1 2 3]);
disp(mat2str(result, 12))
```
```text
[-2;2;6]
```
- **Method:** It converts the Chebyshev basis to the power basis with the recurrence for the Chebyshev polynomials.

### `values_first_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `result = ricemath.cheb.values_first_to_coeffs(values)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | double or single vector | V | Samples at rising Chebyshev points | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The coefficients of the series.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `values` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.values_first_to_coeffs([1 0 1]);
disp(mat2str(result, 12))
```
```text
[0.666666666667;-0;0.666666666667]
```
- **Method:** It applies a cosine transform for the first-kind points.

### `values_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `result = ricemath.cheb.values_to_coeffs(values)` (returns the result)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | double or single vector | V | Samples at rising Chebyshev points | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** column vector of `double` (`single` when an input is `single`). Unit: V. The coefficients of the series.
- **Precision:** Pass a `single` input to get `single` arithmetic and a `single` result. Without a `single` input the function uses `double`.
- **Errors:**
  - `ricemath:cheb:empty_slice` when `values` is empty. `ricemath:cheb:too_large` when it is longer than 4097. `ricemath:cheb:invalid_input` when it holds a value that is not finite.
  - `ricemath:cheb:bad_argument` when an argument is not a full real `double` or `single` array of the right kind. Convert or reshape the argument.
- **Example:**

```matlab
result = ricemath.cheb.values_to_coeffs([1 0 1]);
disp(mat2str(result, 12))
```
```text
[0.5;-0;0.5]
```
- **Method:** It applies a cosine transform to the values.

## Errors

`out = ricemath.cheb.eval_series(coeffs, x)` returns the result. On a core error it throws an error with the identifier `ricemath:cheb:<kind_name>` and the core message. Catch it with `try` and `catch err`, then read `err.identifier`.

`[out, err] = ricemath.cheb.eval_series(coeffs, x)` returns `err = []` on success. On a core error it returns `out = []` and a struct in `err`. Do not use `out` after an error.

| Identifier | Cause |
|---|---|
| `ricemath:cheb:invalid_input` | A value is not finite, or a value is out of its limits. |
| `ricemath:cheb:too_large` | A length is above 4097, or a degree is above 256. |
| `ricemath:cheb:length_mismatch` | Two lengths do not match. |
| `ricemath:cheb:slice_too_short` | A work list is too short. |
| `ricemath:cheb:empty_slice` | An input list is empty. |
| `ricemath:cheb:no_convergence` | The method did not converge. |
| `ricemath:cheb:null_pointer` | An internal pointer is null. This is a library fault. |
| `ricemath:cheb:panic` | The core stopped on a fault. This is a library fault. |
| `ricemath:cheb:unknown_error` | The code is not known. |
| `ricemath:cheb:bad_argument` | The gateway rejected an argument: wrong class, size, or complex values. |
| `ricemath:cheb:unknown_function` | The gateway does not know the function name. |
| `ricemath:cheb:callback` | A callback returned a value that is not one real scalar. |

The struct `err` has the fields `status`, `code`, `kind_name`, `position`, `field`, `reason`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value` and `message`. The field `kind_name` is the name in the table. The field `field` names the argument. A callback error keeps its own identifier.

## Number types

- **`double`:** The default. All results have 64-bit precision.
- **`single`:** Pass any `single` input and the function runs in 32-bit arithmetic. The result is `single`.
- **Not allowed:** Complex, sparse, integer and logical inputs give `ricemath:cheb:bad_argument`. Eigenvalues are the only complex result.
- **Copies:** The functions copy their inputs. They never change your arrays.

## Accuracy

The file [docs/validation-report.json](https://github.com/ricemath/ricemath-cheb/blob/main/docs/validation-report.json) holds 42 entries: 21 routines of the core library, each in `double` and in `single`. It holds 3047 test rows. Each row compares the result with a reference value that has 60 digits. The report gives the largest error divided by the error that the test allows. A value of at most 1 passes. The largest value is 0.6723. These are measured results. They are not error guarantees for all inputs. The other routines of this page are built from the same core and have the same method.

The MATLAB and Octave results have the same bits as the C library for equal inputs. The `exp` function of the host can differ in the callbacks that you write.

## Release notes

Newest first. This list shows what a user of MATLAB and Octave can see. The full history is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.md).

### Unreleased

- The package `ricemath.cheb` calls every routine of the C library. Each routine works in `double` and in `single`. An Octave package archive installs it.
- No package registry holds it yet. Build it from a checkout.

## Help

Report a fault or ask a question on [the issues page](https://github.com/ricemath/ricemath-cheb/issues).

## Technical notes

This part is for people who maintain the package.

### Build checks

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

`test_docs.m` checks the quick start script, every example block of this page, the API names, and a changed output line.
`test_pkg.m` checks installation and function paths in a separate process with temporary folders.
The Octave tests must finish in under one minute. Use these lint exception forms with a concrete reason:
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.


### Error struct fields



| Field | Meaning |
|---|---|
| `status`, `code` | Full C error code; `code` is copied from detail |
| `kind_name` | Error kind name from the C library |
| `position` | Zero-based C argument position, or -1 when absent |
| `field`, `reason` | Core field name and reason text |
| `set` | Bit mask of the optional detail fields |
| `expected`, `found`, `index` | Optional uint64 values, present only when set |
| `expected_value`, `found_value` | Optional double values, present only when set |
| `message` | Core error message text |


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
