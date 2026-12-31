//! The best polynomial approximation of a function on an interval (the Remez method).
//!
//! `minimax` finds the polynomial of a given degree that makes the largest absolute error on
//! `[a, b]` as small as possible. `minimax_weighted` does the same for the weighted error
//! `w(t) (p(t) - f(t))` with a weight `w(t) > 0`; `w = 1 / |f|` gives the relative error.
//! Spec: `spec/remez.yaml`. Source: the article "Remez algorithm" of Wikipedia, read on
//! 2026-12-24 (`read: via`). The code is written from the equations in the text that asked for it.
//!
//! Method, for degree `n` and `m = n + 2` reference points `x_i` in `[-1, 1]` (the unit
//! coordinate of the interval):
//!
//! 1. The start points are the `n + 2` extreme points of `T_(n+1)`, `x_i = -cos(pi i / (n + 1))`.
//! 2. With the barycentric weights `W_i = 1 / prod_(j != i) (2 (x_i - x_j))`, the levelled error is
//!    `E = (sum W_i f_i) / (sum (-1)^i W_i / w_i)`. The polynomial `p` is the interpolant
//!    through the points `0..=n` with the values `f_i - (-1)^i E / w_i`.
//! 3. The extreme points of `w (p - f)` are the largest `|w (p - f)|` of each run of one sign on
//!    a grid of `16 (n + 2)` angles; each is refined by a golden section search.
//! 4. The exchange keeps `n + 2` points with alternating signs. At each overflow it drops the
//!    end point with the smaller error, so the global largest error stays.
//! 5. The loop stops when the largest error is at most `(1 + tol) |E|`, or when `|E|` is at the
//!    rounding level of `w f`.
//!
//! The work space holds `7 (n + 2) + 2` values: [`minimax_work_len`] gives the length.
//! Nothing is allocated. The degree is 0 to [`MAX_DEGREE`].

use crate::error::{Error, at, at_mut, check_finite, check_len, check_min_len};
use crate::float::Float;
use crate::interval::Interval;
use crate::points::point_second;
use crate::transform::values_to_coeffs;

/// The largest degree that `minimax` accepts: `50`.
pub const MAX_DEGREE: usize = 50;

/// Grid angles for each reference point.
const GRID_PER_POINT: usize = 16;
/// Steps of the golden section search of one extreme point.
const GOLDEN_STEPS: usize = 36;
/// `|E|` at most this many units of `eps max |w f|` is the rounding level.
const ROUNDING_UNITS: usize = 16;

/// Options of [`minimax`] and [`minimax_weighted`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MinimaxOptions<T: Float> {
    /// Stop when the largest error is at most `(1 + tol) |E|`. Finite and greater than 0.
    pub tol: T,
    /// The largest number of exchange steps, 1 or more.
    pub max_iter: usize,
}

impl<T: Float> Default for MinimaxOptions<T> {
    /// `tol = 1e-3` and `max_iter = 60`.
    fn default() -> Self {
        Self {
            tol: T::from_f64(1e-3),
            max_iter: 60,
        }
    }
}

/// Why the loop of [`minimax`] stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MinimaxStatus {
    /// The largest error is at most `(1 + tol) |E|`.
    Converged,
    /// `|E|` is at the rounding level of `w f`: a smaller error cannot be measured.
    RoundingLimit,
}

/// The result of [`minimax`] and [`minimax_weighted`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Minimax<T: Float> {
    /// `|E|`, the levelled (weighted) error of the last reference set. It is a lower bound of the
    /// best possible error.
    pub levelled_error: T,
    /// The largest measured `|w (p - f)|` on the grid. It is an upper bound of the best error.
    pub max_error: T,
    /// The number of solves of the reference system.
    pub iterations: usize,
    /// Why the loop stopped.
    pub status: MinimaxStatus,
}

/// The work length that [`minimax`] needs for `degree`.
///
/// # Usage
///
/// Use it to size the `work` slice. `degree` is 0 to [`MAX_DEGREE`]. The result is
/// `7 (degree + 2) + 2` values.
///
/// # Units and precision
///
/// Units: a count of values. f32 rule: no float is used.
///
/// # Errors
///
/// - [`Error::TooLarge`] (name `"degree"`): `degree > MAX_DEGREE`.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::remez::minimax_work_len;
/// assert_eq!(minimax_work_len(2).unwrap(), 30);
/// ```
///
/// # See also
///
/// - [`minimax`]: uses a work slice of this length
/// - [`minimax_weighted`]: the weighted form
///
/// # References
///
/// - Method: `docs/methods/remez.md#minimax_work_len`
pub fn minimax_work_len(degree: usize) -> Result<usize, Error> {
    check_degree(degree)?;
    Ok(7 * (degree + 2) + 2)
}

