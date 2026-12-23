//! The functions of the ctypes source module `pyrmathcheb/_functions.py` (the tables `_PART2` and
//! `_CALLBACKS`).
//!
//! Each function has the name, the parameter names and the f64 and f32 forms of the ctypes
//! layer. Output arrays are filled in place. The math without a Python callback runs with the GIL
//! released. The callback functions keep the GIL: they call Python for each point.
use pyo3::prelude::*;
use ricemath_cheb::{Error, Interval, adaptive, algebra, barycentric, calculus, construct};
use ricemath_cheb::{roots as roots_mod, transform};

use crate::native::{run_in_out, run_out, run_value};
use crate::{Scalar, core_error, interval, read, value, write_back};

fn values_to_coeffs_t<T: Scalar>(
    py: Python<'_>,
    values: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    std_dev: Option<&Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    if let Some(sd) = std_dev {
        return crate::uncertainty::optional_transform::<T>(py, values, coeffs, sd, true);
    }
    run_in_out(
        py,
        values,
        coeffs,
        &["values", "coeffs"],
        transform::values_to_coeffs::<T>,
    )
}

fn coeffs_to_values_t<T: Scalar>(
    py: Python<'_>,
    coeffs: &Bound<'_, PyAny>,
    values: &Bound<'_, PyAny>,
    std_dev: Option<&Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    if let Some(sd) = std_dev {
        return crate::uncertainty::optional_transform::<T>(py, coeffs, values, sd, false);
    }
    run_in_out(
        py,
        coeffs,
        values,
        &["coeffs", "values"],
        transform::coeffs_to_values::<T>,
    )
}

fn values_first_to_coeffs_t<T: Scalar>(
    py: Python<'_>,
    values: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    run_in_out(
        py,
        values,
        coeffs,
        &["values", "coeffs"],
        transform::values_first_to_coeffs::<T>,
    )
}

fn coeffs_to_values_first_t<T: Scalar>(
    py: Python<'_>,
    coeffs: &Bound<'_, PyAny>,
    values: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    run_in_out(
        py,
        coeffs,
        values,
        &["coeffs", "values"],
        transform::coeffs_to_values_first::<T>,
    )
}

fn weights_first_t<T: Scalar>(py: Python<'_>, out: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    run_out(
        py,
        out,
        &["out"],
        barycentric::barycentric_weights_first::<T>,
    )
}

fn weights_second_t<T: Scalar>(py: Python<'_>, out: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    run_out(
        py,
        out,
        &["out"],
        barycentric::barycentric_weights_second::<T>,
    )
}

fn bary_eval_t<T: Scalar>(
    py: Python<'_>,
    values: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let v = read::<T>(values)?;
    let x = value::<T>(x)?;
    run_value(py, &["values", "x", "out"], || {
        barycentric::barycentric_eval(&v, x)
    })
}

fn bary_eval_first_t<T: Scalar>(
    py: Python<'_>,
    values: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let v = read::<T>(values)?;
    let x = value::<T>(x)?;
    run_value(py, &["values", "x", "out"], || {
        barycentric::barycentric_eval_first(&v, x)
    })
}

fn roots_t<T: Scalar>(
    py: Python<'_>,
    iv: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (a, b) = interval::<T>(iv)?;
    let c = read::<T>(coeffs)?;
    let mut o = read::<T>(out)?;
    let mut w = read::<T>(work)?;
    let count = py
        .detach(|| roots_mod::roots(Interval::new(a, b)?, &c, &mut o, &mut w))
        .map_err(|e| core_error(py, &e, &["interval", "coeffs", "out", "work", "count"]))?;
    write_back(out, &o)?;
    write_back(work, &w)?;
    Ok(count.into_pyobject(py)?.into_any().unbind())
}

fn multiply_x_t<T: Scalar>(
    py: Python<'_>,
    coeffs: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    run_in_out(
        py,
        coeffs,
        out,
        &["coeffs", "out"],
        algebra::series_multiply_x::<T>,
    )
}

