# ricemath-cheb, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

The C library in `capi/` is a thin layer over the Rust crate. It has no formula of its own. Each result has the bits of the Rust result for the same inputs and callback values.

## Install

The library is in this repository. It is in no package registry, so build it from a checkout. Run from the repository root:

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

- Platforms: Linux, with a C99 compiler and Rust 1.85 or later. The commands above use Linux link flags.
- Include line: `#include "ricemath_cheb.h"`. The header is [`capi/include/ricemath_cheb.h`](https://github.com/ricemath/ricemath-cheb/blob/main/capi/include/ricemath_cheb.h).
- The header also works in C++. It has an `extern "C"` block.
- Names: `rm_cheb_<routine>` for `f64` (`double`) and `rm_cheb_<routine>_f32` for `f32` (`float`).

## Prebuilt archives

Prebuilt archives are on the [releases page](https://github.com/ricemath/ricemath-cheb/releases). A release is made for each `v*` or `c-v*` tag.

Each archive has this name: `ricemath-cheb-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`.

The shared library does not name its build folder. On Linux it has the SONAME `libricemath_cheb_capi.so`, and on macOS its install name is `@rpath/libricemath_cheb_capi.dylib`; a program finds it through an rpath or a standard folder, or with `-L` and `-l` at link time.

These archives are made. Use the normal archive first. It runs on every processor of its target.

| Archive name | Processor level | Use |
| --- | --- | --- |
| `ricemath-cheb-capi-<version>-<target>` | baseline | Recommended. Targets: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`. |
| `ricemath-cheb-capi-<version>-<target>-x86-64-v3` | x86-64-v3 | Only for `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`. Needs AVX2 and BMI2. |
| `ricemath-cheb-capi-<version>-<target>-x86-64-v4` | x86-64-v4 | Only for the same two targets. Needs AVX-512. |

The level archives are built with `-C target-feature=-fma`, so that no fused multiply-add changes a result bit. The release replays the results of the normal build through each level archive, and the bits are equal. A runner that has no AVX-512 builds the v4 archive but does not run it. The release text then has the line `<target> <level>: built and not run`.

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end shows `x86-64-v3 (supported, searched)` or `x86-64-v4 (supported, searched)` for each level that the processor has. A program stops with an illegal-instruction error on a processor below the level of its archive. When you are not sure, use the normal archive.

Each archive has the header `include/ricemath_cheb.h`, the shared and static libraries in `lib/`, and the license files.

Each release also has the file `SHA256SUMS.txt`. Download it with the archives. Then verify the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

## Quick start

A complete program that gets a result: [`capi/examples/example.c`](https://github.com/ricemath/ricemath-cheb/blob/main/capi/examples/example.c) builds a series for `exp(t)` on `[0, 1]`, reads it, finds its area, finds the roots of `T_2(x) - 0.5` on `[-1, 1]`, makes five `f32` points, and decodes an error code. Use this path in place of `prog.c` in the commands above.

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

A complete program that shows an error: an empty series is not valid. The code holds the kind and the argument. The detail holds the name of the argument.

```c
#include "ricemath_cheb.h"
#include <stdio.h>

int main(void)
{
    double value = 0;
    rm_cheb_error_detail detail;
    int32_t code = rm_cheb_eval_series((rm_cheb_slice){NULL, 0}, 0.3, &value, &detail);
    printf("code %d kind %d (%s) argument %d\n", (int)code, (int)rm_cheb_error_kind(code),
        rm_cheb_error_kind_name(code), (int)(code >> 8) - 1);
    printf("field %s\n", detail.field);
    return 0;
}
```

```text
code 261 kind 5 (empty_slice) argument 0
field coeffs
```

## Functions

Each function name below has the prefix `rm_cheb_`. Each function also has an `_f32` form.
Each numeric function returns an `int32_t` status and takes a final `rm_cheb_error_detail *detail` argument.
The caller gives all output lists and `work` lists. The library allocates nothing.
A pointer that may be null is marked in the Inputs table. A list is a `rm_cheb_slice` (`{const double *ptr; size_t len;}`, read only) or a `rm_cheb_slice_mut` (`{double *ptr; size_t len;}`, written by the function). The caller owns all memory. The library keeps nothing after the call. `len` counts elements, not bytes.
An interval is `rm_cheb_interval {double a; double b;}`. It needs finite ends and `a < b`.
The limits `MAX_LEN` = 4097 and `MAX_ORDER` = 256 appear in the tables as numbers.
Interval helpers of the Rust crate (`Interval::new` and the others) are not in the C library: pass an `rm_cheb_interval`.

| Function | Group |
|---|---|
| [`chebyshev_points_first`](#chebyshev_points_first) | Points |
| [`chebyshev_points_second`](#chebyshev_points_second) | Points |
| [`values_to_coeffs`](#values_to_coeffs) | Values and coefficients |
| [`coeffs_to_values`](#coeffs_to_values) | Values and coefficients |
| [`values_first_to_coeffs`](#values_first_to_coeffs) | Values and coefficients |
| [`coeffs_to_values_first`](#coeffs_to_values_first) | Values and coefficients |
| [`eval_series`](#eval_series) | Read a series |
| [`eval_series_on`](#eval_series_on) | Read a series |
| [`barycentric_weights_first`](#barycentric_weights_first) | Between points |
| [`barycentric_weights_second`](#barycentric_weights_second) | Between points |
| [`barycentric_eval`](#barycentric_eval) | Between points |
| [`barycentric_eval_first`](#barycentric_eval_first) | Between points |
| [`from_fn`](#from_fn) | Build a series |
| [`from_fn_adaptive`](#from_fn_adaptive) | Build a series |
| [`derivative`](#derivative) | Slope and area |
| [`integral`](#integral) | Slope and area |
| [`definite_integral`](#definite_integral) | Slope and area |
| [`series_add`](#series_add) | Series algebra |
| [`series_multiply`](#series_multiply) | Series algebra |
| [`series_multiply_x`](#series_multiply_x) | Series algebra |
| [`series_from_monomial`](#series_from_monomial) | Series algebra |
| [`series_to_monomial`](#series_to_monomial) | Series algebra |
| [`derivative_at`](#derivative_at) | Slope and area |
| [`derivative_n`](#derivative_n) | Slope and area |
| [`integral_between`](#integral_between) | Slope and area |
| [`clenshaw_curtis_weights`](#clenshaw_curtis_weights) | Slope and area |
| [`fejer_weights`](#fejer_weights) | Slope and area |
| [`barycentric_derivative`](#barycentric_derivative) | Between points |
| [`barycentric_derivative_first`](#barycentric_derivative_first) | Between points |
| [`series_extrema`](#series_extrema) | Roots and eigenvalues |
| [`series_quotient`](#series_quotient) | Series algebra |
| [`series_compose`](#series_compose) | Series algebra |
| [`roots`](#roots) | Roots and eigenvalues |
| [`hessenberg_eigenvalues`](#hessenberg_eigenvalues) | Roots and eigenvalues |

### `chebyshev_points_first`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:**

```c
int32_t rm_cheb_chebyshev_points_first(
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_chebyshev_points_first`. Single precision: `rm_cheb_chebyshev_points_first_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_cheb_slice_mut` | function value | receives the points | `len` 1 to 4097 |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds `len` points in the range -1 to 1.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double out[4] = {0};
int32_t status = rm_cheb_chebyshev_points_first((rm_cheb_slice_mut){out, 4}, NULL);
printf("%d %.6g %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2], out[3]);
```

```text
0 -0.92388 -0.382683 0.382683 0.92388
```

- **Method:** Point k of n is cos((2k+1)π/(2n)), the first-kind Chebyshev points.

### `chebyshev_points_second`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:**

```c
int32_t rm_cheb_chebyshev_points_second(
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_chebyshev_points_second`. Single precision: `rm_cheb_chebyshev_points_second_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_cheb_slice_mut` | function value | receives the points | `len` 1 to 4097 |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds `len` points in the range -1 to 1.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double out[5] = {0};
int32_t status = rm_cheb_chebyshev_points_second((rm_cheb_slice_mut){out, 5}, NULL);
printf("%d %.6g %.6g %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2], out[3], out[4]);
```

```text
0 -1 -0.707107 0 0.707107 1
```

- **Method:** Point k of n is cos(kπ/(n-1)), the second-kind Chebyshev points.

### `values_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:**

```c
int32_t rm_cheb_values_to_coeffs(
    rm_cheb_slice values,
    rm_cheb_slice_mut coeffs,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_values_to_coeffs`. Single precision: `rm_cheb_values_to_coeffs_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | function value | the input list | `len` 1 to 4097 |
| `coeffs` | `rm_cheb_slice_mut` | function value | receives the output list | `len` equals the input `len` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. The output list holds the result.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double in[3] = {1, 2, 3};
double out[3] = {0};
int32_t status = rm_cheb_values_to_coeffs((rm_cheb_slice){in, 3}, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 2 1 0
```

- **Method:** A discrete cosine transform between the readings at the second-kind points and the Chebyshev coefficients.

### `coeffs_to_values`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:**

```c
int32_t rm_cheb_coeffs_to_values(
    rm_cheb_slice coeffs,
    rm_cheb_slice_mut values,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_coeffs_to_values`. Single precision: `rm_cheb_coeffs_to_values_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | function value | the input list | `len` 1 to 4097 |
| `values` | `rm_cheb_slice_mut` | function value | receives the output list | `len` equals the input `len` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. The output list holds the result.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double in[3] = {1, 2, 3};
double out[3] = {0};
int32_t status = rm_cheb_coeffs_to_values((rm_cheb_slice){in, 3}, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 2 -2 6
```

- **Method:** A discrete cosine transform between the readings at the second-kind points and the Chebyshev coefficients.

### `values_first_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:**

```c
int32_t rm_cheb_values_first_to_coeffs(
    rm_cheb_slice values,
    rm_cheb_slice_mut coeffs,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_values_first_to_coeffs`. Single precision: `rm_cheb_values_first_to_coeffs_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | function value | the input list | `len` 1 to 4097 |
| `coeffs` | `rm_cheb_slice_mut` | function value | receives the output list | `len` equals the input `len` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. The output list holds the result.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double in[3] = {1, 2, 3};
double out[3] = {0};
int32_t status = rm_cheb_values_first_to_coeffs((rm_cheb_slice){in, 3}, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 2 1.1547 2.96059e-16
```

- **Method:** A discrete cosine transform between the readings at the first-kind points and the Chebyshev coefficients.

### `coeffs_to_values_first`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:**

```c
int32_t rm_cheb_coeffs_to_values_first(
    rm_cheb_slice coeffs,
    rm_cheb_slice_mut values,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_coeffs_to_values_first`. Single precision: `rm_cheb_coeffs_to_values_first_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | function value | the input list | `len` 1 to 4097 |
| `values` | `rm_cheb_slice_mut` | function value | receives the output list | `len` equals the input `len` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. The output list holds the result.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double in[3] = {1, 2, 3};
double out[3] = {0};
int32_t status = rm_cheb_coeffs_to_values_first((rm_cheb_slice){in, 3}, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 0.767949 -2 4.23205
```

- **Method:** A discrete cosine transform between the readings at the first-kind points and the Chebyshev coefficients.

### `eval_series`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:**

```c
int32_t rm_cheb_eval_series(
    rm_cheb_slice coeffs,
    double x,
    double *out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_eval_series`. Single precision: `rm_cheb_eval_series_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `x` | `double` | your variable | the point | finite, normally -1 to 1 |
| `out` | `double *` | function value | receives the value | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `*out` holds the value on success.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double value = 0;
int32_t status = rm_cheb_eval_series((rm_cheb_slice){coeffs, 3}, 1.0, &value, NULL);
printf("%d %.6g\n", (int)status, value);
```

```text
0 6
```

- **Method:** The Clenshaw recurrence.

### `eval_series_on`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:**

```c
int32_t rm_cheb_eval_series_on(
    rm_cheb_interval interval,
    rm_cheb_slice coeffs,
    double t,
    double *out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_eval_series_on`. Single precision: `rm_cheb_eval_series_on_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `t` | `double` | your variable | the point | finite, normally a to b |
| `out` | `double *` | function value | receives the value | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `*out` holds the value on success.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double value = 0;
int32_t status = rm_cheb_eval_series_on((rm_cheb_interval){0, 2}, (rm_cheb_slice){coeffs, 3}, 1.0, &value, NULL);
printf("%d %.6g\n", (int)status, value);
```

```text
0 -2
```

- **Method:** Moves t to the range -1 to 1, then uses the Clenshaw recurrence.

### `eval_series_batch`

- **In plain words:** Tells you the value of a series at each point of a list. Use it for each row of a table.
- **Call:**

```c
int32_t rm_cheb_eval_series_batch(
    rm_cheb_slice coeffs,
    rm_cheb_slice xs,
    rm_cheb_slice_mut out,
    size_t *bad_index,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_eval_series_batch`. It has no single precision form.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `xs` | `rm_cheb_slice` | none | the points | finite, normally -1 to 1 |
| `out` | `rm_cheb_slice_mut` | function value | receives one value for each point | `len` equal to the point list |
| `bad_index` | `size_t *` | none | receives the first index of an invalid point | may be null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. Each element of `out` has the bits of the plain function. A point that is NaN or infinite gets NaN, the other points are done, and the status is `invalid_input`.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: `coeffs` has no numbers. Give at least one number.
  - `too_large`: `coeffs` is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `length_mismatch`: `out.len` is not the length of the point list. Give lists of the same length.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double pts[2] = {1.0, 0.0};
double out[2] = {0, 0};
int32_t status = rm_cheb_eval_series_batch((rm_cheb_slice){coeffs, 3}, (rm_cheb_slice){pts, 2}, (rm_cheb_slice_mut){out, 2}, NULL, NULL);
printf("%d %.6g %.6g\n", (int)status, out[0], out[1]);
```

```text
0 6 -2
```

- **Method:** Calls the plain function for each point.

### `eval_series_on_batch`

- **In plain words:** Tells you the value of a series at each point of a list on your own interval. Use it for each row of a table.
- **Call:**

```c
int32_t rm_cheb_eval_series_on_batch(
    rm_cheb_interval interval,
    rm_cheb_slice coeffs,
    rm_cheb_slice ts,
    rm_cheb_slice_mut out,
    size_t *bad_index,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_eval_series_on_batch`. It has no single precision form.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `ts` | `rm_cheb_slice` | your variable | the points | finite, normally a to b |
| `out` | `rm_cheb_slice_mut` | function value | receives one value for each point | `len` equal to the point list |
| `bad_index` | `size_t *` | none | receives the first index of an invalid point | may be null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. Each element of `out` has the bits of the plain function. A point that is NaN or infinite gets NaN, the other points are done, and the status is `invalid_input`.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: `coeffs` has no numbers. Give at least one number.
  - `too_large`: `coeffs` is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `length_mismatch`: `out.len` is not the length of the point list. Give lists of the same length.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double pts[2] = {1.0, 2.0};
double out[2] = {0, 0};
int32_t status = rm_cheb_eval_series_on_batch((rm_cheb_interval){0, 2}, (rm_cheb_slice){coeffs, 3}, (rm_cheb_slice){pts, 2}, (rm_cheb_slice_mut){out, 2}, NULL, NULL);
printf("%d %.6g %.6g\n", (int)status, out[0], out[1]);
```

```text
0 -2 6
```

- **Method:** Calls the plain function for each point.

### `barycentric_weights_first`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:**

```c
int32_t rm_cheb_barycentric_weights_first(
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_barycentric_weights_first`. Single precision: `rm_cheb_barycentric_weights_first_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_cheb_slice_mut` | function value | receives the weights | `len` 1 to 4097 |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds `len` weights.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double out[4] = {0};
int32_t status = rm_cheb_barycentric_weights_first((rm_cheb_slice_mut){out, 4}, NULL);
printf("%d %.6g %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2], out[3]);
```

```text
0 0.382683 -0.92388 0.92388 -0.382683
```

- **Method:** The weights of the barycentric formula for the first-kind points.

### `barycentric_weights_second`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:**

```c
int32_t rm_cheb_barycentric_weights_second(
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_barycentric_weights_second`. Single precision: `rm_cheb_barycentric_weights_second_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_cheb_slice_mut` | function value | receives the weights | `len` 1 to 4097 |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds `len` weights.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double out[4] = {0};
int32_t status = rm_cheb_barycentric_weights_second((rm_cheb_slice_mut){out, 4}, NULL);
printf("%d %.6g %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2], out[3]);
```

```text
0 0.5 -1 1 -0.5
```

- **Method:** The weights of the barycentric formula for the second-kind points.

### `barycentric_eval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:**

```c
int32_t rm_cheb_barycentric_eval(
    rm_cheb_slice values,
    double x,
    double *out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_barycentric_eval`. Single precision: `rm_cheb_barycentric_eval_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | function value | the readings at the second-kind points | `len` 1 to 4097 |
| `x` | `double` | range -1 to 1 | the point | finite, normally -1 to 1 |
| `out` | `double *` | function value | receives the value | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `*out` holds the value on success.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double values[3] = {1, 2, 3};
double value = 0;
int32_t status = rm_cheb_barycentric_eval((rm_cheb_slice){values, 3}, 0.5, &value, NULL);
printf("%d %.6g\n", (int)status, value);
```

```text
0 2.5
```

- **Method:** The barycentric interpolation formula.

### `barycentric_eval_first`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:**

```c
int32_t rm_cheb_barycentric_eval_first(
    rm_cheb_slice values,
    double x,
    double *out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_barycentric_eval_first`. Single precision: `rm_cheb_barycentric_eval_first_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | function value | the readings at the first-kind points | `len` 1 to 4097 |
| `x` | `double` | range -1 to 1 | the point | finite, normally -1 to 1 |
| `out` | `double *` | function value | receives the value | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `*out` holds the value on success.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double values[3] = {1, 2, 3};
double value = 0;
int32_t status = rm_cheb_barycentric_eval_first((rm_cheb_slice){values, 3}, 0.5, &value, NULL);
printf("%d %.6g\n", (int)status, value);
```

```text
0 2.57735
```

- **Method:** The barycentric interpolation formula.

### `from_fn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:**

```c
int32_t rm_cheb_from_fn(
    rm_cheb_fn f,
    void *ctx,
    rm_cheb_interval interval,
    rm_cheb_slice_mut coeffs,
    rm_cheb_slice_mut work,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_from_fn`. Single precision: `rm_cheb_from_fn_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_cheb_fn` | your variable in, function value out | the function to sample | not null; returns a finite number |
| `ctx` | `void *` | none | passed to `f` unchanged | may be null |
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `coeffs` | `rm_cheb_slice_mut` | function value | receives the series numbers | `len` 1 to 4097 |
| `work` | `rm_cheb_slice_mut` | none | spare list for the function; its contents after the call are not defined | `len` at least that of `coeffs` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `coeffs` holds `len` series numbers.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `invalid_input`: the function returns NaN or infinite. Fix the function so that it returns finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** a complete program.

```c
#include "ricemath_cheb.h"
#include <math.h>
#include <stdio.h>

static double exponential(double t, void *ctx)
{
    (void)ctx;
    return exp(t);
}

int main(void)
{
    double coeffs[4] = {0};
    double work[4] = {0};
    int32_t status = rm_cheb_from_fn(exponential, NULL, (rm_cheb_interval){0, 1},
        (rm_cheb_slice_mut){coeffs, 4}, (rm_cheb_slice_mut){work, 4}, NULL);
    printf("%d %.6g %.6g %.6g %.6g\n", (int)status, coeffs[0], coeffs[1], coeffs[2], coeffs[3]);
    return 0;
}
```

```text
0 1.75339 0.850419 0.105752 0.0087221
```

- **Method:** Reads the function at the second-kind points of the interval, then transforms the readings to series numbers.

### `from_fn_adaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:**

```c
int32_t rm_cheb_from_fn_adaptive(
    rm_cheb_fn f,
    void *ctx,
    rm_cheb_interval interval,
    double tol,
    rm_cheb_slice_mut coeffs,
    rm_cheb_slice_mut work,
    size_t *len,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_from_fn_adaptive`. Single precision: `rm_cheb_from_fn_adaptive_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_cheb_fn` | your variable in, function value out | the function to sample | not null; returns a finite number |
| `ctx` | `void *` | none | passed to `f` unchanged | may be null |
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `tol` | `double` | same unit as the function | the error that you accept | finite, 0 < tol < 1 |
| `coeffs` | `rm_cheb_slice_mut` | function value | receives the series numbers | `len` at least 33 (capacity) |
| `work` | `rm_cheb_slice_mut` | none | spare list for the function; its contents after the call are not defined | `len` large enough for the largest size tried |
| `len` | `size_t *` | count | receives the number of series numbers kept | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. The first `*len` numbers of `coeffs` are the result.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `invalid_input`: the function returns NaN or infinite. Fix the function so that it returns finite numbers.
  - `no_convergence`: the series is not resolved at the largest size. Give a looser `tol`, a larger `cap`, or a smoother function.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** a complete program.

```c
#include "ricemath_cheb.h"
#include <math.h>
#include <stdio.h>

static double exponential(double t, void *ctx)
{
    (void)ctx;
    return exp(t);
}

int main(void)
{
    double coeffs[65] = {0};
    double work[65] = {0};
    size_t len = 0;
    int32_t status = rm_cheb_from_fn_adaptive(exponential, NULL, (rm_cheb_interval){0, 1}, 1e-14,
        (rm_cheb_slice_mut){coeffs, 65}, (rm_cheb_slice_mut){work, 65}, &len, NULL);
    printf("%d %zu\n", (int)status, len);
    return 0;
}
```

```text
0 11
```

- **Method:** Tries 17, 33, 65 and more points. It stops when the last numbers fall below the tolerance, then removes them.

### `derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:**

```c
int32_t rm_cheb_derivative(
    rm_cheb_interval interval,
    rm_cheb_slice coeffs,
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_derivative`. Single precision: `rm_cheb_derivative_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `out` | `rm_cheb_slice_mut` | function value | receives the series of the slope | `len` equals that of `coeffs` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds the new series.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double out[3] = {0};
int32_t status = rm_cheb_derivative((rm_cheb_interval){0, 2}, (rm_cheb_slice){coeffs, 3}, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 2 12 0
```

- **Method:** The recurrence for the derivative of a Chebyshev series, scaled to the interval.

### `integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:**

```c
int32_t rm_cheb_integral(
    rm_cheb_interval interval,
    rm_cheb_slice coeffs,
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_integral`. Single precision: `rm_cheb_integral_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `out` | `rm_cheb_slice_mut` | function value | receives the running-area series | `len` equals that of `coeffs` plus 1 |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds the new series.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double out[4] = {0};
int32_t status = rm_cheb_integral((rm_cheb_interval){0, 2}, (rm_cheb_slice){coeffs, 3}, (rm_cheb_slice_mut){out, 4}, NULL);
printf("%d %.6g %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2], out[3]);
```

```text
0 -0.5 -0.5 0.5 0.5
```

- **Method:** The recurrence for the integral of a Chebyshev series, scaled to the interval. The area is zero at the left end.

### `definite_integral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:**

```c
int32_t rm_cheb_definite_integral(
    rm_cheb_interval interval,
    rm_cheb_slice coeffs,
    double *out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_definite_integral`. Single precision: `rm_cheb_definite_integral_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `out` | `double *` | function value times your variable | receives the area | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `*out` holds the area on success.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double area = 0;
int32_t status = rm_cheb_definite_integral((rm_cheb_interval){0, 2}, (rm_cheb_slice){coeffs, 3}, &area, NULL);
printf("%d %.6g\n", (int)status, area);
```

```text
0 0
```

- **Method:** The integral of each Chebyshev term has a closed form. The function sums them.

### `series_add`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:**

```c
int32_t rm_cheb_series_add(
    rm_cheb_slice a,
    rm_cheb_slice b,
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_series_add`. Single precision: `rm_cheb_series_add_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `rm_cheb_slice` | function value | the first series | `len` 1 to 4097 |
| `b` | `rm_cheb_slice` | function value | the second series | `len` 1 to 4097 |
| `out` | `rm_cheb_slice_mut` | function value | receives the sum | `len` equals the longer input `len` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds the sum.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double a[3] = {1, 2, 3};
double b[2] = {10, 20};
double out[3] = {0};
int32_t status = rm_cheb_series_add((rm_cheb_slice){a, 3}, (rm_cheb_slice){b, 2}, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 11 22 3
```

- **Method:** Adds the series numbers of the same order.

### `series_multiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:**

```c
int32_t rm_cheb_series_multiply(
    rm_cheb_slice a,
    rm_cheb_slice b,
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_series_multiply`. Single precision: `rm_cheb_series_multiply_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `rm_cheb_slice` | function value | the first series | `len` 1 to 4097 |
| `b` | `rm_cheb_slice` | function value | the second series | `len` 1 to 4097 |
| `out` | `rm_cheb_slice_mut` | function value | receives the product, cut to `out.len` | `len` 1 to 4097 |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds the product.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double a[2] = {1, 2};
double b[2] = {3, 4};
double out[3] = {0};
int32_t status = rm_cheb_series_multiply((rm_cheb_slice){a, 2}, (rm_cheb_slice){b, 2}, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 7 10 4
```

- **Method:** The product of two Chebyshev series, with the rule T_i T_j = (T_(i+j) + T_|i-j|)/2.

### `series_multiply_x`

- **In plain words:** Multiplies a series by x. Use it to build a series term by term. The result has one more number than the input.
- **Call:**

```c
int32_t rm_cheb_series_multiply_x(
    rm_cheb_slice coeffs,
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_series_multiply_x`. Single precision: `rm_cheb_series_multiply_x_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `out` | `rm_cheb_slice_mut` | function value | receives the new series | `len` equals that of `coeffs` plus 1 |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds the new series.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double out[4] = {0};
int32_t status = rm_cheb_series_multiply_x((rm_cheb_slice){coeffs, 3}, (rm_cheb_slice_mut){out, 4}, NULL);
printf("%d %.6g %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2], out[3]);
```

```text
0 1 2.5 1 1.5
```

- **Method:** Uses x T_k = (T_(k+1) + T_(k-1))/2.

### `series_from_monomial`

- **In plain words:** Turns the numbers of an ordinary polynomial (1, x, x squared, and so on) into the numbers of the same curve as a Chebyshev series.
- **Call:**

```c
int32_t rm_cheb_series_from_monomial(
    rm_cheb_slice a,
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_series_from_monomial`. Single precision: `rm_cheb_series_from_monomial_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `rm_cheb_slice` | function value | polynomial numbers, order 0 first | `len` 1 to 4097 |
| `out` | `rm_cheb_slice_mut` | function value | receives the series numbers | `len` equals that of `a` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds the series.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double a[3] = {1, 2, 3};
double out[3] = {0};
int32_t status = rm_cheb_series_from_monomial((rm_cheb_slice){a, 3}, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 2.5 2 1.5
```

- **Method:** Rewrites each power of x as a sum of Chebyshev terms and adds them.

### `series_to_monomial`

- **In plain words:** Turns the numbers of a Chebyshev series into the numbers of the same curve as an ordinary polynomial (1, x, x squared, and so on).
- **Call:**

```c
int32_t rm_cheb_series_to_monomial(
    rm_cheb_slice coeffs,
    rm_cheb_slice_mut out,
    rm_cheb_slice_mut work,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_series_to_monomial`. Single precision: `rm_cheb_series_to_monomial_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `out` | `rm_cheb_slice_mut` | function value | receives the polynomial numbers | `len` equals that of `coeffs` |
| `work` | `rm_cheb_slice_mut` | none | spare list for the function; its contents after the call are not defined | `len` at least 2 times that of `coeffs` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds the polynomial numbers.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double out[3] = {0};
double work[6] = {0};
int32_t status = rm_cheb_series_to_monomial((rm_cheb_slice){coeffs, 3}, (rm_cheb_slice_mut){out, 3}, (rm_cheb_slice_mut){work, 6}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 -2 2 6
```

- **Method:** Rewrites each Chebyshev term as a sum of powers of x and adds them.

### `derivative_at`

- **In plain words:** Tells you the slope of a curve at one point of your own interval. Use it when you need the slope at one place, not a whole series.
- **Call:**

```c
int32_t rm_cheb_derivative_at(
    rm_cheb_interval interval,
    rm_cheb_slice coeffs,
    double t,
    double *out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_derivative_at`. Single precision: `rm_cheb_derivative_at_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `t` | `double` | your variable | the point | finite |
| `out` | `double *` | function value per your variable | receives the slope | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `*out` holds the slope on success.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double slope = 0;
int32_t status = rm_cheb_derivative_at((rm_cheb_interval){0, 2}, (rm_cheb_slice){coeffs, 3}, 1.0, &slope, NULL);
printf("%d %.6g\n", (int)status, slope);
```

```text
0 2
```

- **Method:** Takes the derivative series, then reads it at t with the Clenshaw recurrence.

### `derivative_n`

- **In plain words:** Gives you the series of the m-th slope of a curve. Use it for the second slope (how fast the slope changes) and higher ones.
- **Call:**

```c
int32_t rm_cheb_derivative_n(
    rm_cheb_interval interval,
    rm_cheb_slice coeffs,
    size_t m,
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_derivative_n`. Single precision: `rm_cheb_derivative_n_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `m` | `size_t` | count | which derivative | 0 to 256 |
| `out` | `rm_cheb_slice_mut` | function value | receives the series | `len` equals that of `coeffs` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds the series of the m-th derivative.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double out[3] = {0};
int32_t status = rm_cheb_derivative_n((rm_cheb_interval){0, 2}, (rm_cheb_slice){coeffs, 3}, 2, (rm_cheb_slice_mut){out, 3}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 12 0 0
```

- **Method:** Takes the derivative series m times.

### `integral_between`

- **In plain words:** Tells you the area under a curve between two points that you choose. Use it when you want the area of a part of the interval.
- **Call:**

```c
int32_t rm_cheb_integral_between(
    rm_cheb_interval interval,
    rm_cheb_slice coeffs,
    double u,
    double v,
    double *out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_integral_between`. Single precision: `rm_cheb_integral_between_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `u` | `double` | your variable | start of the part | finite |
| `v` | `double` | your variable | end of the part | finite |
| `out` | `double *` | function value times your variable | receives the area | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `*out` holds the area on success.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {1, 2, 3};
double area = 0;
int32_t status = rm_cheb_integral_between((rm_cheb_interval){0, 2}, (rm_cheb_slice){coeffs, 3}, 0.0, 1.0, &area, NULL);
printf("%d %.6g\n", (int)status, area);
```

```text
0 -1
```

- **Method:** Builds the integral series, reads it at v and at u, and subtracts.

### `clenshaw_curtis_weights`

- **In plain words:** Gives you the fixed weights of the Clenshaw-Curtis area rule for n points. Multiply them with n readings and add to get the area under a curve on the range -1 to 1.
- **Call:**

```c
int32_t rm_cheb_clenshaw_curtis_weights(
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_clenshaw_curtis_weights`. Single precision: `rm_cheb_clenshaw_curtis_weights_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_cheb_slice_mut` | function value | receives the weights | `len` 1 to 4097 |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds `len` weights.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double out[4] = {0};
int32_t status = rm_cheb_clenshaw_curtis_weights((rm_cheb_slice_mut){out, 4}, NULL);
printf("%d %.6g %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2], out[3]);
```

```text
0 0.111111 0.888889 0.888889 0.111111
```

- **Method:** The weights of the Clenshaw-Curtis rule.

### `fejer_weights`

- **In plain words:** Gives you the fixed weights of the Fejér area rule for n points. Multiply them with n readings and add to get the area under a curve on the range -1 to 1.
- **Call:**

```c
int32_t rm_cheb_fejer_weights(
    rm_cheb_slice_mut out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_fejer_weights`. Single precision: `rm_cheb_fejer_weights_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `rm_cheb_slice_mut` | function value | receives the weights | `len` 1 to 4097 |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds `len` weights.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double out[4] = {0};
int32_t status = rm_cheb_fejer_weights((rm_cheb_slice_mut){out, 4}, NULL);
printf("%d %.6g %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2], out[3]);
```

```text
0 0.264298 0.735702 0.735702 0.264298
```

- **Method:** The weights of the Fejér rule.

### `barycentric_derivative`

- **In plain words:** Tells you the slope of a curve at one point, straight from readings at the second-kind points, with no series. The slope is for the range -1 to 1.
- **Call:**

```c
int32_t rm_cheb_barycentric_derivative(
    rm_cheb_slice values,
    double x,
    double *out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_barycentric_derivative`. Single precision: `rm_cheb_barycentric_derivative_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | function value | the readings at the second-kind points | `len` 1 to 4097 |
| `x` | `double` | range -1 to 1 | the point | finite, normally -1 to 1 |
| `out` | `double *` | function value per unit of the range -1 to 1 | receives the slope | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `*out` holds the slope on success.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double values[3] = {1, 2, 3};
double slope = 0;
int32_t status = rm_cheb_barycentric_derivative((rm_cheb_slice){values, 3}, 0.5, &slope, NULL);
printf("%d %.6g\n", (int)status, slope);
```

```text
0 1
```

- **Method:** The derivative of the barycentric interpolation formula.

### `barycentric_derivative_first`

- **In plain words:** Tells you the slope of a curve at one point, straight from readings at the first-kind points, with no series. The slope is for the range -1 to 1.
- **Call:**

```c
int32_t rm_cheb_barycentric_derivative_first(
    rm_cheb_slice values,
    double x,
    double *out,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_barycentric_derivative_first`. Single precision: `rm_cheb_barycentric_derivative_first_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | function value | the readings at the first-kind points | `len` 1 to 4097 |
| `x` | `double` | range -1 to 1 | the point | finite, normally -1 to 1 |
| `out` | `double *` | function value per unit of the range -1 to 1 | receives the slope | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `*out` holds the slope on success.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double values[3] = {1, 2, 3};
double slope = 0;
int32_t status = rm_cheb_barycentric_derivative_first((rm_cheb_slice){values, 3}, 0.5, &slope, NULL);
printf("%d %.6g\n", (int)status, slope);
```

```text
0 1.1547
```

- **Method:** The derivative of the barycentric interpolation formula.

### `series_extrema`

- **In plain words:** Finds the lowest and the highest value of a curve on its interval. Use it to find the range of a function.
- **Call:**

```c
int32_t rm_cheb_series_extrema(
    rm_cheb_interval interval,
    rm_cheb_slice coeffs,
    rm_cheb_slice_mut out,
    rm_cheb_slice_mut work,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_series_extrema`. Single precision: `rm_cheb_series_extrema_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `out` | `rm_cheb_slice_mut` | function value | receives 4 numbers: place of the minimum, minimum value, place of the maximum, maximum value | `len` 4 |
| `work` | `rm_cheb_slice_mut` | none | spare list for the function; its contents after the call are not defined | `len` at least `coeffs.len + d*d + 2*d`, where d is the degree after trailing zeros are removed (at most 256) |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `out` holds the 4 numbers.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {0, 0, 1};
double out[4] = {0};
double work[100] = {0};
int32_t status = rm_cheb_series_extrema((rm_cheb_interval){-1, 1}, (rm_cheb_slice){coeffs, 3}, (rm_cheb_slice_mut){out, 4}, (rm_cheb_slice_mut){work, 100}, NULL);
printf("%d %.6g %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2], out[3]);
```

```text
0 0 -1 -1 1
```

- **Method:** Compares the values at the ends with the values at the roots of the derivative.

### `series_quotient`

- **In plain words:** Divides one curve by another and gives you the series of the answer. Use it when you know both series and the second curve is never zero.
- **Call:**

```c
int32_t rm_cheb_series_quotient(
    rm_cheb_slice a,
    rm_cheb_slice b,
    rm_cheb_slice_mut coeffs,
    rm_cheb_slice_mut work,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_series_quotient`. Single precision: `rm_cheb_series_quotient_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `rm_cheb_slice` | function value | series of the top curve | `len` 1 to 4097 |
| `b` | `rm_cheb_slice` | function value | series of the bottom curve | `len` 1 to 4097 |
| `coeffs` | `rm_cheb_slice_mut` | function value | receives the series of the answer | `len` 1 to 4097 |
| `work` | `rm_cheb_slice_mut` | none | spare list for the function; its contents after the call are not defined | `len` at least 2 times that of `coeffs` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `coeffs` holds the series.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `b` is zero at a sample point. Give a bottom series that is never zero.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double a[3] = {2, 0, 0};
double b[3] = {1, 0.5, 0};
double out[3] = {0};
double work[6] = {0};
int32_t status = rm_cheb_series_quotient((rm_cheb_slice){a, 3}, (rm_cheb_slice){b, 3}, (rm_cheb_slice_mut){out, 3}, (rm_cheb_slice_mut){work, 6}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 2.33333 -1.33333 0.333333
```

- **Method:** Reads both series at the Chebyshev points, divides the readings and transforms the answer back to series numbers.

### `series_compose`

- **In plain words:** Puts one curve inside another: it gives you the series of f(g(x)). Use it when the output of one curve feeds the input of the next.
- **Call:**

```c
int32_t rm_cheb_series_compose(
    rm_cheb_slice f,
    rm_cheb_slice g,
    rm_cheb_slice_mut coeffs,
    rm_cheb_slice_mut work,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_series_compose`. Single precision: `rm_cheb_series_compose_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_cheb_slice` | function value | series of the outer curve | `len` 1 to 4097 |
| `g` | `rm_cheb_slice` | function value | series of the inner curve; its values must stay in the range -1 to 1 | `len` 1 to 4097 |
| `coeffs` | `rm_cheb_slice_mut` | function value | receives the series of the answer | `len` 1 to 4097 |
| `work` | `rm_cheb_slice_mut` | none | spare list for the function; its contents after the call are not defined | `len` at least 2 times that of `coeffs` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `coeffs` holds the series.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `g` leaves the range -1 to 1. Scale `g` into the range -1 to 1.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double f[2] = {0, 1};
double g[2] = {0, 0.5};
double out[3] = {0};
double work[6] = {0};
int32_t status = rm_cheb_series_compose((rm_cheb_slice){f, 2}, (rm_cheb_slice){g, 2}, (rm_cheb_slice_mut){out, 3}, (rm_cheb_slice_mut){work, 6}, NULL);
printf("%d %.6g %.6g %.6g\n", (int)status, out[0], out[1], out[2]);
```

```text
0 0 0.5 0
```

- **Method:** Reads g at the Chebyshev points, reads f at those values, and transforms the readings to series numbers.

### `roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:**

```c
int32_t rm_cheb_roots(
    rm_cheb_interval interval,
    rm_cheb_slice coeffs,
    rm_cheb_slice_mut out,
    rm_cheb_slice_mut work,
    size_t *count,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_roots`. Single precision: `rm_cheb_roots_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | `rm_cheb_interval` | your variable | the interval, `{a, b}` | finite ends, a < b |
| `coeffs` | `rm_cheb_slice` | function value | the series numbers, order 0 first | `len` 1 to 4097 |
| `out` | `rm_cheb_slice_mut` | function value | receives the roots | `len` at least d, the degree after trailing zeros are removed (at most 256) |
| `work` | `rm_cheb_slice_mut` | none | spare list for the function; its contents after the call are not defined | `len` at least `d*d + 2*d` |
| `count` | `size_t *` | count | receives the number of roots found | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. The first `*count` numbers of `out` are the roots.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `invalid_input`: the series is the zero series, or its degree after trailing zeros are removed is above 256. Give a series that is not zero and has degree 256 or less.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double coeffs[3] = {-0.5, 0, 1};
double out[2] = {0};
double work[8] = {0};
size_t count = 0;
int32_t status = rm_cheb_roots((rm_cheb_interval){-1, 1}, (rm_cheb_slice){coeffs, 3}, (rm_cheb_slice_mut){out, 2}, (rm_cheb_slice_mut){work, 8}, &count, NULL);
printf("%d %zu %.6g %.6g\n", (int)status, count, out[0], out[1]);
```

```text
0 2 -0.866025 0.866025
```

- **Method:** Finds the eigenvalues of the colleague matrix of the series.

### `hessenberg_eigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:**

```c
int32_t rm_cheb_hessenberg_eigenvalues(
    rm_cheb_slice_mut h,
    size_t n,
    rm_cheb_slice_mut re,
    rm_cheb_slice_mut im,
    rm_cheb_error_detail *detail);
```

  The full name is `rm_cheb_hessenberg_eigenvalues`. Single precision: `rm_cheb_hessenberg_eigenvalues_f32` takes `float` and the `_f32` structs (`rm_cheb_slice_f32` and the others).

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | `rm_cheb_slice_mut` | function value | the n by n table, row by row; the function changes it | `len` n*n; zeros below the first lower diagonal |
| `n` | `size_t` | count | the size of the table | 1 to 256 |
| `re` | `rm_cheb_slice_mut` | function value | receives the real parts | `len` n |
| `im` | `rm_cheb_slice_mut` | function value | receives the imaginary parts | `len` n |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** the function returns an `int32_t` status. 0 means success. `re` and `im` hold the n eigenvalues.
- **Errors:** the function returns a nonzero code. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `no_convergence`: the iteration did not converge. Give a looser `tol`, a larger `cap`, or a smoother function.
  - `null_pointer`: a required pointer is null while its `len` is more than 0. Give a real pointer.
  - `slice_too_short`: `work` or an output list is shorter than the limit in the Inputs table. Give a longer list.
- **Example:** the code is the body of `main`, after `#include "ricemath_cheb.h"`, `<math.h>` and `<stdio.h>`. The first printed number is the status.

```c
double h[4] = {2, 1, 0, 3};
double re[2] = {0};
double im[2] = {0};
int32_t status = rm_cheb_hessenberg_eigenvalues((rm_cheb_slice_mut){h, 4}, 2, (rm_cheb_slice_mut){re, 2}, (rm_cheb_slice_mut){im, 2}, NULL);
printf("%d %.6g %.6g %.6g %.6g\n", (int)status, re[0], re[1], im[0], im[1]);
```

```text
0 2 3 0 0
```

- **Method:** The shifted QR iteration (Francis).

### `values_to_coeffs_fast`

- **In plain words:** Same as `values_to_coeffs`, computed by a fast transform.
- **Call:**

```c
int32_t rm_cheb_values_to_coeffs_fast(rm_cheb_slice values, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
```

  Single precision: `rm_cheb_values_to_coeffs_fast_f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | function value | the input list | `len` at least 1 |
| `coeffs` | `rm_cheb_slice_mut` | function value | receives the output list | `len` equals the input `len` |
| `work` | `rm_cheb_slice_mut` | function value | scratch storage | `len` at least the result of `rm_cheb_fast_work_len` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** 0 means success. The output list holds the result.
- **Errors:** the function returns a nonzero code. Read the name with `rm_cheb_error_kind`; for a bad `std_dev` the error detail names `std_dev`.


### `values_first_to_coeffs_fast`

- **In plain words:** Same as `values_first_to_coeffs`, computed by a fast transform.
- **Call:**

```c
int32_t rm_cheb_values_first_to_coeffs_fast(rm_cheb_slice values, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
```

  Single precision: `rm_cheb_values_first_to_coeffs_fast_f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | function value | the input list | `len` at least 1 |
| `coeffs` | `rm_cheb_slice_mut` | function value | receives the output list | `len` equals the input `len` |
| `work` | `rm_cheb_slice_mut` | function value | scratch storage | `len` at least the result of `rm_cheb_fast_work_len` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** 0 means success. The output list holds the result.
- **Errors:** the function returns a nonzero code. Read the name with `rm_cheb_error_kind`; for a bad `std_dev` the error detail names `std_dev`.


### `coeffs_to_values_fast`

- **In plain words:** Same as `coeffs_to_values`, computed by a fast transform.
- **Call:**

```c
int32_t rm_cheb_coeffs_to_values_fast(rm_cheb_slice coeffs, rm_cheb_slice_mut values, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
```

  Single precision: `rm_cheb_coeffs_to_values_fast_f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | function value | the input list | `len` at least 1 |
| `values` | `rm_cheb_slice_mut` | function value | receives the output list | `len` equals the input `len` |
| `work` | `rm_cheb_slice_mut` | function value | scratch storage | `len` at least the result of `rm_cheb_fast_work_len` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** 0 means success. The output list holds the result.
- **Errors:** the function returns a nonzero code. Read the name with `rm_cheb_error_kind`; for a bad `std_dev` the error detail names `std_dev`.


### `coeffs_to_values_first_fast`

- **In plain words:** Same as `coeffs_to_values_first`, computed by a fast transform.
- **Call:**

```c
int32_t rm_cheb_coeffs_to_values_first_fast(rm_cheb_slice coeffs, rm_cheb_slice_mut values, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
```

  Single precision: `rm_cheb_coeffs_to_values_first_fast_f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | function value | the input list | `len` at least 1 |
| `values` | `rm_cheb_slice_mut` | function value | receives the output list | `len` equals the input `len` |
| `work` | `rm_cheb_slice_mut` | function value | scratch storage | `len` at least the result of `rm_cheb_fast_work_len` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** 0 means success. The output list holds the result.
- **Errors:** the function returns a nonzero code. Read the name with `rm_cheb_error_kind`; for a bad `std_dev` the error detail names `std_dev`.


### `values_to_coeffs_u`

- **In plain words:** Turns samples into series numbers and gives the uncertainty of each. Each `std_dev` value is one standard uncertainty in the unit of the sample. It is finite and not negative. The errors of two samples are independent. The value part has the same bits as the function without `_u`. The variances are exact for this linear transform.
- **Call:**

```c
int32_t rm_cheb_values_to_coeffs_u(rm_cheb_slice values, rm_cheb_slice std_dev, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut coeffs_std, rm_cheb_error_detail *detail);
```

  Single precision: `rm_cheb_values_to_coeffs_u_f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_cheb_slice` | function value | the samples | `len` at least 1 |
| `std_dev` | `rm_cheb_slice` | function value | one value for each sample, or one value for all | finite, not negative |
| `coeffs` | `rm_cheb_slice_mut` | function value | receives the series numbers | `len` equals `values.len` |
| `coeffs_std` | `rm_cheb_slice_mut` | function value | receives the standard uncertainties | `len` equals `values.len` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** 0 means success. Example: give `std_dev` of 0.01 for all samples, then print `coeffs[k]` and `coeffs_std[k]` as `value +- uncertainty`.
- **Errors:** the function returns a nonzero code. Read the name with `rm_cheb_error_kind`; for a bad `std_dev` the error detail names `std_dev`.


### `coeffs_to_values_u`

- **In plain words:** Turns series numbers into values and gives the uncertainty of each. Each `std_dev` value is one standard uncertainty in the unit of the sample. It is finite and not negative. The errors of two samples are independent. The value part has the same bits as the function without `_u`. The variances are exact for this linear transform.
- **Call:**

```c
int32_t rm_cheb_coeffs_to_values_u(rm_cheb_slice coeffs, rm_cheb_slice std_dev, rm_cheb_slice_mut values, rm_cheb_slice_mut values_std, rm_cheb_error_detail *detail);
```

  Single precision: `rm_cheb_coeffs_to_values_u_f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | function value | the series numbers | `len` at least 1 |
| `std_dev` | `rm_cheb_slice` | function value | one value for each number, or one value for all | finite, not negative |
| `values` | `rm_cheb_slice_mut` | function value | receives the values | `len` equals `coeffs.len` |
| `values_std` | `rm_cheb_slice_mut` | function value | receives the standard uncertainties | `len` equals `coeffs.len` |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** 0 means success.
- **Errors:** the function returns a nonzero code. Read the name with `rm_cheb_error_kind`; for a bad `std_dev` the error detail names `std_dev`.


### `eval_series_u`

- **In plain words:** Adds up a series at `x` and gives the uncertainty of the sum. Each `std_dev` value is one standard uncertainty in the unit of the sample. It is finite and not negative. The errors of two samples are independent. The value part has the same bits as the function without `_u`. The variances are exact for this linear transform.
- **Call:**

```c
int32_t rm_cheb_eval_series_u(rm_cheb_slice coeffs, rm_cheb_slice std_dev, double x, double *out, double *out_std, rm_cheb_error_detail *detail);
```

  Single precision: `rm_cheb_eval_series_u_f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `rm_cheb_slice` | function value | the series numbers | `len` at least 1 |
| `std_dev` | `rm_cheb_slice` | function value | one value for each number, or one value for all | finite, not negative |
| `x` | `double` | none | the point | finite |
| `out` | `double *` | function value | receives the value | not null |
| `out_std` | `double *` | function value | receives the standard uncertainty | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** 0 means success.
- **Errors:** the function returns a nonzero code. Read the name with `rm_cheb_error_kind`; for a bad `std_dev` the error detail names `std_dev`.


### `amplitude_phase`

- **In plain words:** Gives the amplitude and the phase of a complex output, with their standard uncertainties, from the real part, the imaginary part and their standard uncertainties. The errors of the two parts are independent. The method is the first derivative.
- **Call:**

```c
int32_t rm_cheb_amplitude_phase(double re, double re_std, double im, double im_std, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
```

  Single precision: `rm_cheb_amplitude_phase_f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | function value | real part | finite |
| `re_std` | `double` | function value | standard uncertainty of `re` | finite, not negative |
| `im` | `double` | function value | imaginary part | finite |
| `im_std` | `double` | function value | standard uncertainty of `im` | finite, not negative |
| `out` | `rm_cheb_slice_mut` | mixed | receives amplitude, its uncertainty, phase (radian), its uncertainty | `len` at least 4 |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** 0 means success. When the output is zero within its uncertainty, the function returns an error code and writes no number.
- **Errors:** the function returns a nonzero code. Read the name with `rm_cheb_error_kind`; for a bad `std_dev` the error detail names `std_dev`.


### `fast_work_len`

- **In plain words:** Gives the length of the `work` list that the fast functions need for n samples.
- **Call:**

```c
int32_t rm_cheb_fast_work_len(size_t n, size_t *out, rm_cheb_error_detail *detail);
```

  Single precision: `rm_cheb_fast_work_len_f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | count | number of samples | at least 1 |
| `out` | `size_t *` | count | receives the length | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** 0 means success.
- **Errors:** the function returns a nonzero code. Read the name with `rm_cheb_error_kind`; for a bad `std_dev` the error detail names `std_dev`.


### `minimax_work_len`

- **In plain words:** Gives the length of the `work` list that `minimax` needs for a degree.
- **Call:**

```c
int32_t rm_cheb_minimax_work_len(size_t degree, size_t *len, rm_cheb_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `degree` | `size_t` | count | degree of the polynomial | 0 to 50 |
| `len` | `size_t *` | count | receives the length, `7 (degree + 2) + 2` | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** 0 means success.
- **Errors:** the function returns a nonzero code. Read the name with `rm_cheb_error_kind`. A degree above 50 gives `RM_CHEB_TOO_LARGE`.


### `minimax`

- **In plain words:** Finds the polynomial of a given degree that is closest to a function on an interval (Remez method).
- **Call:**

```c
int32_t rm_cheb_minimax(rm_cheb_fn f, void *ctx, rm_cheb_interval interval, double tol, size_t max_iter, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_minimax_result *result, rm_cheb_error_detail *detail);
```

  Single precision: `rm_cheb_minimax_f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_cheb_fn` | function value | the function; it must not unwind | not null |
| `ctx` | `void *` | none | passed to `f` | may be null |
| `interval` | `rm_cheb_interval` | same as `t` | the range | finite, lower below upper |
| `tol` | `double` | function value | stop tolerance | finite, above 0 |
| `max_iter` | `size_t` | count | most solves | at least 1 |
| `coeffs` | `rm_cheb_slice_mut` | function value | receives the Chebyshev coefficients | `len` = degree + 1 |
| `work` | `rm_cheb_slice_mut` | mixed | scratch | `len` at least `minimax_work_len(degree)` |
| `result` | `rm_cheb_minimax_result *` | function value | levelled error, largest error, solves, `status` (0 converged, 1 rounding limit) | not null |
| `detail` | `rm_cheb_error_detail *` | none | receives the error detail | may be null |

- **Result:** 0 means success.
- **Errors:** the function returns a nonzero code. Read the name with `rm_cheb_error_kind`. A value of `f` that is not finite gives `RM_CHEB_INVALID_INPUT`.


### `minimax_weighted`

- **In plain words:** The same as `minimax`, with a weight `w(t)` on the error.
- **Call:**

```c
int32_t rm_cheb_minimax_weighted(rm_cheb_fn f, void *fctx, rm_cheb_fn w, void *wctx, rm_cheb_interval interval, double tol, size_t max_iter, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_minimax_result *result, rm_cheb_error_detail *detail);
```

  Single precision: `rm_cheb_minimax_weighted_f32`.

- **Inputs:** the same as `minimax`, with `w` and `wctx` for the weight. `w(t)` must be finite and above 0.
- **Result:** 0 means success. The errors are in the units of `w f`.
- **Errors:** the same as `minimax`, and `RM_CHEB_INVALID_INPUT` when `w` is not finite or not above 0.


## Errors

Success returns 0. An error returns `kind + 256 * (position + 1)`. The position is zero-based among all C arguments, including output pointers.
Read the code like this:

- `rm_cheb_error_kind(code)` (or `code & 255`) gives the kind.
- `rm_cheb_error_kind_name(code)` gives the name of the kind as a static string. Do not free it.
- `(code >> 8) - 1` gives the position of the argument. -1 means no argument applies. Example: 775 means kind 7 at position 2.
- The detail argument gives more: pass a pointer to `rm_cheb_error_detail`. Its `field` member names the argument or core field, its `reason` member holds the reason text, and `expected` and `found` hold sizes for the kinds `too_large`, `length_mismatch` and `slice_too_short`. The library writes the whole struct on every call. On success every byte is zero.

| Kind | Name | Meaning |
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
A scalar `*out`, `*count` or `*len` is written only on status 0. Output lists are not defined after an error. Check the status before you use any result.
A null `ptr` with `len = 0` is an empty slice (kind 5 when the function needs numbers). A null `ptr` with a positive `len` gives kind 7.

## Number types

- `double` for `f64` functions, `float` for `f32` functions.
- `size_t` for lengths and counts, `int32_t` for status codes.
- A callback is `double (*rm_cheb_fn)(double t, void *ctx)`, or `float (*rm_cheb_fn_f32)(float t, void *ctx)`. The library passes `ctx` unchanged. It may be null. A null callback gives kind 7 at `f`. A callback value that is not finite gives kind 1 at `f`. A callback must not unwind across the C boundary. A callback may call the library again, with separate output storage.
- Threads may call the library at the same time with separate writable storage. The library has no state. The caller must synchronize any shared context.

The plain functions take `double`. The `_f32` forms take and return `float`.
For example, `rm_cheb_eval_series_f32` with coefficients `{1, 2, 3}` and
`x = 0.5f` returns `0.5f` through its output pointer, with status 0.

The `_ratio` forms take `rm_ratio { int64_t num; int64_t den; }` for each
real input. Arrays use `rm_cheb_slice_ratio`; intervals use
`rm_cheb_interval_ratio`. A zero denominator gives an input error.
All ratio forms in the current register have rounded results. They return
`double`, with the same bits as the plain function after input conversion.
For example, coefficients `{{1,1}, {2,1}, {3,1}}` and `x = {1,2}` passed
to `rm_cheb_eval_series_ratio` return `0.5`, with status 0.

The `_i64` forms take `int64_t` for real inputs. Arrays use
`rm_cheb_slice_i64`; intervals use `rm_cheb_interval_i64`. Results have the
same type as the ratio form. For example, coefficients `{1,2,3}` and `x = 0`
passed to `rm_cheb_eval_series_i64` return `-2.0`, with status 0.
An `int32_t` enters this form without loss. C can silently convert an `int64_t`
to `double`, including above 2^53. These forms instead reject an integer
that `double` cannot hold exactly, including 2^53 + 1. This rule also applies
to a ratio that reduces to such an integer. Other ratios round once to double.

A form with an input array takes an extra `rm_cheb_slice_mut work`, just
before `detail`. The caller supplies at least one double per input element.
The library allocates no storage. Work must be disjoint from input, output
and detail storage. On error, work contents are unspecified. Scalar outputs
change only on success. Error details use the same rules as the plain call.

`rm_cheb_from_fn_adaptive_ratio`: the existing callback returns double and
the output arrays hold double; it cannot carry exact callback values.
`rm_cheb_from_fn_adaptive_i64`: the existing callback returns double and
cannot carry integer callback values. Use its plain or f32 form.

The other functions with no ratio or integer form are exactly those marked
`-` in `docs/number-forms.tsv`. This includes the array output operations,
point and weight construction, eigenvalues, roots, Remez routines, fixed
callback construction and work-length helpers. Their existing bindings use
float or double arrays, callbacks or result structures. This task keeps those
bindings. The register gives the reason for each absent form.

Missing ratio and integer forms, by module:

| Module | Functions | Reason |
| --- | --- | --- |
| algebra | `series_add`, `series_multiply`, `series_multiply_x`, `series_from_monomial`, `series_to_monomial` | Output arrays use floating values. |
| barycentric | `barycentric_weights_second`, `barycentric_weights_first` | Output weights use floating values. |
| calculus | `derivative`, `integral`, `derivative_n`, `clenshaw_curtis_weights`, `fejer_weights` | Output arrays use floating values. |
| construct | `from_fn`, `series_quotient`, `series_compose` | The callback or output arrays use floating values. |
| eigen | `hessenberg_eigenvalues` | The input and output arrays use floating values. |
| points | `chebyshev_points_first`, `chebyshev_points_second` | Output points use floating values. |
| remez | `minimax_work_len`, `minimax`, `minimax_weighted` | Callbacks and result structures use floating values; the work-length helper has no real input. |
| roots | `roots`, `series_extrema` | Output arrays use floating values. |
| transform | `values_to_coeffs`, `coeffs_to_values`, `values_first_to_coeffs`, `coeffs_to_values_first`, `fast_work_len`, `values_to_coeffs_fast`, `values_first_to_coeffs_fast`, `coeffs_to_values_fast`, `coeffs_to_values_first_fast` | Output arrays use floating values; the work-length helper has no real input. |

`minimax_work_len` has no f32 form: it takes and returns only an array size.

## Accuracy

The validation report has 42 entries (21 routines, each in `f64` and `f32`) and 3047 test rows.
Each row compares a result of the Rust core with a value that mpmath calculates at 60 digits.
The report gives the largest error divided by its allowed bound. A value of at most 1 passes. The largest value is 0.6723.
The C library gives the same bits as the Rust core for the same inputs. The tests compare them and find no difference.
These are measured results on test inputs. They are not error guarantees for all inputs.
Read the [validation report](https://github.com/ricemath/ricemath-cheb/blob/main/docs/validation-report.json).

## Release notes

- **Unreleased:** the C library in `capi/`: a static and a shared library with the header `capi/include/ricemath_cheb.h`. Every routine works in `f64` and `f32`. It is in no package registry. Build it from a checkout.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.d/_frame.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

## Best polynomial (Remez method)

`rm_cheb_minimax_work_len(degree, &len, &detail)` gives the length of `work`: `7 (degree + 2) + 2`, for degree 0 to 50.
`rm_cheb_minimax(f, ctx, interval, tol, max_iter, coeffs, work, &result, &detail)` fills `coeffs` (degree + 1 Chebyshev coefficients) and writes `result` (levelled error, largest error, solves, `status`: 0 converged, 1 rounding limit). `rm_cheb_minimax_weighted` takes a second callback `w` (finite, above 0) with its own `wctx`. Each has an `_f32` form. A callback must not unwind. A value that is not finite stops the call with `RM_CHEB_INVALID_INPUT`. A degree above 50 gives `RM_CHEB_TOO_LARGE`.

## Forms with uncertainty that are not exported

- `series_add_u`: not exported; the C form comes with its own task.
- `definite_integral_u`: not exported; the C form comes with its own task.

## Technical notes

The quick start above shows `capi/examples/example.c` and its expected output.
The gate builds it with both libraries and compares each output with this block.

The C library uses `std`. A `no_std` build of the C library is not made yet. The Rust core supports `no_std`.
The text of this page is checked by the test `capi/tests/pages.rs`: it compiles and runs each `c` example block and compares its output with the `text` block after it.

### Names and types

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

### Callbacks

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

### Error kinds and outputs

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

### Slices and threads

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

### Error codes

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

### Error details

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
