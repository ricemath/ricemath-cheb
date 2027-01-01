# pyrmathcheb

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

`pyrmathcheb` is the Python package of a library that stores a smooth curve as a short list of numbers. You need no knowledge of Rust to use it.

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

## Install

```sh
pip install pyrmathcheb
```

- The package needs Python 3.11 or later.
- A wheel has no runtime dependency and needs no compiler.
- We build wheels for Linux (manylinux_2_28) on x86_64 and aarch64, for macOS on x86_64 and arm64, and for Windows on AMD64.
- The current release is 0.1.2.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (Python 3.11 and later) | wheel | on PyPI |
| Any system with Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheel | built by the workflow, not on PyPI yet |

Import the package with this line:

```python
import pyrmathcheb as rc
```

Read the [install guide](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python-notes.md). For a build from source and for details of the package, read [docs/python.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python.md).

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

The example prints this output:

```text
value at 1.5: 2.250000
integral: 2.666667
```

This program passes an empty series. It shows the error that the package raises.

```python
import pyrmathcheb as rc

try:
    rc.eval_series([], 0.5)
except rc.ChebError as error:
    print(type(error).__name__, "-", error.name, "-", error.kind_name)
```

The example prints this output:

```text
EmptySliceError - coeffs - empty_slice
```

## Functions

Each function below works in `f64`. Each function also has an `_f32` form with the suffix `_f32`. It has the same arguments and the same result. It rounds the inputs to `f32` and returns Python floats that hold `f32` values.

