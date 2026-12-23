//! Fast transforms and independent sample uncertainties for Python.
use crate::{Scalar, core_error, read, value, write_back};
use pyo3::prelude::*;
use ricemath_cheb::{transform as t, uncertainty as u};

fn sigma<T: Scalar>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(v) = value::<T>(obj) {
        Ok(vec![v])
    } else {
        read::<T>(obj)
    }
}

pub(crate) fn optional_transform<T: Scalar>(
    py: Python<'_>,
    input: &Bound<'_, PyAny>,
    output: &Bound<'_, PyAny>,
    sd: &Bound<'_, PyAny>,
    forward: bool,
) -> PyResult<Py<PyAny>> {
    let x = read::<T>(input)?;
    let s = sigma::<T>(sd)?;
    let mut y = read::<T>(output)?;
    let mut ys = vec![T::ZERO; y.len()];
    let result = py.detach(|| {
        if forward {
            u::values_to_coeffs_u(&x, &s, &mut y, &mut ys)
        } else {
            u::coeffs_to_values_u(&x, &s, &mut y, &mut ys)
        }
    });
    result.map_err(|e| {
        core_error(
            py,
            &e,
            &[
                if forward { "values" } else { "coeffs" },
                "std_dev",
                if forward { "coeffs" } else { "values" },
                "out_std",
            ],
        )
    })?;
    write_back(output, &y)?;
    Ok(ys
        .iter()
        .map(|v| v.to_py())
        .collect::<Vec<_>>()
        .into_pyobject(py)?
        .into_any()
        .unbind())
}

pub(crate) fn eval_optional<T: Scalar>(
    py: Python<'_>,
    coeffs: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
    sd: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let c = read::<T>(coeffs)?;
    let s = sigma::<T>(sd)?;
    let x = value::<T>(x)?;
    let (v, vs) = py
        .detach(|| u::eval_series_u(&c, &s, x))
        .map_err(|e| core_error(py, &e, &["coeffs", "std_dev", "x", "out", "out_std"]))?;
    Ok((v.to_py(), vs.to_py())
        .into_pyobject(py)?
        .into_any()
        .unbind())
}

fn values_to_coeffs_fast_t<T: Scalar>(
    py: Python<'_>,
    values: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let input = read::<T>(values)?;
    let mut out = read::<T>(coeffs)?;
    let mut w = read::<T>(work)?;
    py.detach(|| t::values_to_coeffs_fast(&input, &mut out, &mut w))
        .map_err(|e| core_error(py, &e, &["values", "coeffs", "work"]))?;
    write_back(coeffs, &out)?;
    write_back(work, &w)?;
    Ok(py.None())
}
twin!(values_to_coeffs_fast_t => values_to_coeffs_fast, values_to_coeffs_fast_f32 (values, coeffs, work));

fn values_first_to_coeffs_fast_t<T: Scalar>(
    py: Python<'_>,
    values: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let input = read::<T>(values)?;
    let mut out = read::<T>(coeffs)?;
    let mut w = read::<T>(work)?;
    py.detach(|| t::values_first_to_coeffs_fast(&input, &mut out, &mut w))
        .map_err(|e| core_error(py, &e, &["values", "coeffs", "work"]))?;
    write_back(coeffs, &out)?;
    write_back(work, &w)?;
    Ok(py.None())
}
twin!(values_first_to_coeffs_fast_t => values_first_to_coeffs_fast, values_first_to_coeffs_fast_f32 (values, coeffs, work));

fn coeffs_to_values_fast_t<T: Scalar>(
    py: Python<'_>,
    coeffs: &Bound<'_, PyAny>,
    values: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let input = read::<T>(coeffs)?;
    let mut out = read::<T>(values)?;
    let mut w = read::<T>(work)?;
    py.detach(|| t::coeffs_to_values_fast(&input, &mut out, &mut w))
        .map_err(|e| core_error(py, &e, &["coeffs", "values", "work"]))?;
    write_back(values, &out)?;
    write_back(work, &w)?;
    Ok(py.None())
}
twin!(coeffs_to_values_fast_t => coeffs_to_values_fast, coeffs_to_values_fast_f32 (coeffs, values, work));

fn coeffs_to_values_first_fast_t<T: Scalar>(
    py: Python<'_>,
    coeffs: &Bound<'_, PyAny>,
    values: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let input = read::<T>(coeffs)?;
    let mut out = read::<T>(values)?;
    let mut w = read::<T>(work)?;
    py.detach(|| t::coeffs_to_values_first_fast(&input, &mut out, &mut w))
        .map_err(|e| core_error(py, &e, &["coeffs", "values", "work"]))?;
    write_back(values, &out)?;
    write_back(work, &w)?;
    Ok(py.None())
}
twin!(coeffs_to_values_first_fast_t => coeffs_to_values_first_fast, coeffs_to_values_first_fast_f32 (coeffs, values, work));

