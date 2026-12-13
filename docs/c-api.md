# ricemath-cheb, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

This page is for the C library of `ricemath-cheb`. It is in `capi/`. It has a static library, a shared library and one header, [`ricemath_cheb.h`](https://github.com/ricemath/ricemath-cheb/blob/main/capi/include/ricemath_cheb.h). The C library has no formula of its own. Each result has the bits of the Rust result for the same inputs. The header also works in C++ (C++11 or later).

Words to know:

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
- **Work slice:** a spare list that you give to a function for its own use. The function does not return it.
- **Eigenvalue:** a number that describes a square table of numbers. Roots of a series are eigenvalues of a table that the library builds.
- **Hessenberg matrix:** a square table of numbers with zeros below the first diagonal under the main one.

## Install

The library is in this repository. No package registry holds it. Build it from a checkout. The gate builds and tests it on Linux with a C99 compiler.

Run from the repository root:

```sh
cargo build --release -p ricemath-cheb-capi
```

On Linux, compile and link a C program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or use the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_cheb_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The C library uses `std`. A `no_std` build of the C library is not made yet.
The Rust core supports `no_std`.

- Import line: `#include "ricemath_cheb.h"`
- The library uses `std`. A `no_std` build of the C library is not made yet.

## Quick start

A program that gets a result. Build it as the Install section shows.

```c
#include <stdio.h>
#include "ricemath_cheb.h"

int main(void)
{
    double coeffs[3] = {1, 2, 3};
    double value = 0;
    int32_t status = rm_cheb_eval_series((rm_cheb_slice){coeffs, 3}, 1.0, &value, NULL);
    printf("%s %d %g\n", rm_cheb_version(), (int)status, value);
    return status;
}
```

Output:

```text
0.1.1 0 6
```

A program that shows an error. A call with an empty list gives kind 5 (`empty_slice`) at argument 0 (`coeffs`).

```c
#include <stdio.h>
#include "ricemath_cheb.h"

int main(void)
{
    double value = 0;
    rm_cheb_error_detail detail;
    int32_t code = rm_cheb_eval_series((rm_cheb_slice){NULL, 0}, 0.0, &value, &detail);
    printf("code %d, kind %d (%s)\n", (int)code, (int)rm_cheb_error_kind(code), rm_cheb_error_kind_name(code));
    printf("argument %d, field \"%s\"\n", (code >> 8) - 1, detail.field);
    return 0;
}
```

Output:

```text
code 261, kind 5 (empty_slice)
argument 0, field "coeffs"
```

In the examples below, a block that does not start with `#include` sits inside `main`, after `#include <stdio.h>` and `#include "ricemath_cheb.h"`.

## Functions

Each function returns an `int32_t` code. 0 means success. The last argument of each numeric function is `rm_cheb_error_detail *detail`. It may be NULL. The name is `rm_cheb_<routine>` for `double`. Add `_f32` for `float`.

- [`rm_cheb_chebyshev_points_first`](#rm_cheb_chebyshev_points_first): Gives you the places where you should read a function, when you want n points that stay inside the interval.
- [`rm_cheb_chebyshev_points_second`](#rm_cheb_chebyshev_points_second): Gives you the places where you should read a function, when you want n points that include both ends of the interval.
- [`rm_cheb_values_to_coeffs`](#rm_cheb_values_to_coeffs): Turns n readings of a function into the n numbers of its series.
- [`rm_cheb_coeffs_to_values`](#rm_cheb_coeffs_to_values): Turns the numbers of a series back into readings at the second-kind points.
- [`rm_cheb_values_first_to_coeffs`](#rm_cheb_values_first_to_coeffs): Turns n readings of a function into the n numbers of its series.
- [`rm_cheb_coeffs_to_values_first`](#rm_cheb_coeffs_to_values_first): Turns the numbers of a series back into readings at the first-kind points.
- [`rm_cheb_eval_series`](#rm_cheb_eval_series): Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- [`rm_cheb_eval_series_on`](#rm_cheb_eval_series_on): Tells you the value of a series at one point of your own interval.
- [`rm_cheb_barycentric_weights_second`](#rm_cheb_barycentric_weights_second): Gives you the fixed weights for n second-kind points.
- [`rm_cheb_barycentric_weights_first`](#rm_cheb_barycentric_weights_first): Gives you the fixed weights for n first-kind points.
- [`rm_cheb_barycentric_eval`](#rm_cheb_barycentric_eval): Tells you the value of a curve between its samples, with no series.
- [`rm_cheb_barycentric_eval_first`](#rm_cheb_barycentric_eval_first): Tells you the value of a curve between its samples, with no series.
- [`rm_cheb_from_fn`](#rm_cheb_from_fn): Builds a series from a function that you can call.
- [`rm_cheb_from_fn_adaptive`](#rm_cheb_from_fn_adaptive): Builds a series from a function, and picks the number of terms for you.
- [`rm_cheb_derivative`](#rm_cheb_derivative): Gives you the series of the slope of a curve.
- [`rm_cheb_integral`](#rm_cheb_integral): Gives you the series of the area under a curve, counted from the left end.
- [`rm_cheb_definite_integral`](#rm_cheb_definite_integral): Tells you the total area under a curve from its left end to its right end.
- [`rm_cheb_series_add`](#rm_cheb_series_add): Adds two series.
- [`rm_cheb_series_multiply`](#rm_cheb_series_multiply): Multiplies two series.
- [`rm_cheb_roots`](#rm_cheb_roots): Finds the places where a curve equals zero.
- [`rm_cheb_hessenberg_eigenvalues`](#rm_cheb_hessenberg_eigenvalues): Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal.

### `rm_cheb_chebyshev_points_first`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `int32_t rm_cheb_chebyshev_points_first(rm_cheb_slice_mut out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_chebyshev_points_first_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_cheb_slice_mut` | see the result | an empty list to fill | Its length n is the number of points. Allowed: 1 to 4097.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The points on the unit interval, from -1 up to 1. The ends are not included. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `out` has length 0, or length above 4097. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double out[3];
int32_t status = rm_cheb_chebyshev_points_first((rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %g %g %g\n", (int)status, out[0], out[1], out[2]);
```

Output:

```text
0 -0.866025 0 0.866025
```

- **Method:** It uses the cosine formula for the first-kind points.

### `rm_cheb_chebyshev_points_second`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `int32_t rm_cheb_chebyshev_points_second(rm_cheb_slice_mut out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_chebyshev_points_second_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_cheb_slice_mut` | see the result | an empty list to fill | Its length n is the number of points. Allowed: 1 to 4097.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The points on the unit interval, from -1 up to 1. The ends are included. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `out` has length 0, or length above 4097. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double out[3];
int32_t status = rm_cheb_chebyshev_points_second((rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %g %g %g\n", (int)status, out[0], out[1], out[2]);
```

Output:

```text
0 -1 0 1
```

- **Method:** It uses the cosine formula for the second-kind points.

### `rm_cheb_values_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `int32_t rm_cheb_values_to_coeffs(rm_cheb_slice values, rm_cheb_slice_mut coeffs, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_values_to_coeffs_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | units of the curve | readings at the second-kind points, in rising order | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `coeffs` | `rm_cheb_slice_mut` | units of the curve | an empty list to fill | It must have the same length as `values`.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The coefficients of the series, in `coeffs`. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double values[3] = {1, 2, 3};
double coeffs[3];
int32_t status = rm_cheb_values_to_coeffs((rm_cheb_slice){values, 3}, (rm_cheb_slice_mut){coeffs, 3}, NULL);
printf("%d %g %g %g\n", (int)status, coeffs[0], coeffs[1], coeffs[2]);
```

Output:

```text
0 2 1 0
```

- **Method:** It applies a cosine transform to the values.

### `rm_cheb_coeffs_to_values`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `int32_t rm_cheb_coeffs_to_values(rm_cheb_slice coeffs, rm_cheb_slice_mut values, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_coeffs_to_values_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | units of the curve | the series | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `values` | `rm_cheb_slice_mut` | units of the curve | an empty list to fill | It must have the same length as `coeffs`.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The values at the second-kind points, in `values`. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double coeffs[3] = {1, 2, 3};
double values[3];
int32_t status = rm_cheb_coeffs_to_values((rm_cheb_slice){coeffs, 3}, (rm_cheb_slice_mut){values, 3}, NULL);
printf("%d %g %g %g\n", (int)status, values[0], values[1], values[2]);
```

Output:

```text
0 2 -2 6
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `rm_cheb_values_first_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `int32_t rm_cheb_values_first_to_coeffs(rm_cheb_slice values, rm_cheb_slice_mut coeffs, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_values_first_to_coeffs_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | units of the curve | readings at the first-kind points, in rising order | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `coeffs` | `rm_cheb_slice_mut` | units of the curve | an empty list to fill | It must have the same length as `values`.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The coefficients of the series, in `coeffs`. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double values[3] = {1, 2, 3};
double coeffs[3];
int32_t status = rm_cheb_values_first_to_coeffs((rm_cheb_slice){values, 3}, (rm_cheb_slice_mut){coeffs, 3}, NULL);
printf("%d %.15g %.15g %.15g\n", (int)status, coeffs[0], coeffs[1], coeffs[2]);
```

Output:

```text
0 2 1.15470053837925 2.96059473233375e-16
```

- **Method:** It applies a cosine transform for the first-kind points.

### `rm_cheb_coeffs_to_values_first`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `int32_t rm_cheb_coeffs_to_values_first(rm_cheb_slice coeffs, rm_cheb_slice_mut values, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_coeffs_to_values_first_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | units of the curve | the series | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `values` | `rm_cheb_slice_mut` | units of the curve | an empty list to fill | It must have the same length as `coeffs`.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The values at the first-kind points, in `values`. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double coeffs[3] = {1, 2, 3};
double values[3];
int32_t status = rm_cheb_coeffs_to_values_first((rm_cheb_slice){coeffs, 3}, (rm_cheb_slice_mut){values, 3}, NULL);
printf("%d %.15g %.15g %.15g\n", (int)status, values[0], values[1], values[2]);
```

Output:

```text
0 0.767949192431123 -2 4.23205080756888
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `rm_cheb_eval_series`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `int32_t rm_cheb_eval_series(rm_cheb_slice coeffs, double x, double *out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_eval_series_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | units of the curve | the series | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `x` | `double` | none (unit interval) | the point | It must be finite. The result is accurate for -1 to 1. |
| `out` | `double *` | see the result | gets the result | not NULL; written only on success |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The value of the series at `x`. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `x` is not finite. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double coeffs[3] = {1, 2, 3};
double out = 0;
int32_t status = rm_cheb_eval_series((rm_cheb_slice){coeffs, 3}, 1.0, &out, NULL);
printf("%d %g\n", (int)status, out);
```

Output:

```text
0 6
```

- **Method:** It uses the Clenshaw method.

### `rm_cheb_eval_series_on`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `int32_t rm_cheb_eval_series_on(rm_cheb_interval interval, rm_cheb_slice coeffs, double t, double *out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_eval_series_on_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | units of x | the range of the series |  |
| `coeffs` | `rm_cheb_slice` | units of the curve | the series | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `t` | `double` | units of the interval | the point, in the units of the interval | It must be finite. The result is accurate from `a` to `b`. |
| `out` | `double *` | see the result | gets the result | not NULL; written only on success |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The value of the series at `t`. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double coeffs[3] = {1, 2, 3};
rm_cheb_interval interval = {0, 2};
double out = 0;
int32_t status = rm_cheb_eval_series_on(interval, (rm_cheb_slice){coeffs, 3}, 1.5, &out, NULL);
printf("%d %g\n", (int)status, out);
```

Output:

```text
0 0.5
```

- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

### `rm_cheb_barycentric_weights_second`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `int32_t rm_cheb_barycentric_weights_second(rm_cheb_slice_mut out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_barycentric_weights_second_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_cheb_slice_mut` | see the result | an empty list to fill | Its length n is the number of points. Allowed: 1 to 4097.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. n weights, one for each point. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `out` has length 0, or length above 4097. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double out[3];
int32_t status = rm_cheb_barycentric_weights_second((rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %g %g %g\n", (int)status, out[0], out[1], out[2]);
```

Output:

```text
0 0.5 -1 0.5
```

- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `rm_cheb_barycentric_weights_first`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `int32_t rm_cheb_barycentric_weights_first(rm_cheb_slice_mut out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_barycentric_weights_first_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_cheb_slice_mut` | see the result | an empty list to fill | Its length n is the number of points. Allowed: 1 to 4097.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. n weights, one for each point. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `out` has length 0, or length above 4097. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double out[3];
int32_t status = rm_cheb_barycentric_weights_first((rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %.15g %.15g %.15g\n", (int)status, out[0], out[1], out[2]);
```

Output:

```text
0 0.5 -1 0.5
```

- **Method:** It uses the closed formula for the first-kind weights.

### `rm_cheb_barycentric_eval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `int32_t rm_cheb_barycentric_eval(rm_cheb_slice values, double x, double *out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_barycentric_eval_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | units of the curve | readings at the second-kind points, in rising order | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `x` | `double` | none (unit interval) | the point to read | It must be finite. The result is accurate for -1 to 1. |
| `out` | `double *` | see the result | gets the result | not NULL; written only on success |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The value at `x`. If `x` is one of the points, you get that exact reading. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `values` is empty or longer than 4097, a value is not finite, or `x` is not finite. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double values[3] = {1, 2, 3};
double out = 0;
int32_t status = rm_cheb_barycentric_eval((rm_cheb_slice){values, 3}, 0.5, &out, NULL);
printf("%d %.15g\n", (int)status, out);
```

Output:

```text
0 2.5
```

- **Method:** It uses the barycentric formula with the second-kind weights.

### `rm_cheb_barycentric_eval_first`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `int32_t rm_cheb_barycentric_eval_first(rm_cheb_slice values, double x, double *out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_barycentric_eval_first_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | units of the curve | readings at the first-kind points, in rising order | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `x` | `double` | none (unit interval) | the point to read | It must be finite. The result is accurate for -1 to 1. |
| `out` | `double *` | see the result | gets the result | not NULL; written only on success |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The value at `x`. If `x` is one of the points, you get that exact reading. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `values` is empty or longer than 4097, a value is not finite, or `x` is not finite. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double values[3] = {1, 2, 3};
double out = 0;
int32_t status = rm_cheb_barycentric_eval_first((rm_cheb_slice){values, 3}, 0.5, &out, NULL);
printf("%d %.15g\n", (int)status, out);
```

Output:

```text
0 2.57735026918963
```

- **Method:** It uses the barycentric formula with the first-kind weights.

### `rm_cheb_from_fn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:** `int32_t rm_cheb_from_fn(rm_cheb_fn f, void *ctx, rm_cheb_interval interval, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_from_fn_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_cheb_fn` | input: units of x; output: units of the curve | your function | It must return a finite number at each point of the interval. |
| `ctx` | `void *` | none | a pointer that goes to `f` unchanged | may be NULL |
| `interval` | `rm_cheb_interval` | units of x | the range to cover |  |
| `coeffs` | `rm_cheb_slice_mut` | units of the curve | an empty list to fill | Its length n is the number of terms. Allowed: 1 to 4097.; writable; `ptr` not NULL when `len` is above 0 |
| `work` | `rm_cheb_slice_mut` | none | a work slice with length at least n | writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The n coefficients of the series, in `coeffs`. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `coeffs` is empty or longer than 4097, `work` is shorter than n, or `f` returns a number that is not finite. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_cheb.h"

static double my_exp(double t, void *ctx)
{
    (void)ctx;
    return exp(t);
}

int main(void)
{
    rm_cheb_interval interval = {-1, 1};
    double coeffs[16];
    double work[16];
    int32_t status = rm_cheb_from_fn(my_exp, NULL, interval, (rm_cheb_slice_mut){coeffs, 16}, (rm_cheb_slice_mut){work, 16}, NULL);
    printf("%d %.15g\n", (int)status, coeffs[0]);
    return 0;
}
```

Output:

```text
0 1.26606587775201
```

- **Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.

### `rm_cheb_from_fn_adaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:** `int32_t rm_cheb_from_fn_adaptive(rm_cheb_fn f, void *ctx, rm_cheb_interval interval, double tol, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, size_t *len, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_from_fn_adaptive_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_cheb_fn` | input: units of x; output: units of the curve | your function | It must return a finite number at each point of the interval. |
| `ctx` | `void *` | none | a pointer that goes to `f` unchanged | may be NULL |
| `interval` | `rm_cheb_interval` | units of x | the range to cover |  |
| `tol` | `double` | units of the curve | the error that you accept, a number above 0 and below 1 |  |
| `coeffs` | `rm_cheb_slice_mut` | units of the curve | an empty list to fill | Its length must be at least 33.; writable; `ptr` not NULL when `len` is above 0 |
| `work` | `rm_cheb_slice_mut` | none | a work slice | It must hold the largest size that fits in `coeffs`. The sizes are 17, 33, 65, and so on, up to 4097.; writable; `ptr` not NULL when `len` is above 0 |
| `len` | `size_t *` | count | gets the number of coefficients kept | not NULL; written only on success |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The number of terms that it kept. The coefficients are in the start of `coeffs`. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `tol` is not finite or not between 0 and 1, `coeffs` or `work` is too short, `f` returns a number that is not finite, or no size is enough for the tolerance. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_cheb.h"

static double my_exp(double t, void *ctx)
{
    (void)ctx;
    return exp(t);
}

int main(void)
{
    rm_cheb_interval interval = {0, 1};
    double coeffs[65];
    double work[65];
    size_t len = 0;
    int32_t status = rm_cheb_from_fn_adaptive(my_exp, NULL, interval, 1e-14, (rm_cheb_slice_mut){coeffs, 65}, (rm_cheb_slice_mut){work, 65}, &len, NULL);
    printf("%d %zu\n", (int)status, len);
    return 0;
}
```

Output:

```text
0 11
```

- **Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

### `rm_cheb_derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `int32_t rm_cheb_derivative(rm_cheb_interval interval, rm_cheb_slice coeffs, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_derivative_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | units of x | the range of the series |  |
| `coeffs` | `rm_cheb_slice` | units of the curve | the series | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `out` | `rm_cheb_slice_mut` | see the result | an empty list to fill | It must have the same length as `coeffs`.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The coefficients of the slope series, in `out`. The last one is zero. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has a different length. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double coeffs[3] = {1, 2, 3};
double out[3];
rm_cheb_interval interval = {-1, 1};
int32_t status = rm_cheb_derivative(interval, (rm_cheb_slice){coeffs, 3}, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %g %g %g\n", (int)status, out[0], out[1], out[2]);
```

Output:

```text
0 2 12 0
```

- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `rm_cheb_integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `int32_t rm_cheb_integral(rm_cheb_interval interval, rm_cheb_slice coeffs, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_integral_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | units of x | the range of the series |  |
| `coeffs` | `rm_cheb_slice` | units of the curve | the series | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `out` | `rm_cheb_slice_mut` | see the result | an empty list to fill | Its length must be one more than the length of `coeffs`.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The coefficients of the area series, in `out`. The area at the left end is zero. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double coeffs[3] = {1, 2, 3};
double out[4];
rm_cheb_interval interval = {-1, 1};
int32_t status = rm_cheb_integral(interval, (rm_cheb_slice){coeffs, 3}, (rm_cheb_slice_mut){out, 4}, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)status, out[0], out[1], out[2], out[3]);
```

Output:

```text
0 -0.5 -0.5 0.5 0.5
```

- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `rm_cheb_definite_integral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `int32_t rm_cheb_definite_integral(rm_cheb_interval interval, rm_cheb_slice coeffs, double *out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_definite_integral_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | units of x | the range of the series |  |
| `coeffs` | `rm_cheb_slice` | units of the curve | the series | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `out` | `double *` | see the result | gets the result | not NULL; written only on success |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The area, in the units of the curve times the units of the interval. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `coeffs` is empty or longer than 4097, or a coefficient is not finite. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double coeffs[3] = {1, 2, 3};
double out = 0;
rm_cheb_interval interval = {-1, 1};
int32_t status = rm_cheb_definite_integral(interval, (rm_cheb_slice){coeffs, 3}, &out, NULL);
printf("%d %.15g\n", (int)status, out);
```

Output:

```text
0 0
```

- **Method:** It adds the known area of each even term and scales by the half width.

### `rm_cheb_series_add`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `int32_t rm_cheb_series_add(rm_cheb_slice a, rm_cheb_slice b, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_series_add_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `rm_cheb_slice` | units of the curve | the first series | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `b` | `rm_cheb_slice` | units of the curve | the second series, with the same rules | The lengths may differ.; read only; `ptr` not NULL when `len` is above 0 |
| `out` | `rm_cheb_slice_mut` | see the result | an empty list to fill | Its length must equal the longer of the two.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The sum series, in `out`. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has the wrong length. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double a[2] = {1, 2};
double b[3] = {3, 4, 5};
double out[3];
int32_t status = rm_cheb_series_add((rm_cheb_slice){a, 2}, (rm_cheb_slice){b, 3}, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %g %g %g\n", (int)status, out[0], out[1], out[2]);
```

Output:

```text
0 4 6 5
```

- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `rm_cheb_series_multiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `int32_t rm_cheb_series_multiply(rm_cheb_slice a, rm_cheb_slice b, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_series_multiply_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `rm_cheb_slice` | units of the curve | the first series | Length 1 to 4097. Each must be finite.; read only; `ptr` not NULL when `len` is above 0 |
| `b` | `rm_cheb_slice` | units of the curve | the second series, with the same rules | read only; `ptr` not NULL when `len` is above 0 |
| `out` | `rm_cheb_slice_mut` | see the result | an empty list to fill | Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost.; writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The product series, in `out`. Terms that do not fit in `out` are dropped. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has length 0 or above 4097. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double a[2] = {1, 2};
double b[2] = {3, 4};
double out[3];
int32_t status = rm_cheb_series_multiply((rm_cheb_slice){a, 2}, (rm_cheb_slice){b, 2}, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %g %g %g\n", (int)status, out[0], out[1], out[2]);
```

Output:

```text
0 7 10 4
```

- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `rm_cheb_roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `int32_t rm_cheb_roots(rm_cheb_interval interval, rm_cheb_slice coeffs, rm_cheb_slice_mut out, rm_cheb_slice_mut work, size_t *count, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_roots_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | units of x | the range of the series |  |
| `coeffs` | `rm_cheb_slice` | units of the curve | the series | Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256.; read only; `ptr` not NULL when `len` is above 0 |
| `out` | `rm_cheb_slice_mut` | see the result | an empty list to fill | It must hold at least d entries, where d is the degree.; writable; `ptr` not NULL when `len` is above 0 |
| `work` | `rm_cheb_slice_mut` | none | a work slice with at least d times d plus 2 times d entries | writable; `ptr` not NULL when `len` is above 0 |
| `count` | `size_t *` | count | gets the number of roots found | not NULL; written only on success |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The number of real roots found. The roots are in the start of `out`, in rising order, in the units of the interval. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `coeffs` has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, `out` or `work` is too short, or the eigenvalue step does not finish. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double coeffs[3] = {-0.5, 0, 1};
double out[2];
double work[8];
size_t count = 0;
rm_cheb_interval interval = {-1, 1};
int32_t status = rm_cheb_roots(interval, (rm_cheb_slice){coeffs, 3}, (rm_cheb_slice_mut){out, 2}, (rm_cheb_slice_mut){work, 8}, &count, NULL);
printf("%d %zu %.15g %.15g\n", (int)status, count, out[0], out[1]);
```

Output:

```text
0 2 -0.866025403784439 0.866025403784439
```

- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `rm_cheb_hessenberg_eigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `int32_t rm_cheb_hessenberg_eigenvalues(rm_cheb_slice_mut h, size_t n, rm_cheb_slice_mut re, rm_cheb_slice_mut im, rm_cheb_error_detail *detail);` The single precision form is `rm_cheb_hessenberg_eigenvalues_f32`. It uses `float` and the `_f32` structs.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | `rm_cheb_slice_mut` | none | the table, as n times n numbers, row by row | The function changes it. Numbers on and above the first lower diagonal must be finite.; writable; `ptr` not NULL when `len` is above 0 |
| `n` | `size_t` | count | the size of the table | 1 to 256 |
| `re` | `rm_cheb_slice_mut` | none | an empty list of length n for the real parts | writable; `ptr` not NULL when `len` is above 0 |
| `im` | `rm_cheb_slice_mut` | none | an empty list of length n for the imaginary parts | writable; `ptr` not NULL when `len` is above 0 |
| `detail` | `rm_cheb_error_detail *` | none | a place to write the error detail, or NULL | may be NULL |

- **Result:** The function returns an `int32_t` status. 0 means success. The eigenvalues, as real parts in `re` and imaginary parts in `im`. The library writes a result only when the status is 0.
- **Errors:** The function returns a code that is not 0. `n` is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps. Read the kind with `rm_cheb_error_kind(code)`. Pass a `rm_cheb_error_detail` to get the field name and the reason.
- **Example:**

```c
double h[4] = {2, 0, 0, 3};
double re[2];
double im[2];
int32_t status = rm_cheb_hessenberg_eigenvalues((rm_cheb_slice_mut){h, 4}, 2, (rm_cheb_slice_mut){re, 2}, (rm_cheb_slice_mut){im, 2}, NULL);
printf("%d %g %g %g %g\n", (int)status, re[0], re[1], im[0], im[1]);
```

Output:

```text
0 2 3 0 0
```

- **Method:** It uses the shifted QR method. ---


Other functions: see the table of routines in the Technical notes.

## Errors

| Kind | Name from `rm_cheb_status_name` | Meaning |
|---|---|---|
| 0 | `ok` | The call succeeded. |
| 1 | `invalid_input` | An input is invalid. |
| 2 | `too_large` | A size exceeds the limit. |
| 3 | `length_mismatch` | Slice lengths differ. |
| 4 | `slice_too_short` | A slice is too short. |
| 5 | `empty_slice` | A required slice is empty. |
| 6 | `no_convergence` | An iteration did not converge. |
| 7 | `null_pointer` | A required pointer is null. |
| 8 | `panic` | A Rust panic was caught at the boundary. |
| 9 | `unknown_error` | The core returned an unknown error. |

The header also gives these kinds as `RM_CHEB_*` constants.
`rm_cheb_status_name` returns `unknown` for a kind outside this table.
It and `rm_cheb_version()` return static, zero-terminated strings. Do not free
them.

A scalar `*out`, `*count`, or `*len` is written only on status 0.
Output arrays are not specified after an error, except that adaptive
construction keeps the coefficients of the largest size on kind 6.
On success, only the first `*count` roots or `*len` adaptive coefficients
are the result. Check the status before you use any result.

A Rust panic that unwinds is caught and gives status 8. No Rust unwind leaves
the boundary. An abort cannot be caught. This does not permit a callback to
unwind or make an invalid pointer safe.

Success returns 0. An error returns `kind + 256 * (position + 1)`.
The position is zero-based among all C arguments, including output pointers.
If no argument applies, the code is the kind alone. A panic returns 8.
An unknown core error returns 9. The f32 functions use the same positions.

Use `rm_cheb_error_kind(code)` (or `code & 255`) for the kind.
Use `rm_cheb_error_kind_name(code)` for its static name, or pass the decoded
kind to `rm_cheb_status_name`. Use `(code >> 8) - 1` for the position;
-1 means that no argument applies. For example, 775 means kind 7 at position 2.
A code can move to another thread. Decode it after any other call on any thread.
No stored error or second error query is needed.

The table lists the argument names in position order, starting at 0.
All function names have the prefix `rm_cheb_`; each also has an `_f32` form.

| Functions | Arguments in position order |
|---|---|
| `chebyshev_points_first`, `chebyshev_points_second`, `barycentric_weights_first`, `barycentric_weights_second` | `out` |
| `eval_series` | `coeffs`, `x`, `out` |
| `eval_series_on` | `interval`, `coeffs`, `t`, `out` |
| `values_to_coeffs`, `values_first_to_coeffs` | `values`, `coeffs` |
| `coeffs_to_values`, `coeffs_to_values_first` | `coeffs`, `values` |
| `barycentric_eval`, `barycentric_eval_first`, `barycentric_derivative`, `barycentric_derivative_first` | `values`, `x`, `out` |
| `derivative`, `integral`, `definite_integral` | `interval`, `coeffs`, `out` |
| `series_add`, `series_multiply` | `a`, `b`, `out` |
| `hessenberg_eigenvalues` | `h`, `n`, `re`, `im` |
| `roots` | `interval`, `coeffs`, `out`, `work`, `count` |
| `series_extrema` | `interval`, `coeffs`, `out`, `work` |
| `series_quotient` | `a`, `b`, `coeffs`, `work` |
| `series_compose` | `f`, `g`, `coeffs`, `work` |
| `series_multiply_x` | `coeffs`, `out` |
| `series_from_monomial` | `a`, `out` |
| `series_to_monomial` | `coeffs`, `out`, `work` |
| `derivative_at` | `interval`, `coeffs`, `t`, `out` |
| `derivative_n` | `interval`, `coeffs`, `m`, `out` |
| `integral_between` | `interval`, `coeffs`, `u`, `v`, `out` |
| `clenshaw_curtis_weights`, `fejer_weights` | `out` |
| `from_fn` | `f`, `ctx`, `interval`, `coeffs`, `work` |
| `from_fn_adaptive` | `f`, `ctx`, `interval`, `tol`, `coeffs`, `work`, `len` |

The core error name selects the argument. In a function with `interval`,
core names `a` and `b` both select `interval`. In `series_add` and
`series_multiply`, they select the actual `a` and `b` arguments.
In `series_compose`, core fields `a` and `b` select C arguments `f` and `g`.
Any unmatched name has no position. A null pointer selects its own argument.
The order of null checks stays the same.

The code does not carry which interval end is wrong. It does not carry
`expected` (limit or needed size), `found` (supplied size), or the reason text.

The last argument of all 68 numeric functions is `rm_cheb_error_detail *detail`.
It may be null. A null detail does not change the returned code.
`rm_cheb_status_name`, `rm_cheb_error_kind`, `rm_cheb_error_kind_name`, and
`rm_cheb_version` have no detail argument.

The C layout is the same for f64 and f32. Its size is 208 bytes.

| Member | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the returned code. `set` marks valid number fields:

| Bit constant | Value | Member |
|---|---|---|
| `RM_CHEB_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_CHEB_DETAIL_FOUND` | 2 | `found` |
| `RM_CHEB_DETAIL_INDEX` | 4 | `index` |
| `RM_CHEB_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_CHEB_DETAIL_FOUND_VALUE` | 16 | `found_value` |

Only `expected` and `found` are used in this version. `TooLarge` gives
`found = value` and `expected = max`. `LengthMismatch` gives both sizes.
`SliceTooShort` gives `expected = needed` and `found` as the supplied size.
All unused number fields are zero.

The code selects the C argument. `field` keeps the core name. For example,
an invalid interval end can give code 257 for `interval` and field `b`.
`reason` keeps the core reason. Both text arrays contain zero-terminated
UTF-8, with at most 31 and 127 text bytes. Unused text bytes are zero.

The library writes the whole struct on every outcome, once at the end of
the call. It does not read the previous contents. Success makes every byte
zero. The detail write follows all result writes and the panic check.

Use one struct per call in progress. A nested call from a callback uses its
own struct. A nonnull detail pointer must be aligned, live, and writable.
It must not overlap any other argument storage. These conditions are not
checked. Keep the storage valid until return. The library stores no error
state. Each thread uses its own storage.

## Number types

The name is `rm_cheb_<routine>` for f64 (`double`). Add `_f32` for f32 (`float`).
The arguments of the Rust routine stay in the same order. The C callback is
followed by its `ctx`. A scalar result uses an output pointer; roots use
`size_t *count`, and adaptive construction uses `size_t *len`.
Each numeric function has a final `rm_cheb_error_detail *detail` argument.
Each numeric function returns an `int32_t` error code.

The header defines these structs, passed by value:

```c
typedef struct rm_cheb_slice { const double *ptr; size_t len; } rm_cheb_slice;
typedef struct rm_cheb_slice_mut { double *ptr; size_t len; } rm_cheb_slice_mut;
typedef struct rm_cheb_interval { double a; double b; } rm_cheb_interval;
```

The `_f32` structs have the same fields, with `float` in place of `double`.
Slice lengths count elements, not bytes. An interval requires finite ends,
`a < b`, and a positive half-width `b/2 - a/2` in its type.

A null `ptr` with `len = 0` is an empty slice. A routine that needs a nonempty
slice returns kind 5 for it. A null `ptr` with positive `len` gives kind 7.
Every nonempty array must be live and aligned for its element type, with
storage for `len` elements. Its byte length must fit in `isize`.
Scalar output pointers must be nonnull, aligned, and writable.
Arrays of one call must not overlap. Scalar output storage must also be
separate from the arrays. The caller keeps all storage valid until return.

The library allocates nothing. The caller gives all output arrays and `work`
arrays. Threads may call the library at the same time with separate writable
storage. The library has no state. The caller must synchronize any shared context.

```c
typedef double (*rm_cheb_fn)(double t, void *ctx);
typedef float (*rm_cheb_fn_f32)(float t, void *ctx);
```

The construction routines call `f(t, ctx)` at points in the interval. They pass
`ctx` unchanged; it may be null. The caller must keep the callback and its
context valid for the call. A null callback gives code 263 (kind 7 at `f`).
The callback must not unwind across the C boundary. A value that is not finite
gives code 257 (kind 1 at `f`). A callback may call the library again, with
separate writable storage. Each call returns its own error code.

## Accuracy

The tests compared each result of 3047 test rows with a value that was calculated at 60 digits. This covers 21 routines, each in `f64` and `f32`. The largest error is 0.6723 of the error that the test allows, so every row passes. This is a measured result. It is not a guarantee for all inputs. Each result has the same bits as the Rust result of the same call.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.md).

### Unreleased

- C library in `capi/`: a static and a shared library with the header `capi/include/ricemath_cheb.h`. Every routine works in `f64` and `f32`. Build it from a checkout, as the Install section shows.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

## Technical notes

### Routines

The table lists all 34 routines by module. Each function name below has the
prefix `rm_cheb_`; each also has an `_f32` form. Arguments are in C order.
The table omits the final `detail` argument.
Here `S` means `rm_cheb_slice`, `M` means `rm_cheb_slice_mut`, and `I` means
`rm_cheb_interval`. For `_f32`, use their `_f32` forms, replace `double` with
`float`, and use `rm_cheb_fn_f32`. `N` is `coeffs.len`.
`MAX_LEN` is 4097 and `MAX_ORDER` is 256.

| Module | Routine | C arguments | Output length and size rules |
|---|---|---|---|
| points | `chebyshev_points_first` | `M out` | `out.len` points; 1 to MAX_LEN |
| points | `chebyshev_points_second` | `M out` | `out.len` points; 1 to MAX_LEN |
| clenshaw | `eval_series` | `S coeffs, double x, double *out` | One scalar; 1 <= N <= MAX_LEN |
| clenshaw | `eval_series_on` | `I interval, S coeffs, double t, double *out` | One scalar; 1 <= N <= MAX_LEN |
| transform | `values_to_coeffs` | `S values, M coeffs` | `coeffs.len = values.len`; 1 to MAX_LEN |
| transform | `coeffs_to_values` | `S coeffs, M values` | `values.len = N`; 1 <= N <= MAX_LEN |
| transform | `values_first_to_coeffs` | `S values, M coeffs` | `coeffs.len = values.len`; 1 to MAX_LEN |
| transform | `coeffs_to_values_first` | `S coeffs, M values` | `values.len = N`; 1 <= N <= MAX_LEN |
| barycentric | `barycentric_weights_first` | `M out` | `out.len` weights; 1 to MAX_LEN |
| barycentric | `barycentric_weights_second` | `M out` | `out.len` weights; 1 to MAX_LEN |
| barycentric | `barycentric_eval` | `S values, double x, double *out` | One scalar; 1 <= values.len <= MAX_LEN |
| barycentric | `barycentric_eval_first` | `S values, double x, double *out` | One scalar; 1 <= values.len <= MAX_LEN |
| construct | `from_fn` | `rm_cheb_fn f, void *ctx, I interval, M coeffs, M work` | N coefficients; 1 <= N <= MAX_LEN; work.len >= N |
| adaptive | `from_fn_adaptive` | `rm_cheb_fn f, void *ctx, I interval, double tol, M coeffs, M work, size_t *len` | First `*len` coefficients; capacity N >= 33; see below |
| calculus | `derivative` | `I interval, S coeffs, M out` | `out.len = N`; 1 <= N <= MAX_LEN |
| calculus | `integral` | `I interval, S coeffs, M out` | `out.len = N + 1`; 1 <= N <= MAX_LEN |
| calculus | `definite_integral` | `I interval, S coeffs, double *out` | One scalar; 1 <= N <= MAX_LEN |
| algebra | `series_add` | `S a, S b, M out` | `out.len = max(a.len, b.len)`; input lengths 1 to MAX_LEN |
| algebra | `series_multiply` | `S a, S b, M out` | `out.len` coefficients of the product, truncated; all lengths 1 to MAX_LEN |
| eigen | `hessenberg_eigenvalues` | `M h, size_t n, M re, M im` | `re.len = im.len = n`; h.len = n*n; 1 <= n <= MAX_ORDER; h changes |
| roots | `roots` | `I interval, S coeffs, M out, M work, size_t *count` | First `*count` roots; out.len >= d; work.len >= d*d + 2*d |
| algebra | `series_multiply_x` | `S coeffs, M out` | `out.len = a.len + 1`; coeffs.len 1 to MAX_LEN |
| algebra | `series_from_monomial` | `S a, M out` | `out.len = a.len`; 1 to MAX_LEN; Chebyshev coefficients of the monomial series |
| algebra | `series_to_monomial` | `S coeffs, M out, M work` | `out.len = coeffs.len`; 1 to MAX_LEN; work.len >= 2 * coeffs.len |
| calculus | `derivative_at` | `I interval, S coeffs, double t, double *out` | One scalar; 1 <= N <= MAX_LEN |
| calculus | `derivative_n` | `I interval, S coeffs, size_t m, M out` | `out.len = N`; m-th derivative series; 1 <= N <= MAX_LEN |
| calculus | `integral_between` | `I interval, S coeffs, double u, double v, double *out` | One scalar; 1 <= N <= MAX_LEN |
| calculus | `clenshaw_curtis_weights` | `M out` | `out.len` weights; 1 to MAX_LEN |
| calculus | `fejer_weights` | `M out` | `out.len` weights; 1 to MAX_LEN |
| barycentric | `barycentric_derivative` | `S values, double x, double *out` | One derivative in unit coordinates; second-kind samples |
| barycentric | `barycentric_derivative_first` | `S values, double x, double *out` | One derivative in unit coordinates; first-kind samples |
| roots | `series_extrema` | `I interval, S coeffs, M out, M work` | out.len = 4: min location, min value, max location, max value; work.len >= N + d*d + 2*d |
| construct | `series_quotient` | `S a, S b, M coeffs, M work` | N coefficients; work.len >= 2*N; b is nonzero at samples |
| construct | `series_compose` | `S f, S g, M coeffs, M work` | N coefficients; work.len >= 2*N; g maps samples into [-1, 1] |

Adaptive construction needs finite `0 < tol < 1`. It tries sizes 17, 33, 65,
and so on, up to `min(N, MAX_LEN)`. `work.len` must hold the largest size
in that sequence. On success, `*len` is the chopped length.
For roots, `1 <= N <= MAX_LEN`, and the trimmed degree `d` must not exceed
MAX_ORDER. The zero series is invalid. See the Rust specs in [`spec/`](../spec/)
for the range and error rules of each routine.

### Added functions

Each function below also has an `_f32` form. Each takes `detail` last.

| Function | Arguments before detail | Result and length rules |
|---|---|---|
| `rm_cheb_barycentric_derivative`, `rm_cheb_barycentric_derivative_first` | `values`, `x`, `out` | Scalar derivative; 1 to MAX_LEN values. |
| `rm_cheb_series_extrema` | `interval`, `coeffs`, `out`, `work` | out.len is 4: min location, min value, max location, max value. Work needs coeffs.len + d*d + 2*d, where d is the trimmed degree, at most MAX_ORDER. |
| `rm_cheb_series_quotient` | `a`, `b`, `coeffs`, `work` | Samples a/b; coeffs.len is n, 1 to MAX_LEN; work needs 2*n. A zero denominator gives InvalidInput at b. |
| `rm_cheb_series_compose` | `f`, `g`, `coeffs`, `work` | Samples f(g(x)); the same output and work rules apply. g must stay in [-1, 1]. |

For composition, core fields `a` and `b` select C arguments `f` and `g`.

### Gate example

[`capi/examples/example.c`](../capi/examples/example.c) constructs a series for
`exp(t)` on `[0, 1]`, evaluates and integrates it, finds the roots of
`T_2(x) - 0.5` on `[-1, 1]`, makes five f32 points, and decodes an error code.
Use this path in place of `prog.c` in the commands above. The gate builds it
with both libraries and compares each output with this block.

<!-- expected output of capi/examples/example.c -->
```text
adaptive: 0 11
value: 1.6487212707001275
integral: 1.7182818284590451
roots: 2 -0.86602540378443871 0.8660254037844386
points: -1 -0.707106769 0 0.707106769 1
error: 261 empty_slice 0 (kind 5)
field: coeffs
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
