//! Uncertainty (`_u`) forms of the second-kind transforms, series evaluation, addition,
//! and the definite integral, and the amplitude and phase helper.
//!
//! `std_dev` has one entry for each sample, or one entry for all samples. Each entry is finite and
//! not negative. The errors of two samples are independent: no covariance is used or returned.
//! For a linear map `y = A x` the variances are exact: `var(y_k) = sum_j (A_kj std_dev_j)^2`.
//! The value part of each `_u` function is the value of the function without uncertainty, with
//! the same bits.
//!
//! Signatures:
//! - `values_to_coeffs_u(values, std_dev, coeffs, coeffs_std)`
//! - `coeffs_to_values_u(coeffs, std_dev, values, values_std)`
//! - `eval_series_u(coeffs, std_dev, x) -> (value, std)`
//! - `series_add_u(a, a_std, b, b_std, out, out_std)`
//! - `definite_integral_u(interval, coeffs, std_dev) -> (value, std)`
//! - `amplitude_phase(re, re_std, im, im_std) -> (amp, amp_std, phase, phase_std)`

use crate::clenshaw::eval_series;
use crate::error::{Error, check_len, not_nan};
use crate::float::Float;
use crate::transform::{coeffs_to_values, values_to_coeffs};

fn bad_std(reason: &'static str) -> Error {
    Error::InvalidInput {
        name: "std_dev",
        reason,
    }
}

fn check_std<T: Float>(std_dev: &[T], n: usize) -> Result<(), Error> {
    if std_dev.len() != 1 {
        check_len("std_dev", std_dev.len(), n)?;
    }
    if std_dev.iter().all(|s| s.is_finite() && *s >= T::ZERO) {
        Ok(())
    } else {
        Err(bad_std("every std_dev must be finite and not negative"))
    }
}

fn sd<T: Float>(std_dev: &[T], i: usize) -> T {
    match std_dev {
        [one] => *one,
        _ => std_dev.get(i).copied().unwrap_or(T::ZERO),
    }
}

/// Coefficients and their standard deviations from values at the second-kind points.
///
/// # Usage
///
/// Use this when the sample values carry independent errors. `std_dev` has one entry, or one
/// for each value. The errors of two samples are independent. `coeffs` holds the same bits as
/// [`crate::values_to_coeffs`] gives; `coeffs_std` holds `sqrt(sum_j (A_kj std_dev_j)^2)`.
///
/// # Errors
///
/// - The errors of [`crate::values_to_coeffs`] for `values` and `coeffs`.
/// - [`Error::LengthMismatch`] (name `"std_dev"`): length is not 1 and not `values.len()`.
/// - [`Error::InvalidInput`] (name `"std_dev"`): an entry is negative, NaN or infinite.
/// - [`Error::LengthMismatch`] (name `"coeffs_std"`): length differs from `values.len()`.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::uncertainty::values_to_coeffs_u;
/// let (mut c, mut s) = ([0.0_f64; 3], [0.0_f64; 3]);
/// values_to_coeffs_u(&[1.0, 0.0, 1.0], &[0.0], &mut c, &mut s).unwrap();
/// assert_eq!(s, [0.0; 3]);
/// ```
///
/// # See also
///
/// - [`crate::values_to_coeffs`] is the same without uncertainty.
/// - [`coeffs_to_values_u`] converts in the reverse direction.
///
/// # References
///
/// - Method: `docs/methods/uncertainty.md#linear-error-propagation`
pub fn values_to_coeffs_u<T: Float>(
    values: &[T],
    std_dev: &[T],
    coeffs: &mut [T],
    coeffs_std: &mut [T],
) -> Result<(), Error> {
    values_to_coeffs(values, coeffs)?;
    let n = values.len();
    check_std(std_dev, n)?;
    check_len("coeffs_std", coeffs_std.len(), n)?;
    if n == 1 {
        if let Some(o) = coeffs_std.first_mut() {
            *o = sd(std_dev, 0);
        }
        return Ok(());
    }
    let m = n - 1;
    let mf = T::from_usize(m);
    let scale = T::TWO / mf;
    for (k, out) in coeffs_std.iter_mut().enumerate() {
        let mut s2 = T::ZERO;
        for j in 0..n {
            let r = (k * j) % (2 * m);
            let w = if j == 0 || j == m { T::HALF } else { T::ONE };
            let t = (T::PI * T::from_usize(r) / mf).cos() * w * sd(std_dev, j);
            s2 = s2 + t * t;
        }
        let mut f = scale;
        if k == 0 || k == m {
            f = f * T::HALF;
        }
        *out = s2.sqrt() * f;
    }
    Ok(())
}

