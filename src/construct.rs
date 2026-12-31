//! Construction of a series of fixed length from a function on an interval.
//!
//! Sample at the mapped Chebyshev points of the second kind, then transform the samples
//! to coefficients with the direct cosine sums. Spec: `spec/from_fn.yaml`.
//!
//! [`series_quotient`] and [`series_compose`] build the series of `a / b` and of `f(g(x))` on
//! `[-1, 1]`. Method: put the `n` points of [`crate::chebyshev_points_second`] in `work[n..2n]`,
//! the samples (by [`crate::eval_series`]) in `work[..n]`, then call
//! [`crate::transform::values_to_coeffs`], as [`from_fn`] does. Spec: `spec/quotient_compose.yaml`.

use crate::clenshaw::eval_series;
use crate::error::{Error, check_finite, check_min_len, check_slice, prefix_mut};
use crate::float::Float;
use crate::interval::Interval;

/// Builds a series from a function that you can call. Use it when you know how many terms you want.
///
/// Writes the `n = coeffs.len()` coefficients of the interpolant of `f` on `interval`.
///
/// Samples `f` at the `n` mapped Chebyshev points of the second kind, in rising order.
/// For `n = 1`, samples at the midpoint. On success, calls `f` exactly `n` times.
/// Stores the samples in `work[..n]`, then calls [`crate::transform::values_to_coeffs`].
/// Uses `O(n^2)` operations and allocates nothing. Entries of `work` after `n` are unchanged.
///
/// # Usage
///
/// Use it when you know the length. If you do not, use [`from_fn_adaptive`](fn@crate::from_fn_adaptive).
/// `coeffs.len()` is `n`, 1 to [`MAX_LEN`](crate::MAX_LEN); `work.len() >= n`. `f` takes `t` in the units of `interval`.
/// `f` must return a finite value at every sample point, also at both ends.
/// Common mistakes: write `f` for `x` on `[-1, 1]`; use an `n` too small for `f` (no error reports this).
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// Checks slice lengths before it calls `f`, in this order:
///
/// - [`Error::EmptySlice`] (name `"coeffs"`): `coeffs` is empty.
/// - [`Error::TooLarge`] (name `"coeffs"`): `coeffs.len() > crate::MAX_LEN`.
/// - [`Error::SliceTooShort`] (name `"work"`): `work.len() < coeffs.len()`.
///
/// Returns [`Error::InvalidInput`] (name `"f"`) at the first sample that is not finite.
/// In that case, leaves `coeffs` unchanged and stops calls to `f`.
///
/// # Examples
///
/// The series of `t` on `[0, 2]` has coefficients `[1, 1]`.
///
/// ```
/// use ricemath_cheb::{Interval, from_fn};
/// let mut coeffs = [0.0_f64; 2];
/// let mut work = [0.0; 2];
/// from_fn(|t| t, Interval::new(0.0, 2.0).unwrap(), &mut coeffs, &mut work).unwrap();
/// assert_eq!(coeffs, [1.0, 1.0]);
/// ```
///
/// # How it fits
///
/// Use [`from_fn_adaptive`](fn@crate::from_fn_adaptive) when you do not know n. Check the result with [`eval_series_on`](fn@crate::eval_series_on). Use [`values_to_coeffs`](fn@crate::values_to_coeffs) if you already hold the readings. Method: [polynomial interpolation](https://en.wikipedia.org/wiki/Polynomial_interpolation).
///
/// # See also
///
/// - [`from_fn_adaptive`](fn@crate::from_fn_adaptive): chooses the length
/// - [`values_to_coeffs`](fn@crate::values_to_coeffs): for samples that you already have
/// - [`eval_series_on`](fn@crate::eval_series_on): evaluates the result
///
/// # References
///
/// - Method: `docs/methods/construct.md#from_fn`
pub fn from_fn<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    interval: Interval<T>,
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_slice("coeffs", coeffs.len())?;
    let n = coeffs.len();
    check_min_len("work", work.len(), n)?;
    let work = prefix_mut("work", work, n)?;
    for (j, sample) in work.iter_mut().enumerate() {
        *sample = f(interval.from_unit(crate::points::point_second(j, n)));
        check_finite("f", *sample)?;
    }
    crate::transform::values_to_coeffs(work, coeffs)
}

