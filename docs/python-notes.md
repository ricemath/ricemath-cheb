# pyrmathcheb: notes for Python users

## Number types

The plain functions take Python floats and integers.
They calculate in double precision (f64) and return a Python `float`.
A string causes `TypeError`.
Each function with the suffix `_f32` rounds its inputs to single precision.
It also returns a Python `float`, with the value of the f32 result.

```python
import pyrmathcheb as rc

interval = (0.0, 2.0)
series = [1.0, 0.5, 0.25]
print(rc.eval_series_on(interval, series, 1.5))
print(rc.eval_series_on(interval, series, 1))
print(rc.eval_series_on_f32(interval, series, 0.1))
```

## Sequences and buffers

An input array can be a list or a tuple of floats.
An output array must be a mutable sequence, such as a list.
A tuple as an output array raises `TypeError`.
The function fills the output array in place and returns `None`.
You give the size of each output array and each work array.
The largest array length is 4097 and the largest order is 256.
`roots` and `from_fn_adaptive` return the number of valid leading output elements.

The compiled module also reads an object with the buffer protocol.
The item format must be `d` for f64 and `f` for f32.
An `array.array` and a `memoryview` work.
Another item format raises `TypeError`.

```python
import array
import pyrmathcheb as rc

out = array.array("d", [0.0] * 5)
rc.chebyshev_points_second(out)
print(list(out))
```

## NaN and infinity

An input that is NaN or infinite is not permitted.
The function raises `InvalidInputError`.
A callback that returns NaN also raises `InvalidInputError`, with the name `f`.

```python
import math
import pyrmathcheb as rc

try:
    rc.eval_series([1.0, 0.5], math.nan)
except rc.InvalidInputError as error:
    print(error)
```

## Exceptions

`ChebError` is the base class of all numeric errors.
Each class is for one error kind of the C library.
Each error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
The status code is the kind plus 256 times the zero-based argument position plus one.
The code has no position when it is less than 256.

| Exception | Kind | Also a subclass of |
|---|---|---|
| `InvalidInputError` | 1 | `ValueError` |
| `TooLargeError` | 2 | `ValueError` |
| `LengthMismatchError` | 3 | `ValueError` |
| `SliceTooShortError` | 4 | `ValueError` |
| `EmptySliceError` | 5 | `ValueError` |
| `NoConvergenceError` | 6 | `ArithmeticError` |
| `NullPointerError` | 7 | `ValueError` |
| `PanicError` | 8 | none |
| `UnknownError` | 9 | none |

`LibraryNotFoundError` is a subclass of `OSError`.
The import raises it when the C library file is missing.
If your Python callback raises an exception, the package raises that exception again after the call.

```python
import pyrmathcheb as rc

try:
    rc.eval_series([], 0.0)
except rc.ChebError as error:
    print(error.status, error.kind_name, error.position, error.name)
```

## Keyword arguments and defaults

Each parameter takes a position or a keyword.
No parameter has a default value.
The names are those of the Rust functions, for example `interval`, `coeffs` and `t`.

```python
import pyrmathcheb as rc

print(rc.eval_series_on(interval=(0.0, 2.0), coeffs=[1.0, 0.5], t=1.5))
```

## Threads and the GIL

The compiled module releases the GIL while the Rust code calculates.
`from_fn` and `from_fn_adaptive` keep the GIL.
They call your Python function for each point.
The `ctypes` layer also releases the GIL during a C call.
Use separate output arrays and work arrays for calls that run at the same time.
Do not change an input sequence while another thread reads it.

## The compiled module and the ctypes layer

A wheel has two layers.
`import pyrmathcheb` uses the compiled module `pyrmathcheb._native_pyo3` when it is present.
Else it uses the `ctypes` layer.
The names, the signatures, the error classes and the messages are the same in the two layers.
A source checkout has no compiled module.
The `__module__` of a function shows the layer in use.

```python
import pyrmathcheb as rc

print(rc.eval_series.__module__)
assert rc.eval_series.__module__ in {"pyrmathcheb._native_pyo3", "pyrmathcheb._functions"}
```

## Differences from the Rust API

- Python has no generic type.
  The plain name is f64 and the name with `_f32` is f32.
- An interval is a tuple `(a, b)`.
  Rust has the type `Interval`.
- A Rust function writes into a slice that you pass.
  The Python function writes into a mutable sequence in the same way.
- A Rust function returns a `Result`.
  The Python function raises an exception.
- `roots` and `from_fn_adaptive` return a Python `int`.
  Rust returns a `usize`.

## Source package and free-threaded Python

The source package holds the Rust sources and no built C library.
The module `_native_pyo3` links the `capi` crate and keeps every C function in its own file (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), so the ctypes layer loads that file as its last choice.
The free-threaded wheels for Python 3.14t use `--no-default-features --features free-threaded`, which turns off abi3 and marks the module as safe without the GIL; the workflow `wheels.yml` builds both packages under the names `extra-sdist` and `extra-freethreaded-*`.
