//! Sum and truncated product of two Chebyshev series.
//!
//! `series_add` adds the coefficients. The shorter series is padded with 0.
//! `series_multiply` writes the first `out.len()` coefficients of the exact product by
//! `T_i T_j = (T_{i+j} + T_{|i-j|}) / 2` (design point C10 of `PLAN.md`).
//!
//! Each routine checks its inputs first (design point C3 of `PLAN.md`) and computes nothing
//! before the checks pass. It allocates nothing: every array is a slice of the caller.
//! Spec: `spec/algebra.yaml`.

use crate::error::{Error, check_len, check_slice, check_values, no_nan_in};
use crate::float::Float;

/// Adds two series. Use it when you add two curves that live on the same interval.
///
/// Writes the sum of the series `a` and `b` into `out`.
///
/// `out_k = a_k + b_k`. The shorter series is padded with 0. `out` has length
/// `max(a.len(), b.len())`.
///
/// # Usage
///
/// Use it to add two series on the same interval. For a product, use [`series_multiply`](fn@crate::series_multiply).
/// `a` and `b` are coefficients (`c_0` first), 1 to [`MAX_LEN`](crate::MAX_LEN) finite values each.
/// `out.len()` must be exactly `max(a.len(), b.len())`.
/// Common mistakes: add series of different intervals; give an `out` that is longer than needed.
///
/// # Units and precision
///
/// Units: coefficients keep the unit of the summed function.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// The checks run in this order, and the routine computes nothing before they pass:
///
/// - [`Error::EmptySlice`], [`Error::TooLarge`], [`Error::InvalidInput`] (name `"a"`):
///   `a` is empty, longer than `MAX_LEN`, or holds a NaN or an infinite value.
/// - The same three errors, with name `"b"`, for `b`.
/// - [`Error::LengthMismatch`] (name `"out"`): `out.len()` is not `max(a.len(), b.len())`.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::series_add;
/// let mut s = [0.0_f64; 3];
/// series_add(&[1.0, 2.0], &[3.0, 0.0, 4.0], &mut s).unwrap();
/// assert_eq!(s, [4.0, 2.0, 4.0]);
/// ```
///
/// # How it fits
///
/// Check the result with [`eval_series`](fn@crate::eval_series). Use [`series_multiply`](fn@crate::series_multiply) for a product.
///
/// # See also
///
/// - [`series_multiply`](fn@crate::series_multiply): product instead of sum
/// - [`eval_series`](fn@crate::eval_series): value of the sum at a point
///
/// # References
///
/// - Method: `docs/methods/algebra.md#series_add`
pub fn series_add<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error> {
    check_values("a", a)?;
    check_values("b", b)?;
    check_len("out", out.len(), a.len().max(b.len()))?;
    for (k, slot) in out.iter_mut().enumerate() {
        let ak = a.get(k).copied().unwrap_or(T::ZERO);
        let bk = b.get(k).copied().unwrap_or(T::ZERO);
        *slot = ak + bk;
    }
    Ok(())
}

