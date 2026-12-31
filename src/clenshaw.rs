//! Values of a Chebyshev series `p(x) = sum_{k < N} c_k T_k(x)` by the Clenshaw recurrence,
//! on `[-1, 1]` and on an interval `[a, b]`.
//!
//! Source: the recurrence `T_{k+1}(x) = 2 x T_k(x) - T_{k-1}(x)` and Clenshaw's backward sum
//! `b_k = c_k + 2 x b_{k+1} - b_{k+2}`, `p(x) = c_0 + x b_1 - b_2` (Clenshaw 1955, read: none;
//! the form is derived from the recurrence). Written in the seed of the crate. Spec:
//! `spec/eval_series.yaml`.

use crate::error::{Error, check_finite, check_values, not_nan};
use crate::float::Float;
use crate::interval::Interval;

/// The Clenshaw sum without input checks (`coeffs` not empty).
pub(crate) fn clenshaw<T: Float>(coeffs: &[T], x: T) -> T {
    let mut b1 = T::ZERO;
    let mut b2 = T::ZERO;
    let Some((&first, rest)) = coeffs.split_first() else {
        return T::ZERO;
    };
    for &c in rest.iter().rev() {
        let b0 = c + T::TWO * x * b1 - b2;
        b2 = b1;
        b1 = b0;
    }
    first + x * b1 - b2
}

/// Tells you the value of a series at one point, when the series lives on the range -1 to 1.
///
/// The value `sum_{k < N} c_k T_k(x)` of the series `coeffs` (`N = coeffs.len()`) at `x`.
///
/// Every finite `x` is accepted; the accuracy statement of the spec holds for `x` in
/// `[-1, 1]`. Outside it the value grows like `|2x|^(N-1)` and has no accuracy promise.
///
/// # Usage
///
/// Use it when `x` is already on `[-1, 1]`. For `t` on `[a, b]`, use [`eval_series_on`](fn@crate::eval_series_on).
/// `coeffs` is 1 to [`MAX_LEN`](crate::MAX_LEN) finite values, `c_0` first; `x` is finite and has no units.
/// In `f32`, the accuracy unit uses `EPSILON = 2^-23`, and the check factor is 256 (128 in `f64`).
/// Common mistakes: pass `t` of `[a, b]` as `x`; halve `c_0` (the sum uses `c_0` as it is).
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"coeffs"`): `coeffs` is empty.
/// - [`Error::TooLarge`] (name `"coeffs"`): `coeffs.len() > MAX_LEN`.
/// - [`Error::InvalidInput`] (name `"coeffs"`): a coefficient is NaN or infinite.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::eval_series;
/// // 1 + 2 T_1(x) + 3 T_2(x) at x = 0.5: 1 + 1 + 3 * (-0.5)
/// assert_eq!(eval_series(&[1.0_f64, 2.0, 3.0], 0.5), Ok(0.5));
/// ```
///
/// # How it fits
///
/// Use [`eval_series_on`](fn@crate::eval_series_on) when your point is on your own interval. Use [`barycentric_eval`](fn@crate::barycentric_eval) if you hold values and not coefficients. Method: [Clenshaw algorithm](https://en.wikipedia.org/wiki/Clenshaw_algorithm).
///
/// # See also
///
/// - [`eval_series_on`](fn@crate::eval_series_on): the same on an interval
/// - [`coeffs_to_values`](fn@crate::coeffs_to_values): values at all second-kind points
/// - [`barycentric_eval`](fn@crate::barycentric_eval): interpolates from values instead of coefficients
///
/// # References
///
/// - Method: `docs/methods/clenshaw.md#eval_series`
/// - Clenshaw (1955), A note on the summation of Chebyshev series; locator: missing; read: none.
/// - Mason and Handscomb (2002), Chebyshev Polynomials; locator: missing; read: none.
pub fn eval_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error> {
    check_values("coeffs", coeffs)?;
    check_finite("x", x)?;
    not_nan("coeffs", clenshaw(coeffs, x))
}

/// Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
///
/// The value `sum_{k < N} c_k T_k(x)`, `x = interval.to_unit(t)`, of the series `coeffs` on
/// `interval` at the point `t`.
///
/// # Usage
///
/// Use it for a series on `[a, b]`. If `x` is already on `[-1, 1]`, use [`eval_series`](fn@crate::eval_series).
/// `coeffs` is 1 to [`MAX_LEN`](crate::MAX_LEN) finite values; `t` is finite, in the units of the interval.
/// Accuracy is stated for `t` in `[a, b]`; outside, there is no accuracy promise.
/// In `f32`, the accuracy unit uses `EPSILON = 2^-23`, and the check factor is 256 (128 in `f64`).
/// An interval far from 0, such as `[1000, 1001]`, loses digits in the map.
/// Common mistake: map `t` to `[-1, 1]` yourself before the call.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"coeffs"`): `coeffs` is empty.
/// - [`Error::TooLarge`] (name `"coeffs"`): `coeffs.len() > crate::MAX_LEN`.
/// - [`Error::InvalidInput`] (name `"coeffs"`): a coefficient is NaN or infinite.
/// - [`Error::InvalidInput`] (name `"t"`): `t` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::{Interval, eval_series_on};
/// let iv = Interval::new(0.0_f64, 4.0).unwrap();
/// // T_1 on [0, 4] is (t - 2) / 2
/// assert_eq!(eval_series_on(iv, &[0.0, 1.0], 3.0), Ok(0.5));
/// ```
///
/// # How it fits
///
/// Build the coefficients with [`from_fn`](fn@crate::from_fn) or [`values_to_coeffs`](fn@crate::values_to_coeffs). Use [`eval_series`](fn@crate::eval_series) if your range is -1 to 1. Method: [Clenshaw algorithm](https://en.wikipedia.org/wiki/Clenshaw_algorithm).
///
/// # See also
///
/// - [`eval_series`](fn@crate::eval_series): the same on `[-1, 1]`
/// - [`from_fn`](fn@crate::from_fn): makes the coefficients on an interval
/// - [`roots`](fn@crate::roots): finds `t` where the series is 0
///
/// # References
///
/// - Same method as `eval_series`.
pub fn eval_series_on<T: Float>(interval: Interval<T>, coeffs: &[T], t: T) -> Result<T, Error> {
    check_values("coeffs", coeffs)?;
    check_finite("t", t)?;
    not_nan("coeffs", clenshaw(coeffs, interval.to_unit(t)))
}

#[rustfmt::skip]
#[path = "generated/clenshaw.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{eval_series, eval_series_on};
    use crate::error::Error;
    use crate::interval::Interval;

    #[test]
    fn values_and_errors() {
        assert_eq!(eval_series(&[2.5_f32], 0.3), Ok(2.5));
        assert_eq!(eval_series(&[0.0_f64, 0.0, 0.0, 1.0], -1.0), Ok(-1.0));
        assert_eq!(
            eval_series::<f64>(&[], 0.0),
            Err(Error::EmptySlice { name: "coeffs" })
        );
        assert!(matches!(
            eval_series(&[1.0_f64, f64::NAN], 0.0),
            Err(Error::InvalidInput { name: "coeffs", .. })
        ));
        assert!(matches!(
            eval_series(&[1.0_f32], f32::INFINITY),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        let iv = Interval::new(-3.0_f64, -2.5).unwrap();
        assert!(matches!(
            eval_series_on(iv, &[1.0], f64::NAN),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
}
