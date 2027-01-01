//! Eigenvalues of a real upper Hessenberg matrix by the Francis double-shift QR iteration.
//!
//! Source: Francis, J. G. F. (1961), The QR Transformation, read: none; Golub and Van Loan,
//! Matrix Computations, the Francis QR step, read: none. Spec:
//! `spec/hessenberg_eigenvalues.yaml`. Design point C11 of `PLAN.md`.

use crate::error::{Error, MAX_ORDER, check_finite, check_len};
use crate::float::Float;

/// A Householder reflector `I - tau v v^T` with `v[0] = 1`.
#[derive(Clone, Copy)]
struct Reflector<T: Float> {
    tau: T,
    v1: T,
    v2: T,
    len: usize,
}

/// Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
///
/// All eigenvalues of a real `n` by `n` upper Hessenberg matrix.
///
/// `h` is row major (`h[i * n + j]` is row `i`, column `j`) and is overwritten. The routine
/// validates every entry as finite. QR arithmetic uses only entries on or above the first
/// subdiagonal. It sets entries below that subdiagonal to 0 after validation.
///
/// One Francis double-shift QR step uses Householder reflectors of length 3, and one reflector
/// of length 2, on the active block. The shifts are the eigenvalues of the trailing 2 by 2
/// block. After 10 steps with no deflation, and again after 20, the step uses an exceptional
/// shift. The routine returns [`Error::NoConvergence`] after `30 * n` steps in total.
///
/// Deflation sets `h[i, i - 1]` to 0 when
/// `|h[i, i - 1]| <= EPSILON * (|h[i - 1, i - 1]| + |h[i, i]|)`. When that sum is 0, the scale
/// is the Frobenius norm of the active block. A 1 by 1 block contributes its diagonal entry. A
/// 2 by 2 block contributes the two roots of its characteristic polynomial. A complex pair is
/// stored with imaginary parts of both signs.
///
/// `re[k] + i im[k]` are the eigenvalues, sorted by real part and then by imaginary part.
///
/// # Usage
///
/// Use it for a matrix that is already upper Hessenberg. For the roots of a series, use [`roots`](fn@crate::roots).
/// `h` is row major with `n * n` entries; `1 <= n <=` [`MAX_ORDER`]; `re`, `im` have length `n`.
/// Every entry must be finite. Eigenvalues are in the units of the entries.
/// Common mistakes: pass a full matrix (entries below the subdiagonal are ignored); reuse `h` (it is overwritten).
///
/// # Errors
///
/// Checked in this order, before any iteration:
///
/// - [`Error::EmptySlice`] (name `"h"`): `n` is 0.
/// - [`Error::TooLarge`] (name `"n"`): `n` is above [`MAX_ORDER`].
/// - [`Error::LengthMismatch`] (name `"h"`): `h.len()` is not `n * n`.
/// - [`Error::LengthMismatch`] (name `"re"`): `re.len()` is not `n`.
/// - [`Error::LengthMismatch`] (name `"im"`): `im.len()` is not `n`.
/// - [`Error::InvalidInput`] (name `"h"`): any entry is NaN or infinite.
/// - [`Error::NoConvergence`] (reason `"Francis QR"`): the iteration did not finish.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::hessenberg_eigenvalues;
/// // The matrix [[0, -1], [1, 0]] is a quarter turn. Its eigenvalues are -i and i.
/// let mut h = [0.0_f64, -1.0, 1.0, 0.0];
/// let mut re = [0.0; 2];
/// let mut im = [0.0; 2];
/// hessenberg_eigenvalues(&mut h, 2, &mut re, &mut im).unwrap();
/// assert_eq!(re, [0.0, 0.0]);
/// assert_eq!(im, [-1.0, 1.0]);
/// ```
///
/// # How it fits
///
/// [`roots`](fn@crate::roots) calls it for you with the matrix of a series. Call it yourself only when you already have a table in Hessenberg form. Method: [QR algorithm](https://en.wikipedia.org/wiki/QR_algorithm).
///
/// # See also
///
/// - [`roots`](fn@crate::roots): real roots of a series through its colleague matrix
///
/// # References
///
/// - Method: `docs/methods/eigen.md#hessenberg_eigenvalues`
/// - Golub and Van Loan (2013), Matrix Computations; locator: missing; read: none.
pub fn hessenberg_eigenvalues<T: Float>(
    h: &mut [T],
    n: usize,
    re: &mut [T],
    im: &mut [T],
) -> Result<(), Error> {
    if n == 0 {
        return Err(Error::EmptySlice { name: "h" });
    }
    if n > MAX_ORDER {
        return Err(Error::TooLarge {
            name: "n",
            value: n,
            max: MAX_ORDER,
        });
    }
    check_len("h", h.len(), n * n)?;
    check_len("re", re.len(), n)?;
    check_len("im", im.len(), n)?;
    for value in h.iter() {
        check_finite("h", *value)?;
    }
    clear_strict_lower(h, n)?;
    let factor = scale_to_unit(h, n)?;
    drive_qr(h, n, re, im, 30 * n)?;
    if factor != T::ONE {
        for k in 0..n {
            *entry_mut(re, k)? = entry(re, k)? * factor;
            *entry_mut(im, k)? = entry(im, k)? * factor;
        }
    }
    sort_pairs(re, im)?;
    Ok(())
}

