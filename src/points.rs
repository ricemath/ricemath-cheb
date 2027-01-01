//! Chebyshev points of the first and of the second kind on `[-1, 1]`, in rising order.
//!
//! Source: the definitions `x_j = -cos(pi (2j+1) / (2n))` (first kind, the zeros of `T_n`)
//! and `x_j = -cos(pi j / (n-1))` (second kind, the extrema of `T_{n-1}`), written in the sine
//! form `sin(pi (2j+1-n) / (2n))` and `sin(pi (2j-m) / (2m))`, `m = n - 1`, so that the set is
//! symmetric to the last bit. Written in the seed of the crate from these formulas. Spec:
//! `spec/chebyshev_points.yaml`.

use crate::error::{Error, check_slice};
use crate::float::Float;

/// The sine of `pi * num / den` with the sign of `neg` (`den > 0`).
fn sine_point<T: Float>(num: usize, den: usize, neg: bool) -> T {
    let s = (T::PI * T::from_usize(num) / T::from_usize(den)).sin();
    if neg { -s } else { s }
}

/// The point `j` of the `n` Chebyshev points of the second kind (`j < n`, `n >= 1`).
pub(crate) fn point_second<T: Float>(j: usize, n: usize) -> T {
    if n == 1 {
        return T::ZERO;
    }
    let m = n - 1;
    if j == 0 {
        -T::ONE
    } else if j == m {
        T::ONE
    } else if 2 * j < m {
        sine_point(m - 2 * j, 2 * m, true)
    } else {
        sine_point(2 * j - m, 2 * m, false)
    }
}

/// The point `j` of the `n` Chebyshev points of the first kind (`j < n`, `n >= 1`).
pub(crate) fn point_first<T: Float>(j: usize, n: usize) -> T {
    let (p, q) = (2 * j + 1, n);
    if p < q {
        sine_point(q - p, 2 * n, true)
    } else {
        sine_point(p - q, 2 * n, false)
    }
}

/// Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
///
/// Writes the `n = out.len()` Chebyshev points of the first kind,
/// `x_j = -cos(pi (2j+1) / (2n))`, in rising order.
///
/// The points are the zeros of `T_n`. They are symmetric to the last bit
/// (`x_j = -x_{n-1-j}`), and the middle point of an odd `n` is 0 exactly.
///
/// # Usage
///
/// Use this for interior sample nodes: `1 <= out.len() <= 4097`.
/// The output coordinates are dimensionless and lie in `[-1, 1]`.
/// Use [`chebyshev_points_second`] when the sample set must include both ends
/// (for lengths above 1). One point is `0`. Do not reverse the rising order;
/// map with [`crate::Interval::from_unit`] to sample on another interval.
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// `out` is unchanged on failure.
///
/// - [`Error::EmptySlice`] (name `"out"`): `out` is empty.
/// - [`Error::TooLarge`] (name `"out"`): `out.len() > crate::MAX_LEN` (4097).
///
/// # Examples
///
/// ```
/// use ricemath_cheb::chebyshev_points_first;
/// let mut x = [0.0_f64; 3];
/// chebyshev_points_first(&mut x).unwrap();
/// assert_eq!(x[1], 0.0);
/// assert_eq!(x[0], -x[2]);
/// ```
///
/// # How it fits
///
/// Call it before you read your function. Then pass the readings to [`values_first_to_coeffs`](fn@crate::values_first_to_coeffs) or [`barycentric_eval_first`](fn@crate::barycentric_eval_first). Use [`chebyshev_points_second`](fn@crate::chebyshev_points_second) when you need the ends. Method: [Chebyshev nodes](https://en.wikipedia.org/wiki/Chebyshev_nodes).
///
/// # See also
///
/// - [`chebyshev_points_second`] includes the ends for lengths above 1.
/// - [`crate::values_first_to_coeffs`] transforms samples on these nodes.
/// - [`crate::Interval::from_unit`] maps a node to a physical coordinate.
///
/// # References
///
/// - Method: `docs/methods/points.md#chebyshev_points_first`
pub fn chebyshev_points_first<T: Float>(out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len())?;
    let n = out.len();
    for (j, x) in out.iter_mut().enumerate() {
        *x = point_first(j, n);
    }
    Ok(())
}

/// Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
///
/// Writes the `n = out.len()` Chebyshev points of the second kind,
/// `x_j = -cos(pi j / (n-1))`, in rising order (`n = 1`: the one point 0).
///
/// The points are the extrema of `T_{n-1}` on `[-1, 1]`, the ends included. The ends are
/// -1 and 1 exactly, the set is symmetric to the last bit (`x_j = -x_{n-1-j}`), and the
/// middle point of an odd `n` is 0 exactly.
///
/// # Usage
///
/// Use this for sample nodes that include both ends when `out.len() >= 2`.
/// The length must be in `1..=4097`; one point is `0`, not an endpoint.
/// The output coordinates are dimensionless and rise from `-1` to `1`.
/// Use [`chebyshev_points_first`] for interior nodes. Do not pass these unit
/// coordinates as physical coordinates on a shifted interval; map them first.
///
/// # Errors
///
/// `out` is unchanged on failure.
///
/// - [`Error::EmptySlice`] (name `"out"`): `out` is empty.
/// - [`Error::TooLarge`] (name `"out"`): `out.len() > crate::MAX_LEN` (4097).
///
/// # Examples
///
/// ```
/// use ricemath_cheb::chebyshev_points_second;
/// let mut x = [0.0_f32; 5];
/// chebyshev_points_second(&mut x).unwrap();
/// assert_eq!((x[0], x[2], x[4]), (-1.0, 0.0, 1.0));
/// assert_eq!(x[1], -x[3]);
/// ```
///
/// # How it fits
///
/// This is the usual first call. Read your function at these points, then call [`values_to_coeffs`](fn@crate::values_to_coeffs) or [`barycentric_eval`](fn@crate::barycentric_eval), or let [`from_fn`](fn@crate::from_fn) do the steps. Use [`Interval::from_unit`](fn@crate::Interval::from_unit) to move the points onto your own range. Method: [Chebyshev nodes](https://en.wikipedia.org/wiki/Chebyshev_nodes).
///
/// # See also
///
/// - [`chebyshev_points_first`] gives interior nodes.
/// - [`crate::values_to_coeffs`] transforms samples on these nodes.
/// - [`crate::Interval::from_unit`] maps a node to a physical coordinate.
///
/// # References
///
/// - Method: `docs/methods/points.md#chebyshev_points_second`
pub fn chebyshev_points_second<T: Float>(out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len())?;
    let n = out.len();
    for (j, x) in out.iter_mut().enumerate() {
        *x = point_second(j, n);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{chebyshev_points_first, chebyshev_points_second};
    use crate::error::{Error, MAX_LEN, check_slice};

    #[test]
    fn small_sets_and_errors() {
        let mut one = [5.0_f64];
        chebyshev_points_second(&mut one).unwrap();
        assert_eq!(one, [0.0]);
        chebyshev_points_first(&mut one).unwrap();
        assert_eq!(one, [0.0]);
        let mut two = [0.0_f32; 2];
        chebyshev_points_second(&mut two).unwrap();
        assert_eq!(two, [-1.0, 1.0]);
        assert_eq!(
            chebyshev_points_first::<f64>(&mut []),
            Err(Error::EmptySlice { name: "out" })
        );
        // The length check runs first in both routines; test it without a large array.
        assert!(matches!(
            check_slice("out", MAX_LEN + 1),
            Err(Error::TooLarge { name: "out", .. })
        ));
    }
}
