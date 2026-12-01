//! Real roots of a Chebyshev series by the upper Hessenberg colleague matrix.
//!
//! The caller supplies all output and work space. No routine allocates memory.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::eigen::hessenberg_eigenvalues;
use crate::error::{Error, MAX_ORDER, check_min_len, check_values};
use crate::float::Float;
use crate::interval::Interval;

/// Finds the real roots of a Chebyshev series on `interval`, in rising order.
///
/// The degree `d` is the largest index with `|c_k| > EPSILON * max |c|`.
/// A nonzero constant has no roots. A linear series uses `-c_0 / c_1`.
/// Higher degrees use the eigenvalues of the upper Hessenberg colleague matrix.
/// The work slice must have at least `d * d + 2 * d` entries. The output slice
/// must have at least `d` entries. Only the returned number of entries is written.
///
/// An eigenvalue is kept when `|im| <= tau` and `-1 - tau <= re <= 1 + tau`,
/// where `tau = 8 * sqrt(EPSILON)`. Its real part is clamped to `[-1, 1]`.
/// At most two Newton steps polish it when they reduce the series residual and
/// stay in `[-1, 1]`. Roots are then sorted and mapped with `interval.from_unit`.
/// There is no accuracy or root count promise for a double root.
///
/// # Usage
///
/// Use this to find real zeros on `[a, b]`; use [`crate::eval_series_on`]
/// to evaluate a series at a known coordinate instead. Supply `1..=4097` finite
/// Chebyshev coefficients, not all zero, with trimmed degree `d <= 256`.
/// Reserve at least `d` output entries and `d * d + 2 * d` work entries.
/// Read only `out[..count]`; roots have the interval's coordinate units.
/// A nonzero constant returns zero roots. Double roots have no accuracy or
/// count promise; do not assume a repeated root will occur twice.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"coeffs"`): no coefficients.
/// - [`Error::TooLarge`] (name `"coeffs"`): more than [`crate::MAX_LEN`]
///   coefficients, or trimmed degree above [`MAX_ORDER`].
/// - [`Error::InvalidInput`] (name `"coeffs"`): a coefficient is NaN or infinite,
///   or every coefficient is zero.
/// - [`Error::SliceTooShort`] (name `"out"` or `"work"`): fewer than `d` or
///   `d * d + 2 * d` entries, respectively.
/// - [`Error::NoConvergence`]: the eigenvalue iteration does not finish.
///
/// Checks run in this order: coefficients, zero series, degree limit,
/// output length, work length.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::{Interval, roots};
/// let mut out = [0.0_f64; 1];
/// let mut work = [0.0; 3];
/// let count = roots(Interval::unit(), &[0.25, 1.0], &mut out, &mut work)?;
/// assert_eq!(count, 1);
/// assert_eq!(out[0], -0.25);
/// # Ok::<(), ricemath_cheb::Error>(())
/// ```
///
/// # See also
///
/// - [`crate::eval_series_on`] evaluates the series on its interval.
/// - [`crate::derivative`] forms a series for stationary-point searches.
/// - [`crate::hessenberg_eigenvalues`] solves a supplied Hessenberg matrix.
pub fn roots<T: Float>(
    interval: Interval<T>,
    coeffs: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<usize, Error> {
    check_values("coeffs", coeffs)?;
    let scale = coeffs.iter().fold(T::ZERO, |m, c| m.max(c.abs()));
    if scale == T::ZERO {
        return Err(Error::InvalidInput {
            name: "coeffs",
            reason: "must not all be zero",
        });
    }
    let threshold = T::EPSILON * scale;
    let d = coeffs
        .iter()
        .rposition(|c| c.abs() > threshold)
        .unwrap_or(0);
    if d > MAX_ORDER {
        return Err(Error::TooLarge {
            name: "coeffs",
            value: d,
            max: MAX_ORDER,
        });
    }
    check_min_len("out", out.len(), d)?;
    check_min_len("work", work.len(), d * d + 2 * d)?;
    if d == 0 {
        return Ok(0);
    }
    let tau = T::from_usize(8) * T::EPSILON.sqrt();
    let (h, rest) = work[..d * d + 2 * d].split_at_mut(d * d);
    let (re, im) = rest.split_at_mut(d);
    if d == 1 {
        re[0] = -coeffs[0] / coeffs[1];
        im[0] = T::ZERO;
    } else {
        h.fill(T::ZERO);
        h[d] = T::ONE;
        for k in 1..d - 1 {
            h[(k - 1) * d + k] = T::HALF;
            h[(k + 1) * d + k] = T::HALF;
        }
        h[(d - 2) * d + d - 1] = T::HALF;
        for j in 0..d {
            let i = j * d + d - 1;
            h[i] = h[i] - (coeffs[j] / coeffs[d]) * T::HALF;
        }
        hessenberg_eigenvalues(h, d, re, im)?;
    }
    let mut count = 0;
    for i in 0..d {
        if im[i].abs() <= tau && re[i] >= -T::ONE - tau && re[i] <= T::ONE + tau {
            let mut x = re[i].max(-T::ONE).min(T::ONE);
            if d > 1 {
                for _ in 0..2 {
                    let (p, dp) = value_derivative(&coeffs[..=d], scale, x);
                    if dp == T::ZERO {
                        break;
                    }
                    let next = x - p / dp;
                    if !(-T::ONE <= next && next <= T::ONE) {
                        break;
                    }
                    if value_derivative(&coeffs[..=d], scale, next).0.abs() >= p.abs() {
                        break;
                    }
                    x = next;
                }
            }
            // Insertion keeps the roots sorted even if polishing changes their order.
            let mut j = count;
            while j > 0 && out[j - 1] > x {
                out[j] = out[j - 1];
                j -= 1;
            }
            out[j] = x;
            count += 1;
        }
    }
    for x in &mut out[..count] {
        *x = interval.from_unit(*x);
    }
    Ok(count)
}

// Differentiate the Clenshaw recurrence. Scaling keeps large coefficients finite.
fn value_derivative<T: Float>(coeffs: &[T], scale: T, x: T) -> (T, T) {
    let (mut b1, mut b2) = (T::ZERO, T::ZERO);
    let (mut db1, mut db2) = (T::ZERO, T::ZERO);
    for c in coeffs[1..].iter().rev() {
        let b = *c / scale + T::TWO * x * b1 - b2;
        let db = T::TWO * b1 + T::TWO * x * db1 - db2;
        b2 = b1;
        b1 = b;
        db2 = db1;
        db1 = db;
    }
    (coeffs[0] / scale + x * b1 - b2, b1 + x * db1 - db2)
}
