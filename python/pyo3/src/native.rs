//! The functions of the ctypes source module `pyrmathcheb/_native.py` (the table `_SPEC`).
//!
//! Each function has the name, the parameter names and the f64 and f32 forms of the ctypes
//! layer. Output arrays are filled in place. The math runs with the GIL released.
use pyo3::prelude::*;
use ricemath_cheb::{Error, Interval};

use crate::{Scalar, core_error, float, interval, read, value, write_back};

/// Run `f` on the output array `out` without the GIL, then write `out` back.
pub(crate) fn run_out<T: Scalar>(
    py: Python<'_>,
    out: &Bound<'_, PyAny>,
    inputs: &[&str],
    f: impl FnOnce(&mut [T]) -> Result<(), Error> + Send,
) -> PyResult<Py<PyAny>> {
    let mut o = read::<T>(out)?;
    py.detach(|| f(&mut o))
        .map_err(|e| core_error(py, &e, inputs))?;
    write_back(out, &o)?;
    Ok(py.None())
}

/// Run `f` on the input array `input` and the output array `out` without the GIL.
pub(crate) fn run_in_out<T: Scalar>(
    py: Python<'_>,
    input: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    inputs: &[&str],
    f: impl FnOnce(&[T], &mut [T]) -> Result<(), Error> + Send,
) -> PyResult<Py<PyAny>> {
    let c = read::<T>(input)?;
    run_out(py, out, inputs, |o| f(&c, o))
}

/// Run `f` that gives one scalar result without the GIL.
pub(crate) fn run_value<T: Scalar>(
    py: Python<'_>,
    inputs: &[&str],
    f: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<Py<PyAny>> {
    let r = py.detach(f).map_err(|e| core_error(py, &e, inputs))?;
    Ok(float(py, r))
}

fn points_first<T: Scalar>(py: Python<'_>, out: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    run_out(
        py,
        out,
        &["out"],
        ricemath_cheb::chebyshev_points_first::<T>,
    )
}

fn points_second<T: Scalar>(py: Python<'_>, out: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    run_out(
        py,
        out,
        &["out"],
        ricemath_cheb::chebyshev_points_second::<T>,
    )
}

fn eval_series_t<T: Scalar>(
    py: Python<'_>,
    coeffs: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
    std_dev: Option<&Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    if let Some(sd) = std_dev {
        return crate::uncertainty::eval_optional::<T>(py, coeffs, x, sd);
    }
    let c = read::<T>(coeffs)?;
    let x = value::<T>(x)?;
    run_value(py, &["coeffs", "x", "out"], || {
        ricemath_cheb::eval_series(&c, x)
    })
}

fn eval_series_on_t<T: Scalar>(
    py: Python<'_>,
    iv: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (a, b) = interval::<T>(iv)?;
    let c = read::<T>(coeffs)?;
    let t = value::<T>(t)?;
    run_value(py, &["interval", "coeffs", "t", "out"], || {
        ricemath_cheb::eval_series_on(Interval::new(a, b)?, &c, t)
    })
}

fn derivative_t<T: Scalar>(
    py: Python<'_>,
    iv: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (a, b) = interval::<T>(iv)?;
    run_in_out(py, coeffs, out, &["interval", "coeffs", "out"], |c, o| {
        ricemath_cheb::derivative(Interval::new(a, b)?, c, o)
    })
}

fn integral_t<T: Scalar>(
    py: Python<'_>,
    iv: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (a, b) = interval::<T>(iv)?;
    run_in_out(py, coeffs, out, &["interval", "coeffs", "out"], |c, o| {
        ricemath_cheb::integral(Interval::new(a, b)?, c, o)
    })
}

fn definite_integral_t<T: Scalar>(
    py: Python<'_>,
    iv: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (a, b) = interval::<T>(iv)?;
    let c = read::<T>(coeffs)?;
    run_value(py, &["interval", "coeffs", "out"], || {
        ricemath_cheb::definite_integral(Interval::new(a, b)?, &c)
    })
}

fn series_add_t<T: Scalar>(
    py: Python<'_>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let a = read::<T>(a)?;
    run_in_out(py, b, out, &["a", "b", "out"], |b, o| {
        ricemath_cheb::series_add(&a, b, o)
    })
}

fn series_multiply_t<T: Scalar>(
    py: Python<'_>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let a = read::<T>(a)?;
    run_in_out(py, b, out, &["a", "b", "out"], |b, o| {
        ricemath_cheb::series_multiply(&a, b, o)
    })
}

fn hessenberg_t<T: Scalar>(
    py: Python<'_>,
    h: &Bound<'_, PyAny>,
    n: &Bound<'_, PyAny>,
    re: &Bound<'_, PyAny>,
    im: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let mut hv = read::<T>(h)?;
    let n = n.extract::<usize>()?;
    let mut rv = read::<T>(re)?;
    let mut iv = read::<T>(im)?;
    py.detach(|| ricemath_cheb::hessenberg_eigenvalues(&mut hv, n, &mut rv, &mut iv))
        .map_err(|e| core_error(py, &e, &["h", "n", "re", "im"]))?;
    write_back(h, &hv)?;
    write_back(re, &rv)?;
    write_back(im, &iv)?;
    Ok(py.None())
}

twin!(points_first => chebyshev_points_first, chebyshev_points_first_f32 (out));
twin!(points_second => chebyshev_points_second, chebyshev_points_second_f32 (out));
twin_optional!(eval_series_t => eval_series, eval_series_f32 (coeffs, x));
twin!(eval_series_on_t => eval_series_on, eval_series_on_f32 (interval, coeffs, t));
twin!(derivative_t => derivative, derivative_f32 (interval, coeffs, out));
twin!(integral_t => integral, integral_f32 (interval, coeffs, out));
twin!(definite_integral_t => definite_integral, definite_integral_f32 (interval, coeffs));
twin!(series_add_t => series_add, series_add_f32 (a, b, out));
twin!(series_multiply_t => series_multiply, series_multiply_f32 (a, b, out));
twin!(hessenberg_t => hessenberg_eigenvalues, hessenberg_eigenvalues_f32 (h, n, re, im));

/// Add the functions of this module to `m`.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_all!(
        m,
        chebyshev_points_first,
        chebyshev_points_first_f32,
        chebyshev_points_second,
        chebyshev_points_second_f32,
        eval_series,
        eval_series_f32,
        eval_series_on,
        eval_series_on_f32,
        derivative,
        derivative_f32,
        integral,
        integral_f32,
        definite_integral,
        definite_integral_f32,
        series_add,
        series_add_f32,
        series_multiply,
        series_multiply_f32,
        hessenberg_eigenvalues,
        hessenberg_eigenvalues_f32,
    );
    Ok(())
}
