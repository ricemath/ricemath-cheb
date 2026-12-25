# ricemath-cheb for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

The source folder is https://github.com/ricemath/ricemath-cheb/tree/main/r .

## What the library does

This library stores a smooth curve as a short list of numbers, called a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Use it when you know a function at some points and want fast, accurate answers between those points.

In R, the package `ricemathcheb` calls the C library of this project. Each function takes R numeric vectors and gives back a numeric vector or one number. You never pass an output vector or a work vector: the package makes them for you.

## Install

You need R 4 or later, a C compiler and Rust to build the C library.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-cheb
cd ricemath-cheb
cargo build --release -p ricemath-cheb-capi
```

2. Install the package from the folder `r`. The first two variables tell it where the C library and its header are:

```sh
RICEMATH_CHEB_DIR="$PWD/target/release" RICEMATH_CHEB_INCLUDE="$PWD/capi/include" R CMD INSTALL r
```

3. In R, load it with `library(ricemathcheb)`.

## Example

This script reads the series 1 + 2 T1(x) + 3 T2(x) at x = 0.5. Then it calls the same function with an empty series, to show an error.

```r
library(ricemathcheb)
coeffs <- c(1, 2, 3)
cat("value at 0.5:", eval_series(coeffs, 0.5), "\n")
result <- tryCatch(eval_series(numeric(), 0.5), ricemath_cheb_error = function(e) e)
cat("status:", result$status, "\n")
cat("kind:", result$status_name, "\n")
cat("argument:", result$field, "\n")
```

Output:

```text
value at 0.5: 0.5 
status: 261 
kind: empty_slice 
argument: coeffs 
```

## How to read an error

A call that fails stops with an error of class `ricemath_cheb_error`. Catch it with `tryCatch`. The error holds these fields: `status` (the code of the C library), `status_name` (the kind, such as `invalid_input`, `too_large`, `length_mismatch`, `slice_too_short`, `empty_slice` or `no_convergence`), `field` (the name of the argument that is wrong) and `reason` (a short text, empty when the library gives none). `conditionMessage(e)` joins them in one line. An R error that your own function raises inside `from_fn`, `from_fn_adaptive` or `minimax` is not caught by the C library: it stops the call and reaches you as it is. An argument of the wrong type, for example text instead of numbers, stops with a plain R error before the C library is called.

## Functions

All numbers are `double`. A function that takes an `interval` takes `c(a, b)`, with a less than b. Values in the unit interval run from -1 to 1. In R you give no `out`, `work` or length argument that the text of a section names: the result is the return value.

### from_fn_adaptive
**In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.  
**R call:** `from_fn_adaptive(f, interval, tol, capacity = 4097)`  
**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `tol`: the error that you accept, a number above 0 and below 1. `coeffs`: an empty list to fill. Its length must be at least 33. `work`: a work slice. It must hold the largest size that fits in `coeffs`. The sizes are 17, 33, 65, and so on, up to 4097.  
**Result:** The number of terms that it kept. The coefficients are in the start of `coeffs`.  
**It fails when:** `tol` is not finite or not between 0 and 1, `coeffs` or `work` is too short, `f` returns a number that is not finite, or no size is enough for the tolerance.  

### series_add
**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.  
**R call:** `series_add(a, b)`  
**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. The lengths may differ. `out`: an empty list to fill. Its length must equal the longer of the two.  
**Result:** The sum series, in `out`.  
**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has the wrong length.  

### series_multiply
**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.  
**R call:** `series_multiply(a, b, n = length(a) + length(b) - 1)`  
**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. `out`: an empty list to fill. Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost.  
**Result:** The product series, in `out`. Terms that do not fit in `out` are dropped.  
**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has length 0 or above 4097.  

### barycentric_eval
**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.  
**R call:** `barycentric_eval(values, t)`  
**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.  

### barycentric_eval_first
**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.  
**R call:** `barycentric_eval_first(values, t)`  
**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.  

### barycentric_weights_first
**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.  
**R call:** `barycentric_weights_first(n)`  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** n weights, one for each point.  
**It fails when:** `out` has length 0, or length above 4097.  

### barycentric_weights_second
**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.  
**R call:** `barycentric_weights_second(n)`  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** n weights, one for each point.  
**It fails when:** `out` has length 0, or length above 4097.  

### definite_integral
**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.  
**R call:** `definite_integral(interval, coeffs)`  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite.  
**Result:** The area, in the units of the curve times the units of the interval.  
**It fails when:** `coeffs` is empty or longer than 4097, or a coefficient is not finite.  

### derivative
**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.  
**R call:** `derivative(interval, coeffs)`  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The coefficients of the slope series, in `out`. The last one is zero.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has a different length.  

### integral
**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.  
**R call:** `integral(interval, coeffs)`  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. Its length must be one more than the length of `coeffs`.  
**Result:** The coefficients of the area series, in `out`. The area at the left end is zero.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length.  

### eval_series
**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.  
**R call:** `eval_series(coeffs, x)`  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `x`: the point. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value of the series at `x`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `x` is not finite.  

### eval_series_on
**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.  
**R call:** `eval_series_on(interval, coeffs, t)`  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `t`: the point, in the units of the interval. It must be finite. The result is accurate from `a` to `b`.  
**Result:** The value of the series at `t`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite.  

### from_fn
**In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.  
**R call:** `from_fn(f, interval, n)`  
**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `coeffs`: an empty list to fill. Its length n is the number of terms. Allowed: 1 to 4097. `work`: a work slice with length at least n.  
**Result:** The n coefficients of the series, in `coeffs`.  
**It fails when:** `coeffs` is empty or longer than 4097, `work` is shorter than n, or `f` returns a number that is not finite.  

### hessenberg_eigenvalues
**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.  
**R call:** `hessenberg_eigenvalues(h)`  
**Inputs:** `h`: the table, as n times n numbers, row by row. The function changes it. Numbers on and above the first lower diagonal must be finite. `n`: the size, from 1 to 256. `re`: an empty list of length n for the real parts. `im`: an empty list of length n for the imaginary parts.  
**Result:** The eigenvalues, as real parts in `re` and imaginary parts in `im`.  
**It fails when:** `n` is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps.  

### chebyshev_points_first
**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.  
**R call:** `chebyshev_points_first(n)`  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** The points on the unit interval, from -1 up to 1. The ends are not included.  
**It fails when:** `out` has length 0, or length above 4097.  

### chebyshev_points_second
**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.  
**R call:** `chebyshev_points_second(n)`  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** The points on the unit interval, from -1 up to 1. The ends are included.  
**It fails when:** `out` has length 0, or length above 4097.  

### roots
**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.  
**R call:** `roots(interval, coeffs)`  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256. `out`: an empty list to fill. It must hold at least d entries, where d is the degree. `work`: a work slice with at least d times d plus 2 times d entries.  
**Result:** The number of real roots found. The roots are in the start of `out`, in rising order, in the units of the interval.  
**It fails when:** `coeffs` has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, `out` or `work` is too short, or the eigenvalue step does not finish.  

### coeffs_to_values
**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.  
**R call:** `coeffs_to_values(coeffs)`  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The values at the second-kind points, in `values`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.  

### coeffs_to_values_first
**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.  
**R call:** `coeffs_to_values_first(coeffs)`  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The values at the first-kind points, in `values`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.  

### values_first_to_coeffs
**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.  
**R call:** `values_first_to_coeffs(values)`  
**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.  
**Result:** The coefficients of the series, in `coeffs`.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.  

### values_to_coeffs
**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.  
**R call:** `values_to_coeffs(values)`  
**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.  
**Result:** The coefficients of the series, in `coeffs`.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.  

### New: fast transforms

`values_to_coeffs_fast(values)`, `values_first_to_coeffs_fast(values)`, `coeffs_to_values_fast(coeffs)` and `coeffs_to_values_first_fast(coeffs)` do the work of the plain forms `values_to_coeffs`, `values_first_to_coeffs`, `coeffs_to_values` and `coeffs_to_values_first` with a fast cosine transform. Use them for long lists.

- **Inputs:** one numeric vector with 1 to 16777216 entries, each finite. The units are the same as in the plain forms. The package makes the work vector (a list of `fast_work_len(n)` numbers, where n is the length) for you.
- **Result:** a numeric vector with the same length as the input.
- **It fails when:** the vector is empty or has more than 16777216 entries, or an entry is not finite. The error has the class `ricemath_cheb_error`.

Example, with real output. The values 1, 0, 1 at three second-kind points give the coefficients 0.5, 0 and 0.5, and the coefficients give the values back:

```r
values_to_coeffs_fast(c(1, 0, 1))
coeffs_to_values_fast(c(0.5, 0, 0.5))
```

```text
[1] 0.5 0.0 0.5
[1] 1 0 1
```

### New: amplitude_phase

**In plain words:** Turns a real part and an imaginary part, each with a standard deviation, into the size and the angle of the complex number, with their standard deviations. Use it when you read a wave and want its amplitude and phase.  
**R call:** `amplitude_phase(re, re_std, im, im_std)`  
**Inputs:** four single numbers: `re` and `im` (the real and imaginary parts, in the unit of your data) and `re_std` and `im_std` (their standard deviations, zero or more). Each must be finite.  
**Result:** a named numeric vector: `amplitude`, `amplitude_std` (same unit as the data), `phase` and `phase_std` (in radians, from -pi to pi).  
**It fails when:** a part is not finite, a standard deviation is negative or not finite, or the amplitude is not larger than its noise (the size is zero within its uncertainty).

Example, with real output:

```r
amplitude_phase(3, 0, 4, 0)
```

```text
    amplitude amplitude_std         phase     phase_std 
    5.0000000     0.0000000     0.9272952     0.0000000 
