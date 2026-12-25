//! Python extension module `pyrmathcheb._native_pyo3` over the `ricemath-cheb` crate.
//!
//! This file holds the error classes, the error mapping and the argument conversion. The classes
//! have the names, the bases and the fields of `python/pyrmathcheb/_errors.py`. [`status_error`] and
//! [`core_error`] give the class that the ctypes layer raises for the same C status.
//!
//! The functions are in one file for each source module of the ctypes package: `native.rs` for
//! `_native.py` and `functions.rs` for `_functions.py`.
mod keep;
use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyFloat, PyList, PyMemoryView, PyType};
use ricemath_cheb::Error;

/// Make the f64 and the f32 Python function of one generic function.
///
/// Each argument is a positional-or-keyword parameter without a default, as in the ctypes layer.
macro_rules! twin {
    ($inner:ident => $f64:ident, $f32:ident ($($arg:ident),*)) => {
        #[doc = concat!("The f64 form of `", stringify!($f64), "`. Same signature as the ctypes layer.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),*))]
        fn $f64(py: Python<'_>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $inner::<f64>(py, $($arg),*)
        }
        #[doc = concat!("The f32 form of `", stringify!($f64), "`. Same signature as the ctypes layer.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),*))]
        fn $f32(py: Python<'_>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $inner::<f32>(py, $($arg),*)
        }
    };
}

/// Make two functions with optional independent sample uncertainties.
macro_rules! twin_optional {
    ($inner:ident => $f64:ident, $f32:ident ($($arg:ident),*)) => {
        #[pyfunction]
        #[pyo3(signature = ($($arg),*, std_dev=None))]
        fn $f64(py: Python<'_>, $($arg: &Bound<'_, PyAny>),*, std_dev: Option<&Bound<'_, PyAny>>) -> PyResult<Py<PyAny>> {
            $inner::<f64>(py, $($arg),*, std_dev)
        }
        #[pyfunction]
        #[pyo3(signature = ($($arg),*, std_dev=None))]
        fn $f32(py: Python<'_>, $($arg: &Bound<'_, PyAny>),*, std_dev: Option<&Bound<'_, PyAny>>) -> PyResult<Py<PyAny>> {
            $inner::<f32>(py, $($arg),*, std_dev)
        }
    };
}

/// Add the named functions to the module.
macro_rules! add_all {
    ($m:ident, $($name:ident),* $(,)?) => {
        $($m.add_function(wrap_pyfunction!($name, $m)?)?;)*
    };
}

mod functions;
mod native;
mod uncertainty;

/// A scalar type of the module: `f64` for the plain names, `f32` for the names with `_f32`.
pub trait Scalar: Element + ricemath_cheb::Float + Copy + Send + Sync + 'static {
    /// Round a Python float to this type (the nearest value), as a ctypes scalar does.
    #[must_use]
    fn from_py(value: f64) -> Self {
        <Self as ricemath_cheb::Float>::from_f64(value)
    }
    /// The value as a Python float (exact).
    #[must_use]
    fn to_py(self) -> f64 {
        <Self as ricemath_cheb::Float>::to_f64(self)
    }
    /// Not a number: the value that a failed callback returns.
    #[must_use]
    fn not_a_number() -> Self {
        Self::from_py(f64::NAN)
    }
}

impl Scalar for f64 {}

impl Scalar for f32 {}

/// Read a slice argument.
///
/// An object with the buffer protocol must have the item format of `T` (`d` or `f`); another
/// format raises `TypeError`. Any other object is read as a sequence of floats, as ctypes does.
///
/// # Errors
/// `TypeError` for a wrong buffer format or an item that is not a float.
pub fn read<T: Scalar>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(obj) {
        return buffer.to_vec(obj.py());
    }
    if PyMemoryView::from(obj).is_ok() {
        return Err(PyTypeError::new_err(format!(
            "buffer item format is not that of {}",
            core::any::type_name::<T>()
        )));
    }
    obj.try_iter()?
        .map(|item| item?.extract::<f64>().map(T::from_py))
        .collect()
}

/// Write `data` back into a slice argument: a writable buffer or a mutable sequence.
///
/// # Errors
/// The error of the buffer copy or of the item assignment.
pub fn write_back<T: Scalar>(obj: &Bound<'_, PyAny>, data: &[T]) -> PyResult<()> {
    if let Ok(buffer) = PyBuffer::<T>::get(obj) {
        return buffer.copy_from_slice(obj.py(), data);
    }
    for (index, value) in data.iter().enumerate() {
        obj.set_item(index, value.to_py())?;
    }
    Ok(())
}

/// Read a scalar argument.
///
/// # Errors
/// `TypeError` for an object that is not a float.
pub fn value<T: Scalar>(obj: &Bound<'_, PyAny>) -> PyResult<T> {
    obj.extract::<f64>().map(T::from_py)
}