fn check_degree(degree: usize) -> Result<(), Error> {
    if degree > MAX_DEGREE {
        return Err(Error::TooLarge {
            name: "degree",
            value: degree,
            max: MAX_DEGREE,
        });
    }
    Ok(())
}

fn rd<T: Copy>(s: &[T], i: usize) -> Result<T, Error> {
    at("work", s, i)
}

fn wr<T>(s: &mut [T], i: usize, v: T) -> Result<(), Error> {
    *at_mut("work", s, i)? = v;
    Ok(())
}

fn alt<T: Float>(i: usize) -> T {
    if i % 2 == 0 { T::ONE } else { -T::ONE }
}

/// The point `k` of `g` grid angles, in rising order.
fn grid_x<T: Float>(k: usize, g: usize) -> T {
    if k == 0 {
        -T::ONE
    } else if k == g {
        T::ONE
    } else {
        -(T::PI * T::from_usize(k) / T::from_usize(g)).cos()
    }
}

struct Ctx<'a, T: Float, F, W> {
    iv: Interval<T>,
    n: usize,
    f: F,
    w: W,
    x: &'a mut [T],
    fv: &'a mut [T],
    wv: &'a mut [T],
    bw: &'a mut [T],
    y: &'a mut [T],
    cx: &'a mut [T],
    ce: &'a mut [T],
    max_seen: T,
}

