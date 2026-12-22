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

/// Largest input of a fast transform. Direct routines keep their own limit.
pub const FAST_MAX_LEN: usize = 1 << 24;

fn fast_len(n: usize) -> Result<(), Error> {
    if n == 0 {
        return Err(Error::EmptySlice { name: "input" });
    }
    if n > FAST_MAX_LEN {
        return Err(Error::TooLarge {
            name: "input",
            value: n,
            max: FAST_MAX_LEN,
        });
    }
    Ok(())
}

/// Scratch count for any fast transform or its uncertainty form.
/// # Usage
/// Reserve this many entries of `T` for inputs of length `n` (1 to 2^24).
/// # Errors
/// Returns a length error for zero or more than 2^24 entries.
/// # Examples
/// ```
/// assert!(ricemath_cheb::transform::fast_work_len::<f64>(16).unwrap() >= 32);
/// ```
/// # See also
/// [`values_to_coeffs_fast`].
pub fn fast_work_len<T: Float>(n: usize) -> Result<usize, Error> {
    fast_len(n)?;
    let l = 2 * n;
    Ok(2 * l + 4 * (2 * l - 1).next_power_of_two())
}

// All callers bound indices by the FFT length or the checked output length.
fn get<T: Float>(s: &[T], i: usize) -> T {
    s.get(i).copied().unwrap_or(T::ZERO)
}
fn put<T: Float>(s: &mut [T], i: usize, x: T) {
    if let Some(v) = s.get_mut(i) {
        *v = x;
    }
}
fn cis<T: Float>(angle: f64) -> (T, T) {
    (T::from_f64(libm::cos(angle)), T::from_f64(libm::sin(angle)))
}
fn multiply<T: Float>(a: (T, T), b: (T, T)) -> (T, T) {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn complex<T: Float>(s: &[T], j: usize) -> (T, T) {
    (get(s, 2 * j), get(s, 2 * j + 1))
}
fn store<T: Float>(s: &mut [T], j: usize, v: (T, T)) {
    put(s, 2 * j, v.0);
    put(s, 2 * j + 1, v.1);
}

// Iterative radix two DFT. Restart the twiddle recurrence every 32 steps.
fn radix<T: Float>(s: &mut [T], inverse: bool) {
    let n = s.len() / 2;
    let mut j = 0;
    for i in 1..n {
        let mut bit = n / 2;
        while j & bit != 0 {
            j ^= bit;
            bit /= 2;
        }
        j ^= bit;
        if i < j {
            s.swap(2 * i, 2 * j);
            s.swap(2 * i + 1, 2 * j + 1);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut width = 2;
    while width <= n {
        let angle = sign * 2.0 * core::f64::consts::PI / T::from_usize(width).to_f64();
        let step = cis::<f64>(angle);
        let mut twiddle = (1.0, 0.0);
        for k in 0..width / 2 {
            if k % 32 == 0 {
                twiddle = cis(angle * T::from_usize(k).to_f64());
            }
            let w = (T::from_f64(twiddle.0), T::from_f64(twiddle.1));
            for base in (k..n).step_by(width) {
                let a = complex(s, base);
                let b = multiply(complex(s, base + width / 2), w);
                store(s, base, (a.0 + b.0, a.1 + b.1));
                store(s, base + width / 2, (a.0 - b.0, a.1 - b.1));
            }
            twiddle = multiply(twiddle, step);
        }
        width *= 2;
    }
    if inverse {
        let scale = T::from_usize(n);
        for v in s {
            *v = *v / scale;
        }
    }
}
fn chirp<T: Float>(j: usize, n: usize) -> (T, T) {
    let j = u64::try_from(j).unwrap_or_default();
    let r = j * j % u64::try_from(2 * n).unwrap_or(1);
    cis(
        core::f64::consts::PI * T::from_usize(usize::try_from(r).unwrap_or_default()).to_f64()
            / T::from_usize(n).to_f64(),
    )
}
fn fft<T: Float>(data: &mut [T], work: &mut [T]) {
    let n = data.len() / 2;
    if n.is_power_of_two() {
        radix(data, false);
        return;
    }
    let m = (2 * n - 1).next_power_of_two();
    let (a, rest) = work.split_at_mut(2 * m);
    let (b, _) = rest.split_at_mut(2 * m);
    a.fill(T::ZERO);
    b.fill(T::ZERO);
    for j in 0..n {
        let w = chirp(j, n);
        store(a, j, multiply(complex(data, j), (w.0, -w.1)));
        store(b, j, w);
        if j != 0 {
            store(b, m - j, w);
        }
    }
    radix(a, false);
    radix(b, false);
    for j in 0..m {
        store(a, j, multiply(complex(a, j), complex(b, j)));
    }
    radix(a, true);
    for j in 0..n {
        let w = chirp(j, n);
        store(data, j, multiply(complex(a, j), (w.0, -w.1)));
    }
}
fn fast_check<T: Float>(input: &[T], out: &[T], work: &[T]) -> Result<(), Error> {
    fast_len(input.len())?;
    if input.iter().any(|v| !v.is_finite()) {
        return Err(Error::InvalidInput {
            name: "input",
            reason: "must be finite",
        });
    }
    check_len("out", out.len(), input.len())?;
    crate::error::check_min_len("work", work.len(), fast_work_len::<T>(input.len())?)
}
fn fast<T: Float>(
    input: &[T],
    out: &mut [T],
    work: &mut [T],
    first: bool,
    forward: bool,
) -> Result<(), Error> {
    fast_check(input, out, work)?;
    let n = input.len();
    if n == 1 {
        out.copy_from_slice(input);
        return Ok(());
    }
    let m = if first { n } else { n - 1 };
    let l = 2 * m;
    let (data, scratch) = work.split_at_mut(2 * l);
    data.fill(T::ZERO);
    for j in 0..n {
        let mut v = get(input, j);
        if forward {
            store(data, j, (v, T::ZERO));
            if first {
                store(data, l - 1 - j, (v, T::ZERO));
            } else if j != 0 && j != m {
                store(data, l - j, (v, T::ZERO));
            }
        } else {
            if j % 2 == 1 {
                v = -v;
            }
            if j != 0 && (first || j != m) {
                v = v * T::HALF;
            }
            let w = if first {
                cis::<T>(
                    core::f64::consts::PI * T::from_usize(j).to_f64() / T::from_usize(l).to_f64(),
                )
            } else {
                (T::ONE, T::ZERO)
            };
            store(data, j, (v * w.0, -v * w.1));
            if j != 0 && (first || j != m) {
                store(data, l - j, (v * w.0, v * w.1));
            }
        }
    }
    fft(data, scratch);
    for k in 0..n {
        let mut v = get(data, 2 * k);
        if forward {
            if first {
                let w = cis::<T>(
                    -core::f64::consts::PI * T::from_usize(k).to_f64() / T::from_usize(l).to_f64(),
                );
                v = multiply(complex(data, k), w).0;
            }
            v = v / T::from_usize(m);
            if k == 0 || (!first && k == m) {
                v = v * T::HALF;
            }
            if k % 2 == 1 {
                v = -v;
            }
        }
        put(out, k, v);
    }
    Ok(())
}

/// Fast form of [`values_to_coeffs`] with caller scratch and no allocation.
/// # Usage
/// Inputs have 1 to 2^24 finite entries. Output has the same length.
/// Use [`fast_work_len`] for scratch. Units are the input units.
/// Both float types use their own arithmetic; twiddle angles use libm in f64.
/// # Errors
/// Returns input, output length, or scratch length errors before writing.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{values_to_coeffs_fast, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// values_to_coeffs_fast(&[1.0, 1.0], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`values_to_coeffs`], [`fast_work_len`].
pub fn values_to_coeffs_fast<T: Float>(
    input: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    fast(input, out, work, false, true)
}

/// Fast form of [`values_first_to_coeffs`] with caller scratch and no allocation.
/// # Usage
/// Inputs have 1 to 2^24 finite entries. Output has the same length.
/// Use [`fast_work_len`] for scratch. Units are the input units.
/// Both float types use their own arithmetic; twiddle angles use libm in f64.
/// # Errors
/// Returns input, output length, or scratch length errors before writing.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{values_first_to_coeffs_fast, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// values_first_to_coeffs_fast(&[1.0, 1.0], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`values_first_to_coeffs`], [`fast_work_len`].
pub fn values_first_to_coeffs_fast<T: Float>(
    input: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    fast(input, out, work, true, true)
}

/// Fast form of [`coeffs_to_values`] with caller scratch and no allocation.
/// # Usage
/// Inputs have 1 to 2^24 finite entries. Output has the same length.
/// Use [`fast_work_len`] for scratch. Units are the input units.
/// Both float types use their own arithmetic; twiddle angles use libm in f64.
/// # Errors
/// Returns input, output length, or scratch length errors before writing.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{coeffs_to_values_fast, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// coeffs_to_values_fast(&[1.0, 1.0], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`coeffs_to_values`], [`fast_work_len`].
pub fn coeffs_to_values_fast<T: Float>(
    input: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    fast(input, out, work, false, false)
}

/// Fast form of [`coeffs_to_values_first`] with caller scratch and no allocation.
/// # Usage
/// Inputs have 1 to 2^24 finite entries. Output has the same length.
/// Use [`fast_work_len`] for scratch. Units are the input units.
/// Both float types use their own arithmetic; twiddle angles use libm in f64.
/// # Errors
/// Returns input, output length, or scratch length errors before writing.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{coeffs_to_values_first_fast, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// coeffs_to_values_first_fast(&[1.0, 1.0], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`coeffs_to_values_first`], [`fast_work_len`].
pub fn coeffs_to_values_first_fast<T: Float>(
    input: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    fast(input, out, work, true, false)
}

pub(crate) fn check_std_dev<T: Float>(std_dev: &[T], n: usize) -> Result<(), Error> {
    if std_dev.len() != 1 {
        check_len("std_dev", std_dev.len(), n)?;
    }
    if std_dev.iter().any(|v| !v.is_finite() || *v < T::ZERO) {
        return Err(Error::InvalidInput {
            name: "std_dev",
            reason: "must be finite and nonnegative",
        });
    }
    Ok(())
}
pub(crate) fn deviation<T: Float>(std_dev: &[T], j: usize) -> T {
    get(std_dev, if std_dev.len() == 1 { 0 } else { j })
}
fn uncertainties<T: Float>(
    std_dev: &[T],
    out: &mut [T],
    work: &mut [T],
    first: bool,
    forward: bool,
) {
    let n = out.len();
    let scale = std_dev.iter().fold(T::ZERO, |a, &b| a.max(b));
    if scale == T::ZERO {
        out.fill(T::ZERO);
        return;
    }
    if n == 1 {
        put(out, 0, deviation(std_dev, 0));
        return;
    }
    let m = if first { n } else { n - 1 };
    let l = 2 * m;
    let (data, scratch) = work.split_at_mut(2 * l);
    data.fill(T::ZERO);
    let mut total = T::ZERO;
    for j in 0..n {
        let s = deviation(std_dev, j) / scale;
        let mut v = s * s;
        if forward {
            v = v * if !first && (j == 0 || j == m) {
                T::HALF * T::HALF
            } else {
                T::ONE
            };
            total = total + v;
            let w = if !first && (j == 0 || j == m) {
                v
            } else {
                v * T::HALF
            };
            store(data, j, (w, T::ZERO));
            if first {
                store(data, l - 1 - j, (w, T::ZERO));
            } else if j != 0 && j != m {
                store(data, l - j, (w, T::ZERO));
            }
        } else {
            total = total + v;
            let w = if j == 0 || (!first && j == m) {
                v
            } else {
                v * T::HALF
            };
            store(data, j, (w, T::ZERO));
            if j != 0 && (first || j != m) {
                store(data, l - j, (w, T::ZERO));
            }
        }
    }
    fft(data, scratch);
    for k in 0..n {
        let q = if forward {
            2 * k
        } else {
            2 * k + usize::from(first)
        };
        let mut v = complex(data, q % l).0;
        if first && forward {
            v = multiply(
                complex(data, q % l),
                cis::<T>(
                    -core::f64::consts::PI * T::from_usize(q).to_f64() / T::from_usize(l).to_f64(),
                ),
            )
            .0;
        }
        let factor = if forward {
            (if k == 0 || (!first && k == m) {
                T::ONE
            } else {
                T::TWO
            }) / T::from_usize(m)
        } else {
            T::ONE
        };
        put(
            out,
            k,
            scale * ((total + v) * T::HALF).max(T::ZERO).sqrt() * factor,
        );
    }
}

/// [`values_to_coeffs`] with standard uncertainties for independent input errors.
/// # Usage
/// `std_dev` has one finite nonnegative value, or one per input. `uncertainty`
/// has the output length and units. Scratch uses [`fast_work_len`].
/// The value result has the same bits as [`values_to_coeffs`]; variances are exact linear propagation.
/// # Errors
/// Invalid deviations name `std_dev`; other errors match the value routine.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{values_to_coeffs_u, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// values_to_coeffs_u(&[1.0, 1.0], &[0.1], &mut [0.0; 2], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`values_to_coeffs`], [`fast_work_len`].
pub fn values_to_coeffs_u<T: Float>(
    input: &[T],
    std_dev: &[T],
    out: &mut [T],
    uncertainty: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_std_dev(std_dev, input.len())?;
    fast_check(input, out, work)?;
    check_len("uncertainty", uncertainty.len(), input.len())?;
    values_to_coeffs(input, out)?;
    uncertainties(std_dev, uncertainty, work, false, true);
    Ok(())
}

/// [`values_to_coeffs_fast`] with standard uncertainties for independent input errors.
/// # Usage
/// `std_dev` has one finite nonnegative value, or one per input. `uncertainty`
/// has the output length and units. Scratch uses [`fast_work_len`].
/// The value result has the same bits as [`values_to_coeffs_fast`]; variances are exact linear propagation.
/// # Errors
/// Invalid deviations name `std_dev`; other errors match the value routine.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{values_to_coeffs_fast_u, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// values_to_coeffs_fast_u(&[1.0, 1.0], &[0.1], &mut [0.0; 2], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`values_to_coeffs_fast`], [`fast_work_len`].
pub fn values_to_coeffs_fast_u<T: Float>(
    input: &[T],
    std_dev: &[T],
    out: &mut [T],
    uncertainty: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_std_dev(std_dev, input.len())?;
    fast_check(input, out, work)?;
    check_len("uncertainty", uncertainty.len(), input.len())?;
    values_to_coeffs_fast(input, out, work)?;
    uncertainties(std_dev, uncertainty, work, false, true);
    Ok(())
}

/// [`values_first_to_coeffs`] with standard uncertainties for independent input errors.
/// # Usage
/// `std_dev` has one finite nonnegative value, or one per input. `uncertainty`
/// has the output length and units. Scratch uses [`fast_work_len`].
/// The value result has the same bits as [`values_first_to_coeffs`]; variances are exact linear propagation.
/// # Errors
/// Invalid deviations name `std_dev`; other errors match the value routine.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{values_first_to_coeffs_u, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// values_first_to_coeffs_u(&[1.0, 1.0], &[0.1], &mut [0.0; 2], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`values_first_to_coeffs`], [`fast_work_len`].
pub fn values_first_to_coeffs_u<T: Float>(
    input: &[T],
    std_dev: &[T],
    out: &mut [T],
    uncertainty: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_std_dev(std_dev, input.len())?;
    fast_check(input, out, work)?;
    check_len("uncertainty", uncertainty.len(), input.len())?;
    values_first_to_coeffs(input, out)?;
    uncertainties(std_dev, uncertainty, work, true, true);
    Ok(())
}

/// [`values_first_to_coeffs_fast`] with standard uncertainties for independent input errors.
/// # Usage
/// `std_dev` has one finite nonnegative value, or one per input. `uncertainty`
/// has the output length and units. Scratch uses [`fast_work_len`].
/// The value result has the same bits as [`values_first_to_coeffs_fast`]; variances are exact linear propagation.
/// # Errors
/// Invalid deviations name `std_dev`; other errors match the value routine.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{values_first_to_coeffs_fast_u, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// values_first_to_coeffs_fast_u(&[1.0, 1.0], &[0.1], &mut [0.0; 2], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`values_first_to_coeffs_fast`], [`fast_work_len`].
pub fn values_first_to_coeffs_fast_u<T: Float>(
    input: &[T],
    std_dev: &[T],
    out: &mut [T],
    uncertainty: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_std_dev(std_dev, input.len())?;
    fast_check(input, out, work)?;
    check_len("uncertainty", uncertainty.len(), input.len())?;
    values_first_to_coeffs_fast(input, out, work)?;
    uncertainties(std_dev, uncertainty, work, true, true);
    Ok(())
}

/// [`coeffs_to_values`] with standard uncertainties for independent input errors.
/// # Usage
/// `std_dev` has one finite nonnegative value, or one per input. `uncertainty`
/// has the output length and units. Scratch uses [`fast_work_len`].
/// The value result has the same bits as [`coeffs_to_values`]; variances are exact linear propagation.
/// # Errors
/// Invalid deviations name `std_dev`; other errors match the value routine.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{coeffs_to_values_u, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// coeffs_to_values_u(&[1.0, 1.0], &[0.1], &mut [0.0; 2], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`coeffs_to_values`], [`fast_work_len`].
pub fn coeffs_to_values_u<T: Float>(
    input: &[T],
    std_dev: &[T],
    out: &mut [T],
    uncertainty: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_std_dev(std_dev, input.len())?;
    fast_check(input, out, work)?;
    check_len("uncertainty", uncertainty.len(), input.len())?;
    coeffs_to_values(input, out)?;
    uncertainties(std_dev, uncertainty, work, false, false);
    Ok(())
}

/// [`coeffs_to_values_fast`] with standard uncertainties for independent input errors.
/// # Usage
/// `std_dev` has one finite nonnegative value, or one per input. `uncertainty`
/// has the output length and units. Scratch uses [`fast_work_len`].
/// The value result has the same bits as [`coeffs_to_values_fast`]; variances are exact linear propagation.
/// # Errors
/// Invalid deviations name `std_dev`; other errors match the value routine.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{coeffs_to_values_fast_u, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// coeffs_to_values_fast_u(&[1.0, 1.0], &[0.1], &mut [0.0; 2], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`coeffs_to_values_fast`], [`fast_work_len`].
pub fn coeffs_to_values_fast_u<T: Float>(
    input: &[T],
    std_dev: &[T],
    out: &mut [T],
    uncertainty: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_std_dev(std_dev, input.len())?;
    fast_check(input, out, work)?;
    check_len("uncertainty", uncertainty.len(), input.len())?;
    coeffs_to_values_fast(input, out, work)?;
    uncertainties(std_dev, uncertainty, work, false, false);
    Ok(())
}

/// [`coeffs_to_values_first`] with standard uncertainties for independent input errors.
/// # Usage
/// `std_dev` has one finite nonnegative value, or one per input. `uncertainty`
/// has the output length and units. Scratch uses [`fast_work_len`].
/// The value result has the same bits as [`coeffs_to_values_first`]; variances are exact linear propagation.
/// # Errors
/// Invalid deviations name `std_dev`; other errors match the value routine.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{coeffs_to_values_first_u, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// coeffs_to_values_first_u(&[1.0, 1.0], &[0.1], &mut [0.0; 2], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`coeffs_to_values_first`], [`fast_work_len`].
pub fn coeffs_to_values_first_u<T: Float>(
    input: &[T],
    std_dev: &[T],
    out: &mut [T],
    uncertainty: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_std_dev(std_dev, input.len())?;
    fast_check(input, out, work)?;
    check_len("uncertainty", uncertainty.len(), input.len())?;
    coeffs_to_values_first(input, out)?;
    uncertainties(std_dev, uncertainty, work, true, false);
    Ok(())
}

/// [`coeffs_to_values_first_fast`] with standard uncertainties for independent input errors.
/// # Usage
/// `std_dev` has one finite nonnegative value, or one per input. `uncertainty`
/// has the output length and units. Scratch uses [`fast_work_len`].
/// The value result has the same bits as [`coeffs_to_values_first_fast`]; variances are exact linear propagation.
/// # Errors
/// Invalid deviations name `std_dev`; other errors match the value routine.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{coeffs_to_values_first_fast_u, fast_work_len};
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// coeffs_to_values_first_fast_u(&[1.0, 1.0], &[0.1], &mut [0.0; 2], &mut [0.0; 2], &mut work).unwrap();
/// ```
/// # See also
/// [`coeffs_to_values_first_fast`], [`fast_work_len`].
pub fn coeffs_to_values_first_fast_u<T: Float>(
    input: &[T],
    std_dev: &[T],
    out: &mut [T],
    uncertainty: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_std_dev(std_dev, input.len())?;
    fast_check(input, out, work)?;
    check_len("uncertainty", uncertainty.len(), input.len())?;
    coeffs_to_values_first_fast(input, out, work)?;
    uncertainties(std_dev, uncertainty, work, true, false);
    Ok(())
}
