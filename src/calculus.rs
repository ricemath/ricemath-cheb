//! Derivative and integrals of a Chebyshev series on an interval.
//!
//! The recurrences use the coefficients of `p(t) = sum_k c_k T_k(x)`, where
//! `x = interval.to_unit(t)`. Each routine checks its inputs before calculation.
//! Quadrature: transpose the values-to-coefficients map on moments `m_k = 2/(1-k*k)`
//! for even k, zero for odd k; O(n^2), no allocation. Mirrored nodes share one sum.
//! All output arrays belong to the caller. No work slice is needed.

use crate::error::{
    Error, at, at_mut, check_finite, check_len, check_slice, check_values, not_nan,
};
use crate::float::Float;
use crate::interval::Interval;

/// Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
///
/// Writes the coefficients of `dp/dt` into `out`, of length `coeffs.len()`.
///
/// Starting with zero terms above the degree, the recurrence is
/// `d_{k-1} = d_{k+1} + 2 k c_k`, for `k = N-1` down to 1.
/// Then `d_0` is halved and all terms are divided by the interval half width.
/// The last output coefficient is zero, also for a constant series.
///
/// # Usage
///
/// Use it for the series of `dp/dt`. For the opposite operation, use [`integral`](fn@crate::integral).
/// `coeffs` is 1 to [`MAX_LEN`](crate::MAX_LEN) finite coefficients on `interval`; `out.len() == coeffs.len()`.
/// The result is in the units of `p` divided by the units of `t`.
/// Common mistakes: give `out` the length `N - 1`; divide by the half width a second time.
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"coeffs"`): `coeffs` is empty.
/// - [`Error::TooLarge`] (name `"coeffs"`): `coeffs.len() > crate::MAX_LEN`.
/// - [`Error::InvalidInput`] (name `"coeffs"`): a coefficient is NaN or infinite.
/// - [`Error::LengthMismatch`] (name `"out"`): the output length is incorrect.
///
/// The checks run in this order. Errors leave `out` unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::{Interval, derivative};
/// let mut out = [0.0; 2];
/// derivative(Interval::new(0.0_f64, 4.0).unwrap(), &[1.0, 4.0], &mut out).unwrap();
/// assert_eq!(out, [2.0, 0.0]);
/// ```
///
/// # How it fits
///
/// Read the slope at a point with [`eval_series_on`](fn@crate::eval_series_on) on the result. [`integral`](fn@crate::integral) is the inverse, up to a constant. Find flat spots by passing the result to [`roots`](fn@crate::roots). Method: [derivative](https://en.wikipedia.org/wiki/Derivative).
///
/// # See also
///
/// - [`integral`](fn@crate::integral): the inverse, up to a constant
/// - [`eval_series_on`](fn@crate::eval_series_on): value of the derivative at a point
///
/// # References
///
/// - Method: `docs/methods/calculus.md#derivative`
/// - Mason and Handscomb (2002), Chebyshev Polynomials; locator: missing; read: none.
pub fn derivative<T: Float>(
    interval: Interval<T>,
    coeffs: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    check_values("coeffs", coeffs)?;
    let n = coeffs.len();
    check_len("out", out.len(), n)?;

    *at_mut("out", out, n - 1)? = T::ZERO;
    for k in (1..n).rev() {
        let higher = if k + 1 < n {
            at("out", out, k + 1)?
        } else {
            T::ZERO
        };
        *at_mut("out", out, k - 1)? = higher + T::TWO * T::from_usize(k) * at("coeffs", coeffs, k)?;
    }
    let first = at_mut("out", out, 0)?;
    *first = *first * T::HALF;
    let half = interval.half_width();
    for value in out {
        *value = *value / half;
    }
    Ok(())
}

/// Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
///
/// Writes the coefficients of the integral from `interval.a()` to `t`.
///
/// `out` must have `coeffs.len() + 1` entries. With absent input terms zero,
/// `C_k = (c_{k-1} - c_{k+1}) / (2k)` for `k >= 2`, and
/// `C_1 = (2 c_0 - c_2) / 2`. The constant is
/// `C_0 = -sum_{k>=1} (-1)^k C_k`, so the integral is zero at the left end.
/// All coefficients are multiplied by the interval half width.
///
/// # Usage
///
/// Use it for the antiderivative that is 0 at `a`. For one number, use [`definite_integral`](fn@crate::definite_integral).
/// `coeffs` is 1 to [`MAX_LEN`](crate::MAX_LEN) finite coefficients on `interval`; `out.len() == coeffs.len() + 1`.
/// The result is in the units of `p` times the units of `t`.
/// Common mistakes: give `out` the length `N`; multiply by the half width a second time.
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"coeffs"`): `coeffs` is empty.
/// - [`Error::TooLarge`] (name `"coeffs"`): `coeffs.len() > crate::MAX_LEN`.
/// - [`Error::InvalidInput`] (name `"coeffs"`): a coefficient is NaN or infinite.
/// - [`Error::LengthMismatch`] (name `"out"`): the output length is incorrect.
///
/// The checks run in this order. Errors leave `out` unchanged.
/// An input of length `MAX_LEN` needs an output of length `MAX_LEN + 1`.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::{Interval, integral};
/// let mut out = [0.0; 2];
/// integral(Interval::new(0.0_f64, 4.0).unwrap(), &[3.0], &mut out).unwrap();
/// assert_eq!(out, [6.0, 6.0]);
/// ```
///
/// # How it fits
///
/// Read the area up to a point with [`eval_series_on`](fn@crate::eval_series_on). Use [`definite_integral`](fn@crate::definite_integral) when you need only the total. [`derivative`](fn@crate::derivative) undoes it. Method: [integral](https://en.wikipedia.org/wiki/Integral).
///
/// # See also
///
/// - [`derivative`](fn@crate::derivative): the inverse operation
/// - [`definite_integral`](fn@crate::definite_integral): only the value over the whole interval
/// - [`eval_series_on`](fn@crate::eval_series_on): evaluates the integral series at `t`
///
/// # References
///
/// - Method: `docs/methods/calculus.md#integral`
/// - Mason and Handscomb (2002), Chebyshev Polynomials; locator: missing; read: none.
pub fn integral<T: Float>(interval: Interval<T>, coeffs: &[T], out: &mut [T]) -> Result<(), Error> {
    check_values("coeffs", coeffs)?;
    let n = coeffs.len();
    check_len("out", out.len(), n + 1)?;

    let mut constant = T::ZERO;
    for k in 1..=n {
        let lower = if k == 1 {
            T::TWO * at("coeffs", coeffs, 0)?
        } else {
            at("coeffs", coeffs, k - 1)?
        };
        let higher = if k + 1 < n {
            at("coeffs", coeffs, k + 1)?
        } else {
            T::ZERO
        };
        let value = (lower - higher) / (T::TWO * T::from_usize(k));
        *at_mut("out", out, k)? = value;
        constant = if k % 2 == 0 {
            constant - value
        } else {
            constant + value
        };
    }
    *at_mut("out", out, 0)? = constant;
    let half = interval.half_width();
    for value in out {
        *value = *value * half;
    }
    Ok(())
}

/// Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
///
/// Returns the integral of the series over `interval`.
///
/// Odd Chebyshev terms integrate to zero. The result is
/// `half * sum_{k even} 2 c_k / (1 - k^2)`, with `half` the interval half width.
///
/// # Usage
///
/// Use it for the integral over the whole of `[a, b]`. For other limits, use [`integral`](fn@crate::integral).
/// `coeffs` is 1 to [`MAX_LEN`](crate::MAX_LEN) finite coefficients on `interval`.
/// The result is in the units of `p` times the units of `t`. It needs no output slice.
/// Common mistakes: pass samples of `f` instead of coefficients; use an interval that is not that of the series.
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"coeffs"`): `coeffs` is empty.
/// - [`Error::TooLarge`] (name `"coeffs"`): `coeffs.len() > crate::MAX_LEN`.
/// - [`Error::InvalidInput`] (name `"coeffs"`): a coefficient is NaN or infinite, or the integral overflows.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::{Interval, definite_integral};
/// let iv = Interval::new(0.0_f64, 4.0).unwrap();
/// assert_eq!(definite_integral(iv, &[3.0]).unwrap(), 12.0);
/// ```
///
/// # How it fits
///
/// It gives the value at the right end of the series that [`integral`](fn@crate::integral) builds, with no output list. Make the coefficients with [`from_fn_adaptive`](fn@crate::from_fn_adaptive) first. Method: [numerical integration](https://en.wikipedia.org/wiki/Numerical_integration).
///
/// # See also
///
/// - [`integral`](fn@crate::integral): the series of the integral from `a` to `t`
/// - [`from_fn_adaptive`](fn@crate::from_fn_adaptive): makes the coefficients from a function
///
/// # References
///
/// - Method: `docs/methods/calculus.md#definite_integral`
pub fn definite_integral<T: Float>(interval: Interval<T>, coeffs: &[T]) -> Result<T, Error> {
    check_values("coeffs", coeffs)?;
    let mut sum = T::ZERO;
    for (k, &c) in coeffs.iter().enumerate().step_by(2) {
        let index = T::from_usize(k);
        sum = sum + c * T::TWO / (T::ONE - index * index);
    }
    let value = interval.half_width() * sum;
    if !value.is_finite() {
        return Err(Error::InvalidInput {
            name: "coeffs",
            reason: "the integral overflows",
        });
    }
    Ok(value)
}
/// Returns `dp/dt` with one Clenshaw sum in the second-kind basis.
/// # Usage
/// Pass finite coefficients (1 to `MAX_LEN`) and finite `t`. Outside points have no accuracy promise. Units: `p/t`.
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
/// Checks `coeffs` as [`derivative`] does, then rejects nonfinite `t` (`InvalidInput`, name `t`).
/// # Examples
/// ```
/// assert_eq!(ricemath_cheb::calculus::derivative_at(ricemath_cheb::Interval::unit(), &[1.0_f64], 0.5), Ok(0.0));
/// ```
/// # See also
/// [`derivative`] returns the derivative series; [`derivative_n`] repeats differentiation.
///
/// # References
///
/// - Method: `docs/methods/calculus.md#derivative_at`
/// - Mason and Handscomb (2002), Chebyshev Polynomials; locator: missing; read: none.
pub fn derivative_at<T: Float>(interval: Interval<T>, coeffs: &[T], t: T) -> Result<T, Error> {
    check_values("coeffs", coeffs)?;
    check_finite("t", t)?;
    let x = interval.to_unit(t);
    let (mut next, mut higher) = (T::ZERO, T::ZERO);
    for (k, &c) in coeffs.iter().enumerate().skip(1).rev() {
        let value = T::from_usize(k) * c + T::TWO * x * next - higher;
        (next, higher) = (value, next);
    }
    not_nan("coeffs", next / interval.half_width())
}
/// Writes the `m`-th derivative series without work space.
/// # Usage
/// Pass finite coefficients and an equal-length output. Order zero copies; `m >= coeffs.len()` gives zeros. Units: `p/t^m`.
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
/// Checks `coeffs` and output length as [`derivative`] does. Errors leave `out` unchanged.
/// # Examples
/// ```
/// use ricemath_cheb::{Interval, calculus::derivative_n};
/// let mut out = [0.0; 2]; derivative_n(Interval::unit(), &[1.0_f64, 2.0], 1, &mut out).unwrap();
/// assert_eq!(out, [2.0, 0.0]);
/// ```
/// # See also
/// [`derivative`] differentiates once; [`derivative_at`] returns one value.
///
/// # References
///
/// - Method: `docs/methods/calculus.md#derivative_n`
/// - Mason and Handscomb (2002), Chebyshev Polynomials; locator: missing; read: none.
pub fn derivative_n<T: Float>(
    interval: Interval<T>,
    coeffs: &[T],
    m: usize,
    out: &mut [T],
) -> Result<(), Error> {
    check_values("coeffs", coeffs)?;
    let n = coeffs.len();
    check_len("out", out.len(), n)?;
    if m >= n {
        out.fill(T::ZERO);
        return Ok(());
    }
    out.copy_from_slice(coeffs);
    for _ in 0..m {
        let (mut next, mut higher) = (T::ZERO, T::ZERO);
        for (k, value) in out.iter_mut().enumerate().rev() {
            let saved = next;
            next = higher + T::TWO * T::from_usize(k) * *value;
            higher = saved;
            *value = if k == 0 { saved * T::HALF } else { saved } / interval.half_width();
        }
    }
    Ok(())
}
/// Returns the oriented integral from `u` to `v`, without an output slice.
/// # Usage
/// Pass finite coefficients (1 to `MAX_LEN`) and finite limits in interval units. Units: `p*t`.
/// Reversed limits change the sign. Outside limits have no accuracy promise.
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
/// Checks `coeffs` as [`derivative`] does, then nonfinite `u`, then `v` (`InvalidInput` with that name).
/// # Examples
/// ```
/// assert_eq!(ricemath_cheb::calculus::integral_between(ricemath_cheb::Interval::unit(), &[2.0_f64], -0.5, 0.5), Ok(2.0));
/// ```
/// # See also
/// [`integral`] returns the integral series; [`definite_integral`] uses the full interval.
///
/// # References
///
/// - Method: `docs/methods/calculus.md#integral_between`
/// - Mason and Handscomb (2002), Chebyshev Polynomials; locator: missing; read: none.
pub fn integral_between<T: Float>(
    interval: Interval<T>,
    coeffs: &[T],
    u: T,
    v: T,
) -> Result<T, Error> {
    check_values("coeffs", coeffs)?;
    check_finite("u", u)?;
    check_finite("v", v)?;
    let primitive = |t| -> Result<T, Error> {
        let x = interval.to_unit(t);
        let (mut next, mut higher) = (T::ZERO, T::ZERO);
        for k in (1..=coeffs.len()).rev() {
            let lower = at("coeffs", coeffs, k - 1)? * if k == 1 { T::TWO } else { T::ONE };
            let upper = coeffs.get(k + 1).copied().unwrap_or(T::ZERO);
            let value = (lower - upper) / (T::TWO * T::from_usize(k)) + T::TWO * x * next - higher;
            (next, higher) = (value, next);
        }
        Ok(x * next - higher)
    };
    not_nan(
        "coeffs",
        interval.half_width() * (primitive(v)? - primitive(u)?),
    )
}

