//! Real roots of a Chebyshev series by the upper Hessenberg colleague matrix.
//!
//! Extrema use the ends and real roots of the derivative, then evaluate each
//! candidate with `eval_series_on`. Degrees zero and one use the ends only.
//! The caller supplies all output and work space. No routine allocates memory.

use crate::eigen::hessenberg_eigenvalues;
use crate::error::{Error, MAX_ORDER, at, at_mut, check_min_len, check_values, prefix, prefix_mut};
use crate::float::Float;
use crate::interval::Interval;

/// Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
///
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
/// # How it fits
///
/// To find where a curve reaches a level, subtract the level from the first coefficient. The inside work is done by [`hessenberg_eigenvalues`](fn@crate::hessenberg_eigenvalues). Use [`derivative`](fn@crate::derivative) first to find flat spots, and [`eval_series_on`](fn@crate::eval_series_on) to check a root. Method: [eigenvalue](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors).
///
/// # See also
///
/// - [`crate::eval_series_on`] evaluates the series on its interval.
/// - [`crate::derivative`] forms a series for stationary-point searches.
/// - [`crate::hessenberg_eigenvalues`] solves a supplied Hessenberg matrix.
///
/// # References
///
/// - Method: `docs/methods/roots.md#roots`
/// - Good (1961), The colleague matrix, a Chebyshev analogue of the companion matrix; locator: missing; read: none.
/// - Trefethen (2013), Approximation Theory and Approximation Practice; locator: missing; read: none.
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
    let (h, rest) = prefix_mut("work", work, d * d + 2 * d)?.split_at_mut(d * d);
    let (re, im) = rest.split_at_mut(d);
    if d == 1 {
        *at_mut("work", re, 0)? = -at("coeffs", coeffs, 0)? / at("coeffs", coeffs, 1)?;
        *at_mut("work", im, 0)? = T::ZERO;
    } else {
        fill_companion(h, coeffs, d)?;
        hessenberg_eigenvalues(h, d, re, im)?;
    }
    let poly = prefix("coeffs", coeffs, d + 1)?;
    let mut count = 0;
    for i in 0..d {
        let (ri, ii) = (at("work", re, i)?, at("work", im, i)?);
        if ii.abs() <= tau && ri >= -T::ONE - tau && ri <= T::ONE + tau {
            let mut x = ri.max(-T::ONE).min(T::ONE);
            if d > 1 {
                x = polish(poly, scale, x);
            }
            insert_sorted(out, count, x)?;
            count += 1;
        }
    }
    for x in prefix_mut("out", out, count)? {
        *x = interval.from_unit(*x);
    }
    Ok(count)
}

// The scaled companion matrix (Hessenberg form) of the series, in `h` (`d * d` entries, `d > 1`).
fn fill_companion<T: Float>(h: &mut [T], coeffs: &[T], d: usize) -> Result<(), Error> {
    h.fill(T::ZERO);
    *at_mut("work", h, d)? = T::ONE;
    for k in 1..d - 1 {
        *at_mut("work", h, (k - 1) * d + k)? = T::HALF;
        *at_mut("work", h, (k + 1) * d + k)? = T::HALF;
    }
    *at_mut("work", h, (d - 2) * d + d - 1)? = T::HALF;
    for j in 0..d {
        let slot = at_mut("work", h, j * d + d - 1)?;
        *slot = *slot - (at("coeffs", coeffs, j)? / at("coeffs", coeffs, d)?) * T::HALF;
    }
    Ok(())
}

// Two Newton steps at most, each kept only if it stays in `[-1, 1]` and lowers `|p|`.
fn polish<T: Float>(poly: &[T], scale: T, start: T) -> T {
    let mut x = start;
    for _ in 0..2 {
        let (p, dp) = value_derivative(poly, scale, x);
        if dp == T::ZERO {
            break;
        }
        let next = x - p / dp;
        if !(-T::ONE <= next && next <= T::ONE) {
            break;
        }
        if value_derivative(poly, scale, next).0.abs() >= p.abs() {
            break;
        }
        x = next;
    }
    x
}

// Insertion keeps the roots sorted even if polishing changes their order.
fn insert_sorted<T: Float>(out: &mut [T], count: usize, x: T) -> Result<(), Error> {
    let mut j = count;
    while j > 0 && at("out", out, j - 1)? > x {
        *at_mut("out", out, j)? = at("out", out, j - 1)?;
        j -= 1;
    }
    *at_mut("out", out, j)? = x;
    Ok(())
}

// Differentiate the Clenshaw recurrence. Scaling keeps large coefficients finite.
fn value_derivative<T: Float>(coeffs: &[T], scale: T, x: T) -> (T, T) {
    let (mut b1, mut b2) = (T::ZERO, T::ZERO);
    let (mut db1, mut db2) = (T::ZERO, T::ZERO);
    let Some((first, rest)) = coeffs.split_first() else {
        return (T::ZERO, T::ZERO);
    };
    for c in rest.iter().rev() {
        let b = *c / scale + T::TWO * x * b1 - b2;
        let db = T::TWO * b1 + T::TWO * x * db1 - db2;
        b2 = b1;
        b1 = b;
        db2 = db1;
        db1 = db;
    }
    (*first / scale + x * b1 - b2, b1 + x * db1 - db2)
}

