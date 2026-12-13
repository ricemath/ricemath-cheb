# pyrmathcheb

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

`pyrmathcheb` is the Python package of this library. You do not need to know Rust.

## Install

```sh
pip install pyrmathcheb
```

The package needs Python 3.11 or later. A wheel has no runtime dependency and needs no compiler.

We build wheels for these platforms:

- Linux (manylinux_2_28): x86_64 and aarch64.
- macOS: x86_64 and arm64.
- Windows: AMD64.

For a build from source, read the [install instructions](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python.md#install). The page [docs/python.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python.md) also holds the technical notes for the package. Read also the [install guide](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python-notes.md).

Import the package like this:

```python
import pyrmathcheb as rc
```

## Quick start

This program approximates `t * t` on the interval `[0, 2]`. Then it reads and integrates the series.

```python
import pyrmathcheb as rc

interval = (0.0, 2.0)
coeffs = [0.0] * 33
work = [0.0] * 33
length = rc.from_fn_adaptive(lambda t: t * t, interval, 1e-12, coeffs, work)
series = coeffs[:length]
print(f"value at 1.5: {rc.eval_series_on(interval, series, 1.5):.6f}")
print(f"integral: {rc.definite_integral(interval, series):.6f}")
```

The program prints this output:

```text
value at 1.5: 2.250000
integral: 2.666667
```

This program shows an error. An empty list is not a series, so the function raises `EmptySliceError`.

```python
import pyrmathcheb as rc

try:
    rc.eval_series([], 0.5)
except rc.EmptySliceError as error:
    print(f"{type(error).__name__}: {error.name}")
```

The program prints this output:

```text
EmptySliceError: coeffs
```

## Functions

Each function below uses `float` (64 bits). Each function also has a 32-bit form with the suffix `_f32`. The `_f32` form has the same call and rounds its inputs to 32 bits. Section [Number types](#number-types) tells more.

Words to know: the **interval** is the range of inputs, from `a` to `b`. A **series** is a list of numbers (coefficients) that stands for a curve. **Chebyshev points** are places on the interval where you read the curve. A **work list** is a spare list that you give to a function for its own use.

| Group | Functions |
|---|---|
| Chebyshev points of the first and second kind | [`chebyshev_points_first`](#chebyshev_points_first), [`chebyshev_points_second`](#chebyshev_points_second) |
| Coefficients from values, and back | [`values_to_coeffs`](#values_to_coeffs), [`coeffs_to_values`](#coeffs_to_values), [`values_first_to_coeffs`](#values_first_to_coeffs), [`coeffs_to_values_first`](#coeffs_to_values_first) |
| Approximation of a Python function | [`from_fn`](#from_fn), [`from_fn_adaptive`](#from_fn_adaptive) |
| Series evaluation | [`eval_series`](#eval_series), [`eval_series_on`](#eval_series_on) |
| Barycentric interpolation | [`barycentric_weights_first`](#barycentric_weights_first), [`barycentric_weights_second`](#barycentric_weights_second), [`barycentric_eval`](#barycentric_eval), [`barycentric_eval_first`](#barycentric_eval_first) |
| Derivatives | [`derivative`](#derivative), [`derivative_at`](#derivative_at), [`derivative_n`](#derivative_n) |
| Integrals | [`integral`](#integral), [`definite_integral`](#definite_integral), [`integral_between`](#integral_between) |
| Quadrature weights | [`clenshaw_curtis_weights`](#clenshaw_curtis_weights), [`fejer_weights`](#fejer_weights) |
| Series sums and products | [`series_add`](#series_add), [`series_multiply`](#series_multiply), [`series_multiply_x`](#series_multiply_x) |
| Conversion to and from powers of x | [`series_from_monomial`](#series_from_monomial), [`series_to_monomial`](#series_to_monomial) |
| Real roots and eigenvalues | [`roots`](#roots), [`hessenberg_eigenvalues`](#hessenberg_eigenvalues) |

### `chebyshev_points_first`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `def chebyshev_points_first(out: MutableSequence[float]) -> None`; the 32-bit form is `chebyshev_points_first_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Its length n is the number of points. | 1 to 4097 numbers. |

- **Result:** `None`. The function fills `out` with n points of the unit interval, from -1 up to 1. The ends are not included. The points have no unit.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Give `out` at least one number.
  - `TooLargeError` (also `ValueError`): `out` has more than 4097 numbers. Give `out` at most 4097 numbers.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 4
  rc.chebyshev_points_first(out)
  print(" ".join(f"{p:.4f}" for p in out))
  ```

  Output:

  ```text
  -0.9239 -0.3827 0.3827 0.9239
  ```

- **Method:** It uses the cosine formula for the first-kind points.

### `chebyshev_points_second`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `def chebyshev_points_second(out: MutableSequence[float]) -> None`; the 32-bit form is `chebyshev_points_second_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Its length n is the number of points. | 1 to 4097 numbers. |

- **Result:** `None`. The function fills `out` with n points of the unit interval, from -1 up to 1. The ends are included. The points have no unit.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Give `out` at least one number.
  - `TooLargeError` (also `ValueError`): `out` has more than 4097 numbers. Give `out` at most 4097 numbers.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 4
  rc.chebyshev_points_second(out)
  print(" ".join(f"{p:.4f}" for p in out))
  ```

  Output:

  ```text
  -1.0000 -0.5000 0.5000 1.0000
  ```

- **Method:** It uses the cosine formula for the second-kind points.

### `values_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `def values_to_coeffs(values: Sequence[float], coeffs: MutableSequence[float]) -> None`; the 32-bit form is `values_to_coeffs_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Sequence[float]` | unit of the curve | Readings of the function at the second-kind points, in rising order. | 1 to 4097 numbers. Each finite. |
  | `coeffs` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Same length as `values`. | Length rule in the meaning. |

- **Result:** `None`. The function fills `coeffs` with the series, in the unit of the curve.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `values` is empty. Give `values` at least one number.
  - `TooLargeError` (also `ValueError`): `values` has more than 4097 numbers. Give `values` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `values` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `LengthMismatchError` (also `ValueError`): `coeffs` has the wrong length (it must equal the length of `values`). Make `coeffs` the right length.
- **Example:**

  ```python
  import pyrmathcheb as rc

  values = [1.0, 0.0, 1.0]  # x * x at the points -1, 0, 1
  coeffs = [0.0] * 3
  rc.values_to_coeffs(values, coeffs)
  print(coeffs)
  ```

  Output:

  ```text
  [0.5, -0.0, 0.5]
  ```

- **Method:** It applies a cosine transform to the values.

### `coeffs_to_values`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `def coeffs_to_values(coeffs: Sequence[float], values: MutableSequence[float]) -> None`; the 32-bit form is `coeffs_to_values_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `values` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Same length as `coeffs`. | Length rule in the meaning. |

- **Result:** `None`. The function fills `values` with readings at the second-kind points, in the unit of the curve.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `LengthMismatchError` (also `ValueError`): `values` has the wrong length (it must equal the length of `coeffs`). Make `values` the right length.
- **Example:**

  ```python
  import pyrmathcheb as rc

  coeffs = [0.5, 0.0, 0.5]
  values = [0.0] * 3
  rc.coeffs_to_values(coeffs, values)
  print(values)
  ```

  Output:

  ```text
  [1.0, 0.0, 1.0]
  ```

- **Method:** It reads the series at each point with the Clenshaw method.

### `values_first_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `def values_first_to_coeffs(values: Sequence[float], coeffs: MutableSequence[float]) -> None`; the 32-bit form is `values_first_to_coeffs_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Sequence[float]` | unit of the curve | Readings of the function at the first-kind points, in rising order. | 1 to 4097 numbers. Each finite. |
  | `coeffs` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Same length as `values`. | Length rule in the meaning. |

- **Result:** `None`. The function fills `coeffs` with the series, in the unit of the curve.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `values` is empty. Give `values` at least one number.
  - `TooLargeError` (also `ValueError`): `values` has more than 4097 numbers. Give `values` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `values` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `LengthMismatchError` (also `ValueError`): `coeffs` has the wrong length (it must equal the length of `values`). Make `coeffs` the right length.
- **Example:**

  ```python
  import pyrmathcheb as rc

  values = [-1.0, 0.0, 1.0]
  coeffs = [0.0] * 3
  rc.values_first_to_coeffs(values, coeffs)
  print(" ".join(f"{c:.4f}" for c in coeffs))
  ```

  Output:

  ```text
  0.0000 1.1547 0.0000
  ```

- **Method:** It applies a cosine transform for the first-kind points.

### `coeffs_to_values_first`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `def coeffs_to_values_first(coeffs: Sequence[float], values: MutableSequence[float]) -> None`; the 32-bit form is `coeffs_to_values_first_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `values` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Same length as `coeffs`. | Length rule in the meaning. |

- **Result:** `None`. The function fills `values` with readings at the first-kind points, in the unit of the curve.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `LengthMismatchError` (also `ValueError`): `values` has the wrong length (it must equal the length of `coeffs`). Make `values` the right length.
- **Example:**

  ```python
  import pyrmathcheb as rc

  coeffs = [0.0, 1.0, 0.0]
  values = [0.0] * 3
  rc.coeffs_to_values_first(coeffs, values)
  print(" ".join(f"{v:.4f}" for v in values))
  ```

  Output:

  ```text
  -0.8660 0.0000 0.8660
  ```

- **Method:** It reads the series at each point with the Clenshaw method.

### `from_fn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:** `def from_fn(f: Callable[[float], float], interval: tuple[float, float], coeffs: MutableSequence[float], work: MutableSequence[float]) -> None`; the 32-bit form is `from_fn_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `Callable[[float], float]` | unit of the curve | Your function. The package calls it at each point. | Must return a finite number at each point. |
  | `interval` | `tuple[float, float]` | unit of x | The range `(a, b)` that the series covers. | Both ends finite. `a < b`. |
  | `coeffs` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Its length n is the number of terms. | 1 to 4097 numbers. |
  | `work` | `MutableSequence[float]` | none | A spare list for the function. Its length must be at least n. | Length rule in the meaning. |

- **Result:** `None`. The function fills `coeffs` with n coefficients, in the unit of the curve.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The interval has a non-finite end, or `a` is not below `b`. Give finite ends with `a < b`.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `SliceTooShortError` (also `ValueError`): `work` is too short (its length must be at least the length of `coeffs`). Make `work` longer.
  - `InvalidInputError` (also `ValueError`): the value of `f` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - Your own exception class: `f` raises an exception. The package raises it again. Correct `f`.
- **Example:**

  ```python
  import pyrmathcheb as rc

  coeffs = [0.0] * 5
  work = [0.0] * 5
  rc.from_fn(lambda t: t * t, (0.0, 2.0), coeffs, work)
  print(" ".join(f"{c:.4f}" for c in coeffs))
  ```

  Output:

  ```text
  1.5000 2.0000 0.5000 -0.0000 0.0000
  ```

- **Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.

### `from_fn_adaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:** `def from_fn_adaptive(f: Callable[[float], float], interval: tuple[float, float], tol: float, coeffs: MutableSequence[float], work: MutableSequence[float]) -> int`; the 32-bit form is `from_fn_adaptive_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `Callable[[float], float]` | unit of the curve | Your function. The package calls it at each point. | Must return a finite number at each point. |
  | `interval` | `tuple[float, float]` | unit of x | The range `(a, b)` that the series covers. | Both ends finite. `a < b`. |
  | `tol` | `float` | unit of the curve | The error that you accept. | Above 0 and below 1. |
  | `coeffs` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. It holds the series. Its length is the largest size that you allow: 17, 33, 65 and so on up to 4097. | At least 33 numbers. |
  | `work` | `MutableSequence[float]` | none | A spare list for the function. It must be as long as `coeffs`. | Length rule in the meaning. |

- **Result:** `int`: the number of terms that it kept. The first terms of `coeffs` hold the series, in the unit of the curve.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The interval has a non-finite end, or `a` is not below `b`. Give finite ends with `a < b`.
  - `InvalidInputError` (also `ValueError`): the value of `f` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): `tol` is not above 0 and below 1. Give a `tol` from 0 to 1, not including the ends.
  - `SliceTooShortError` (also `ValueError`): `coeffs` is too short (at least 33 numbers). Make `coeffs` longer.
  - `SliceTooShortError` (also `ValueError`): `work` is too short (it must hold the largest size that fits in `coeffs`). Make `work` longer.
  - `NoConvergenceError` (also `ArithmeticError`): No size up to the length of `coeffs` meets `tol`. Give a longer `coeffs` and `work`, or a larger `tol`.
- **Example:**

  ```python
  import pyrmathcheb as rc

  coeffs = [0.0] * 33
  work = [0.0] * 33
  n = rc.from_fn_adaptive(lambda t: t * t, (0.0, 2.0), 1e-12, coeffs, work)
  print(n, f"{coeffs[0]:.4f}")
  ```

  Output:

  ```text
  3 1.5000
  ```

- **Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

### `eval_series`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `def eval_series(coeffs: Sequence[float], x: float) -> float`; the 32-bit form is `eval_series_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `x` | `float` | none | The point where you read the series. | Finite. Best accuracy from -1 to 1. |

- **Result:** `float`: the value of the series at `x`, in the unit of the curve.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): `x` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
- **Example:**

  ```python
  import pyrmathcheb as rc

  print(f"{rc.eval_series([1.0, 2.0, 3.0], 0.5):.6f}")
  ```

  Output:

  ```text
  0.500000
  ```

- **Method:** It uses the Clenshaw method.

### `eval_series_on`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `def eval_series_on(interval: tuple[float, float], coeffs: Sequence[float], t: float) -> float`; the 32-bit form is `eval_series_on_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | unit of x | The range `(a, b)` that the series covers. | Both ends finite. `a < b`. |
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `t` | `float` | unit of x | The point where you read the series. | Finite. Best accuracy from `a` to `b`. |

- **Result:** `float`: the value of the series at `t`, in the unit of the curve.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The interval has a non-finite end, or `a` is not below `b`. Give finite ends with `a < b`.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): `t` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
- **Example:**

  ```python
  import pyrmathcheb as rc

  print(f"{rc.eval_series_on((0.0, 2.0), [1.0, 2.0, 3.0], 1.5):.6f}")
  ```

  Output:

  ```text
  0.500000
  ```

- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

### `barycentric_weights_first`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `def barycentric_weights_first(out: MutableSequence[float]) -> None`; the 32-bit form is `barycentric_weights_first_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Its length n is the number of points. | 1 to 4097 numbers. |

- **Result:** `None`. The function fills `out` with n weights, one for each first-kind point. The weights have no unit.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Give `out` at least one number.
  - `TooLargeError` (also `ValueError`): `out` has more than 4097 numbers. Give `out` at most 4097 numbers.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.barycentric_weights_first(out)
  print(" ".join(f"{w:.4f}" for w in out))
  ```

  Output:

  ```text
  0.5000 -1.0000 0.5000
  ```

- **Method:** It uses the closed formula for the first-kind weights.

### `barycentric_weights_second`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `def barycentric_weights_second(out: MutableSequence[float]) -> None`; the 32-bit form is `barycentric_weights_second_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Its length n is the number of points. | 1 to 4097 numbers. |

- **Result:** `None`. The function fills `out` with n weights, one for each second-kind point. The weights have no unit.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Give `out` at least one number.
  - `TooLargeError` (also `ValueError`): `out` has more than 4097 numbers. Give `out` at most 4097 numbers.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 4
  rc.barycentric_weights_second(out)
  print(out)
  ```

  Output:

  ```text
  [0.5, -1.0, 1.0, -0.5]
  ```

- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `barycentric_eval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `def barycentric_eval(values: Sequence[float], x: float) -> float`; the 32-bit form is `barycentric_eval_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Sequence[float]` | unit of the curve | Readings of the function at the second-kind points, in rising order. | 1 to 4097 numbers. Each finite. |
  | `x` | `float` | none | The point to read. | Finite. Best accuracy from -1 to 1. |

- **Result:** `float`: the value of the curve at `x`, in the unit of the curve. At a point, you get that reading.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `values` is empty. Give `values` at least one number.
  - `TooLargeError` (also `ValueError`): `values` has more than 4097 numbers. Give `values` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `values` or `x` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
- **Example:**

  ```python
  import pyrmathcheb as rc

  print(f"{rc.barycentric_eval([1.0, 0.0, 1.0], 0.5):.6f}")
  ```

  Output:

  ```text
  0.250000
  ```

- **Method:** It uses the barycentric formula with the second-kind weights.

### `barycentric_eval_first`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `def barycentric_eval_first(values: Sequence[float], x: float) -> float`; the 32-bit form is `barycentric_eval_first_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Sequence[float]` | unit of the curve | Readings of the function at the first-kind points, in rising order. | 1 to 4097 numbers. Each finite. |
  | `x` | `float` | none | The point to read. | Finite. Best accuracy from -1 to 1. |

- **Result:** `float`: the value of the curve at `x`, in the unit of the curve. At a point, you get that reading.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `values` is empty. Give `values` at least one number.
  - `TooLargeError` (also `ValueError`): `values` has more than 4097 numbers. Give `values` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `values` or `x` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
- **Example:**

  ```python
  import pyrmathcheb as rc

  print(f"{rc.barycentric_eval_first([-1.0, 0.0, 1.0], 0.5):.6f}")
  ```

  Output:

  ```text
  0.577350
  ```

- **Method:** It uses the barycentric formula with the first-kind weights.

### `derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `def derivative(interval: tuple[float, float], coeffs: Sequence[float], out: MutableSequence[float]) -> None`; the 32-bit form is `derivative_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | unit of x | The range `(a, b)` that the series covers. | Both ends finite. `a < b`. |
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Same length as `coeffs`. | Length rule in the meaning. |

- **Result:** `None`. The function fills `out` with the series of the slope. The last number is zero. The unit is the curve unit per unit of x.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The interval has a non-finite end, or `a` is not below `b`. Give finite ends with `a < b`.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `LengthMismatchError` (also `ValueError`): `out` has the wrong length (it must equal the length of `coeffs`). Make `out` the right length.
- **Example:**

  ```python
  import pyrmathcheb as rc

  c = [1.0, 2.0, 3.0]
  iv = (0.0, 2.0)
  out = [0.0] * 3
  rc.derivative(iv, c, out)
  print(out)
  ```

  Output:

  ```text
  [2.0, 12.0, 0.0]
  ```

- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `derivative_at`

- **In plain words:** Tells you the slope of a curve at one point. Use it when you need the slope at `t` and not the whole slope series.
- **Call:** `def derivative_at(interval: tuple[float, float], coeffs: Sequence[float], t: float) -> float`; the 32-bit form is `derivative_at_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | unit of x | The range `(a, b)` that the series covers. | Both ends finite. `a < b`. |
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `t` | `float` | unit of x | The point where you read the series. | Finite. Best accuracy from `a` to `b`. |

- **Result:** `float`: the slope at `t`. The unit is the curve unit per unit of x.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The interval has a non-finite end, or `a` is not below `b`. Give finite ends with `a < b`.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): `t` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
- **Example:**

  ```python
  import pyrmathcheb as rc

  print(f"{rc.derivative_at((0.0, 2.0), [1.0, 2.0, 3.0], 1.0):.6f}")
  ```

  Output:

  ```text
  2.000000
  ```

- **Method:** It builds the slope series, then reads it at `t` with the Clenshaw method.

### `derivative_n`

- **In plain words:** Gives you the series of the m-th slope of a curve. Use it for the second slope (m = 2), the third slope (m = 3) and so on.
- **Call:** `def derivative_n(interval: tuple[float, float], coeffs: Sequence[float], m: int, out: MutableSequence[float]) -> None`; the 32-bit form is `derivative_n_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | unit of x | The range `(a, b)` that the series covers. | Both ends finite. `a < b`. |
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `m` | `int` | none | The order of the derivative. | From 0 up. The largest order is 256. |
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Same length as `coeffs`. | Length rule in the meaning. |

- **Result:** `None`. The function fills `out` with the series of the m-th derivative.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The interval has a non-finite end, or `a` is not below `b`. Give finite ends with `a < b`.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `TooLargeError` (also `ValueError`): `m` is above 256. Give `m` of at most 256.
  - `LengthMismatchError` (also `ValueError`): `out` has the wrong length (it must equal the length of `coeffs`). Make `out` the right length.
- **Example:**

  ```python
  import pyrmathcheb as rc

  c = [1.0, 2.0, 3.0]
  iv = (0.0, 2.0)
  out = [0.0] * 3
  rc.derivative_n(iv, c, 2, out)
  print(out)
  ```

  Output:

  ```text
  [12.0, 0.0, 0.0]
  ```

- **Method:** It applies the derivative recurrence m times.

### `integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `def integral(interval: tuple[float, float], coeffs: Sequence[float], out: MutableSequence[float]) -> None`; the 32-bit form is `integral_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | unit of x | The range `(a, b)` that the series covers. | Both ends finite. `a < b`. |
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. One more than the length of `coeffs`. | Length rule in the meaning. |

- **Result:** `None`. The function fills `out` with the series of the running area. The area at the left end is zero. The unit is the curve unit times the x unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The interval has a non-finite end, or `a` is not below `b`. Give finite ends with `a < b`.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `LengthMismatchError` (also `ValueError`): `out` has the wrong length (it must be one more than the length of `coeffs`). Make `out` the right length.
- **Example:**

  ```python
  import pyrmathcheb as rc

  c = [1.0, 2.0, 3.0]
  iv = (0.0, 2.0)
  out = [0.0] * 4
  rc.integral(iv, c, out)
  print(out)
  ```

  Output:

  ```text
  [-0.5, -0.5, 0.5, 0.5]
  ```

- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `definite_integral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `def definite_integral(interval: tuple[float, float], coeffs: Sequence[float]) -> float`; the 32-bit form is `definite_integral_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | unit of x | The range `(a, b)` that the series covers. | Both ends finite. `a < b`. |
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |

- **Result:** `float`: the area from `a` to `b`. The unit is the curve unit times the x unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The interval has a non-finite end, or `a` is not below `b`. Give finite ends with `a < b`.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
- **Example:**

  ```python
  import pyrmathcheb as rc

  c = [1.0, 2.0, 3.0]
  iv = (0.0, 2.0)
  print(f"{rc.definite_integral(iv, c):.6f}")
  ```

  Output:

  ```text
  0.000000
  ```

- **Method:** It adds the known area of each even term and scales by the half width.

### `integral_between`

- **In plain words:** Tells you the area under a curve between two points `u` and `v`. Use it when you need the area of a part of the interval.
- **Call:** `def integral_between(interval: tuple[float, float], coeffs: Sequence[float], u: float, v: float) -> float`; the 32-bit form is `integral_between_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | unit of x | The range `(a, b)` that the series covers. | Both ends finite. `a < b`. |
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `u` | `float` | none | The start of the part. | Finite. Best from `a` to `b`. |
  | `v` | `float` | none | The end of the part. | Finite. Best from `a` to `b`. |

- **Result:** `float`: the area from `u` to `v`. The unit is the curve unit times the x unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The interval has a non-finite end, or `a` is not below `b`. Give finite ends with `a < b`.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): `u` or `v` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
- **Example:**

  ```python
  import pyrmathcheb as rc

  print(f"{rc.integral_between((0.0, 2.0), [1.0, 2.0, 3.0], 0.5, 1.5):.6f}")
  ```

  Output:

  ```text
  -1.500000
  ```

- **Method:** It builds the area series, then subtracts its value at `u` from its value at `v`.

### `clenshaw_curtis_weights`

- **In plain words:** Gives you the weights of the Clenshaw-Curtis rule for n second-kind points. Multiply each weight by the reading at its point and add. The sum is the area.
- **Call:** `def clenshaw_curtis_weights(out: MutableSequence[float]) -> None`; the 32-bit form is `clenshaw_curtis_weights_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Its length n is the number of points. | 1 to 4097 numbers. |

- **Result:** `None`. The function fills `out` with n weights. They add up to 2, the length of the unit interval.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Give `out` at least one number.
  - `TooLargeError` (also `ValueError`): `out` has more than 4097 numbers. Give `out` at most 4097 numbers.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.clenshaw_curtis_weights(out)
  print(" ".join(f"{w:.4f}" for w in out))
  ```

  Output:

  ```text
  0.3333 1.3333 0.3333
  ```

- **Method:** It uses the closed formula for the weights of the Clenshaw-Curtis rule.

### `fejer_weights`

- **In plain words:** Gives you the weights of the Fejer rule for n first-kind points. Multiply each weight by the reading at its point and add. The sum is the area.
- **Call:** `def fejer_weights(out: MutableSequence[float]) -> None`; the 32-bit form is `fejer_weights_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Its length n is the number of points. | 1 to 4097 numbers. |

- **Result:** `None`. The function fills `out` with n weights. They add up to 2, the length of the unit interval.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Give `out` at least one number.
  - `TooLargeError` (also `ValueError`): `out` has more than 4097 numbers. Give `out` at most 4097 numbers.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.fejer_weights(out)
  print(" ".join(f"{w:.4f}" for w in out))
  ```

  Output:

  ```text
  0.4444 1.1111 0.4444
  ```

- **Method:** It uses the closed formula for the weights of the first Fejer rule.

### `series_add`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `def series_add(a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`; the 32-bit form is `series_add_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `b` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. The length may differ from `a`. | 1 to 4097 numbers. Each finite. |
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Its length is the longer length of `a` and `b`. | Length rule in the meaning. |

- **Result:** `None`. The function fills `out` with the sum series.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `a` or `b` is empty. Give `a` or `b` at least one number.
  - `TooLargeError` (also `ValueError`): `a` or `b` has more than 4097 numbers. Give `a` or `b` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `a` or `b` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `LengthMismatchError` (also `ValueError`): `out` has the wrong length (it must equal the longer of the two lengths). Make `out` the right length.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.series_add([1.0, 2.0], [0.5, 0.5, 0.5], out)
  print(out)
  ```

  Output:

  ```text
  [1.5, 2.5, 0.5]
  ```

- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `series_multiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `def series_multiply(a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`; the 32-bit form is `series_multiply_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `b` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Its length is 1 to 4097. The product needs `len(a) + len(b) - 1` numbers. The function drops terms that do not fit. | 1 to 4097 numbers. |

- **Result:** `None`. The function fills `out` with the product series.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `a`, `b` or `out` is empty. Give `a`, `b` or `out` at least one number.
  - `TooLargeError` (also `ValueError`): `a`, `b` or `out` has more than 4097 numbers. Give `a`, `b` or `out` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `a` or `b` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.series_multiply([1.0, 1.0], [1.0, 1.0], out)
  print(out)
  ```

  Output:

  ```text
  [1.5, 2.0, 0.5]
  ```

- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `series_multiply_x`

- **In plain words:** Multiplies a series by x. Use it when you build a series one term at a time.
- **Call:** `def series_multiply_x(coeffs: Sequence[float], out: MutableSequence[float]) -> None`; the 32-bit form is `series_multiply_x_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. One more than the length of `coeffs`. | Length rule in the meaning. |

- **Result:** `None`. The function fills `out` with the series of `x` times the curve.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `LengthMismatchError` (also `ValueError`): `out` has the wrong length (it must be one more than the length of `coeffs`). Make `out` the right length.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.series_multiply_x([1.0, 2.0], out)
  print(out)
  ```

  Output:

  ```text
  [1.0, 1.0, 1.0]
  ```

- **Method:** It uses the rule that x times a Chebyshev term is half the sum of two neighbour terms.

### `series_from_monomial`

- **In plain words:** Turns a polynomial in powers of x into a Chebyshev series. Use it when you have the usual coefficients `a0 + a1 x + a2 x^2`.
- **Call:** `def series_from_monomial(a: Sequence[float], out: MutableSequence[float]) -> None`; the 32-bit form is `series_from_monomial_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Sequence[float]` | unit of the curve | The coefficients of the powers of x, from the power 0 up. | 1 to 4097 numbers. Each finite. |
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Same length as `a`. | Length rule in the meaning. |

- **Result:** `None`. The function fills `out` with the Chebyshev coefficients.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `a` is empty. Give `a` at least one number.
  - `TooLargeError` (also `ValueError`): `a` has more than 4097 numbers. Give `a` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `a` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `LengthMismatchError` (also `ValueError`): `out` has the wrong length (it must equal the length of `a`). Make `out` the right length.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.series_from_monomial([0.0, 0.0, 1.0], out)  # x * x
  print(out)
  ```

  Output:

  ```text
  [0.5, 0.0, 0.5]
  ```

- **Method:** It writes each power of x as a Chebyshev series and adds them.

### `series_to_monomial`

- **In plain words:** Turns a Chebyshev series into a polynomial in powers of x. Use it when you need the usual coefficients `a0 + a1 x + a2 x^2`.
- **Call:** `def series_to_monomial(coeffs: Sequence[float], out: MutableSequence[float], work: MutableSequence[float]) -> None`; the 32-bit form is `series_to_monomial_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. | 1 to 4097 numbers. Each finite. |
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Same length as `coeffs`. | Length rule in the meaning. |
  | `work` | `MutableSequence[float]` | none | A spare list for the function. It must hold at least `2 * len(coeffs)` numbers. | Length rule in the meaning. |

- **Result:** `None`. The function fills `out` with the coefficients of the powers of x, from the power 0 up.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `LengthMismatchError` (also `ValueError`): `out` has the wrong length (it must equal the length of `coeffs`). Make `out` the right length.
  - `SliceTooShortError` (also `ValueError`): `work` is too short (it must hold `2 * len(coeffs)` numbers). Make `work` longer.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  work = [0.0] * 6
  rc.series_to_monomial([0.5, 0.0, 0.5], out, work)
  print(out)
  ```

  Output:

  ```text
  [0.0, 0.0, 1.0]
  ```

- **Method:** It writes each Chebyshev term as a power series with the recurrence of the Chebyshev polynomials and adds them.

### `roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `def roots(interval: tuple[float, float], coeffs: Sequence[float], out: MutableSequence[float], work: MutableSequence[float]) -> int`; the 32-bit form is `roots_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | unit of x | The range `(a, b)` that the series covers. | Both ends finite. `a < b`. |
  | `coeffs` | `Sequence[float]` | unit of the curve | The series. Each number is one Chebyshev coefficient. The first is the term of order 0. Not all zero. The degree must be at most 256. | 1 to 4097 numbers. Each finite. |
  | `out` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. It must hold at least d numbers, where d is the degree of the series. | Length rule in the meaning. |
  | `work` | `MutableSequence[float]` | none | A spare list for the function. It must hold at least `d * d + 2 * d` numbers. | Length rule in the meaning. |

- **Result:** `int`: the number of real roots found. The first numbers of `out` hold the roots, in rising order, in the unit of x.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The interval has a non-finite end, or `a` is not below `b`. Give finite ends with `a < b`.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Give `coeffs` at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` has more than 4097 numbers. Give `coeffs` at most 4097 numbers.
  - `InvalidInputError` (also `ValueError`): `coeffs` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): All numbers of `coeffs` are zero. Give a series that is not zero.
  - `TooLargeError` (also `ValueError`): The degree is above 256. Give a series of lower degree.
  - `SliceTooShortError` (also `ValueError`): `out` is too short (it must hold d numbers). Make `out` longer.
  - `SliceTooShortError` (also `ValueError`): `work` is too short (it must hold `d * d + 2 * d` numbers). Make `work` longer.
  - `NoConvergenceError` (also `ArithmeticError`): The eigenvalue step did not finish. Check the series. Try a smaller interval.
- **Example:**

  ```python
  import pyrmathcheb as rc

  # The series is x * x - 0.25 on [-1, 1].
  out = [0.0] * 2
  work = [0.0] * 8
  n = rc.roots((-1.0, 1.0), [0.25, 0.0, 0.5], out, work)
  print(n, [f"{r:.4f}" for r in out[:n]])
  ```

  Output:

  ```text
  2 ['-0.5000', '0.5000']
  ```

- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `hessenberg_eigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `def hessenberg_eigenvalues(h: MutableSequence[float], n: int, re: MutableSequence[float], im: MutableSequence[float]) -> None`; the 32-bit form is `hessenberg_eigenvalues_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h` | `MutableSequence[float]` | none | The table, row by row, as n times n numbers. The function changes it. | Length `n * n`. Numbers on and above the first lower diagonal are finite. |
  | `n` | `int` | none | The size of the table. | 1 to 256. |
  | `re` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Length n. It gets the real parts. | Length rule in the meaning. |
  | `im` | `MutableSequence[float]` | unit of the curve | An empty list that the function fills. Length n. It gets the imaginary parts. | Length rule in the meaning. |

- **Result:** `None`. The function fills `re` and `im` with the eigenvalues. It changes `h`.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `h` is empty. Give `h` at least one number.
  - `TooLargeError` (also `ValueError`): `n` is above 256. Give `n` of at most 256.
  - `LengthMismatchError` (also `ValueError`): `h` or `re` or `im` has the wrong length (`h` needs `n * n` numbers, `re` and `im` need `n`). Make `h` or `re` or `im` the right length.
  - `InvalidInputError` (also `ValueError`): `h` holds a number that is not finite (NaN or infinity). Replace it with a finite number.
  - `NoConvergenceError` (also `ArithmeticError`): The iteration did not finish in 30 times `n` steps. Check the table.
- **Example:**

  ```python
  import pyrmathcheb as rc

  h = [2.0, 0.0, 0.0, 3.0]
  re = [0.0] * 2
  im = [0.0] * 2
  rc.hessenberg_eigenvalues(h, 2, re, im)
  print(sorted(re), im)
  ```

  Output:

  ```text
  [2.0, 3.0] [0.0, 0.0]
  ```

- **Method:** It uses the shifted QR method.

## Errors

`ChebError` is the base class of all numeric errors. Each error class is also a built-in class, so `except ValueError` catches most of them. The table gives the class, its meaning and its built-in base class.

| Exception | Meaning | Also a subclass of |
|---|---|---|
| `InvalidInputError` | An input value is not valid. | `ValueError` |
| `TooLargeError` | A length or order exceeds a limit. | `ValueError` |
| `LengthMismatchError` | Lengths differ. | `ValueError` |
| `SliceTooShortError` | An array is too short. | `ValueError` |
| `EmptySliceError` | An array is empty. | `ValueError` |
| `NoConvergenceError` | A method did not converge. | `ArithmeticError` |
| `NullPointerError` | A null pointer has a positive length. | `ValueError` |
| `PanicError` | The C library caught a Rust panic. | |
| `UnknownError` | The error kind is unknown. | |

Each error has these attributes: `kind_name` (the kind as text), `name` (the argument that is wrong), `reason` (a sentence), and `position`, `expected`, `found`, `index`, `expected_value`, `found_value` (each a number or `None`).

```python
import pyrmathcheb as rc

try:
    rc.derivative((0.0, 1.0), [1.0, 2.0], [0.0])
except rc.ChebError as error:
    print(type(error).__name__, error.kind_name, error.name)
    print(isinstance(error, ValueError))
    print(error.expected, error.found)
```

The program prints this output:

```text
LengthMismatchError length_mismatch out
True
2 1
```

If your Python function raises an exception, the package raises that exception again. The import raises `LibraryNotFoundError`, a subclass of `OSError`, if the C library is missing.

## Number types

- An interval is a tuple `(a, b)` with finite ends and `a < b`.
- Input arrays accept any sequence of floats.
- Output and work arrays must be mutable sequences, such as lists. You supply the size of each one.
- Each function has a 32-bit form with the suffix `_f32`. It rounds its inputs to 32 bits and returns Python floats that hold the 32-bit values.
- The largest array length is 4097. The largest order is 256.

## Accuracy

We compared 42 entries: 21 routines, each in 64 bits and in 32 bits. The comparison used 3047 test rows. Each row compares a result of the Rust core with a value that mpmath calculates at 60 digits. For each entry, the report gives the largest error divided by its bound. A value of at most 1 passes. The largest value is 0.6723. Other checks use exact sympy calculations and numpy in 64 bits. These are measured results. They are not error guarantees for all inputs. Read the [validation report](https://github.com/ricemath/ricemath-cheb/blob/main/docs/validation-report.json).

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.md) has every release.

### 0.1.1 (2026-12-11)

- First release on PyPI.
- A Python package that calls the C library through `ctypes`.
- A checked example and notes in [docs/python.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python.md).

The Rust core came first: `ricemath-cheb` 0.1.0 (2026-12-07) and 0.1.1 (2026-12-08) on crates.io.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
