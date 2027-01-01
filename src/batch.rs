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
    xs: &[f64],
    out: &mut [f64],
    mut f: impl FnMut(f64) -> Result<f64, Error>,
) -> Result<(), BatchError> {
    let xs_len = xs.len();
    if out.len() != xs_len {
        return Err(BatchError {
            index: None,
            error: Error::LengthMismatch {
                name: "out",
                expected: xs_len,
                found: out.len(),
            },
        });
    }
    let mut first = None;
    for (i, (slot, &x)) in out.iter_mut().zip(xs.iter()).enumerate() {
        match f(x) {
            Ok(v) => *slot = v,
            Err(error) => {
                *slot = f64::NAN;
                if first.is_none() {
                    first = Some(BatchError {
                        index: Some(i),
                        error,
                    });
                }
            }
        }
    }
    match first {
        None => Ok(()),
        Some(mut e) => {
            // An error in a shared input is the same for every row: it has no index.
            if matches!(
                e.error,
                Error::InvalidInput { name: "coeffs", .. }
                    | Error::EmptySlice { .. }
                    | Error::TooLarge { .. }
            ) {
                e.index = None;
            }
            Err(e)
        }
    }
}

/// Evaluates the series `coeffs` at each point of `xs` on `[-1, 1]`; the same bits as
/// [`eval_series`] for each element. `out.len()` must equal `xs.len()`.
///
/// # Usage
///
/// Use it for each row of a table of points. `coeffs` is 1 to [`MAX_LEN`](crate::MAX_LEN)
/// finite values; each point is finite. `out` is yours: the call does not allocate.
///
/// # Errors
///
/// [`Error::LengthMismatch`] (name `"out"`) when the lengths differ. Otherwise the first
/// invalid element, with the error of [`eval_series`]; its result is NaN.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::batch::eval_series_batch;
/// let mut out = [0.0; 2];
/// assert!(eval_series_batch(&[1.0, 2.0, 3.0], &[1.0, 0.0], &mut out).is_ok());
/// assert_eq!(out, [6.0, -2.0]);
/// ```
///
/// # See also
///
/// - [`eval_series`]: the plain function that defines each element
/// - [`eval_series_on_batch`]: the same on an interval
///
/// # References
///
/// - Same method as `eval_series`.
pub fn eval_series_batch(coeffs: &[f64], xs: &[f64], out: &mut [f64]) -> Result<(), BatchError> {
    run(xs, out, |x| eval_series(coeffs, x))
}

/// Evaluates the series `coeffs` on `interval` at each point of `ts`; the same bits as
/// [`eval_series_on`] for each element. `out.len()` must equal `ts.len()`.
///
/// # Usage
///
/// Use it for each row of a table of points on your own interval. The limits are those of
/// [`eval_series_on`].
///
/// # Errors
///
/// As [`eval_series_batch`], with the error of [`eval_series_on`].
///
/// # Examples
///
/// ```
/// use ricemath_cheb::{Interval, batch::eval_series_on_batch};
/// let iv = Interval::new(0.0, 2.0).unwrap();
/// let mut out = [0.0; 2];
/// assert!(eval_series_on_batch(iv, &[1.0, 2.0, 3.0], &[1.0, 2.0], &mut out).is_ok());
/// assert_eq!(out, [-2.0, 6.0]);
/// ```
///
/// # See also
///
/// - [`eval_series_on`]: the plain function that defines each element
/// - [`eval_series_batch`]: the same on `[-1, 1]`
///
/// # References
///
/// - Same method as `eval_series_on`.
pub fn eval_series_on_batch(
    interval: Interval<f64>,
    coeffs: &[f64],
    ts: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    run(ts, out, |t| eval_series_on(interval, coeffs, t))
}
