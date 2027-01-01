# ricemath-cheb, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

The functions are `=CHEB.<NAME>(...)`. This page is the main page. It lists every function of the Office add-in. This page is complete: it does not send you to another page for a fact. The [XLL page](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel-xll.md) has the install and technical text for the second route.

## Install

The code is in this repository. No add-in store holds it. There are two routes. Load only one at a time.

- **Office add-in (folder `excel/`):** use it on Excel for the web, Mac and Windows. It needs a web host. It has all 38 functions of this page.
- **XLL (folder `excel-xll/`):** use it on 64-bit Excel for Windows only. It runs locally and needs no web server. It can be faster on large sheets. It is not signed. It has 38 functions, with `BARYCENTRIC_DERIVATIVE` and `BARYCENTRIC_DERIVATIVE_FIRST`. It cannot offer `FROM_FN` and `FROM_FN_ADAPTIVE`, because a worksheet function cannot call back into a formula that you give it. Not in the XLL: `SERIES_QUOTIENT`, `SERIES_COMPOSE`, `SERIES_EXTREMA`. Its `a, b` interval is two cells, not one range. Its array results use one row, not one column.
- **Choose:** choose the XLL when you use Excel on Windows and want no web host. Choose the add-in in all other cases.

To build the add-in, install Node 22 or later, from the repository root run `node excel/tools/addin.mjs build target/excel/dist`, then host the folder over HTTPS and load `excel/manifest.xml` in Excel as a test add-in. The manifest names `https://localhost:3000/` for its files. To install the XLL, follow the steps on the [XLL page](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel-xll.md).

## Quick start

Type a formula in a cell. This one reads the series 1 + 2 x + 3 x squared at x = 0.5:

```excel
=CHEB.EVAL_SERIES({1,2,3}, 0.5)
```

```text
0.5
```

This one gives an error. A count of 0 is not allowed:

```excel
=CHEB.CHEBYSHEV_POINTS_FIRST(0)
```

```text
#NUM!
```

In a worksheet, replace each `{...}` array with a cell range, for example `A1:C1`. An array result spills into the cells below (the XLL spills to the right).

## Functions

There are 38 functions. Each one has a section below. U is the unit of the interval. V is the unit of the function values. A unit of none means a pure number. Every number is a `double`.

