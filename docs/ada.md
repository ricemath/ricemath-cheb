# ricemath-cheb, for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

## What the library does

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find its slope and its area, and add or multiply two curves.

The Ada package `ricemath_cheb` is a native Ada 2022 port of the Rust crate. It does not call Rust or C. Each routine is a procedure with an `Error` value as its last parameter. A routine does not raise an exception for a bad input. It sets the error and leaves its result unchanged.

More about the library: [https://ricemath.com/cheb](https://ricemath.com/cheb).

## Install

Install the crate with `alr with ricemath_cheb`. If the registry does not have this version, build it from the source:

Use a copy of this repository. The crate name in `ada/alire.toml` is `ricemath_cheb`. In your own Alire crate, run:

```sh
git clone https://github.com/ricemath/ricemath-cheb
alr with ricemath_cheb --use=/path/to/ricemath-cheb/ada
```

Or build the project file in `ada/` with `gprbuild`:

```sh
git clone https://github.com/ricemath/ricemath-cheb
gprbuild -P ricemath-cheb/ada/ricemath_cheb.gpr -XRICEMATH_OBJ=obj
```

Use an Ada 2022 compiler (GNAT 13 or newer). The tests need AUnit: add `-XRICEMATH_TESTS=yes`. Run them from the root of the clone.

## How to call a routine

Each routine is in a generic package. Make an instance for your float type, then call the routines of the instance:

```ada
with Ricemath_Cheb.Transform;
package Tr is new Ricemath_Cheb.Transform (Long_Float);
```

The generic parameter `Real` is `Float` or `Long_Float`. The vector types are arrays with the index type `Natural`. The first index may be any value: the routines use only the length.

An interval is two values `A` and `B` of type `Real`. They must be finite, and `A` must be less than `B`. A series has 1 to 4097 coefficients (`Max_Len`). A matrix has an order of 1 to 256 (`Max_Order`).

## Errors

The type `Error` has the kind `Ok` or one of six error kinds. `Display` gives the same text as the Rust crate.

| Kind | When |
|---|---|
| `Invalid_Input` | A value is not finite, or has a bad value. It names the parameter. |
| `Too_Large` | A length is above its limit. |
| `Length_Mismatch` | A result list has the wrong length. |
| `Slice_Too_Short` | A work list is too short. |
| `Empty_Slice` | A list has no element. |
| `No_Convergence` | An iteration did not finish. |

Helper subprograms of the package `Ricemath_Cheb`: `Name` makes a bounded name from a string, `Image` gives the decimal text of a `Size_Type`, and `Display` gives the text of an `Error`.

## Functions

In the sections below, `Result` is an `Error` that you declare. Check `Result.Kind = Ok` after each call. In the examples, `Cs` is a series and `Out_V` is a result list.

### `Chebyshev_Points_First`
**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.

**Call:** `Pts.Chebyshev_Points_First (Output, Result);` in the package `Ricemath_Cheb.Points`.
**Parameters:** `Output` (`Pts.Vector`, in out): the list to fill. Its length n is the number of points.
**Units:** none. The points are on the unit interval, in rising order.
**Limits:** n is 1 to 4097.
**Result:** the n points. The first kind points do not include -1 or 1.
**Errors:** `Empty_Slice` "out"; `Too_Large` "out". The output does not change on error.
**Example:** `Pts.Chebyshev_Points_First (Out_V, Result);`

### `Chebyshev_Points_Second`
**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.

**Call:** `Pts.Chebyshev_Points_Second (Output, Result);`
**Parameters:** `Output` (`Pts.Vector`, in out): the list to fill.
**Units:** none. The points are on the unit interval, in rising order.
**Limits:** n is 1 to 4097. For n = 1 the point is 0.
**Result:** the n points, from -1 to 1.
**Errors:** as `Chebyshev_Points_First`.
**Example:** `Pts.Chebyshev_Points_Second (Out_V, Result);`

### `Eval_Series`
**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.

**Call:** `C.Eval_Series (Coeffs, X, Value, Result);` in the package `Ricemath_Cheb.Clenshaw`.
**Parameters:** `Coeffs` (`C.Vector`): the series. `X` (`Real`): the point. `Value` (`Real`, in out): the result.
**Units:** `X` has no unit. `Value` has the unit of the series.
**Limits:** 1 to 4097 coefficients, all finite. `X` is finite. The result is accurate for -1 to 1.
**Result:** the sum of the coefficients times the Chebyshev polynomials at `X`.
**Errors:** `Empty_Slice`, `Too_Large` or `Invalid_Input` for "coeffs"; `Invalid_Input` "x". `Value` does not change on error.
**Example:** `C.Eval_Series (Cs, 0.5, V, Result);`

### `Eval_Series_On`
**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.

**Call:** `C.Eval_Series_On (A, B, Coeffs, T, Value, Result);`
**Parameters:** `A`, `B`: the interval. `Coeffs`: the series. `T`: the point. `Value` (in out): the result.
**Units:** `T`, `A` and `B` have the same unit. `Value` has the unit of the series.
**Limits:** as `Eval_Series`. `T` is finite. The result is accurate from `A` to `B`.
**Result:** the value of the series at `T`.
**Errors:** the errors of `Eval_Series` for "coeffs", then `Invalid_Input` "t".
**Example:** `C.Eval_Series_On (0.0, 2.0, Cs, 1.5, V, Result);`

### `Barycentric_Weights_First`
**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.

**Call:** `Bar.Barycentric_Weights_First (Output, Result);` in the package `Ricemath_Cheb.Barycentric`.
**Parameters:** `Output` (in out): the list to fill. Its length n is the number of points.
**Units:** none.
**Limits:** n is 1 to 4097.
**Result:** the n weights, each plus or minus a sine value.
**Errors:** `Empty_Slice` "out"; `Too_Large` "out". The output does not change on error.
**Example:** `Bar.Barycentric_Weights_First (Out_V, Result);`

### `Barycentric_Weights_Second`
**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.

**Call:** `Bar.Barycentric_Weights_Second (Output, Result);`
**Parameters:** `Output` (in out): the list to fill.
**Units:** none.
**Limits:** n is 1 to 4097.
**Result:** the n weights. They are 1 and -1 in turn, and the two ends are halved.
**Errors:** as `Barycentric_Weights_First`.
**Example:** `Bar.Barycentric_Weights_Second (Out_V, Result);`

### `Derivative`
**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.

**Call:** `Cal.Derivative (A, B, Coeffs, Output, Result);` in the package `Ricemath_Cheb.Calculus`.
**Parameters:** `A`, `B`: the interval. `Coeffs`: the series. `Output` (in out): the list to fill.
**Units:** the unit of the series per unit of the interval.
**Limits:** 1 to 4097 coefficients, all finite. `Output` has the same length as `Coeffs`.
**Result:** the series of the derivative.
**Errors:** the errors of "coeffs"; `Length_Mismatch` "out".
**Example:** `Cal.Derivative (0.0, 2.0, Cs, Out_V, Result);`

### `Integral`
**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.

**Call:** `Cal.Integral (A, B, Coeffs, Output, Result);`
**Parameters:** as `Derivative`.
**Units:** the unit of the series times the unit of the interval.
**Limits:** `Output` has one more entry than `Coeffs`.
**Result:** the series of the integral. It is 0 at `A`.
**Errors:** the errors of "coeffs"; `Length_Mismatch` "out".
**Example:** `Cal.Integral (0.0, 2.0, Cs, Out_V, Result);`

### `Definite_Integral`
**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.

**Call:** `Cal.Definite_Integral (A, B, Coeffs, Value, Result);`
**Parameters:** `A`, `B`: the interval. `Coeffs`: the series. `Value` (in out): the area.
**Units:** the unit of the series times the unit of the interval.
**Limits:** 1 to 4097 coefficients, all finite.
**Result:** the area from `A` to `B`.
**Errors:** the errors of "coeffs".
**Example:** `Cal.Definite_Integral (0.0, 2.0, Cs, V, Result);`

### `Series_Add`
**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.

**Call:** `Alg.Series_Add (A, B, Output, Result);` in the package `Ricemath_Cheb.Algebra`.
**Parameters:** `A`, `B`: the two series. `Output` (in out): the list to fill.
**Units:** the unit of the added curves.
**Limits:** 1 to 4097 coefficients each. The lengths may differ. `Output` has the length of the longer series.
**Result:** the sum, with the shorter series padded with zero.
**Errors:** `Empty_Slice`, `Too_Large` or `Invalid_Input` for "a" and "b"; `Length_Mismatch` "out".
**Example:** `Alg.Series_Add (Cs, Cs, Out_V, Result);`

### `Series_Multiply`
**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.

**Call:** `Alg.Series_Multiply (A, B, Output, Result);`
**Parameters:** as `Series_Add`.
**Units:** the product of the units of `A` and `B`.
**Limits:** `Output` has 1 to 4097 entries. If it is too short, the end of the product is lost.
**Result:** the first coefficients of the product.
**Errors:** the errors of "a" and "b"; `Empty_Slice` or `Too_Large` "out".
**Example:** `Alg.Series_Multiply (Cs, Cs, Out_V, Result);`

### `Series_Quotient`
**In plain words:** Divides one series by another. Use it when you need the curve a / b on [-1, 1] as one series.

**Call:** `Con.Series_Quotient (A, B, Coeffs, Work, Result);` in the package `Ricemath_Cheb.Construct`.
**Parameters:** `A`, `B`: the two series on [-1, 1]. `Coeffs` (in out): the list to fill; its length is the number of terms of the answer. `Work` (in out): scratch space, at least twice the length of `Coeffs`.
**Units:** the unit of `A` divided by the unit of `B`.
**Limits:** 1 to 4097 coefficients. `B` must have no zero on [-1, 1]. If `Coeffs` is too short for the quotient, the answer is less exact and no error reports it.
**Result:** the series that matches a / b at the Chebyshev points of the second kind.
**Errors:** `Invalid_Input`, `Empty_Slice` or `Too_Large` for "a" and "b" and "coeffs"; `Slice_Too_Short` "work"; `Invalid_Input` "b" at a sample where `B` is zero or the quotient is not finite. `Coeffs` does not change on error.
**Example:** `Con.Series_Quotient ([0.0, 1.0], [2.0], C, W, Result);` with `C` of length 2 and `W` of length 6 gives `C = [0.0, 0.5]`.

### `Series_Compose`
**In plain words:** Puts one series into another, f (g (x)). Use it when `g` stays inside [-1, 1].

**Call:** `Con.Series_Compose (F, G, Coeffs, Work, Result);`
**Parameters:** as `Series_Quotient`.
**Units:** the outer series `F` takes the unit of the values of `G` as its argument. The answer has the unit of `F`.
**Limits:** as `Series_Quotient`. `G` must stay in [-1, 1].
**Result:** the series that matches f (g (x)) at the Chebyshev points of the second kind.
**Errors:** as `Series_Quotient`, but `Invalid_Input` "g" at a sample where `abs G > 1`.
**Example:** `Con.Series_Compose ([0.0, 0.0, 1.0], [0.0, 1.0], D, W, Result);` with `D` of length 3 gives `D = [0.0, 5.55E-17, 1.0]`.

### `Amplitude_Phase`
**In plain words:** Gives the size and the angle of a complex number, with their standard deviations. Use it when the real and the imaginary part have independent errors.

**Call:** `Unc.Amplitude_Phase (Re, Re_Std, Im, Im_Std, Amp, Amp_Std, Phase, Phase_Std, Result);` in the package `Ricemath_Cheb.Uncertainty`.
**Parameters:** `Re`, `Im`: the two parts. `Re_Std`, `Im_Std`: their standard deviations. The four outputs are in out.
**Units:** `Amp` and `Amp_Std` have the unit of `Re`. `Phase` and `Phase_Std` are in radians; `Phase` is in [-pi, pi].
**Limits:** all inputs finite; the standard deviations are not negative.
**Result:** the amplitude, its standard deviation, the phase and its standard deviation.
**Errors:** `Invalid_Input` "re" when `Re` or `Im` is not finite; `Invalid_Input` "std_dev" when a deviation is negative or not finite; `Invalid_Input` "amplitude" when the amplitude is not more than sqrt (Re_Std^2 + Im_Std^2). The outputs do not change on error.
**Example:** `Unc.Amplitude_Phase (3.0, 0.0, 4.0, 0.0, A, As, P, Ps, Result);` gives `A = 5.0`, `As = 0.0`, `P = 0.927295218001612`, `Ps = 0.0`. The call `Unc.Amplitude_Phase (0.1, 1.0, 0.1, 1.0, ...)` gives the error `invalid input amplitude: zero within its uncertainty`.

### `Barycentric_Eval`
**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.

**Call:** `Bar.Barycentric_Eval (Values, X, Value, Result);`
**Units:** `Values` and `Value` have the unit of the curve; `X` is a number without unit.
**Errors:** `Empty_Slice`, `Too_Large` or `Invalid_Input` "values" when the values are empty, too many or not finite; `Invalid_Input` "x" when `X` is not finite. `Value` does not change on error.
**Example:** `Bar.Barycentric_Eval ([1.0, 0.0, 1.0], 0.5, V, Result);` gives `V = 0.25`.

### `Barycentric_Eval_First`
**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.

**Call:** `Bar.Barycentric_Eval_First (Values, X, Value, Result);`
**Units:** as `Barycentric_Eval`.
**Errors:** as `Barycentric_Eval`.
**Example:** `Bar.Barycentric_Eval_First ([0.5, 0.5], 0.0, V, Result);` gives `V = 0.5`.

### `Barycentric_Derivative`
**In plain words:** Gives the slope of the curve between its samples at the second-kind points, with no series.

**Call:** `Bar.Barycentric_Derivative (Values, X, Value, Result);`
**Units:** `Value` has the unit of `Values` per unit of `X`.
**Errors:** `Empty_Slice`, `Too_Large` or `Invalid_Input` "values" when the values are empty, too many or not finite; `Invalid_Input` "x" when `X` is not finite. `Value` does not change on error.
**Example:** `Bar.Barycentric_Derivative ([1.0, 0.0, 1.0], 0.5, V, Result);` gives `V = 1.0`.

### `Barycentric_Derivative_First`
**In plain words:** Gives the slope of the curve between its samples at the first-kind points, with no series.

**Call:** `Bar.Barycentric_Derivative_First (Values, X, Value, Result);`
**Units:** as `Barycentric_Derivative`.
**Errors:** as `Barycentric_Eval`.
**Example:** `Bar.Barycentric_Derivative_First ([0.5, 0.5], 0.0, V, Result);` gives `V = 0.0`.

### `Values_To_Coeffs_U`
**In plain words:** Turns readings with standard deviations into a series with standard deviations.

**Call:** `Unc.Values_To_Coeffs_U (Values, Std_Dev, Coeffs, Coeffs_Std, Result);`
**Units:** `Coeffs` has the unit of `Values`; `Coeffs_Std` has the same unit.
**Errors:** The errors of the plain function; `Invalid_Input` or `Length_Mismatch` "std_dev" when a deviation is negative, not finite, or its length is not 1 or the input length; `Length_Mismatch` of the output deviations. The outputs do not change on error.
**Example:** `Unc.Values_To_Coeffs_U ([1.0, 2.0, 4.0], [0.0], C, S, Result);` gives `S = [0.0, 0.0, 0.0]`.

### `Coeffs_To_Values_U`
**In plain words:** Turns a series with standard deviations back into readings with standard deviations.

**Call:** `Unc.Coeffs_To_Values_U (Coeffs, Std_Dev, Values, Values_Std, Result);`
**Units:** `Values` has the unit of `Coeffs`; `Values_Std` has the same unit.
**Errors:** The errors of the plain function; `Invalid_Input` or `Length_Mismatch` "std_dev" when a deviation is negative, not finite, or its length is not 1 or the input length; `Length_Mismatch` of the output deviations. The outputs do not change on error.
**Example:** `Unc.Coeffs_To_Values_U ([2.5, 1.5, 1.0], [0.0], V, S, Result);` gives `S = [0.0, 0.0, 0.0]`.

### `Eval_Series_U`
**In plain words:** Tells you the value of a series, and its standard deviation, at one point on the range -1 to 1.

**Call:** `Unc.Eval_Series_U (Coeffs, Std_Dev, X, Value, Std, Result);`
**Units:** `Value` and `Std` have the unit of `Coeffs`.
**Errors:** The errors of the plain function; `Invalid_Input` or `Length_Mismatch` "std_dev" when a deviation is negative, not finiteor its length is not 1 or the input length. The outputs do not change on error.
**Example:** `Unc.Eval_Series_U ([1.0, 2.0], [0.0], 0.0, V, S, Result);` gives `V = 1.0`, `S = 0.0`.

### `Hessenberg_Eigenvalues`
**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.

**Call:** `Eig.Hessenberg_Eigenvalues (H, N, Re, Im, Result);` in the package `Ricemath_Cheb.Eigen`.
**Parameters:** `H` (in out): the table, n times n numbers, row by row. `N` (`Size_Type`): the size. `Re`, `Im` (in out): the real and imaginary parts.
**Units:** the eigenvalues have the unit of the table.
**Limits:** `N` is 1 to 256. `Re` and `Im` have length `N`. Numbers on and above the first lower diagonal are finite.
**Result:** the eigenvalues, sorted by real part, then by imaginary part. The routine changes `H`.
**Errors:** `Empty_Slice` "h"; `Too_Large` "n"; `Length_Mismatch` "h", "re", "im"; `Invalid_Input` "h"; `No_Convergence` "Francis QR".
**Example:** `Eig.Hessenberg_Eigenvalues (H, 2, Re, Im, Result);`

### `Values_To_Coeffs`
**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.

**Call:** `Tr.Values_To_Coeffs (Values, Coeffs, Result);` in the package `Ricemath_Cheb.Transform`.
**Parameters:** `Values`: the readings. `Coeffs` (in out): the list to fill.
**Units:** `Values` and `Coeffs` have the same unit.
**Limits:** 1 to 4097 values, all finite. `Coeffs` has the same length.
**Result:** the series.
**Errors:** `Empty_Slice`, `Too_Large` or `Invalid_Input` "values"; `Length_Mismatch` "coeffs".
**Example:** `Tr.Values_To_Coeffs (Values, Coeffs, Result);`

### `Coeffs_To_Values`
**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.

**Call:** `Tr.Coeffs_To_Values (Coeffs, Values, Result);`
**Parameters:** `Coeffs`: the series. `Values` (in out): the list to fill.
**Units:** the unit of the series.
**Limits:** 1 to 4097 coefficients, all finite. `Values` has the same length.
**Result:** the readings.
**Errors:** the errors of "coeffs"; `Length_Mismatch` "values".
**Example:** `Tr.Coeffs_To_Values (Coeffs, Values, Result);`

### `Values_First_To_Coeffs`
**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.

**Call:** `Tr.Values_First_To_Coeffs (Values, Coeffs, Result);`
**Parameters:** as `Values_To_Coeffs`.
**Units:** `Values` and `Coeffs` have the same unit.
**Limits:** as `Values_To_Coeffs`.
**Result:** the series.
**Errors:** as `Values_To_Coeffs`.
**Example:** `Tr.Values_First_To_Coeffs (Values, Coeffs, Result);`

### `Coeffs_To_Values_First`
**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.

**Call:** `Tr.Coeffs_To_Values_First (Coeffs, Values, Result);`
**Parameters:** as `Coeffs_To_Values`.
**Units:** the unit of the series.
**Limits:** as `Coeffs_To_Values`.
**Result:** the readings.
**Errors:** as `Coeffs_To_Values`.
**Example:** `Tr.Coeffs_To_Values_First (Coeffs, Values, Result);`

### `From_Fn_Adaptive`
**In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.

**Call:** `Ad.From_Fn_Adaptive (A, B, Tol, Coeffs, Work, Length, Result);` in the package `Ricemath_Cheb.Adaptive`. This package is generic in `Real` and in the function `F`.
**Parameters:** `A`, `B`: the interval. `Tol` (`Real`): the error that you accept. `Coeffs`, `Work` (in out): lists to fill. `Length` (out): the number of terms.
**Units:** `F` takes points of the interval. `Tol` is relative to the largest sample.
**Limits:** `Tol` is above 0 and below 1. `Coeffs` has at least 33 entries. `Work` holds the largest size that fits in `Coeffs`. The sizes are 17, 33, 65, and so on, up to 4097.
**Result:** the series in `Coeffs`, and its length. The entries after `Length` are zero.
**Errors:** `Invalid_Input` "tol"; `Slice_Too_Short` "coeffs" or "work"; `Invalid_Input` "f" when a sample is not finite; `No_Convergence`. `Length` is 0 on error.
**Example:** `Ad.From_Fn_Adaptive (0.0, 2.0, 1.0E-10, Coeffs, Work, Len, Result);`

### `Minimax`
**In plain words:** Finds the polynomial of a given degree that has the smallest possible largest error against a function. Use it when a near-best series is not good enough. `Minimax_Weighted` does the same for a weighted error, and `Minimax_Work_Len` gives the length of `Work`.

**Call:** `Rm.Minimax (A, B, Degree, Opts, Coeffs, Work, Summary, Result);` in the package `Ricemath_Cheb.Remez`. This package is generic in `Real`, in the function `F` and in the weight `W`. `Minimax` does not call `W`.
**Parameters:** `A`, `B`: the interval. `Degree`: 0 to 50. `Opts`: `Tol` (above 0) and `Max_Iter` (1 or more). `Coeffs` (in out): `Degree + 1` entries. `Work` (in out): at least `7 (Degree + 2) + 2` entries. `Summary` (out): `Levelled_Error`, `Max_Error`, `Iterations` and `Status` (`Converged` or `Rounding_Limit`).
**Units:** `A`, `B` are in the units of `t`. The errors are in the units of `F` (of `W * F` for `Minimax_Weighted`).
**Result:** the series in `Coeffs`, in the Chebyshev convention of the crate.
**Errors:** `Too_Large` "degree"; `Invalid_Input` "a", "b", "tol", "max_iter"; `Length_Mismatch` "coeffs"; `Slice_Too_Short` "work"; `Invalid_Input` "f" or "w"; `No_Convergence`. `Coeffs` does not change on error.
**Example:** `Rm.Minimax (-1.0, 1.0, 2, (Tol => 1.0E-9, Max_Iter => 60), Coeffs, Work, Summary, Result);` with `F` = `abs` gives `Levelled_Error` 0.125. `Rm.Minimax_Work_Len (2, Length, Result);` gives 30.

### `Work_Length`
**In plain words:** Tells you how much work space a fast transform needs. Use it before you call a fast transform. The C name is `fast_work_len`.

**Call:** `Fa.Work_Length (N, Length, Result);` in the package `Ricemath_Cheb.Fast`. The package is generic in `Real`.
**Parameters:** `N`: the number of inputs. `Length` (out): the number of entries that `Work` needs.
**Units:** `N` and `Length` are counts. They have no unit.
**Limits:** `N` is 1 to 2**24.
**Result:** the count in `Length`.
**Errors:** `Empty_Slice` "input" when `N` is 0; `Too_Large` "input" when `N` is more than 2**24. `Length` is 0 on error.
**Example:** `Fa.Work_Length (16, Len, Result);` gives `Len = 320`.

### `Values_To_Coeffs_Fast`
**In plain words:** The same as `Values_To_Coeffs`, but it uses an FFT. Use it when you have many readings (up to 2**24). The readings must come from the second-kind points.

**Call:** `Fa.Values_To_Coeffs_Fast (Values, Coeffs, Work, Result);` in the package `Ricemath_Cheb.Fast`.
**Parameters:** `Values`: the readings. `Coeffs` (in out): the list to fill. `Work` (in out): the work space.
**Units:** `Values` and `Coeffs` have the same unit.
**Limits:** 1 to 2**24 values, all finite. `Coeffs` has the same length. `Work` has at least `Work_Length` entries.
**Result:** the series. The result is near the result of the direct routine, not equal to it.
**Errors:** `Empty_Slice` or `Too_Large` "input"; `Invalid_Input` "values"; `Length_Mismatch` "coeffs"; `Slice_Too_Short` "work". The outputs do not change on error.
**Example:** `Fa.Values_To_Coeffs_Fast (Values, Coeffs, Work, Result);`

### `Values_First_To_Coeffs_Fast`
**In plain words:** The same as `Values_First_To_Coeffs`, but it uses an FFT. The readings must come from the first-kind points.

**Call:** `Fa.Values_First_To_Coeffs_Fast (Values, Coeffs, Work, Result);` in the package `Ricemath_Cheb.Fast`.
**Parameters:** as `Values_To_Coeffs_Fast`.
**Units:** `Values` and `Coeffs` have the same unit.
**Limits:** as `Values_To_Coeffs_Fast`.
**Result:** the series.
**Errors:** as `Values_To_Coeffs_Fast`.
**Example:** `Fa.Values_First_To_Coeffs_Fast (Values, Coeffs, Work, Result);`

### `Coeffs_To_Values_Fast`
**In plain words:** The same as `Coeffs_To_Values`, but it uses an FFT. It gives the values at the second-kind points.

**Call:** `Fa.Coeffs_To_Values_Fast (Coeffs, Values, Work, Result);` in the package `Ricemath_Cheb.Fast`.
**Parameters:** `Coeffs`: the series. `Values` (in out): the list to fill. `Work` (in out): the work space.
**Units:** `Values` and `Coeffs` have the same unit.
**Limits:** 1 to 2**24 coefficients, all finite. `Values` has the same length. `Work` has at least `Work_Length` entries.
**Result:** the values at the points.
**Errors:** `Empty_Slice` or `Too_Large` "input"; `Invalid_Input` "coeffs"; `Length_Mismatch` "values"; `Slice_Too_Short` "work".
**Example:** `Fa.Coeffs_To_Values_Fast (Coeffs, Values, Work, Result);`

### `Coeffs_To_Values_First_Fast`
**In plain words:** The same as `Coeffs_To_Values_First`, but it uses an FFT. It gives the values at the first-kind points.

**Call:** `Fa.Coeffs_To_Values_First_Fast (Coeffs, Values, Work, Result);` in the package `Ricemath_Cheb.Fast`.
**Parameters:** as `Coeffs_To_Values_Fast`.
**Units:** `Values` and `Coeffs` have the same unit.
**Limits:** as `Coeffs_To_Values_Fast`.
**Result:** the values at the points.
**Errors:** as `Coeffs_To_Values_Fast`.
**Example:** `Fa.Coeffs_To_Values_First_Fast (Coeffs, Values, Work, Result);`

### `Roots`
**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.

**Call:** `Ro.Roots (A, B, Coeffs, Output, Work, Count, Result);` in the package `Ricemath_Cheb.Roots`. The package is generic in `Real`.
**Parameters:** `A`, `B`: the interval. `Coeffs`: the series. `Output` (in out): the list for the roots. `Work`: only its length is checked; the Ada code keeps the matrix on the stack. `Count` (out): the number of roots.
**Units:** the roots have the unit of the interval.
**Limits:** the degree D is the largest index with |c_k| > epsilon * max |c|. D is at most 256. `Output` has at least D entries. `Work` has at least D * D + 2 * D entries. A double root has no promise of accuracy or of count.
**Result:** the real roots in `[A, B]`, in rising order, in `Output (Output'First .. Output'First + Count - 1)`. A nonzero constant has no roots.
**Errors:** `Empty_Slice`, `Too_Large` or `Invalid_Input` "coeffs"; `Invalid_Input` "coeffs" when all are zero; `Too_Large` "coeffs" when D is more than 256; `Slice_Too_Short` "out" or "work"; `No_Convergence`. `Count` is 0 on error.
**Example:** `Ro.Roots (-1.0, 1.0, [0.25, 1.0], Output, Work, Count, Result);` gives `Count = 1` and `Output (0) = -0.25`.

### `Series_Extrema`
**In plain words:** Finds the lowest and the highest value of a curve on its interval, and where they are. Use it to find the range of a curve.

**Call:** `Ro.Series_Extrema (A, B, Coeffs, Work, Extrema, Result);` in the package `Ricemath_Cheb.Roots`.
**Parameters:** `A`, `B`: the interval. `Coeffs`: the series. `Work` (in out): the work space. `Extrema` (out): four numbers, `T_Min`, `Min`, `T_Max`, `Max`.
**Units:** `T_Min` and `T_Max` have the unit of the interval. `Min` and `Max` have the unit of the curve.
**Limits:** `Work` has at least N + D * D + 2 * D entries (N is the number of coefficients, D the degree as in `Roots`). D is at most 256. A zero series is allowed. When two places have an equal value, the lower place is kept.
**Result:** the four numbers. The candidates are the two ends and the real roots of the derivative.
**Errors:** `Empty_Slice`, `Too_Large` or `Invalid_Input` "coeffs"; `Too_Large` "coeffs" when D is more than 256; `Slice_Too_Short` "work"; the errors of `Roots`.
**Example:** `Ro.Series_Extrema (-1.0, 1.0, [0.0, 0.0, 1.0], Work, Ext, Result);` gives `Ext = [0.0, -1.0, -1.0, 1.0]`.

## Helper subprograms

These routines do the shared work of the routines above. They do not check their input.

| Routine | Package | What it does |
|---|---|---|
| `Point_First` | `Points` | The point J of N first-kind points. 0 <= J < N <= 4097. |
| `Point_Second` | `Points` | The point J of N second-kind points. 0 <= J < N <= 4097. |
| `To_Unit` | `Clenshaw` | Moves a point of `[A, B]` onto -1 to 1. |
| `Half_Width` | `Clenshaw` | Half the width of `[A, B]`. |
| `Sum` | `Clenshaw` | The value of a series at `X`, with no check. |
| `Check_Values` | `Clenshaw` | Gives the error for a list that is empty, long or not finite. |
| `Check_Finite` | `Clenshaw` | Gives `Invalid_Input` for a value that is not finite. |
| `Derivative_At` | `Calculus` | The slope of the curve at `T`. Errors: "coeffs"; `Invalid_Input` "t". |
| `Derivative_N` | `Calculus` | The series of the M-th derivative. |
| `Integral_Between` | `Calculus` | The area from `U` to `V`. |
| `Clenshaw_Curtis_Weights` | `Calculus` | Quadrature weights for the points cos (j pi / (n - 1)). |
| `Fejer_Weights` | `Calculus` | Quadrature weights for the first-kind points. |
| `Series_Multiply_X` | `Algebra` | Multiplies a series by x. |
| `Series_From_Monomial` | `Algebra` | Turns power coefficients into a series. |
| `Series_To_Monomial` | `Algebra` | Turns a series into power coefficients. `Work` has 2 n entries. |

### `From_Fn`

**In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.

**Call:** Instantiate `Construct.From_Fn` with the function
as a generic formal, then call it with `A, B, Coeffs, Work, Result`. The length of
`Coeffs` sets the sample count (1 to 4097). `Work` needs that many entries.
**Units:** The samples and the coefficients have the same unit. For one coefficient it samples
the midpoint; otherwise it includes both ends.
**Errors:** A bad interval, an empty or
long coefficient array, a short work array, or a sample that is not finite.
`Coeffs` changes only on success. `From_Fn_Adaptive` also chooses the length.
**Example:** `procedure Build is new K.From_Fn (F);` with a `Construct` instance `K`,
then `Build (0.0, 2.0, Coeffs, Work, Result);`. For `F (X) = X` and two
coefficients, the result is `[1.0, 1.0]`.

The C names `error_kind`, `error_kind_name` and `status_name` are the field `Kind` of the `Error` record and its literals. The C name `version` is the constant `Version`. The C name `fast_work_len` is `Work_Length`.

## A checked example

The program below samples f (t) = t * t at five points of [0, 2]. It makes the series, reads the value and the slope at 1.5, and finds the area. At the end it shows one error: a call with an empty series. The test `Test_Docs` runs the code and compares the code and the output with this page.

<!-- example-code -->
```ada
with Ada.Characters.Latin_1;
with Ricemath_Cheb;           use Ricemath_Cheb;
with Ricemath_Cheb.Points;
with Ricemath_Cheb.Transform;
with Ricemath_Cheb.Calculus;

package body Example_Text is
   package Pts is new Ricemath_Cheb.Points (Long_Float);
   package Tr is new Ricemath_Cheb.Transform (Long_Float);
   package Cal is new Ricemath_Cheb.Calculus (Long_Float);

   LF : constant String := [1 => Ada.Characters.Latin_1.LF];

   function Fmt (X : Long_Float) return String;

   --  The number with 6 decimals, for a stable text.
   function Fmt (X : Long_Float) return String is
      N    : constant Long_Long_Integer :=
        Long_Long_Integer (Long_Float'Rounding (abs X * 1.0E6));
      Frac : constant String := Long_Long_Integer'Image (1_000_000 + N mod 1_000_000);
      Whole : constant String := Long_Long_Integer'Image (N / 1_000_000);
   begin
      return (if X < 0.0 then "-" else "")
        & Whole (Whole'First + 1 .. Whole'Last)
        & "." & Frac (Frac'First + 2 .. Frac'Last);
   end Fmt;

   function Run return String is
      N      : constant := 5;
      A      : constant Long_Float := 0.0;
      B      : constant Long_Float := 2.0;
      Nodes  : Pts.Vector (0 .. N - 1) := [others => 0.0];
      Values : Tr.Vector (0 .. N - 1) := [others => 0.0];
      Coeffs : Tr.Vector (0 .. N - 1) := [others => 0.0];
      Value  : Long_Float := 0.0;
      Slope  : Long_Float := 0.0;
      Area   : Long_Float := 0.0;
      Empty  : Tr.Vector (1 .. 0);
      Status : Error;
   begin
      --  Sample f (t) = t * t at 5 points of [0, 2].
      Pts.Chebyshev_Points_Second (Nodes, Status);
      for J in Nodes'Range loop
         declare
            T : constant Long_Float := (A + B) / 2.0 + (B - A) / 2.0 * Nodes (J);
         begin
            Values (J) := T * T;
         end;
      end loop;
      Tr.Values_To_Coeffs (Values, Coeffs, Status);
      Tr.C.Eval_Series_On (A, B, Coeffs, 1.5, Value, Status);
      Cal.Derivative_At (A, B, Cal.Vector (Coeffs), 1.5, Slope, Status);
      Cal.Definite_Integral (A, B, Cal.Vector (Coeffs), Area, Status);
      declare
         Failure : Error;
         Unused  : Long_Float := 0.0;
      begin
         Tr.C.Eval_Series_On (A, B, Empty, 1.5, Unused, Failure);
         return "f(1.5) = " & Fmt (Value) & LF
           & "f'(1.5) = " & Fmt (Slope) & LF
           & "integral = " & Fmt (Area) & LF
           & "error: " & Display (Failure) & LF;
      end;
   end Run;
end Example_Text;
```

The program prints:

<!-- example-output -->
```text
f(1.5) = 2.250000
f'(1.5) = 3.000000
integral = 2.666667
error: slice coeffs is empty
```

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.d/_frame.md).

- The Ada package `ricemath_cheb` 0.1.1 has the points, series values, derivatives, integrals, series sums and products, eigenvalues, transforms and adaptive construction of the Rust crate. `Series_Quotient`, `Series_Compose` and `Amplitude_Phase` are new. Barycentric reading, the `_u` forms, `roots`, `series_extrema` and the four fast transforms are in the unreleased code; see [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.d/_frame.md).
- Rust crate `ricemath-cheb` 0.1.1 (2026-12-08): the routines that this page uses have the same behaviour as in 0.1.0.

## Licence

MIT or Apache Licence 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
