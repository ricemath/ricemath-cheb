//! Values at Chebyshev points to Chebyshev coefficients and back, for the points of the
//! second kind and of the first kind.
//!
//! Method (design point C6 of `PLAN.md`): the direct cosine sums of the discrete orthogonality
//! of `T_k` on the points, `O(n^2)` operations, no FFT, no allocation. The angle of each term is
//! `pi r / m` with the index `r = (j k) mod 2m` reduced first, so that the argument of the
//! cosine stays in `[0, 2 pi)`. Values back from coefficients: the Clenshaw sum at each point.
//! Sources: the discrete orthogonality of the Chebyshev polynomials on these points (Mason and
//! Handscomb 2003, read: none; the sums are derived from `T_k(cos s) = cos(k s)`). Written in the
//! seed of the crate. Spec: `spec/transform.yaml`.

use crate::clenshaw::clenshaw;
use crate::error::{Error, check_len, check_values};
use crate::float::Float;
use crate::points::{point_first, point_second};

/// Writes the coefficients `c_0..c_{n-1}` of the polynomial of degree `n - 1` that takes the
/// values `values[j]` at the `n = values.len()` Chebyshev points of the second kind (rising
/// order, as [`crate::points::chebyshev_points_second`] gives them).
///
/// With `m = n - 1`: `c_k = (2 / m) (-1)^k sum''_j f_j cos(pi j k / m)`, where `sum''` halves
/// the terms `j = 0` and `j = m`, and `c_0` and `c_m` are halved again. `n = 1`: `c_0 = f_0`.
///
/// # Usage
///
/// Use this to fit samples at second-kind nodes in rising order.
/// Both slices must have the same length in `1..=4097`; all `values` must be finite.
/// Coefficients multiply `T_k` of a dimensionless unit coordinate and have
/// the same units as the sample values. One entry represents a constant.
/// Use [`values_first_to_coeffs`] for the other node kind; do not mix node sets.
/// The output is Chebyshev coefficients, not powers of the coordinate.
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"values"`): `values` is empty.
/// - [`Error::TooLarge`] (name `"values"`): `values.len() > crate::MAX_LEN` (4097).
/// - [`Error::InvalidInput`] (name `"values"`): an input is NaN or infinite.
/// - [`Error::LengthMismatch`] (name `"coeffs"`): the slice lengths differ.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::values_to_coeffs;
/// // x^2 at the points -1, 0, 1 is 1, 0, 1; x^2 = (T_0 + T_2) / 2
/// let mut c = [0.0_f64; 3];
/// values_to_coeffs(&[1.0, 0.0, 1.0], &mut c).unwrap();
/// assert_eq!(c, [0.5, 0.0, 0.5]);
/// ```
///
/// # See also
///
/// - [`coeffs_to_values`] converts in the reverse direction.
/// - [`values_first_to_coeffs`] uses the other node kind.
/// - [`crate::chebyshev_points_second`] gives the sample coordinates.
pub fn values_to_coeffs<T: Float>(values: &[T], coeffs: &mut [T]) -> Result<(), Error> {
    check_values("values", values)?;
    check_len("coeffs", coeffs.len(), values.len())?;
    let n = values.len();
    if n == 1 {
        if let (Some(c), Some(&v)) = (coeffs.first_mut(), values.first()) {
            *c = v;
        }
        return Ok(());
    }
    let m = n - 1;
    let mf = T::from_usize(m);
    let scale = T::TWO / mf;
    for (k, c) in coeffs.iter_mut().enumerate() {
        let mut s = T::ZERO;
        for (j, &v) in values.iter().enumerate() {
            let r = (k * j) % (2 * m);
            let w = if j == 0 || j == m { v * T::HALF } else { v };
            s = s + (T::PI * T::from_usize(r) / mf).cos() * w;
        }
        let mut ck = s * scale;
        if k == 0 || k == m {
            ck = ck * T::HALF;
        }
        *c = if k % 2 == 1 { -ck } else { ck };
    }
    Ok(())
}

/// Writes the values at the `n = coeffs.len()` Chebyshev points of the second kind (rising
/// order) of the series `coeffs`: the inverse of [`values_to_coeffs`], by the Clenshaw sum at
/// each point.
///
/// # Usage
///
/// Use this to evaluate a series on all second-kind nodes in rising order.
/// Both slices must have the same length in `1..=4097`; all `coeffs` must be finite.
/// Coefficients multiply `T_k` of a dimensionless unit coordinate and have
/// the same units as the sample values. One entry represents a constant.
/// Use [`coeffs_to_values_first`] for the other node kind; do not mix node sets.
/// Use [`crate::eval_series`] for a single arbitrary unit coordinate.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"coeffs"`): `coeffs` is empty.
/// - [`Error::TooLarge`] (name `"coeffs"`): `coeffs.len() > crate::MAX_LEN` (4097).
/// - [`Error::InvalidInput`] (name `"coeffs"`): an input is NaN or infinite.
/// - [`Error::LengthMismatch`] (name `"values"`): the slice lengths differ.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::coeffs_to_values;
/// let mut v = [0.0_f32; 3];
/// coeffs_to_values(&[0.5, 0.0, 0.5], &mut v).unwrap();
/// assert_eq!(v, [1.0, 0.0, 1.0]);
/// ```
///
/// # See also
///
/// - [`values_to_coeffs`] converts in the reverse direction.
/// - [`coeffs_to_values_first`] uses the other node kind.
/// - [`crate::chebyshev_points_second`] gives the sample coordinates.
pub fn coeffs_to_values<T: Float>(coeffs: &[T], values: &mut [T]) -> Result<(), Error> {
    check_values("coeffs", coeffs)?;
    check_len("values", values.len(), coeffs.len())?;
    let n = coeffs.len();
    for (j, v) in values.iter_mut().enumerate() {
        *v = clenshaw(coeffs, point_second(j, n));
    }
    Ok(())
}

