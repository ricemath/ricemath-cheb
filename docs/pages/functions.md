# ricemath-cheb

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

**Guide:** [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/numbers-with-an-uncertainty.md): give each reading a standard deviation.


**New in Ada:** `Series_Quotient` (a / b as a series), `Series_Compose` (f of g) and `Amplitude_Phase` (size and angle of a complex value, with standard deviations). Units, errors and examples with real output are in [docs/ada.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md). Ada now also has `roots`, `series_extrema`, the four fast transforms (`Values_To_Coeffs_Fast`, `Values_First_To_Coeffs_Fast`, `Coeffs_To_Values_Fast`, `Coeffs_To_Values_First_Fast`) with `Work_Length` (the C name is `fast_work_len`), the barycentric evaluation and derivative, and the `_u` forms of `values_to_coeffs`, `coeffs_to_values` and `eval_series`. R and Perl have the `_u` forms of the same three functions. Excel has the `std_dev` option of `EVAL_SERIES` for `eval_series_u`. Only `from_fn` is not in Ada: `From_Fn_Adaptive` takes the function as a generic formal.
## In plain words

This library stores a smooth curve as a short list of numbers, called a [Chebyshev series](https://en.wikipedia.org/wiki/Chebyshev_polynomials). From that list you can read the curve at any point, find where it crosses zero, and find its slope and its area.

**What you can do with it:**

- Pick the best places to read a function: [chebyshev_points_second](#chebyshev_points_second) and [chebyshev_points_first](#chebyshev_points_first).
- Turn readings of a function into a series, and back: [values_to_coeffs](#values_to_coeffs) and [coeffs_to_values](#coeffs_to_values).
- Build a series straight from a function that you can call: [from_fn](#from_fn), or [from_fn_adaptive](#from_fn_adaptive) when you do not know how many terms you need.
- Read the curve at any point: [eval_series](#eval_series) and [eval_series_on](#eval_series_on). Or read it between samples, with no series: [barycentric_eval](#barycentric_eval).
- Find the slope and the area: [derivative](#derivative), [integral](#integral) and [definite_integral](#definite_integral).
- Add and multiply two curves: [series_add](#series_add) and [series_multiply](#series_multiply).
- Find where a curve crosses a level: [roots](#roots).

**Who uses it:**

- A mechanical engineer who has the load on a beam at a few places. They need the load, its slope and its total area between those places.
- A physicist who measures the temperature along a heated bar. They need the place where it reaches a set value.
- A scientist whose formula takes a long time to run. They run it at a few points once, then read the cheap curve many times.
- A student of numerical analysis who studies how a computer can store a function.

**Main topics:**

- [Chebyshev polynomials](https://en.wikipedia.org/wiki/Chebyshev_polynomials): the wave-shaped building blocks. A curve is a sum of them.
- [Chebyshev nodes](https://en.wikipedia.org/wiki/Chebyshev_nodes): the places where you read the function. They crowd near the two ends.
- [Polynomial interpolation](https://en.wikipedia.org/wiki/Polynomial_interpolation): finding the one polynomial that passes through your readings.
- [Clenshaw algorithm](https://en.wikipedia.org/wiki/Clenshaw_algorithm): a short loop that reads a series at one point.
- [Barycentric interpolation](https://en.wikipedia.org/wiki/Lagrange_polynomial#Barycentric_form): reading between samples straight from the values.
- [Discrete cosine transform](https://en.wikipedia.org/wiki/Discrete_cosine_transform): the sum that turns values into coefficients.
- [Derivative](https://en.wikipedia.org/wiki/Derivative) and [integral](https://en.wikipedia.org/wiki/Integral): the slope and the area of the curve.
- [Root finding](https://en.wikipedia.org/wiki/Root-finding_algorithm): finding the places where the curve is zero, here by way of an [eigenvalue](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) problem.

**A small example.** The curve t² on the interval from 0 to 2 (from the example in the crate documentation):

```rust
use ricemath_cheb::{Interval, clenshaw::eval_series_on, points::chebyshev_points_second,
    transform::values_to_coeffs};
let iv = Interval::new(0.0_f64, 2.0).unwrap();
let mut x = [0.0; 3];
chebyshev_points_second(&mut x).unwrap();          // 3 points: -1, 0, 1
let values = x.map(|x| iv.from_unit(x) * iv.from_unit(x));  // 0, 1, 4
let mut c = [0.0; 3];
values_to_coeffs(&values, &mut c).unwrap();         // the series
let y = eval_series_on(iv, &c, 1.5).unwrap();       // y is 2.25
```

The test in the crate checks that `y` is within 1e-14 of 2.25, which is 1.5 squared. A second small result, from the test of `values_to_coeffs`: the values 1, 0, 1 of x² at the points -1, 0, 1 give the coefficients 0.5, 0, 0.5. That means x² = (T₀ + T₂) / 2.

![The first four Chebyshev building blocks, T0 to T3, on the range from -1 to 1](../images/chebyshev-terms.svg)

A Chebyshev series is a sum of scaled copies of these curves. Each coefficient says how much of one curve to add.

## Words to know

- **[Interval](https://en.wikipedia.org/wiki/Interval_%28mathematics%29):** the range of inputs, from a left end `a` to a right end `b`. The unit interval runs from -1 to 1.
- **[Chebyshev points](https://en.wikipedia.org/wiki/Chebyshev_nodes):** special places on the interval where you read the function. They are close together near the ends and far apart in the middle. This spacing keeps errors small.
- **Points of the first kind:** n Chebyshev points that do not include the two ends. They are the zeros of the Chebyshev polynomial T_n.
- **Points of the second kind:** n Chebyshev points that include both ends. They are the extreme points of T_(n-1).
- **[Chebyshev series](https://en.wikipedia.org/wiki/Chebyshev_polynomials):** a sum of simple wave-shaped terms, written as a list of numbers.
- **[Coefficient](https://en.wikipedia.org/wiki/Coefficient):** one number in the list of a series. The first coefficient is the term of order 0, and the library uses it as it is (it does not halve it).
- **Value:** the reading of the function at one Chebyshev point.
- **[Clenshaw method](https://en.wikipedia.org/wiki/Clenshaw_algorithm):** a short loop that reads a series at one point. It uses only adds and multiplies.
- **[Barycentric interpolation](https://en.wikipedia.org/wiki/Lagrange_polynomial#Barycentric_form):** a way to read the curve between points directly from the values, with no series.
- **[Weights](https://en.wikipedia.org/wiki/Lagrange_polynomial#Barycentric_form):** fixed numbers that barycentric interpolation multiplies with the values.
- **[Derivative](https://en.wikipedia.org/wiki/Derivative):** the slope of the curve at a point.
- **[Integral](https://en.wikipedia.org/wiki/Integral):** the area under the curve.
- **[Root](https://en.wikipedia.org/wiki/Zero_of_a_function):** a place where the curve equals zero.
- **<abbr title="The largest error that you accept in the result.">Tolerance</abbr>:** the error that you accept.
- **<abbr title="A slice is a part of memory that holds a list of numbers. A work slice is a spare one that the function uses for its own steps.">Work slice</abbr>:** a spare list that you give to a function for its own use. The function does not return it.
- **[Eigenvalue](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors):** a number that describes a square table of numbers. Roots of a series are eigenvalues of a table that the library builds.
- **[Hessenberg matrix](https://en.wikipedia.org/wiki/Hessenberg_matrix):** a square table of numbers with zeros below the first diagonal under the main one.
- **<abbr title="The smallest relative gap between 1 and the next number that the computer can store. It is about 2.2e-16 for f64 and 1.2e-7 for f32.">Machine epsilon</abbr>:** the size of the rounding error of one step, in [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) arithmetic.

## How the parts fit together

![A map of the functions: points, readings, coefficients, then evaluation, calculus, algebra and roots](../images/call-map.svg)

- **Points.** [chebyshev_points_second](#chebyshev_points_second) and [chebyshev_points_first](#chebyshev_points_first) give the places to read your function. Use the second kind when you want the two ends.
- **Interval.** `Interval::new` and its helpers ([Interval::from_unit](#intervalfrom_unit), [Interval::to_unit](#intervalto_unit)) move between your own range and the range -1 to 1. Everything else works on -1 to 1 inside.
- **Samples to series.** [values_to_coeffs](#values_to_coeffs) and [values_first_to_coeffs](#values_first_to_coeffs) turn readings into coefficients. [coeffs_to_values](#coeffs_to_values) and [coeffs_to_values_first](#coeffs_to_values_first) go back.
- **A function to a series.** [from_fn](#from_fn) does the points, the readings and the conversion for you. [from_fn_adaptive](#from_fn_adaptive) also picks the length.
- **Reading the curve.** Use [eval_series](#eval_series) or [eval_series_on](#eval_series_on) with coefficients. Use [barycentric_eval](#barycentric_eval) or [barycentric_eval_first](#barycentric_eval_first) with values. [barycentric_weights_second](#barycentric_weights_second) and [barycentric_weights_first](#barycentric_weights_first) give the weights that those two use inside.
- **Calculus and algebra.** [derivative](#derivative), [integral](#integral), [definite_integral](#definite_integral), [series_add](#series_add) and [series_multiply](#series_multiply) take a series and give a series (or one number).
- **Roots.** [roots](#roots) finds the zeros of a series. It calls [hessenberg_eigenvalues](#hessenberg_eigenvalues) inside. Call `hessenberg_eigenvalues` yourself only if you already have a Hessenberg table.
- **The usual order.** Pick points, read your function, call `values_to_coeffs` (or call `from_fn` or `from_fn_adaptive` and skip the first two steps), then work on the coefficients.

A function named `name` takes `f64`; `name_f32` takes `f32` and rounds once; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. A ratio result is exact only when its row has an exact formula and the returned fraction can hold it. Other ratio forms return `f64` after one input conversion. An integer that `f64` cannot hold exactly is an error. For example, `eval_series(&[2.0], 0.0)` gives `2.0`; `eval_series_f32(&[2.0_f32], 0.0)` gives `2.0`; `uncertainty::eval_series_u(&[2.0], &[0.0], 0.0)` gives `(2.0, 0.0)`; and `eval_series_ratio(&[2_i32], 0_i32, &mut [0.0; 1])` gives `2.0`. See `docs/number-forms.tsv` for the list.

The points drawing shows why the points crowd near the ends: they are equal steps of angle on a half circle, dropped onto the line.

![Equal steps of angle on a half circle, dropped straight down, give Chebyshev points that crowd near -1 and 1](../images/chebyshev-points.svg)

## Points
### chebyshev_points_first
**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.  
**More detail:** The points are the numbers x_j = -cos(π(2j+1)/(2n)) for j = 0 to n-1. They are the zeros of the [Chebyshev polynomial](https://en.wikipedia.org/wiki/Chebyshev_polynomials) T_n, so they are also called the [Chebyshev nodes](https://en.wikipedia.org/wiki/Chebyshev_nodes) of the first kind. They crowd near -1 and 1, as the drawing in [How the parts fit together](#how-the-parts-fit-together) shows. The set is symmetric to the last bit, and the middle point of an odd n is exactly 0. For n = 1 the one point is 0.  
**How it fits:** Call it before you read your function. Then pass the readings to [values_first_to_coeffs](#values_first_to_coeffs) or [barycentric_eval_first](#barycentric_eval_first). Use [chebyshev_points_second](#chebyshev_points_second) when you need the ends.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** The points on the unit interval, from -1 up to 1. The ends are not included.  
**It fails when:** `out` has length 0, or length above 4097.  
**Method:** It uses the cosine formula for the first-kind points.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
### chebyshev_points_second
**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.  
**More detail:** The points are x_j = -cos(πj/(n-1)). They are the extreme points (the tops and bottoms) of the [Chebyshev polynomial](https://en.wikipedia.org/wiki/Chebyshev_polynomials) T_(n-1), and the first and last points are exactly -1 and 1. These are the [Chebyshev nodes](https://en.wikipedia.org/wiki/Chebyshev_nodes) of the second kind. The set is symmetric to the last bit. For n = 1 the one point is 0, not an end.  
**How it fits:** This is the usual first call. Read your function at these points, then call [values_to_coeffs](#values_to_coeffs) or [barycentric_eval](#barycentric_eval), or let [from_fn](#from_fn) do the steps. Use [Interval::from_unit](#intervalfrom_unit) to move the points onto your own range.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** The points on the unit interval, from -1 up to 1. The ends are included.  
**It fails when:** `out` has length 0, or length above 4097.  
**Method:** It uses the cosine formula for the second-kind points.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  

## Interval
### Interval::new
**In plain words:** Makes an interval from a left end and a right end. Use it when your function lives on a range other than -1 to 1.  
**More detail:** An interval is the range of inputs of your curve, from `a` to `b`. This function checks the ends and keeps them. It also checks that half of `b` minus half of `a` is above zero in the number type, so a range that is too narrow for the type fails. All other functions use the interval to move between your range and the range -1 to 1. See [Interval](https://en.wikipedia.org/wiki/Interval_%28mathematics%29).  
**How it fits:** Call it once, then pass the result to [from_fn](#from_fn), [eval_series_on](#eval_series_on), [derivative](#derivative) and the other functions that take an interval. Use [Interval::unit](#intervalunit) if your range is -1 to 1.  
**Inputs:** `a`: left end, in your own units, finite. `b`: right end, in the same units, finite and greater than `a`.  
**Result:** An interval from `a` to `b`.  
**It fails when:** `a` or `b` is not a finite number, `b` is not greater than `a`, or the half width is zero in the number type.  
**Method:** It checks the two ends and stores them.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
### Interval::unit
**In plain words:** Makes the interval from -1 to 1. Use it when your function already lives on that range.  
**More detail:** The unit interval is the range from -1 to 1. The Chebyshev points and polynomials live on this range, so it is the natural choice when your function has no units of its own.  
**How it fits:** Use it with [from_fn](#from_fn) or [derivative](#derivative) when your function is already on -1 to 1. Use [Interval::new](#intervalnew) for any other range.  
**Inputs:** None.  
**Result:** The interval from -1 to 1.  
**It fails when:** It never fails.  
**Method:** It stores -1 and 1.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
### Interval::a
**In plain words:** Tells you the left end of an interval.  
**More detail:** The value is the left end that you gave to [Interval::new](#intervalnew), without change. For the unit interval it is -1.  
**How it fits:** Pair it with [Interval::b](#intervalb) to read both ends of the range.  
**Inputs:** The interval.  
**Result:** The left end, in the units of the interval.  
**It fails when:** It never fails.  
**Method:** It reads the stored value.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
### Interval::b
**In plain words:** Tells you the right end of an interval.  
**More detail:** The value is the right end that you gave to [Interval::new](#intervalnew), without change. For the unit interval it is 1.  
**How it fits:** Pair it with [Interval::a](#intervala) to read both ends of the range.  
**Inputs:** The interval.  
**Result:** The right end, in the units of the interval.  
**It fails when:** It never fails.  
**Method:** It reads the stored value.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
### Interval::mid
**In plain words:** Tells you the middle of an interval.  
**More detail:** The middle is a/2 + b/2. The functions that move points between your range and -1 to 1 shift by this value.  
**How it fits:** [Interval::from_unit](#intervalfrom_unit) and [Interval::to_unit](#intervalto_unit) use the middle and the [half width](#intervalhalf_width).  
**Inputs:** The interval.  
**Result:** The middle point, in the units of the interval.  
**It fails when:** It never fails.  
**Method:** It takes half of the sum of the two ends.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
### Interval::half_width
**In plain words:** Tells you half the length of an interval.  
**More detail:** The half width is b/2 - a/2, and it is always above zero. It is the scale between your range and the range -1 to 1. [derivative](#derivative) divides by it, and [integral](#integral) and [definite_integral](#definite_integral) multiply by it.  
**How it fits:** See [Interval::mid](#intervalmid) for the centre of the range, and [Interval::from_unit](#intervalfrom_unit) for the map that uses both.  
**Inputs:** The interval.  
**Result:** Half of the right end minus the left end, in the units of the interval.  
**It fails when:** It never fails.  
**Method:** It takes half of the difference of the two ends.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
### Interval::from_unit
**In plain words:** Moves a point from the range -1 to 1 onto your interval. Use it to find where a Chebyshev point lies on your own range.  
**More detail:** The map is mid + half_width × x, a straight-line scaling and shifting. The ends map to the ends exactly: -1 gives `a` and 1 gives `b`. The function does not check that `x` is in -1 to 1, so a value outside the range gives a point outside your interval.  
**How it fits:** Use it to turn the output of [chebyshev_points_second](#chebyshev_points_second) into places on your own range. [Interval::to_unit](#intervalto_unit) is the reverse map.  
**Inputs:** `x`: a point on the unit interval. The normal range is -1 to 1.  
**Result:** The matching point on the interval, in its units. The input -1 gives exactly `a`. The input 1 gives exactly `b`.  
**It fails when:** It never fails. It does not check the range of `x`.  
**Method:** It scales and shifts the point.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
### Interval::to_unit
**In plain words:** Moves a point from your interval onto the range -1 to 1. Use it before you read a series on the unit interval.  
**More detail:** The map is (t - mid) / half_width. The ends map exactly: `a` gives -1 and `b` gives 1. The function does not check the range of `t`. Functions such as [eval_series_on](#eval_series_on) call it for you.  
**How it fits:** Use it before [eval_series](#eval_series) or [barycentric_eval](#barycentric_eval) when your point is on your own range. [Interval::from_unit](#intervalfrom_unit) is the reverse map.  
**Inputs:** `t`: a point on the interval, in its units. The normal range is `a` to `b`.  
**Result:** The matching point from -1 to 1. The input `a` gives exactly -1. The input `b` gives exactly 1.  
**It fails when:** It never fails. It does not check the range of `t`.  
**Method:** It shifts and scales the point.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  

## Values and coefficients
### values_to_coeffs
**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.  
**More detail:** The coefficients c_k tell how much of each [Chebyshev polynomial](https://en.wikipedia.org/wiki/Chebyshev_polynomials) T_k the curve holds. The curve is the one polynomial of degree n-1 that passes through all n readings ([polynomial interpolation](https://en.wikipedia.org/wiki/Polynomial_interpolation)). The sum is a [discrete cosine transform](https://en.wikipedia.org/wiki/Discrete_cosine_transform): c_k is a weighted sum of the values times cos(πjk/(n-1)), with the end values halved. The code does the sums directly, so the work grows with n squared. Example from the tests: the values 1, 0, 1 give the coefficients 0.5, 0, 0.5.  
**How it fits:** Take the values from points that [chebyshev_points_second](#chebyshev_points_second) gives. [coeffs_to_values](#coeffs_to_values) goes the other way. Use [values_first_to_coeffs](#values_first_to_coeffs) for first-kind points, or [from_fn](#from_fn) to skip the sampling.  
**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.  
**Result:** The coefficients of the series, in `coeffs`.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.  
**Method:** It applies a cosine transform to the values.
**Sources:** mason2003; status: complete. See [the bibliography](../bibliography/README.md).  
### coeffs_to_values
**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.  
**More detail:** It evaluates the series at each second-kind point with the [Clenshaw algorithm](https://en.wikipedia.org/wiki/Clenshaw_algorithm). The result is the same readings that [values_to_coeffs](#values_to_coeffs) started from, up to rounding error. Use it to check a series, or to get values on the grid after you change the coefficients.  
**How it fits:** It undoes [values_to_coeffs](#values_to_coeffs). For one point that is not on the grid, use [eval_series](#eval_series).  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The values at the second-kind points, in `values`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.  
**Method:** It reads the series at each point with the Clenshaw method.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
### values_first_to_coeffs
**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.  
**More detail:** It is the same idea as [values_to_coeffs](#values_to_coeffs), but the readings sit at the first-kind points (the zeros of T_n). The result is the coefficients of the one polynomial of degree n-1 that passes through the readings. The code uses a [cosine transform](https://en.wikipedia.org/wiki/Discrete_cosine_transform) written for those points, with the direct sums. Do not mix the two kinds of points: values from one kind give wrong coefficients if you treat them as the other kind.  
**How it fits:** Take the values from [chebyshev_points_first](#chebyshev_points_first). [coeffs_to_values_first](#coeffs_to_values_first) goes back. Use [values_to_coeffs](#values_to_coeffs) for second-kind points.  
**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `coeffs`: an empty list to fill. It must have the same length as `values`.  
**Result:** The coefficients of the series, in `coeffs`.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.  
**Method:** It applies a cosine transform for the first-kind points.
**Sources:** mason2003; status: complete. See [the bibliography](../bibliography/README.md).  
### coeffs_to_values_first
**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.  
**More detail:** It evaluates the series at each first-kind point with the [Clenshaw algorithm](https://en.wikipedia.org/wiki/Clenshaw_algorithm). The result matches the readings that [values_first_to_coeffs](#values_first_to_coeffs) started from, up to rounding error.  
**How it fits:** It undoes [values_first_to_coeffs](#values_first_to_coeffs). The points are the ones that [chebyshev_points_first](#chebyshev_points_first) gives.  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `values`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The values at the first-kind points, in `values`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.  
**Method:** It reads the series at each point with the Clenshaw method.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  

## Reading a series
### eval_series
**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.  
**More detail:** The value is the sum of c_k T_k(x) for all k. The [Clenshaw algorithm](https://en.wikipedia.org/wiki/Clenshaw_algorithm) runs a backward loop, b_k = c_k + 2x·b_(k+1) - b_(k+2), and ends with c_0 + x·b_1 - b_2. It needs no cosines and no powers. Any finite `x` is accepted, but the result is accurate only for x from -1 to 1. Outside that range the value grows like |2x| to the power N-1 and carries no accuracy promise. Example from the docs: the series 1, 2, 3 at x = 0.5 gives 0.5.  
**How it fits:** Use [eval_series_on](#eval_series_on) when your point is on your own interval. Use [barycentric_eval](#barycentric_eval) if you hold values and not coefficients.  
**Inputs:** `coeffs`: the series. Length 1 to 4097. Each must be finite. `x`: the point. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value of the series at `x`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `x` is not finite.  
**Method:** It uses the Clenshaw method.
**Sources:** clenshaw1955, mason2003; status: complete. See [the bibliography](../bibliography/README.md).  
### eval_series_on
**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.  
**More detail:** It first moves `t` onto -1 to 1 with [Interval::to_unit](#intervalto_unit). Then it runs the [Clenshaw algorithm](https://en.wikipedia.org/wiki/Clenshaw_algorithm) on the coefficients. The result is accurate for `t` from `a` to `b`. Example from the crate docs: the series of t² on [0, 2] gives 2.25 at t = 1.5.  
**How it fits:** Build the coefficients with [from_fn](#from_fn) or [values_to_coeffs](#values_to_coeffs). Use [eval_series](#eval_series) if your range is -1 to 1.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `t`: the point, in the units of the interval. It must be finite. The result is accurate from `a` to `b`.  
**Result:** The value of the series at `t`.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite.  
**Method:** It moves `t` to the unit interval, then uses the Clenshaw method.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  

## Reading values between points
### barycentric_weights_second
**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.  
**More detail:** The weights are w_j = (-1)^j, with the first and last halved when n is above 1. For n = 3 they are 0.5, -1, 0.5. They come from the paper on [barycentric Lagrange interpolation](https://en.wikipedia.org/wiki/Lagrange_polynomial#Barycentric_form) by Berrut and Trefethen, which the code cites. They do not depend on your function.  
**How it fits:** [barycentric_eval](#barycentric_eval) computes these weights by itself, so you need this call only to look at them. [barycentric_weights_first](#barycentric_weights_first) is the first-kind version.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** n weights, one for each point.  
**It fails when:** `out` has length 0, or length above 4097.  
**Method:** It uses the closed formula for the weights, which alternate in sign.
**Sources:** berrut2004; status: complete. See [the bibliography](../bibliography/README.md).  
### barycentric_weights_first
**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.  
**More detail:** The weight of point j has the size sin(π(2j+1)/(2n)), and its sign alternates with j. They are the weights of [barycentric interpolation](https://en.wikipedia.org/wiki/Lagrange_polynomial#Barycentric_form) for the first-kind points. They do not depend on your function.  
**How it fits:** [barycentric_eval_first](#barycentric_eval_first) computes them by itself. See [barycentric_weights_second](#barycentric_weights_second) for the other kind.  
**Inputs:** `out`: an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.  
**Result:** n weights, one for each point.  
**It fails when:** `out` has length 0, or length above 4097.  
**Method:** It uses the closed formula for the first-kind weights.
**Sources:** berrut2004; status: complete. See [the bibliography](../bibliography/README.md).  
### barycentric_eval
**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.  
**More detail:** It uses the second [barycentric formula](https://en.wikipedia.org/wiki/Lagrange_polynomial#Barycentric_form): the sum of w_j·value_j/(x - x_j), divided by the sum of w_j/(x - x_j). The result is the same polynomial as the series, but you never build the series. If `x` is one of the points, you get that reading back exactly. The result is accurate for x from -1 to 1. Example from the docs: the values 2, 5, 7 at x = -1 give 2.  
**How it fits:** Take the values at the points from [chebyshev_points_second](#chebyshev_points_second). Use [eval_series](#eval_series) if you hold coefficients, and [barycentric_eval_first](#barycentric_eval_first) for first-kind points.  
**Inputs:** `values`: readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.  
**Method:** It uses the barycentric formula with the second-kind weights.
**Sources:** berrut2004, higham2004; status: complete. See [the bibliography](../bibliography/README.md).  
### barycentric_eval_first
**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.  
**More detail:** It uses the same [barycentric formula](https://en.wikipedia.org/wiki/Lagrange_polynomial#Barycentric_form) as [barycentric_eval](#barycentric_eval), with the first-kind weights. If `x` is one of the points, you get that reading back exactly. The result is accurate for x from -1 to 1.  
**How it fits:** Take the values at the points from [chebyshev_points_first](#chebyshev_points_first). See [barycentric_eval](#barycentric_eval) for second-kind points.  
**Inputs:** `values`: readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. `x`: the point to read. It must be finite. The result is accurate for -1 to 1.  
**Result:** The value at `x`. If `x` is one of the points, you get that exact reading.  
**It fails when:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.  
**Method:** It uses the barycentric formula with the first-kind weights.
**Sources:** berrut2004, higham2004; status: complete. See [the bibliography](../bibliography/README.md).  

## Building a series from a function
### from_fn
**In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.  
**More detail:** It calls your function once at each of the n second-kind points, moved onto your interval. It then turns the readings into coefficients with the same sums as [values_to_coeffs](#values_to_coeffs). The result is the one polynomial of degree n-1 that agrees with your function at those points ([interpolation](https://en.wikipedia.org/wiki/Polynomial_interpolation)). A smooth function needs few terms. A function with a corner, such as the absolute value, needs many. Example from the docs: the function t on [0, 2] gives the coefficients 1, 1.  
**How it fits:** Use [from_fn_adaptive](#from_fn_adaptive) when you do not know n. Check the result with [eval_series_on](#eval_series_on). Use [values_to_coeffs](#values_to_coeffs) if you already hold the readings.  
**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `coeffs`: an empty list to fill. Its length n is the number of terms. Allowed: 1 to 4097. `work`: a work slice with length at least n.  
**Result:** The n coefficients of the series, in `coeffs`.  
**It fails when:** `coeffs` is empty or longer than 4097, `work` is shorter than n, or `f` returns a number that is not finite.  
**Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
### from_fn_adaptive
**In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.  
**More detail:** It tries 17, 33, 65 points and so on (each size is 2n-1 of the one before), up to 4097 or the room in `coeffs`. At each size it builds the coefficients. A size passes when every coefficient in the upper half is at most a threshold: the largest reading times the larger of `tol` and 8·√n times [machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon). It stops at the first two sizes in a row that pass, cuts the tail below the threshold, and returns the kept length L. Your function is called again at every size, so the number of calls is the sum of the sizes. A function with a corner may never pass, and then the call fails with a no-convergence error.  
**How it fits:** Use it when you do not know how many terms you need. Read only `coeffs[..L]` afterwards, with [eval_series_on](#eval_series_on), [roots](#roots) or [definite_integral](#definite_integral). Use [from_fn](#from_fn) when you know the length.  
**Inputs:** `f`: your function. It must return a finite number at each point of the interval. `interval`: the range to cover. `tol`: the error that you accept, a number above 0 and below 1. `coeffs`: an empty list to fill. Its length must be at least 33. `work`: a work slice. It must hold the largest size that fits in `coeffs`. The sizes are 17, 33, 65, and so on, up to 4097.  
**Result:** The number of terms that it kept. The coefficients are in the start of `coeffs`.  
**It fails when:** `tol` is not finite or not between 0 and 1, `coeffs` or `work` is too short, `f` returns a number that is not finite, or no size is enough for the tolerance.  
**Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.
**Sources:** aurentz2017; status: a gap: source not read: read none and locator missing. See [the bibliography](../bibliography/README.md).  

## Slope and area
### derivative
**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.  
**More detail:** The derivative of a Chebyshev series is again a Chebyshev series, and the library finds its coefficients with a short backward recurrence: each new coefficient is the one two places up plus 2k times c_k (k is its place in the list). The first one is halved, and all are divided by the half width of the interval, because the curve is stretched from -1 to 1 onto your range. The result has the same length, so the last coefficient is zero. See the [derivative](https://en.wikipedia.org/wiki/Derivative). Example from the docs: the series 1, 4 on [0, 4] gives 2, 0.  
**How it fits:** Read the slope at a point with [eval_series_on](#eval_series_on) on the result. [integral](#integral) is the inverse, up to a constant. Find flat spots by passing the result to [roots](#roots).  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. It must have the same length as `coeffs`.  
**Result:** The coefficients of the slope series, in `out`. The last one is zero.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has a different length.  
**Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.
**Sources:** mason2003; status: complete. See [the bibliography](../bibliography/README.md).  
### integral
**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.  
**More detail:** It finds the series of the running area from `a` to `t`. Each new coefficient is (c_(k-1) - c_(k+1)) / (2k), and the constant is chosen so that the area at `a` is zero. All coefficients are multiplied by the half width of the interval. The output has one more entry than the input. See the [integral](https://en.wikipedia.org/wiki/Integral). Example from the docs: the constant 3 on [0, 4] gives the series 6, 6, which is 6 + 6·x, and equals 0 at x = -1 and 12 at x = 1.  
**How it fits:** Read the area up to a point with [eval_series_on](#eval_series_on). Use [definite_integral](#definite_integral) when you need only the total. [derivative](#derivative) undoes it.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite. `out`: an empty list to fill. Its length must be one more than the length of `coeffs`.  
**Result:** The coefficients of the area series, in `out`. The area at the left end is zero.  
**It fails when:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length.  
**Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.
**Sources:** mason2003; status: complete. See [the bibliography](../bibliography/README.md).  
### definite_integral
**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.  
**More detail:** Only the even-numbered terms add area over the whole range, because the odd ones cancel. The area of the term T_k from -1 to 1 is 2/(1-k²) for even k. The function adds c_k times that number and multiplies the sum by the half width. Example from the docs: the constant 3 on [0, 4] gives 12. See [numerical integration](https://en.wikipedia.org/wiki/Numerical_integration) for the wider topic.  
**How it fits:** It gives the value at the right end of the series that [integral](#integral) builds, with no output list. Make the coefficients with [from_fn_adaptive](#from_fn_adaptive) first.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Length 1 to 4097. Each must be finite.  
**Result:** The area, in the units of the curve times the units of the interval.  
**It fails when:** `coeffs` is empty or longer than 4097, or a coefficient is not finite.  
**Method:** It adds the known area of each even term and scales by the half width.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  

## Adding and multiplying series
### series_add
**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.  
**More detail:** The sum of two Chebyshev series is a Chebyshev series whose coefficients are the sums of the matching coefficients. The shorter series counts as having zeros at the end. The output has the length of the longer input. Both series must be on the same interval. Example from the docs: 1, 2 plus 3, 0, 4 gives 4, 2, 4.  
**How it fits:** Check the result with [eval_series](#eval_series). Use [series_multiply](#series_multiply) for a product.  
**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. The lengths may differ. `out`: an empty list to fill. Its length must equal the longer of the two.  
**Result:** The sum series, in `out`.  
**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has the wrong length.  
**Method:** It adds the coefficients one by one. A missing coefficient counts as zero.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
### series_multiply
**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.  
**More detail:** The rule is T_i × T_j = (T_(i+j) + T_|i-j|) / 2, a fact about [Chebyshev polynomials](https://en.wikipedia.org/wiki/Chebyshev_polynomials). The function applies it to every pair of terms and adds the results. The exact product has length a + b - 1. If `out` is shorter, the high terms are dropped and not reported. Example from the docs: T_1 times T_1 gives 0.5, 0, 0.5, which is (T_0 + T_2) / 2.  
**How it fits:** Give `out` the length a + b - 1 to keep every term. [series_add](#series_add) adds the same kind of series. You can also sample a product with [from_fn](#from_fn).  
**Inputs:** `a`: the first series. Length 1 to 4097. Each must be finite. `b`: the second series, with the same rules. `out`: an empty list to fill. Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost.  
**Result:** The product series, in `out`. Terms that do not fit in `out` are dropped.  
**It fails when:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has length 0 or above 4097.  
**Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  

## Roots and eigenvalues
### roots
**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.  
**More detail:** The method turns root finding into an [eigenvalue](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) problem. The series becomes a small square table, a colleague matrix (a relative of the [companion matrix](https://en.wikipedia.org/wiki/Companion_matrix)) in [Hessenberg](https://en.wikipedia.org/wiki/Hessenberg_matrix) form. The eigenvalues of the table are the roots. The function keeps an eigenvalue when its imaginary part is tiny and its real part lies inside the interval, and then polishes it with at most two [Newton](https://en.wikipedia.org/wiki/Newton%27s_method) steps. A double root has no promise about accuracy or count. Example from the docs: the series 0.25, 1 has one root at -0.25.  
**How it fits:** To find where a curve reaches a level, subtract the level from the first coefficient. The inside work is done by [hessenberg_eigenvalues](#hessenberg_eigenvalues). Use [derivative](#derivative) first to find flat spots, and [eval_series_on](#eval_series_on) to check a root.  
**Inputs:** `interval`: the range of the series. `coeffs`: the series. Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256. `out`: an empty list to fill. It must hold at least d entries, where d is the degree. `work`: a work slice with at least d times d plus 2 times d entries.  
**Result:** The number of real roots found. The roots are in the start of `out`, in rising order, in the units of the interval.  
**It fails when:** `coeffs` has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, `out` or `work` is too short, or the eigenvalue step does not finish.  
**Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.
**Sources:** good1961, trefethen2013; status: a gap: source not read: read none and locator missing. See [the bibliography](../bibliography/README.md).  
### hessenberg_eigenvalues
**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.  
**More detail:** The input is a real square table with zeros below the first diagonal under the main one (a [Hessenberg matrix](https://en.wikipedia.org/wiki/Hessenberg_matrix)). The method is the [QR algorithm](https://en.wikipedia.org/wiki/QR_algorithm) with Francis double shifts: it repeats a small orthogonal step on the table until the numbers under the diagonal vanish. Some eigenvalues come in pairs of complex numbers, with a real part in `re` and an imaginary part in `im`. The results are sorted by real part, then by imaginary part. The function changes `h`. Example from the docs: the quarter-turn table 0, -1, 1, 0 gives the eigenvalues -i and i.  
**How it fits:** [roots](#roots) calls it for you with the matrix of a series. Call it yourself only when you already have a table in Hessenberg form.  
**Inputs:** `h`: the table, as n times n numbers, row by row. The function changes it. Numbers on and above the first lower diagonal must be finite. `n`: the size, from 1 to 256. `re`: an empty list of length n for the real parts. `im`: an empty list of length n for the imaginary parts.  
**Result:** The eigenvalues, as real parts in `re` and imaginary parts in `im`.  
**It fails when:** `n` is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps.  
**Method:** It uses the shifted QR method.
**Sources:** golub2013; status: a gap: source not read: read none and locator missing. See [the bibliography](../bibliography/README.md).  

## Best polynomial
Rust, Go, Ada, WebAssembly and JavaScript, C, Python (ctypes), R, Perl, Fortran, Java and C#: minimax (WebAssembly and JavaScript: `minimax`, `minimaxWeighted`, `minimaxWorkLen`; Go: `Minimax`, `MinimaxWeighted`, `MinimaxWorkLen`; Ada: `Minimax`, `Minimax_Weighted`, `Minimax_Work_Len` in the package `Remez`). The Excel add-in does not have them: a worksheet cannot pass a callback. minimax, minimax_weighted, minimax_work_len. In C, Python, Perl, Fortran, Java and C# the single-precision forms end in `_f32`. COBOL and the Excel XLL cannot offer them, because the functions take callbacks: those pages name the functions with that reason. MATLAB and Octave do not have them yet. Python's pyo3 module does not have them yet; the ctypes layer serves the names. R has no `_f32` forms.
### minimax
**In plain words:** Finds the polynomial of a given degree that has the smallest possible largest error against a function. Use it when a near-best series is not good enough.  
**More detail:** The method is the [Remez algorithm](https://en.wikipedia.org/wiki/Remez_algorithm). It starts with the extreme points of a Chebyshev polynomial, makes the error equal in size and opposite in sign at `degree + 2` points, then moves the points to the largest errors, until the largest error is within `tol` of the levelled error. Example: `minimax(|x: f64| x.abs(), -1.0, 1.0, 2, MinimaxOptions::default(), &mut c, &mut work)` gives the error 1/8.  
**How it fits:** [from_fn](#from_fn) gives a near-best series with less work. [minimax_weighted](#minimax_weighted) takes a weight for a relative error. [minimax_work_len](#minimax_work_len) gives the size of `work`.  
**Inputs:** `f`: the function, continuous on `[a, b]`. `a`, `b`: the ends, `a < b`. `degree`: 0 to 50. `options`: `tol` (default 0.001) and `max_iter` (default 60). `coeffs`: an empty list of length `degree + 1`. `work`: a list with at least `7 (degree + 2) + 2` entries.  
**Result:** The Chebyshev coefficients in `coeffs`, and the levelled error, the largest measured error, the iteration count and the status.  
**It fails when:** `degree` is above 50, `a` or `b` is not finite or `b` is not above `a`, `tol` is not above 0, `max_iter` is 0, `coeffs` or `work` has the wrong length, `f` returns a number that is not finite, or the iteration does not finish.  
**Method:** It uses the Remez exchange with barycentric weights.
**Sources:** none; status: a gap: no source with a locator: the spec names a web article that has no locator. See [the bibliography](../bibliography/README.md).  
### minimax_weighted
**In plain words:** Finds the polynomial that makes the largest weighted error `w (p - f)` as small as possible. Use the weight `1 / |f|` for the relative error.  
**More detail:** It is the same method as [minimax](#minimax), with a weight `w(t) > 0`. Example: with `f = exp` and `w = exp(-t)` on `[0, 1]`, degree 1, the relative error is about 0.0616.  
**How it fits:** [minimax](#minimax) is this function with `w = 1`.  
**Inputs:** `f`, `w`: the function and the weight. `interval`: the range. The other inputs are the same as for [minimax](#minimax).  
**Result:** The same as [minimax](#minimax), in the units of `w f`.  
**It fails when:** The same as [minimax](#minimax), or when `w` is not finite or not above 0.  
**Method:** The same as [minimax](#minimax).
**Sources:** none; status: a gap: same method as minimax, which is a gap. See [the bibliography](../bibliography/README.md).  
### minimax_work_len
**In plain words:** Gives the length of the `work` list that [minimax](#minimax) needs. Example: for degree 2 it gives 30.  
**More detail:** The length is `7 (degree + 2) + 2`.  
**How it fits:** Call it before [minimax](#minimax) or [minimax_weighted](#minimax_weighted).  
**Inputs:** `degree`: 0 to 50.  
**Result:** The number of entries.  
**It fails when:** `degree` is above 50.  
**Method:** It counts.
**Sources:** none; status: complete. See [the bibliography](../bibliography/README.md).  
## Forms with a standard deviation in Java, Fortran, COBOL and Excel XLL
Java, Fortran and COBOL now have `values_to_coeffs_u`, `coeffs_to_values_u` and `eval_series_u` (Java: `valuesToCoeffsU`, `coeffsToValuesU`, `evalSeriesU`). Each input has a standard deviation, and each result has one. They fail for a NaN, an infinity, a negative standard deviation or unequal lengths. The Excel XLL has `series_extrema`, `series_quotient` and `series_compose`, and the `_U` forms of the three functions. The XLL does not offer the functions with a callback (`from_fn`, `from_fn_adaptive`, `minimax`): a worksheet cannot pass a function as an argument.

## Fast transforms and amplitude and phase in Fortran and COBOL
The Fortran package ([fortran/README.md](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md)) and the COBOL binding ([cobol/README.md](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md)) now have these functions of the C library: `values_to_coeffs_fast`, `values_first_to_coeffs_fast`, `coeffs_to_values_fast`, `coeffs_to_values_first_fast`, `fast_work_len` and `amplitude_phase`.
- **Fast transforms.** They do the work of [values_to_coeffs](#values_to_coeffs), [values_first_to_coeffs](#values_first_to_coeffs), [coeffs_to_values](#coeffs_to_values) and [coeffs_to_values_first](#coeffs_to_values_first) with a fast cosine transform, for 1 to 16777216 entries. Units are the same as in the plain forms. You give a `work` list that is at least `fast_work_len(n)` entries long. They fail for unequal lengths, a short `work` or a value that is not finite.
- **amplitude_phase.** It turns a real and an imaginary part, each with a standard deviation, into the amplitude, the phase in radians and their standard deviations. It fails when the amplitude is not larger than the noise.
- **Example, real output.** For the values 1, 0, 1, `fast_work_len` gives 76 and the fast transform gives the coefficients 0.5, 0 (to rounding) and 0.5. For the real part 3 and the imaginary part 4 with no noise, `amplitude_phase` gives the amplitude 5 and the phase 0.927295.
- **Not offered.** `from_fn_adaptive` is not in COBOL. The C library calls your function with a number in a register, and a COBOL program takes its arguments by address. The reason is on the [COBOL page](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md). The `_u` forms are not in Fortran or COBOL yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The Excel XLL also has `CHEB.MINIMAX_WORK_LEN(degree)` for the scratch length in elements
and `CHEB.VERSION()` for the C library version text. The degree is an integer from 0 to 50.