/// Values at the second-kind points and their standard deviations from coefficients.
///
/// # Usage
///
/// Use this when the coefficients carry independent errors. `std_dev` has one entry, or one
/// for each coefficient. The errors of two coefficients are independent. `values` holds the same
/// bits as [`crate::coeffs_to_values`] gives; `values_std` holds `sqrt(sum_k (T_k(x_i) std_dev_k)^2)`.
///
/// # Errors
///
/// - The errors of [`crate::coeffs_to_values`] for `coeffs` and `values`.
/// - [`Error::LengthMismatch`] (name `"std_dev"`): length is not 1 and not `coeffs.len()`.
/// - [`Error::InvalidInput`] (name `"std_dev"`): an entry is negative, NaN or infinite.
/// - [`Error::LengthMismatch`] (name `"values_std"`): length differs from `coeffs.len()`.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::uncertainty::coeffs_to_values_u;
/// let (mut v, mut s) = ([0.0_f64; 3], [0.0_f64; 3]);
/// coeffs_to_values_u(&[0.5, 0.0, 0.5], &[0.0], &mut v, &mut s).unwrap();
/// assert_eq!(s, [0.0; 3]);
/// ```
///
/// # See also
///
/// - [`crate::coeffs_to_values`] is the same without uncertainty.
/// - [`values_to_coeffs_u`] converts in the reverse direction.
///
/// # References
///
/// - Method: `docs/methods/uncertainty.md#linear-error-propagation`
pub fn coeffs_to_values_u<T: Float>(
    coeffs: &[T],
    std_dev: &[T],
    values: &mut [T],
    values_std: &mut [T],
) -> Result<(), Error> {
    coeffs_to_values(coeffs, values)?;
    let n = coeffs.len();
    check_std(std_dev, n)?;
    check_len("values_std", values_std.len(), n)?;
    if n == 1 {
        if let Some(o) = values_std.first_mut() {
            *o = sd(std_dev, 0);
        }
        return Ok(());
    }
    let m = n - 1;
    let mf = T::from_usize(m);
    for (i, out) in values_std.iter_mut().enumerate() {
        let mut s2 = T::ZERO;
        for k in 0..n {
            let r = (i * k) % (2 * m);
            let t = (T::PI * T::from_usize(r) / mf).cos() * sd(std_dev, k);
            s2 = s2 + t * t;
        }
        *out = s2.sqrt();
    }
    Ok(())
}