| Group | Functions |
|---|---|
| Points | [`chebyshev_points_first`](#chebyshev_points_first), [`chebyshev_points_second`](#chebyshev_points_second) |
| Values and coefficients | [`values_to_coeffs`](#values_to_coeffs), [`coeffs_to_values`](#coeffs_to_values), [`values_first_to_coeffs`](#values_first_to_coeffs), [`coeffs_to_values_first`](#coeffs_to_values_first) |
| Reading a series | [`eval_series`](#eval_series), [`eval_series_on`](#eval_series_on) |
| Reading values between points | [`barycentric_weights_second`](#barycentric_weights_second), [`barycentric_weights_first`](#barycentric_weights_first), [`barycentric_eval`](#barycentric_eval), [`barycentric_eval_first`](#barycentric_eval_first) |
| Building a series from a function | [`from_fn`](#from_fn), [`from_fn_adaptive`](#from_fn_adaptive) |
| Slope and area | [`derivative`](#derivative), [`derivative_at`](#derivative_at), [`derivative_n`](#derivative_n), [`integral`](#integral), [`definite_integral`](#definite_integral), [`integral_between`](#integral_between) |
| Area rules | [`clenshaw_curtis_weights`](#clenshaw_curtis_weights), [`fejer_weights`](#fejer_weights) |
| Adding and multiplying series | [`series_add`](#series_add), [`series_multiply`](#series_multiply), [`series_multiply_x`](#series_multiply_x) |
| Power series | [`series_from_monomial`](#series_from_monomial), [`series_to_monomial`](#series_to_monomial) |
| Roots and eigenvalues | [`roots`](#roots), [`hessenberg_eigenvalues`](#hessenberg_eigenvalues) |

An *interval* is a tuple `(a, b)` of finite numbers with `a < b`. A *series* is a list of Chebyshev coefficients. A *fill-in list* is a list that you create with the right length, and that the function fills. The Errors lines name the exception classes. Read Errors for the classes.

### `chebyshev_points_first`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `chebyshev_points_first(out: MutableSequence[float]) -> None`. The `_f32` form is `chebyshev_points_first_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the points, from -1 up to 1, on the unit interval. The ends are not included.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `out` is longer than 4097. Use a shorter list.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.chebyshev_points_first(out)
  print([round(p, 6) + 0.0 for p in out])
  ```

  The example prints this output:

  ```text
  [-0.866025, 0.0, 0.866025]
  ```
- **Method:** It uses the cosine formula for the first-kind points.

### `chebyshev_points_second`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `chebyshev_points_second(out: MutableSequence[float]) -> None`. The `_f32` form is `chebyshev_points_second_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the points, from -1 up to 1, on the unit interval. The ends are included.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `out` is longer than 4097. Use a shorter list.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.chebyshev_points_second(out)
  print([round(p, 6) + 0.0 for p in out])
  ```

  The example prints this output:

  ```text
  [-1.0, 0.0, 1.0]
  ```
- **Method:** It uses the cosine formula for the second-kind points.

### `values_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `values_to_coeffs(values: Sequence[float], coeffs: MutableSequence[float]) -> None`. The `_f32` form is `values_to_coeffs_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Sequence[float]` | same as the function | The readings of the function at the points. | Length 1 to 4097. Each number is finite. |
  | `coeffs` | `MutableSequence[float]` | same as the function | An empty list that the function fills. | Same length as `values`. |

- **Result:** `None`. The function fills `coeffs` with the series terms.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `values` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `values` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `values` is not finite. Remove NaN and infinity.
  - `LengthMismatchError` (also `ValueError`): `coeffs` has a different length than `values`. Make the lengths equal.
- **Example:**

  ```python
  import pyrmathcheb as rc

  values = [0.0, 0.5, 2.0]
  coeffs = [0.0] * 3
  rc.values_to_coeffs(values, coeffs)
  print([round(c, 6) + 0.0 for c in coeffs])
  ```

  The example prints this output:

  ```text
  [0.75, 1.0, 0.25]
  ```
- **Method:** It applies a cosine transform to the values.

### `coeffs_to_values`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `coeffs_to_values(coeffs: Sequence[float], values: MutableSequence[float]) -> None`. The `_f32` form is `coeffs_to_values_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `values` | `MutableSequence[float]` | same as the function | An empty list that the function fills. | Same length as `coeffs`. |

- **Result:** `None`. The function fills `values` with the readings at the points.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` is not finite. Remove NaN and infinity.
  - `LengthMismatchError` (also `ValueError`): `values` has a different length than `coeffs`. Make the lengths equal.
- **Example:**

  ```python
  import pyrmathcheb as rc

  coeffs = [1.0, 0.5, 0.25]
  values = [0.0] * 3
  rc.coeffs_to_values(coeffs, values)
  print([round(v, 6) + 0.0 for v in values])
  ```

  The example prints this output:

  ```text
  [0.75, 0.75, 1.75]
  ```
- **Method:** It reads the series at each point with the Clenshaw method.

### `values_first_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `values_first_to_coeffs(values: Sequence[float], coeffs: MutableSequence[float]) -> None`. The `_f32` form is `values_first_to_coeffs_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Sequence[float]` | same as the function | The readings of the function at the points. | Length 1 to 4097. Each number is finite. |
  | `coeffs` | `MutableSequence[float]` | same as the function | An empty list that the function fills. | Same length as `values`. |

- **Result:** `None`. The function fills `coeffs` with the series terms.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `values` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `values` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `values` is not finite. Remove NaN and infinity.
  - `LengthMismatchError` (also `ValueError`): `coeffs` has a different length than `values`. Make the lengths equal.
- **Example:**

  ```python
  import pyrmathcheb as rc

  values = [0.0, 0.5, 2.0]
  coeffs = [0.0] * 3
  rc.values_first_to_coeffs(values, coeffs)
  print([round(c, 6) + 0.0 for c in coeffs])
  ```

  The example prints this output:

  ```text
  [0.833333, 1.154701, 0.333333]
  ```
- **Method:** It applies a cosine transform for the first-kind points.

### `coeffs_to_values_first`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `coeffs_to_values_first(coeffs: Sequence[float], values: MutableSequence[float]) -> None`. The `_f32` form is `coeffs_to_values_first_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `values` | `MutableSequence[float]` | same as the function | An empty list that the function fills. | Same length as `coeffs`. |

- **Result:** `None`. The function fills `values` with the readings at the points.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` is not finite. Remove NaN and infinity.
  - `LengthMismatchError` (also `ValueError`): `values` has a different length than `coeffs`. Make the lengths equal.
- **Example:**

  ```python
  import pyrmathcheb as rc

  coeffs = [1.0, 0.5, 0.25]
  values = [0.0] * 3
  rc.coeffs_to_values_first(coeffs, values)
  print([round(v, 6) + 0.0 for v in values])
  ```

  The example prints this output:

  ```text
  [0.691987, 0.75, 1.558013]
  ```
- **Method:** It reads the series at each point with the Clenshaw method.

### `eval_series`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `eval_series(coeffs: Sequence[float], x: float) -> float`. The `_f32` form is `eval_series_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `x` | `float` | unit interval | The point. | Finite. The result is accurate from -1 to 1. |

- **Result:** `float`. The value of the series at `x`.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` or `x` is not finite. Remove NaN and infinity.
- **Example:**

  ```python
  import pyrmathcheb as rc

  print(rc.eval_series([0.5, 0.0, 0.5], 0.5))
  ```

  The example prints this output:

  ```text
  0.25
  ```
- **Method:** It uses the Clenshaw method.

### `eval_series_on`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `eval_series_on(interval: tuple[float, float], coeffs: Sequence[float], t: float) -> float`. The `_f32` form is `eval_series_on_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | same as `t` | The range `(a, b)` of the series. | Finite numbers, `a < b`. |
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `t` | `float` | same as the interval | The point. | Finite. The result is accurate from `a` to `b`. |

- **Result:** `float`. The value of the series at `t`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an interval end is not finite, or `b` is not above `a`. Correct the interval.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` or `t` is not finite. Remove NaN and infinity.
- **Example:**

  ```python
  import pyrmathcheb as rc

  interval = (0.0, 2.0)
  series = [1.5, 2.0, 0.5]  # the curve t * t on (0, 2)
  print(rc.eval_series_on(interval, series, 1.5))
  ```

  The example prints this output:

  ```text
  2.25
  ```
- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

### `barycentric_weights_second`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `barycentric_weights_second(out: MutableSequence[float]) -> None`. The `_f32` form is `barycentric_weights_second_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the weights for the second-kind points.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `out` is longer than 4097. Use a shorter list.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.barycentric_weights_second(out)
  print(out)
  ```

  The example prints this output:

  ```text
  [0.5, -1.0, 0.5]
  ```
- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `barycentric_weights_first`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `barycentric_weights_first(out: MutableSequence[float]) -> None`. The `_f32` form is `barycentric_weights_first_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the weights for the first-kind points.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `out` is longer than 4097. Use a shorter list.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.barycentric_weights_first(out)
  print([round(w, 6) for w in out])
  ```

  The example prints this output:

  ```text
  [0.5, -1.0, 0.5]
  ```
- **Method:** It uses the closed formula for the first-kind weights.

### `barycentric_eval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `barycentric_eval(values: Sequence[float], x: float) -> float`. The `_f32` form is `barycentric_eval_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Sequence[float]` | same as the function | The readings at the points, in rising order of the points. | Length 1 to 4097. Each number is finite. |
  | `x` | `float` | unit interval | The point. | Finite. The result is accurate from -1 to 1. |

- **Result:** `float`. The value of the curve at `x`.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `values` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `values` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `values` or `x` is not finite. Remove NaN and infinity.
- **Example:**

  ```python
  import pyrmathcheb as rc

  print(rc.barycentric_eval([0.0, 0.5, 2.0], 0.5))
  ```

  The example prints this output:

  ```text
  1.1249999999999998
  ```
- **Method:** It uses the barycentric formula with the second-kind weights.

### `barycentric_eval_first`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `barycentric_eval_first(values: Sequence[float], x: float) -> float`. The `_f32` form is `barycentric_eval_first_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Sequence[float]` | same as the function | The readings at the points, in rising order of the points. | Length 1 to 4097. Each number is finite. |
  | `x` | `float` | unit interval | The point. | Finite. The result is accurate from -1 to 1. |

- **Result:** `float`. The value of the curve at `x`.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `values` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `values` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `values` or `x` is not finite. Remove NaN and infinity.
- **Example:**

  ```python
  import pyrmathcheb as rc

  print(rc.barycentric_eval_first([0.5, 0.5, 2.0], 0.5))
  ```

  The example prints this output:

  ```text
  1.1830127018922194
  ```
- **Method:** It uses the barycentric formula with the first-kind weights.

### `from_fn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:** `from_fn(f: Callable[[float], float], interval: tuple[float, float], coeffs: MutableSequence[float], work: MutableSequence[float]) -> None`. The `_f32` form is `from_fn_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `Callable[[float], float]` | in: interval units; out: function units | Your function. It takes one float and returns one float. | Finite results. |
  | `interval` | `tuple[float, float]` | same as `t` | The range `(a, b)` of the series. | Finite numbers, `a < b`. |
  | `coeffs` | `MutableSequence[float]` | same as `f` | An empty list that the function fills. | Length 1 to 4097. |
  | `work` | `MutableSequence[float]` | none | A list for working space. | At least as long as `coeffs`. |

- **Result:** `None`. The function fills `coeffs` with the series of `f`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an interval end is not finite, or `b` is not above `a`. Correct the interval.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `SliceTooShortError` (also `ValueError`): `work` is too short. Make it as long as the Inputs table says.
  - Your own exception: if `f` raises an exception, the package raises that exception again. Correct `f`.
- **Example:**

  ```python
  import pyrmathcheb as rc

  coeffs = [0.0] * 3
  work = [0.0] * 3
  rc.from_fn(lambda t: t * t, (0.0, 2.0), coeffs, work)
  print([round(c, 6) + 0.0 for c in coeffs])
  ```

  The example prints this output:

  ```text
  [1.5, 2.0, 0.5]
  ```
- **Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.

### `from_fn_adaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:** `from_fn_adaptive(f: Callable[[float], float], interval: tuple[float, float], tol: float, coeffs: MutableSequence[float], work: MutableSequence[float]) -> int`. The `_f32` form is `from_fn_adaptive_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `Callable[[float], float]` | in: interval units; out: function units | Your function. It takes one float and returns one float. | Finite results. |
  | `interval` | `tuple[float, float]` | same as `t` | The range `(a, b)` of the series. | Finite numbers, `a < b`. |
  | `tol` | `float` | same as `f` | The size of error that you accept. | Finite and above 0. |
  | `coeffs` | `MutableSequence[float]` | same as `f` | An empty list that the function fills. | Length 1 to 4097. |
  | `work` | `MutableSequence[float]` | none | A list for working space. | At least as long as `coeffs`. |

- **Result:** `int`. The number of series terms that the function used. The terms are the start of `coeffs`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an interval end is not finite, or `b` is not above `a`. Correct the interval.
  - `InvalidInputError` (also `ValueError`): `tol` is not finite or is not above 0. Pass a small positive number.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `SliceTooShortError` (also `ValueError`): `work` is too short. Make it as long as the Inputs table says.
  - `NoConvergenceError` (also `ArithmeticError`): the method did not finish. Check the numbers, and try a smaller problem.
  - Your own exception: if `f` raises an exception, the package raises that exception again. Correct `f`.
- **Example:**

  ```python
  import pyrmathcheb as rc

  coeffs = [0.0] * 33
  work = [0.0] * 33
  length = rc.from_fn_adaptive(lambda t: t * t, (0.0, 2.0), 1e-12, coeffs, work)
  print(length)
  print([round(c, 6) + 0.0 for c in coeffs[:length]])
  ```

  The example prints this output:

  ```text
  3
  [1.5, 2.0, 0.5]
  ```
- **Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

### `derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `derivative(interval: tuple[float, float], coeffs: Sequence[float], out: MutableSequence[float]) -> None`. The `_f32` form is `derivative_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | same as `t` | The range `(a, b)` of the series. | Finite numbers, `a < b`. |
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the series of the slope. Give `out` the same length as `coeffs`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an interval end is not finite, or `b` is not above `a`. Correct the interval.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` is not finite. Remove NaN and infinity.
  - `LengthMismatchError` (also `ValueError`): `out` has a different length than `coeffs`. Make the lengths equal.
- **Example:**

  ```python
  import pyrmathcheb as rc

  interval = (0.0, 2.0)
  series = [1.5, 2.0, 0.5]  # the curve t * t on (0, 2)
  out = [0.0] * 3
  rc.derivative(interval, series, out)
  print([round(c, 6) + 0.0 for c in out])
  ```

  The example prints this output:

  ```text
  [2.0, 2.0, 0.0]
  ```
- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `derivative_at`

- **In plain words:** Tells you the slope of a curve at one point of your interval. Use it when you need one slope and not a whole series.
- **Call:** `derivative_at(interval: tuple[float, float], coeffs: Sequence[float], t: float) -> float`. The `_f32` form is `derivative_at_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | same as `t` | The range `(a, b)` of the series. | Finite numbers, `a < b`. |
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `t` | `float` | same as the interval | The point. | Finite. The result is accurate from `a` to `b`. |

- **Result:** `float`. The slope of the curve at `t`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an interval end is not finite, or `b` is not above `a`. Correct the interval.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` or `t` is not finite. Remove NaN and infinity.
- **Example:**

  ```python
  import pyrmathcheb as rc

  interval = (0.0, 2.0)
  series = [1.5, 2.0, 0.5]  # the curve t * t on (0, 2)
  print(rc.derivative_at(interval, series, 1.5))
  ```

  The example prints this output:

  ```text
  3.0
  ```
- **Method:** It differentiates the series, then reads the result with the Clenshaw method.

### `derivative_n`

- **In plain words:** Gives the series of the slope of a slope, and so on, m times. Use it when you need a higher derivative.
- **Call:** `derivative_n(interval: tuple[float, float], coeffs: Sequence[float], m: int, out: MutableSequence[float]) -> None`. The `_f32` form is `derivative_n_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | same as `t` | The range `(a, b)` of the series. | Finite numbers, `a < b`. |
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `m` | `int` | none | The number of times to take the slope. | 0 to 256. |
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the series of the m-th slope. Give `out` the same length as `coeffs`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an interval end is not finite, or `b` is not above `a`. Correct the interval.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `TooLargeError` (also `ValueError`): the order or the degree is above 256. Use fewer terms.
  - `LengthMismatchError` (also `ValueError`): `out` has a different length than `coeffs`. Make the lengths equal.
- **Example:**

  ```python
  import pyrmathcheb as rc

  interval = (0.0, 2.0)
  series = [1.5, 2.0, 0.5]  # the curve t * t on (0, 2)
  out = [0.0] * 3
  rc.derivative_n(interval, series, 2, out)
  print([round(c, 6) + 0.0 for c in out])
  ```

  The example prints this output:

  ```text
  [2.0, 0.0, 0.0]
  ```
- **Method:** It applies the derivative rule for Chebyshev series m times.

### `integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `integral(interval: tuple[float, float], coeffs: Sequence[float], out: MutableSequence[float]) -> None`. The `_f32` form is `integral_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | same as `t` | The range `(a, b)` of the series. | Finite numbers, `a < b`. |
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the series of the area function, that is zero at `a`. Give `out` one more entry than `coeffs`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an interval end is not finite, or `b` is not above `a`. Correct the interval.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` is not finite. Remove NaN and infinity.
  - `LengthMismatchError` (also `ValueError`): `out` has a different length than `coeffs`. Make the lengths equal.
- **Example:**

  ```python
  import pyrmathcheb as rc

  interval = (0.0, 2.0)
  series = [1.5, 2.0, 0.5]  # the curve t * t on (0, 2)
  out = [0.0] * 4
  rc.integral(interval, series, out)
  print([round(c, 6) + 0.0 for c in out])
  ```

  The example prints this output:

  ```text
  [0.833333, 1.25, 0.5, 0.083333]
  ```
- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `definite_integral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `definite_integral(interval: tuple[float, float], coeffs: Sequence[float]) -> float`. The `_f32` form is `definite_integral_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | same as `t` | The range `(a, b)` of the series. | Finite numbers, `a < b`. |
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |

- **Result:** `float`. The area under the curve from `a` to `b`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an interval end is not finite, or `b` is not above `a`. Correct the interval.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` is not finite. Remove NaN and infinity.
- **Example:**

  ```python
  import pyrmathcheb as rc

  interval = (0.0, 2.0)
  series = [1.5, 2.0, 0.5]  # the curve t * t on (0, 2)
  print(rc.definite_integral(interval, series))
  ```

  The example prints this output:

  ```text
  2.6666666666666665
  ```
- **Method:** It adds the known area of each even term and scales by the half width.

### `integral_between`

- **In plain words:** Tells you the area under a curve between two points that you choose. Use it when you need only a part of the interval.
- **Call:** `integral_between(interval: tuple[float, float], coeffs: Sequence[float], u: float, v: float) -> float`. The `_f32` form is `integral_between_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | same as `t` | The range `(a, b)` of the series. | Finite numbers, `a < b`. |
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `u` | `float` | same as the interval | The start of the range. | Finite. |
  | `v` | `float` | same as the interval | The end of the range. | Finite. |

- **Result:** `float`. The area under the curve from `u` to `v`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an interval end is not finite, or `b` is not above `a`. Correct the interval.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` or `u` or `v` is not finite. Remove NaN and infinity.
- **Example:**

  ```python
  import pyrmathcheb as rc

  interval = (0.0, 2.0)
  series = [1.5, 2.0, 0.5]  # the curve t * t on (0, 2)
  print(rc.integral_between(interval, series, 0.5, 1.5))
  ```

  The example prints this output:

  ```text
  1.0833333333333335
  ```
- **Method:** It integrates the series, then subtracts the value at `u` from the value at `v`.

### `clenshaw_curtis_weights`

- **In plain words:** Gives the weights of an area rule. Multiply each weight with the value at a second-kind point and add the products to get the area on the unit interval.
- **Call:** `clenshaw_curtis_weights(out: MutableSequence[float]) -> None`. The `_f32` form is `clenshaw_curtis_weights_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the weights.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `out` is longer than 4097. Use a shorter list.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.clenshaw_curtis_weights(out)
  print([round(w, 6) for w in out])
  ```

  The example prints this output:

  ```text
  [0.333333, 1.333333, 0.333333]
  ```
- **Method:** It uses the Clenshaw-Curtis rule for the second-kind points.

### `fejer_weights`

- **In plain words:** Gives the weights of an area rule. Multiply each weight with the value at a first-kind point and add the products to get the area on the unit interval.
- **Call:** `fejer_weights(out: MutableSequence[float]) -> None`. The `_f32` form is `fejer_weights_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the weights.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `out` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `out` is longer than 4097. Use a shorter list.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.fejer_weights(out)
  print([round(w, 6) for w in out])
  ```

  The example prints this output:

  ```text
  [0.444444, 1.111111, 0.444444]
  ```
- **Method:** It uses the first rule of Fejer for the first-kind points.

### `series_add`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `series_add(a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`. The `_f32` form is `series_add_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Sequence[float]` | same as the function | The first series. | Length 1 to 4097. Each number is finite. |
  | `b` | `Sequence[float]` | same as the function | The second series. | Length 1 to 4097. Each number is finite. |
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the sum. Give `out` the length of the longer series.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `a` or `b` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `a` or `b` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `a` or `b` is not finite. Remove NaN and infinity.
  - `SliceTooShortError` (also `ValueError`): `out` is too short. Make it as long as the Inputs table says.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.series_add([1.0, 2.0, 3.0], [0.5, 0.5], out)
  print(out)
  ```

  The example prints this output:

  ```text
  [1.5, 2.5, 3.0]
  ```
- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `series_multiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `series_multiply(a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`. The `_f32` form is `series_multiply_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Sequence[float]` | same as the function | The first series. | Length 1 to 4097. Each number is finite. |
  | `b` | `Sequence[float]` | same as the function | The second series. | Length 1 to 4097. Each number is finite. |
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the product. Give `out` the length of `a` plus the length of `b` minus 1. Terms that do not fit are dropped.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `a` or `b` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `a` or `b` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `a` or `b` is not finite. Remove NaN and infinity.
  - `TooLargeError` (also `ValueError`): `out` is longer than 4097. Use a shorter list.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.series_multiply([1.0, 1.0], [1.0, 1.0], out)
  print(out)
  ```

  The example prints this output:

  ```text
  [1.5, 2.0, 0.5]
  ```
- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `series_multiply_x`

- **In plain words:** Multiplies a series by the point `x` itself. Use it to build a series term by term.
- **Call:** `series_multiply_x(coeffs: Sequence[float], out: MutableSequence[float]) -> None`. The `_f32` form is `series_multiply_x_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the series of `x` times the curve. Give `out` one more entry than `coeffs`.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` is not finite. Remove NaN and infinity.
  - `SliceTooShortError` (also `ValueError`): `out` is too short. Make it as long as the Inputs table says.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 4
  rc.series_multiply_x([1.0, 2.0, 3.0], out)
  print(out)
  ```

  The example prints this output:

  ```text
  [1.0, 2.5, 1.0, 1.5]
  ```
- **Method:** It uses the rule that x times a Chebyshev term is half the sum of two neighbour terms.

### `series_from_monomial`

- **In plain words:** Turns a power series (a polynomial in `x`) into a Chebyshev series on the unit interval. Use it when you start from a plain polynomial.
- **Call:** `series_from_monomial(a: Sequence[float], out: MutableSequence[float]) -> None`. The `_f32` form is `series_from_monomial_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Sequence[float]` | none | The terms of a power series: a[0] + a[1] x + a[2] x squared and so on. | Length 1 to 4097. Each number is finite. |
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |

- **Result:** `None`. The function fills `out` with the Chebyshev series. Give `out` the same length as `a`.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `a` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `a` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `a` is not finite. Remove NaN and infinity.
  - `LengthMismatchError` (also `ValueError`): `out` has a different length than `a`. Make the lengths equal.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  rc.series_from_monomial([0.0, 0.0, 1.0], out)
  print(out)
  ```

  The example prints this output:

  ```text
  [0.5, 0.0, 0.5]
  ```
- **Method:** It changes each power of x into Chebyshev terms with the three-term rule.

### `series_to_monomial`

- **In plain words:** Turns a Chebyshev series on the unit interval into a power series. Use it when you need plain polynomial terms. Large series lose accuracy.
- **Call:** `series_to_monomial(coeffs: Sequence[float], out: MutableSequence[float], work: MutableSequence[float]) -> None`. The `_f32` form is `series_to_monomial_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `out` | `MutableSequence[float]` | see Result | An empty list that the function fills. | Length 1 to 4097. |
  | `work` | `MutableSequence[float]` | none | A list for working space. | At least twice the length of `coeffs`. |

- **Result:** `None`. The function fills `out` with the power series. Give `out` the same length as `coeffs`.
- **Errors:**
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` is not finite. Remove NaN and infinity.
  - `LengthMismatchError` (also `ValueError`): `out` has a different length than `coeffs`. Make the lengths equal.
  - `SliceTooShortError` (also `ValueError`): `work` is too short. Make it as long as the Inputs table says.
- **Example:**

  ```python
  import pyrmathcheb as rc

  out = [0.0] * 3
  work = [0.0] * 6
  rc.series_to_monomial([0.5, 0.0, 0.5], out, work)
  print(out)
  ```

  The example prints this output:

  ```text
  [0.0, 0.0, 1.0]
  ```
- **Method:** It expands each Chebyshev term with the three-term rule.

### `roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `roots(interval: tuple[float, float], coeffs: Sequence[float], out: MutableSequence[float], work: MutableSequence[float]) -> int`. The `_f32` form is `roots_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `interval` | `tuple[float, float]` | same as `t` | The range `(a, b)` of the series. | Finite numbers, `a < b`. |
  | `coeffs` | `Sequence[float]` | same as the function | The series: the list of Chebyshev coefficients. | Length 1 to 4097. Each number is finite. |
  | `out` | `MutableSequence[float]` | same as the interval | An empty list that the function fills. | At least d entries, where d is the degree. |
  | `work` | `MutableSequence[float]` | none | A list for working space. | At least d times d plus 2 times d entries, where d is the degree. |

- **Result:** `int`. The number of real roots. The roots are the start of `out`, in rising order, in the units of the interval.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an interval end is not finite, or `b` is not above `a`. Correct the interval.
  - `EmptySliceError` (also `ValueError`): `coeffs` is empty. Pass at least one number.
  - `TooLargeError` (also `ValueError`): `coeffs` is longer than 4097. Use a shorter list.
  - `InvalidInputError` (also `ValueError`): a number in `coeffs` is not finite. Remove NaN and infinity.
  - `TooLargeError` (also `ValueError`): the order or the degree is above 256. Use fewer terms.
  - `SliceTooShortError` (also `ValueError`): `out` or `work` is too short. Make it as long as the Inputs table says.
  - `NoConvergenceError` (also `ArithmeticError`): the method did not finish. Check the numbers, and try a smaller problem.
- **Example:**

  ```python
  import pyrmathcheb as rc

  series = [-0.5, 2.0, 0.5]  # the curve t * t - 2 on (0, 2)
  out = [0.0] * 2
  work = [0.0] * 8
  count = rc.roots((0.0, 2.0), series, out, work)
  print(count, [round(r, 6) + 0.0 for r in out[:count]])
  ```

  The example prints this output:

  ```text
  1 [1.414214]
  ```
- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `hessenberg_eigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `hessenberg_eigenvalues(h: MutableSequence[float], n: int, re: MutableSequence[float], im: MutableSequence[float]) -> None`. The `_f32` form is `hessenberg_eigenvalues_f32`, with the same call.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h` | `MutableSequence[float]` | none | The square table, row by row. The function changes it. | n times n numbers. Finite on and above the first lower diagonal. |
  | `n` | `int` | none | The size of the table. | 1 to 256. |
  | `re` | `MutableSequence[float]` | none | An empty list for the real parts. | Length n. |
  | `im` | `MutableSequence[float]` | none | An empty list for the imaginary parts. | Length n. |

- **Result:** `None`. The function fills `re` and `im` with the eigenvalues.
- **Errors:**
  - `TooLargeError` (also `ValueError`): the order or the degree is above 256. Use fewer terms.
  - `LengthMismatchError` (also `ValueError`): `re` or `im` has a different length than `n`. Make the lengths equal.
  - `InvalidInputError` (also `ValueError`): a number in `h` is not finite. Remove NaN and infinity.
  - `NoConvergenceError` (also `ArithmeticError`): the method did not finish. Check the numbers, and try a smaller problem.
- **Example:**

  ```python
  import pyrmathcheb as rc

  h = [2.0, 1.0, 0.0, 3.0]
  re = [0.0] * 2
  im = [0.0] * 2
  rc.hessenberg_eigenvalues(h, 2, re, im)
  print(sorted(re), im)
  ```

  The example prints this output:

  ```text
  [2.0, 3.0] [0.0, 0.0]
  ```
- **Method:** It uses the shifted QR method.

## Errors

All numeric errors have the base class `ChebError`. Each class also has a built-in base class, so `except ValueError` works too.

| Exception | Built-in base class | Cause |
|---|---|---|
| `InvalidInputError` | `ValueError` | An input value is not valid. |
| `TooLargeError` | `ValueError` | A length or an order is above the limit. |
| `LengthMismatchError` | `ValueError` | Two lengths must be equal and are not. |
| `SliceTooShortError` | `ValueError` | A list is too short. |
| `EmptySliceError` | `ValueError` | A list is empty. |
| `NoConvergenceError` | `ArithmeticError` | A method did not finish. |
| `NullPointerError` | `ValueError` | A null pointer has a positive length. |
| `PanicError` | none | The library caught an internal fault. |
| `UnknownError` | none | The error kind is unknown. |

The import raises `LibraryNotFoundError`, a subclass of `OSError`, if the package cannot load its library. If your own function raises an exception, the package raises that exception again.

An error object has these attributes:

- `kind_name`: the kind as text, for example `too_large`.
- `name`: the name of the input that is wrong.
- `reason`: a short text that says what is wrong. It can be empty.
- `expected` and `found`: two lengths, when the error is about lengths. Else `None`.
- `index`: the position of the wrong number, when the error names one. Else `None`.
- `expected_value` and `found_value`: two numbers, when the error compares numbers. Else `None`.
- `kind` and `status`: the numeric codes.

```python
import pyrmathcheb as rc

try:
    rc.chebyshev_points_first([0.0] * 5000)
except rc.TooLargeError as error:
    print(error.name, error.expected, error.found)
except ValueError as error:
    print("other value error:", error)
```

The example prints this output:

```text
out 4097 5000
```

## Number types

- Every number is a Python `float`. Integers are accepted where a float is wanted.
- An input list accepts any sequence of floats. A fill-in list must be a mutable sequence, such as a list.
- You choose the length of each fill-in list.
- The largest list length is 4097. The largest order is 256.
- An `_f32` function rounds its inputs to `f32`. It returns Python floats that hold the `f32` values.

## Accuracy

The validation report has 42 entries (21 routines, each in `f64` and `f32`) and 3047 test rows.
Each row compares a result of the Rust core with a reference value that has 60 digits.
The report gives the largest error divided by the allowed error. A value of at most 1 passes. The largest value is 0.6723.
These are measured results on the test rows. They are not error guarantees for all inputs.

Read the [validation report](https://github.com/ricemath/ricemath-cheb/blob/main/docs/validation-report.json).

## Release notes

Newest first. Only changes that a Python user can see are here. Read the [full change log](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.d/_frame.md).

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-11)

- First release on PyPI.
- A Python package that calls the C library through `ctypes`.
- A checked example and notes in [docs/python.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/python.md).

## Help

If you find an error or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

## Best polynomial (Remez method)

`minimax(f, interval, coeffs, work, tol=1e-3, max_iter=60)` fills `coeffs` (degree + 1 Chebyshev coefficients) in place and returns `Minimax(levelled_error, max_error, iterations, status)`. `minimax_weighted(f, w, interval, coeffs, work, ...)` takes a weight. `minimax_work_len(degree)` gives the length of `work` (degree 0 to 50). Each has an `_f32` form. An exception in `f` is raised again after the C call.

## Technical notes

The compiled pyo3 module does not have these functions yet; the ctypes layer serves them.

Other checks use exact calculations and numpy in `float64`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number types

The plain name selects its number type from the real inputs. Output buffers and
integer sizes do not select the type. Python `float` inputs use the same plain
backend and result bits as before. Existing explicit `_f32` names still work.

An `int` or `fractions.Fraction` selects the ratio form when the table has one.
A `float` beside it selects the plain form. Each integer must fit exactly in a
Python float. This rule also applies to a fraction with denominator one.
Ratio components must fit signed 64 bit integers when the C ratio form is used.
`2**53 + 1` raises an error. `bool` inputs are refused. A fraction with denominator
zero raises `ZeroDivisionError` when you construct it.

```python
from fractions import Fraction
import pyrmathcheb as rc

print(rc.eval_series([1.0, 2.0], 0.5))
print(rc.eval_series([1, 2], 0))
print(rc.eval_series([Fraction(1), Fraction(2)], Fraction(1, 2)))
```

The example prints this output:

```text
2.0
1.0
2.0
```

If the user has imported NumPy, real inputs that are all `numpy.float32` select
the existing `_f32` backend. The package does not import NumPy. The result is a
Python float that holds the single precision result. Values above the finite
single precision range raise `OverflowError` during checked conversion.

```python
import pyrmathcheb as rc

print(rc.eval_series_f32([1.0, 2.0], 0.5))
# With NumPy already imported as np, the same call is:
# rc.eval_series([np.float32(1), np.float32(2)], np.float32(0.5))
```

The example prints this output:

```text
2.0
```

<!-- generated number forms: begin -->

The following forms are not available:

- `barycentric_derivative`, `barycentric_derivative_first`, `series_quotient`, `series_compose`, `series_extrema`: the present Python binding has no plain callable for these functions.
- `from_fn_adaptive`: ratio and integer inputs use checked conversion to the plain backend. The C header has no callback ratio entry point.
- The rows marked `-` in the [number forms table](https://github.com/ricemath/ricemath-cheb/blob/main/docs/number-forms.tsv) have no separate ratio or integer form. Their lists and intervals accept checked integers in the plain form. Fractions need a ratio form.
- `hessenberg_eigenvalues` uses its explicit `_f32` name. Its matrix is both input and output, so its contents cannot select a form.
- Points, weights and work lengths have no real input with which to select a type. Use the existing `_f32` name for single precision points and weights.
- No row in this table has an exact ratio result. All present ratio results are rounded Python floats.

<!-- generated number forms: end -->
