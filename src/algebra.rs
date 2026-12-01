//! Sum and truncated product of two Chebyshev series.
//!
//! `series_add` adds the coefficients. The shorter series is padded with 0.
//! `series_multiply` writes the first `out.len()` coefficients of the exact product by
//! `T_i T_j = (T_{i+j} + T_{|i-j|}) / 2` (design point C10 of `PLAN.md`).
//!
//! Each routine checks its inputs first (design point C3 of `PLAN.md`) and computes nothing
//! before the checks pass. It allocates nothing: every array is a slice of the caller.
//! Spec: `spec/algebra.yaml`.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::error::{Error, check_len, check_slice, check_values};
use crate::float::Float;

/// Writes the sum of the series `a` and `b` into `out`.
///
/// `out_k = a_k + b_k`. The shorter series is padded with 0. `out` has length
/// `max(a.len(), b.len())`.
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
/// # Example
///
/// ```
/// use ricemath_cheb::algebra::series_add;
/// let mut s = [0.0_f64; 3];
/// series_add(&[1.0, 2.0], &[3.0, 0.0, 4.0], &mut s).unwrap();
/// assert_eq!(s, [4.0, 2.0, 4.0]);
/// ```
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

/// Writes the first `out.len()` coefficients of the product of the series `a` and `b`.
///
/// The identity is `T_i T_j = (T_{i+j} + T_{|i-j|}) / 2`. The routine sets `out` to 0.
/// Then, for every `i` and every `j` (outer index `i`), it adds `p = a_i * b_j * 0.5` to
/// `out[i + j]` and to `out[|i - j|]` when that index is below `out.len()`. A shorter `out`
/// drops the higher coefficients. A longer `out` keeps the extra entries at 0. The full
/// product has `a.len() + b.len() - 1` coefficients.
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
/// # Example
///
/// ```
/// use ricemath_cheb::algebra::series_multiply;
/// // T_1 * T_1 = (T_0 + T_2) / 2
/// let mut p = [0.0_f64; 3];
/// series_multiply(&[0.0, 1.0], &[0.0, 1.0], &mut p).unwrap();
/// assert_eq!(p, [0.5, 0.0, 0.5]);
/// ```
pub fn series_multiply<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error> {
    check_values("a", a)?;
    check_values("b", b)?;
    check_slice("out", out.len())?;
    out.fill(T::ZERO);
    let n = out.len();
    for (i, &ai) in a.iter().enumerate() {
        for (j, &bj) in b.iter().enumerate() {
            let p = ai * bj * T::HALF;
            let sum = i + j;
            if sum < n {
                out[sum] = out[sum] + p;
            }
            // Both terms land on the same coefficient when `i == 0` or `j == 0`.
            // Add `p` twice: `(T_k + T_k) / 2 = T_k`.
            let diff = i.abs_diff(j);
            if diff < n {
                out[diff] = out[diff] + p;
            }
        }
    }
    Ok(())
}