```

### Other functions

These functions are in the package and follow the same rules (a numeric vector in, a numeric vector or one number out, `ricemath_cheb_error` on failure). Their full text is in [docs/pages/functions.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/functions.md).

| Call | What it does |
|---|---|
| `clenshaw_curtis_weights(n), fejer_weights(n)` | Weights to add up a function at n points to get its area from -1 to 1. |
| `series_multiply_x(coeffs), series_from_monomial(a), series_to_monomial(coeffs)` | Multiply a series by x, and change between powers of x and Chebyshev terms. |
| `barycentric_derivative(values, t), barycentric_derivative_first(values, t)` | The slope in unit coordinates from values at second-kind or first-kind points. |
| `derivative_at(interval, coeffs, t), derivative_n(interval, coeffs, m), integral_between(interval, coeffs, u, v)` | The slope at a point, the m-th slope series, and the area between u and v. |
| `series_quotient(a, b, n), series_compose(f, g, n)` | Divide one series by another, and put one series inside another. |
| `series_extrema(interval, coeffs)` | Lowest and highest value: a vector `min_location`, `min_value`, `max_location`, `max_value`. |
| `minimax(f, interval, degree, tol, max_iter), minimax_weighted(f, w, interval, degree, tol, max_iter), minimax_work_len(degree)` | The best polynomial of a given degree for a function. |
| `cheb_version()` | The version of the C library, as text. |


## Release notes

### 0.1.2

New: `values_to_coeffs_fast`, `values_first_to_coeffs_fast`, `coeffs_to_values_fast`, `coeffs_to_values_first_fast` and `amplitude_phase`. The error field `status_name` now shows the kind of the error, for example `empty_slice`. First user page for R.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