impl<T: Float, F: FnMut(T) -> T, W: FnMut(T) -> T> Ctx<'_, T, F, W> {
    /// Evaluates `f` and `w` at the unit coordinate `x`.
    fn sample(&mut self, x: T) -> Result<(T, T), Error> {
        let t = self.iv.from_unit(x);
        let fx = (self.f)(t);
        check_finite("f", fx)?;
        let wx = (self.w)(t);
        if !(wx.is_finite() && wx > T::ZERO) {
            return Err(Error::InvalidInput {
                name: "w",
                reason: "must be finite and greater than 0",
            });
        }
        Ok((fx, wx))
    }

    fn sample_nodes(&mut self) -> Result<(), Error> {
        for i in 0..self.n + 2 {
            let (fx, wx) = self.sample(rd(self.x, i)?)?;
            wr(self.fv, i, fx)?;
            wr(self.wv, i, wx)?;
        }
        Ok(())
    }

    /// Solves the reference system. Returns `E`.
    fn solve(&mut self) -> Result<T, Error> {
        let m = self.n + 2;
        for i in 0..m {
            let xi = rd(self.x, i)?;
            let mut prod = T::ONE;
            for j in 0..m {
                if j != i {
                    prod = prod * (T::TWO * (xi - rd(self.x, j)?));
                }
            }
            wr(self.bw, i, T::ONE / prod)?;
        }
        let (mut num, mut den) = (T::ZERO, T::ZERO);
        for i in 0..m {
            let b = rd(self.bw, i)?;
            num = num + b * rd(self.fv, i)?;
            den = den + alt::<T>(i) * b / rd(self.wv, i)?;
        }
        let e = num / den;
        if !e.is_finite() {
            return Err(Error::NoConvergence {
                reason: "the reference system is singular",
            });
        }
        for i in 0..=self.n {
            let v = rd(self.fv, i)? - alt::<T>(i) * e / rd(self.wv, i)?;
            wr(self.y, i, v)?;
        }
        Ok(e)
    }

    /// The interpolant `p` at the unit coordinate `x`.
    fn p_at(&self, x: T) -> Result<T, Error> {
        let last = rd(self.x, self.n + 1)?;
        let (mut num, mut den) = (T::ZERO, T::ZERO);
        for i in 0..=self.n {
            let xi = rd(self.x, i)?;
            let d = x - xi;
            if d == T::ZERO {
                return rd(self.y, i);
            }
            let v = rd(self.bw, i)? * T::TWO * (xi - last);
            let term = v / d;
            num = num + term * rd(self.y, i)?;
            den = den + term;
        }
        Ok(num / den)
    }

    /// The weighted error `w (p - f)` at the unit coordinate `x`.
    fn error_at(&mut self, x: T) -> Result<T, Error> {
        let (fx, wx) = self.sample(x)?;
        Ok(wx * (self.p_at(x)? - fx))
    }

    /// The largest `s e` on `[lo, hi]` by a golden section search; returns `(x, e)`.
    fn refine(&mut self, lo: T, hi: T, s: T) -> Result<(T, T), Error> {
        let r = T::from_f64(0.618_033_988_749_894_9);
        let (mut lo, mut hi) = (lo, hi);
        let mut c = hi - r * (hi - lo);
        let mut d = lo + r * (hi - lo);
        let mut ec = self.error_at(c)?;
        let mut ed = self.error_at(d)?;
        for _ in 0..GOLDEN_STEPS {
            if s * ec > s * ed {
                hi = d;
                d = c;
                ed = ec;
                c = hi - r * (hi - lo);
                ec = self.error_at(c)?;
            } else {
                lo = c;
                c = d;
                ec = ed;
                d = lo + r * (hi - lo);
                ed = self.error_at(d)?;
            }
        }
        Ok(if s * ec > s * ed { (c, ec) } else { (d, ed) })
    }

    /// Adds a candidate extreme point; keeps at most `n + 2` with alternating signs.
    fn push(&mut self, count: &mut usize, x: T, e: T) -> Result<(), Error> {
        let m = self.n + 2;
        if e.abs() > self.max_seen {
            self.max_seen = e.abs();
        }
        if *count > 0 {
            let last = rd(self.ce, *count - 1)?;
            if last.is_sign_negative() == e.is_sign_negative() {
                if e.abs() > last.abs() {
                    wr(self.cx, *count - 1, x)?;
                    wr(self.ce, *count - 1, e)?;
                }
                return Ok(());
            }
        }
        wr(self.cx, *count, x)?;
        wr(self.ce, *count, e)?;
        *count += 1;
        if *count > m {
            if rd(self.ce, 0)?.abs() < rd(self.ce, m)?.abs() {
                for i in 0..m {
                    wr(self.cx, i, rd(self.cx, i + 1)?)?;
                    wr(self.ce, i, rd(self.ce, i + 1)?)?;
                }
            }
            *count = m;
        }
        Ok(())
    }

    fn finish_run(&mut self, count: &mut usize, k: usize, g: usize, e: T) -> Result<(), Error> {
        let x = grid_x::<T>(k, g);
        if k == 0 || k == g {
            return self.push(count, x, e);
        }
        let s = if e.is_sign_negative() {
            -T::ONE
        } else {
            T::ONE
        };
        let (xr, er) = self.refine(grid_x(k - 1, g), grid_x(k + 1, g), s)?;
        if er.is_sign_negative() == e.is_sign_negative() && er.abs() > e.abs() {
            self.push(count, xr, er)
        } else {
            self.push(count, x, e)
        }
    }

    /// Writes the Chebyshev coefficients of `p` into `coeffs` (length `n + 1`).
    fn write_coeffs(&mut self, coeffs: &mut [T]) -> Result<(), Error> {
        let degree = self.n;
        for j in 0..=degree {
            let v = self.p_at(point_second(j, degree + 1))?;
            wr(self.ce, j, v)?;
        }
        let vals = self.ce.get(..=degree).ok_or(Error::SliceTooShort {
            name: "work",
            needed: degree + 1,
            found: 0,
        })?;
        values_to_coeffs(vals, coeffs)?;
        Ok(())
    }

    /// Finds the extreme points of the weighted error. Returns their number.
    fn search(&mut self) -> Result<usize, Error> {
        let g = GRID_PER_POINT * (self.n + 2);
        let mut count = 0;
        self.max_seen = T::ZERO;
        let mut best: Option<(usize, T)> = None;
        for k in 0..=g {
            let e = self.error_at(grid_x(k, g))?;
            best = match best {
                Some((bk, be)) if be.is_sign_negative() == e.is_sign_negative() => {
                    if e.abs() > be.abs() {
                        Some((k, e))
                    } else {
                        Some((bk, be))
                    }
                }
                Some((bk, be)) => {
                    self.finish_run(&mut count, bk, g, be)?;
                    Some((k, e))
                }
                None => Some((k, e)),
            };
        }
        if let Some((bk, be)) = best {
            self.finish_run(&mut count, bk, g, be)?;
        }
        Ok(count)
    }
}