/// Multiplies two series. Use it when you multiply two curves that live on the same interval.
///
/// Writes the first `out.len()` coefficients of the product of the series `a` and `b`.
///
/// The identity is `T_i T_j = (T_{i+j} + T_{|i-j|}) / 2`. The routine sets `out` to 0.
/// Then, for every `i` and every `j` (outer index `i`), it adds `p = a_i * b_j * 0.5` to
/// `out[i + j]` and to `out[|i - j|]` when that index is below `out.len()`. A shorter `out`
/// drops the higher coefficients. A longer `out` keeps the extra entries at 0. The full
/// product has `a.len() + b.len() - 1` coefficients.
///
/// # Usage
///
/// Use it to multiply two series on the same interval. For a sum, use [`series_add`](fn@crate::series_add).
/// `a` and `b` are 1 to [`MAX_LEN`](crate::MAX_LEN) finite coefficients; `out.len()` is 1 to `MAX_LEN`.
/// For the full product, give `out` the length `a.len() + b.len() - 1`.
/// Common mistakes: a short `out` truncates with no error; series of different intervals give a wrong result.
///
/// # Units and precision
///
/// Units: the output unit is the product of the unit of `a` and the unit of `b`.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
///
/// The checks run in this order, and the routine computes nothing before they pass:
///
/// - [`Error::EmptySlice`], [`Error::TooLarge`], [`Error::InvalidInput`] (name `"a"`):
///   `a` is empty, longer than `MAX_LEN`, or holds a NaN or an infinite value.
/// - The same three errors, with name `"b"`, for `b`.
/// - [`Error::EmptySlice`], [`Error::TooLarge`] (name `"out"`): `out` is empty or longer
///   than `MAX_LEN`.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::series_multiply;
/// // T_1 * T_1 = (T_0 + T_2) / 2
/// let mut p = [0.0_f64; 3];
/// series_multiply(&[0.0, 1.0], &[0.0, 1.0], &mut p).unwrap();
/// assert_eq!(p, [0.5, 0.0, 0.5]);
/// ```
///
/// # How it fits
///
/// Give `out` the length a + b - 1 to keep every term. [`series_add`](fn@crate::series_add) adds the same kind of series. You can also sample a product with [`from_fn`](fn@crate::from_fn). Method: [Chebyshev polynomials](https://en.wikipedia.org/wiki/Chebyshev_polynomials).
///
/// # See also
///
/// - [`series_add`](fn@crate::series_add): sum instead of product
/// - [`from_fn`](fn@crate::from_fn): samples a product of functions instead
///
/// # References
///
/// - Method: `docs/methods/algebra.md#series_multiply`
pub fn series_multiply<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error> {
    check_values("a", a)?;
    check_values("b", b)?;
    check_slice("out", out.len())?;
    out.fill(T::ZERO);
    for (i, &ai) in a.iter().enumerate() {
        for (j, &bj) in b.iter().enumerate() {
            let p = ai * bj * T::HALF;
            let sum = i + j;
            if let Some(o) = out.get_mut(sum) {
                *o = *o + p;
            }
            // Both terms land on the same coefficient when `i == 0` or `j == 0`.
            // Add `p` twice: `(T_k + T_k) / 2 = T_k`.
            let diff = i.abs_diff(j);
            if let Some(o) = out.get_mut(diff) {
                *o = *o + p;
            }
        }
    }
    no_nan_in("out", out)
}