/// Writes 0 under the first subdiagonal. Those entries are not read.
fn clear_strict_lower<T: Float>(h: &mut [T], n: usize) -> Result<(), Error> {
    for i in 2..n {
        for j in 0..(i - 1) {
            *entry_mut(h, i * n + j)? = T::ZERO;
        }
    }
    Ok(())
}

/// Multiplies every Hessenberg entry by a power of two so the largest lies in `[1, 2)`.
///
/// The returned factor is that power of two: each eigenvalue of the scaled matrix, times the
/// factor, is an eigenvalue of the matrix that came in. A power of two keeps the scaling exact.
fn scale_to_unit<T: Float>(h: &mut [T], n: usize) -> Result<T, Error> {
    let mut max_abs = band_max_abs(h, n)?;
    if max_abs == T::ZERO {
        return Ok(T::ONE);
    }
    let mut factor = T::ONE;
    let mut guard = 0u16;
    while max_abs >= T::TWO && guard < 4096 {
        scale_band(h, n, T::HALF)?;
        max_abs = max_abs * T::HALF;
        factor = factor * T::TWO;
        guard += 1;
    }
    while max_abs < T::ONE && max_abs > T::ZERO && guard < 8192 {
        scale_band(h, n, T::TWO)?;
        max_abs = max_abs * T::TWO;
        factor = factor * T::HALF;
        guard += 1;
    }
    Ok(factor)
}

fn band_max_abs<T: Float>(h: &[T], n: usize) -> Result<T, Error> {
    let mut max_abs = T::ZERO;
    for i in 0..n {
        let j0 = i.saturating_sub(1);
        for j in j0..n {
            max_abs = max_abs.max(entry(h, i * n + j)?.abs());
        }
    }
    Ok(max_abs)
}

fn scale_band<T: Float>(h: &mut [T], n: usize, factor: T) -> Result<(), Error> {
    for i in 0..n {
        let j0 = i.saturating_sub(1);
        for j in j0..n {
            let p = i * n + j;
            *entry_mut(h, p)? = entry(h, p)? * factor;
        }
    }
    Ok(())
}

/// QR steps until every block has deflated.
fn drive_qr<T: Float>(
    h: &mut [T],
    n: usize,
    re: &mut [T],
    im: &mut [T],
    max_steps: usize,
) -> Result<(), Error> {
    drive_qr_observed(h, n, re, im, max_steps, |_| {})
}

/// The same driver with a step observer for a direct iteration-budget proof.
fn drive_qr_observed<T: Float, F: FnMut(usize)>(
    h: &mut [T],
    n: usize,
    re: &mut [T],
    im: &mut [T],
    max_steps: usize,
    mut observe: F,
) -> Result<(), Error> {
    let mut steps = 0..max_steps;
    let mut since_deflation = 0usize;
    let mut high = n - 1;
    loop {
        let mut norm = None;
        while high > 0 && subdiagonal_is_small(h, n, high, 0, high, &mut norm)? {
            *entry_mut(re, high)? = entry(h, high * n + high)?;
            *entry_mut(im, high)? = T::ZERO;
            *entry_mut(h, high * n + (high - 1))? = T::ZERO;
            high -= 1;
            since_deflation = 0;
            norm = None;
        }
        if high == 0 {
            *entry_mut(re, 0)? = entry(h, 0)?;
            *entry_mut(im, 0)? = T::ZERO;
            return Ok(());
        }
        norm = None;
        if high == 1 || subdiagonal_is_small(h, n, high - 1, 0, high, &mut norm)? {
            write_quadratic(h, n, high - 1, re, im)?;
            if high >= 2 {
                *entry_mut(h, (high - 1) * n + (high - 2))? = T::ZERO;
            }
            if high == 1 {
                return Ok(());
            }
            high -= 2;
            since_deflation = 0;
            continue;
        }
        let low = unreduced_start(h, n, high)?;
        // Deflation does not use a step. Check the budget only before a QR step.
        steps.next().ok_or(Error::NoConvergence {
            reason: "Francis QR",
        })?;
        since_deflation += 1;
        observe(since_deflation);
        let (sum, product) = shift_pair(h, n, high, since_deflation)?;
        francis_step(h, n, low, high, sum, product)?;
    }
}

