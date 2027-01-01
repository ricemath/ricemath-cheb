//! Barycentric interpolation on Chebyshev points of both kinds on `[-1, 1]`.
//!
//! The second barycentric formula is
//! `p(x) = sum_j(w_j values[j] / (x - x_j)) / sum_j(w_j / (x - x_j))`.
//! At a point `x_j`, the result is `values[j]` exactly. Points are in rising order.
//! Spec: `spec/barycentric.yaml`. Source: Berrut and Trefethen (2004),
//! *Barycentric Lagrange interpolation*, SIAM Review 46(3), Eq. (4.2), p. 505;
//! `read: via` the planner-supplied excerpt of that work.
//! The code is written from the formulas in the spec. It allocates nothing.

use crate::error::{Error, check_finite, check_slice, check_values, not_nan};
use crate::float::Float;
use crate::points::{point_first, point_second};

fn weight_second<T: Float>(j: usize, n: usize) -> T {
    let magnitude = if n > 1 && (j == 0 || j == n - 1) {
        T::HALF
    } else {
        T::ONE
    };
    if j % 2 == 0 { magnitude } else { -magnitude }
}

fn weight_first<T: Float>(j: usize, n: usize) -> T {
    let magnitude = (T::PI * T::from_usize(2 * j + 1) / T::from_usize(2 * n)).sin();
    if j % 2 == 0 { magnitude } else { -magnitude }
}

/// Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
///
/// Writes the second-kind weights for `n = out.len()` points.
///
/// `w_j = (-1)^j`, with each end halved when `n > 1`. For `n = 1`, `w_0 = 1`.
/// The formula is published in Berrut and Trefethen (2004), Eqs. (5.3), (5.4),
/// p. 506; `read: via` the planner-supplied excerpt of that work.
///
/// # Usage
///
/// Use it to read the second-kind weights. For first-kind points, use [`barycentric_weights_first`](fn@crate::barycentric_weights_first).
/// `out.len()` is the number of points, 1 to [`MAX_LEN`](crate::MAX_LEN). The weights have no units.
/// [`barycentric_eval`](fn@crate::barycentric_eval) computes them itself: you do not need this call to interpolate.
/// Common mistake: use these weights with points of the first kind.
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"out"`): `out` is empty.
/// - [`Error::TooLarge`] (name `"out"`): `out.len() > crate::MAX_LEN`.
///
/// The output is unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::barycentric_weights_second;
/// let mut w = [0.0_f64; 3];
/// barycentric_weights_second(&mut w).unwrap();
/// assert_eq!(w, [0.5, -1.0, 0.5]);
/// ```
///
/// # How it fits
///
/// [`barycentric_eval`](fn@crate::barycentric_eval) computes these weights by itself, so you need this call only to look at them. [`barycentric_weights_first`](fn@crate::barycentric_weights_first) is the first-kind version. Method: [barycentric interpolation](https://en.wikipedia.org/wiki/Lagrange_polynomial#Barycentric_form).
///
/// # See also
///
/// - [`barycentric_weights_first`](fn@crate::barycentric_weights_first): weights of the first-kind points
/// - [`chebyshev_points_second`](fn@crate::chebyshev_points_second): the points of these weights
/// - [`barycentric_eval`](fn@crate::barycentric_eval): interpolation with these weights
///
/// # References
///
/// - Method: `docs/methods/barycentric.md#barycentric_weights_second`
/// - Berrut and Trefethen (2004), Barycentric Lagrange Interpolation; locator: Eqs. (5.3), (5.4), p. 506; read: via, via berrut2004.
pub fn barycentric_weights_second<T: Float>(out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len())?;
    let n = out.len();
    for (j, w) in out.iter_mut().enumerate() {
        *w = weight_second(j, n);
    }
    Ok(())
}

/// Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
///
/// Writes the first-kind weights for `n = out.len()` points.
///
/// `w_j = (-1)^j sin(pi (2j+1) / (2n))`.
/// The formula is published in Berrut and Trefethen (2004), Eqs. (5.3), (5.4),
/// p. 506; `read: via` the planner-supplied excerpt of that work.
///
/// # Usage
///
/// Use it to read the first-kind weights. For second-kind points, use [`barycentric_weights_second`](fn@crate::barycentric_weights_second).
/// `out.len()` is the number of points, 1 to [`MAX_LEN`](crate::MAX_LEN). The weights have no units.
/// [`barycentric_eval_first`](fn@crate::barycentric_eval_first) computes them itself: you do not need this call to interpolate.
/// Common mistake: use these weights with points of the second kind.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"out"`): `out` is empty.
/// - [`Error::TooLarge`] (name `"out"`): `out.len() > crate::MAX_LEN`.
///
/// The output is unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::barycentric_weights_first;
/// let mut w = [0.0_f32; 1];
/// barycentric_weights_first(&mut w).unwrap();
/// assert_eq!(w, [1.0]);
/// ```
///
/// # How it fits
///
/// [`barycentric_eval_first`](fn@crate::barycentric_eval_first) computes them by itself. See [`barycentric_weights_second`](fn@crate::barycentric_weights_second) for the other kind. Method: [barycentric interpolation](https://en.wikipedia.org/wiki/Lagrange_polynomial#Barycentric_form).
///
/// # See also
///
/// - [`barycentric_weights_second`](fn@crate::barycentric_weights_second): weights of the second-kind points
/// - [`chebyshev_points_first`](fn@crate::chebyshev_points_first): the points of these weights
/// - [`barycentric_eval_first`](fn@crate::barycentric_eval_first): interpolation with these weights
///
/// # References
///
/// - Method: `docs/methods/barycentric.md#barycentric_weights_first`
/// - Berrut and Trefethen (2004), Barycentric Lagrange Interpolation; locator: Eqs. (5.3), (5.4), p. 506; read: via, via berrut2004.
pub fn barycentric_weights_first<T: Float>(out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len())?;
    let n = out.len();
    for (j, w) in out.iter_mut().enumerate() {
        *w = weight_first(j, n);
    }
    Ok(())
}

fn interpolate<T: Float>(values: &[T], x: T, first: bool) -> Result<T, Error> {
    check_values("values", values)?;
    check_finite("x", x)?;
    let n = values.len();
    let mut numerator = T::ZERO;
    let mut denominator = T::ZERO;
    for (j, &value) in values.iter().enumerate() {
        let point: T = if first {
            point_first(j, n)
        } else {
            point_second(j, n)
        };
        if x == point {
            return Ok(value);
        }
        let weight: T = if first {
            weight_first(j, n)
        } else {
            weight_second(j, n)
        };
        let term = weight / (x - point);
        numerator = numerator + term * value;
        denominator = denominator + term;
    }
    Ok(numerator / denominator)
}

/// Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
///
/// Evaluates the interpolant of `values` at the second-kind Chebyshev points.
///
/// Uses `p(x) = sum_j(w_j values[j] / (x-x_j)) / sum_j(w_j / (x-x_j))`,
/// with [`barycentric_weights_second`]. At a point, returns `values[j]` exactly.
/// Accuracy is specified for `x` in `[-1, 1]`.
/// The formula is published in Berrut and Trefethen (2004), Eq. (4.2),
/// p. 505; `read: via` the planner-supplied excerpt of that work.
///
/// # Usage
///
/// Use it for values at second-kind points. For first-kind points, use [`barycentric_eval_first`](fn@crate::barycentric_eval_first).
/// `values[j]` is the sample at point `j` of [`chebyshev_points_second`](fn@crate::chebyshev_points_second), in rising order.
/// Give 1 to [`MAX_LEN`](crate::MAX_LEN) finite values. `x` is finite; accuracy is stated for `[-1, 1]`.
/// For `t` on `[a, b]`, first map it with [`Interval::to_unit`](crate::Interval::to_unit).
/// Common mistakes: values in falling order; values sampled at points of the first kind.
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// The routine checks `values` before `x`.
///
/// - [`Error::EmptySlice`] (name `"values"`): `values` is empty.
/// - [`Error::TooLarge`] (name `"values"`): `values.len() > crate::MAX_LEN`.
/// - [`Error::InvalidInput`] (name `"values"`): a value is NaN or infinite.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::barycentric_eval;
/// assert_eq!(barycentric_eval(&[2.0_f64, 5.0, 7.0], -1.0), Ok(2.0));
/// ```
///
/// # How it fits
///
/// Take the values at the points from [`chebyshev_points_second`](fn@crate::chebyshev_points_second). Use [`eval_series`](fn@crate::eval_series) if you hold coefficients, and [`barycentric_eval_first`](fn@crate::barycentric_eval_first) for first-kind points. Method: [barycentric interpolation](https://en.wikipedia.org/wiki/Lagrange_polynomial#Barycentric_form).
///
/// # See also
///
/// - [`barycentric_eval_first`](fn@crate::barycentric_eval_first): the same for first-kind points
/// - [`chebyshev_points_second`](fn@crate::chebyshev_points_second): the points to sample at
/// - [`eval_series`](fn@crate::eval_series): evaluates from coefficients instead of values
///
/// # References
///
/// - Method: `docs/methods/barycentric.md#barycentric_eval`
/// - Berrut and Trefethen (2004), Barycentric Lagrange Interpolation; locator: Eq. (4.2), p. 505; read: via, via berrut2004.
/// - Higham (2004), The numerical stability of barycentric Lagrange interpolation; locator: missing; read: none.
pub fn barycentric_eval<T: Float>(values: &[T], x: T) -> Result<T, Error> {
    interpolate(values, x, false).and_then(|v| not_nan("values", v))
}

/// Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
///
/// Evaluates the interpolant of `values` at the first-kind Chebyshev points.
///
/// Uses `p(x) = sum_j(w_j values[j] / (x-x_j)) / sum_j(w_j / (x-x_j))`,
/// with [`barycentric_weights_first`]. At a point, returns `values[j]` exactly.
/// Accuracy is specified for `x` in `[-1, 1]`.
/// The formula is published in Berrut and Trefethen (2004), Eq. (4.2),
/// p. 505; `read: via` the planner-supplied excerpt of that work.
///
/// # Usage
///
/// Use it for values at first-kind points. For second-kind points, use [`barycentric_eval`](fn@crate::barycentric_eval).
/// `values[j]` is the sample at point `j` of [`chebyshev_points_first`](fn@crate::chebyshev_points_first), in rising order.
/// Give 1 to [`MAX_LEN`](crate::MAX_LEN) finite values. `x` is finite; accuracy is stated for `[-1, 1]`.
/// For `t` on `[a, b]`, first map it with [`Interval::to_unit`](crate::Interval::to_unit).
/// Common mistakes: values in falling order; values sampled at points of the second kind.
///
/// # Errors
///
/// The routine checks `values` before `x`.
///
/// - [`Error::EmptySlice`] (name `"values"`): `values` is empty.
/// - [`Error::TooLarge`] (name `"values"`): `values.len() > crate::MAX_LEN`.
/// - [`Error::InvalidInput`] (name `"values"`): a value is NaN or infinite.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::barycentric_eval_first;
/// assert_eq!(barycentric_eval_first(&[2.0_f32, 5.0, 7.0], 0.0), Ok(5.0));
/// ```
///
/// # How it fits
///
/// Take the values at the points from [`chebyshev_points_first`](fn@crate::chebyshev_points_first). See [`barycentric_eval`](fn@crate::barycentric_eval) for second-kind points. Method: [barycentric interpolation](https://en.wikipedia.org/wiki/Lagrange_polynomial#Barycentric_form).
///
/// # See also
///
/// - [`barycentric_eval`](fn@crate::barycentric_eval): the same for second-kind points
/// - [`chebyshev_points_first`](fn@crate::chebyshev_points_first): the points to sample at
/// - [`eval_series`](fn@crate::eval_series): evaluates from coefficients instead of values
///
/// # References
///
/// - Method: `docs/methods/barycentric.md#barycentric_eval_first`
/// - Berrut and Trefethen (2004), Barycentric Lagrange Interpolation; locator: Eq. (4.2), p. 505; read: via, via berrut2004.
/// - Higham (2004), The numerical stability of barycentric Lagrange interpolation; locator: missing; read: none.
pub fn barycentric_eval_first<T: Float>(values: &[T], x: T) -> Result<T, Error> {
    interpolate(values, x, true).and_then(|v| not_nan("values", v))
}

