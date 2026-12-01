//! Derivative and integrals of a Chebyshev series on an interval.
//!
//! The recurrences use the coefficients of `p(t) = sum_k c_k T_k(x)`, where
//! `x = interval.to_unit(t)`. Each routine checks its inputs before calculation.
//! All output arrays belong to the caller. No work slice is needed.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::error::{Error, check_len, check_values};
use crate::float::Float;
use crate::interval::Interval;

/// Writes the coefficients of `dp/dt` into `out`, of length `coeffs.len()`.
///
/// Starting with zero terms above the degree, the recurrence is
/// `d_{k-1} = d_{k+1} + 2 k c_k`, for `k = N-1` down to 1.
/// Then `d_0` is halved and all terms are divided by the interval half width.
/// The last output coefficient is zero, also for a constant series.
///
/// # Errors
///
/// `coeffs` must be nonempty, finite, and have at most [`crate::MAX_LEN`]
/// entries. These checks precede the output length check. A wrong output length
/// gives [`Error::LengthMismatch`] with name `"out"`. Errors leave `out` unchanged.
///
/// # Example
///
/// ```
/// use ricemath_cheb::{Interval, calculus::derivative};
/// let mut out = [0.0; 2];
/// derivative(Interval::new(0.0_f64, 4.0).unwrap(), &[1.0, 4.0], &mut out).unwrap();
/// assert_eq!(out, [2.0, 0.0]);
/// ```
pub fn derivative<T: Float>(
    interval: Interval<T>,
    coeffs: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    check_values("coeffs", coeffs)?;
    let n = coeffs.len();
    check_len("out", out.len(), n)?;

    out[n - 1] = T::ZERO;
    for k in (1..n).rev() {
        let higher = if k + 1 < n { out[k + 1] } else { T::ZERO };
        out[k - 1] = higher + T::TWO * T::from_usize(k) * coeffs[k];
    }
    out[0] = out[0] * T::HALF;
    let half = interval.half_width();
    for value in out {
        *value = *value / half;
    }
    Ok(())
}

/// Writes the coefficients of the integral from `interval.a()` to `t`.
///
/// `out` must have `coeffs.len() + 1` entries. With absent input terms zero,
/// `C_k = (c_{k-1} - c_{k+1}) / (2k)` for `k >= 2`, and
/// `C_1 = (2 c_0 - c_2) / 2`. The constant is
/// `C_0 = -sum_{k>=1} (-1)^k C_k`, so the integral is zero at the left end.
/// All coefficients are multiplied by the interval half width.
///
/// # Errors
///
/// `coeffs` must be nonempty, finite, and have at most [`crate::MAX_LEN`]
/// entries. These checks precede the output length check. A wrong output length
/// gives [`Error::LengthMismatch`] with name `"out"`. Errors leave `out` unchanged.
/// An input of length `MAX_LEN` needs an output of length `MAX_LEN + 1`.
///
/// # Example
///
/// ```
/// use ricemath_cheb::{Interval, calculus::integral};
/// let mut out = [0.0; 2];
/// integral(Interval::new(0.0_f64, 4.0).unwrap(), &[3.0], &mut out).unwrap();
/// assert_eq!(out, [6.0, 6.0]);
/// ```
pub fn integral<T: Float>(interval: Interval<T>, coeffs: &[T], out: &mut [T]) -> Result<(), Error> {
    check_values("coeffs", coeffs)?;
    let n = coeffs.len();
    check_len("out", out.len(), n + 1)?;

    let mut constant = T::ZERO;
    for k in 1..=n {
        let lower = if k == 1 {
            T::TWO * coeffs[0]
        } else {
            coeffs[k - 1]
        };
        let higher = if k + 1 < n { coeffs[k + 1] } else { T::ZERO };
        let value = (lower - higher) / (T::TWO * T::from_usize(k));
        out[k] = value;
        constant = if k % 2 == 0 {
            constant - value
        } else {
            constant + value
        };
    }
    out[0] = constant;
    let half = interval.half_width();
    for value in out {
        *value = *value * half;
    }
    Ok(())
}

/// Returns the integral of the series over `interval`.
///
/// Odd Chebyshev terms integrate to zero. The result is
/// `half * sum_{k even} 2 c_k / (1 - k^2)`, with `half` the interval half width.
///
/// # Errors
///
/// `coeffs` must be nonempty, finite, and have at most [`crate::MAX_LEN`]
/// entries. The checks return [`Error::EmptySlice`], [`Error::TooLarge`], or
/// [`Error::InvalidInput`], respectively, with name `"coeffs"`.
///
/// # Example
///
/// ```
/// use ricemath_cheb::{Interval, calculus::definite_integral};
/// let iv = Interval::new(0.0_f64, 4.0).unwrap();
/// assert_eq!(definite_integral(iv, &[3.0]).unwrap(), 12.0);
/// ```
pub fn definite_integral<T: Float>(interval: Interval<T>, coeffs: &[T]) -> Result<T, Error> {
    check_values("coeffs", coeffs)?;
    let mut sum = T::ZERO;
    for k in (0..coeffs.len()).step_by(2) {
        let index = T::from_usize(k);
        sum = sum + coeffs[k] * T::TWO / (T::ONE - index * index);
    }
    Ok(interval.half_width() * sum)
}
