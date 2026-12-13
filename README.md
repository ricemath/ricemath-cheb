# ricemath-cheb

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

This crate calculates with Chebyshev series and Chebyshev interpolation in Rust. It gives Chebyshev points, coefficients from function values, Clenshaw evaluation, barycentric interpolation, adaptive approximation, derivatives, integrals, series sum and product, and real roots. The roots come from the colleague matrix (Good 1961).

- `no_std` (turn off the default `std` feature).
- No allocation.
- No `unsafe` code.
- Every function takes `f32` or `f64`.
- The same bits on every platform: all transcendental math goes through `libm`.

## Install

```sh
cargo add ricemath-cheb
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-cheb = "0.1"
```

For `no_std`, use `ricemath-cheb = { version = "0.1", default-features = false }`.
The library name is `ricemath_cheb`. Import what you need:

```rust,ignore
use ricemath_cheb::{Interval, eval_series_on, from_fn_adaptive};
```

- **Rust version:** 1.85 or newer (edition 2024).
- **Platforms:** the code is plain Rust and has no platform code. The release tests run on Linux (x86_64 and aarch64), macOS (Apple arm64) and Windows (x86_64). They also run on big-endian s390x and on riscv64 under emulation. The `no_std` build is checked for `thumbv7em-none-eabihf`.
- **Other languages:** the same routines exist for other languages. See the Languages line at the top of this page.

## Quick start

A complete program that gets a result. It fits a function, reads it at one point and finds the area under it:

```rust
fn main() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, definite_integral, eval_series_on, from_fn_adaptive};
    // Approximate f(t) = t^2 on [0, 2] to 1e-12, then evaluate it and integrate it.
    let iv = Interval::new(0.0_f64, 2.0)?;
    let mut coeffs = [0.0_f64; 33];
    let mut work = [0.0_f64; 33];
    let len = from_fn_adaptive(|t| t * t, iv, 1e-12, &mut coeffs, &mut work)?;
    let series = coeffs.get(..len).ok_or("length")?;
    let y = eval_series_on(iv, series, 1.5)?;
    let area = definite_integral(iv, series)?;
    println!("terms = {len}, p(1.5) = {y:.6}, area = {area:.6}");
    Ok(())
}
```

Printed result:

```text
terms = 3, p(1.5) = 2.250000, area = 2.666667
```

A complete program that shows an error. A tolerance must be above 0 and below 1. The call fails and the program prints the error:

```rust
fn main() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cheb::{Interval, from_fn_adaptive};
    // A tolerance of 2.0 is not between 0 and 1, so the call fails.
    let iv = Interval::new(0.0_f64, 2.0)?;
    let mut coeffs = [0.0_f64; 33];
    let mut work = [0.0_f64; 33];
    match from_fn_adaptive(|t| t * t, iv, 2.0, &mut coeffs, &mut work) {
        Ok(len) => println!("terms = {len}"),
        Err(error) => println!("error: {error:?}"),
    }
    Ok(())
}
```

Printed result:

```text
error: InvalidInput { name: "tol", reason: "must be greater than 0 and less than 1" }
```

## Functions

A series is a slice of Chebyshev coefficients `c_0..c_{N-1}`. On `[a, b]` it is
`p(t) = sum_k c_k T_k(x)`, `x = (t - mid) / half`. Every function is generic over `f32` and `f64`.
`n` and `N` are slice lengths. "Unit" means the interval `[-1, 1]`. Limits: `MAX_LEN = 4097`, `MAX_ORDER = 256`.
A function writes its result into a slice that you give. The library never allocates.

Guides with a worked page for each task:

- [Chebyshev points of the first and second kind](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/chebyshev-points.md)
- [Chebyshev coefficients from function values, and back](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/chebyshev-coefficients-from-values.md)
- [Evaluate a Chebyshev series (Clenshaw)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/evaluate-chebyshev-series-clenshaw.md)
- [Interpolate values at Chebyshev points (barycentric)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/barycentric-interpolation.md)
- [Approximate a function to a tolerance](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/approximate-function-adaptive.md)
- [Derivative and integral of a series](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/derivative-and-integral-of-series.md)
- [Add and multiply series](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/add-and-multiply-series.md)
- [Find real roots of a series](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/real-roots-of-series.md)

