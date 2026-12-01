//! Construction of a series of fixed length from a function on an interval.
//!
//! Sample at the mapped Chebyshev points of the second kind, then transform the samples
//! to coefficients with the direct cosine sums. Spec: `spec/from_fn.yaml`.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::error::{Error, check_finite, check_min_len, check_slice};
use crate::float::Float;
use crate::interval::Interval;

/// Writes the `n = coeffs.len()` coefficients of the interpolant of `f` on `interval`.
///
/// Samples `f` at the `n` mapped Chebyshev points of the second kind, in rising order.
/// For `n = 1`, samples at the midpoint. On success, calls `f` exactly `n` times.
/// Stores the samples in `work[..n]`, then calls [`crate::transform::values_to_coeffs`].
/// Uses `O(n^2)` operations and allocates nothing. Entries of `work` after `n` are unchanged.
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
/// # Example
///
/// The series of `t` on `[0, 2]` has coefficients `[1, 1]`.
///
/// ```
/// use ricemath_cheb::{Interval, construct::from_fn};
/// let mut coeffs = [0.0_f64; 2];
/// let mut work = [0.0; 2];
/// from_fn(|t| t, Interval::new(0.0, 2.0).unwrap(), &mut coeffs, &mut work).unwrap();
/// assert_eq!(coeffs, [1.0, 1.0]);
/// ```
pub fn from_fn<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    interval: Interval<T>,
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_slice("coeffs", coeffs.len())?;
    let n = coeffs.len();
    check_min_len("work", work.len(), n)?;
    for (j, sample) in work[..n].iter_mut().enumerate() {
        *sample = f(interval.from_unit(crate::points::point_second(j, n)));
        check_finite("f", *sample)?;
    }
    crate::transform::values_to_coeffs(&work[..n], coeffs)
}