fn from_monomial_t<T: Scalar>(
    py: Python<'_>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    run_in_out(
        py,
        a,
        out,
        &["a", "out"],
        algebra::series_from_monomial::<T>,
    )
}

fn to_monomial_t<T: Scalar>(
    py: Python<'_>,
    coeffs: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let c = read::<T>(coeffs)?;
    let mut o = read::<T>(out)?;
    let mut w = read::<T>(work)?;
    py.detach(|| algebra::series_to_monomial(&c, &mut o, &mut w))
        .map_err(|e| core_error(py, &e, &["coeffs", "out", "work"]))?;
    write_back(out, &o)?;
    write_back(work, &w)?;
    Ok(py.None())
}

fn derivative_at_t<T: Scalar>(
    py: Python<'_>,
    iv: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (a, b) = interval::<T>(iv)?;
    let c = read::<T>(coeffs)?;
    let t = value::<T>(t)?;
    run_value(py, &["interval", "coeffs", "t", "out"], || {
        calculus::derivative_at(Interval::new(a, b)?, &c, t)
    })
}

fn derivative_n_t<T: Scalar>(
    py: Python<'_>,
    iv: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (a, b) = interval::<T>(iv)?;
    let c = read::<T>(coeffs)?;
    let m = m.extract::<usize>()?;
    run_out(py, out, &["interval", "coeffs", "m", "out"], |o| {
        calculus::derivative_n(Interval::new(a, b)?, &c, m, o)
    })
}

fn integral_between_t<T: Scalar>(
    py: Python<'_>,
    iv: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    u: &Bound<'_, PyAny>,
    v: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (a, b) = interval::<T>(iv)?;
    let c = read::<T>(coeffs)?;
    let u = value::<T>(u)?;
    let v = value::<T>(v)?;
    run_value(py, &["interval", "coeffs", "u", "v", "out"], || {
        calculus::integral_between(Interval::new(a, b)?, &c, u, v)
    })
}

fn cc_weights_t<T: Scalar>(py: Python<'_>, out: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    run_out(py, out, &["out"], calculus::clenshaw_curtis_weights::<T>)
}

fn fejer_weights_t<T: Scalar>(py: Python<'_>, out: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    run_out(py, out, &["out"], calculus::fejer_weights::<T>)
}

/// Call `run` with a closure over the Python callable `f`, then write `coeffs` and `work` back.
///
/// As in the ctypes layer: the first exception of `f` is saved, the closure gives NaN, and the
/// saved exception is raised after the call, before the error of the call.
fn with_callback<T: Scalar, R>(
    py: Python<'_>,
    f: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    inputs: &[&str],
    run: impl FnOnce(&mut dyn FnMut(T) -> T, &mut [T], &mut [T]) -> Result<R, Error>,
) -> PyResult<R> {
    let mut c = read::<T>(coeffs)?;
    let mut w = read::<T>(work)?;
    let mut saved: Option<PyErr> = None;
    let mut g = |t: T| -> T {
        match f.call1((t.to_py(),)).and_then(|r| r.extract::<f64>()) {
            Ok(v) => T::from_py(v),
            Err(e) => {
                saved.get_or_insert(e);
                T::not_a_number()
            }
        }
    };
    let result = run(&mut g, &mut c, &mut w);
    write_back(coeffs, &c)?;
    write_back(work, &w)?;
    if let Some(e) = saved {
        return Err(e);
    }
    result.map_err(|e| core_error(py, &e, inputs))
}

fn from_fn_t<T: Scalar>(
    py: Python<'_>,
    f: &Bound<'_, PyAny>,
    iv: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (a, b) = interval::<T>(iv)?;
    let inputs = ["f", "ctx", "interval", "coeffs", "work"];
    with_callback(py, f, coeffs, work, &inputs, |g, c, w| {
        construct::from_fn(g, Interval::new(a, b)?, c, w)
    })?;
    Ok(py.None())
}

