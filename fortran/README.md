# ricemath-cheb for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

The source folder is https://github.com/ricemath/ricemath-cheb/tree/main/fortran .

## What the library does

This library stores a smooth curve as a short list of numbers, called a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Use it when you know a function at some points and want fast, accurate answers between those points.

## Install

You need a Fortran compiler (gfortran), the Fortran package manager fpm, and Rust to build the C library.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-cheb
cd ricemath-cheb
cargo build --release -p ricemath-cheb-capi
```

2. Copy the library to a folder that your computer searches, or name the folder when you build. To run the example from the source folder:

```sh
lib="$PWD/target/release"
cd fortran
fpm run --example example --link-flag "-L$lib -Wl,-rpath,$lib"
```

To use the package in your own project, add this to your `fpm.toml`. Give the same `--link-flag` when you build.

```toml
[dependencies]
ricemath_cheb = { path = "../ricemath-cheb/fortran" }
```

## Example

```fortran
program example
    use ricemath_cheb
    implicit none
    type(cheb_interval) :: interval
    type(cheb_error) :: err
    real(c_double) :: coeffs(33), work(33), y, area
    integer :: length

    ! Make a series for t*t on the range 0 to 2.
    interval = cheb_interval(0.0_c_double, 2.0_c_double)
    call from_fn_adaptive(square, interval, 1.0e-12_c_double, coeffs, work, length, err)
    if (err%kind /= CHEB_OK) error stop "from_fn_adaptive failed"

    ! Read the curve at 1.5 and find the area under it.
    call eval_series_on(interval, coeffs(1:length), 1.5_c_double, y, err)
    if (err%kind /= CHEB_OK) error stop "eval_series_on failed"
    call definite_integral(interval, coeffs(1:length), area, err)
    if (err%kind /= CHEB_OK) error stop "definite_integral failed"
    print "(a,f0.6)", "p(1.5) = ", y
    print "(a,f0.6)", "area = ", area

    ! A tolerance of 2 is not allowed. The program reads the error and goes on.
    call from_fn_adaptive(square, interval, 2.0_c_double, coeffs, work, length, err)
    if (err%kind /= CHEB_OK) then
        print "(a)", "error " // cheb_error_kind_name(err%kind) // " in " // trim(err%field) // ": " // trim(err%reason)
    end if

contains

    function square(t) result(y)
        real(c_double), intent(in) :: t
        real(c_double) :: y
        y = t * t
    end function