/// Multiplies a Chebyshev series by the unit coordinate `x = to_unit(t)`.
/// # Usage
/// Pass 1 to `MAX_LEN` finite coefficients and exactly `coeffs.len() + 1` output slots.
/// The output may have `MAX_LEN + 1` slots. No interval scale is applied.
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
/// Checks `coeffs` for `EmptySlice`, `TooLarge`, then `InvalidInput`;
/// then checks `out` for `LengthMismatch`. No output changes on error.
/// # Examples
/// ```
/// use ricemath_cheb::algebra::series_multiply_x;
/// let mut out = [0.0; 3];
/// series_multiply_x(&[0.0, 1.0], &mut out).unwrap();
/// assert_eq!(out, [0.5, 0.0, 0.5]);
/// ```
/// # See also
/// [`series_multiply`], [`series_from_monomial`].
///
/// # References
///
/// - Method: `docs/methods/algebra.md#series_multiply_x`
pub fn series_multiply_x<T: Float>(coeffs: &[T], out: &mut [T]) -> Result<(), Error> {
    check_values("coeffs", coeffs)?;
    check_len("out", out.len(), coeffs.len() + 1)?;
    crate::error::prefix_mut("out", out, coeffs.len())?.copy_from_slice(coeffs);
    *out.last_mut().ok_or(Error::EmptySlice { name: "out" })? = T::ZERO;
    multiply_x_in_place(out)
}
// The old left coefficient and the unchanged right coefficient give each new slot.
fn multiply_x_in_place<T: Float>(out: &mut [T]) -> Result<(), Error> {
    use crate::error::{at, at_mut};
    let mut left = T::ZERO;
    for k in 0..out.len() {
        let old = at("out", out, k)?;
        let right = out.get(k + 1).copied().unwrap_or(T::ZERO) * T::HALF;
        *at_mut("out", out, k)? = right + if k == 1 { left } else { left * T::HALF };
        left = old;
    }
    Ok(())
}
/// Converts ascending power coefficients to Chebyshev coefficients by Horner steps.
/// # Usage
/// Powers are in `x = to_unit(t)`. Pass 1 to `MAX_LEN` finite values in `a` and
/// exactly `a.len()` output slots. Conversion is ill-conditioned for large lengths.
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
/// Checks `a` for `EmptySlice`, `TooLarge`, then `InvalidInput`;
/// then checks `out` for `LengthMismatch`. No output changes on error.
/// # Examples
/// ```
/// use ricemath_cheb::algebra::series_from_monomial;
/// let mut out = [0.0; 3];
/// series_from_monomial(&[0.0, 0.0, 1.0], &mut out).unwrap();
/// assert_eq!(out, [0.5, 0.0, 0.5]);
/// ```
/// # See also
/// [`series_to_monomial`], [`series_multiply_x`].
///
/// # References
///
/// - Method: `docs/methods/algebra.md#series_from_monomial`
pub fn series_from_monomial<T: Float>(a: &[T], out: &mut [T]) -> Result<(), Error> {
    check_values("a", a)?;
    check_len("out", out.len(), a.len())?;
    out.fill(T::ZERO);
    for &aj in a.iter().rev() {
        multiply_x_in_place(out)?;
        let first = crate::error::at_mut("out", out, 0)?;
        *first = *first + aj;
    }
    Ok(())
}
/// Converts Chebyshev coefficients to ascending power coefficients.
/// # Usage
/// Powers are in `x = to_unit(t)`. Pass 1 to `MAX_LEN` finite coefficients,
/// exactly `coeffs.len()` output slots, and at least `2 * coeffs.len()` work slots.
/// Conversion is ill-conditioned for large lengths. Extra work slots are unchanged.
/// # Units and precision
///
/// Units: see the module doc and the arguments above; this item adds no unit of its own.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
///
/// # Errors
/// Checks `coeffs` for `EmptySlice`, `TooLarge`, then `InvalidInput`;
/// `out` for `LengthMismatch`; then `work` for `SliceTooShort`.
/// No output or work changes on error.
/// # Examples
/// ```
/// use ricemath_cheb::algebra::series_to_monomial;
/// let mut out = [0.0; 3];
/// series_to_monomial(&[0.0, 0.0, 1.0], &mut out, &mut [0.0; 6]).unwrap();
/// assert_eq!(out, [-1.0, 0.0, 2.0]);
/// ```
/// # See also
/// [`series_from_monomial`], [`series_multiply_x`].
///
/// # References
///
/// - Method: `docs/methods/algebra.md#series_to_monomial`
pub fn series_to_monomial<T: Float>(
    coeffs: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    use crate::error::{at_mut, check_min_len};
    let n = coeffs.len();
    check_values("coeffs", coeffs)?;
    check_len("out", out.len(), n)?;
    check_min_len("work", work.len(), 2 * n)?;
    let (mut previous, mut current) = work.split_at_mut(n);
    current = crate::error::prefix_mut("work", current, n)?;
    previous.fill(T::ZERO);
    current.fill(T::ZERO);
    *at_mut("work", current, 0)? = T::ONE;
    out.fill(T::ZERO);
    for (k, &c) in coeffs.iter().enumerate() {
        for (slot, &power) in out.iter_mut().zip(current.iter()) {
            *slot = *slot + c * power;
        }
        let shifted = core::iter::once(T::ZERO).chain(current.iter().copied().take(n - 1));
        for (old, power) in previous.iter_mut().zip(shifted) {
            *old = if k == 0 { power } else { T::TWO * power - *old };
        }
        core::mem::swap(&mut previous, &mut current);
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/algebra.rs"]
mod forms;
pub use forms::*;