/// `|h[i, i-1]| <= eps * scale`, with the diagonal sum, or the block norm when that sum is 0.
fn subdiagonal_is_small<T: Float>(
    h: &[T],
    n: usize,
    i: usize,
    low: usize,
    high: usize,
    norm: &mut Option<T>,
) -> Result<bool, Error> {
    let sub = entry(h, i * n + (i - 1))?.abs();
    let diag = entry(h, (i - 1) * n + (i - 1))?.abs() + entry(h, i * n + i)?.abs();
    let scale = if diag == T::ZERO {
        if let Some(value) = *norm {
            value
        } else {
            let value = block_frobenius(h, n, low, high)?;
            *norm = Some(value);
            value
        }
    } else {
        diag
    };
    Ok(sub <= T::EPSILON * scale)
}

fn block_frobenius<T: Float>(h: &[T], n: usize, low: usize, high: usize) -> Result<T, Error> {
    let mut sum = T::ZERO;
    for i in low..=high {
        let j0 = i.saturating_sub(1).max(low);
        for j in j0..=high {
            let a = entry(h, i * n + j)?;
            sum = sum + a * a;
        }
    }
    Ok(sum.sqrt())
}

/// Top index of the unreduced block that ends at `high`. Zeros the subdiagonal just above it.
fn unreduced_start<T: Float>(h: &mut [T], n: usize, high: usize) -> Result<usize, Error> {
    let mut low = high;
    let mut norm = None;
    while low > 0 && !subdiagonal_is_small(h, n, low, 0, high, &mut norm)? {
        low -= 1;
    }
    if low > 0 {
        *entry_mut(h, low * n + (low - 1))? = T::ZERO;
        Ok(low)
    } else {
        Ok(0)
    }
}

/// Trace and determinant of the shift, or an exceptional double shift at steps 10 and 20.
fn shift_pair<T: Float>(
    h: &[T],
    n: usize,
    high: usize,
    since_deflation: usize,
) -> Result<(T, T), Error> {
    if since_deflation == 10 || since_deflation == 20 {
        // Wilkinson's exceptional shift: the last diagonal plus the two subdiagonal magnitudes.
        let ex =
            entry(h, high * n + (high - 1))?.abs() + entry(h, (high - 1) * n + (high - 2))?.abs();
        let shift = entry(h, high * n + high)? + ex;
        Ok((shift + shift, shift * shift))
    } else {
        let a = entry(h, (high - 1) * n + (high - 1))?;
        let b = entry(h, (high - 1) * n + high)?;
        let c = entry(h, high * n + (high - 1))?;
        let d = entry(h, high * n + high)?;
        Ok((a + d, a * d - b * c))
    }
}

/// One implicit double-shift step on the inclusive block `[low, high]` (size at least 3).
fn francis_step<T: Float>(
    h: &mut [T],
    n: usize,
    low: usize,
    high: usize,
    sum: T,
    product: T,
) -> Result<(), Error> {
    let h00 = entry(h, low * n + low)?;
    let h10 = entry(h, (low + 1) * n + low)?;
    let h01 = entry(h, low * n + (low + 1))?;
    let h11 = entry(h, (low + 1) * n + (low + 1))?;
    let mut x = h00 * h00 + h01 * h10 - sum * h00 + product;
    let mut y = h10 * (h00 + h11 - sum);
    let mut z = h10 * entry(h, (low + 2) * n + (low + 1))?;
    for k in low..(high - 1) {
        if k > low {
            let col = k - 1;
            x = entry(h, k * n + col)?;
            y = entry(h, (k + 1) * n + col)?;
            z = entry(h, (k + 2) * n + col)?;
        }
        let refl = reflector(x, y, z, 3);
        let c0 = if k == low { k } else { k - 1 };
        apply_left(h, n, k, refl, c0, high)?;
        apply_right(h, n, k, refl, low, (k + 3).min(high))?;
        // The reflector clears the bulge in the column just to its left.
        if k > low {
            *entry_mut(h, (k + 1) * n + (k - 1))? = T::ZERO;
            *entry_mut(h, (k + 2) * n + (k - 1))? = T::ZERO;
        }
    }
    let col = high - 2;
    x = entry(h, (high - 1) * n + col)?;
    y = entry(h, high * n + col)?;
    let refl = reflector(x, y, T::ZERO, 2);
    apply_left(h, n, high - 1, refl, col, high)?;
    apply_right(h, n, high - 1, refl, low, high)?;
    *entry_mut(h, high * n + col)? = T::ZERO;
    Ok(())
}