fn check_options<T: Float>(options: MinimaxOptions<T>) -> Result<(), Error> {
    check_finite("tol", options.tol)?;
    if options.tol <= T::ZERO {
        return Err(Error::InvalidInput {
            name: "tol",
            reason: "must be greater than 0",
        });
    }
    if options.max_iter == 0 {
        return Err(Error::InvalidInput {
            name: "max_iter",
            reason: "must be 1 or more",
        });
    }
    Ok(())
}

fn run<T: Float, F: FnMut(T) -> T, W: FnMut(T) -> T>(
    (f, w): (F, W),
    iv: Interval<T>,
    degree: usize,
    options: MinimaxOptions<T>,
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<Minimax<T>, Error> {
    check_options(options)?;
    check_len("coeffs", coeffs.len(), degree + 1)?;
    let need = minimax_work_len(degree)?;
    check_min_len("work", work.len(), need)?;
    let m = degree + 2;
    let (x, rest) = work.split_at_mut(m);
    let (fv, rest) = rest.split_at_mut(m);
    let (wv, rest) = rest.split_at_mut(m);
    let (bw, rest) = rest.split_at_mut(m);
    let (y, rest) = rest.split_at_mut(m);
    let (cx, rest) = rest.split_at_mut(m + 1);
    let (ce, _) = rest.split_at_mut(m + 1);
    let mut ctx = Ctx {
        iv,
        n: degree,
        f,
        w,
        x,
        fv,
        wv,
        bw,
        y,
        cx,
        ce,
        max_seen: T::ZERO,
    };
    for i in 0..m {
        let xi = if i == 0 {
            -T::ONE
        } else if i == m - 1 {
            T::ONE
        } else {
            -(T::PI * T::from_usize(i) / T::from_usize(m - 1)).cos()
        };
        wr(ctx.x, i, xi)?;
    }
    for iteration in 1..=options.max_iter {
        ctx.sample_nodes()?;
        let e = ctx.solve()?.abs();
        let found = ctx.search()?;
        let mut scale = T::ZERO;
        for i in 0..m {
            scale = scale.max((rd(ctx.wv, i)? * rd(ctx.fv, i)?).abs());
        }
        let level = T::from_usize(ROUNDING_UNITS) * T::EPSILON * scale;
        let max_error = ctx.max_seen.max(e);
        let status = if found == m && max_error <= (T::ONE + options.tol) * e + level {
            Some(MinimaxStatus::Converged)
        } else if max_error <= T::from_usize(4) * level {
            Some(MinimaxStatus::RoundingLimit)
        } else {
            None
        };
        if let Some(status) = status {
            ctx.write_coeffs(coeffs)?;
            return Ok(Minimax {
                levelled_error: e,
                max_error,
                iterations: iteration,
                status,
            });
        }
        if found < m {
            return Err(Error::NoConvergence {
                reason: "fewer than degree + 2 alternating extreme points found",
            });
        }
        for i in 0..m {
            wr(ctx.x, i, rd(ctx.cx, i)?)?;
        }
    }
    Err(Error::NoConvergence {
        reason: "iteration limit reached",
    })
}

/// Finds the best polynomial of a given degree for a function. Use it when you want the smallest
/// possible largest error.
///
/// Writes the Chebyshev coefficients of the minimax polynomial of `f` on `[a, b]` into `coeffs`
/// (the convention of the crate: `p(t) = sum c_k T_k(x)`, `x = (t - mid) / half`).
///
/// # Usage
///
/// `f` must be continuous on `[a, b]`. `degree` is 0 to [`MAX_DEGREE`]; `coeffs.len()` is
/// `degree + 1`; `work.len() >= minimax_work_len(degree)`. `a` and `b` are in the units of `t`,
/// `a < b`. The units of `levelled_error` and `max_error` are the units of `f`.
/// Common mistake: use a function with a jump; the method then does not converge.
///
/// # Units and precision
///
/// Units: see the module doc and the arguments above. The result `max_error` is at most
/// `(1 + tol) levelled_error`, and `levelled_error` is at most the best error. The best error is
/// therefore known to a relative width `tol`. The coefficients are those of the last
/// reference set; they differ from the exact minimax coefficients by an amount that is of the
/// order of `tol` times `levelled_error`.
/// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the
/// result has `f32` rounding error; the status `RoundingLimit` marks the limit.
///
/// # Errors
///
/// Checks in this order: [`Error::TooLarge`] (name `"degree"`); [`Error::InvalidInput`] for `a`
/// and `b`, `tol` and `max_iter`; [`Error::LengthMismatch`] (name `"coeffs"`);
/// [`Error::SliceTooShort`] (name `"work"`). Then [`Error::InvalidInput`] (name `"f"`) for a value
/// of `f` that is not finite, and [`Error::NoConvergence`] when the exchange fails or
/// `max_iter` is reached. An error leaves `coeffs` unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::remez::{MinimaxOptions, minimax, minimax_work_len};
/// // The best quadratic for |x| on [-1, 1] has the error 1/8.
/// let mut c = [0.0_f64; 3];
/// let mut work = vec![0.0; minimax_work_len(2).unwrap()];
/// let r = minimax(|x: f64| x.abs(), -1.0, 1.0, 2, MinimaxOptions::default(), &mut c, &mut work)
///     .unwrap();
/// assert!((r.levelled_error - 0.125).abs() < 1e-3);
/// ```
///
/// # How it fits
///
/// [`from_fn`](fn@crate::from_fn) gives a near-best series with less work; this routine gives
/// the best one. Use [`minimax_weighted`] for a relative error. Method:
/// [Remez algorithm](https://en.wikipedia.org/wiki/Remez_algorithm).
/// There is no `_u` form: the result is not a smooth function of the input values (the
/// reference points change), so a first-order rule has no use. There is no `_f32` form: the
/// routine is generic over `f32` and `f64`.
///
/// # See also
///
/// - [`minimax_weighted`]: with a weight
/// - [`minimax_work_len`]: the work length
/// - [`from_fn`](fn@crate::from_fn): the near-best series
///
/// # References
///
/// - Method: `docs/methods/remez.md#minimax`
pub fn minimax<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    degree: usize,
    options: MinimaxOptions<T>,
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<Minimax<T>, Error> {
    check_degree(degree)?;
    let iv = Interval::new(a, b)?;
    run((f, |_| T::ONE), iv, degree, options, coeffs, work)
}

/// Finds the best polynomial for a weighted error. Use it for a relative error, with `w = 1 / |f|`.
///
/// Makes the largest `|w(t) (p(t) - f(t))|` on `[a, b]` as small as possible.
///
/// # Usage
///
/// As [`minimax`], on `interval`, with the weight `w(t)`, which must be finite and greater than 0 at every
/// `t` that the routine tries. `w = 1 / |f|` gives the relative error when `f` has no root on
/// `[a, b]`. The units of the errors are the units of `w f`.
///
/// # Units and precision
///
/// As [`minimax`], for the weighted error.
///
/// # Errors
///
/// As [`minimax`]. [`Error::InvalidInput`] (name `"w"`) is returned for a weight that is
/// not finite or not greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_cheb::remez::{MinimaxOptions, minimax_weighted, minimax_work_len};
/// // The relative error of the best line for exp on [0, 1].
/// let mut c = [0.0_f64; 2];
/// let mut work = vec![0.0; minimax_work_len(1).unwrap()];
/// let iv = ricemath_cheb::Interval::new(0.0, 1.0).unwrap();
/// let r = minimax_weighted(|x: f64| x.exp(), |x: f64| (-x).exp(), iv, 1,
///     MinimaxOptions::default(), &mut c, &mut work).unwrap();
/// assert!((r.levelled_error - 0.0616).abs() < 1e-3);
/// ```
///
/// # How it fits
///
/// [`minimax`] is this routine with `w = 1`. There is no `_u` or `_f32` form, for the reasons
/// that [`minimax`] gives.
///
/// # See also
///
/// - [`minimax`]: the plain form
/// - [`minimax_work_len`]: the work length
///
/// # References
///
/// - Same method as `minimax`.
pub fn minimax_weighted<T: Float, F: FnMut(T) -> T, W: FnMut(T) -> T>(
    f: F,
    w: W,
    interval: Interval<T>,
    degree: usize,
    options: MinimaxOptions<T>,
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<Minimax<T>, Error> {
    check_degree(degree)?;
    run((f, w), interval, degree, options, coeffs, work)
}

#[rustfmt::skip]
#[path = "generated/remez.rs"]
mod forms;
pub use forms::*;