end program example
```

Output:

<!-- expected output of fortran/example/example.f90 -->
```text
p(1.5) = 2.250000
area = 2.666667
error invalid_input in tol: must be greater than 0 and less than 1
```

## How to read an error

No routine stops your program. Each routine has a last argument `err` of type `cheb_error`. Test `err%kind` after each call. It is `CHEB_OK` (0) on success. After an error, do not use the result.

- `err%kind`: the kind of error. `cheb_error_kind_name(err%kind)` gives its name.
- `err%field`: the name of the bad input.
- `err%reason`: why the input is bad.
- `err%position`: the place of the bad argument, counted from 1. It is 0 when no argument applies.
- `err%expected`, `err%found`, `err%index`, `err%expected_value`, `err%found_value`: numbers about the error, when there are any.

The kinds are `CHEB_INVALID_INPUT`, `CHEB_TOO_LARGE`, `CHEB_LENGTH_MISMATCH`, `CHEB_SLICE_TOO_SHORT`, `CHEB_EMPTY_SLICE`, `CHEB_NO_CONVERGENCE`, `CHEB_NULL_POINTER`, `CHEB_PANIC` and `CHEB_UNKNOWN_ERROR`.

## Common rules

- Each routine exists for `real(c_double)` and `real(c_float)` under one name. The compiler picks it from your arguments.
- The range is `cheb_interval(a, b)` for double and `cheb_interval_f32(a, b)` for single. `cheb_interval()` is -1 to 1.
- Numbers have no units of their own. Points are in the units of your interval. Values are in the units of your function.
- You make each list before the call. The lengths are the sizes of your arrays.
- Your function for `from_fn` and `from_fn_adaptive` has the shape of `square` in the example.
- `cheb_version()` gives the version of the C library.

## Functions

### chebyshev_points_first
`call chebyshev_points_first(out, err)`

**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.

**Inputs:** `out`: a list to fill, length 1 to 4097. **Result:** the points from -1 to 1, without the ends.

### chebyshev_points_second
`call chebyshev_points_second(out, err)`

**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.

**Inputs:** `out`: a list to fill, length 1 to 4097. **Result:** the points from -1 to 1, with the ends.

### values_to_coeffs
`call values_to_coeffs(values, coeffs, err)`

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.

**Inputs:** `values`: readings in rising order of the points, length 1 to 4097. `coeffs`: same length. **Result:** the series in `coeffs`.

### coeffs_to_values
`call coeffs_to_values(coeffs, values, err)`

**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.

**Inputs:** `coeffs`: length 1 to 4097. `values`: same length. **Result:** the values in `values`.

### values_first_to_coeffs
`call values_first_to_coeffs(values, coeffs, err)`

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.

**Inputs:** `values`: readings in rising order of the points, length 1 to 4097. `coeffs`: same length. **Result:** the series in `coeffs`.

### coeffs_to_values_first
`call coeffs_to_values_first(coeffs, values, err)`

**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.

**Inputs:** `coeffs`: length 1 to 4097. `values`: same length. **Result:** the values in `values`.

### eval_series
`call eval_series(coeffs, x, y, err)`

**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.

**Inputs:** `coeffs`: length 1 to 4097. `x`: the point, -1 to 1. **Result:** `y`, the value at `x`.

### eval_series_on
`call eval_series_on(interval, coeffs, t, y, err)`

**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.

**Inputs:** `interval`: the range. `coeffs`: length 1 to 4097. `t`: the point, in the units of the interval. **Result:** `y`, the value at `t`.

### barycentric_weights_second
`call barycentric_weights_second(out, err)`

**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.

**Inputs:** `out`: a list to fill, length 1 to 4097. **Result:** one weight for each point, with no unit.

### barycentric_weights_first
`call barycentric_weights_first(out, err)`

**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.

**Inputs:** `out`: a list to fill, length 1 to 4097. **Result:** one weight for each point, with no unit.

### barycentric_eval
`call barycentric_eval(values, x, y, err)`

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.

**Inputs:** `values`: readings, length 1 to 4097. `x`: the point, -1 to 1. **Result:** `y`, the value at `x`.

### barycentric_eval_first
`call barycentric_eval_first(values, x, y, err)`

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.

**Inputs:** `values`: readings, length 1 to 4097. `x`: the point, -1 to 1. **Result:** `y`, the value at `x`.

### from_fn
`call from_fn(f, interval, coeffs, work, err)`

**In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.

**Inputs:** `f`: your function. `interval`: the range. `coeffs`: length 1 to 4097, the number of terms. `work`: at least as long. **Result:** the series in `coeffs`.

### from_fn_adaptive
`call from_fn_adaptive(f, interval, tol, coeffs, work, length, err)`

**In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.

**Inputs:** `f`: your function. `interval`: the range. `tol`: the error that you accept, above 0 and below 1. `coeffs`: length at least 33. `work`: at least the largest of 17, 33, 65, and so on, up to 4097, that fits in `coeffs`. **Result:** `length` terms at the start of `coeffs`.

### derivative
`call derivative(interval, coeffs, out, err)`

**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.

**Inputs:** `interval`: the range. `coeffs`: length 1 to 4097. `out`: same length. **Result:** the slope series, in units of the curve per unit of the interval.

### integral
`call integral(interval, coeffs, out, err)`

**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.

**Inputs:** `interval`: the range. `coeffs`: length 1 to 4097. `out`: one longer than `coeffs`. **Result:** the area series, in units of the curve times units of the interval.

### definite_integral
`call definite_integral(interval, coeffs, area, err)`

**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.

**Inputs:** `interval`: the range. `coeffs`: length 1 to 4097. **Result:** `area`, in units of the curve times units of the interval.

### series_add
`call series_add(a, b, out, err)`

**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.

**Inputs:** `a`, `b`: series of length 1 to 4097. `out`: as long as the longer one. **Result:** the sum in `out`.

### series_multiply
`call series_multiply(a, b, out, err)`

**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.

**Inputs:** `a`, `b`: series of length 1 to 4097. `out`: length 1 to 4097. **Result:** the product in `out`. Terms that do not fit are dropped.

### roots
`call roots(interval, coeffs, out, work, count, err)`

**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.

**Inputs:** `interval`: the range. `coeffs`: the series, degree d at most 256. `out`: at least d long. `work`: at least d*d + 2*d long. **Result:** `count` roots at the start of `out`, rising, in the units of the interval.

### hessenberg_eigenvalues
`call hessenberg_eigenvalues(h, n, re, im, err)`

**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.

**Inputs:** `h`: n times n numbers, row by row. The call changes it. `n`: 1 to 256. `re`, `im`: length n. **Result:** the real and imaginary parts.

## More functions

### Slopes between samples
`call barycentric_derivative(values, x, y, err)` and `call barycentric_derivative_first(values, x, y, err)` give the slope at `x` (-1 to 1) from readings at the second-kind or first-kind points. The slope is per unit of the range -1 to 1.

### Lowest and highest points
`call series_extrema(interval, coeffs, out, work, err)` fills `out` (length 4) with the place of the lowest value, the lowest value, the place of the highest value and the highest value. For degree d, `work` is at least `size(coeffs) + d*d + 2*d` long.

### Divide and compose series
`call series_quotient(a, b, coeffs, work, err)` gives the series of `a` divided by `b`. `b` must not be zero at a sample. `call series_compose(f, g, coeffs, work, err)` gives the series of `f` of `g`. The values of `g` must stay from -1 to 1. In both, `work` is twice as long as `coeffs`.

### Change of form
`call series_multiply_x(coeffs, out, err)` gives x times the series; `out` is one longer. `call series_from_monomial(a, out, err)` turns the numbers of 1, x, x*x and so on into a series. `call series_to_monomial(coeffs, out, work, err)` does the reverse; `work` is twice as long as `coeffs`.

### More slopes and areas
`call derivative_at(interval, coeffs, t, y, err)` gives the slope at `t`. `call derivative_n(interval, coeffs, m, out, err)` gives the series of the m-th slope; `out` is as long as `coeffs`. `call integral_between(interval, coeffs, u, v, area, err)` gives the area from `u` to `v`. `t`, `u` and `v` are in the units of the interval.

### Area weights
`call clenshaw_curtis_weights(out, err)` and `call fejer_weights(out, err)` fill `out` (length 1 to 4097) with weights. The sum of weights times readings is the area from -1 to 1. Use readings at the second-kind points for the first and at the first-kind points for the second.

### Fast transforms and amplitude and phase
`call values_to_coeffs_fast(values, coeffs, work, err)`, `call values_first_to_coeffs_fast(values, coeffs, work, err)`, `call coeffs_to_values_fast(coeffs, values, work, err)` and `call coeffs_to_values_first_fast(coeffs, values, work, err)` do the same work as [values_to_coeffs](#values_to_coeffs), [values_first_to_coeffs](#values_first_to_coeffs), [coeffs_to_values](#coeffs_to_values) and [coeffs_to_values_first](#coeffs_to_values_first), with a fast cosine transform. Use them for long series. Input and output have the same length, 1 to 16777216. All inputs must be finite. `work` must be at least as long as `fast_work_len(n, length, err)` gives for `n` entries. The units are the same as in the plain forms. Errors: `CHEB_LENGTH_MISMATCH` for unequal lengths, `CHEB_SLICE_TOO_SHORT` for a short `work`, `CHEB_INVALID_INPUT` for NaN or infinity. The result agrees with the plain form to a small multiple of rounding error, not bit for bit.

`call fast_work_len(n, length, err)` gives in `length` the number of entries that `work` needs. It has one form, for real64 and real32 alike, because it counts entries.

`call amplitude_phase(re, re_std, im, im_std, out, err)` turns a real part and an imaginary part, each with a standard deviation, into `out` (length 4): the amplitude, its standard deviation, the phase in radians, and its standard deviation. The standard deviations must be finite and not negative. If the amplitude is not larger than the noise, `err%kind` is `CHEB_INVALID_INPUT` and `err%field` is `std_dev`.

Example, real output:

```fortran
call fast_work_len(3, n, err)                        ! n = 76
call values_to_coeffs_fast([1.0d0, 0.0d0, 1.0d0], c, work(1:n), err)
                                                     ! c = 0.5, 0.0 (to rounding), 0.5