/// The value of a series at `x` and its standard deviation.
///
/// # Usage
///
/// Use this when the coefficients carry independent errors. `x` is a unit coordinate with no
/// error. The value is the value of [`crate::eval_series`], with the same bits; the standard
/// deviation is `sqrt(sum_k (T_k(x) std_dev_k)^2)`. `std_dev` has one entry or one for each
/// coefficient.
///
/// # Errors
///
/// - The errors of [`crate::eval_series`].
/// - [`Error::LengthMismatch`] (name `"std_dev"`): length is not 1 and not `coeffs.len()`.
/// - [`Error::InvalidInput`] (name `"std_dev"`): an entry is negative, NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::uncertainty::eval_series_u;
/// let (v, s) = eval_series_u(&[1.0_f64, 2.0, 3.0], &[0.0], 0.5).unwrap();
/// assert_eq!((v, s), (0.5, 0.0));
/// ```
///
/// # See also
///
/// - [`crate::eval_series`] is the same without uncertainty.
/// - [`coeffs_to_values_u`] evaluates at all second-kind points.
///
/// # References
///
/// - Method: `docs/methods/uncertainty.md#linear-error-propagation`
pub fn eval_series_u<T: Float>(coeffs: &[T], std_dev: &[T], x: T) -> Result<(T, T), Error> {
    let value = eval_series(coeffs, x)?;
    check_std(std_dev, coeffs.len())?;
    // tk is T_k(x), tn is T_(k+1)(x).
    let (mut tk, mut tn) = (T::ONE, x);
    let mut s2 = T::ZERO;
    for k in 0..coeffs.len() {
        let t = tk * sd(std_dev, k);
        s2 = s2 + t * t;
        let next = T::TWO * x * tn - tk;
        tk = tn;
        tn = next;
    }
    Ok((value, not_nan("std_dev", s2.sqrt())?))
}

/// Sum of two coefficient lists with independent standard deviations.
///
/// # Usage
/// Each deviation slice has one entry or one per input coefficient. Missing coefficients
/// have zero deviation. The output values keep the bits of [`crate::series_add`].
/// Output deviations describe marginal errors; output correlations are not returned.
/// Precision: the analytic rule uses the working floating-point type.
///
/// # Errors
/// Returns the errors of [`crate::series_add`], invalid deviation errors, a length error
/// if `out_std` differs from `out`, or an error if a deviation overflows.
///
/// # Examples
/// ```
/// use ricemath_cheb::uncertainty::series_add_u;
/// let (mut out, mut std) = ([0.0_f64; 2], [0.0; 2]);
/// series_add_u(&[1.0, 2.0], &[0.0], &[3.0], &[0.0], &mut out, &mut std).unwrap();
/// assert_eq!(out, [4.0, 2.0]);
/// assert_eq!(std, [0.0; 2]);
/// ```
///
/// # See also
/// - [`crate::series_add`] adds values without deviations.
///
/// # References
///
/// - Same method as `series_add`.
pub fn series_add_u<T: Float>(
    a: &[T],
    a_std: &[T],
    b: &[T],
    b_std: &[T],
    out: &mut [T],
    out_std: &mut [T],
) -> Result<(), Error> {
    crate::series_add(a, b, out)?;
    check_std(a_std, a.len())?;
    check_std(b_std, b.len())?;
    check_len("out_std", out_std.len(), out.len())?;
    for (k, slot) in out_std.iter_mut().enumerate() {
        let sa = if k < a.len() { sd(a_std, k) } else { T::ZERO };
        let sb = if k < b.len() { sd(b_std, k) } else { T::ZERO };
        *slot = deviation_norm(sa, sb)?;
    }
    Ok(())
}

fn deviation_norm<T: Float>(a: T, b: T) -> Result<T, Error> {
    let hi = a.abs().max(b.abs());
    let lo = a.abs().min(b.abs());
    let result = if hi == T::ZERO {
        T::ZERO
    } else {
        let ratio = lo / hi;
        hi * (T::ONE + ratio * ratio).sqrt()
    };
    if result.is_finite() {
        Ok(result)
    } else {
        Err(bad_std("the output standard deviation overflows"))
    }
}