fn values_to_coeffs_u_t<T: Scalar>(
    py: Python<'_>,
    values: &Bound<'_, PyAny>,
    std_dev: &Bound<'_, PyAny>,
    coeffs: &Bound<'_, PyAny>,
    coeffs_std: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let x = read::<T>(values)?;
    let s = read::<T>(std_dev)?;
    let mut y = read::<T>(coeffs)?;
    let mut ys = read::<T>(coeffs_std)?;
    py.detach(|| u::values_to_coeffs_u(&x, &s, &mut y, &mut ys))
        .map_err(|e| core_error(py, &e, &["values", "std_dev", "coeffs", "coeffs_std"]))?;
    write_back(coeffs, &y)?;
    write_back(coeffs_std, &ys)?;
    Ok(py.None())
}
twin!(values_to_coeffs_u_t => values_to_coeffs_u, values_to_coeffs_u_f32 (values, std_dev, coeffs, coeffs_std));

fn coeffs_to_values_u_t<T: Scalar>(
    py: Python<'_>,
    coeffs: &Bound<'_, PyAny>,
    std_dev: &Bound<'_, PyAny>,
    values: &Bound<'_, PyAny>,
    values_std: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let x = read::<T>(coeffs)?;
    let s = read::<T>(std_dev)?;
    let mut y = read::<T>(values)?;
    let mut ys = read::<T>(values_std)?;
    py.detach(|| u::coeffs_to_values_u(&x, &s, &mut y, &mut ys))
        .map_err(|e| core_error(py, &e, &["coeffs", "std_dev", "values", "values_std"]))?;
    write_back(values, &y)?;
    write_back(values_std, &ys)?;
    Ok(py.None())
}
twin!(coeffs_to_values_u_t => coeffs_to_values_u, coeffs_to_values_u_f32 (coeffs, std_dev, values, values_std));

fn eval_series_u_t<T: Scalar>(
    py: Python<'_>,
    coeffs: &Bound<'_, PyAny>,
    std_dev: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    eval_optional::<T>(py, coeffs, x, std_dev)
}
twin!(eval_series_u_t => eval_series_u, eval_series_u_f32 (coeffs, std_dev, x));
fn fast_work_len_t<T: Scalar>(py: Python<'_>, n: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let n = n.extract::<usize>()?;
    let len = t::fast_work_len::<T>(n).map_err(|e| core_error(py, &e, &["n", "out"]))?;
    Ok(len.into_pyobject(py)?.into_any().unbind())
}
twin!(fast_work_len_t => fast_work_len, fast_work_len_f32 (n));
fn amplitude_phase_t<T: Scalar>(
    py: Python<'_>,
    re: &Bound<'_, PyAny>,
    re_std: &Bound<'_, PyAny>,
    im: &Bound<'_, PyAny>,
    im_std: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (re, rs, im, is) = (
        value::<T>(re)?,
        value::<T>(re_std)?,
        value::<T>(im)?,
        value::<T>(im_std)?,
    );
    let mut y = read::<T>(out)?;
    if y.len() != 4 {
        return Err(core_error(
            py,
            &ricemath_cheb::Error::LengthMismatch {
                name: "out",
                expected: 4,
                found: y.len(),
            },
            &["re", "re_std", "im", "im_std", "out"],
        ));
    }
    let (a, s, p, ps) = u::amplitude_phase(re, rs, im, is)
        .map_err(|e| core_error(py, &e, &["re", "re_std", "im", "im_std", "out"]))?;
    y.copy_from_slice(&[a, s, p, ps]);
    write_back(out, &y)?;
    Ok(py.None())
}
twin!(amplitude_phase_t => amplitude_phase, amplitude_phase_f32 (re, re_std, im, im_std, out));

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_all!(
        m,
        values_to_coeffs_fast,
        values_to_coeffs_fast_f32,
        values_first_to_coeffs_fast,
        values_first_to_coeffs_fast_f32,
        coeffs_to_values_fast,
        coeffs_to_values_fast_f32,
        coeffs_to_values_first_fast,
        coeffs_to_values_first_fast_f32,
        values_to_coeffs_u,
        values_to_coeffs_u_f32,
        coeffs_to_values_u,
        coeffs_to_values_u_f32,
        eval_series_u,
        eval_series_u_f32,
        fast_work_len,
        fast_work_len_f32,
        amplitude_phase,
        amplitude_phase_f32
    );
    Ok(())
}