call amplitude_phase(3.0d0, 0.0d0, 4.0d0, 0.0d0, o, err)
                                                     ! o = 5.000000 0.000000 0.927295 0.000000
```

### Numbers with an uncertainty
`call values_to_coeffs_u(values, std_dev, coeffs, coeffs_std, err)` does the work of [values_to_coeffs](#values_to_coeffs) for readings with a standard deviation each. `coeffs` and `coeffs_std` have the length of `values`. `call coeffs_to_values_u(coeffs, std_dev, values, values_std, err)` does the work of [coeffs_to_values](#coeffs_to_values) and gives a standard deviation for each reading. `call eval_series_u(coeffs, std_dev, x, y, y_std, err)` does the work of [eval_series](#eval_series) and gives the value `y` and its standard deviation `y_std`. `x` is from -1 to 1. Each standard deviation must be finite and not negative. Errors: `CHEB_INVALID_INPUT` for NaN, infinity or a negative standard deviation, `CHEB_EMPTY_SLICE` or `CHEB_LENGTH_MISMATCH` for a wrong length. All three have a real64 form and a real32 form.

Example:

```fortran
call eval_series_u([1.0d0, 2.0d0, 3.0d0], [0.0d0, 0.0d0, 0.0d0], 0.5d0, y, y_std, err)
                                                     ! y = 0.5, y_std = 0.0