/// Definite integral and its standard deviation for independent coefficient errors.
///
/// # Usage
/// The interval is exact. `std_dev` has one entry or one per coefficient. The value
/// keeps the bits of [`crate::definite_integral`]. The coefficient weight is
/// `2 * half_width / (1 - k*k)` for even `k`, and zero for odd `k`.
/// Precision: the analytic rule uses the working floating-point type.
///
/// # Errors
/// Returns the errors of [`crate::definite_integral`], invalid deviation errors,
/// or an error if the output deviation overflows.
///
/// # Examples
/// ```
/// use ricemath_cheb::{Interval, uncertainty::definite_integral_u};
/// let (value, std) = definite_integral_u(Interval::unit(), &[3.0_f64], &[0.1]).unwrap();
/// assert_eq!(value, 6.0);
/// assert_eq!(std, 0.2);
/// ```
///
/// # See also
/// - [`crate::definite_integral`] integrates without deviations.
///
/// # References
///
/// - Same method as `definite_integral`.
pub fn definite_integral_u<T: Float>(
    interval: crate::Interval<T>,
    coeffs: &[T],
    std_dev: &[T],
) -> Result<(T, T), Error> {
    let value = crate::definite_integral(interval, coeffs)?;
    check_std(std_dev, coeffs.len())?;
    let mut std = T::ZERO;
    for k in (0..coeffs.len()).step_by(2) {
        let index = T::from_usize(k);
        let kernel = T::TWO / (T::ONE - index * index);
        let weight = kernel * interval.half_width();
        // A wide interval can overflow the constant coefficient's weight alone.
        let part = if sd(std_dev, k) == T::ZERO {
            T::ZERO
        } else if weight.is_finite() {
            weight * sd(std_dev, k)
        } else {
            (sd(std_dev, k) * kernel) * interval.half_width()
        };
        std = deviation_norm(std, part)?;
    }
    Ok((value, std))
}

/// Amplitude and phase of a complex output with independent errors in its two parts.
///
/// # Usage
///
/// Use this for a complex value `re + i im` with standard deviations `re_std`, `im_std` (finite,
/// not negative, independent). It returns `(amp, amp_std, phase, phase_std)`: the amplitude, its
/// standard deviation, the phase in radians in `[-pi, pi]` and its standard deviation. When the
/// output is zero within its uncertainty (`amp <= sqrt(re_std^2 + im_std^2)`) the phase has no
/// meaning, and the function returns an error and no number.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"re"`, `"im"` or `"std_dev"`): an input is NaN or infinite,
///   or a standard deviation is negative.
/// - [`Error::InvalidInput`] (name `"amplitude"`): the output is zero within its uncertainty.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::uncertainty::amplitude_phase;
/// let (a, _, p, _) = amplitude_phase(3.0_f64, 0.0, 4.0, 0.0).unwrap();
/// assert_eq!(a, 5.0);
/// assert!(p > 0.9 && p < 0.93);
/// assert!(amplitude_phase(0.1_f64, 1.0, 0.1, 1.0).is_err());
/// ```
///
/// # See also
///
/// - [`eval_series_u`] gives one part with its standard deviation.
///
/// # References
///
/// - Method: `docs/methods/uncertainty.md#amplitude_phase`
pub fn amplitude_phase<T: Float>(
    re: T,
    re_std: T,
    im: T,
    im_std: T,
) -> Result<(T, T, T, T), Error> {
    if !re.is_finite() || !im.is_finite() {
        return Err(Error::InvalidInput {
            name: "re",
            reason: "re and im must be finite",
        });
    }
    for s in [re_std, im_std] {
        if !(s.is_finite() && s >= T::ZERO) {
            return Err(bad_std("every std_dev must be finite and not negative"));
        }
    }
    let amp = (re * re + im * im).sqrt();
    let noise = (re_std * re_std + im_std * im_std).sqrt();
    if amp <= noise {
        return Err(Error::InvalidInput {
            name: "amplitude",
            reason: "zero within its uncertainty",
        });
    }
    let amp_std = ((re * re_std).powi2() + (im * im_std).powi2()).sqrt() / amp;
    let phase = (re / amp).acos().copysign(im);
    let phase_std = ((re * im_std).powi2() + (im * re_std).powi2()).sqrt() / (amp * amp);
    Ok((
        not_nan("re", amp)?,
        not_nan("re_std", amp_std)?,
        not_nan("re", phase)?,
        not_nan("re_std", phase_std)?,
    ))
}

trait Sq {
    fn powi2(self) -> Self;
}

impl<T: Float> Sq for T {
    fn powi2(self) -> Self {
        self * self
    }
}

#[rustfmt::skip]
#[path = "generated/uncertainty.rs"]
mod forms;
pub use forms::*;