fn derivative<T: Float>(values: &[T], x: T, first: bool) -> Result<T, Error> {
    check_values("values", values)?;
    check_finite("x", x)?;
    let n = values.len();
    if n == 1 {
        return Ok(T::ZERO);
    }
    let point = if first {
        point_first::<T>
    } else {
        point_second::<T>
    };
    let weight = if first {
        weight_first::<T>
    } else {
        weight_second::<T>
    };
    if let Some(k) = (0..n).find(|&j| x == point(j, n)) {
        let mut sum = T::ZERO;
        let center = values.get(k).copied().unwrap_or(T::ZERO);
        for (j, &value) in values.iter().enumerate() {
            if j != k {
                sum = sum + (weight(j, n) / weight(k, n)) * (value - center) / (x - point(j, n));
            }
        }
        return Ok(sum);
    }
    // Subtract the nearest sample and multiply numerator and denominator by
    // x-x_k. This is the same quotient, with the nearest pole removed.
    // Differentiate the scaled quotient. Constant samples then give exact zero,
    // and a rounded interpolated value is never subtracted from each sample.
    let mut nearest = 0;
    let mut distance = (x - point(0, n)).abs();
    for j in 1..n {
        let candidate = (x - point(j, n)).abs();
        if candidate < distance {
            nearest = j;
            distance = candidate;
        }
    }
    let anchor = point(nearest, n);
    let center = values.get(nearest).copied().unwrap_or(T::ZERO);
    let mut numerator = T::ZERO;
    let mut denominator = weight(nearest, n);
    let mut numerator_derivative = T::ZERO;
    let mut denominator_derivative = T::ZERO;
    for (j, &value) in values.iter().enumerate() {
        if j != nearest {
            let node = point(j, n);
            let delta = x - node;
            let term = weight(j, n) * ((x - anchor) / delta);
            let differentiated = (weight(j, n) * ((anchor - node) / delta)) / delta;
            numerator = numerator + term * (value - center);
            denominator = denominator + term;
            numerator_derivative = numerator_derivative + differentiated * (value - center);
            denominator_derivative = denominator_derivative + differentiated;
        }
    }
    Ok((numerator_derivative - (numerator / denominator) * denominator_derivative) / denominator)
}

/// Evaluates the derivative of the interpolant at second-kind points.
/// # Usage
/// Give 1 to [`crate::MAX_LEN`] finite samples in rising point order, and finite `x`.
/// One sample gives zero. Accuracy is stated on `[-1, 1]`, except very near a node.
/// # Units and precision
///
/// Units: the result is in unit of the values per unit of `x`.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
/// Checks `values` before `x`, as [`barycentric_eval`]: `EmptySlice` or `TooLarge`
/// with name `"values"`; `InvalidInput` with name `"values"` for nonfinite samples,
/// or name `"x"` for a nonfinite coordinate.
/// # Examples
/// ```
/// use ricemath_cheb::barycentric::barycentric_derivative;
/// assert_eq!(barycentric_derivative(&[1.0_f64, 1.0], 0.0), Ok(0.0));
/// ```
/// # See also
/// [`barycentric_derivative_first`] uses first-kind points; [`barycentric_eval`] gives the value.
///
/// # References
///
/// - Method: `docs/methods/barycentric.md#barycentric_derivative`
pub fn barycentric_derivative<T: Float>(values: &[T], x: T) -> Result<T, Error> {
    derivative(values, x, false).and_then(|v| not_nan("values", v))
}

/// Evaluates the derivative of the interpolant at first-kind points.
/// # Usage
/// Give finite samples in rising first-kind point order, and finite `x`.
/// The length is 1 to [`crate::MAX_LEN`]; one sample gives zero.
/// Accuracy is stated on `[-1, 1]`, except very near a node; exact nodes are supported.
/// # Errors
/// Uses the checks and error names of [`barycentric_derivative`].
/// # Examples
/// ```
/// use ricemath_cheb::barycentric::barycentric_derivative_first;
/// assert_eq!(barycentric_derivative_first(&[3.0_f32], 0.5), Ok(0.0));
/// ```
/// # See also
/// [`barycentric_derivative`] uses second-kind points; [`barycentric_eval_first`] gives the value.
///
/// # References
///
/// - Method: `docs/methods/barycentric.md#barycentric_derivative`
pub fn barycentric_derivative_first<T: Float>(values: &[T], x: T) -> Result<T, Error> {
    derivative(values, x, true).and_then(|v| not_nan("values", v))
}

#[rustfmt::skip]
#[path = "generated/barycentric.rs"]
mod forms;
pub use forms::*;
