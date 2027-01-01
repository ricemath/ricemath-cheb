//! Adaptive construction of a Chebyshev series with the rule of `PLAN.md` C8.

use crate::error::{Error, MAX_LEN, check_finite, check_min_len, prefix_mut};
use crate::float::Float;
use crate::interval::Interval;

/// Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
///
/// Constructs a chopped Chebyshev series of `f` on `interval` and returns its length `L`.
///
/// The sizes are `n = 17, 33, 65, ...`, with `n_next = 2 n - 1`, up to the largest size
/// at most `min(coeffs.len(), MAX_LEN)`. At each size, this routine samples `f` at the
/// second-kind points mapped onto `interval`, then transforms the samples into coefficients.
/// It sets `vscale = max |sample|` and `th = vscale * max(tol, 8 * sqrt(n) * EPSILON)`.
/// A size is resolved if every `|c_k|` for `k >= n / 2` is at most `th`.
///
/// The routine stops at the first pair of consecutive resolved sizes. At the second size,
/// `L` is one plus the largest index with `|c_k| > th`, or 1 if no coefficient exceeds `th`.
/// It sets the whole slice `coeffs[L..]` to zero. The number of calls of `f` is the sum of
/// all sizes through the stopping size. Samples are computed again at each size.
///
/// # Usage
///
/// Use it when you do not know the length that `f` needs. For a known length, use [`from_fn`](fn@crate::from_fn).
/// `tol` is relative to the largest sample magnitude, `0 < tol < 1`. `f` takes points of `interval`, in your units.
/// `coeffs` needs 33 entries or more; `work` needs the largest size (17, 33, 65, ...) that fits in `coeffs`.
/// In `f32`, the floor `8 sqrt(n) EPSILON` is about `5.5e-6` at `n = 33`: a smaller `tol` has no effect.
/// Common mistakes: use all of `coeffs` instead of `coeffs[..L]`; expect convergence for a kink such as `abs`.
///
/// # Errors
///
/// Checks run in this order, before any call of `f` or change to the slices:
/// - [`Error::InvalidInput`] with name `"tol"` if `tol` is not finite or `0 < tol < 1`
///   does not hold.
/// - [`Error::SliceTooShort`] with name `"coeffs"` and `needed: 33` if fewer than two
///   sizes fit.
/// - [`Error::SliceTooShort`] with name `"work"` if it cannot hold the largest size.
///
/// A sample that is not finite gives [`Error::InvalidInput`] with name `"f"`.
/// If no pair resolves through the largest size, the routine returns
/// [`Error::NoConvergence`]. The coefficients of that size remain in `coeffs[..n]`;
/// the entries after `n` stay unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::{Interval, from_fn_adaptive};
/// let mut coeffs = [0.0_f64; 33];
/// let mut work = [0.0_f64; 33];
/// let len = from_fn_adaptive(|x| x * x, Interval::unit(), 1e-12,
///                            &mut coeffs, &mut work).unwrap();
/// assert_eq!(len, 3);
/// assert!((coeffs[0] - 0.5).abs() < 1e-12);
/// assert!((coeffs[2] - 0.5).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Use it when you do not know how many terms you need. Read only `coeffs[..L]` afterwards, with [`eval_series_on`](fn@crate::eval_series_on), [`roots`](fn@crate::roots) or [`definite_integral`](fn@crate::definite_integral). Use [`from_fn`](fn@crate::from_fn) when you know the length. Method: [polynomial interpolation](https://en.wikipedia.org/wiki/Polynomial_interpolation).
///
/// # See also
///
/// - [`from_fn`](fn@crate::from_fn): fixed length, no convergence test
/// - [`eval_series_on`](fn@crate::eval_series_on): evaluates `coeffs[..L]`
/// - [`roots`](fn@crate::roots): real roots of the series
/// - [`definite_integral`](fn@crate::definite_integral): integral of the series
///
/// # References
///
/// - Method: `docs/methods/adaptive.md#from_fn_adaptive`
/// - Aurentz and Trefethen (2017), Chopping a Chebyshev Series; locator: missing; read: none.
pub fn from_fn_adaptive<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    interval: Interval<T>,
    tol: T,
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<usize, Error> {
    check_finite("tol", tol)?;
    if tol <= T::ZERO || tol >= T::ONE {
        return Err(Error::InvalidInput {
            name: "tol",
            reason: "must be greater than 0 and less than 1",
        });
    }
    check_min_len("coeffs", coeffs.len(), 33)?;
    let cap = coeffs.len().min(MAX_LEN);
    let mut largest = 17;
    while 2 * largest - 1 <= cap {
        largest = 2 * largest - 1;
    }
    check_min_len("work", work.len(), largest)?;

    let mut previous_resolved = false;
    let mut n = 17;
    while n <= largest {
        let mut vscale = T::ZERO;
        let samples = prefix_mut("work", &mut *work, n)?;
        for (j, value) in samples.iter_mut().enumerate() {
            *value = f(interval.from_unit(crate::points::point_second(j, n)));
            check_finite("f", *value)?;
            vscale = vscale.max(value.abs());
        }
        let head = prefix_mut("coeffs", &mut *coeffs, n)?;
        crate::transform::values_to_coeffs(samples, head)?;
        let th = vscale * tol.max(T::from_f64(8.0) * T::from_usize(n).sqrt() * T::EPSILON);
        let resolved = head
            .get(n / 2..)
            .is_some_and(|tail| tail.iter().all(|c| c.abs() <= th));
        if resolved && previous_resolved {
            let len = head.iter().rposition(|c| c.abs() > th).map_or(1, |k| k + 1);
            if let Some(rest) = coeffs.get_mut(len..) {
                rest.fill(T::ZERO);
            }
            return Ok(len);
        }
        previous_resolved = resolved;
        n = 2 * n - 1;
    }
    Err(Error::NoConvergence {
        reason: "no consecutive resolved sizes within the coefficient capacity",
    })
}

#[rustfmt::skip]
#[path = "generated/adaptive.rs"]
mod forms;
pub use forms::*;