fn reflector<T: Float>(x: T, y: T, z: T, len: usize) -> Reflector<T> {
    let mut sigma = y * y;
    if len == 3 {
        sigma = sigma + z * z;
    }
    if sigma == T::ZERO {
        return Reflector {
            tau: T::ZERO,
            v1: T::ZERO,
            v2: T::ZERO,
            len,
        };
    }
    let norm = (x * x + sigma).sqrt();
    let beta = if x >= T::ZERO { -norm } else { norm };
    let denom = x - beta;
    if denom == T::ZERO || beta == T::ZERO {
        return Reflector {
            tau: T::ZERO,
            v1: T::ZERO,
            v2: T::ZERO,
            len,
        };
    }
    Reflector {
        tau: (beta - x) / beta,
        v1: y / denom,
        v2: if len == 3 { z / denom } else { T::ZERO },
        len,
    }
}

fn apply_left<T: Float>(
    h: &mut [T],
    n: usize,
    row: usize,
    refl: Reflector<T>,
    c0: usize,
    c1: usize,
) -> Result<(), Error> {
    if refl.tau == T::ZERO {
        return Ok(());
    }
    for j in c0..=c1 {
        let mut dot = entry(h, row * n + j)?;
        dot = dot + refl.v1 * entry(h, (row + 1) * n + j)?;
        if refl.len == 3 {
            dot = dot + refl.v2 * entry(h, (row + 2) * n + j)?;
        }
        let step = refl.tau * dot;
        *entry_mut(h, row * n + j)? = entry(h, row * n + j)? - step;
        *entry_mut(h, (row + 1) * n + j)? = entry(h, (row + 1) * n + j)? - refl.v1 * step;
        if refl.len == 3 {
            *entry_mut(h, (row + 2) * n + j)? = entry(h, (row + 2) * n + j)? - refl.v2 * step;
        }
    }
    Ok(())
}

fn apply_right<T: Float>(
    h: &mut [T],
    n: usize,
    col: usize,
    refl: Reflector<T>,
    r0: usize,
    r1: usize,
) -> Result<(), Error> {
    if refl.tau == T::ZERO {
        return Ok(());
    }
    for i in r0..=r1 {
        let base = i * n + col;
        let mut dot = entry(h, base)?;
        dot = dot + entry(h, base + 1)? * refl.v1;
        if refl.len == 3 {
            dot = dot + entry(h, base + 2)? * refl.v2;
        }
        let step = refl.tau * dot;
        *entry_mut(h, base)? = entry(h, base)? - step;
        *entry_mut(h, base + 1)? = entry(h, base + 1)? - refl.v1 * step;
        if refl.len == 3 {
            *entry_mut(h, base + 2)? = entry(h, base + 2)? - refl.v2 * step;
        }
    }
    Ok(())
}

/// Roots of `lambda^2 - (a+d) lambda + (ad - bc) = 0`, real pair or a conjugate pair.
fn write_quadratic<T: Float>(
    h: &[T],
    n: usize,
    i: usize,
    re: &mut [T],
    im: &mut [T],
) -> Result<(), Error> {
    let a = entry(h, i * n + i)?;
    let b = entry(h, i * n + (i + 1))?;
    let c = entry(h, (i + 1) * n + i)?;
    let d = entry(h, (i + 1) * n + (i + 1))?;
    let (r1, i1, r2, i2) = quadratic_roots(a, b, c, d);
    *entry_mut(re, i)? = r1;
    *entry_mut(im, i)? = i1;
    *entry_mut(re, i + 1)? = r2;
    *entry_mut(im, i + 1)? = i2;
    Ok(())
}