/// Checks both input series, `coeffs` and `work`, then fills `work[n..2n]` with the points.
fn prepare<'a, T: Float>(
    a: &[T],
    b: &[T],
    coeffs: &[T],
    work: &'a mut [T],
) -> Result<(&'a mut [T], &'a mut [T]), Error> {
    crate::error::check_values("a", a)?;
    crate::error::check_values("b", b)?;
    check_slice("coeffs", coeffs.len())?;
    let n = coeffs.len();
    check_min_len("work", work.len(), 2 * n)?;
    let work = prefix_mut("work", work, 2 * n)?;
    let (samples, points) = work.split_at_mut(n);
    crate::points::chebyshev_points_second(points)?;
    Ok((samples, points))
}

/// Writes the `n = coeffs.len()` coefficients of the interpolant of `a(x) / b(x)` on `[-1, 1]`.
///
/// # Usage
///
/// Use it for a ratio of two series on `[-1, 1]`; `b` must have no zero there.
/// `a` and `b` are series on `[-1, 1]`. Samples both at the `n` points of the second kind,
/// then calls [`crate::transform::values_to_coeffs`]. Allocates nothing; uses `O(n (na + nb + n))`
/// operations. `work.len() >= 2n`.
/// Common mistake: use an `n` too small for the quotient (no error reports this).
///
/// # Units and precision
///
/// Units: the output unit is the unit of the numerator divided by the unit of the denominator.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// Checks in this order: `a` and `b` (as [`eval_series`]), `coeffs` (as [`from_fn`]),
/// [`Error::SliceTooShort`] (name `"work"`) if `work.len() < 2n`; then
/// [`Error::InvalidInput`] (name `"b"`) at a sample with `b = 0` or a nonfinite quotient.
/// An error leaves `coeffs` unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::construct::series_quotient;
/// let mut c = [0.0_f64; 2];
/// let mut work = [0.0; 4];
/// series_quotient(&[0.0, 1.0], &[2.0], &mut c, &mut work).unwrap();
/// assert_eq!(c, [0.0, 0.5]);
/// ```
///
/// # See also
///
/// - [`series_compose`]: the series of `f(g(x))`
/// - [`from_fn`]: samples a closure instead
///
/// # References
///
/// - Method: `docs/methods/construct.md#series_quotient`
pub fn series_quotient<T: Float>(
    a: &[T],
    b: &[T],
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let (samples, points) = prepare(a, b, coeffs, work)?;
    for (sample, &x) in samples.iter_mut().zip(points.iter()) {
        let d = eval_series(b, x)?;
        let q = eval_series(a, x)? / d;
        if d == T::ZERO || !q.is_finite() {
            return Err(Error::InvalidInput {
                name: "b",
                reason: "b is zero or the quotient is not finite",
            });
        }
        *sample = q;
    }
    crate::transform::values_to_coeffs(samples, coeffs)
}

/// Writes the `n = coeffs.len()` coefficients of the interpolant of `f(g(x))` on `[-1, 1]`.
///
/// # Usage
///
/// Use it when `g` maps `[-1, 1]` into `[-1, 1]`.
/// `f` and `g` are series on `[-1, 1]`. Samples `f(g(x_k))` at the `n` points of the second kind,
/// then calls [`crate::transform::values_to_coeffs`]. Allocates nothing. `work.len() >= 2n`.
///
/// # Units and precision
///
/// Units: the outer series takes the unit of the inner series values as its argument; the output has the unit of the outer series.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// Same order as [`series_quotient`], then [`Error::InvalidInput`] (name `"g"`) at a sample
/// with `|g(x_k)| > 1` (outside the domain of `f`). An error leaves `coeffs` unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::construct::series_compose;
/// let mut c = [0.0_f64; 3];
/// let mut work = [0.0; 6];
/// series_compose(&[0.0, 0.0, 1.0], &[0.0, 1.0], &mut c, &mut work).unwrap();
/// assert!((c[2] - 1.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`series_quotient`]: the series of `a / b`
/// - [`from_fn`]: samples a closure instead
///
/// # References
///
/// - Method: `docs/methods/construct.md#series_compose`
pub fn series_compose<T: Float>(
    f: &[T],
    g: &[T],
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let (samples, points) = prepare(f, g, coeffs, work)?;
    for (sample, &x) in samples.iter_mut().zip(points.iter()) {
        let y = eval_series(g, x)?;
        if y.abs() > T::ONE || !y.is_finite() {
            return Err(Error::InvalidInput {
                name: "g",
                reason: "g is outside [-1, 1]",
            });
        }
        *sample = eval_series(f, y)?;
    }
    crate::transform::values_to_coeffs(samples, coeffs)
}

#[rustfmt::skip]
#[path = "generated/construct.rs"]
mod forms;
pub use forms::*;
