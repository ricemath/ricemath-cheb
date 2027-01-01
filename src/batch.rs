//! Batch calls: one call for each row of a table, no allocation.
//!
//! Each `<name>_batch` takes one slice for each input and writes into a result slice of the
//! caller. The plain function is the definition: each element has its bits, with no fused
//! multiply-add and no reordered sum. An element with an invalid input gets NaN; the call
//! goes on, and returns the first such index with the error of the plain function.

use crate::{Error, Interval, eval_series, eval_series_on};

/// Why a batch call did not finish cleanly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError {
    /// The first element with an invalid input, or `None` for an input shared by all rows
    /// (then every result is NaN) or for a length error (then no result is written).
    pub index: Option<usize>,
    /// The error of the plain function.
    pub error: Error,
}

fn run(
    xs_len: usize,
    out: &mut [f64],
    mut f: impl FnMut(usize) -> Result<f64, Error>,
) -> Result<(), BatchError> {
    if out.len() != xs_len {
        return Err(BatchError {
            index: None,
            error: Error::LengthMismatch { name: "out", expected: xs_len, found: out.len() },
        });
    }
    let mut first = None;
    for (i, slot) in out.iter_mut().enumerate() {
        match f(i) {
            Ok(v) => *slot = v,
            Err(error) => {
                *slot = f64::NAN;
                if first.is_none() {
                    first = Some(BatchError { index: Some(i), error });
                }
            }
        }
    }
    match first {
        None => Ok(()),
        Some(mut e) => {
            // An error in a shared input is the same for every row: it has no index.
            if matches!(e.error, Error::InvalidInput { name: "coeffs", .. } | Error::EmptySlice { .. } | Error::TooLarge { .. }) {
                e.index = None;
            }
            Err(e)
        }
    }
}

/// Evaluates the series `coeffs` at each point of `xs` on `[-1, 1]`; the same bits as
/// [`eval_series`] for each element. `out.len()` must equal `xs.len()`.
///
/// # Errors
///
/// [`Error::LengthMismatch`] (name `"out"`) when the lengths differ. Otherwise the first
/// invalid element, with the error of [`eval_series`]; its result is NaN.
pub fn eval_series_batch(coeffs: &[f64], xs: &[f64], out: &mut [f64]) -> Result<(), BatchError> {
    run(xs.len(), out, |i| eval_series(coeffs, xs[i]))
}

/// Evaluates the series `coeffs` on `interval` at each point of `ts`; the same bits as
/// [`eval_series_on`] for each element. `out.len()` must equal `ts.len()`.
///
/// # Errors
///
/// As [`eval_series_batch`], with the error of [`eval_series_on`].
pub fn eval_series_on_batch(
    interval: Interval<f64>,
    coeffs: &[f64],
    ts: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    run(ts.len(), out, |i| eval_series_on(interval, coeffs, ts[i]))
}
