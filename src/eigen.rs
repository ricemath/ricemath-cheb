//! Eigenvalues of a real upper Hessenberg matrix by the Francis double-shift QR iteration.
//!
//! Source: Francis, J. G. F. (1961), The QR Transformation, read: none; Golub and Van Loan,
//! Matrix Computations, the Francis QR step, read: none. Spec:
//! `spec/hessenberg_eigenvalues.yaml`. Design point C11 of `PLAN.md`.

#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::error::{Error, MAX_ORDER, check_len};
use crate::float::Float;

/// A Householder reflector `I - tau v v^T` with `v[0] = 1`.
#[derive(Clone, Copy)]
struct Reflector<T: Float> {
    tau: T,
    v1: T,
    v2: T,
    len: usize,
}

/// All eigenvalues of a real `n` by `n` upper Hessenberg matrix.
///
/// `h` is row major (`h[i * n + j]` is row `i`, column `j`) and is overwritten. The routine
/// reads an entry only on or above the first subdiagonal. It sets every entry below that
/// subdiagonal to 0 before it does any other work on `h`.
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
/// `h` is row major with `n * n` entries; `1 <= n <=` [`MAX_ORDER`](crate::MAX_ORDER); `re`, `im` have length `n`.
/// Entries on and above the first subdiagonal must be finite. Eigenvalues are in the units of the entries.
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
/// - [`Error::InvalidInput`] (name `"h"`): an entry on or above the first subdiagonal is NaN
///   or infinite.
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
/// # See also
///
/// - [`roots`](fn@crate::roots): real roots of a series through its colleague matrix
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
    check_finite_band(h, n)?;
    clear_strict_lower(h, n);
    let factor = scale_to_unit(h, n);
    drive_qr(h, n, re, im)?;
    if factor != T::ONE {
        for k in 0..n {
            re[k] = re[k] * factor;
            im[k] = im[k] * factor;
        }
    }
    sort_pairs(re, im);
    Ok(())
}

/// NaN or an infinite value on or above the first subdiagonal.
fn check_finite_band<T: Float>(h: &[T], n: usize) -> Result<(), Error> {
    for i in 0..n {
        let j0 = i.saturating_sub(1);
        for j in j0..n {
            if !h[i * n + j].is_finite() {
                return Err(Error::InvalidInput {
                    name: "h",
                    reason: "must be finite",
                });
            }
        }
    }
    Ok(())
}

/// Writes 0 under the first subdiagonal. Those entries are not read.
fn clear_strict_lower<T: Float>(h: &mut [T], n: usize) {
    for i in 2..n {
        for j in 0..(i - 1) {
            h[i * n + j] = T::ZERO;
        }
    }
}

/// Multiplies every Hessenberg entry by a power of two so the largest lies in `[1, 2)`.
///
/// The returned factor is that power of two: each eigenvalue of the scaled matrix, times the
/// factor, is an eigenvalue of the matrix that came in. A power of two keeps the scaling exact.
fn scale_to_unit<T: Float>(h: &mut [T], n: usize) -> T {
    let mut max_abs = band_max_abs(h, n);
    if max_abs == T::ZERO {
        return T::ONE;
    }
    let mut factor = T::ONE;
    let mut guard = 0u16;
    while max_abs >= T::TWO && guard < 4096 {
        scale_band(h, n, T::HALF);
        max_abs = max_abs * T::HALF;
        factor = factor * T::TWO;
        guard += 1;
    }
    while max_abs < T::ONE && max_abs > T::ZERO && guard < 8192 {
        scale_band(h, n, T::TWO);
        max_abs = max_abs * T::TWO;
        factor = factor * T::HALF;
        guard += 1;
    }
    factor
}

fn band_max_abs<T: Float>(h: &[T], n: usize) -> T {
    let mut max_abs = T::ZERO;
    for i in 0..n {
        let j0 = i.saturating_sub(1);
        for j in j0..n {
            max_abs = max_abs.max(h[i * n + j].abs());
        }
    }
    max_abs
}

