# ricemath-cheb

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

The crate has these features:

- It works with Chebyshev points, coefficients, series evaluation, barycentric interpolation, adaptive approximation, derivatives, integrals, series sum and product, and real roots.
- An Ada 2022 port is in `ada/`. Install it with `alr with ricemath_cheb`. If the registry does not have this version, build it from the source:

See the [Ada page](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md).
- It is `no_std` (turn off the default `std` feature).
- It allocates nothing.
- It has no `unsafe` code.
- Every function takes `f32` or `f64`.
- It gives the same bits on every platform: all transcendental math goes through `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-cheb
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-cheb = "0.1"
```

Install the Perl module with `cpanm Math::RiceMath::Cheb`. If the registry does not have this version, build it from the source:

See [docs/perl.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md).

For `no_std`, use `ricemath-cheb = { version = "0.1", default-features = false }`.

Supported versions and platforms:

- Rust 1.85 or newer (edition 2024).
- Tests run on Linux, macOS and Windows, on x86_64 and arm64, and under emulation on big-endian s390x and riscv64.
- The results have the same bits on every platform.

The library name is `ricemath_cheb`. Import what you need, for example:

```rust
use ricemath_cheb::{Interval, eval_series_on, from_fn_adaptive};
```

## Quick start

This program gets a result. It approximates a function, reads it at one point and finds its area:

```rust
use ricemath_cheb::{
    Interval, definite_integral, eval_series_on, from_fn_adaptive,
};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    // Approximate f(t) = t^2 on [0, 2] to 1e-12, then evaluate it
    // and integrate it.
    let iv = Interval::new(0.0_f64, 2.0)?;
    let mut coeffs = [0.0_f64; 33];
    let mut work = [0.0_f64; 33];
    let len =
        from_fn_adaptive(|t| t * t, iv, 1e-12, &mut coeffs, &mut work)?;
    let series = coeffs.get(..len).ok_or("length")?;
    let y = eval_series_on(iv, series, 1.5)?;
    let area = definite_integral(iv, series)?;
    println!("p(1.5) = {y:.6}");
    println!("area = {area:.6}");
    Ok(())
}
```

Printed result:

```text
p(1.5) = 2.250000
area = 2.666667
```

This program shows an error. Every function returns `Result<_, Error>`. Match on the `Error` to see what to correct:

```rust
use ricemath_cheb::{Error, Interval, from_fn_adaptive};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let iv = Interval::unit();
    let mut coeffs = [0.0_f64; 33];
    let mut work = [0.0_f64; 33];
    // A tolerance of 2.0 is not allowed: it must be above 0 and
    // below 1.
    match from_fn_adaptive(|t| t, iv, 2.0, &mut coeffs, &mut work) {
        Ok(len) => println!("{len} coefficients"),
        Err(Error::InvalidInput { name, reason }) => {
            println!("bad input {name}: {reason}");
        }
        Err(other) => return Err(other.into()),
    }
    Ok(())
}
```

Printed result:

```text
bad input tol: must be greater than 0 and less than 1
```

## Functions

A series is a slice of Chebyshev coefficients `c_0..c_{N-1}`. On `[a, b]` it is `p(t) = sum_k c_k T_k(x)`, with `x = (t - mid) / half`.
Every function is generic over `f32` and `f64`. In the sections below, `T` stands for `f32` or `f64`.
`n` and `N` are slice lengths. "Unit interval" means the interval `[-1, 1]`. The limits are `MAX_LEN = 4097` and `MAX_ORDER = 256`.
Each function name in this table links to its section.