```


## Release notes

### 0.1.1 (2026-12-17)

First Fortran package.

## Best polynomial (Remez method)

`call minimax_work_len(degree, length, err)` gives the length of `work` for degree 0 to 50. `call minimax(f, interval, tol, max_iter, coeffs, work, result, err)` fills `coeffs` (degree + 1 Chebyshev coefficients) and sets `result` (a `cheb_minimax` with `levelled_error`, `max_error`, `iterations` and `status`: 0 converged, 1 rounding limit). `minimax_weighted(f, w, interval, ...)` takes a weight above 0. Both work in `real(c_double)` and `real(c_float)`. A degree above 50 or a value that is not finite sets `err%kind`.

## Number types

The module has `real(c_double)` and `real(c_float)` forms through each generic name.
The following C forms are not in this module yet.

| C function | Reason |
| --- | --- |
| `rm_cheb_amplitude_phase_i64` | the forms of this language come with its own task |
| `rm_cheb_amplitude_phase_ratio` | the forms of this language come with its own task |
| `rm_cheb_barycentric_derivative_first_i64` | the forms of this language come with its own task |
| `rm_cheb_barycentric_derivative_first_ratio` | the forms of this language come with its own task |
| `rm_cheb_barycentric_derivative_i64` | the forms of this language come with its own task |
| `rm_cheb_barycentric_derivative_ratio` | the forms of this language come with its own task |
| `rm_cheb_barycentric_eval_first_i64` | the forms of this language come with its own task |
| `rm_cheb_barycentric_eval_first_ratio` | the forms of this language come with its own task |
| `rm_cheb_barycentric_eval_i64` | the forms of this language come with its own task |
| `rm_cheb_barycentric_eval_ratio` | the forms of this language come with its own task |
| `rm_cheb_definite_integral_i64` | the forms of this language come with its own task |
| `rm_cheb_definite_integral_ratio` | the forms of this language come with its own task |
| `rm_cheb_derivative_at_i64` | the forms of this language come with its own task |
| `rm_cheb_derivative_at_ratio` | the forms of this language come with its own task |
| `rm_cheb_eval_series_i64` | the forms of this language come with its own task |
| `rm_cheb_eval_series_on_i64` | the forms of this language come with its own task |
| `rm_cheb_eval_series_on_ratio` | the forms of this language come with its own task |
| `rm_cheb_eval_series_ratio` | the forms of this language come with its own task |
| `rm_cheb_integral_between_i64` | the forms of this language come with its own task |
| `rm_cheb_integral_between_ratio` | the forms of this language come with its own task |

## Batch calls deferred

| C function | Reason |
| --- | --- |
| `rm_cheb_eval_series_batch` | the other languages get the batch calls with a later task |
| `rm_cheb_eval_series_on_batch` | the other languages get the batch calls with a later task |


## Technical notes

Not in this package: `from_fn_adaptive` is present. The test `fortran/tools/check_coverage.py` reads the C header and fails when a function is not in the module. It has no exceptions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