| Function | What it does |
|---|---|
| [`CHEBYSHEV_POINTS_FIRST`](#chebyshev_points_first) | Gives you the places where you should read a function, when you want n points that stay inside the interval. |
| [`CHEBYSHEV_POINTS_SECOND`](#chebyshev_points_second) | Gives you the places where you should read a function, when you want n points that include both ends of the interval. |
| [`VALUES_TO_COEFFS`](#values_to_coeffs) | Turns n readings of a function into the n numbers of its series. |
| [`COEFFS_TO_VALUES`](#coeffs_to_values) | Turns the numbers of a series back into readings at the second-kind points. |
| [`VALUES_FIRST_TO_COEFFS`](#values_first_to_coeffs) | Turns n readings of a function into the n numbers of its series. |
| [`COEFFS_TO_VALUES_FIRST`](#coeffs_to_values_first) | Turns the numbers of a series back into readings at the first-kind points. |
| [`EVAL_SERIES`](#eval_series) | Tells you the value of a series at one point, when the series lives on the range -1 to 1. |
| [`EVAL_SERIES_ON`](#eval_series_on) | Tells you the value of a series at one point of your own interval. |
| [`BARYCENTRIC_WEIGHTS_SECOND`](#barycentric_weights_second) | Gives you the fixed weights for n second-kind points. |
| [`BARYCENTRIC_WEIGHTS_FIRST`](#barycentric_weights_first) | Gives you the fixed weights for n first-kind points. |
| [`BARYCENTRIC_EVAL`](#barycentric_eval) | Tells you the value of a curve between its samples, with no series. |
| [`BARYCENTRIC_EVAL_FIRST`](#barycentric_eval_first) | Tells you the value of a curve between its samples, with no series. |
| [`BARYCENTRIC_DERIVATIVE`](#barycentric_derivative) | Tells you the slope of a curve between its samples, with no series. |
| [`BARYCENTRIC_DERIVATIVE_FIRST`](#barycentric_derivative_first) | Tells you the slope of a curve between its samples, with no series. |
| [`DERIVATIVE`](#derivative) | Gives you the series of the slope of a curve. |
| [`INTEGRAL`](#integral) | Gives you the series of the area under a curve, counted from the left end. |
| [`DEFINITE_INTEGRAL`](#definite_integral) | Tells you the total area under a curve from its left end to its right end. |
| [`DERIVATIVE_AT`](#derivative_at) | Tells you the slope of a curve at one point of your own interval. |
| [`DERIVATIVE_N`](#derivative_n) | Gives you the series of the m-th slope of a curve (the slope of the slope, and so on). |
| [`INTEGRAL_BETWEEN`](#integral_between) | Tells you the area under a curve between two points that you choose. |
| [`CLENSHAW_CURTIS_WEIGHTS`](#clenshaw_curtis_weights) | Gives you the fixed weights of the Clenshaw-Curtis area rule for n second-kind points. |
| [`FEJER_WEIGHTS`](#fejer_weights) | Gives you the fixed weights of Fejer's first area rule for n first-kind points. |
| [`SERIES_ADD`](#series_add) | Adds two series. |
| [`SERIES_MULTIPLY`](#series_multiply) | Multiplies two series. |
| [`SERIES_MULTIPLY_X`](#series_multiply_x) | Multiplies a series by x. |
| [`SERIES_QUOTIENT`](#series_quotient) | Divides one series by another. |
| [`SERIES_COMPOSE`](#series_compose) | Puts one series inside another, so that you get f of g of x. |
| [`SERIES_FROM_MONOMIAL`](#series_from_monomial) | Turns the coefficients of an ordinary polynomial (1, x, x squared, and so on) into Chebyshev coefficients. |
| [`SERIES_TO_MONOMIAL`](#series_to_monomial) | Turns Chebyshev coefficients into the coefficients of an ordinary polynomial (1, x, x squared, and so on). |
| [`ROOTS`](#roots) | Finds the places where a curve equals zero. |
| [`SERIES_EXTREMA`](#series_extrema) | Finds the lowest and highest values of a curve on its interval, and the places where they occur. |
| [`HESSENBERG_EIGENVALUES`](#hessenberg_eigenvalues) | Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. |

| [`VALUES_TO_COEFFS_FAST`](#values_to_coeffs_fast) | Turns values into coefficients with the fast transform. |
| [`VALUES_FIRST_TO_COEFFS_FAST`](#values_first_to_coeffs_fast) | Turns values into coefficients with the fast transform. |
| [`COEFFS_TO_VALUES_FAST`](#coeffs_to_values_fast) | Turns coeffs into samples with the fast transform. |
| [`COEFFS_TO_VALUES_FIRST_FAST`](#coeffs_to_values_first_fast) | Turns coeffs into samples with the fast transform. |
| [`FAST_WORK_LEN`](#fast_work_len) | Gives the scratch count for a fast transform. |
| [`AMPLITUDE_PHASE`](#amplitude_phase) | Gives amplitude, phase, and their standard uncertainties. |

Not in this language: from_fn, from_fn_adaptive

The reason: each takes a callback, and an Excel function cannot take one. The forms with an uncertainty (`values_to_coeffs_u`, `coeffs_to_values_u`, `eval_series_u`) are the optional `std_dev` argument of `VALUES_TO_COEFFS`, `COEFFS_TO_VALUES` and `EVAL_SERIES`.

### `CHEBYSHEV_POINTS_FIRST`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `=CHEB.CHEBYSHEV_POINTS_FIRST(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number (cell or constant), integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n points on the unit interval, rising, ends not included. Column vector.
- **Errors:**
  - `#NUM!`: the count is 0. Give a count from 1 to 4097.
  - `#VALUE!`: the count is above 4097. Give a count from 1 to 4097.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.CHEBYSHEV_POINTS_FIRST(3)
```

```text
{-0.866025403784;0;0.866025403784}
```


- **Method:** It uses the cosine formula for the first-kind points.

### `CHEBYSHEV_POINTS_SECOND`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `=CHEB.CHEBYSHEV_POINTS_SECOND(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number (cell or constant), integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n points on the unit interval, rising, ends included. Column vector.
- **Errors:**
  - `#NUM!`: the count is 0. Give a count from 1 to 4097.
  - `#VALUE!`: the count is above 4097. Give a count from 1 to 4097.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.CHEBYSHEV_POINTS_SECOND(3)
```

```text
{-1;0;1}
```


- **Method:** It uses the cosine formula for the second-kind points.

### `VALUES_TO_COEFFS`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `=CHEB.VALUES_TO_COEFFS(values, out, [std_dev])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | range of numbers, one row or one column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. It must equal the length that the function gives. | 1 to 4097 |

- **Result:** The coefficients of the series. Same length as `values`.
- **Optional input:** `std_dev` is one cell or one value per input, in V, finite and not negative. See Standard uncertainty below. With it, the result has two columns: value and standard uncertainty.
- **Errors:**
  - `#NUM!`: the list of values is empty. Give at least one value.
  - `#NUM!`: a value is not finite. Replace the value with a finite one.
  - `#VALUE!`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `#NUM!`: `out` is not an integer from 1 to 4097. Give a whole number in range.
  - `#VALUE!`: `out` differs from the length that the function gives. Use the length in the Result line.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.VALUES_TO_COEFFS({1,0,1}, 3)
```

```text
{0.5;-0;0.5}
```


- **Method:** It applies a cosine transform to the values.

### `COEFFS_TO_VALUES`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `=CHEB.COEFFS_TO_VALUES(coeffs, out, [std_dev])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. It must equal the length that the function gives. | 1 to 4097 |

- **Result:** The values at the second-kind points. Same length as `coeffs`.
- **Optional input:** `std_dev` is one cell or one value per input, in V, finite and not negative. See Standard uncertainty below. With it, the result has two columns: value and standard uncertainty.
- **Errors:**
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: `out` is not an integer from 1 to 4097. Give a whole number in range.
  - `#VALUE!`: `out` differs from the length that the function gives. Use the length in the Result line.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.COEFFS_TO_VALUES({0.5,0,0.5}, 3)
```

```text
{1;0;1}
```


- **Method:** It reads the series at each point with the Clenshaw method.

### `VALUES_FIRST_TO_COEFFS`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `=CHEB.VALUES_FIRST_TO_COEFFS(values, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | range of numbers, one row or one column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. It must equal the length that the function gives. | 1 to 4097 |

- **Result:** The coefficients of the series. Same length as `values`.
- **Errors:**
  - `#NUM!`: the list of values is empty. Give at least one value.
  - `#NUM!`: a value is not finite. Replace the value with a finite one.
  - `#VALUE!`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `#NUM!`: `out` is not an integer from 1 to 4097. Give a whole number in range.
  - `#VALUE!`: `out` differs from the length that the function gives. Use the length in the Result line.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.VALUES_FIRST_TO_COEFFS({1,0.5,1}, 3)
```

```text
{0.833333333333;-0;0.333333333333}
```


- **Method:** It applies a cosine transform for the first-kind points.

### `COEFFS_TO_VALUES_FIRST`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `=CHEB.COEFFS_TO_VALUES_FIRST(coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. It must equal the length that the function gives. | 1 to 4097 |

- **Result:** The values at the first-kind points. Same length as `coeffs`.
- **Errors:**
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: `out` is not an integer from 1 to 4097. Give a whole number in range.
  - `#VALUE!`: `out` differs from the length that the function gives. Use the length in the Result line.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.COEFFS_TO_VALUES_FIRST({0.5,0,0.5}, 3)
```

```text
{0.75;0;0.75}
```


- **Method:** It reads the series at each point with the Clenshaw method.

### `EVAL_SERIES`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `=CHEB.EVAL_SERIES(coeffs, x, [std_dev])`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `x` | number (cell or constant) | none (unit coordinate) | The point to read, on the unit interval. | finite; accurate for -1 to 1 |

- **Result:** The value of the series at `x`. In MATLAB it has the shape of `x`.
- **Optional input:** `std_dev` is one cell or one value per input, in V, finite and not negative. See Standard uncertainty below. With it, the result has two columns: value and standard uncertainty.
- **Errors:**
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: the point is not finite. Give a finite point.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.EVAL_SERIES({1,2,3}, 0.5)
```

```text
0.5
```


- **Method:** It uses the Clenshaw method.

### `EVAL_SERIES_ON`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `=CHEB.EVAL_SERIES_ON(interval, coeffs, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | range of 2 cells (`{a,b}`) | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `t` | number (cell or constant) | U | The point to read, in the units of the interval. | finite |

- **Result:** The value of the series at `t`. In MATLAB it has the shape of `t`.
- **Errors:**
  - `#NUM!`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: the point is not finite. Give a finite point.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.EVAL_SERIES_ON({0,2}, {1.5,2,0.5}, 1.5)
```

```text
2.25
```


- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

### `BARYCENTRIC_WEIGHTS_SECOND`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `=CHEB.BARYCENTRIC_WEIGHTS_SECOND(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number (cell or constant), integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n weights, one for each second-kind point. Column vector.
- **Errors:**
  - `#NUM!`: the count is 0. Give a count from 1 to 4097.
  - `#VALUE!`: the count is above 4097. Give a count from 1 to 4097.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.BARYCENTRIC_WEIGHTS_SECOND(3)
```

```text
{0.5;-1;0.5}
```


- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `BARYCENTRIC_WEIGHTS_FIRST`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `=CHEB.BARYCENTRIC_WEIGHTS_FIRST(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number (cell or constant), integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n weights, one for each first-kind point. Column vector.
- **Errors:**
  - `#NUM!`: the count is 0. Give a count from 1 to 4097.
  - `#VALUE!`: the count is above 4097. Give a count from 1 to 4097.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.BARYCENTRIC_WEIGHTS_FIRST(3)
```

```text
{0.5;-1;0.5}
```


- **Method:** It uses the closed formula for the first-kind weights.

### `BARYCENTRIC_EVAL`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `=CHEB.BARYCENTRIC_EVAL(values, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | range of numbers, one row or one column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |
| `x` | number (cell or constant) | none (unit coordinate) | The point to read, on the unit interval. | finite; accurate for -1 to 1 |

- **Result:** The value at `x`. In MATLAB it has the shape of `x`.
- **Errors:**
  - `#NUM!`: the list of values is empty. Give at least one value.
  - `#NUM!`: a value is not finite. Replace the value with a finite one.
  - `#VALUE!`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `#NUM!`: the point is not finite. Give a finite point.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.BARYCENTRIC_EVAL({1,0,1}, 0.5)
```

```text
0.25
```


- **Method:** It uses the barycentric formula with the second-kind weights.

### `BARYCENTRIC_EVAL_FIRST`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `=CHEB.BARYCENTRIC_EVAL_FIRST(values, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | range of numbers, one row or one column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |
| `x` | number (cell or constant) | none (unit coordinate) | The point to read, on the unit interval. | finite; accurate for -1 to 1 |

- **Result:** The value at `x`. In MATLAB it has the shape of `x`.
- **Errors:**
  - `#NUM!`: the list of values is empty. Give at least one value.
  - `#NUM!`: a value is not finite. Replace the value with a finite one.
  - `#VALUE!`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `#NUM!`: the point is not finite. Give a finite point.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.BARYCENTRIC_EVAL_FIRST({1,0.5,1}, 0.5)
```

```text
0.666666666667
```


- **Method:** It uses the barycentric formula with the first-kind weights.

### `BARYCENTRIC_DERIVATIVE`

- **In plain words:** Tells you the slope of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `=CHEB.BARYCENTRIC_DERIVATIVE(values, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | range of numbers, one row or one column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |
| `x` | number (cell or constant) | none (unit coordinate) | The point to read, on the unit interval. | finite; accurate for -1 to 1 |

- **Result:** The slope at `x`, in unit coordinates (V per unit of x). In MATLAB it has the shape of `x`.
- **Errors:**
  - `#NUM!`: the list of values is empty. Give at least one value.
  - `#NUM!`: a value is not finite. Replace the value with a finite one.
  - `#VALUE!`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `#NUM!`: the point is not finite. Give a finite point.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.BARYCENTRIC_DERIVATIVE({1,0,1}, 0.5)
```

```text
1
```


- **Method:** It differentiates the barycentric formula with the second-kind weights.

### `BARYCENTRIC_DERIVATIVE_FIRST`

- **In plain words:** Tells you the slope of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `=CHEB.BARYCENTRIC_DERIVATIVE_FIRST(values, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | range of numbers, one row or one column | V | Readings of the curve at Chebyshev points, in rising order. | 1 to 4097 numbers; all finite |
| `x` | number (cell or constant) | none (unit coordinate) | The point to read, on the unit interval. | finite; accurate for -1 to 1 |

- **Result:** The slope at `x`, in unit coordinates (V per unit of x). In MATLAB it has the shape of `x`.
- **Errors:**
  - `#NUM!`: the list of values is empty. Give at least one value.
  - `#NUM!`: a value is not finite. Replace the value with a finite one.
  - `#VALUE!`: the list of values has more than 4097 numbers. Use at most 4097 values.
  - `#NUM!`: the point is not finite. Give a finite point.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.BARYCENTRIC_DERIVATIVE_FIRST({1,0.5,1}, 0.5)
```

```text
0.666666666667
```


- **Method:** It differentiates the barycentric formula with the first-kind weights.

### `DERIVATIVE`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `=CHEB.DERIVATIVE(interval, coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | range of 2 cells (`{a,b}`) | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. It must equal the length that the function gives. | 1 to 4097 |

- **Result:** The coefficients of the slope series, in units of V per U. Same length as `coeffs`. The last one is zero.
- **Errors:**
  - `#NUM!`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: `out` is not an integer from 1 to 4097. Give a whole number in range.
  - `#VALUE!`: `out` differs from the length that the function gives. Use the length in the Result line.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.DERIVATIVE({-1,1}, {0,0,1}, 3)
```

```text
{0;4;0}
```


- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `INTEGRAL`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `=CHEB.INTEGRAL(interval, coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | range of 2 cells (`{a,b}`) | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. It must equal the length that the function gives. | 1 to 4097 |

- **Result:** The coefficients of the area series, in units of V times U. One more than the length of `coeffs`. The area at the left end is zero.
- **Errors:**
  - `#NUM!`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: `out` is not an integer from 1 to 4097. Give a whole number in range.
  - `#VALUE!`: `out` differs from the length that the function gives. Use the length in the Result line.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.INTEGRAL({-1,1}, {1,0,1}, 4)
```

```text
{0.666666666667;0.5;0;0.166666666667}
```


- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `DEFINITE_INTEGRAL`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `=CHEB.DEFINITE_INTEGRAL(interval, coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | range of 2 cells (`{a,b}`) | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** The area, in units of V times U. One scalar.
- **Errors:**
  - `#NUM!`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.DEFINITE_INTEGRAL({-1,1}, {1,0,1})
```

```text
1.33333333333
```


- **Method:** It adds the known area of each even term and scales by the half width.

### `DERIVATIVE_AT`

- **In plain words:** Tells you the slope of a curve at one point of your own interval. Use it when you want one number, not a series.
- **Call:** `=CHEB.DERIVATIVE_AT(interval, coeffs, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | range of 2 cells (`{a,b}`) | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `t` | number (cell or constant) | U | The point to read, in the units of the interval. | finite |

- **Result:** The slope at `t`, in units of V per U. In MATLAB it has the shape of `t`.
- **Errors:**
  - `#NUM!`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: the point is not finite. Give a finite point.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.DERIVATIVE_AT({0,2}, {1.5,2,0.5}, 1.5)
```

```text
3
```


- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `DERIVATIVE_N`

- **In plain words:** Gives you the series of the m-th slope of a curve (the slope of the slope, and so on). Use it for curvature and higher orders.
- **Call:** `=CHEB.DERIVATIVE_N(interval, coeffs, m, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | range of 2 cells (`{a,b}`) | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `m` | number (cell or constant), integer | none | The order of the derivative. | 0 to 16777216 |
| `out` | number (cell or constant), integer | none | How many numbers to return. It must equal the length that the function gives. | 1 to 4097 |

- **Result:** The coefficients of the m-th derivative series. Same length as `coeffs`.
- **Errors:**
  - `#NUM!`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#VALUE!`: the order is not an integer from 0 to 16777216. Give an integer order in range.
  - `#NUM!`: `out` is not an integer from 1 to 4097. Give a whole number in range.
  - `#VALUE!`: `out` differs from the length that the function gives. Use the length in the Result line.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.DERIVATIVE_N({-1,1}, {0,0,1}, 2, 3)
```

```text
{4;0;0}
```


- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `INTEGRAL_BETWEEN`

- **In plain words:** Tells you the area under a curve between two points that you choose. Use it when you do not want the whole interval.
- **Call:** `=CHEB.INTEGRAL_BETWEEN(interval, coeffs, u, v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | range of 2 cells (`{a,b}`) | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `u` | number (cell or constant) | U | The start of the range of the area. | finite |
| `v` | number (cell or constant) | U | The end of the range of the area. | finite |

- **Result:** The area from `u` to `v`, in units of V times U. The area from `v` to `u` is the negative.
- **Errors:**
  - `#NUM!`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: the point is not finite. Give a finite point.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.INTEGRAL_BETWEEN({-1,1}, {1,0,1}, 0, 1)
```

```text
0.666666666667
```


- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `CLENSHAW_CURTIS_WEIGHTS`

- **In plain words:** Gives you the fixed weights of the Clenshaw-Curtis area rule for n second-kind points. Multiply them with the values and add to get the area.
- **Call:** `=CHEB.CLENSHAW_CURTIS_WEIGHTS(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number (cell or constant), integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n second-kind quadrature weights on the unit interval. Column vector.
- **Errors:**
  - `#NUM!`: the count is 0. Give a count from 1 to 4097.
  - `#VALUE!`: the count is above 4097. Give a count from 1 to 4097.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.CLENSHAW_CURTIS_WEIGHTS(3)
```

```text
{0.333333333333;1.33333333333;0.333333333333}
```


- **Method:** It uses the closed formula for the Clenshaw-Curtis weights.

### `FEJER_WEIGHTS`

- **In plain words:** Gives you the fixed weights of Fejer's first area rule for n first-kind points. Multiply them with the values and add to get the area.
- **Call:** `=CHEB.FEJER_WEIGHTS(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number (cell or constant), integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** n first-kind quadrature weights on the unit interval. Column vector.
- **Errors:**
  - `#NUM!`: the count is 0. Give a count from 1 to 4097.
  - `#VALUE!`: the count is above 4097. Give a count from 1 to 4097.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.FEJER_WEIGHTS(3)
```

```text
{0.444444444444;1.11111111111;0.444444444444}
```


- **Method:** It uses the closed formula for the Fejer first-rule weights.

### `SERIES_ADD`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `=CHEB.SERIES_ADD(a, b, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of numbers, one row or one column | V | The first series. | 1 to 4097 numbers; all finite |
| `b` | range of numbers, one row or one column | V (or W) | The second series. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. It must equal the length that the function gives. | 1 to 4097 |

- **Result:** The sum series. Its length is the longer of the two inputs.
- **Errors:**
  - `#NUM!`: a series is empty. Give at least one coefficient in each series.
  - `#NUM!`: a number of a series is not finite. Replace the number with a finite one.
  - `#VALUE!`: a series has more than 4097 numbers. Use at most 4097 numbers in each series.
  - `#NUM!`: `out` is not an integer from 1 to 4097. Give a whole number in range.
  - `#VALUE!`: `out` differs from the length that the function gives. Use the length in the Result line.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.SERIES_ADD({1,2}, {3,4,5}, 3)
```

```text
{4;6;5}
```


- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `SERIES_MULTIPLY`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `=CHEB.SERIES_MULTIPLY(a, b, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of numbers, one row or one column | V | The first series. | 1 to 4097 numbers; all finite |
| `b` | range of numbers, one row or one column | V (or W) | The second series. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** The product series, n coefficients. Terms that do not fit are dropped.
- **Errors:**
  - `#NUM!`: a series is empty. Give at least one coefficient in each series.
  - `#NUM!`: a number of a series is not finite. Replace the number with a finite one.
  - `#VALUE!`: a series has more than 4097 numbers. Use at most 4097 numbers in each series.
  - `#NUM!`: the count is 0. Give a count from 1 to 4097.
  - `#VALUE!`: the count is above 4097. Give a count from 1 to 4097.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.SERIES_MULTIPLY({0,1}, {0,1}, 3)
```

```text
{0.5;0;0.5}
```


- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `SERIES_MULTIPLY_X`

- **In plain words:** Multiplies a series by x. Use it to shift each term up by one order.
- **Call:** `=CHEB.SERIES_MULTIPLY_X(coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. It must equal the length that the function gives. | 1 to 4097 |

- **Result:** The coefficients of x times the series. One more than the length of `coeffs`.
- **Errors:**
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: `out` is not an integer from 1 to 4097. Give a whole number in range.
  - `#VALUE!`: `out` differs from the length that the function gives. Use the length in the Result line.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.SERIES_MULTIPLY_X({1,2,3}, 4)
```

```text
{1;2.5;1;1.5}
```


- **Method:** It uses the rule that x times a Chebyshev term is half the sum of the next term and the one before.

### `SERIES_QUOTIENT`

- **In plain words:** Divides one series by another. Use it when you divide two curves that live on the same interval. The divisor must not be zero at the sample points.
- **Call:** `=CHEB.SERIES_QUOTIENT(a, b, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of numbers, one row or one column | V | The first series. | 1 to 4097 numbers; all finite |
| `b` | range of numbers, one row or one column | V (or W) | The second series. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** The quotient series, n coefficients.
- **Errors:**
  - `#NUM!`: a series is empty. Give at least one coefficient in each series.
  - `#NUM!`: a number of a series is not finite. Replace the number with a finite one.
  - `#VALUE!`: a series has more than 4097 numbers. Use at most 4097 numbers in each series.
  - `#NUM!`: the count is 0. Give a count from 1 to 4097.
  - `#VALUE!`: the count is above 4097. Give a count from 1 to 4097.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.SERIES_QUOTIENT({2,0,2}, {2}, 3)
```

```text
{1;-0;1}
```


- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `SERIES_COMPOSE`

- **In plain words:** Puts one series inside another, so that you get f of g of x. The inner series must stay between -1 and 1.
- **Call:** `=CHEB.SERIES_COMPOSE(coeffs, g, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `g` | range of numbers, one row or one column | none | The inner series. Its values must lie in -1 to 1. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. | 1 to 4097 |

- **Result:** The n coefficients of f(g(x)). Here `f` is the series in `coeffs`.
- **Errors:**
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: the inner series is empty or not finite. Give a finite inner series.
  - `#NUM!`: the count is 0. Give a count from 1 to 4097.
  - `#VALUE!`: the count is above 4097. Give a count from 1 to 4097.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.SERIES_COMPOSE({2}, {0,1}, 3)
```

```text
{2;-2.22044604925e-16;0}
```


- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `SERIES_FROM_MONOMIAL`

- **In plain words:** Turns the coefficients of an ordinary polynomial (1, x, x squared, and so on) into Chebyshev coefficients.
- **Call:** `=CHEB.SERIES_FROM_MONOMIAL(a, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of numbers, one row or one column | V | Monomial coefficients, lowest power first. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. It must equal the length that the function gives. | 1 to 4097 |

- **Result:** The Chebyshev coefficients. Same length as the input.
- **Errors:**
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: `out` is not an integer from 1 to 4097. Give a whole number in range.
  - `#VALUE!`: `out` differs from the length that the function gives. Use the length in the Result line.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.SERIES_FROM_MONOMIAL({1,2,3}, 3)
```

```text
{2.5;2;1.5}
```


- **Method:** It expands each power of x in Chebyshev terms and adds them.

### `SERIES_TO_MONOMIAL`

- **In plain words:** Turns Chebyshev coefficients into the coefficients of an ordinary polynomial (1, x, x squared, and so on).
- **Call:** `=CHEB.SERIES_TO_MONOMIAL(coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |
| `out` | number (cell or constant), integer | none | How many numbers to return. It must equal the length that the function gives. | 1 to 4097 |

- **Result:** The monomial coefficients, lowest power first. Same length as the input.
- **Errors:**
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#NUM!`: `out` is not an integer from 1 to 4097. Give a whole number in range.
  - `#VALUE!`: `out` differs from the length that the function gives. Use the length in the Result line.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.SERIES_TO_MONOMIAL({2.5,2,1.5}, 3)
```

```text
{1;2;3}
```


- **Method:** It expands each Chebyshev term in powers of x and adds them.

### `ROOTS`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `=CHEB.ROOTS(interval, coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | range of 2 cells (`{a,b}`) | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** The real roots inside the interval, rising, in units of U. Column vector. It can be empty.
- **Errors:**
  - `#NUM!`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#VALUE!`: the degree of the series is above 256. Use a series with a degree of at most 256.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.ROOTS({0,2}, {0.5,1})
```

```text
{0.5}
```


- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `SERIES_EXTREMA`

- **In plain words:** Finds the lowest and highest values of a curve on its interval, and the places where they occur.
- **Call:** `=CHEB.SERIES_EXTREMA(interval, coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | range of 2 cells (`{a,b}`) | U | The ends `[a b]` of the range of the series. | finite; a < b |
| `coeffs` | range of numbers, one row or one column | V | The Chebyshev series, `c_0` first. | 1 to 4097 numbers; all finite |

- **Result:** Four numbers: where the minimum is, the minimum value, where the maximum is, the maximum value. The places are in units of U, the values in units of V.
- **Errors:**
  - `#NUM!`: the interval ends are not finite, or a is not below b. Give finite ends with a < b.
  - `#NUM!`: the series is empty. Give at least one coefficient.
  - `#NUM!`: a number of the series is not finite (NaN or Inf). Replace the number with a finite one.
  - `#VALUE!`: the series has more than 4097 numbers. Use at most 4097 numbers.
  - `#VALUE!`: the degree of the series is above 256. Use a series with a degree of at most 256.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.SERIES_EXTREMA({-1,1}, {0,0,1})
```

```text
{0,-1,-1,1}
```


- **Method:** It works on the coefficients with the standard Chebyshev rules for this operation.

### `HESSENBERG_EIGENVALUES`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `=CHEB.HESSENBERG_EIGENVALUES(h, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | range of n by n cells | matrix unit | The square table. In MATLAB give its n*n numbers row by row. | n*n numbers; finite on and above the first lower diagonal |
| `n` | number (cell or constant), integer | none | The size of the table. | 1 to 256 |

- **Result:** The n eigenvalues. MATLAB: a complex column. Excel: n rows of two cells, real part then imaginary part.
- **Errors:**
  - `#NUM!`: the size n is 0 or above 256. Give a size from 1 to 256.
  - `#NUM!`: a number of the table is not finite. Replace the number with a finite one.
  - `#VALUE!`: a cell is not a number (for example text or an empty cell). Use numbers in every cell.
- **Example:**

```excel
=CHEB.HESSENBERG_EIGENVALUES({2,1;1,3}, 2)
```

```text
{1.38196601125,0;3.61803398875,0}
```


- **Method:** It uses the shifted QR method.

### `VALUES_TO_COEFFS_FAST`

- **In plain words:** Turns values into coefficients at rising second-kind Chebyshev points. It uses a fast Fourier transform.
- **Call:** `=CHEB.VALUES_TO_COEFFS_FAST(values, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | one row or column of numbers | V | Samples. | 1 to 16777216 finite numbers |
| `out` | integer | none | Output count. | Equal to the input count |

- **Result:** A column of coefficients, in V. It has the input length. Fast and direct results can differ in the last bits.
- **Errors:** `#NUM!` for an empty input, a non-finite value, or an invalid `out`; `#VALUE!` for a length mismatch or a core limit.
- **Example:**

```excel
=CHEB.VALUES_TO_COEFFS_FAST({3}, 1)
```

```text
{3}
```

### `VALUES_FIRST_TO_COEFFS_FAST`

- **In plain words:** Turns values into coefficients at rising first-kind Chebyshev points. It uses a fast Fourier transform.
- **Call:** `=CHEB.VALUES_FIRST_TO_COEFFS_FAST(values, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | one row or column of numbers | V | Samples. | 1 to 16777216 finite numbers |
| `out` | integer | none | Output count. | Equal to the input count |

- **Result:** A column of coefficients, in V. It has the input length. Fast and direct results can differ in the last bits.
- **Errors:** `#NUM!` for an empty input, a non-finite value, or an invalid `out`; `#VALUE!` for a length mismatch or a core limit.
- **Example:**

```excel
=CHEB.VALUES_FIRST_TO_COEFFS_FAST({3}, 1)
```

```text
{3}
```

### `COEFFS_TO_VALUES_FAST`

- **In plain words:** Turns coeffs into samples at rising second-kind Chebyshev points. It uses a fast Fourier transform.
- **Call:** `=CHEB.COEFFS_TO_VALUES_FAST(coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | one row or column of numbers | V | Chebyshev coefficients, c_0 first. | 1 to 16777216 finite numbers |
| `out` | integer | none | Output count. | Equal to the input count |

- **Result:** A column of samples, in V. It has the input length. Fast and direct results can differ in the last bits.
- **Errors:** `#NUM!` for an empty input, a non-finite value, or an invalid `out`; `#VALUE!` for a length mismatch or a core limit.
- **Example:**

```excel
=CHEB.COEFFS_TO_VALUES_FAST({3}, 1)
```

```text
{3}
```

### `COEFFS_TO_VALUES_FIRST_FAST`

- **In plain words:** Turns coeffs into samples at rising first-kind Chebyshev points. It uses a fast Fourier transform.
- **Call:** `=CHEB.COEFFS_TO_VALUES_FIRST_FAST(coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | one row or column of numbers | V | Chebyshev coefficients, c_0 first. | 1 to 16777216 finite numbers |
| `out` | integer | none | Output count. | Equal to the input count |

- **Result:** A column of samples, in V. It has the input length. Fast and direct results can differ in the last bits.
- **Errors:** `#NUM!` for an empty input, a non-finite value, or an invalid `out`; `#VALUE!` for a length mismatch or a core limit.
- **Example:**

```excel
=CHEB.COEFFS_TO_VALUES_FIRST_FAST({3}, 1)
```

```text
{3}
```

### `FAST_WORK_LEN`

- **In plain words:** Gives the scratch count that the fast transforms use. The wrapper allocates this space.
- **Call:** `=CHEB.FAST_WORK_LEN(n)`
- **Inputs:** `n` is an integer count, with no unit, from 1 to 16777216.
- **Result:** An integer count of numbers, with no unit.
- **Errors:** `#NUM!` for a count outside this range or a count that is not an integer.
- **Example:**

```excel
=CHEB.FAST_WORK_LEN(1)
```

```text
20
```

### `AMPLITUDE_PHASE`

- **In plain words:** Gives the amplitude and phase of a complex reading and their standard uncertainties. Errors of the real and imaginary parts are independent.
- **Call:** `=CHEB.AMPLITUDE_PHASE(re, re_std, im, im_std)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | V | Real part. | Finite |
| `re_std` | number | V | Standard uncertainty of the real part. | Finite, not negative |
| `im` | number | V | Imaginary part. | Finite |
| `im_std` | number | V | Standard uncertainty of the imaginary part. | Finite, not negative |

- **Result:** One row `[amplitude, amplitude uncertainty, phase, phase uncertainty]`. The first two columns have unit V. The last two have unit radians. The uncertainty uses the first derivative. It is an approximation for this nonlinear function.
- **Errors:** `#NUM!` for a non-finite input, a negative uncertainty, or an amplitude that is zero within its uncertainty. The error text names the input.
- **Example:**

```excel
=CHEB.AMPLITUDE_PHASE(3,0,4,0)
```

```text
{5,0,0.927295218002,0}
```

## Standard uncertainty

`VALUES_TO_COEFFS`, `COEFFS_TO_VALUES`, and `EVAL_SERIES` accept an optional last argument `std_dev`. Give one cell for all inputs, or one standard uncertainty per input. Each value must be finite and not negative. Its unit is V, the unit of its sample or coefficient. Input errors are independent.

With this argument, each output row is `[value, standard uncertainty]`, both in V. Without it, each function keeps its usual result shape. The value keeps the same bits. Zero input uncertainties give zero output uncertainty. For these linear functions, propagation is exact: each output variance is the sum of the squared products of its transform weights and input standard uncertainties. This rule does not estimate correlations between outputs.

A negative or non-finite `std_dev` gives `#NUM!`. An empty list or a list with a length other than one or the input length gives `#VALUE!`. The error text names `std_dev`.

This formula prints a value and its standard uncertainty:

```excel
=CHEB.EVAL_SERIES({3},0.5,{0.1})
```

```text
{3,0.1}
```

## Errors

- `#NUM!`: an input is not allowed. It covers an empty range, a number that is not finite, an interval with a >= b, a count that is not a whole number from 1 to 4097, and a series that does not converge.
- `#VALUE!`: a cell is not a number, a range has the wrong size, a limit is passed (for example more than 4097 numbers), or another core error occurred.

Use numbers in every cell of an input range. Excel shows the error in the cell. The text after the code, in the formula bar tip, names the input.

## Number types

All inputs and results are `double`. There is no single precision and no precision argument. A range is read row by row. An interval is one range of two cells `{a,b}`. Counts and orders are whole numbers.

## Accuracy

The test called each function through the add-in code and compared the result with the results of the Rust core for the same inputs, record by record. The largest difference is 0 bits: the bits are the same.

## Release notes

### Unreleased

- The Excel add-in `CHEB.*` with 38 functions is in this repository. No add-in store holds it. The XLL has 27 functions. Both are built from a checkout.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

## Technical notes

The add-in is TypeScript code in `excel/src/functions.ts`. It calls the WebAssembly build of the core. The file `excel/generated/functions.json` is generated; the gate checks it. The function `call` in `excel/src/engine.ts` maps core errors to cell errors: kinds `invalid_input` and `empty_slice` give `#NUM!`; all other kinds give `#VALUE!`. The test `excel/tests/docs.test.ts` runs each example of this page. The XLL notes are on the [XLL page](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel-xll.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

- `rm_cheb_eval_series_batch`: the other languages get the batch calls with a later task.

- `rm_cheb_eval_series_on_batch`: the other languages get the batch calls with a later task.