/// Read an interval argument: a sequence of two floats `(a, b)`.
///
/// # Errors
/// `TypeError` when the object does not hold exactly two floats.
pub fn interval<T: Scalar>(obj: &Bound<'_, PyAny>) -> PyResult<(T, T)> {
    let values = read::<T>(obj)?;
    match values.as_slice() {
        [a, b] => Ok((*a, *b)),
        _ => Err(PyTypeError::new_err("interval must be two floats (a, b)")),
    }
}

/// A Python float for a scalar result.
#[must_use]
pub fn float<T: Scalar>(py: Python<'_>, v: T) -> Py<PyAny> {
    PyFloat::new(py, v.to_py()).into_any().unbind()
}

/// The Python source of the error classes. Same names, bases and fields as `_errors.py`.
const CLASSES_SOURCE: &core::ffi::CStr = cr#"
class ChebError(Exception):
    """Base class. The fields are those of the status code and of the detail struct."""

    def __init__(self, status, kind_name, name, reason, expected=None, found=None,
                 index=None, expected_value=None, found_value=None):
        self.status = status
        self.kind = status & 255
        self.kind_name = kind_name
        self.name = name
        self.reason = reason
        self.position = (status >> 8) - 1 if status >= 256 else None
        self.expected = expected
        self.found = found
        self.index = index
        self.expected_value = expected_value
        self.found_value = found_value
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ChebError, ValueError):
    """Kind 1: an input value is not valid."""


class TooLargeError(ChebError, ValueError):
    """Kind 2: a length or order is too large."""


class LengthMismatchError(ChebError, ValueError):
    """Kind 3: two lengths must be equal and are not."""


class SliceTooShortError(ChebError, ValueError):
    """Kind 4: an array is shorter than the call needs."""


class EmptySliceError(ChebError, ValueError):
    """Kind 5: an array is empty."""


class NoConvergenceError(ChebError, ArithmeticError):
    """Kind 6: a numeric method did not converge."""


class NullPointerError(ChebError, ValueError):
    """Kind 7: a null pointer with a length above zero."""


class PanicError(ChebError):
    """Kind 8: the C library caught a panic."""


class UnknownError(ChebError):
    """Kind 9: an error that the C library cannot name."""


for _cls in (ChebError, InvalidInputError, TooLargeError, LengthMismatchError, SliceTooShortError,
             EmptySliceError, NoConvergenceError, NullPointerError, PanicError, UnknownError):
    _cls.__module__ = "pyrmathcheb._native_pyo3"
del _cls
"#;

/// The class names in the order of [`CLASSES_SOURCE`].
pub const CLASS_NAMES: [&str; 10] = [
    "ChebError",
    "InvalidInputError",
    "TooLargeError",
    "LengthMismatchError",
    "SliceTooShortError",
    "EmptySliceError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The Python module that holds the classes, made once per interpreter.
static CLASSES: PyOnceLock<Py<PyModule>> = PyOnceLock::new();

fn classes(py: Python<'_>) -> PyResult<&Bound<'_, PyModule>> {
    CLASSES
        .get_or_try_init(py, || {
            PyModule::from_code(
                py,
                CLASSES_SOURCE,
                c"pyrmathcheb/_native_pyo3_errors.py",
                c"pyrmathcheb._native_pyo3_errors",
            )
            .map(Bound::unbind)
        })
        .map(|m| m.bind(py))
}

/// The status name of a kind, as `rm_cheb_status_name` of the C library gives it.
#[must_use]
pub fn kind_name(kind: i32) -> &'static str {
    match kind {
        0 => "ok",
        1 => "invalid_input",
        2 => "too_large",
        3 => "length_mismatch",
        4 => "slice_too_short",
        5 => "empty_slice",
        6 => "no_convergence",
        7 => "null_pointer",
        8 => "panic",
        9 => "unknown_error",
        _ => "unknown",
    }
}

/// The class name for a status, as `check` of `_errors.py` selects it.
///
/// Kinds 1 to 8 have their own class. Every other kind gives `UnknownError`.
#[must_use]
pub fn class_name(status: i32) -> &'static str {
    match status & 255 {
        k @ 1..=8 => CLASS_NAMES
            .get(usize::try_from(k).unwrap_or(9))
            .copied()
            .unwrap_or("UnknownError"),
        _ => "UnknownError",
    }
}

/// The detail fields of one error, as the C detail struct holds them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Detail<'a> {
    /// The field name of the core error.
    pub name: &'a str,
    /// The reason of the core error.
    pub reason: &'a str,
    /// The expected size or size limit, if set.
    pub expected: Option<u64>,
    /// The size given by the caller, if set.
    pub found: Option<u64>,
}