/// Returns `[t_min, min, t_max, max]` on the closed interval.
///
/// Candidates are the ends and real roots of the derivative of the trimmed
/// series. The derivative uses the first `n` work entries; roots use the rest.
/// Equal values keep the smallest coordinate.
///
/// # Usage
///
/// Supply finite coefficients and `n + d*d + 2*d` work entries, where `n` is
/// the coefficient count and `d` is the degree after the trim rule of [`roots`].
/// The degree limit is [`MAX_ORDER`]. A zero series is allowed.
/// Repeated stationary roots have the limits of [`roots`]. Spec: `spec/extrema.yaml`.
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// `work` is unchanged on input validation failure. After validation, the
/// derivative and root search may change `work`, including on failure.
///
/// Checks run in this order: coefficients, degree limit, work length.
/// Empty, nonfinite, or excessive coefficients give the same errors as [`roots`].
/// Short work gives [`Error::SliceTooShort`] with name `"work"`.
/// [`Error::NoConvergence`] from the root search passes through.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::{Interval, roots::series_extrema};
/// let mut work = [0.0; 11];
/// assert_eq!(series_extrema(Interval::unit(), &[0.0_f64, 0.0, 1.0], &mut work)?,
///            [0.0, -1.0, -1.0, 1.0]);
/// # Ok::<(), ricemath_cheb::Error>(())
/// ```
///
/// # See also
///
/// - [`roots`] finds zeros of a series.
///
/// # References
///
/// - Method: `docs/methods/roots.md#series_extrema`
pub fn series_extrema<T: Float>(
    interval: Interval<T>,
    coeffs: &[T],
    work: &mut [T],
) -> Result<[T; 4], Error> {
    check_values("coeffs", coeffs)?;
    let scale = coeffs.iter().fold(T::ZERO, |m, c| m.max(c.abs()));
    let d = coeffs
        .iter()
        .rposition(|c| c.abs() > T::EPSILON * scale)
        .unwrap_or(0);
    if d > MAX_ORDER {
        return Err(Error::TooLarge {
            name: "coeffs",
            value: d,
            max: MAX_ORDER,
        });
    }
    let n = coeffs.len();
    check_min_len("work", work.len(), n + d * d + 2 * d)?;
    let a = interval.a();
    let value = crate::eval_series_on(interval, coeffs, a)?;
    let mut result = [a, value, a, value];
    let (deriv, rest) = work.split_at_mut(n);
    let (out, scratch) = rest.split_at_mut(d);
    let count = if d > 1 {
        let poly = prefix("coeffs", coeffs, d + 1)?;
        let deriv = prefix_mut("work", deriv, d + 1)?;
        crate::derivative(interval, poly, deriv)?;
        roots(interval, deriv, out, scratch)?
    } else {
        0
    };
    for t in prefix("work", out, count)?
        .iter()
        .copied()
        .chain(core::iter::once(interval.b()))
    {
        let y = crate::eval_series_on(interval, coeffs, t)?;
        if y < result[1] || (y == result[1] && t < result[0]) {
            result[0] = t;
            result[1] = y;
        }
        if y > result[3] || (y == result[3] && t < result[2]) {
            result[2] = t;
            result[3] = y;
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{insert_sorted, polish, value_derivative};
    use crate::Float;

    #[test]
    fn newton_keeps_only_in_range_improvements() {
        // Given a linear polynomial, when polished, then one step finds its root.
        assert_eq!(polish(&[-0.5_f64, 2.0], 2.0, 0.75), 0.25);
        assert_eq!(polish(&[0.5_f64, 2.0], 2.0, -0.75), -0.25);
        // Given an outside step or zero derivative, then the start is kept.
        assert_eq!(polish(&[2.0_f64, 1.0], 2.0, 0.0), 0.0);
        assert_eq!(polish(&[-2.0_f64, 1.0], 2.0, 0.0), 0.0);
        assert_eq!(polish(&[1.0_f64], 1.0, 0.25), 0.25);
        // Given an endpoint root, then a step to the closed boundary is kept.
        assert_eq!(polish(&[1.0_f64, 1.0], 1.0, 0.0), -1.0);
        assert_eq!(polish(&[-1.0_f64, 1.0], 1.0, 0.0), 1.0);
    }

    #[test]
    fn insertion_shifts_suffix_and_preserves_equal_bits() {
        // Given a sorted prefix, when inserted, then only its suffix moves.
        let mut out = [-0.75_f64, 0.25, 0.75, 9.0, 9.0];
        assert_eq!(insert_sorted(&mut out, 3, -0.25), Ok(()));
        assert_eq!(out, [-0.75, -0.25, 0.25, 0.75, 9.0]);
        assert_eq!(insert_sorted(&mut out, 4, -1.0), Ok(()));
        assert_eq!(out, [-1.0, -0.75, -0.25, 0.25, 0.75]);
        // Given equal zeros, then insertion preserves their bit order.
        let mut zeros = [-0.0_f64, 9.0];
        assert_eq!(insert_sorted(&mut zeros, 1, 0.0), Ok(()));
        assert_eq!(zeros.map(f64::to_bits), [(-0.0_f64).to_bits(), 0]);
    }

    #[test]
    fn value_and_derivative_match_expanded_polynomial() {
        // Given 1+2T1+3T2+4T3+5T4, then exact dyadic values agree with
        // 40x^4+16x^3-34x^2-10x+3 and 160x^3+48x^2-68x-10.
        for (x, value, derivative) in [(0.5, -6.0, -12.0), (-0.5, 0.0, 16.0)] {
            assert_eq!(
                value_derivative(&[1.0_f64, 2.0, 3.0, 4.0, 5.0], 1.0, x),
                (value, derivative)
            );
            assert_eq!(
                value_derivative(&[1.0_f32, 2.0, 3.0, 4.0, 5.0], 8.0, f32::from_f64(x)),
                (f32::from_f64(value) / 8.0, f32::from_f64(derivative) / 8.0)
            );
        }
    }
}