fn quadratic_roots<T: Float>(a: T, b: T, c: T, d: T) -> (T, T, T, T) {
    let scale = a.abs().max(b.abs()).max(c.abs()).max(d.abs()).max(T::ONE);
    let a = a / scale;
    let b = b / scale;
    let c = c / scale;
    let d = d / scale;
    let trace = a + d;
    let det = a * d - b * c;
    let disc = trace * trace - T::TWO * T::TWO * det;
    if disc >= T::ZERO {
        let root = disc.sqrt();
        let r1 = if trace >= T::ZERO {
            (trace + root) * T::HALF
        } else {
            (trace - root) * T::HALF
        };
        let r2 = if r1 == T::ZERO { T::ZERO } else { det / r1 };
        (r1 * scale, T::ZERO, r2 * scale, T::ZERO)
    } else {
        let real = trace * T::HALF * scale;
        let imag = (-disc).sqrt() * T::HALF * scale;
        (real, -imag, real, imag)
    }
}

/// Insertion sort by real part, then by imaginary part.
fn sort_pairs<T: Float>(re: &mut [T], im: &mut [T]) -> Result<(), Error> {
    for i in 1..re.len() {
        let rr = entry(re, i)?;
        let ii = entry(im, i)?;
        let mut j = i;
        while j > 0
            && (entry(re, j - 1)? > rr || (entry(re, j - 1)? == rr && entry(im, j - 1)? > ii))
        {
            *entry_mut(re, j)? = entry(re, j - 1)?;
            *entry_mut(im, j)? = entry(im, j - 1)?;
            j -= 1;
        }
        *entry_mut(re, j)? = rr;
        *entry_mut(im, j)? = ii;
    }
    Ok(())
}

/// Checked access to the validated matrix and output slices.
fn entry<T: Float>(values: &[T], index: usize) -> Result<T, Error> {
    values.get(index).copied().ok_or(Error::SliceTooShort {
        name: "eigen workspace",
        needed: index + 1,
        found: values.len(),
    })
}