fn from_fn_adaptive_t<T: Scalar>(
    py: Python<'_>,
    f: &Bound<'_, PyAny>,
    iv: &Bound<'_, PyAny>,
    tol: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (a, b) = interval::<T>(iv)?;
    let tol = value::<T>(tol)?;
    let inputs = ["f", "ctx", "interval", "tol", "coeffs", "work", "len"];
    let n = with_callback(py, f, coeffs, work, &inputs, |g, c, w| {
        adaptive::from_fn_adaptive(g, Interval::new(a, b)?, tol, c, w)
    })?;
    Ok(n.into_pyobject(py)?.into_any().unbind())
}

twin_optional!(values_to_coeffs_t => values_to_coeffs, values_to_coeffs_f32 (values, coeffs));
twin_optional!(coeffs_to_values_t => coeffs_to_values, coeffs_to_values_f32 (coeffs, values));
twin!(values_first_to_coeffs_t => values_first_to_coeffs, values_first_to_coeffs_f32 (values, coeffs));
twin!(coeffs_to_values_first_t => coeffs_to_values_first, coeffs_to_values_first_f32 (coeffs, values));
twin!(weights_first_t => barycentric_weights_first, barycentric_weights_first_f32 (out));
twin!(weights_second_t => barycentric_weights_second, barycentric_weights_second_f32 (out));
twin!(bary_eval_t => barycentric_eval, barycentric_eval_f32 (values, x));
twin!(bary_eval_first_t => barycentric_eval_first, barycentric_eval_first_f32 (values, x));
twin!(roots_t => roots, roots_f32 (interval, coeffs, out, work));
twin!(multiply_x_t => series_multiply_x, series_multiply_x_f32 (coeffs, out));
twin!(from_monomial_t => series_from_monomial, series_from_monomial_f32 (a, out));
twin!(to_monomial_t => series_to_monomial, series_to_monomial_f32 (coeffs, out, work));
twin!(derivative_at_t => derivative_at, derivative_at_f32 (interval, coeffs, t));
twin!(derivative_n_t => derivative_n, derivative_n_f32 (interval, coeffs, m, out));
twin!(integral_between_t => integral_between, integral_between_f32 (interval, coeffs, u, v));
twin!(cc_weights_t => clenshaw_curtis_weights, clenshaw_curtis_weights_f32 (out));
twin!(fejer_weights_t => fejer_weights, fejer_weights_f32 (out));
twin!(from_fn_t => from_fn, from_fn_f32 (f, interval, coeffs, work));
twin!(from_fn_adaptive_t => from_fn_adaptive, from_fn_adaptive_f32 (f, interval, tol, coeffs, work));

/// Add the functions of this module to `m`.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_all!(
        m,
        values_to_coeffs,
        values_to_coeffs_f32,
        coeffs_to_values,
        coeffs_to_values_f32,
        values_first_to_coeffs,
        values_first_to_coeffs_f32,
        coeffs_to_values_first,
        coeffs_to_values_first_f32,
        barycentric_weights_first,
        barycentric_weights_first_f32,
        barycentric_weights_second,
        barycentric_weights_second_f32,
        barycentric_eval,
        barycentric_eval_f32,
        barycentric_eval_first,
        barycentric_eval_first_f32,
        roots,
        roots_f32,
        series_multiply_x,
        series_multiply_x_f32,
        series_from_monomial,
        series_from_monomial_f32,
        series_to_monomial,
        series_to_monomial_f32,
        derivative_at,
        derivative_at_f32,
        derivative_n,
        derivative_n_f32,
        integral_between,
        integral_between_f32,
        clenshaw_curtis_weights,
        clenshaw_curtis_weights_f32,
        fejer_weights,
        fejer_weights_f32,
        from_fn,
        from_fn_f32,
        from_fn_adaptive,
        from_fn_adaptive_f32,
    );
    Ok(())
}