/// Writes the coefficients `c_0..c_{n-1}` of the polynomial of degree `n - 1` that takes the
/// values `values[j]` at the `n = values.len()` Chebyshev points of the first kind (rising
/// order, as [`crate::points::chebyshev_points_first`] gives them).
///
/// `c_k = (2 / n) (-1)^k sum_j f_j cos(pi k (2j+1) / (2n))`, and `c_0` is halved.
///
/// # Usage
///
/// Use this to fit samples at first-kind nodes in rising order.
/// Both slices must have the same length in `1..=4097`; all `values` must be finite.
/// Coefficients multiply `T_k` of a dimensionless unit coordinate and have
/// the same units as the sample values. One entry represents a constant.
/// Use [`values_to_coeffs`] for the other node kind; do not mix node sets.
/// The output is Chebyshev coefficients, not powers of the coordinate.
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"values"`): `values` is empty.
/// - [`Error::TooLarge`] (name `"values"`): `values.len() > crate::MAX_LEN` (4097).
/// - [`Error::InvalidInput`] (name `"values"`): an input is NaN or infinite.
/// - [`Error::LengthMismatch`] (name `"coeffs"`): the slice lengths differ.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::values_first_to_coeffs;
/// let mut c = [0.0_f64; 2];
/// values_first_to_coeffs(&[3.0, 3.0], &mut c).unwrap();
/// assert_eq!(c[0], 3.0);
/// ```
///
/// # See also
///
/// - [`coeffs_to_values_first`] converts in the reverse direction.
/// - [`values_to_coeffs`] uses the other node kind.
/// - [`crate::chebyshev_points_first`] gives the sample coordinates.
pub fn values_first_to_coeffs<T: Float>(values: &[T], coeffs: &mut [T]) -> Result<(), Error> {
    check_values("values", values)?;
    check_len("coeffs", coeffs.len(), values.len())?;
    let n = values.len();
    let den = T::from_usize(2 * n);
    let scale = T::TWO / T::from_usize(n);
    for (k, c) in coeffs.iter_mut().enumerate() {
        let mut s = T::ZERO;
        for (j, &v) in values.iter().enumerate() {
            let r = (k * (2 * j + 1)) % (4 * n);
            s = s + (T::PI * T::from_usize(r) / den).cos() * v;
        }
        let mut ck = s * scale;
        if k == 0 {
            ck = ck * T::HALF;
        }
        *c = if k % 2 == 1 { -ck } else { ck };
    }
    Ok(())
}

/// Writes the values at the `n = coeffs.len()` Chebyshev points of the first kind (rising
/// order) of the series `coeffs`: the inverse of [`values_first_to_coeffs`], by the Clenshaw
/// sum at each point.
///
/// # Usage
///
/// Use this to evaluate a series on all first-kind nodes in rising order.
/// Both slices must have the same length in `1..=4097`; all `coeffs` must be finite.
/// Coefficients multiply `T_k` of a dimensionless unit coordinate and have
/// the same units as the sample values. One entry represents a constant.
/// Use [`coeffs_to_values`] for the other node kind; do not mix node sets.
/// Use [`crate::eval_series`] for a single arbitrary unit coordinate.
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"coeffs"`): `coeffs` is empty.
/// - [`Error::TooLarge`] (name `"coeffs"`): `coeffs.len() > crate::MAX_LEN` (4097).
/// - [`Error::InvalidInput`] (name `"coeffs"`): an input is NaN or infinite.
/// - [`Error::LengthMismatch`] (name `"values"`): the slice lengths differ.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::coeffs_to_values_first;
/// let mut v = [0.0_f64; 3];
/// coeffs_to_values_first(&[0.0, 1.0, 0.0], &mut v).unwrap();
/// assert_eq!(v[1], 0.0);
/// assert_eq!(v[0], -v[2]);
/// ```
///
/// # See also
///
/// - [`values_first_to_coeffs`] converts in the reverse direction.
/// - [`coeffs_to_values`] uses the other node kind.
/// - [`crate::chebyshev_points_first`] gives the sample coordinates.
pub fn coeffs_to_values_first<T: Float>(coeffs: &[T], values: &mut [T]) -> Result<(), Error> {
    check_values("coeffs", coeffs)?;
    check_len("values", values.len(), coeffs.len())?;
    let n = coeffs.len();
    for (j, v) in values.iter_mut().enumerate() {
        *v = clenshaw(coeffs, point_first(j, n));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{coeffs_to_values, values_first_to_coeffs, values_to_coeffs};
    use crate::error::Error;

    #[test]
    fn one_point_and_errors() {
        let mut c = [0.0_f32];
        values_to_coeffs(&[2.0], &mut c).unwrap();
        assert_eq!(c, [2.0]);
        values_first_to_coeffs(&[-2.0], &mut c).unwrap();
        assert_eq!(c, [-2.0]);
        assert_eq!(
            values_to_coeffs(&[1.0_f64, 2.0], &mut [0.0]),
            Err(Error::LengthMismatch {
                name: "coeffs",
                expected: 2,
                found: 1
            })
        );
        assert!(matches!(
            coeffs_to_values(&[f64::NAN], &mut [0.0]),
            Err(Error::InvalidInput { name: "coeffs", .. })
        ));
        assert_eq!(
            values_to_coeffs::<f64>(&[], &mut []),
            Err(Error::EmptySlice { name: "values" })
        );
    }
}