/// Checked write access; invalid internal indices return an error.
fn entry_mut<T: Float>(values: &mut [T], index: usize) -> Result<&mut T, Error> {
    let found = values.len();
    values.get_mut(index).ok_or(Error::SliceTooShort {
        name: "eigen workspace",
        needed: index + 1,
        found,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_budget_allows_deflation_after_the_last_step() {
        // Given a Jordan chain, when no step is allowed, then report the QR limit.
        let h = [1.0_f64, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0];
        let mut unstepped = h;
        assert_eq!(
            drive_qr(&mut unstepped, 3, &mut [0.0; 3], &mut [0.0; 3], 0),
            Err(Error::NoConvergence {
                reason: "Francis QR"
            })
        );
        // Given one allowed step, when the chain deflates, then return its exact roots.
        let mut re = [0.0; 3];
        let mut im = [1.0; 3];
        let mut stepped = h;
        assert_eq!(drive_qr(&mut stepped, 3, &mut re, &mut im, 1), Ok(()));
        assert_eq!(re.map(f64::to_bits), [1.0_f64.to_bits(); 3]);
        assert_eq!(im.map(f64::to_bits), [0; 3]);
    }

    fn observed_budget<T: Float>() {
        let exponent = if T::MANTISSA_DIGITS == 24 { -80 } else { -333 };
        let tiny = T::from_f64(libm::scalbn(1.0, exponent));
        let mut h = [T::ZERO; 16];
        *h.get_mut(0).unwrap() = T::ONE;
        for index in [5, 9, 10, 14, 15] {
            *h.get_mut(index).unwrap() = tiny;
        }
        let mut visits = [0; 120];
        let mut count = 0;
        let result = drive_qr_observed(
            &mut h,
            4,
            &mut [T::ZERO; 4],
            &mut [T::ZERO; 4],
            120,
            |since| {
                *visits.get_mut(count).unwrap() = since;
                count += 1;
            },
        );
        assert_eq!(
            result,
            Err(Error::NoConvergence {
                reason: "Francis QR"
            })
        );
        assert_eq!(count, 30 * 4);
        assert_eq!(visits, core::array::from_fn(|i| i + 1));
        assert_eq!(visits.get(9), Some(&10));
        assert_eq!(visits.get(19), Some(&20));
    }

    #[test]
    fn driver_observes_exceptional_steps_and_exact_total_budget() {
        // Given a stagnant active block, when the real driver runs, then it
        // visits steps 10 and 20 and stops before step 30*n+1 in both formats.
        observed_budget::<f32>();
        observed_budget::<f64>();
    }

    #[test]
    fn scale_powers_and_boundaries() {
        // Given exact powers of two, when scaled, then the maximum is in [1, 2).
        for value in [
            0.0_f64,
            0.25,
            0.5,
            1.0,
            2.0,
            8.0,
            f64::MIN_POSITIVE,
            f64::from_bits(1),
            f64::MAX,
        ] {
            let mut h = [value];
            let factor = scale_to_unit(&mut h, 1).unwrap();
            let scaled = h.first().copied().unwrap();
            if value == 0.0 {
                assert_eq!(factor, 1.0);
                assert_eq!(scaled, 0.0);
            } else {
                assert!((1.0..2.0).contains(&scaled), "{value}: {scaled}");
                assert_eq!((scaled * factor).to_bits(), value.to_bits());
            }
        }
    }

    #[test]
    fn band_norm_and_unreduced_boundary() {
        // Given a 3-4-12 block, when measured, then its Euclidean norm is 13.
        let h = [1.0, 1.0, 2.0, 0.0, 3.0, 4.0, f64::NAN, 0.0, 12.0];
        assert_eq!(block_frobenius(&h, 3, 1, 2), Ok(13.0));
        assert_eq!(band_max_abs(&h, 3), Ok(12.0));
        // Given a tiny split before a coupled pair, when found, then only it is zeroed.
        let mut h = [2.0, 1.0, 0.0, f64::EPSILON, 3.0, 1.0, 0.0, 2.0, 4.0];
        assert_eq!(unreduced_start(&mut h, 3, 2), Ok(1));
        assert_eq!(h.get(3).copied(), Some(0.0));
        assert_eq!(h.get(7).copied(), Some(2.0));
    }

    #[test]
    fn unreduced_split_below_the_first_row() {
        // Given a split at row two, when found, then preserve the upper band.
        let mut h = [
            1.0,
            2.0,
            3.0,
            4.0,
            1.0,
            2.0,
            3.0,
            4.0,
            0.0,
            f64::EPSILON,
            3.0,
            4.0,
            0.0,
            0.0,
            2.0,
            4.0,
        ];
        assert_eq!(unreduced_start(&mut h, 4, 3), Ok(2));
        assert_eq!(h.get(9).copied(), Some(0.0));
        assert_eq!(h.get(7).copied(), Some(4.0));
    }

    #[test]
    fn deflation_at_epsilon_and_cached_norm() {
        // Given equal diagonal magnitudes, when the threshold is reached, then deflate.
        for (sub, small) in [(5.0 * f64::EPSILON, true), (6.0 * f64::EPSILON, false)] {
            let h = [2.0, 7.0, 0.0, sub, -3.0, 8.0, 0.0, 9.0, 10.0];
            assert_eq!(subdiagonal_is_small(&h, 3, 1, 0, 2, &mut None), Ok(small));
        }
        let h = [1.0, 0.0, 0.0, 1.0, 2.0, 1.0, 0.0, 5.0 * f64::EPSILON, -3.0];
        assert_eq!(subdiagonal_is_small(&h, 3, 2, 0, 2, &mut None), Ok(true));
        // Given zero diagonals and a cached norm, when checked, then reuse the norm.
        let h = [0.0, 4.0, 0.0, 0.0];
        let mut norm = None;
        assert_eq!(subdiagonal_is_small(&h, 2, 1, 0, 1, &mut norm), Ok(true));
        assert_eq!(norm, Some(4.0));
        let h = [0.0, 0.0, 3.0 * f64::EPSILON, 0.0];
        assert_eq!(subdiagonal_is_small(&h, 2, 1, 0, 1, &mut norm), Ok(true));
        assert_eq!(norm, Some(4.0));
    }

    #[test]
    fn exceptional_shifts_use_both_subdiagonals() {
        // Given trailing diagonal 7 and subdiagonals -2 and -3, the repeated shift is 12.
        let h = [1.0, 4.0, 5.0, -2.0, 6.0, 8.0, 0.0, -3.0, 7.0];
        for step in [10, 20] {
            assert_eq!(shift_pair(&h, 3, 2, step), Ok((24.0, 144.0)));
        }
        let h4 = [
            1.0, 4.0, 5.0, 9.0, 1.0, 2.0, 3.0, 11.0, 0.0, -2.0, 6.0, 8.0, 0.0, 0.0, -3.0, 7.0,
        ];
        assert_eq!(shift_pair(&h4, 4, 3, 10), Ok((24.0, 144.0)));
        for step in [0, 9, 11, 19, 21] {
            assert_eq!(shift_pair(&h, 3, 2, step), Ok((13.0, 66.0)));
        }
    }

    #[test]
    fn qr_step_preserves_similarity_and_clears_bulges() {
        // Given a nonsymmetric Hessenberg matrix, when stepped, then preserve trace and norm.
        let mut h = [
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 0.0, 9.0, 10.0, 11.0, 0.0, 0.0, 12.0, 13.0,
        ];
        for (index, value) in h.iter_mut().enumerate() {
            *value *= 0.1 * f64::from(u32::try_from(index + 1).unwrap());
        }
        let norm: f64 = h.iter().map(|x| x * x).sum();
        assert_eq!(francis_step(&mut h, 4, 0, 3, 2.0, 3.0), Ok(()));
        let trace: f64 = h.iter().step_by(5).sum();
        let after: f64 = h.iter().map(|x| x * x).sum();
        assert!((trace - 35.5).abs() < 1e-12);
        assert!((after - norm).abs() < 1e-10);
        for index in [8, 12, 13] {
            assert_eq!(h.get(index).copied(), Some(0.0));
        }
    }

    #[test]
    fn repeated_shift_reverses_a_jordan_chain() {
        // Given a Jordan chain and its repeated eigenvalue shift, then QR reverses the chain.
        let mut h = [1.0_f64, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0];
        assert_eq!(francis_step(&mut h, 3, 0, 2, 2.0, 1.0), Ok(()));
        assert_eq!(h, [1.0, -1.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn qr_step_on_a_block_after_a_split() {
        // Given a trailing Jordan chain, when stepped, then use that block's first diagonal.
        let mut h = [
            17.0_f64, 2.0, 3.0, 4.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0,
        ];
        assert_eq!(francis_step(&mut h, 4, 1, 3, 2.0, 1.0), Ok(()));
        assert_eq!(
            h,
            [
                17.0, 2.0, 3.0, 4.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0, 1.0
            ]
        );
    }

    #[test]
    fn stable_quadratic_selects_the_large_root() {
        // Given roots 1 and 2^-100, when solved, then retain the small root by division.
        let tiny = libm::scalbn(1.0, -100);
        assert_eq!(quadratic_roots(1.0, 0.0, 0.0, tiny), (1.0, 0.0, tiny, 0.0));
        assert_eq!(
            quadratic_roots(-1.0, 0.0, 0.0, -tiny),
            (-1.0, 0.0, -tiny, 0.0)
        );
        assert_eq!(quadratic_roots(0.0, -1.0, 1.0, 0.0), (0.0, -1.0, 0.0, 1.0));
    }

    #[test]
    fn pair_sort_and_checked_access() {
        // Given equal real parts and mixed imaginary parts, when sorted, then order both keys.
        let mut re = [2.0, 1.0, 1.0, 1.0];
        let mut im = [0.0, 3.0, -3.0, -3.0];
        assert_eq!(sort_pairs(&mut re, &mut im), Ok(()));
        assert_eq!(re, [1.0, 1.0, 1.0, 2.0]);
        assert_eq!(im, [-3.0, -3.0, 3.0, 0.0]);
        // Equal numeric keys must keep their input order, including signed zero bits.
        let mut zero_re = [-0.0_f64, 0.0];
        let mut zero_im = [0.0_f64, -0.0];
        assert_eq!(sort_pairs(&mut zero_re, &mut zero_im), Ok(()));
        assert_eq!(
            zero_re.first().copied().unwrap().to_bits(),
            (-0.0_f64).to_bits()
        );
        assert_eq!(
            zero_im.first().copied().unwrap().to_bits(),
            0.0_f64.to_bits()
        );
        // Given an invalid index, when accessed, then needed is index plus one.
        let error = Error::SliceTooShort {
            name: "eigen workspace",
            needed: 4,
            found: 2,
        };
        assert_eq!(entry(&[1.0, 2.0], 3), Err(error));
        assert_eq!(entry_mut(&mut [1.0, 2.0], 3), Err(error));
    }
}
