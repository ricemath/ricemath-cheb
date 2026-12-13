# ricemath-cheb, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

The Excel functions have the names `CHEB.<NAME>`, for example `=CHEB.EVAL_SERIES(A1:C1, 0.5)`. They give you the routines of the library inside a worksheet. All numbers are `double`.

## Install

The functions are in this repository. No package registry and no add-in store holds them yet. You can choose one of two routes. Use only one route at a time. Both routes give the same names.

- **Office add-in** (folder `excel/`): works in Excel for the web, Excel for Mac and Excel for Windows. It needs a web server that you run, because Excel loads the code from a web address. It has 32 functions.
- **XLL** (folder `excel-xll/`): works in 64-bit Excel for Windows only. It loads from a local file and needs no web server. It can be faster on large sheets. It has 27 functions and is not signed. The install steps are in [docs/excel-xll.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel-xll.md).

### Office add-in

1. Install Rust, Node.js and the tools that the repository needs. Build the WebAssembly module with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-cheb-wasm`. Copy the `.wasm` file to `target/wasm/ricemath_cheb_wasm.wasm`.
2. From the repository root, run `node excel/tools/addin.mjs build target/excel/dist`. The command writes the add-in files to that folder.
3. Serve the folder on `https://localhost:3000` with any HTTPS web server. The file `excel/manifest.xml` names this address. To use another address, change the address in the manifest.
4. In Excel, select **Insert > Add-ins > My Add-ins > Upload My Add-in** (on the web), or add the manifest as a trusted catalog entry (on Windows and Mac). Select `excel/manifest.xml`.
5. Type `=CHEB.CHEBYSHEV_POINTS_SECOND(3)` in a cell. Three numbers fill the cells below.

Supported: Excel with custom functions that run in a JavaScript runtime (Excel for the web, Mac, and Windows, Microsoft 365). The import line does not exist for Excel: a formula needs only the name.

### XLL

Use 64-bit Excel for Windows. Copy `ricemath_cheb.xll` to a trusted folder, unblock it, and add it with **File > Options > Add-ins > Go > Browse**. The full steps, with the build, are in [docs/excel-xll.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel-xll.md). The XLL has `a, b` in place of `interval` and one more `out` argument in some functions. Its table is in that document.

## Quick start

Type these formulas in a worksheet. Each formula that returns a list fills the cells below it. This first block shows the formula, and the second block shows the cells:

```excel
=CHEB.EVAL_SERIES({1,2,3}, 0.5)
```
```text
0.5
```

A series with coefficients 1, 2 and 3 equals 1 + 2 x + 3 (2 x squared - 1) in the powers of x. At x = 0.5 it has the value above. The next formula gives Chebyshev points:

```excel
=CHEB.CHEBYSHEV_POINTS_SECOND(3)
```
```text
-1
0
1
```

This formula asks for zero points. It shows an error cell:

```excel
=CHEB.CHEBYSHEV_POINTS_SECOND(0)
```
```text
#NUM!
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

- **Cells:** A range input is a block of cells, for example `A1:C1`, or a constant such as `{1,2,3}`. The function reads a range row by row.
- **Limits:** A series or a list has 1 to 4097 entries. The degree for roots and eigenvalues is at most 256.
- **Results:** A function that gives a list fills a column of cells that spills down. A function that gives one number fills one cell.
- **Counts:** The input `out` is a whole number. It is the count of values to return. It is not a cell range.
- **Precision:** Excel uses `double` only. There is no single precision.

Not in this language: from_fn, from_fn_adaptive

| Function | Result |
|---|---|
| [`BARYCENTRIC_DERIVATIVE`](#barycentric_derivative) | The slope of the interpolating polynomial at x. |
| [`BARYCENTRIC_DERIVATIVE_FIRST`](#barycentric_derivative_first) | The slope of the interpolating polynomial at x. |
| [`BARYCENTRIC_EVAL`](#barycentric_eval) | The interpolated value at x. |
| [`BARYCENTRIC_EVAL_FIRST`](#barycentric_eval_first) | The interpolated value at x. |
| [`BARYCENTRIC_WEIGHTS_FIRST`](#barycentric_weights_first) | The first-kind weights, one for each point. |
| [`BARYCENTRIC_WEIGHTS_SECOND`](#barycentric_weights_second) | The second-kind weights, one for each point. |
| [`CHEBYSHEV_POINTS_FIRST`](#chebyshev_points_first) | The first-kind points, in rising order. |
| [`CHEBYSHEV_POINTS_SECOND`](#chebyshev_points_second) | The second-kind points, in rising order. |
| [`CLENSHAW_CURTIS_WEIGHTS`](#clenshaw_curtis_weights) | The second-kind quadrature weights on [-1, 1]. |
| [`COEFFS_TO_VALUES`](#coeffs_to_values) | The values at the second-kind points. |
| [`COEFFS_TO_VALUES_FIRST`](#coeffs_to_values_first) | The values at the first-kind points. |
| [`DEFINITE_INTEGRAL`](#definite_integral) | The area under the curve over the whole interval. |
| [`DERIVATIVE`](#derivative) | The coefficients of the slope series, in interval coordinates. |
| [`DERIVATIVE_AT`](#derivative_at) | The slope of the curve at t. |
| [`DERIVATIVE_N`](#derivative_n) | The coefficients of the m-th derivative series. |
| [`EVAL_SERIES`](#eval_series) | The value of the series at x. |
| [`EVAL_SERIES_ON`](#eval_series_on) | The value of the series at t. |
| [`FEJER_WEIGHTS`](#fejer_weights) | The first-kind quadrature weights on [-1, 1]. |
| [`HESSENBERG_EIGENVALUES`](#hessenberg_eigenvalues) | The eigenvalues, sorted. |
| [`INTEGRAL`](#integral) | The coefficients of the antiderivative, zero at the left end. It has one more coefficient than the input. |
| [`INTEGRAL_BETWEEN`](#integral_between) | The area under the curve from u to v. |
| [`ROOTS`](#roots) | The real roots in the interval, in rising order. The result can be empty. |
| [`SERIES_ADD`](#series_add) | The coefficients of the sum. |
| [`SERIES_COMPOSE`](#series_compose) | The coefficients of f(g(x)). |
| [`SERIES_EXTREMA`](#series_extrema) | Four entries: the place of the lowest value, the lowest value, the place of the highest value, the highest value. |
| [`SERIES_FROM_MONOMIAL`](#series_from_monomial) | The Chebyshev coefficients of the same polynomial. |
| [`SERIES_MULTIPLY`](#series_multiply) | The coefficients of the product, cut to out terms. |
| [`SERIES_MULTIPLY_X`](#series_multiply_x) | The coefficients of x times the series. It has one more coefficient than the input. |
| [`SERIES_QUOTIENT`](#series_quotient) | The coefficients of a divided by b. |
| [`SERIES_TO_MONOMIAL`](#series_to_monomial) | The coefficients of the same polynomial in powers of x. |
| [`VALUES_FIRST_TO_COEFFS`](#values_first_to_coeffs) | The coefficients of the series. |
| [`VALUES_TO_COEFFS`](#values_to_coeffs) | The coefficients of the series. |

### `BARYCENTRIC_DERIVATIVE`

- **In plain words:** Tells you the slope of the curve at a point, from second-kind values, with no series. Use it when you have samples and you want the slope.
- **Call:** `=CHEB.BARYCENTRIC_DERIVATIVE(values, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | number, range | V | Samples at rising Chebyshev points | 1 to 4097 finite values |
| `x` | number | none | Unit coordinate | finite; accurate on [-1, 1] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** One cell with a number. Unit: V per unit of x. The slope of the interpolating polynomial at x.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `values` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when `x` is not finite (or is out of its limits). Give a finite number.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.BARYCENTRIC_DERIVATIVE({1,0,1}, 0.5)
```
```text
1
```
- **Method:** It differentiates the barycentric interpolation formula for second-kind points.

### `BARYCENTRIC_DERIVATIVE_FIRST`

- **In plain words:** Tells you the slope of the curve at a point, from first-kind values, with no series. Use it when you have samples and you want the slope.
- **Call:** `=CHEB.BARYCENTRIC_DERIVATIVE_FIRST(values, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | number, range | V | Samples at rising Chebyshev points | 1 to 4097 finite values |
| `x` | number | none | Unit coordinate | finite; accurate on [-1, 1] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** One cell with a number. Unit: V per unit of x. The slope of the interpolating polynomial at x.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `values` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when `x` is not finite (or is out of its limits). Give a finite number.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.BARYCENTRIC_DERIVATIVE_FIRST({0.75,0,0.75}, 0.5)
```
```text
1
```
- **Method:** It differentiates the barycentric interpolation formula for first-kind points.

### `BARYCENTRIC_EVAL`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `=CHEB.BARYCENTRIC_EVAL(values, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | number, range | V | Samples at rising Chebyshev points | 1 to 4097 finite values |
| `x` | number | none | Unit coordinate | finite; accurate on [-1, 1] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** One cell with a number. Unit: V. The interpolated value at x.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `values` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when `x` is not finite (or is out of its limits). Give a finite number.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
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
| `values` | number, range | V | Samples at rising Chebyshev points | 1 to 4097 finite values |
| `x` | number | none | Unit coordinate | finite; accurate on [-1, 1] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** One cell with a number. Unit: V. The interpolated value at x.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `values` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when `x` is not finite (or is out of its limits). Give a finite number.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.BARYCENTRIC_EVAL_FIRST({0.75,0,0.75}, 0.5)
```
```text
0.25
```
- **Method:** It uses the barycentric formula with the first-kind weights.

### `BARYCENTRIC_WEIGHTS_FIRST`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `=CHEB.BARYCENTRIC_WEIGHTS_FIRST(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: none. The first-kind weights, one for each point. out is the number of weights.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.BARYCENTRIC_WEIGHTS_FIRST(3)
```
```text
0.5
-1
0.5
```
- **Method:** It uses the closed formula for the first-kind weights.

### `BARYCENTRIC_WEIGHTS_SECOND`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `=CHEB.BARYCENTRIC_WEIGHTS_SECOND(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: none. The second-kind weights, one for each point. out is the number of weights.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.BARYCENTRIC_WEIGHTS_SECOND(3)
```
```text
0.5
-1
0.5
```
- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `CHEBYSHEV_POINTS_FIRST`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `=CHEB.CHEBYSHEV_POINTS_FIRST(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: none. The first-kind points, in rising order. out is the number of points.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.CHEBYSHEV_POINTS_FIRST(3)
```
```text
-0.866025403784
0
0.866025403784
```
- **Method:** It uses the cosine formula for the first-kind points.

### `CHEBYSHEV_POINTS_SECOND`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `=CHEB.CHEBYSHEV_POINTS_SECOND(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: none. The second-kind points, in rising order. out is the number of points.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.CHEBYSHEV_POINTS_SECOND(3)
```
```text
-1
0
1
```
- **Method:** It uses the cosine formula for the second-kind points.

### `CLENSHAW_CURTIS_WEIGHTS`

- **In plain words:** Gives you the weights that turn second-kind values into an area. Use it when you want the area under a sampled curve on [-1, 1].
- **Call:** `=CHEB.CLENSHAW_CURTIS_WEIGHTS(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: none. The second-kind quadrature weights on [-1, 1]. out is the number of weights.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.CLENSHAW_CURTIS_WEIGHTS(3)
```
```text
0.333333333333
1.33333333333
0.333333333333
```
- **Method:** It computes the Clenshaw-Curtis weights with a cosine sum.

### `COEFFS_TO_VALUES`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `=CHEB.COEFFS_TO_VALUES(coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V. The values at the second-kind points. out equals the number of coefficients.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.COEFFS_TO_VALUES({1,2,3}, 3)
```
```text
2
-2
6
```
- **Method:** It reads the series at each point with the Clenshaw method.

### `COEFFS_TO_VALUES_FIRST`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `=CHEB.COEFFS_TO_VALUES_FIRST(coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V. The values at the first-kind points. out equals the number of coefficients.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.COEFFS_TO_VALUES_FIRST({1,2,3}, 3)
```
```text
0.767949192431
-2
4.23205080757
```
- **Method:** It reads the series at each point with the Clenshaw method.

### `DEFINITE_INTEGRAL`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `=CHEB.DEFINITE_INTEGRAL(interval, coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | number, range of 2 cells | U | Left end a and right end b | finite, a < b |
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** One cell with a number. Unit: V times U. The area under the curve over the whole interval.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.DEFINITE_INTEGRAL({-1,1}, {1,0,1})
```
```text
1.33333333333
```
- **Method:** It adds the known area of each even term and scales by the half width.

### `DERIVATIVE`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `=CHEB.DERIVATIVE(interval, coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | number, range of 2 cells | U | Left end a and right end b | finite, a < b |
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V per U. The coefficients of the slope series, in interval coordinates. out equals the number of coefficients.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.DERIVATIVE({-1,1}, {1,2,3}, 3)
```
```text
2
12
0
```
- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `DERIVATIVE_AT`

- **In plain words:** Tells you the slope of a curve at one point. Use it when you need the slope at a place and no series of slopes.
- **Call:** `=CHEB.DERIVATIVE_AT(interval, coeffs, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | number, range of 2 cells | U | Left end a and right end b | finite, a < b |
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `t` | number | U | A point on the interval | finite; accurate on [a, b] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** One cell with a number. Unit: V per U. The slope of the curve at t.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `#NUM!` when `t` is not finite (or is out of its limits). Give a finite number.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.DERIVATIVE_AT({-1,1}, {1,2,3}, 0.5)
```
```text
8
```
- **Method:** It builds the derivative series and reads it at t with the Clenshaw method.

### `DERIVATIVE_N`

- **In plain words:** Gives you the series of the slope of the slope, and so on, to the order that you choose. Use it for the second or higher derivative.
- **Call:** `=CHEB.DERIVATIVE_N(interval, coeffs, m, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | number, range of 2 cells | U | Left end a and right end b | finite, a < b |
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `m` | number | none | Order of the derivative | whole number, 0 to 4294967295 |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V per U^m. The coefficients of the m-th derivative series. out equals the number of coefficients.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `#NUM!` when `m` is not finite (or is out of its limits). Give a finite number.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.DERIVATIVE_N({-1,1}, {1,2,3}, 1, 3)
```
```text
2
12
0
```
- **Method:** It applies the derivative recurrence m times.

### `EVAL_SERIES`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `=CHEB.EVAL_SERIES(coeffs, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `x` | number | none | Unit coordinate | finite; accurate on [-1, 1] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** One cell with a number. Unit: V. The value of the series at x.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when `x` is not finite (or is out of its limits). Give a finite number.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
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
| `interval` | number, range of 2 cells | U | Left end a and right end b | finite, a < b |
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `t` | number | U | A point on the interval | finite; accurate on [a, b] |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** One cell with a number. Unit: V. The value of the series at t.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `#NUM!` when `t` is not finite (or is out of its limits). Give a finite number.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.EVAL_SERIES_ON({0,2}, {1.5,2,0.5}, 1.5)
```
```text
2.25
```
- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

### `FEJER_WEIGHTS`

- **In plain words:** Gives you the weights that turn first-kind values into an area. Use it when you want the area under a sampled curve on [-1, 1].
- **Call:** `=CHEB.FEJER_WEIGHTS(out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: none. The first-kind quadrature weights on [-1, 1]. out is the number of weights.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.FEJER_WEIGHTS(3)
```
```text
0.444444444444
1.11111111111
0.444444444444
```
- **Method:** It computes the Fejer weights with a cosine sum.

### `HESSENBERG_EIGENVALUES`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `=CHEB.HESSENBERG_EIGENVALUES(h, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | number, range | matrix unit | Square table, row by row, with n*n entries and zeros below the first lower diagonal | finite; n*n entries |
| `n` | number | none | Matrix order n | whole number, 1 to 256 |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A block of n rows and 2 columns that spills from the cell. Unit: unit of h. The eigenvalues, sorted. Each row holds one eigenvalue: the real part, then the imaginary part.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `h` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
  - `#VALUE!` when the method does not converge, or the degree is above 256. Lower the degree.
- **Example:**

```excel
=CHEB.HESSENBERG_EIGENVALUES({2,1;0,3}, 2)
```
```text
2 0
3 0
```
- **Method:** It uses the shifted QR method.

### `INTEGRAL`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `=CHEB.INTEGRAL(interval, coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | number, range of 2 cells | U | Left end a and right end b | finite, a < b |
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V times U. The coefficients of the antiderivative, zero at the left end. It has one more coefficient than the input. out equals the number of coefficients plus 1.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.INTEGRAL({-1,1}, {1,2,3}, 4)
```
```text
-0.5
-0.5
0.5
0.5
```
- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `INTEGRAL_BETWEEN`

- **In plain words:** Tells you the area under a curve between two points that you choose. Use it when you do not need the whole interval.
- **Call:** `=CHEB.INTEGRAL_BETWEEN(interval, coeffs, u, v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | number, range of 2 cells | U | Left end a and right end b | finite, a < b |
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `u` | number | U | Start of the integral | finite |
| `v` | number | U | End of the integral | finite |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** One cell with a number. Unit: V times U. The area under the curve from u to v.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `#NUM!` when `u`, `v` is not finite (or is out of its limits). Give a finite number.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.INTEGRAL_BETWEEN({-1,1}, {1,0,1}, 0, 1)
```
```text
0.666666666667
```
- **Method:** It builds the integral series and subtracts its values at u and v.

### `ROOTS`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `=CHEB.ROOTS(interval, coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | number, range of 2 cells | U | Left end a and right end b | finite, a < b |
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: U. The real roots in the interval, in rising order. The result can be empty.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
  - `#VALUE!` when the method does not converge, or the degree is above 256. Lower the degree.
- **Example:**

```excel
=CHEB.ROOTS({-1,1}, {-0.25,0,0.5})
```
```text
-0.866025403784
0.866025403784
```
- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `SERIES_ADD`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `=CHEB.SERIES_ADD(a, b, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number, range | V | Coefficients of the first series | 1 to 4097 finite values |
| `b` | number, range | V | Coefficients of the second series | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V. The coefficients of the sum. out equals the longer input length.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `a`, `b` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.SERIES_ADD({1,2,3}, {4,5}, 3)
```
```text
5
7
3
```
- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `SERIES_COMPOSE`

- **In plain words:** Builds the series of one curve placed inside another curve. Use it when you need f of g of x. The inner curve must stay inside -1 to 1.
- **Call:** `=CHEB.SERIES_COMPOSE(f, g, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | number, range | V | Coefficients of the outer series | 1 to 4097 finite values |
| `g` | number, range | none | Coefficients of the inner series; g must stay in [-1, 1] | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V. The coefficients of f(g(x)). out is the number of result coefficients.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `f`, `g` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.SERIES_COMPOSE({1,1}, {0,0.5}, 2)
```
```text
1
0.5
```
- **Method:** It reads f(g(x)) at the second-kind points and converts the values to coefficients.

### `SERIES_EXTREMA`

- **In plain words:** Finds the lowest and the highest value of a curve on its interval. Use it to find the range of a curve.
- **Call:** `=CHEB.SERIES_EXTREMA(interval, coeffs)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | number, range of 2 cells | U | Left end a and right end b | finite, a < b |
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** One row of 4 cells that spills to the right of the cell. Unit: U and V. Four entries: the place of the lowest value, the lowest value, the place of the highest value, the highest value.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the interval is not finite or `a` is not below `b`. Give a left end that is below the right end.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
  - `#VALUE!` when the method does not converge, or the degree is above 256. Lower the degree.
- **Example:**

```excel
=CHEB.SERIES_EXTREMA({-1,1}, {0,0,1})
```
```text
0 -1 -1 1
```
- **Method:** It compares the end values with the values at the roots of the derivative.

### `SERIES_FROM_MONOMIAL`

- **In plain words:** Turns a polynomial written in plain powers of x into a Chebyshev series. Use it when you start from the usual polynomial form.
- **Call:** `=CHEB.SERIES_FROM_MONOMIAL(a, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number, range | V | Coefficients of the first series | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V. The Chebyshev coefficients of the same polynomial. out equals the number of inputs.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `a` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.SERIES_FROM_MONOMIAL({1,2,3}, 3)
```
```text
2.5
2
1.5
```
- **Method:** It converts the power basis to the Chebyshev basis with the recurrence for the products of x.

### `SERIES_MULTIPLY`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `=CHEB.SERIES_MULTIPLY(a, b, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number, range | V | Coefficients of the first series | 1 to 4097 finite values |
| `b` | number, range | V | Coefficients of the second series | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V times W. The coefficients of the product, cut to out terms. out is the number of result coefficients.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `a`, `b` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.SERIES_MULTIPLY({0,1}, {0,1}, 3)
```
```text
0.5
0
0.5
```
- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `SERIES_MULTIPLY_X`

- **In plain words:** Multiplies a series by x. Use it as a building block for products with a simple factor.
- **Call:** `=CHEB.SERIES_MULTIPLY_X(coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V. The coefficients of x times the series. It has one more coefficient than the input. out equals the number of coefficients plus 1.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.SERIES_MULTIPLY_X({1,2,3}, 4)
```
```text
1
2.5
1
1.5
```
- **Method:** It uses the rule that x times a Chebyshev term is half the sum of two terms.

### `SERIES_QUOTIENT`

- **In plain words:** Divides one series by another. Use it when you need the ratio of two curves. The lower curve must never equal zero.
- **Call:** `=CHEB.SERIES_QUOTIENT(a, b, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number, range | V | Coefficients of the first series | 1 to 4097 finite values |
| `b` | number, range | V | Coefficients of the second series | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V. The coefficients of a divided by b. out is the number of result coefficients.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `a`, `b` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.SERIES_QUOTIENT({1,0,1}, {3,1}, 5)
```
```text
0.363970588235
-0.183823529412
0.375
-0.0661764705882
0.0110294117647
```
- **Method:** It reads a and b at the second-kind points, divides the values, and converts them to coefficients.

### `SERIES_TO_MONOMIAL`

- **In plain words:** Turns a Chebyshev series into a polynomial in plain powers of x. Use it only for low degrees. The result loses accuracy at high degree.
- **Call:** `=CHEB.SERIES_TO_MONOMIAL(coeffs, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | number, range | V | Chebyshev coefficients, rising degree, c_0 first | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V. The coefficients of the same polynomial in powers of x. out equals the number of inputs.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `coeffs` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.SERIES_TO_MONOMIAL({1,2,3}, 3)
```
```text
-2
2
6
```
- **Method:** It converts the Chebyshev basis to the power basis with the recurrence for the Chebyshev polynomials.

### `VALUES_FIRST_TO_COEFFS`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `=CHEB.VALUES_FIRST_TO_COEFFS(values, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | number, range | V | Samples at rising Chebyshev points | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V. The coefficients of the series. out equals the number of values.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `values` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.VALUES_FIRST_TO_COEFFS({1,0,1}, 3)
```
```text
0.666666666667
0
0.666666666667
```
- **Method:** It applies a cosine transform for the first-kind points.

### `VALUES_TO_COEFFS`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `=CHEB.VALUES_TO_COEFFS(values, out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | number, range | V | Samples at rising Chebyshev points | 1 to 4097 finite values |
| `out` | number | count | Number of values to return (see Result) | whole number, 1 to 4097 (4098 when the result is one longer) |

  `U` is the unit of the interval. `V` is the unit of the values. `W` is the unit of the second series.
- **Result:** A column of numbers that spills down from the cell. Unit: V. The coefficients of the series. out equals the number of values.
- **Precision:** This function uses `double` only. There is no single precision in Excel.
- **Errors:**
  - `#NUM!` when `values` is empty or holds a value that is not finite. Fill the range with finite numbers.
  - `#NUM!` when the count is not a whole number from 1 to 4097. `#VALUE!` when the count is not the count that the Result rule asks for. Correct the count.
  - `#VALUE!` when a cell is not a number, or when a range is longer than 4097 values. Use numeric cells and shorter ranges.
- **Example:**

```excel
=CHEB.VALUES_TO_COEFFS({1,0,1}, 3)
```
```text
0.5
0
0.5
```
- **Method:** It applies a cosine transform to the values.

## Errors

A cell shows an error when a function cannot give a result.

| Cell error | Cause | What to correct |
|---|---|---|
| `#NUM!` | An input is not finite, a range is empty, an interval has `a` not below `b`, or a count is not a whole number from 1 to 4097. | Use finite numbers, a filled range, and a valid count. |
| `#VALUE!` | A cell is not a number, a range is too long, a count does not match its rule, or the method did not converge. | Use numeric cells. Keep ranges at 4097 values or fewer. Match the count to the Result rule. |

## Number types

- **Numbers:** All inputs and results are `double` (64-bit).
- **Text, blank and logical cells:** A range cell that is not a number gives `#VALUE!`.
- **Complex numbers:** Only `HESSENBERG_EIGENVALUES` gives them. It returns one row for each eigenvalue: the real part, then the imaginary part.
- **Copies:** The functions never change your cells.

## Accuracy

The file [docs/validation-report.json](https://github.com/ricemath/ricemath-cheb/blob/main/docs/validation-report.json) holds 42 entries: 21 routines of the core library, each in `double` and in `single`. It holds 3047 test rows. Each row compares the result with a reference value that has 60 digits. The report gives the largest error divided by the error that the test allows. A value of at most 1 passes. The largest value is 0.6723. These are measured results. They are not error guarantees for all inputs. The other routines of this page are built from the same core and have the same method.

## Release notes

Newest first. This list shows what a user of Excel can see. The full history is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.md).

### Unreleased

- The Office add-in and the XLL give the functions `CHEB.<NAME>` in a worksheet. The Office add-in has 32 functions. The XLL has 27.
- No package registry and no add-in store holds it yet. Build it from a checkout.

## Help

Report a fault or ask a question on [the issues page](https://github.com/ricemath/ricemath-cheb/issues).

## Technical notes

This part is for people who maintain the add-in.

### How the add-in is made

- The folder `excel/src/` holds one TypeScript function for each Excel function. Each function calls the WebAssembly module through `excel/src/engine.ts`.
- `node excel/tools/addin.mjs functions-json --check` checks that `excel/generated/functions.json` matches the source comments.
- The tests in `excel/tests/` replay the library fixtures through these functions. `excel/tests/docs.test.ts` runs each example of this page and compares the output with the page.
- The XLL is a C add-in. Its checks are in [docs/excel-xll.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel-xll.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