fn scale_band<T: Float>(h: &mut [T], n: usize, factor: T) {
    for i in 0..n {
        let j0 = i.saturating_sub(1);
        for j in j0..n {
            let p = i * n + j;
            h[p] = h[p] * factor;
        }
    }
}

/// QR steps until every block has deflated.
fn drive_qr<T: Float>(h: &mut [T], n: usize, re: &mut [T], im: &mut [T]) -> Result<(), Error> {
    let mut total = 0usize;
    let mut since_deflation = 0usize;
    let mut high = n - 1;
    loop {
        let mut norm = None;
        while high > 0 && subdiagonal_is_small(h, n, high, 0, high, &mut norm) {
            re[high] = h[high * n + high];
            im[high] = T::ZERO;
            h[high * n + (high - 1)] = T::ZERO;
            high -= 1;
            since_deflation = 0;
            norm = None;
        }
        if high == 0 {
            re[0] = h[0];
            im[0] = T::ZERO;
            return Ok(());
        }
        norm = None;
        if high == 1 || subdiagonal_is_small(h, n, high - 1, 0, high, &mut norm) {
            write_quadratic(h, n, high - 1, re, im);
            if high >= 2 {
                h[(high - 1) * n + (high - 2)] = T::ZERO;
            }
            if high == 1 {
                return Ok(());
            }
            high -= 2;
            since_deflation = 0;
            continue;
        }
        let low = unreduced_start(h, n, high);
        if total >= 30 * n {
            return Err(Error::NoConvergence {
                reason: "Francis QR",
            });
        }
        total += 1;
        since_deflation += 1;
        let (sum, product) = shift_pair(h, n, high, since_deflation);
        francis_step(h, n, low, high, sum, product);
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
) -> bool {
    let sub = h[i * n + (i - 1)].abs();
    let diag = h[(i - 1) * n + (i - 1)].abs() + h[i * n + i].abs();
    let scale = if diag == T::ZERO {
        *norm.get_or_insert_with(|| block_frobenius(h, n, low, high))
    } else {
        diag
    };
    sub <= T::EPSILON * scale
}

fn block_frobenius<T: Float>(h: &[T], n: usize, low: usize, high: usize) -> T {
    let mut sum = T::ZERO;
    for i in low..=high {
        let j0 = i.saturating_sub(1).max(low);
        for j in j0..=high {
            let a = h[i * n + j];
            sum = sum + a * a;
        }
    }
    sum.sqrt()
}

/// Top index of the unreduced block that ends at `high`. Zeros the subdiagonal just above it.
fn unreduced_start<T: Float>(h: &mut [T], n: usize, high: usize) -> usize {
    let mut low = high;
    let mut norm = None;
    while low > 0 && !subdiagonal_is_small(h, n, low, 0, high, &mut norm) {
        low -= 1;
    }
    if low > 0 {
        h[low * n + (low - 1)] = T::ZERO;
        low
    } else {
        0
    }
}

/// Trace and determinant of the shift, or an exceptional double shift at steps 10 and 20.
fn shift_pair<T: Float>(h: &[T], n: usize, high: usize, since_deflation: usize) -> (T, T) {
    if since_deflation == 10 || since_deflation == 20 {
        // Wilkinson's exceptional shift: the last diagonal plus the two subdiagonal magnitudes.
        let ex = h[high * n + (high - 1)].abs() + h[(high - 1) * n + (high - 2)].abs();
        let shift = h[high * n + high] + ex;
        (shift + shift, shift * shift)
    } else {
        let a = h[(high - 1) * n + (high - 1)];
        let b = h[(high - 1) * n + high];
        let c = h[high * n + (high - 1)];
        let d = h[high * n + high];
        (a + d, a * d - b * c)
    }
}

/// One implicit double-shift step on the inclusive block `[low, high]` (size at least 3).
fn francis_step<T: Float>(h: &mut [T], n: usize, low: usize, high: usize, sum: T, product: T) {
    let h00 = h[low * n + low];
    let h10 = h[(low + 1) * n + low];
    let h01 = h[low * n + (low + 1)];
    let h11 = h[(low + 1) * n + (low + 1)];
    let mut x = h00 * h00 + h01 * h10 - sum * h00 + product;
    let mut y = h10 * (h00 + h11 - sum);
    let mut z = h10 * h[(low + 2) * n + (low + 1)];
    for k in low..(high - 1) {
        if k > low {
            let col = k - 1;
            x = h[k * n + col];
            y = h[(k + 1) * n + col];
            z = h[(k + 2) * n + col];
        }
        let refl = reflector(x, y, z, 3);
        let c0 = if k == low { k } else { k - 1 };
        apply_left(h, n, k, refl, c0, high);
        apply_right(h, n, k, refl, low, (k + 3).min(high));
        // The reflector clears the bulge in the column just to its left.
        if k > low {
            h[(k + 1) * n + (k - 1)] = T::ZERO;
            h[(k + 2) * n + (k - 1)] = T::ZERO;
        }
    }
    let col = high - 2;
    x = h[(high - 1) * n + col];
    y = h[high * n + col];
    let refl = reflector(x, y, T::ZERO, 2);
    apply_left(h, n, high - 1, refl, col, high);
    apply_right(h, n, high - 1, refl, low, high);
    h[high * n + col] = T::ZERO;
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
) {
    if refl.tau == T::ZERO {
        return;
    }
    for j in c0..=c1 {
        let mut dot = h[row * n + j];
        dot = dot + refl.v1 * h[(row + 1) * n + j];
        if refl.len == 3 {
            dot = dot + refl.v2 * h[(row + 2) * n + j];
        }
        let step = refl.tau * dot;
        h[row * n + j] = h[row * n + j] - step;
        h[(row + 1) * n + j] = h[(row + 1) * n + j] - refl.v1 * step;
        if refl.len == 3 {
            h[(row + 2) * n + j] = h[(row + 2) * n + j] - refl.v2 * step;
        }
    }
}

fn apply_right<T: Float>(
    h: &mut [T],
    n: usize,
    col: usize,
    refl: Reflector<T>,
    r0: usize,
    r1: usize,
) {
    if refl.tau == T::ZERO {
        return;
    }
    for i in r0..=r1 {
        let base = i * n + col;
        let mut dot = h[base];
        dot = dot + h[base + 1] * refl.v1;
        if refl.len == 3 {
            dot = dot + h[base + 2] * refl.v2;
        }
        let step = refl.tau * dot;
        h[base] = h[base] - step;
        h[base + 1] = h[base + 1] - refl.v1 * step;
        if refl.len == 3 {
            h[base + 2] = h[base + 2] - refl.v2 * step;
        }
    }
}

/// Roots of `lambda^2 - (a+d) lambda + (ad - bc) = 0`, real pair or a conjugate pair.
fn write_quadratic<T: Float>(h: &[T], n: usize, i: usize, re: &mut [T], im: &mut [T]) {
    let a = h[i * n + i];
    let b = h[i * n + (i + 1)];
    let c = h[(i + 1) * n + i];
    let d = h[(i + 1) * n + (i + 1)];
    let (r1, i1, r2, i2) = quadratic_roots(a, b, c, d);
    re[i] = r1;
    im[i] = i1;
    re[i + 1] = r2;
    im[i + 1] = i2;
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
fn sort_pairs<T: Float>(re: &mut [T], im: &mut [T]) {
    for i in 1..re.len() {
        let rr = re[i];
        let ii = im[i];
        let mut j = i;
        while j > 0 && (re[j - 1] > rr || (re[j - 1] == rr && im[j - 1] > ii)) {
            re[j] = re[j - 1];
            im[j] = im[j - 1];
            j -= 1;
        }
        re[j] = rr;
        im[j] = ii;
    }
}