- [`chebyshev_points_first`](#chebyshev_points_first): returns writes n points x_j in [-1, 1] (unit coordinate); inputs `out` slice, length n. Points of the first kind (Chebyshev-Gauss).
- [`chebyshev_points_second`](#chebyshev_points_second): returns writes n points x_j in [-1, 1] (unit coordinate); inputs `out` slice, length n. Points of the second kind (Chebyshev-Lobatto, extrema).
- [`values_to_coeffs`](#values_to_coeffs): returns writes n coefficients (same unit as the values); inputs `values` at second-kind points, `coeffs`. Direct O(n^2) transform.
- [`coeffs_to_values`](#coeffs_to_values): returns writes n values (same unit as the coefficients); inputs `coeffs`, `values`. Values at second-kind points.
- [`values_first_to_coeffs`](#values_first_to_coeffs): returns writes n coefficients (unit of the values); inputs `values` at first-kind points, `coeffs`. First-kind version of `values_to_coeffs`.
- [`coeffs_to_values_first`](#coeffs_to_values_first): returns writes n values (unit of the coefficients); inputs `coeffs`, `values`. Values at first-kind points.
- [`eval_series`](#eval_series): returns value p(x) (unit of the coefficients); inputs `coeffs`, `x` (unit coordinate). Clenshaw evaluation on [-1, 1].
- [`eval_series_on`](#eval_series_on): returns value p(t) (unit of the coefficients); inputs `interval`, `coeffs`, `t` (interval coordinate). Clenshaw evaluation on `[a, b]`.
- [`barycentric_weights_second`](#barycentric_weights_second): returns writes n weights (no unit); inputs `out`, length n. Weights for second-kind points.
- [`barycentric_weights_first`](#barycentric_weights_first): returns writes n weights (no unit); inputs `out`, length n. Weights for first-kind points.
- [`barycentric_eval`](#barycentric_eval): returns interpolated value (unit of the values); inputs `values` at second-kind points, `x` (unit coordinate). Barycentric Lagrange interpolation (Berrut and Trefethen 2004).
- [`barycentric_eval_first`](#barycentric_eval_first): returns interpolated value (unit of the values); inputs `values` at first-kind points, `x` (unit coordinate). First-kind version of `barycentric_eval`.
- [`from_fn`](#from_fn): returns writes n coefficients (unit of f); inputs `f` (value), `interval` (coordinate unit), `coeffs`, `work` (length >= n). Fixed-length construction from a function.
- [`from_fn_adaptive`](#from_fn_adaptive): returns length L of the series (count) and coefficients (unit of f); inputs `f` (value), `interval` (coordinate unit), `tol` (0 < tol < 1), `coeffs` (>= 33), `work`. Sizes 17, 33, 65, ... until two sizes in a row are resolved to `tol`. May return `NoConvergence`.
- [`derivative`](#derivative): returns writes N coefficients (unit of p per unit of t); inputs `interval`, `coeffs`, `out` (length N). Derivative series on `[a, b]`.
- [`integral`](#integral): returns writes N + 1 coefficients (unit of p times unit of t); inputs `interval`, `coeffs`, `out` (length N + 1). Antiderivative series, zero at the left end.
- [`definite_integral`](#definite_integral): returns one value (unit of p times unit of t); inputs `interval`, `coeffs`. Integral of p over `[a, b]`.
- `uncertainty::series_add_u`: writes the sum and its standard deviations (unit of a and b).
- `uncertainty::definite_integral_u`: returns the integral and its standard deviation (unit of p times unit of t).
- [`series_add`](#series_add): returns writes max(len a, len b) coefficients (unit of a and b); inputs `a`, `b` (same unit), `out`. Sum of two series.
- [`series_multiply`](#series_multiply): returns writes product coefficients (unit of a times unit of b); inputs `a`, `b` (coefficient units), `out`. Product of two series, cut at the length of `out`.
- [`roots`](#roots): returns count of real roots found; roots in interval coordinates; inputs `interval`, `coeffs`, `out` (>= degree), `work` (>= d*d + 2*d). Real roots in the interval by the colleague matrix. No promise for a double root.
- [`hessenberg_eigenvalues`](#hessenberg_eigenvalues): returns writes n real and n imaginary parts (unit of h); inputs `h` (n*n entries, matrix unit, destroyed), `n`, `re`, `im`. Eigenvalues of an upper Hessenberg matrix (Francis QR).

Worked examples from daily work, in Rust and Python: [Worked examples](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/examples.md).

Guides with more examples:

- [Chebyshev points of the first and second kind](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/chebyshev-points.md)
- [Chebyshev coefficients from function values, and back](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/chebyshev-coefficients-from-values.md)
- [Evaluate a Chebyshev series (Clenshaw)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/evaluate-chebyshev-series-clenshaw.md)
- [Interpolate values at Chebyshev points (barycentric)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/barycentric-interpolation.md)
- [Approximate a function to a tolerance](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/approximate-function-adaptive.md)
- [Derivative and integral of a series](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/derivative-and-integral-of-series.md)
- [Add and multiply series](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/add-and-multiply-series.md)
- [Find real roots of a series](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/real-roots-of-series.md)
- [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cheb/blob/main/docs/guide/numbers-with-an-uncertainty.md)

### `chebyshev_points_first`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.

- **Call:**

```rust
pub fn chebyshev_points_first<T: Float>(
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `out` (`&mut [T]`): unit none (unit interval); limits length 1 to 4097. Empty slice. The function fills it with the n points.

- **Result:** Nothing is returned. `out` holds n points x_j in [-1, 1], from -1 to 1, with the two ends not included. The points have no unit.

- **Errors:**

  - `Error::EmptySlice`: `out` has length 0. Give at least 1 entry.
  - `Error::TooLarge`: `out` is longer than 4097. Use at most 4097 entries.

- **Example:**

```rust
use ricemath_cheb::chebyshev_points_first;
let mut x = [0.0_f64; 4];
chebyshev_points_first(&mut x)?;
println!("{x:.4?}");
```

Printed result:

```text
[-0.9239, -0.3827, 0.3827, 0.9239]
```

- **Method:** It uses the cosine formula for the first-kind points, x_j = cos(pi (2j + 1) / (2n)).

### `chebyshev_points_second`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.

- **Call:**

```rust
pub fn chebyshev_points_second<T: Float>(
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `out` (`&mut [T]`): unit none (unit interval); limits length 1 to 4097. Empty slice. The function fills it with the n points.

- **Result:** Nothing is returned. `out` holds n points x_j in [-1, 1], from -1 to 1, with both ends included. The points have no unit.

- **Errors:**

  - `Error::EmptySlice`: `out` has length 0. Give at least 1 entry.
  - `Error::TooLarge`: `out` is longer than 4097. Use at most 4097 entries.

- **Example:**

```rust
use ricemath_cheb::chebyshev_points_second;
let mut x = [0.0_f64; 5];
chebyshev_points_second(&mut x)?;
println!("{x:.4?}");
```

Printed result:

```text
[-1.0000, -0.7071, 0.0000, 0.7071, 1.0000]
```

- **Method:** It uses the cosine formula for the second-kind points, x_j = cos(pi j / (n - 1)).

### `values_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.

- **Call:**

```rust
pub fn values_to_coeffs<T: Float>(
    values: &[T],
    coeffs: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `values` (`&[T]`): unit unit of the function; limits length 1 to 4097, each finite. Readings of the function at the second-kind points.
  - `coeffs` (`&mut [T]`): unit unit of the function; limits same length as `values`. Empty slice. The function fills it.

- **Result:** Nothing is returned. `coeffs` holds the n Chebyshev coefficients, in the unit of the values.

- **Errors:**

  - `Error::EmptySlice`: `values` has length 0. Give at least 1 value.
  - `Error::TooLarge`: `values` is longer than 4097. Use at most 4097 values.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.
  - `Error::LengthMismatch`: `coeffs` has another length than `values`. Make the two lengths equal.

- **Example:**

```rust
use ricemath_cheb::values_to_coeffs;
// x^2 read at the second-kind points -1, 0 and 1.
let values = [1.0_f64, 0.0, 1.0];
let mut coeffs = [0.0_f64; 3];
values_to_coeffs(&values, &mut coeffs)?;
println!("{coeffs:?}");
```

Printed result:

```text
[0.5, -0.0, 0.5]
```

- **Method:** It uses the direct sum of the discrete cosine transform of the second-kind points. The cost is O(n^2).

### `coeffs_to_values`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.

- **Call:**

```rust
pub fn coeffs_to_values<T: Float>(
    coeffs: &[T],
    values: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `coeffs` (`&[T]`): unit unit of the function; limits length 1 to 4097, each finite. The Chebyshev coefficients.
  - `values` (`&mut [T]`): unit unit of the function; limits same length as `coeffs`. Empty slice. The function fills it.

- **Result:** Nothing is returned. `values` holds the readings of the series at the n second-kind points.

- **Errors:**

  - `Error::EmptySlice`: `coeffs` has length 0. Give at least 1 coefficient.
  - `Error::TooLarge`: `coeffs` is longer than 4097. Use at most 4097 coefficients.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.
  - `Error::LengthMismatch`: `values` has another length than `coeffs`. Make the two lengths equal.

- **Example:**

```rust
use ricemath_cheb::coeffs_to_values;
let coeffs = [0.5_f64, 0.0, 0.5];
let mut values = [0.0_f64; 3];
coeffs_to_values(&coeffs, &mut values)?;
println!("{values:?}");
```

Printed result:

```text
[1.0, 0.0, 1.0]
```

- **Method:** It sums the series at each second-kind point. The cost is O(n^2). It is the inverse of `values_to_coeffs`.

### `values_first_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.

- **Call:**

```rust
pub fn values_first_to_coeffs<T: Float>(
    values: &[T],
    coeffs: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `values` (`&[T]`): unit unit of the function; limits length 1 to 4097, each finite. Readings of the function at the first-kind points.
  - `coeffs` (`&mut [T]`): unit unit of the function; limits same length as `values`. Empty slice. The function fills it.

- **Result:** Nothing is returned. `coeffs` holds the n Chebyshev coefficients, in the unit of the values.

- **Errors:**

  - `Error::EmptySlice`: `values` has length 0. Give at least 1 value.
  - `Error::TooLarge`: `values` is longer than 4097. Use at most 4097 values.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.
  - `Error::LengthMismatch`: `coeffs` has another length than `values`. Make the two lengths equal.

- **Example:**

```rust
use ricemath_cheb::{chebyshev_points_first, values_first_to_coeffs};
let mut x = [0.0_f64; 3];
chebyshev_points_first(&mut x)?;
// x^2 read at the first-kind points.
let values = x.map(|v| v * v);
let mut coeffs = [0.0_f64; 3];
values_first_to_coeffs(&values, &mut coeffs)?;
println!("{coeffs:.6?}");
```

Printed result:

```text
[0.500000, -0.000000, 0.500000]
```

- **Method:** It uses the direct sum of the discrete cosine transform of the first-kind points. The cost is O(n^2).

### `coeffs_to_values_first`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.

- **Call:**

```rust
pub fn coeffs_to_values_first<T: Float>(
    coeffs: &[T],
    values: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `coeffs` (`&[T]`): unit unit of the function; limits length 1 to 4097, each finite. The Chebyshev coefficients.
  - `values` (`&mut [T]`): unit unit of the function; limits same length as `coeffs`. Empty slice. The function fills it.

- **Result:** Nothing is returned. `values` holds the readings of the series at the n first-kind points.

- **Errors:**

  - `Error::EmptySlice`: `coeffs` has length 0. Give at least 1 coefficient.
  - `Error::TooLarge`: `coeffs` is longer than 4097. Use at most 4097 coefficients.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.
  - `Error::LengthMismatch`: `values` has another length than `coeffs`. Make the two lengths equal.

- **Example:**

```rust
use ricemath_cheb::coeffs_to_values_first;
let coeffs = [0.5_f64, 0.0, 0.5];
let mut values = [0.0_f64; 3];
coeffs_to_values_first(&coeffs, &mut values)?;
println!("{values:.6?}");
```

Printed result:

```text
[0.750000, 0.000000, 0.750000]
```

- **Method:** It sums the series at each first-kind point. The cost is O(n^2). It is the inverse of `values_first_to_coeffs`.

### `eval_series`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.

- **Call:**

```rust
pub fn eval_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error>
```

- **Inputs:**

  - `coeffs` (`&[T]`): unit unit of the function; limits length 1 to 4097, each finite. The Chebyshev coefficients.
  - `x` (`T`): unit none (unit interval); limits finite. The place to read.

- **Result:** The value p(x) of the series, as `T`, in the unit of the coefficients.

- **Errors:**

  - `Error::EmptySlice`: `coeffs` has length 0. Give at least 1 coefficient.
  - `Error::TooLarge`: `coeffs` is longer than 4097. Use at most 4097 coefficients.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.

- **Example:**

```rust
use ricemath_cheb::eval_series;
// p(x) = 0.5 + 0.5 T_2(x), which is x^2.
let coeffs = [0.5_f64, 0.0, 0.5];
let y = eval_series(&coeffs, 0.5)?;
println!("p(0.5) = {y}");
```

Printed result:

```text
p(0.5) = 0.25
```

- **Method:** It uses the Clenshaw recurrence, a loop of adds and multiplies.

### `eval_series_on`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.

- **Call:**

```rust
pub fn eval_series_on<T: Float>(
    interval: Interval<T>,
    coeffs: &[T],
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `interval` (`Interval<T>`): unit unit of t; limits made by `Interval::new` or `Interval::unit`. The range `[a, b]` of the series.
  - `coeffs` (`&[T]`): unit unit of the function; limits length 1 to 4097, each finite. The Chebyshev coefficients.
  - `t` (`T`): unit unit of the interval; limits finite. The place to read.

- **Result:** The value p(t) of the series, as `T`, in the unit of the coefficients.

- **Errors:**

  - `Error::EmptySlice`: `coeffs` has length 0. Give at least 1 coefficient.
  - `Error::TooLarge`: `coeffs` is longer than 4097. Use at most 4097 coefficients.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.

- **Example:**

```rust
use ricemath_cheb::{Interval, eval_series_on};
// p(t) = 2 + x on [0, 4], where x = (t - 2) / 2.
let interval = Interval::new(0.0_f64, 4.0)?;
let coeffs = [2.0_f64, 1.0];
let y = eval_series_on(interval, &coeffs, 3.0)?;
println!("p(3) = {y}");
```

Printed result:

```text
p(3) = 2.5
```

- **Method:** It maps t to x = (t - mid) / half_width, then uses the Clenshaw recurrence.

`Interval<T>` is the type of a range `[a, b]`. Its fields are private. Use these methods:

- `Interval::new(a, b) -> Result<Interval<T>, Error>`: Makes an interval from a left end and a right end. Use it when your function lives on a range other than -1 to 1.
- `Interval::unit() -> Interval<T>`: Makes the interval from -1 to 1. Use it when your function already lives on that range.
- `a(self) -> T`: Tells you the left end of an interval.
- `b(self) -> T`: Tells you the right end of an interval.
- `mid(self) -> T`: Tells you the middle of an interval.
- `half_width(self) -> T`: Tells you half the length of an interval.
- `from_unit(self, x: T) -> T`: Moves a point from the range -1 to 1 onto your interval. Use it to find where a Chebyshev point lies on your own range.
- `to_unit(self, t: T) -> T`: Moves a point from your interval onto the range -1 to 1. Use it before you read a series on the unit interval.
- `Interval::new` gives `Error::InvalidInput` when `a` or `b` is not finite, when `b` is not above `a`, or when the half width is zero in the number type.

### `barycentric_weights_second`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.

- **Call:**

```rust
pub fn barycentric_weights_second<T: Float>(
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `out` (`&mut [T]`): unit none; limits length 1 to 4097. Empty slice. The function fills it with the n weights.

- **Result:** Nothing is returned. `out` holds the n barycentric weights for the second-kind points. The weights have no unit.

- **Errors:**

  - `Error::EmptySlice`: `out` has length 0. Give at least 1 entry.
  - `Error::TooLarge`: `out` is longer than 4097. Use at most 4097 entries.

- **Example:**

```rust
use ricemath_cheb::barycentric_weights_second;
let mut w = [0.0_f64; 4];
barycentric_weights_second(&mut w)?;
println!("{w:?}");
```

Printed result:

```text
[0.5, -1.0, 1.0, -0.5]
```

- **Method:** The weights alternate in sign. The two end weights have half size (Berrut and Trefethen 2004).

### `barycentric_weights_first`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.

- **Call:**

```rust
pub fn barycentric_weights_first<T: Float>(
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `out` (`&mut [T]`): unit none; limits length 1 to 4097. Empty slice. The function fills it with the n weights.

- **Result:** Nothing is returned. `out` holds the n barycentric weights for the first-kind points. The weights have no unit.

- **Errors:**

  - `Error::EmptySlice`: `out` has length 0. Give at least 1 entry.
  - `Error::TooLarge`: `out` is longer than 4097. Use at most 4097 entries.

- **Example:**

```rust
use ricemath_cheb::barycentric_weights_first;
let mut w = [0.0_f64; 4];
barycentric_weights_first(&mut w)?;
println!("{w:.4?}");
```

Printed result:

```text
[0.3827, -0.9239, 0.9239, -0.3827]
```

- **Method:** The weights come from the sine formula for the first-kind points, with alternating sign (Berrut and Trefethen 2004).

### `barycentric_eval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.

- **Call:**

```rust
pub fn barycentric_eval<T: Float>(
    values: &[T],
    x: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `values` (`&[T]`): unit unit of the function; limits length 1 to 4097, each finite. Readings of the function at the second-kind points.
  - `x` (`T`): unit none (unit interval); limits finite. The place to read.

- **Result:** The interpolated value at `x`, as `T`, in the unit of the values.

- **Errors:**

  - `Error::EmptySlice`: `values` has length 0. Give at least 1 value.
  - `Error::TooLarge`: `values` is longer than 4097. Use at most 4097 values.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.

- **Example:**

```rust
use ricemath_cheb::barycentric_eval;
// x^2 read at the second-kind points -1, 0 and 1.
let values = [1.0_f64, 0.0, 1.0];
let y = barycentric_eval(&values, 0.5)?;
println!("y = {y}");
```

Printed result:

```text
y = 0.25
```

- **Method:** It uses barycentric Lagrange interpolation with the second-kind weights (Berrut and Trefethen 2004).

### `barycentric_eval_first`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.

- **Call:**

```rust
pub fn barycentric_eval_first<T: Float>(
    values: &[T],
    x: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `values` (`&[T]`): unit unit of the function; limits length 1 to 4097, each finite. Readings of the function at the first-kind points.
  - `x` (`T`): unit none (unit interval); limits finite. The place to read.

- **Result:** The interpolated value at `x`, as `T`, in the unit of the values.

- **Errors:**

  - `Error::EmptySlice`: `values` has length 0. Give at least 1 value.
  - `Error::TooLarge`: `values` is longer than 4097. Use at most 4097 values.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.

- **Example:**

```rust
use ricemath_cheb::{barycentric_eval_first, chebyshev_points_first};
let mut x = [0.0_f64; 3];
chebyshev_points_first(&mut x)?;
// x^2 read at the first-kind points.
let values = x.map(|v| v * v);
let y = barycentric_eval_first(&values, 0.5)?;
println!("y = {y:.6}");
```

Printed result:

```text
y = 0.250000
```

- **Method:** It uses barycentric Lagrange interpolation with the first-kind weights (Berrut and Trefethen 2004).

### `from_fn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.

- **Call:**

```rust
pub fn from_fn<T: Float, F: FnMut(T) -> T>(
    f: F,
    interval: Interval<T>,
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `f` (`FnMut(T) -> T`): unit t in the unit of the interval; result in the unit of the function; limits must return a finite number. Your function.
  - `interval` (`Interval<T>`): unit unit of t; limits made by `Interval::new` or `Interval::unit`. The range to cover.
  - `coeffs` (`&mut [T]`): unit unit of the function; limits length 1 to 4097. Empty slice. The function fills it with the n coefficients.
  - `work` (`&mut [T]`): unit unit of the function; limits length at least n. Spare slice for the function.

- **Result:** Nothing is returned. `coeffs` holds the n Chebyshev coefficients of `f` on the interval.

- **Errors:**

  - `Error::EmptySlice`: `coeffs` has length 0. Give at least 1 entry.
  - `Error::TooLarge`: `coeffs` is longer than 4097. Use at most 4097 coefficients.
  - `Error::SliceTooShort`: `work` is shorter than n. Give a longer `work`.
  - `Error::InvalidInput`: `f` returned NaN or infinity. Make `f` finite on the whole interval.

- **Example:**

```rust
use ricemath_cheb::{Interval, from_fn};
let interval = Interval::new(0.0_f64, 2.0)?;
let mut coeffs = [0.0_f64; 5];
let mut work = [0.0_f64; 5];
// f(t) = t^2 on [0, 2].
from_fn(|t| t * t, interval, &mut coeffs, &mut work)?;
println!("{coeffs:.6?}");
```

Printed result:

```text
[1.500000, 2.000000, 0.500000, -0.000000, 0.000000]
```

- **Method:** It reads `f` at the second-kind points, then converts the readings with `values_to_coeffs`.

### `from_fn_adaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.

- **Call:**

```rust
pub fn from_fn_adaptive<T: Float, F: FnMut(T) -> T>(
    f: F,
    interval: Interval<T>,
    tol: T,
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<usize, Error>
```

- **Inputs:**

  - `f` (`FnMut(T) -> T`): unit t in the unit of the interval; result in the unit of the function; limits must return a finite number. Your function.
  - `interval` (`Interval<T>`): unit unit of t; limits made by `Interval::new` or `Interval::unit`. The range to cover.
  - `tol` (`T`): unit unit of the function; limits finite, above 0 and below 1. The error that you accept.
  - `coeffs` (`&mut [T]`): unit unit of the function; limits length at least 33. Empty slice. The function fills the start of it.
  - `work` (`&mut [T]`): unit unit of the function; limits length at least the largest size that fits in `coeffs`. Spare slice for the function.

- **Result:** The number of coefficients that it kept, as `usize` (a count). The coefficients are in the start of `coeffs`.

- **Errors:**

  - `Error::InvalidInput`: `tol` is not in (0, 1), or `f` returned NaN or infinity. Give a `tol` between 0 and 1. Make `f` finite.
  - `Error::SliceTooShort`: `coeffs` is shorter than 33, or `work` is too short. Give longer slices.
  - `Error::TooLarge`: A slice is longer than 4097. Cut the slice to 4097.
  - `Error::NoConvergence`: No size up to 4097 reaches `tol`. Use a larger `tol`, or split the interval.

- **Example:**

```rust
use ricemath_cheb::{Interval, from_fn_adaptive};
let interval = Interval::new(0.0_f64, 3.0)?;
let mut coeffs = [0.0_f64; 65];
let mut work = [0.0_f64; 65];
// f(t) = sin(t) on [0, 3], to 1e-10.
let len = from_fn_adaptive(
    f64::sin,
    interval,
    1e-10,
    &mut coeffs,
    &mut work,
)?;
println!("{len} coefficients");
```

Printed result:

```text
13 coefficients
```

- **Method:** It tries the sizes 17, 33, 65, and so on. It stops when two sizes in a row are resolved to `tol`, then cuts the tail of small coefficients (Aurentz and Trefethen 2017).

### `derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.

- **Call:**

```rust
pub fn derivative<T: Float>(
    interval: Interval<T>,
    coeffs: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `interval` (`Interval<T>`): unit unit of t; limits made by `Interval::new` or `Interval::unit`. The range of the series.
  - `coeffs` (`&[T]`): unit unit of p; limits length 1 to 4097, each finite. The series.
  - `out` (`&mut [T]`): unit unit of p per unit of t; limits same length as `coeffs`. Empty slice. The function fills it.

- **Result:** Nothing is returned. `out` holds the coefficients of the slope series. The last one is zero.

- **Errors:**

  - `Error::EmptySlice`: `coeffs` has length 0. Give at least 1 coefficient.
  - `Error::TooLarge`: `coeffs` is longer than 4097. Use at most 4097 coefficients.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.
  - `Error::LengthMismatch`: `out` has another length than `coeffs`. Make the two lengths equal.

- **Example:**

```rust
use ricemath_cheb::{Interval, derivative};
// p(t) = (t - 1)^2 on [0, 2]. Its slope is 2 (t - 1).
let interval = Interval::new(0.0_f64, 2.0)?;
let coeffs = [0.5_f64, 0.0, 0.5];
let mut out = [0.0_f64; 3];
derivative(interval, &coeffs, &mut out)?;
println!("{out:.6?}");
```

Printed result:

```text
[0.000000, 2.000000, 0.000000]
```

- **Method:** It uses the recurrence for the coefficients of a derivative, then divides by the half width.

### `integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.

- **Call:**

```rust
pub fn integral<T: Float>(
    interval: Interval<T>,
    coeffs: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `interval` (`Interval<T>`): unit unit of t; limits made by `Interval::new` or `Interval::unit`. The range of the series.
  - `coeffs` (`&[T]`): unit unit of p; limits length 1 to 4097, each finite. The series.
  - `out` (`&mut [T]`): unit unit of p times unit of t; limits length N + 1, where N is the length of `coeffs`. Empty slice. The function fills it.

- **Result:** Nothing is returned. `out` holds the coefficients of the area series. Its value at the left end is zero.

- **Errors:**

  - `Error::EmptySlice`: `coeffs` has length 0. Give at least 1 coefficient.
  - `Error::TooLarge`: `coeffs` is longer than 4097. Use at most 4097 coefficients.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.
  - `Error::LengthMismatch`: `out` is not one longer than `coeffs`. Give `out` the length N + 1.

- **Example:**

```rust
use ricemath_cheb::{Interval, integral};
let interval = Interval::new(0.0_f64, 2.0)?;
// p(t) = (t - 1)^2 on [0, 2].
let coeffs = [0.5_f64, 0.0, 0.5];
let mut out = [0.0_f64; 4];
integral(interval, &coeffs, &mut out)?;
println!("{out:.6?}");
```

Printed result:

```text
[0.333333, 0.250000, 0.000000, 0.083333]
```

- **Method:** It uses the recurrence for the coefficients of an integral, then multiplies by the half width and sets the value at the left end to zero.

### `definite_integral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.

- **Call:**

```rust
pub fn definite_integral<T: Float>(
    interval: Interval<T>,
    coeffs: &[T],
) -> Result<T, Error>
```

- **Inputs:**

  - `interval` (`Interval<T>`): unit unit of t; limits made by `Interval::new` or `Interval::unit`. The range of the series.
  - `coeffs` (`&[T]`): unit unit of p; limits length 1 to 4097, each finite. The series.

- **Result:** The area under p from `a` to `b`, as `T`, in the unit of p times the unit of t.

- **Errors:**

  - `Error::EmptySlice`: `coeffs` has length 0. Give at least 1 coefficient.
  - `Error::TooLarge`: `coeffs` is longer than 4097. Use at most 4097 coefficients.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.

- **Example:**

```rust
use ricemath_cheb::{Interval, definite_integral};
let interval = Interval::new(0.0_f64, 2.0)?;
// p(t) = (t - 1)^2 on [0, 2].
let coeffs = [0.5_f64, 0.0, 0.5];
let area = definite_integral(interval, &coeffs)?;
println!("area = {area:.6}");
```

Printed result:

```text
area = 0.666667
```

- **Method:** It adds the known area of each even Chebyshev term, then multiplies by the half width.

### `series_add`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.

- **Call:**

```rust
pub fn series_add<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `a` (`&[T]`): unit unit of the function; limits length 1 to 4097, each finite. The first series.
  - `b` (`&[T]`): unit same unit as `a`; limits length 1 to 4097, each finite. The second series. The lengths may differ.
  - `out` (`&mut [T]`): unit same unit as `a`; limits length equal to the longer of `a` and `b`. Empty slice. The function fills it.

- **Result:** Nothing is returned. `out` holds the coefficients of the sum.

- **Errors:**

  - `Error::EmptySlice`: `a` has length 0. Give at least 1 coefficient.
  - `Error::TooLarge`: `a` is longer than 4097. Use at most 4097 coefficients.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.
  - `Error::LengthMismatch`: `out` is not as long as the longer input. Give `out` the longer length.

- **Example:**

```rust
use ricemath_cheb::series_add;
let a = [1.0_f64, 2.0, 3.0];
let b = [0.5_f64, 0.5];
let mut out = [0.0_f64; 3];
series_add(&a, &b, &mut out)?;
println!("{out:?}");
```

Printed result:

```text
[1.5, 2.5, 3.0]
```

- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `series_multiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.

- **Call:**

```rust
pub fn series_multiply<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `a` (`&[T]`): unit unit of a; limits length 1 to 4097, each finite. The first series.
  - `b` (`&[T]`): unit unit of b; limits length 1 to 4097, each finite. The second series.
  - `out` (`&mut [T]`): unit unit of a times unit of b; limits length 1 to 4097; length len(a) + len(b) - 1 holds the whole product. Empty slice. The function fills it.

- **Result:** Nothing is returned. `out` holds the coefficients of the product. Terms that do not fit in `out` are dropped.

- **Errors:**

  - `Error::EmptySlice`: `a` has length 0. Give at least 1 coefficient.
  - `Error::TooLarge`: `a` is longer than 4097. Use at most 4097 coefficients.
  - `Error::InvalidInput`: An input number is NaN or infinite. Give finite numbers.

- **Example:**

```rust
use ricemath_cheb::series_multiply;
// (1 + x) times (1 + x).
let a = [1.0_f64, 1.0];
let b = [1.0_f64, 1.0];
let mut out = [0.0_f64; 3];
series_multiply(&a, &b, &mut out)?;
println!("{out:?}");
```

Printed result:

```text
[1.5, 2.0, 0.5]
```

- **Method:** It uses the rule that T_i times T_j is half of T_(i+j) plus half of T_|i-j|.

### `roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.

- **Call:**

```rust
pub fn roots<T: Float>(
    interval: Interval<T>,
    coeffs: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<usize, Error>
```

- **Inputs:**

  - `interval` (`Interval<T>`): unit unit of t; limits made by `Interval::new` or `Interval::unit`. The range of the series.
  - `coeffs` (`&[T]`): unit unit of p; limits length 1 to 4097, each finite, not all zero; degree at most 256. The series.
  - `out` (`&mut [T]`): unit unit of t; limits length at least the degree d. Empty slice. The function fills the start of it.
  - `work` (`&mut [T]`): unit none; limits length at least d * d + 2 * d. Spare slice for the function.

- **Result:** The number of real roots found, as `usize` (a count). The roots are in the start of `out`, in rising order, in the unit of the interval.

- **Errors:**

  - `Error::EmptySlice`: `coeffs` has length 0. Give at least 1 coefficient.
  - `Error::TooLarge`: `coeffs` is longer than 4097, or the degree is above 256. Use a shorter series.
  - `Error::InvalidInput`: A coefficient is NaN or infinite, or all coefficients are zero. Give finite numbers and at least one that is not zero.
  - `Error::SliceTooShort`: `out` or `work` is too short. Give longer slices.
  - `Error::NoConvergence`: The eigenvalue step did not finish. Scale the series or lower the degree.

- **Example:**

```rust
use ricemath_cheb::{Interval, roots};
// p(x) = x^2 - 0.25 on [-1, 1].
let interval = Interval::unit();
let coeffs = [0.25_f64, 0.0, 0.5];
let mut out = [0.0_f64; 2];
let mut work = [0.0_f64; 8];
let count = roots(interval, &coeffs, &mut out, &mut work)?;
println!("{count} roots: {:.6?}", out.get(..count).ok_or("count")?);
```

Printed result:

```text
2 roots: [-0.500000, 0.500000]
```

- **Method:** It builds the colleague matrix of the series (Good 1961), finds its eigenvalues, and keeps the real ones in the interval. A double root has no promise.

### `hessenberg_eigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.

- **Call:**

```rust
pub fn hessenberg_eigenvalues<T: Float>(
    h: &mut [T],
    n: usize,
    re: &mut [T],
    im: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `h` (`&mut [T]`): unit matrix unit; limits length n * n; entries on and above the first lower diagonal finite. The n by n matrix, row by row. The function destroys it.
  - `n` (`usize`): unit count; limits 1 to 256. The order of the matrix.
  - `re` (`&mut [T]`): unit matrix unit; limits length n. Empty slice. The function fills it with the real parts.
  - `im` (`&mut [T]`): unit matrix unit; limits length n. Empty slice. The function fills it with the imaginary parts.

- **Result:** Nothing is returned. `re` and `im` hold the n eigenvalues as real and imaginary parts.

- **Errors:**

  - `Error::EmptySlice`: `h` has length 0. Give a matrix with at least 1 entry.
  - `Error::TooLarge`: `n` is above 256. Use a matrix of order 256 or less.
  - `Error::SliceTooShort`: `h`, `re` or `im` is too short. Give slices of the right length.
  - `Error::InvalidInput`: An entry is NaN or infinite. Give finite numbers.
  - `Error::NoConvergence`: The iteration did not finish in 30 n steps. Check the matrix.

- **Example:**

```rust
use ricemath_cheb::hessenberg_eigenvalues;
// The matrix [[2, 1], [1, 2]] has the eigenvalues 1 and 3.
let mut h = [2.0_f64, 1.0, 1.0, 2.0];
let mut re = [0.0_f64; 2];
let mut im = [0.0_f64; 2];
hessenberg_eigenvalues(&mut h, 2, &mut re, &mut im)?;
println!("re = {re:.6?}, im = {im:.6?}");
```

Printed result:

```text
re = [1.000000, 3.000000], im = [0.000000, 0.000000]
```

- **Method:** It uses the shifted QR method (Francis 1961, 1962) on an upper Hessenberg matrix.

## Errors

Every function returns `Result<_, Error>`. The `Error` enum is `#[non_exhaustive]`, so keep a last match arm. It has `Debug`, `Display` and `Clone`:

- `InvalidInput { name, reason }`: an input is NaN, infinite or out of domain (for example `tol` not in (0, 1)), or `f` returned a value that is not finite.
- `TooLarge { name, value, max }`: a length is above `MAX_LEN` (4097), or an order is above `MAX_ORDER` (256).
- `LengthMismatch { name, expected, found }`: a slice length does not match the other lengths.
- `SliceTooShort { name, needed, found }`: an output or work slice is too short.
- `EmptySlice { name }`: a slice has length 0.
- `NoConvergence { reason }`: an iteration did not stop within its limit.

Each function section lists the errors that this function can give.

## Number types

Use `f32` or `f64` for every function. The type comes from the arguments. The trait `Float` names the two types. Do not mix `f32` and `f64` in one call.
The crate allocates nothing, with or without the `std` feature. All transcendental math goes through `libm`, so the results have the same bits on every platform.

The `name` form takes `f64`. The `name_f32` form takes `f32` and rounds once at the output. The `name_u` form takes measured numbers and returns their uncertainty. The `name_ratio` form takes integers and exact ratios. A ratio result is exact only when that row has an exact formula and the returned fraction can hold it; other ratio forms convert inputs once and return `f64`. A 64-bit integer that `f64` cannot hold exactly is an error. For example, `eval_series(&[2.0], 0.0)` returns `2.0`; `eval_series_f32(&[2.0_f32], 0.0)` returns `2.0`; `uncertainty::eval_series_u(&[2.0], &[0.0], 0.0)` returns `(2.0, 0.0)`; and `eval_series_ratio(&[2_i32], 0_i32, &mut [0.0; 1])` returns `2.0`. The full list is in `docs/number-forms.tsv`.

## Accuracy

We compared each routine with reference values. The reference was mpmath (a Python library) at 60 digits.
The [validation report](https://github.com/ricemath/ricemath-cheb/blob/main/docs/validation-report.json) holds 42 entries (21 routines, each in `f64` and `f32`) and 3047 test cases.
For each entry, the report gives the largest error divided by the error that we allow. A value of at most 1 passes.
The largest value is 0.6723.
We also compared with a second exact calculation (sympy) and with numpy in `float64`.
These are measured results. They are not error guarantees for all inputs.
The ranges for each routine are in `spec/*.yaml` in the repository.

## Sources

The [bibliography](https://github.com/ricemath/ricemath-cheb/blob/main/docs/bibliography/README.md) names the source of each function.

The code is new. The authors wrote it from the mathematical definitions of the Chebyshev polynomials.
The methods come from these works:

- Clenshaw 1955: summation of a Chebyshev series (`eval_series`).
- Good 1961: the colleague matrix (`roots`).
- Francis 1961, 1962: the QR method (`hessenberg_eigenvalues`).
- Berrut and Trefethen 2004, and Higham 2004: barycentric interpolation.
- Aurentz and Trefethen 2017: cut the tail of a series (`from_fn_adaptive`).
- Trefethen, and Mason and Handscomb: Chebyshev theory.

The authors did not read these works while they wrote the code. The table in [PROVENANCE.md](https://github.com/ricemath/ricemath-cheb/blob/main/PROVENANCE.d/_frame.md) gives each source, its licence and its "Read" state.
No code of another library was copied.

## Release notes

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.d/_frame.md).

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-08)

- A new README for users, with install steps and an example.
- The package has the same routines as 0.1.0.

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

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
