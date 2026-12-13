# ricemath-cheb

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

## Words to know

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

## Points
### chebyshev_points_first
**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** The points on the unit interval, from -1 up to 1. The ends are not included.  
**It fails when:** `out` has length 0, or length above 4097.  
**Method:** It uses the cosine formula for the first-kind points.
### chebyshev_points_second
**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** The points on the unit interval, from -1 up to 1. The ends are included.  
**It fails when:** `out` has length 0, or length above 4097.  
**Method:** It uses the cosine formula for the second-kind points.

## Interval
### Interval::new
**In plain words:** Makes an interval from a left end and a right end. Use it when your function lives on a range other than -1 to 1.  
**Inputs:** `a`: left end, in your own units, finite. `b`: right end, in the same units, finite and greater than `a`.  
**Result:** An interval from `a` to `b`.  
**It fails when:** `a` or `b` is not a finite number, `b` is not greater than `a`, or the half width is zero in the number type.  
**Method:** It checks the two ends and stores them.
### Interval::unit
**In plain words:** Makes the interval from -1 to 1. Use it when your function already lives on that range.  
**Inputs:** None.  
**Result:** The interval from -1 to 1.  
**It fails when:** It never fails.  
**Method:** It stores -1 and 1.
### Interval::a
**In plain words:** Tells you the left end of an interval.  
**Inputs:** The interval.  
**Result:** The left end, in the units of the interval.  
**It fails when:** It never fails.  
**Method:** It reads the stored value.
### Interval::b
**In plain words:** Tells you the right end of an interval.  
**Inputs:** The interval.  
**Result:** The right end, in the units of the interval.  
**It fails when:** It never fails.  
**Method:** It reads the stored value.
### Interval::mid
**In plain words:** Tells you the middle of an interval.  
**Inputs:** The interval.  
**Result:** The middle point, in the units of the interval.  
**It fails when:** It never fails.  
**Method:** It takes half of the sum of the two ends.
### Interval::half_width
**In plain words:** Tells you half the length of an interval.  
**Inputs:** The interval.  
**Result:** Half of the right end minus the left end, in the units of the interval.  
**It fails when:** It never fails.  
**Method:** It takes half of the difference of the two ends.
### Interval::from_unit
**In plain words:** Moves a point from the range -1 to 1 onto your interval. Use it to find where a Chebyshev point lies on your own range.  
**Inputs:** `x`: a point on the unit interval. The normal range is -1 to 1.  
**Result:** The matching point on the interval, in its units. The input -1 gives exactly `a`. The input 1 gives exactly `b`.  
**It fails when:** It never fails. It does not check the range of `x`.  
**Method:** It scales and shifts the point.
### Interval::to_unit
**In plain words:** Moves a point from your interval onto the range -1 to 1. Use it before you read a series on the unit interval.  
**Inputs:** `t`: a point on the interval, in its units. The normal range is `a` to `b`.  
**Result:** The matching point from -1 to 1. The input `a` gives exactly -1. The input `b` gives exactly 1.  
**It fails when:** It never fails. It does not check the range of `t`.  
**Method:** It shifts and scales the point.

## Values and coefficients
### values_to_coeffs
**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.  
**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.  
**Result:** The coefficients of the series, in `coeffs`.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.  
**Method:** It applies a cosine transform to the values.
### coeffs_to_values
**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The values at the second-kind points, in `values`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.  
**Method:** It reads the series at each point with the Clenshaw method.
### values_first_to_coeffs
**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.  
**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.  
**Result:** The coefficients of the series, in `coeffs`.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.  
**Method:** It applies a cosine transform for the first-kind points.
### coeffs_to_values_first
**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The values at the first-kind points, in `values`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.  
**Method:** It reads the series at each point with the Clenshaw method.

## Reading a series
### eval_series
**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `x`: the point. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value of the series at `x`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `x` is not finite.  
**Method:** It uses the Clenshaw method.
### eval_series_on
**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `t`: the point, in the units of the interval. It must be finite. The result is accurate from `a` to `b`.  
**Result:** The value of the series at `t`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite.  
**Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

## Reading values between points
### barycentric_weights_second
**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** n weights, one for each point.  
**It fails when:** `out` has length 0, or length above 4097.  
**Method:** It uses the closed formula for the weights, which alternate in sign.
### barycentric_weights_first
**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** n weights, one for each point.  
**It fails when:** `out` has length 0, or length above 4097.  
**Method:** It uses the closed formula for the first-kind weights.
### barycentric_eval
**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.  
**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.  
**Method:** It uses the barycentric formula with the second-kind weights.
### barycentric_eval_first
**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.  
**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.  
**Method:** It uses the barycentric formula with the first-kind weights.

## Building a series from a function
### from_fn
**In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.  
**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `coeffs`: an empty list to fill. Its length n is the number of terms. Allowed: 1 to 4097. `work`: a work slice with length at least n.  
**Result:** The n coefficients of the series, in `coeffs`.  
**It fails when:** `coeffs` is empty or longer than 4097, `work` is shorter than n, or `f` returns a number that is not finite.  
**Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.
### from_fn_adaptive
**In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.  
**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `tol`: the error that you accept, a number above 0 and below 1. `coeffs`: an empty list to fill. Its length must be at least 33. `work`: a work slice. It must hold the largest size that fits in `coeffs`. The sizes are 17, 33, 65, and so on, up to 4097.  
**Result:** The number of terms that it kept. The coefficients are in the start of `coeffs`.  
**It fails when:** `tol` is not finite or not between 0 and 1, `coeffs` or `work` is too short, `f` returns a number that is not finite, or no size is enough for the tolerance.  
**Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

## Slope and area
### derivative
**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The coefficients of the slope series, in `out`. The last one is zero.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has a different length.  
**Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.
### integral
**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. Its length must be one more than the length of `coeffs`.  
**Result:** The coefficients of the area series, in `out`. The area at the left end is zero.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length.  
**Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.
### definite_integral
**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite.  
**Result:** The area, in the units of the curve times the units of the interval.  
**It fails when:** `coeffs` is empty or longer than 4097, or a coefficient is not finite.  
**Method:** It adds the known area of each even term and scales by the half width.

## Adding and multiplying series
### series_add
**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.  
**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. The lengths may differ. `out`: an empty list to fill. Its length must equal the longer of the two.  
**Result:** The sum series, in `out`.  
**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has the wrong length.  
**Method:** It adds the coefficients one by one. A missing coefficient counts as zero.
### series_multiply
**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.  
**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. `out`: an empty list to fill. Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost.  
**Result:** The product series, in `out`. Terms that do not fit in `out` are dropped.  
**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has length 0 or above 4097.  
**Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

## Roots and eigenvalues
### roots
**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256. `out`: an empty list to fill. It must hold at least d entries, where d is the degree. `work`: a work slice with at least d times d plus 2 times d entries.  
**Result:** The number of real roots found. The roots are in the start of `out`, in rising order, in the units of the interval.  
**It fails when:** `coeffs` has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, `out` or `work` is too short, or the eigenvalue step does not finish.  
**Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.
### hessenberg_eigenvalues
**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.  
**Inputs:** `h`: the table, as n times n numbers, row by row. The function changes it. Numbers on and above the first lower diagonal must be finite. `n`: the size, from 1 to 256. `re`: an empty list of length n for the real parts. `im`: an empty list of length n for the imaginary parts.  
**Result:** The eigenvalues, as real parts in `re` and imaginary parts in `im`.  
**It fails when:** `n` is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps.  
**Method:** It uses the shifted QR method.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