Index of the functions:

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| [`chebyshev_points_first`](#chebyshev_points_first) | writes n points x_j in [-1, 1] (unit coordinate) | `out` slice, length n | Points of the first kind (Chebyshev-Gauss). |
| [`chebyshev_points_second`](#chebyshev_points_second) | writes n points x_j in [-1, 1] (unit coordinate) | `out` slice, length n | Points of the second kind (Chebyshev-Lobatto, extrema). |
| [`values_to_coeffs`](#values_to_coeffs) | writes n coefficients (same unit as the values) | `values` at second-kind points, `coeffs` | Direct O(n^2) transform. |
| [`coeffs_to_values`](#coeffs_to_values) | writes n values (same unit as the coefficients) | `coeffs`, `values` | Values at second-kind points. |
| [`values_first_to_coeffs`](#values_first_to_coeffs) | writes n coefficients (unit of the values) | `values` at first-kind points, `coeffs` | First-kind version of `values_to_coeffs`. |
| [`coeffs_to_values_first`](#coeffs_to_values_first) | writes n values (unit of the coefficients) | `coeffs`, `values` | Values at first-kind points. |
| [`eval_series`](#eval_series) | value p(x) (unit of the coefficients) | `coeffs`, `x` (unit coordinate) | Clenshaw evaluation on [-1, 1]. |
| [`eval_series_on`](#eval_series_on) | value p(t) (unit of the coefficients) | `interval`, `coeffs`, `t` (interval coordinate) | Clenshaw evaluation on `[a, b]`. |
| [`barycentric_weights_second`](#barycentric_weights_second) | writes n weights (no unit) | `out`, length n | Weights for second-kind points. |
| [`barycentric_weights_first`](#barycentric_weights_first) | writes n weights (no unit) | `out`, length n | Weights for first-kind points. |
| [`barycentric_eval`](#barycentric_eval) | interpolated value (unit of the values) | `values` at second-kind points, `x` (unit coordinate) | Barycentric Lagrange interpolation (Berrut and Trefethen 2004). |
| [`barycentric_eval_first`](#barycentric_eval_first) | interpolated value (unit of the values) | `values` at first-kind points, `x` (unit coordinate) | First-kind version of `barycentric_eval`. |
| [`from_fn`](#from_fn) | writes n coefficients (unit of f) | `f` (value), `interval` (coordinate unit), `coeffs`, `work` (length >= n) | Fixed-length construction from a function. |
| [`from_fn_adaptive`](#from_fn_adaptive) | length L of the series (count) and coefficients (unit of f) | `f` (value), `interval` (coordinate unit), `tol` (0 < tol < 1), `coeffs` (>= 33), `work` | Sizes 17, 33, 65, ... until two sizes in a row are resolved to `tol`. May return `NoConvergence`. |
| [`derivative`](#derivative) | writes N coefficients (unit of p per unit of t) | `interval`, `coeffs`, `out` (length N) | Derivative series on `[a, b]`. |
| [`integral`](#integral) | writes N + 1 coefficients (unit of p times unit of t) | `interval`, `coeffs`, `out` (length N + 1) | Antiderivative series, zero at the left end. |
| [`definite_integral`](#definite_integral) | one value (unit of p times unit of t) | `interval`, `coeffs` | Integral of p over `[a, b]`. |
| [`series_add`](#series_add) | writes max(len a, len b) coefficients (unit of a and b) | `a`, `b` (same unit), `out` | Sum of two series. |
| [`series_multiply`](#series_multiply) | writes product coefficients (unit of a times unit of b) | `a`, `b` (coefficient units), `out` | Product of two series, cut at the length of `out`. |
| [`hessenberg_eigenvalues`](#hessenberg_eigenvalues) | writes n real and n imaginary parts (unit of h) | `h` (n*n entries, matrix unit, destroyed), `n`, `re`, `im` | Eigenvalues of an upper Hessenberg matrix (Francis QR). |
| [`roots`](#roots) | count of real roots found; roots in interval coordinates | `interval`, `coeffs`, `out` (>= degree), `work` (>= d*d + 2*d) | Real roots in the interval by the colleague matrix. No promise for a double root. |

Each section below covers the `f32` and the `f64` version together. `T` stands for `f32` or `f64`. The type comes from the arguments.
Three public types appear in the signatures:

- `Interval<T>`: a range `[a, b]` with `a < b`. `Interval::new(a, b)` makes it and gives `InvalidInput` when a bound is not finite or `a` is not below `b`. `a()`, `b()`, `mid()` and `half_width()` read it. `from_unit(x)` maps a point of `[-1, 1]` to the interval. `to_unit(t)` maps back. `Interval::unit()` is `[-1, 1]`.
- `Error`: the error enum. Its variants are in the Errors section.
- `Float`: the trait that `f32` and `f64` implement. You do not implement it.

### `chebyshev_points_first`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:**

  ```rust
  pub fn chebyshev_points_first<T: Float>(out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `&mut [T]` | see Result | An empty list that the function fills. Its length n is the number of points. | 1 to 4097 (`MAX_LEN`) |

- **Result:** Nothing (`()`). `out` holds the n points `x_j` in rising order, strictly inside (-1, 1). They have no unit.
- **Errors:**
  - `EmptySlice { name: "out" }` when `out` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
- **Example:**

  ```rust
  use ricemath_cheb::chebyshev_points_first;
  let mut x = [0.0_f64; 4];
  chebyshev_points_first(&mut x)?;
  println!("{x:.6?}");
  ```

  Printed result:

  ```text
  [-0.923880, -0.382683, 0.382683, 0.923880]
  ```

- **Method:** It uses the cosine formula for the first-kind points.

### `chebyshev_points_second`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:**

  ```rust
  pub fn chebyshev_points_second<T: Float>(out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `&mut [T]` | see Result | An empty list that the function fills. Its length n is the number of points. | 1 to 4097 (`MAX_LEN`) |

- **Result:** Nothing (`()`). `out` holds the n points `x_j` in rising order, from -1 to 1. The ends are included. They have no unit.
- **Errors:**
  - `EmptySlice { name: "out" }` when `out` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
- **Example:**

  ```rust
  use ricemath_cheb::chebyshev_points_second;
  let mut x = [0.0_f64; 5];
  chebyshev_points_second(&mut x)?;
  println!("{x:.6?}");
  ```

  Printed result:

  ```text
  [-1.000000, -0.707107, 0.000000, 0.707107, 1.000000]
  ```

- **Method:** It uses the cosine formula for the second-kind points.

### `values_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:**

  ```rust
  pub fn values_to_coeffs<T: Float>(values: &[T], coeffs: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `&[T]` | unit of f | Readings of the function at the second-kind points, in rising order of x. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `coeffs` | `&mut [T]` | unit of f | An empty list that the function fills. | Same length as `values` |

- **Result:** Nothing (`()`). `coeffs` holds the n coefficients of the series. They have the unit of the values.
- **Errors:**
  - `EmptySlice { name: "values" }` when `values` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "values", .. }` when `values` holds NaN or infinity. Remove the bad number.
  - `LengthMismatch { name: "coeffs", .. }` when `coeffs` and `values` differ in length. Give both the same length.
- **Example:**

  ```rust
  use ricemath_cheb::{chebyshev_points_second, values_to_coeffs};
  // Read f(x) = x^2 at 5 second-kind points, then find its series.
  let mut x = [0.0_f64; 5];
  chebyshev_points_second(&mut x)?;
  let values = x.map(|v| v * v);
  let mut coeffs = [0.0_f64; 5];
  values_to_coeffs(&values, &mut coeffs)?;
  println!("{coeffs:.6?}");
  ```

  Printed result:

  ```text
  [0.500000, -0.000000, 0.500000, -0.000000, 0.000000]
  ```

- **Method:** It applies a cosine transform to the values.

### `coeffs_to_values`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:**

  ```rust
  pub fn coeffs_to_values<T: Float>(coeffs: &[T], values: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `&[T]` | unit of p | The series: Chebyshev coefficients `c_0 .. c_{N-1}`. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `values` | `&mut [T]` | unit of p | An empty list that the function fills. | Same length as `coeffs` |

- **Result:** Nothing (`()`). `values` holds the series at the second-kind points, in rising order of x. They have the unit of the coefficients.
- **Errors:**
  - `EmptySlice { name: "coeffs" }` when `coeffs` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "coeffs", .. }` when `coeffs` holds NaN or infinity. Remove the bad number.
  - `LengthMismatch { name: "values", .. }` when `values` and `coeffs` differ in length. Give both the same length.
- **Example:**

  ```rust
  use ricemath_cheb::coeffs_to_values;
  // The series 0.5 T_0 + 0.5 T_2 is x^2. Read it at 3 second-kind points.
  let coeffs = [0.5_f32, 0.0, 0.5];
  let mut values = [0.0_f32; 3];
  coeffs_to_values(&coeffs, &mut values)?;
  println!("{values:.6?}");
  ```

  Printed result:

  ```text
  [1.000000, 0.000000, 1.000000]
  ```

- **Method:** It reads the series at each point with the Clenshaw method.

### `values_first_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:**

  ```rust
  pub fn values_first_to_coeffs<T: Float>(values: &[T], coeffs: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `&[T]` | unit of f | Readings of the function at the first-kind points, in rising order of x. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `coeffs` | `&mut [T]` | unit of f | An empty list that the function fills. | Same length as `values` |

- **Result:** Nothing (`()`). `coeffs` holds the n coefficients of the series. They have the unit of the values.
- **Errors:**
  - `EmptySlice { name: "values" }` when `values` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "values", .. }` when `values` holds NaN or infinity. Remove the bad number.
  - `LengthMismatch { name: "coeffs", .. }` when `coeffs` and `values` differ in length. Give both the same length.
- **Example:**

  ```rust
  use ricemath_cheb::{chebyshev_points_first, values_first_to_coeffs};
  // Read f(x) = x^2 at 4 first-kind points, then find its series.
  let mut x = [0.0_f64; 4];
  chebyshev_points_first(&mut x)?;
  let values = x.map(|v| v * v);
  let mut coeffs = [0.0_f64; 4];
  values_first_to_coeffs(&values, &mut coeffs)?;
  println!("{coeffs:.6?}");
  ```

  Printed result:

  ```text
  [0.500000, -0.000000, 0.500000, -0.000000]
  ```

- **Method:** It applies a cosine transform for the first-kind points.

### `coeffs_to_values_first`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:**

  ```rust
  pub fn coeffs_to_values_first<T: Float>(coeffs: &[T], values: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `&[T]` | unit of p | The series: Chebyshev coefficients `c_0 .. c_{N-1}`. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `values` | `&mut [T]` | unit of p | An empty list that the function fills. | Same length as `coeffs` |

- **Result:** Nothing (`()`). `values` holds the series at the first-kind points, in rising order of x. They have the unit of the coefficients.
- **Errors:**
  - `EmptySlice { name: "coeffs" }` when `coeffs` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "coeffs", .. }` when `coeffs` holds NaN or infinity. Remove the bad number.
  - `LengthMismatch { name: "values", .. }` when `values` and `coeffs` differ in length. Give both the same length.
- **Example:**

  ```rust
  use ricemath_cheb::coeffs_to_values_first;
  // The series 0.5 T_0 + 0.5 T_2 is x^2. Read it at 3 first-kind points.
  let coeffs = [0.5_f64, 0.0, 0.5];
  let mut values = [0.0_f64; 3];
  coeffs_to_values_first(&coeffs, &mut values)?;
  println!("{values:.6?}");
  ```

  Printed result:

  ```text
  [0.750000, 0.000000, 0.750000]
  ```

- **Method:** It reads the series at each point with the Clenshaw method.

### `eval_series`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:**

  ```rust
  pub fn eval_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `&[T]` | unit of p | The series: Chebyshev coefficients `c_0 .. c_{N-1}`. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `x` | `T` | none (unit coordinate) | The point to read. | Finite. The result is accurate for -1 to 1. |

- **Result:** `T`: the value `p(x)`, in the unit of the coefficients.
- **Errors:**
  - `EmptySlice { name: "coeffs" }` when `coeffs` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "coeffs", .. }` when `coeffs` holds NaN or infinity. Remove the bad number.
  - `InvalidInput { name: "x", .. }` when `x` holds NaN or infinity. Remove the bad number.
- **Example:**

  ```rust
  use ricemath_cheb::eval_series;
  // p(x) = 1 + 2 T_1(x) + 3 T_2(x)
  let coeffs = [1.0_f64, 2.0, 3.0];
  let y = eval_series(&coeffs, 0.5)?;
  println!("p(0.5) = {y}");
  ```

  Printed result:

  ```text
  p(0.5) = 0.5
  ```

- **Method:** It uses the Clenshaw method.

### `eval_series_on`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:**

  ```rust
  pub fn eval_series_on<T: Float>(interval: Interval<T>, coeffs: &[T], t: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `Interval<T>` | unit of t | The range `[a, b]` of the series. Make it with `Interval::new(a, b)`, which needs `a < b`. | `a` and `b` finite, `a < b` |
  | `coeffs` | `&[T]` | unit of p | The series: Chebyshev coefficients `c_0 .. c_{N-1}`. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `t` | `T` | unit of t | The point to read, in the coordinate of the interval. | Finite. The result is accurate from `a` to `b`. |

- **Result:** `T`: the value `p(t)`, in the unit of the coefficients.
- **Errors:**
  - `EmptySlice { name: "coeffs" }` when `coeffs` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "coeffs", .. }` when `coeffs` holds NaN or infinity. Remove the bad number.
  - `InvalidInput { name: "t", .. }` when `t` holds NaN or infinity. Remove the bad number.
- **Example:**

  ```rust
  use ricemath_cheb::{Interval, eval_series_on};
  // The same series on [0, 4]. The point t = 3 maps to x = 0.5.
  let interval = Interval::new(0.0_f64, 4.0)?;
  let coeffs = [1.0_f64, 2.0, 3.0];
  let y = eval_series_on(interval, &coeffs, 3.0)?;
  println!("p(3) = {y}");
  ```

  Printed result:

  ```text
  p(3) = 0.5
  ```

- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

### `barycentric_weights_second`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:**

  ```rust
  pub fn barycentric_weights_second<T: Float>(out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `&mut [T]` | none | An empty list that the function fills. Its length n is the number of points. | 1 to 4097 (`MAX_LEN`) |

- **Result:** Nothing (`()`). `out` holds n weights, one for each second-kind point. They have no unit.
- **Errors:**
  - `EmptySlice { name: "out" }` when `out` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
- **Example:**

  ```rust
  use ricemath_cheb::barycentric_weights_second;
  let mut w = [0.0_f64; 5];
  barycentric_weights_second(&mut w)?;
  println!("{w:?}");
  ```

  Printed result:

  ```text
  [0.5, -1.0, 1.0, -1.0, 0.5]
  ```

- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `barycentric_weights_first`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:**

  ```rust
  pub fn barycentric_weights_first<T: Float>(out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `&mut [T]` | none | An empty list that the function fills. Its length n is the number of points. | 1 to 4097 (`MAX_LEN`) |

- **Result:** Nothing (`()`). `out` holds n weights, one for each first-kind point. They have no unit.
- **Errors:**
  - `EmptySlice { name: "out" }` when `out` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
- **Example:**

  ```rust
  use ricemath_cheb::barycentric_weights_first;
  let mut w = [0.0_f64; 4];
  barycentric_weights_first(&mut w)?;
  println!("{w:.6?}");
  ```

  Printed result:

  ```text
  [0.382683, -0.923880, 0.923880, -0.382683]
  ```

- **Method:** It uses the closed formula for the first-kind weights.

### `barycentric_eval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:**

  ```rust
  pub fn barycentric_eval<T: Float>(values: &[T], x: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `&[T]` | unit of f | Readings of the function at the second-kind points, in rising order of x. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `x` | `T` | none (unit coordinate) | The point to read. | Finite. The result is accurate for -1 to 1. |

- **Result:** `T`: the interpolated value at `x`, in the unit of the values. If `x` is one of the points, you get that exact reading.
- **Errors:**
  - `EmptySlice { name: "values" }` when `values` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "values", .. }` when `values` holds NaN or infinity. Remove the bad number.
  - `InvalidInput { name: "x", .. }` when `x` holds NaN or infinity. Remove the bad number.
- **Example:**

  ```rust
  use ricemath_cheb::{barycentric_eval, chebyshev_points_second};
  // Read f(x) = x^3 at 5 second-kind points, then read it at x = 0.3.
  let mut x = [0.0_f64; 5];
  chebyshev_points_second(&mut x)?;
  let values = x.map(|v| v * v * v);
  let y = barycentric_eval(&values, 0.3)?;
  println!("f(0.3) = {y:.6}");
  ```

  Printed result:

  ```text
  f(0.3) = 0.027000
  ```

- **Method:** It uses the barycentric formula with the second-kind weights.

### `barycentric_eval_first`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:**

  ```rust
  pub fn barycentric_eval_first<T: Float>(values: &[T], x: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `&[T]` | unit of f | Readings of the function at the first-kind points, in rising order of x. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `x` | `T` | none (unit coordinate) | The point to read. | Finite. The result is accurate for -1 to 1. |

- **Result:** `T`: the interpolated value at `x`, in the unit of the values. If `x` is one of the points, you get that exact reading.
- **Errors:**
  - `EmptySlice { name: "values" }` when `values` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "values", .. }` when `values` holds NaN or infinity. Remove the bad number.
  - `InvalidInput { name: "x", .. }` when `x` holds NaN or infinity. Remove the bad number.
- **Example:**

  ```rust
  use ricemath_cheb::{barycentric_eval_first, chebyshev_points_first};
  // Read f(x) = x^3 at 5 first-kind points, then read it at x = 0.3.
  let mut x = [0.0_f64; 5];
  chebyshev_points_first(&mut x)?;
  let values = x.map(|v| v * v * v);
  let y = barycentric_eval_first(&values, 0.3)?;
  println!("f(0.3) = {y:.6}");
  ```

  Printed result:

  ```text
  f(0.3) = 0.027000
  ```

- **Method:** It uses the barycentric formula with the first-kind weights.

### `from_fn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:**

  ```rust
  pub fn from_fn<T: Float, F: FnMut(T) -> T>(f: F, interval: Interval<T>, coeffs: &mut [T], work: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `FnMut(T) -> T` | unit of f | Your function. The library calls it at points inside the interval. | Must return a finite number at each point. |
  | `interval` | `Interval<T>` | unit of t | The range `[a, b]` of the series. Make it with `Interval::new(a, b)`, which needs `a < b`. | `a` and `b` finite, `a < b` |
  | `coeffs` | `&mut [T]` | unit of f | An empty list that the function fills. Its length n is the number of terms. | 1 to 4097 (`MAX_LEN`) |
  | `work` | `&mut [T]` | unit of f | A spare list for the function to use. | Length at least n |

- **Result:** Nothing (`()`). `coeffs` holds the n coefficients of the series. They have the unit of `f`.
- **Errors:**
  - `EmptySlice { name: "coeffs" }` when `coeffs` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `SliceTooShort { name: "work", needed, found }` when `work` is shorter than n. Give a longer slice.
  - `InvalidInput { name: "f", .. }` when `f` holds NaN or infinity. Remove the bad number. (`f` returned NaN or infinity.)
- **Example:**

  ```rust
  use ricemath_cheb::{Interval, from_fn};
  // Build a series with 5 terms for f(t) = t^2 on [0, 2].
  let interval = Interval::new(0.0_f64, 2.0)?;
  let mut coeffs = [0.0_f64; 5];
  let mut work = [0.0_f64; 5];
  from_fn(|t| t * t, interval, &mut coeffs, &mut work)?;
  println!("{coeffs:.6?}");
  ```

  Printed result:

  ```text
  [1.500000, 2.000000, 0.500000, -0.000000, 0.000000]
  ```

- **Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.

### `from_fn_adaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:**

  ```rust
  pub fn from_fn_adaptive<T: Float, F: FnMut(T) -> T>(f: F, interval: Interval<T>, tol: T, coeffs: &mut [T], work: &mut [T]) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `FnMut(T) -> T` | unit of f | Your function. The library calls it at points inside the interval. | Must return a finite number at each point. |
  | `interval` | `Interval<T>` | unit of t | The range `[a, b]` of the series. Make it with `Interval::new(a, b)`, which needs `a < b`. | `a` and `b` finite, `a < b` |
  | `tol` | `T` | unit of f | The error that you accept. | Finite, above 0 and below 1 |
  | `coeffs` | `&mut [T]` | unit of f | An empty list that the function fills. It must hold the largest size that you allow: 17, 33, 65, and so on, up to 4097. | Length at least 33 |
  | `work` | `&mut [T]` | unit of f | A spare list for the function to use. | At least as long as the size that fits in `coeffs` |

- **Result:** `usize`: the number of terms that it kept. The coefficients are in the start of `coeffs`. They have the unit of `f`.
- **Errors:**
  - `InvalidInput { name: "tol", .. }` when `tol` is not finite or not between 0 and 1. Give a `tol` in (0, 1).
  - `SliceTooShort { name: "coeffs", needed, found }` when `coeffs` is shorter than 33. Give a longer slice. Also `SliceTooShort` for `work`.
  - `InvalidInput { name: "f", .. }` when `f` holds NaN or infinity. Remove the bad number. (`f` returned NaN or infinity.)
  - `NoConvergence { reason }` when no size up to 4097 reaches `tol`. Use a larger `tol`, or use `from_fn` with a fixed size.
- **Example:**

  ```rust
  use ricemath_cheb::{Interval, from_fn_adaptive};
  // Fit f(t) = sin(3 t) on [0, 1] to a tolerance of 1e-10.
  let interval = Interval::new(0.0_f64, 1.0)?;
  let mut coeffs = [0.0_f64; 65];
  let mut work = [0.0_f64; 65];
  let len = from_fn_adaptive(|t| (3.0 * t).sin(), interval, 1e-10, &mut coeffs, &mut work)?;
  println!("terms = {len}");
  ```

  Printed result:

  ```text
  terms = 13
  ```

- **Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

### `derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:**

  ```rust
  pub fn derivative<T: Float>(interval: Interval<T>, coeffs: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `Interval<T>` | unit of t | The range `[a, b]` of the series. Make it with `Interval::new(a, b)`, which needs `a < b`. | `a` and `b` finite, `a < b` |
  | `coeffs` | `&[T]` | unit of p | The series: Chebyshev coefficients `c_0 .. c_{N-1}`. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `out` | `&mut [T]` | unit of p | An empty list that the function fills. | Same length as `coeffs` |

- **Result:** Nothing (`()`). `out` holds the coefficients of the slope series. The last one is zero. The unit is the unit of p per unit of t.
- **Errors:**
  - `EmptySlice { name: "coeffs" }` when `coeffs` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "coeffs", .. }` when `coeffs` holds NaN or infinity. Remove the bad number.
  - `LengthMismatch { name: "out", .. }` when `out` and `coeffs` differ in length. Give both the same length.
- **Example:**

  ```rust
  use ricemath_cheb::{Interval, derivative};
  let interval = Interval::new(0.0_f64, 2.0)?;
  let coeffs = [1.0_f64, 2.0, 3.0];
  let mut slope = [0.0_f64; 3];
  derivative(interval, &coeffs, &mut slope)?;
  println!("{slope:.6?}");
  ```

  Printed result:

  ```text
  [2.000000, 12.000000, 0.000000]
  ```

- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:**

  ```rust
  pub fn integral<T: Float>(interval: Interval<T>, coeffs: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `Interval<T>` | unit of t | The range `[a, b]` of the series. Make it with `Interval::new(a, b)`, which needs `a < b`. | `a` and `b` finite, `a < b` |
  | `coeffs` | `&[T]` | unit of p | The series: Chebyshev coefficients `c_0 .. c_{N-1}`. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `out` | `&mut [T]` | unit of p | An empty list that the function fills. | Length N + 1, where N is the length of `coeffs` |

- **Result:** Nothing (`()`). `out` holds the coefficients of the area series. The area at the left end is zero. The unit is the unit of p times unit of t.
- **Errors:**
  - `EmptySlice { name: "coeffs" }` when `coeffs` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "coeffs", .. }` when `coeffs` holds NaN or infinity. Remove the bad number.
  - `LengthMismatch { name: "out", .. }` when `out` and `coeffs` differ in length. Give both the same length. (`out` needs N + 1 entries.)
- **Example:**

  ```rust
  use ricemath_cheb::{Interval, integral};
  let interval = Interval::new(0.0_f64, 2.0)?;
  let coeffs = [1.0_f64, 2.0, 3.0];
  let mut area = [0.0_f64; 4];
  integral(interval, &coeffs, &mut area)?;
  println!("{area:.6?}");
  ```

  Printed result:

  ```text
  [-0.500000, -0.500000, 0.500000, 0.500000]
  ```

- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `definite_integral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:**

  ```rust
  pub fn definite_integral<T: Float>(interval: Interval<T>, coeffs: &[T]) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `Interval<T>` | unit of t | The range `[a, b]` of the series. Make it with `Interval::new(a, b)`, which needs `a < b`. | `a` and `b` finite, `a < b` |
  | `coeffs` | `&[T]` | unit of p | The series: Chebyshev coefficients `c_0 .. c_{N-1}`. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |

- **Result:** `T`: the area under p from `a` to `b`, in the unit of p times the unit of t.
- **Errors:**
  - `EmptySlice { name: "coeffs" }` when `coeffs` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "coeffs", .. }` when `coeffs` holds NaN or infinity. Remove the bad number.
- **Example:**

  ```rust
  use ricemath_cheb::{Interval, definite_integral};
  let interval = Interval::new(0.0_f64, 2.0)?;
  let coeffs = [1.0_f64, 2.0, 3.0];
  let area = definite_integral(interval, &coeffs)?;
  println!("area = {area:.6}");
  ```

  Printed result:

  ```text
  area = 0.000000
  ```

- **Method:** It adds the known area of each even term and scales by the half width.

### `series_add`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:**

  ```rust
  pub fn series_add<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&[T]` | unit of p | The first series. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `b` | `&[T]` | same as `a` | The second series. Its length may differ from `a`. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `out` | `&mut [T]` | unit of p | An empty list that the function fills. | Length equal to the longer of `a` and `b` |

- **Result:** Nothing (`()`). `out` holds the sum series. A missing coefficient counts as zero.
- **Errors:**
  - `EmptySlice { name: "a" }` when `a` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries. The same holds for `b`.
  - `InvalidInput { name: "a", .. }` when `a` holds NaN or infinity. Remove the bad number. The same holds for `b`.
  - `LengthMismatch { name: "out", .. }` when `out` and `the longer input` differ in length. Give both the same length.
- **Example:**

  ```rust
  use ricemath_cheb::series_add;
  let a = [1.0_f64, 2.0, 3.0];
  let b = [4.0_f64, 5.0];
  let mut sum = [0.0_f64; 3];
  series_add(&a, &b, &mut sum)?;
  println!("{sum:?}");
  ```

  Printed result:

  ```text
  [5.0, 7.0, 3.0]
  ```

- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `series_multiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:**

  ```rust
  pub fn series_multiply<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&[T]` | unit of a | The first series. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `b` | `&[T]` | unit of b | The second series. | 1 to 4097 (`MAX_LEN`). Each value must be finite. |
  | `out` | `&mut [T]` | unit of p | An empty list that the function fills. Make it long enough for the product, or its end is lost. | 1 to 4097 (`MAX_LEN`) |

- **Result:** Nothing (`()`). `out` holds the product series. Its unit is the unit of a times the unit of b. Terms that do not fit in `out` are dropped.
- **Errors:**
  - `EmptySlice { name: "a" }` when `a` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries. The same holds for `b` and `out`.
  - `InvalidInput { name: "a", .. }` when `a` holds NaN or infinity. Remove the bad number. The same holds for `b`.
- **Example:**

  ```rust
  use ricemath_cheb::series_multiply;
  // (1 + T_1) times (1 + T_1)
  let a = [1.0_f64, 1.0];
  let b = [1.0_f64, 1.0];
  let mut product = [0.0_f64; 3];
  series_multiply(&a, &b, &mut product)?;
  println!("{product:?}");
  ```

  Printed result:

  ```text
  [1.5, 2.0, 0.5]
  ```

- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `hessenberg_eigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:**

  ```rust
  pub fn hessenberg_eigenvalues<T: Float>(h: &mut [T], n: usize, re: &mut [T], im: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h` | `&mut [T]` | matrix unit | The square table, as n times n numbers, row by row. The function changes it. | Length n * n. The numbers on and above the first lower diagonal must be finite. |
  | `n` | `usize` | count | The size of the table. | 1 to 256 (`MAX_ORDER`) |
  | `re` | `&mut [T]` | unit of h | An empty list for the real parts. | Length n |
  | `im` | `&mut [T]` | unit of h | An empty list for the imaginary parts. | Length n |

- **Result:** Nothing (`()`). `re` holds the real parts and `im` holds the imaginary parts of the n eigenvalues.
- **Errors:**
  - `EmptySlice { name: "h" }` when `n` is 0. `TooLarge { name: "n", .. }` when `n` is above 256. Use 1 to 256.
  - `LengthMismatch` when `h`, `re` or `im` has the wrong length. Give the lengths n * n, n and n.
  - `InvalidInput { name: "h", .. }` when `h` holds NaN or infinity. Remove the bad number.
  - `NoConvergence { reason }` when the iteration does not finish in 30 times n steps.
- **Example:**

  ```rust
  use ricemath_cheb::hessenberg_eigenvalues;
  // A 3 by 3 table, row by row. It has zeros below the first lower diagonal.
  let mut h = [2.0_f64, 1.0, 0.0, 1.0, 3.0, 1.0, 0.0, 1.0, 4.0];
  let mut re = [0.0_f64; 3];
  let mut im = [0.0_f64; 3];
  hessenberg_eigenvalues(&mut h, 3, &mut re, &mut im)?;
  println!("re = {re:.6?}, im = {im:.6?}");
  ```

  Printed result:

  ```text
  re = [1.267949, 3.000000, 4.732051], im = [0.000000, 0.000000, 0.000000]
  ```

- **Method:** It uses the shifted QR method.

### `roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:**

  ```rust
  pub fn roots<T: Float>(interval: Interval<T>, coeffs: &[T], out: &mut [T], work: &mut [T]) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `Interval<T>` | unit of t | The range `[a, b]` of the series. Make it with `Interval::new(a, b)`, which needs `a < b`. | `a` and `b` finite, `a < b` |
  | `coeffs` | `&[T]` | unit of p | The series. The degree d is the position of the last coefficient that is not tiny. | 1 to 4097 (`MAX_LEN`). Each value must be finite. Not all zero. d at most 256 (`MAX_ORDER`). |
  | `out` | `&mut [T]` | unit of t | An empty list that the function fills with the roots. | Length at least d |
  | `work` | `&mut [T]` | unit of p | A spare list for the function to use. | Length at least d * d + 2 * d |

- **Result:** `usize`: the number of real roots found. The roots are in the start of `out`, in rising order, in the unit of t. A double root may be missed or found twice.
- **Errors:**
  - `EmptySlice { name: "coeffs" }` when `coeffs` has length 0. `TooLarge` when it is longer than 4097. Give a slice with 1 to 4097 entries.
  - `InvalidInput { name: "coeffs", .. }` when `coeffs` holds NaN or infinity. Remove the bad number. Also `InvalidInput` when all coefficients are zero.
  - `TooLarge { name: "coeffs", .. }` when the degree is above 256. Cut the series.
  - `SliceTooShort { name: "out", needed, found }` when `out` is shorter than d. Give a longer slice. Also `SliceTooShort` for `work`.
  - `NoConvergence { reason }` when the eigenvalue step does not finish.
- **Example:**

  ```rust
  use ricemath_cheb::{Interval, from_fn, roots};
  // Find where f(t) = t^2 - 2 is zero on [0, 2].
  let interval = Interval::new(0.0_f64, 2.0)?;
  let mut coeffs = [0.0_f64; 3];
  let mut work = [0.0_f64; 3];
  from_fn(|t| t * t - 2.0, interval, &mut coeffs, &mut work)?;
  let mut found = [0.0_f64; 2];
  let mut work = [0.0_f64; 8];
  let count = roots(interval, &coeffs, &mut found, &mut work)?;
  println!("{count} root: {:.6?}", &found[..count]);
  ```

  Printed result:

  ```text
  1 root: [1.414214]
  ```

- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

## Errors

Every function returns `Result<_, Error>`. The `Error` enum is `#[non_exhaustive]`, so a `match` needs a `_` arm. It has these variants:

- `InvalidInput { name, reason }`: an input is NaN, infinite or out of domain (for example `tol` not in (0, 1)), or `f` returned a value that is not finite.
- `TooLarge { name, value, max }`: a length is above `MAX_LEN` (4097), or an order is above `MAX_ORDER` (256).
- `LengthMismatch { name, expected, found }`: a slice length does not match the other lengths.
- `SliceTooShort { name, needed, found }`: an output or work slice is too short.
- `EmptySlice { name }`: a slice has length 0.
- `NoConvergence { reason }`: an iteration did not stop within its limit.

`name` tells you which input to correct. The quick start above shows the printed form of an error.

## Number types

Use `f32` or `f64` for every function. The type comes from the arguments. Do not mix the two in one call.
The `f64` results have about 15 digits. The `f32` results have about 6 digits.
The crate allocates nothing, with or without the `std` feature.

## Accuracy

The crate was tested on 21 routines, each in `f64` and `f32`. That makes 42 entries and 3047 test cases.
Each case compares the result with a value that mpmath calculates at 60 digits.
Each entry has a bound for the error. The report gives the largest error divided by its bound. A value of at most 1 passes.
The largest value is 0.6723. The tests also use a second exact calculation (sympy) and numpy in `float64`.
These are measured results. They are not error guarantees for all inputs.
The full report is [docs/validation-report.json](https://github.com/ricemath/ricemath-cheb/blob/main/docs/validation-report.json). The ranges for each routine are in the `spec/` folder of the repository.

## Sources

The code is new. The authors wrote it from the mathematical definition of the Chebyshev polynomials.
The methods are:

- Clenshaw summation to evaluate a series (Clenshaw 1955).
- Barycentric Lagrange interpolation (Berrut and Trefethen 2004, Higham 2004).
- The colleague matrix for the roots (Good 1961), with the shifted QR method for its eigenvalues (Francis 1961, 1962).
- A cut of the series tail for the adaptive fit (Aurentz and Trefethen 2017).
- Books on Chebyshev series (Trefethen, Mason and Handscomb, Golub and Van Loan).

The authors did not read these books and papers. The table in [PROVENANCE.md](https://github.com/ricemath/ricemath-cheb/blob/main/PROVENANCE.md) lists each source and its read state. The checks use mpmath, sympy and numpy for reference values. The authors did not read or copy the code of any other numerical library.
The licence is MIT OR Apache-2.0. The file [NOTICE](https://github.com/ricemath/ricemath-cheb/blob/main/NOTICE) names the third-party material used to design and check the crate.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-08)

- A new README for users, with install steps and an example.
- The routines are the same as in 0.1.0.

### 0.1.0 (2026-12-07)

First release on crates.io.

- Shared types: `Float` (for `f32` and `f64`), `Error`, `Interval`, `MAX_LEN` and `MAX_ORDER`.
- Points: `chebyshev_points_first`, `chebyshev_points_second`.
- Transforms: `values_to_coeffs`, `coeffs_to_values`, `values_first_to_coeffs`, `coeffs_to_values_first`.
- Series evaluation with the Clenshaw method: `eval_series`, `eval_series_on`.
- Barycentric interpolation: `barycentric_weights_second`, `barycentric_weights_first`, `barycentric_eval`, `barycentric_eval_first`.
- Series from a function: `from_fn`, `from_fn_adaptive`.
- Calculus: `derivative`, `integral`, `definite_integral`.
- Algebra: `series_add`, `series_multiply`.
- Eigenvalues and roots: `hessenberg_eigenvalues`, `roots`.
- All 21 routines are in their modules and at the crate root.
- The crate supports `no_std`, does not allocate memory and uses `libm` for transcendental math.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