/// Make the Python exception for a C status and its detail.
///
/// This is the one mapping function: [`core_error`] calls it, and the functions of the module call
/// it for each error.
///
/// # Errors
/// None: an error while the class is made is returned as the `PyErr` itself.
#[must_use]
pub fn status_error(py: Python<'_>, status: i32, detail: Detail<'_>) -> PyErr {
    let make = || -> PyResult<PyErr> {
        let cls = classes(py)?.getattr(class_name(status))?;
        let args = (
            status,
            kind_name(status & 255),
            detail.name,
            detail.reason,
            detail.expected,
            detail.found,
        );
        Ok(PyErr::from_value(cls.call1(args)?))
    };
    make().unwrap_or_else(|e| e)
}

/// The argument name that the C library uses for the position of a core field name.
fn position_name<'a>(name: &'a str, inputs: &[&str]) -> &'a str {
    if matches!(name, "a" | "b") && inputs.contains(&"interval") {
        "interval"
    } else if inputs.starts_with(&["f", "g"]) && matches!(name, "a" | "b") {
        if name == "a" { "f" } else { "g" }
    } else {
        name
    }
}

/// The C status and the detail of a core error, as the C library makes them.
///
/// `inputs` are the argument names of the call in order. The position of the field name in
/// `inputs` goes into the status, as in the C library.
#[must_use]
pub fn core_status(e: &Error, inputs: &[&str]) -> (i32, Detail<'static>) {
    let size = |n: usize| u64::try_from(n).ok();
    let (kind, name, reason, expected, found) = match *e {
        Error::InvalidInput { name, reason } => (1, name, reason, None, None),
        Error::TooLarge { name, value, max } => (2, name, "", size(max), size(value)),
        Error::LengthMismatch {
            name,
            expected,
            found,
        } => (3, name, "", size(expected), size(found)),
        Error::SliceTooShort {
            name,
            needed,
            found,
        } => (4, name, "", size(needed), size(found)),
        Error::EmptySlice { name } => (5, name, "", None, None),
        Error::NoConvergence { reason } => (6, "", reason, None, None),
        _ => return (9, Detail::default()),
    };
    let wanted = position_name(name, inputs);
    let position = inputs
        .iter()
        .position(|&arg| arg == wanted)
        .and_then(|p| i32::try_from(p + 1).ok())
        .unwrap_or(0);
    let detail = Detail {
        name,
        reason,
        expected,
        found,
    };
    (kind + position * 256, detail)
}

/// Make the Python exception for a core error, with the class of the same C status.
#[must_use]
pub fn core_error(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (status, detail) = core_status(e, inputs);
    status_error(py, status, detail)
}

/// Raise the exception for `status` and its detail. Used by the tests of the mapping.
#[pyfunction]
#[pyo3(name = "_raise_status", signature = (status, name, reason, expected=None, found=None))]
fn raise_status(
    py: Python<'_>,
    status: i32,
    name: &str,
    reason: &str,
    expected: Option<u64>,
    found: Option<u64>,
) -> PyResult<()> {
    Err(status_error(
        py,
        status,
        Detail {
            name,
            reason,
            expected,
            found,
        },
    ))
}

/// Raise the exception for a core error of `kind` (1 to 6) on the argument `coeffs`.
/// Used by the tests of the mapping.
#[pyfunction]
#[pyo3(name = "_raise_core")]
fn raise_core(py: Python<'_>, kind: i32, inputs: &Bound<'_, PyList>) -> PyResult<()> {
    let inputs = inputs
        .iter()
        .map(|item| item.extract::<String>())
        .collect::<PyResult<Vec<String>>>()?;
    let e = match kind {
        1 => Error::InvalidInput {
            name: "coeffs",
            reason: "not finite",
        },
        2 => Error::TooLarge {
            name: "coeffs",
            value: 5000,
            max: 4097,
        },
        3 => Error::LengthMismatch {
            name: "coeffs",
            expected: 3,
            found: 2,
        },
        4 => Error::SliceTooShort {
            name: "coeffs",
            needed: 4,
            found: 1,
        },
        5 => Error::EmptySlice { name: "coeffs" },
        6 => Error::NoConvergence {
            reason: "no convergence",
        },
        _ => {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "kind must be 1 to 6",
            ));
        }
    };
    let names: Vec<&str> = inputs.iter().map(String::as_str).collect();
    Err(core_error(py, &e, &names))
}

/// The module `pyrmathcheb._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let source = classes(m.py())?;
    for name in CLASS_NAMES {
        let cls = source.getattr(name)?.cast_into::<PyType>()?;
        m.add(name, cls)?;
    }
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core, m)?)?;
    native::register(m)?;
    functions::register(m)?;
    uncertainty::register(m)?;
    Ok(())
}