/// Writes Clenshaw-Curtis weights for second-kind points in rising order.
/// # Usage
/// Use 1 to [`crate::MAX_LEN`] entries for the degree `out.len()-1` interpolant on `[-1,1]`; multiply by the interval half width for mapped nodes.
/// # Units and precision
///
/// Units: the weights are in units of the interval length (the sum is the length `b - a`); multiply by function values for the integral.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
/// Empty or excessive lengths give [`Error::EmptySlice`] or [`Error::TooLarge`] (`"out"`), before writes.
/// # Examples
/// ```
/// ricemath_cheb::calculus::clenshaw_curtis_weights(&mut [0.0_f64; 2]).unwrap();
/// ```
/// # See also
/// [`crate::chebyshev_points_second`], [`definite_integral`], [`fejer_weights`].
///
/// # References
///
/// - Method: `docs/methods/calculus.md#clenshaw_curtis_weights`
/// - Trefethen (2013), Approximation Theory and Approximation Practice; locator: missing; read: none.
pub fn clenshaw_curtis_weights<T: Float>(out: &mut [T]) -> Result<(), Error> {
    quadrature_weights(out, false)
}
/// Writes Fejer first-rule weights for first-kind points in rising order.
/// # Usage
/// Use 1 to [`crate::MAX_LEN`] entries for the degree `out.len()-1` interpolant on `[-1,1]`; multiply by the interval half width for mapped nodes.
/// # Errors
/// Empty or excessive lengths give [`Error::EmptySlice`] or [`Error::TooLarge`] (`"out"`), before writes.
/// # Examples
/// ```
/// ricemath_cheb::calculus::fejer_weights(&mut [0.0_f32; 1]).unwrap();
/// ```
/// # See also
/// [`crate::chebyshev_points_first`], [`clenshaw_curtis_weights`], [`definite_integral`].
///
/// # References
///
/// - Method: `docs/methods/calculus.md#fejer_weights`
/// - Trefethen (2013), Approximation Theory and Approximation Practice; locator: missing; read: none.
pub fn fejer_weights<T: Float>(out: &mut [T]) -> Result<(), Error> {
    quadrature_weights(out, true)
}
fn quadrature_weights<T: Float>(out: &mut [T], first: bool) -> Result<(), Error> {
    let n = out.len();
    check_slice("out", n)?;
    let m = if first { n } else { (n - 1).max(1) };
    for j in 0..n.div_ceil(2) {
        let mut sum = T::ONE;
        for k in (2..n).step_by(2) {
            let den = if first { 2 * n } else { m };
            let node = if first { 2 * j + 1 } else { j };
            let r = (k * node) % (2 * den);
            let angle = T::PI * T::from_usize(r) / T::from_usize(den);
            let index = T::from_usize(k);
            let term = T::TWO / (T::ONE - index * index) * angle.cos();
            let half = !first && k == n - 1;
            sum = sum + term * if half { T::HALF } else { T::ONE };
        }
        let mut weight = sum * T::TWO / T::from_usize(m);
        if !first && n > 1 && j == 0 {
            weight = weight * T::HALF;
        }
        *at_mut("out", out, j)? = weight;
        *at_mut("out", out, n - 1 - j)? = weight;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/calculus.rs"]
mod forms;
pub use forms::*;
