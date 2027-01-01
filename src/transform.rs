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
use crate::error::{Error, check_len, check_values, no_nan_in};
use crate::float::Float;
use crate::points::{point_first, point_second};

/// Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
///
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
/// `coeffs` is unchanged on input validation failure. Arithmetic overflow
/// may change `coeffs` before an error is returned.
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
/// # How it fits
///
/// Take the values from points that [`chebyshev_points_second`](fn@crate::chebyshev_points_second) gives. [`coeffs_to_values`](fn@crate::coeffs_to_values) goes the other way. Use [`values_first_to_coeffs`](fn@crate::values_first_to_coeffs) for first-kind points, or [`from_fn`](fn@crate::from_fn) to skip the sampling. Method: [discrete cosine transform](https://en.wikipedia.org/wiki/Discrete_cosine_transform).
///
/// # See also
///
/// - [`coeffs_to_values`] converts in the reverse direction.
/// - [`values_first_to_coeffs`] uses the other node kind.
/// - [`crate::chebyshev_points_second`] gives the sample coordinates.
///
/// # References
///
/// - Method: `docs/methods/transform.md#values_to_coeffs`
/// - Mason and Handscomb (2002), Chebyshev Polynomials; locator: missing; read: none.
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

/// Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
///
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
/// `values` is unchanged on input validation failure. Arithmetic overflow
/// may change `values` before an error is returned.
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
/// # How it fits
///
/// It undoes [`values_to_coeffs`](fn@crate::values_to_coeffs). For one point that is not on the grid, use [`eval_series`](fn@crate::eval_series). Method: [Clenshaw algorithm](https://en.wikipedia.org/wiki/Clenshaw_algorithm).
///
/// # See also
///
/// - [`values_to_coeffs`] converts in the reverse direction.
/// - [`coeffs_to_values_first`] uses the other node kind.
/// - [`crate::chebyshev_points_second`] gives the sample coordinates.
///
/// # References
///
/// - Method: `docs/methods/transform.md#coeffs_to_values`
pub fn coeffs_to_values<T: Float>(coeffs: &[T], values: &mut [T]) -> Result<(), Error> {
    check_values("coeffs", coeffs)?;
    check_len("values", values.len(), coeffs.len())?;
    let n = coeffs.len();
    for (j, v) in values.iter_mut().enumerate() {
        *v = clenshaw(coeffs, point_second(j, n));
    }
    Ok(())
}

/// Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
///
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
/// `coeffs` is unchanged on input validation failure. Arithmetic overflow
/// may change `coeffs` before an error is returned.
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
/// # How it fits
///
/// Take the values from [`chebyshev_points_first`](fn@crate::chebyshev_points_first). [`coeffs_to_values_first`](fn@crate::coeffs_to_values_first) goes back. Use [`values_to_coeffs`](fn@crate::values_to_coeffs) for second-kind points. Method: [discrete cosine transform](https://en.wikipedia.org/wiki/Discrete_cosine_transform).
///
/// # See also
///
/// - [`coeffs_to_values_first`] converts in the reverse direction.
/// - [`values_to_coeffs`] uses the other node kind.
/// - [`crate::chebyshev_points_first`] gives the sample coordinates.
///
/// # References
///
/// - Method: `docs/methods/transform.md#values_first_to_coeffs`
/// - Mason and Handscomb (2002), Chebyshev Polynomials; locator: missing; read: none.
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

/// Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
///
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
/// `values` is unchanged on input validation failure. Arithmetic overflow
/// may change `values` before an error is returned.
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
/// # How it fits
///
/// It undoes [`values_first_to_coeffs`](fn@crate::values_first_to_coeffs). The points are the ones that [`chebyshev_points_first`](fn@crate::chebyshev_points_first) gives. Method: [Clenshaw algorithm](https://en.wikipedia.org/wiki/Clenshaw_algorithm).
///
/// # See also
///
/// - [`values_first_to_coeffs`] converts in the reverse direction.
/// - [`coeffs_to_values`] uses the other node kind.
/// - [`crate::chebyshev_points_first`] gives the sample coordinates.
///
/// # References
///
/// - Method: `docs/methods/transform.md#coeffs_to_values_first`
pub fn coeffs_to_values_first<T: Float>(coeffs: &[T], values: &mut [T]) -> Result<(), Error> {
    check_values("coeffs", coeffs)?;
    check_len("values", values.len(), coeffs.len())?;
    let n = coeffs.len();
    for (j, v) in values.iter_mut().enumerate() {
        *v = clenshaw(coeffs, point_first(j, n));
    }
    Ok(())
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

/// Scratch count for any fast transform.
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
///
/// # References
///
/// - Method: `docs/methods/transform.md#fast_work_len`
pub fn fast_work_len<T: Float>(n: usize) -> Result<usize, Error> {
    fast_len(n)?;
    let l = 2 * n;
    Ok(2 * l + 4 * (2 * l - 1).next_power_of_two())
}

// All callers bound indices by the FFT length or the checked output length.
fn get<T: Float>(s: &[T], i: usize) -> T {
    match s.get(i) {
        Some(&x) => x,
        None => T::ZERO,
    }
}
fn put<T: Float>(s: &mut [T], i: usize, x: T) {
    if let Some(v) = s.get_mut(i) {
        *v = x;
    }
}
fn cis<T: Float>(angle: f64) -> (T, T) {
    (
        T::from_f64(Float::cos(angle)),
        T::from_f64(Float::sin(angle)),
    )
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

// The DFT is derived from exp(-2 pi i j k / n). Twiddles restart every 32 steps.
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
    let mut len = 2;
    while len <= n {
        let angle = (if inverse { 2.0 } else { -2.0 }) * core::f64::consts::PI
            / <f64 as Float>::from_usize(len);
        let step = cis::<T>(angle);
        for block in s.chunks_exact_mut(2 * len) {
            let (left, right) = block.split_at_mut(len);
            let mut tw = (T::ONE, T::ZERO);
            for (k, (a, b)) in left
                .chunks_exact_mut(2)
                .zip(right.chunks_exact_mut(2))
                .enumerate()
            {
                if k % 32 == 0 {
                    tw = cis(angle * <f64 as Float>::from_usize(k));
                }
                if let ([ar, ai], [br, bi]) = (a, b) {
                    let re = *br * tw.0 - *bi * tw.1;
                    let im = *br * tw.1 + *bi * tw.0;
                    (*br, *bi) = (*ar - re, *ai - im);
                    (*ar, *ai) = (*ar + re, *ai + im);
                }
                tw = multiply(tw, step);
            }
        }
        len *= 2;
    }
    if inverse {
        let scale = T::from_usize(n);
        for x in s {
            *x = *x / scale;
        }
    }
}

fn chirp<T: Float>(j: usize, n: usize) -> (T, T) {
    // u64 avoids overflow at the maximum length on 32-bit targets.
    let r = (j as u64 * j as u64) % (2 * n) as u64;
    cis(
        -core::f64::consts::PI * f64::from(u32::try_from(r).unwrap_or(0))
            / <f64 as Float>::from_usize(n),
    )
}

// Bluestein: jk = (j^2 + k^2 - (j-k)^2)/2 gives a convolution.
fn fft<T: Float>(s: &mut [T], scratch: &mut [T]) {
    let n = s.len() / 2;
    if n.is_power_of_two() {
        radix(s, false);
        return;
    }
    let m = (2 * n - 1).next_power_of_two();
    let (a, rest) = scratch.split_at_mut(2 * m);
    let b = rest.get_mut(..2 * m).unwrap_or_default();
    a.fill(T::ZERO);
    b.fill(T::ZERO);
    for j in 0..n {
        let c = chirp(j, n);
        store(a, j, multiply(complex(s, j), c));
        store(b, j, (c.0, -c.1));
        if j > 0 {
            store(b, m - j, (c.0, -c.1));
        }
    }
    radix(a, false);
    radix(b, false);
    for j in 0..m {
        store(a, j, multiply(complex(a, j), complex(b, j)));
    }
    radix(a, true);
    for j in 0..n {
        store(s, j, multiply(complex(a, j), chirp(j, n)));
    }
}

fn fast_check<T: Float>(input: &[T], out: &[T], work: &[T], forward: bool) -> Result<(), Error> {
    fast_len(input.len())?;
    let (iname, oname) = if forward {
        ("values", "coeffs")
    } else {
        ("coeffs", "values")
    };
    for &x in input {
        if !x.is_finite() {
            return Err(Error::InvalidInput {
                name: iname,
                reason: "every value must be finite",
            });
        }
    }
    check_len(oname, out.len(), input.len())?;
    let needed = fast_work_len::<T>(input.len())?;
    if work.len() < needed {
        return Err(Error::SliceTooShort {
            name: "work",
            needed,
            found: work.len(),
        });
    }
    Ok(())
}

fn fast_transform<T: Float>(
    input: &[T],
    out: &mut [T],
    work: &mut [T],
    first: bool,
    forward: bool,
) -> Result<(), Error> {
    fast_transform_raw(input, out, work, first, forward)?;
    no_nan_in("out", out)
}

fn fast_transform_raw<T: Float>(
    input: &[T],
    out: &mut [T],
    work: &mut [T],
    first: bool,
    forward: bool,
) -> Result<(), Error> {
    fast_check(input, out, work, forward)?;
    let n = input.len();
    if n == 1 {
        put(out, 0, get(input, 0));
        return Ok(());
    }
    let l = if first { 2 * n } else { 2 * (n - 1) };
    let (s, scratch) = work.split_at_mut(2 * l);
    s.fill(T::ZERO);
    if forward {
        for (j, &x) in input.iter().enumerate() {
            store(s, j, (x, T::ZERO));
            let mirror = if first { l - 1 - j } else { l - j };
            if mirror < l {
                store(s, mirror, (x, T::ZERO));
            }
        }
    } else {
        for (k, &x) in input.iter().enumerate() {
            let x = if k % 2 == 1 { -x } else { x };
            let endpoint = k == 0 || (!first && k == n - 1);
            let x = if endpoint { x } else { x * T::HALF };
            let phase = if first {
                cis::<T>(
                    -core::f64::consts::PI * <f64 as Float>::from_usize(k)
                        / <f64 as Float>::from_usize(l),
                )
            } else {
                (T::ONE, T::ZERO)
            };
            let c = (x * phase.0, x * phase.1);
            store(s, k, c);
            if k > 0 && !endpoint {
                store(s, l - k, (c.0, -c.1));
            }
        }
    }
    fft(s, scratch);
    for (k, x) in out.iter_mut().enumerate() {
        let c = complex(s, k);
        if forward {
            let phase = if first {
                cis::<T>(
                    -core::f64::consts::PI * <f64 as Float>::from_usize(k)
                        / <f64 as Float>::from_usize(l),
                )
            } else {
                (T::ONE, T::ZERO)
            };
            let mut v = multiply(c, phase).0 / T::from_usize(if first { n } else { n - 1 });
            if k == 0 || (!first && k == n - 1) {
                v = v * T::HALF;
            }
            *x = if k % 2 == 1 { -v } else { v };
        } else {
            *x = c.0;
        }
    }
    Ok(())
}

/// FFT form of [`values_to_coeffs`], with the same units and rising node order.
/// # Usage
/// Pass equal input and output lengths in `1..=FAST_MAX_LEN`. All inputs must be finite.
/// Supply at least [`fast_work_len`] entries in `work`. No allocation occurs.
/// Arithmetic uses `T`; f32 results have single precision rounding error.
/// # Errors
/// Returns a length error, a nonfinite input error, or `SliceTooShort` for work.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{values_to_coeffs_fast, fast_work_len};
/// let mut out = [0.0_f64; 2];
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// values_to_coeffs_fast(&[1.0, 0.0], &mut out, &mut work).unwrap();
/// ```
/// # See also
/// [`values_to_coeffs`] and [`fast_work_len`].
///
/// # References
///
/// - Same method as `values_to_coeffs`.
pub fn values_to_coeffs_fast<T: Float>(
    input: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    fast_transform(input, out, work, false, true)
}

/// FFT form of [`values_first_to_coeffs`], with the same units and rising node order.
/// # Usage
/// Pass equal input and output lengths in `1..=FAST_MAX_LEN`. All inputs must be finite.
/// Supply at least [`fast_work_len`] entries in `work`. No allocation occurs.
/// Arithmetic uses `T`; f32 results have single precision rounding error.
/// # Errors
/// Returns a length error, a nonfinite input error, or `SliceTooShort` for work.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{values_first_to_coeffs_fast, fast_work_len};
/// let mut out = [0.0_f64; 2];
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// values_first_to_coeffs_fast(&[1.0, 0.0], &mut out, &mut work).unwrap();
/// ```
/// # See also
/// [`values_first_to_coeffs`] and [`fast_work_len`].
///
/// # References
///
/// - Same method as `values_first_to_coeffs`.
pub fn values_first_to_coeffs_fast<T: Float>(
    input: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    fast_transform(input, out, work, true, true)
}

/// FFT form of [`coeffs_to_values`], with the same units and rising node order.
/// # Usage
/// Pass equal input and output lengths in `1..=FAST_MAX_LEN`. All inputs must be finite.
/// Supply at least [`fast_work_len`] entries in `work`. No allocation occurs.
/// Arithmetic uses `T`; f32 results have single precision rounding error.
/// # Errors
/// Returns a length error, a nonfinite input error, or `SliceTooShort` for work.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{coeffs_to_values_fast, fast_work_len};
/// let mut out = [0.0_f64; 2];
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// coeffs_to_values_fast(&[1.0, 0.0], &mut out, &mut work).unwrap();
/// ```
/// # See also
/// [`coeffs_to_values`] and [`fast_work_len`].
///
/// # References
///
/// - Same method as `coeffs_to_values`.
pub fn coeffs_to_values_fast<T: Float>(
    input: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    fast_transform(input, out, work, false, false)
}

/// FFT form of [`coeffs_to_values_first`], with the same units and rising node order.
/// # Usage
/// Pass equal input and output lengths in `1..=FAST_MAX_LEN`. All inputs must be finite.
/// Supply at least [`fast_work_len`] entries in `work`. No allocation occurs.
/// Arithmetic uses `T`; f32 results have single precision rounding error.
/// # Errors
/// Returns a length error, a nonfinite input error, or `SliceTooShort` for work.
/// # Examples
/// ```
/// use ricemath_cheb::transform::{coeffs_to_values_first_fast, fast_work_len};
/// let mut out = [0.0_f64; 2];
/// let mut work = vec![0.0; fast_work_len::<f64>(2).unwrap()];
/// coeffs_to_values_first_fast(&[1.0, 0.0], &mut out, &mut work).unwrap();
/// ```
/// # See also
/// [`coeffs_to_values_first`] and [`fast_work_len`].
///
/// # References
///
/// - Same method as `coeffs_to_values_first`.
pub fn coeffs_to_values_first_fast<T: Float>(
    input: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    fast_transform(input, out, work, true, false)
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
