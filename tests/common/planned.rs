//! Replay helpers of the routines that the rows write. Each helper names its fixture file, its
//! checks and the errors that it probes. The tolerance rules are in the fixture headers.
//!
//! - [`replay_weights`]: `points.tsv` column `w`, `|y - w| <= k * eps`; route P: the sign of
//!   `w_j` is `(-1)^j`, second kind `|w_0| = |w_{n-1}| = 1/2` (`n >= 2`).
//! - [`replay_barycentric`]: `interp.tsv`, `|y - o| <= k * eps * lam`; route P: at each point
//!   `x_j` of the kind (from the seed points routines) the result is `values[j]` exactly.
//! - [`replay_from_fn`]: `coeffs.tsv` (second kind), the function sampled by the routine:
//!   `|y_k - c_k| <= k_f * eps * (vscale + dscale) * sqrt(n)`.
//! - [`replay_adaptive`]: `adaptive.tsv`: the length `L` in `[l_lo, l_hi]`, the entries after
//!   `L` are 0, the number of calls of `f` is at least `n_final` and at most the sum of the
//!   sizes up to `n_final`, and `|S(t) - f(t)| <= bound` at the check points (`S` evaluated by
//!   the seed routine `eval_series_on`); error rows.
//! - [`replay_derivative`], [`replay_integral`], [`replay_definite`]: `calculus.tsv`,
//!   `|y_i - o_i| <= k * unit`.
//! - [`replay_add`], [`replay_multiply`]: `algebra.tsv`, `|y_i - o_i| <= k * unit`.
//! - [`replay_eigen`]: `eigen.tsv`: sorted output; each oracle eigenvalue matched to the nearest
//!   unused computed one, `|y - lambda_i| <= k * unit_i`.
//! - [`replay_roots`]: `roots.tsv`: the count exactly, rising order, `|y_i - r_i| <= k *
//!   unit_i`; error rows.

use ricemath_cheb::{
    Error, Float, Interval, MAX_LEN, MAX_ORDER, chebyshev_points_first, chebyshev_points_second,
    eval_series_on,
};

use super::seed::{coeff_rows, compare_list, point_sets};
use super::{
    Table, eps, expect_error, fail, field, finish, func, interval, list, list_t, nan, num,
    parse_usize, within,
};

/// Replays the weights of every set of `kind` through `f(out)` (`barycentric_weights_first` or
/// `barycentric_weights_second`); errors: empty (`EmptySlice` "out"), too long (`TooLarge`
/// "out"). Returns the sets.
pub(crate) fn replay_weights<T: Float, F: Fn(&mut [T]) -> Result<(), Error>>(
    kind: &str,
    f: F,
) -> usize {
    let (file, sets) = point_sets::<T>(kind);
    let e = eps::<T>();
    let mut fails = Vec::new();
    for s in &sets {
        let at = format!("{file} {kind} weights n={}", s.n);
        let mut y = vec![T::ZERO; s.n];
        if let Err(err) = f(&mut y) {
            fails.push(format!("{at}: error {err:?}"));
            continue;
        }
        for (j, (yj, &wj)) in y.iter().zip(&s.w).enumerate() {
            let v = yj.to_f64();
            if !within((v - wj).abs(), s.k * e) {
                fails.push(format!("{at} j={j}: {v} vs {wj}"));
            }
            if (v < 0.0) != (j % 2 == 1) {
                fails.push(format!("{at} j={j}: wrong sign"));
            }
        }
        if kind == "second"
            && s.n > 1
            && (y.first().map(|v| v.abs().to_f64().to_bits()) != Some(0.5_f64.to_bits())
                || y.last().map(|v| v.abs().to_f64().to_bits()) != Some(0.5_f64.to_bits()))
        {
            fails.push(format!("{at}: end weights are not 1/2"));
        }
    }
    expect_error(&file, f(&mut []), "out", &mut fails);
    expect_error(&file, f(&mut [T::ZERO; MAX_LEN + 1]), "out", &mut fails);
    finish(&file, &fails);
    sets.len()
}

/// Replays every row of `kind` of `interp.tsv` through `f(values, x)` (`barycentric_eval` for
/// `second`, `barycentric_eval_first` for `first`), and route P at the points; errors: empty
/// values (`EmptySlice` "values"), a NaN value (`InvalidInput` "values"), a NaN `x`
/// (`InvalidInput` "x"), too long (`TooLarge` "values"). Returns the rows.
pub(crate) fn replay_barycentric<T: Float, F: Fn(&[T], T) -> Result<T, Error>>(
    kind: &str,
    f: F,
) -> usize {
    let t = Table::read::<T>("interp");
    let ix = t.index();
    let e = eps::<T>();
    let mut fails = Vec::new();
    let mut count = 0;
    let mut last = String::new();
    for r in t.rows.iter().filter(|r| field(r, &ix, "kind") == kind) {
        count += 1;
        let v: Vec<T> = list_t(field(r, &ix, "values"));
        let x = T::from_f64(num(field(r, &ix, "x")));
        let (o, lam, k) = (
            num(field(r, &ix, "o")),
            num(field(r, &ix, "lam")),
            num(field(r, &ix, "k")),
        );
        let fname = field(r, &ix, "function");
        let at = format!("{} {kind} {fname} n={} x={x}", t.name, v.len());
        match f(&v, x) {
            Ok(y) if within((y.to_f64() - o).abs(), k * e * lam) => {}
            other => fails.push(format!("{at}: {other:?} vs {o}")),
        }
        let key = format!("{fname} {}", v.len());
        if key != last {
            last = key;
            let mut xs = vec![T::ZERO; v.len()];
            let pts_res = if kind == "second" {
                chebyshev_points_second(&mut xs)
            } else {
                chebyshev_points_first(&mut xs)
            };
            if let Err(err) = pts_res {
                fail(&format!("{at}: points error {err:?}"));
            }
            for (j, (&xj, &vj)) in xs.iter().zip(&v).enumerate() {
                if f(&v, xj) != Ok(vj) {
                    fails.push(format!(
                        "{at}: at the point {j} the result is not values[{j}]"
                    ));
                }
            }
        }
    }
    let one = T::ONE;
    expect_error(&t.name, f(&[], T::ZERO), "values", &mut fails);
    expect_error(
        &t.name,
        f(&[one, nan::<T>()], T::ZERO),
        "values",
        &mut fails,
    );
    expect_error(&t.name, f(&[one, one], nan::<T>()), "x", &mut fails);
    expect_error(
        &t.name,
        f(&[one; MAX_LEN + 1], T::ZERO),
        "values",
        &mut fails,
    );
    finish(&t.name, &fails);
    count
}

/// Replays the second-kind rows of `coeffs.tsv` through `g(function name, interval, coeffs,
/// work)` (a closure that calls `from_fn` with `common::func::<T>(name)`); `coeffs` and `work`
/// have length `n`. Errors: empty coeffs (`EmptySlice` "coeffs"), too long (`TooLarge`
/// "coeffs"), `work` shorter than `coeffs` (`SliceTooShort` "work"), a function value NaN
/// (`InvalidInput` "f", name `"nan"`). Returns the rows.
pub(crate) fn replay_from_fn<
    T: Float,
    G: Fn(&str, Interval<T>, &mut [T], &mut [T]) -> Result<(), Error>,
>(
    g: G,
) -> usize {
    let (file, rows) = coeff_rows::<T>("second");
    let e = eps::<T>();
    let mut fails = Vec::new();
    let mut replayed = 0_usize;
    for r in rows.iter().inspect(|_| replayed += 1) {
        let mut c = vec![T::ZERO; r.n];
        let mut w = vec![T::ZERO; r.n];
        match g(&r.function, r.interval::<T>(), &mut c, &mut w) {
            Ok(()) => {
                let bound =
                    r.k_f * e * (r.vscale + r.dscale) * <f64 as Float>::from_usize(r.n).sqrt();
                compare_list(&r.label(), &c, &r.coeffs, bound, &mut fails);
            }
            Err(err) => fails.push(format!("{}: error {err:?}", r.label())),
        }
    }
    let iv = Interval::<T>::unit();
    let z = T::ZERO;
    expect_error(&file, g("exp", iv, &mut [], &mut []), "coeffs", &mut fails);
    let mut big = vec![z; MAX_LEN + 1];
    let mut bigw = vec![z; MAX_LEN + 1];
    expect_error(
        &file,
        g("exp", iv, &mut big, &mut bigw),
        "coeffs",
        &mut fails,
    );
    expect_error(
        &file,
        g("exp", iv, &mut [z; 4], &mut [z; 3]),
        "work",
        &mut fails,
    );
    expect_error(
        &file,
        g("nan", iv, &mut [z; 4], &mut [z; 4]),
        "f",
        &mut fails,
    );
    finish(&file, &fails);
    replayed
}

/// The sizes of the adaptive rule up to `cap`: 17, 33, 65, ... `<= min(cap, MAX_LEN)`.
pub(crate) fn adaptive_sizes(cap: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut n = 17;
    while n <= cap.min(MAX_LEN) {
        out.push(n);
        n = 2 * n - 1;
    }
    out
}

/// A closure type for [`replay_adaptive`]: `g(f, interval, tol, coeffs, work)` calls
/// `from_fn_adaptive(f, interval, tol, coeffs, work)`.
pub(crate) type AdaptiveCall<'a, T> =
    &'a dyn Fn(&mut dyn FnMut(T) -> T, Interval<T>, T, &mut [T], &mut [T]) -> Result<usize, Error>;

/// Replays every row of `adaptive.tsv` through `g` with the checks of the module doc. A row
/// with error `NoConvergence` must give `Error::NoConvergence`; a row with an input name
/// (`tol`, `coeffs`, `work`) must give an error that names it (column `cap` is `c/w`: the
/// lengths of `coeffs` and `work`). Returns the rows.
pub(crate) fn replay_adaptive<T: Float>(g: AdaptiveCall<'_, T>) -> usize {
    let t = Table::read::<T>("adaptive");
    let ix = t.index();
    let mut fails = Vec::new();
    let mut replayed = 0_usize;
    for r in t.rows.iter().inspect(|_| replayed += 1) {
        let name = field(r, &ix, "function");
        let (a, b) = (num(field(r, &ix, "a")), num(field(r, &ix, "b")));
        let iv = interval(a, b);
        let tol_str = field(r, &ix, "tol");
        let tol = T::from_f64(num(tol_str));
        let cap = field(r, &ix, "cap");
        let (nc, nw) = match cap.split_once('/') {
            Some((c, w)) => (parse_usize(c), parse_usize(w)),
            None => (parse_usize(cap), parse_usize(cap)),
        };
        let at = format!("{} {name} [{a}, {b}] tol={tol_str} cap={cap}", t.name);
        let f = func::<T>(name);
        let mut calls = 0_usize;
        let mut counted = |x: T| {
            calls += 1;
            f(x)
        };
        let mut c = vec![T::ZERO; nc];
        let mut w = vec![T::ZERO; nw];
        let res = g(&mut counted, iv, tol, &mut c, &mut w);
        let err = field(r, &ix, "error");
        if err == "NoConvergence" {
            if !matches!(res, Err(Error::NoConvergence { .. })) {
                fails.push(format!("{at}: expected NoConvergence, got {res:?}"));
            }
            continue;
        }
        if err != "-" {
            expect_error(&at, res, err, &mut fails);
            continue;
        }
        check_adaptive_row::<T>(&t, r, res, iv, &c, (nc, calls), &at, &mut fails);
    }
    finish(&t.name, &fails);
    replayed
}

fn check_adaptive_row<T: Float>(
    t: &Table,
    r: &[String],
    res: Result<usize, Error>,
    iv: Interval<T>,
    c: &[T],
    capacity_and_calls: (usize, usize),
    at: &str,
    fails: &mut Vec<String>,
) {
    let (nc, calls) = capacity_and_calls;
    let ix = t.index();
    let n_final = parse_usize(field(r, &ix, "n_final"));
    let (lo, hi) = (
        parse_usize(field(r, &ix, "l_lo")),
        parse_usize(field(r, &ix, "l_hi")),
    );
    let len = match res {
        Ok(len) => len,
        Err(e) => {
            fails.push(format!("{at}: error {e:?}"));
            return;
        }
    };
    if len < lo || len > hi {
        fails.push(format!("{at}: length {len} not in [{lo}, {hi}]"));
        return;
    }
    if c.get(len..)
        .is_none_or(|tail| tail.iter().any(|v| *v != T::ZERO))
    {
        fails.push(format!("{at}: entries after the length are not 0"));
    }
    let most: usize = adaptive_sizes(nc)
        .into_iter()
        .filter(|&s| s <= n_final)
        .sum();
    if calls < n_final || calls > most {
        fails.push(format!(
            "{at}: {calls} calls of f, expected {n_final} to {most}"
        ));
    }
    let bound = num(field(r, &ix, "bound"));
    let prefix = c.get(..len).unwrap_or_else(|| {
        fail(&format!(
            "{at}: length {len} exceeds coeffs len {}",
            c.len()
        ))
    });
    for (tp, ft) in list(field(r, &ix, "ts"))
        .into_iter()
        .zip(list(field(r, &ix, "fts")))
    {
        match eval_series_on(iv, prefix, T::from_f64(tp)) {
            Ok(y) if within((y.to_f64() - ft).abs(), bound) => {}
            other => fails.push(format!(
                "{at} t={tp}: {other:?} vs {ft} (bound {bound:.3e})"
            )),
        }
    }
}

/// One row of `calculus.tsv` or `algebra.tsv` (the fields as text).
fn rows_of<T: Float>(
    base: &str,
    op: &str,
) -> (
    String,
    Vec<Vec<String>>,
    std::collections::HashMap<String, usize>,
) {
    let t = Table::read::<T>(base);
    let ix = t.index();
    let rows = t
        .rows
        .iter()
        .filter(|r| field(r, &ix, "op") == op)
        .cloned()
        .collect();
    (t.name, rows, ix)
}

/// Replays the `op` rows of `calculus.tsv` through `f(interval, coeffs, out)` with `out` of
/// length `out_len(n)`; errors: empty coeffs (`EmptySlice` "coeffs"), a NaN coefficient
/// (`InvalidInput` "coeffs"), a wrong `out` length (`LengthMismatch` "out").
fn replay_calc<T: Float, F: Fn(Interval<T>, &[T], &mut [T]) -> Result<(), Error>>(
    op: &str,
    out_len: fn(usize) -> usize,
    f: F,
) -> usize {
    let (file, rows, ix) = rows_of::<T>("calculus", op);
    let mut fails = Vec::new();
    let mut replayed = 0_usize;
    for r in rows.iter().inspect(|_| replayed += 1) {
        let (a_str, b_str) = (field(r, &ix, "a"), field(r, &ix, "b"));
        let iv = interval(num(a_str), num(b_str));
        let c: Vec<T> = list_t(field(r, &ix, "coeffs"));
        let mut y = vec![T::ZERO; out_len(c.len())];
        let at = format!("{file} {op} {} [{a_str}, {b_str}]", field(r, &ix, "set"));
        match f(iv, &c, &mut y) {
            Ok(()) => {
                let bound = num(field(r, &ix, "k")) * num(field(r, &ix, "unit"));
                compare_list(&at, &y, &list(field(r, &ix, "o")), bound, &mut fails);
            }
            Err(e) => fails.push(format!("{at}: error {e:?}")),
        }
    }
    let iv = Interval::<T>::unit();
    let one = T::ONE;
    expect_error(&file, f(iv, &[], &mut [T::ZERO; 1]), "coeffs", &mut fails);
    let mut out = vec![T::ZERO; out_len(2)];
    expect_error(
        &file,
        f(iv, &[one, nan::<T>()], &mut out),
        "coeffs",
        &mut fails,
    );
    let mut out = vec![T::ZERO; out_len(3) + 1];
    expect_error(&file, f(iv, &[one, one, one], &mut out), "out", &mut fails);
    finish(&file, &fails);
    replayed
}

/// `derivative` rows: `out` has the length of `coeffs`. Returns the rows.
pub(crate) fn replay_derivative<
    T: Float,
    F: Fn(Interval<T>, &[T], &mut [T]) -> Result<(), Error>,
>(
    f: F,
) -> usize {
    replay_calc("derivative", |n| n, f)
}

/// `integral` rows: `out` has the length of `coeffs` plus 1. Returns the rows.
pub(crate) fn replay_integral<T: Float, F: Fn(Interval<T>, &[T], &mut [T]) -> Result<(), Error>>(
    f: F,
) -> usize {
    replay_calc("integral", |n| n + 1, f)
}

/// `definite_integral` rows through `f(interval, coeffs)`; errors: empty coeffs
/// (`EmptySlice` "coeffs"), a NaN coefficient (`InvalidInput` "coeffs"). Returns the rows.
pub(crate) fn replay_definite<T: Float, F: Fn(Interval<T>, &[T]) -> Result<T, Error>>(
    f: F,
) -> usize {
    let (file, rows, ix) = rows_of::<T>("calculus", "definite_integral");
    let mut fails = Vec::new();
    let mut replayed = 0_usize;
    for r in rows.iter().inspect(|_| replayed += 1) {
        let (a_str, b_str) = (field(r, &ix, "a"), field(r, &ix, "b"));
        let iv = interval(num(a_str), num(b_str));
        let c: Vec<T> = list_t(field(r, &ix, "coeffs"));
        let o = list(field(r, &ix, "o"))
            .first()
            .copied()
            .unwrap_or_else(|| fail(&format!("{file}: empty o")));
        let bound = num(field(r, &ix, "k")) * num(field(r, &ix, "unit"));
        match f(iv, &c) {
            Ok(y) if within((y.to_f64() - o).abs(), bound) => {}
            other => fails.push(format!(
                "{file} {} [{a_str}, {b_str}]: {other:?} vs {o}",
                field(r, &ix, "set")
            )),
        }
    }
    let iv = Interval::<T>::unit();
    expect_error(&file, f(iv, &[]), "coeffs", &mut fails);
    expect_error(&file, f(iv, &[T::ONE, nan::<T>()]), "coeffs", &mut fails);
    finish(&file, &fails);
    replayed
}

fn replay_alg<T: Float, F: Fn(&[T], &[T], &mut [T]) -> Result<(), Error>>(
    op: &str,
    f: &F,
) -> (String, usize, Vec<String>) {
    let (file, rows, ix) = rows_of::<T>("algebra", op);
    let mut fails = Vec::new();
    let mut replayed = 0_usize;
    for r in rows.iter().inspect(|_| replayed += 1) {
        let a: Vec<T> = list_t(field(r, &ix, "a"));
        let b: Vec<T> = list_t(field(r, &ix, "b"));
        let mut y = vec![T::ZERO; parse_usize(field(r, &ix, "out_len"))];
        let at = format!("{file} {op} {} out_len={}", field(r, &ix, "set"), y.len());
        match f(&a, &b, &mut y) {
            Ok(()) => {
                let bound = num(field(r, &ix, "k")) * num(field(r, &ix, "unit"));
                compare_list(&at, &y, &list(field(r, &ix, "o")), bound, &mut fails);
            }
            Err(e) => fails.push(format!("{at}: error {e:?}")),
        }
    }
    let one = T::ONE;
    expect_error(&file, f(&[], &[one], &mut [T::ZERO; 1]), "a", &mut fails);
    expect_error(&file, f(&[one], &[], &mut [T::ZERO; 1]), "b", &mut fails);
    expect_error(
        &file,
        f(&[nan::<T>()], &[one], &mut [T::ZERO; 1]),
        "a",
        &mut fails,
    );
    expect_error(
        &file,
        f(&[one], &[one, nan::<T>()], &mut [T::ZERO; 2]),
        "b",
        &mut fails,
    );
    (file, replayed, fails)
}

/// `add` rows of `algebra.tsv` through `f(a, b, out)`; errors: empty or NaN `a`, `b`
/// (`EmptySlice` / `InvalidInput` "a", "b"), `out.len() != max(a.len(), b.len())`
/// (`LengthMismatch` "out"). Returns the rows.
pub(crate) fn replay_add<T: Float, F: Fn(&[T], &[T], &mut [T]) -> Result<(), Error>>(
    f: F,
) -> usize {
    let (file, n, mut fails) = replay_alg("add", &f);
    let one = T::ONE;
    expect_error(
        &file,
        f(&[one, one], &[one], &mut [T::ZERO; 1]),
        "out",
        &mut fails,
    );
    finish(&file, &fails);
    n
}

/// `multiply` rows of `algebra.tsv` through `f(a, b, out)`; errors as [`replay_add`] for `a`,
/// `b`, and an empty `out` (`EmptySlice` "out"), too long (`TooLarge` "out"). Returns the rows.
pub(crate) fn replay_multiply<T: Float, F: Fn(&[T], &[T], &mut [T]) -> Result<(), Error>>(
    f: F,
) -> usize {
    let (file, n, mut fails) = replay_alg("multiply", &f);
    let one = T::ONE;
    expect_error(&file, f(&[one], &[one], &mut []), "out", &mut fails);
    expect_error(
        &file,
        f(&[one], &[one], &mut [T::ZERO; MAX_LEN + 1]),
        "out",
        &mut fails,
    );
    finish(&file, &fails);
    n
}

/// Replays every matrix of `eigen.tsv` through `f(h, n, re, im)` (`hessenberg_eigenvalues`)
/// with the checks of the module doc; errors: `n = 0` (`EmptySlice` "h"), `n > MAX_ORDER`
/// (`TooLarge` "n"), `h.len() != n * n` (`LengthMismatch` "h"), `re.len() != n` (`LengthMismatch`
/// "re"), `im.len() != n` (`LengthMismatch` "im"), a NaN entry (`InvalidInput` "h"). Returns
/// the matrices.
pub(crate) fn replay_eigen<
    T: Float,
    F: Fn(&mut [T], usize, &mut [T], &mut [T]) -> Result<(), Error>,
>(
    f: F,
) -> usize {
    let t = Table::read::<T>("eigen");
    let ix = t.index();
    let mut fails = Vec::new();
    let mut replayed = 0_usize;
    for r in t.rows.iter().inspect(|_| replayed += 1) {
        let n = parse_usize(field(r, &ix, "n"));
        let mut h: Vec<T> = list_t(field(r, &ix, "h"));
        let (ore, oim, units) = (
            list(field(r, &ix, "re")),
            list(field(r, &ix, "im")),
            list(field(r, &ix, "units")),
        );
        let k = num(field(r, &ix, "k"));
        let mut re = vec![T::ZERO; n];
        let mut im = vec![T::ZERO; n];
        let at = format!("{} {} n={n}", t.name, field(r, &ix, "matrix"));
        if let Err(e) = f(&mut h, n, &mut re, &mut im) {
            fails.push(format!("{at}: error {e:?}"));
            continue;
        }
        let got: Vec<(f64, f64)> = re
            .iter()
            .zip(&im)
            .map(|(a, b)| (a.to_f64(), b.to_f64()))
            .collect();
        for (i, pair) in got.windows(2).enumerate() {
            let [prev, curr] = pair else { continue };
            if curr.0 < prev.0
                || (curr.0.partial_cmp(&prev.0) == Some(core::cmp::Ordering::Equal)
                    && curr.1 < prev.1)
            {
                fails.push(format!("{at}: output not sorted at {}", i + 1));
            }
        }
        let mut used = vec![false; n];
        for (i, ((&re_i, &im_i), &unit_i)) in ore.iter().zip(&oim).zip(&units).enumerate() {
            let best = got
                .iter()
                .enumerate()
                .zip(&used)
                .filter(|&(_, &u)| !u)
                .map(|((j, &g), _)| (j, (g.0 - re_i).hypot(g.1 - im_i)))
                .min_by(|(_, dp), (_, dq)| dp.total_cmp(dq));
            let Some((best_idx, d)) = best else {
                fail(&format!("{at}: no unused eigenvalue at {i}"));
            };
            if let Some(u) = used.get_mut(best_idx) {
                *u = true;
            }
            if !within(d, k * unit_i) {
                fails.push(format!(
                    "{at}: eigenvalue {i} ({re_i}, {im_i}) off by {d:.3e} (bound {:.3e})",
                    k * unit_i
                ));
            }
        }
    }
    eigen_errors(&t.name, &f, &mut fails);
    finish(&t.name, &fails);
    replayed
}

fn eigen_errors<T: Float>(
    name: &str,
    f: &impl Fn(&mut [T], usize, &mut [T], &mut [T]) -> Result<(), Error>,
    fails: &mut Vec<String>,
) {
    let z = T::ZERO;
    expect_error(name, f(&mut [], 0, &mut [], &mut []), "h", fails);
    let m = MAX_ORDER + 1;
    expect_error(
        name,
        f(&mut vec![z; m * m], m, &mut vec![z; m], &mut vec![z; m]),
        "n",
        fails,
    );
    expect_error(
        name,
        f(&mut [z; 3], 2, &mut [z; 2], &mut [z; 2]),
        "h",
        fails,
    );
    expect_error(
        name,
        f(&mut [z; 4], 2, &mut [z; 1], &mut [z; 2]),
        "re",
        fails,
    );
    expect_error(
        name,
        f(&mut [z; 4], 2, &mut [z; 2], &mut [z; 3]),
        "im",
        fails,
    );
    let mut h = [z, nan::<T>(), T::ONE, z];
    expect_error(name, f(&mut h, 2, &mut [z; 2], &mut [z; 2]), "h", fails);
}

/// The work length of `roots` for a series of degree `d`: `d * d + 2 * d`.
pub(crate) fn roots_work_len(d: usize) -> usize {
    d * d + 2 * d
}

/// Replays every row of `roots.tsv` through `f(interval, coeffs, out, work)` (`roots`), with
/// `out` of length `deg` and `work` of length `deg^2 + 2 deg`; error rows (the zero series:
/// `InvalidInput` "coeffs"); and the errors: empty coeffs (`EmptySlice` "coeffs"), a NaN
/// coefficient (`InvalidInput` "coeffs"), a degree above `MAX_ORDER` (`TooLarge` "coeffs"),
/// `out` shorter than the degree (`SliceTooShort` "out"), `work` too short (`SliceTooShort`
/// "work"). Returns the rows.
pub(crate) fn replay_roots<
    T: Float,
    F: Fn(Interval<T>, &[T], &mut [T], &mut [T]) -> Result<usize, Error>,
>(
    f: F,
) -> usize {
    let t = Table::read::<T>("roots");
    let ix = t.index();
    let mut fails = Vec::new();
    let mut replayed = 0_usize;
    for r in t.rows.iter().inspect(|_| replayed += 1) {
        let (a_str, b_str) = (field(r, &ix, "a"), field(r, &ix, "b"));
        let iv = interval(num(a_str), num(b_str));
        let c: Vec<T> = list_t(field(r, &ix, "coeffs"));
        let d = parse_usize(field(r, &ix, "deg"));
        let mut out = vec![T::ZERO; d];
        let mut work = vec![T::ZERO; roots_work_len(d)];
        let at = format!("{} {} [{a_str}, {b_str}]", t.name, field(r, &ix, "set"));
        let res = f(iv, &c, &mut out, &mut work);
        let err = field(r, &ix, "error");
        if err != "-" {
            expect_error(&at, res, err, &mut fails);
            continue;
        }
        let count = parse_usize(field(r, &ix, "count"));
        match res {
            Ok(m) if m == count => {
                let (want, units) = (list(field(r, &ix, "roots")), list(field(r, &ix, "units")));
                let k = num(field(r, &ix, "k"));
                let got = out
                    .get(..m)
                    .unwrap_or_else(|| fail(&format!("{at}: root count {m} exceeds out len {d}")));
                for (i, ((&r_i, &want_i), &unit_i)) in got.iter().zip(&want).zip(&units).enumerate()
                {
                    if let Some(&prev) = i.checked_sub(1).and_then(|p| got.get(p)) {
                        if r_i < prev {
                            fails.push(format!("{at}: roots not rising at {i}"));
                        }
                    }
                    let y = r_i.to_f64();
                    if !within((y - want_i).abs(), k * unit_i) {
                        fails.push(format!(
                            "{at}: root {i} {y} vs {want_i} (bound {:.3e})",
                            k * unit_i
                        ));
                    }
                }
                if d >= 1 {
                    let mut short = vec![T::ZERO; roots_work_len(d) - 1];
                    expect_error(&at, f(iv, &c, &mut out, &mut short), "work", &mut fails);
                    let mut o2 = vec![T::ZERO; d - 1];
                    expect_error(&at, f(iv, &c, &mut o2, &mut work), "out", &mut fails);
                }
            }
            other => fails.push(format!("{at}: {other:?}, expected {count} roots")),
        }
    }
    let iv = Interval::<T>::unit();
    let one = T::ONE;
    expect_error(&t.name, f(iv, &[], &mut [], &mut []), "coeffs", &mut fails);
    expect_error(
        &t.name,
        f(iv, &[one, nan::<T>()], &mut [T::ZERO; 1], &mut [T::ZERO; 3]),
        "coeffs",
        &mut fails,
    );
    let mut big = vec![T::ZERO; MAX_ORDER + 2];
    if let Some(last) = big.last_mut() {
        *last = one;
    }
    let d = MAX_ORDER + 1;
    expect_error(
        &t.name,
        f(
            iv,
            &big,
            &mut vec![T::ZERO; d],
            &mut vec![T::ZERO; roots_work_len(d)],
        ),
        "coeffs",
        &mut fails,
    );
    finish(&t.name, &fails);
    replayed
}

#[cfg(test)]
pub(crate) fn planned_helpers_replay_the_core() {
    // Given the planned fixtures, when each helper replays the core, then every row passes.
    use ricemath_cheb::*;
    assert!(replay_weights::<f64, _>("first", barycentric_weights_first) > 0);
    assert!(replay_weights::<f64, _>("second", barycentric_weights_second) > 0);
    assert!(replay_barycentric::<f64, _>("first", barycentric_eval_first) > 0);
    assert!(replay_barycentric::<f64, _>("second", barycentric_eval) > 0);
    assert!(replay_from_fn::<f64, _>(|name, iv, c, w| from_fn(func::<f64>(name), iv, c, w)) > 0);
    assert!(replay_adaptive::<f64>(&|f, iv, tol, c, w| from_fn_adaptive(f, iv, tol, c, w)) > 0);
    assert!(replay_derivative::<f64, _>(derivative) > 0);
    assert!(replay_integral::<f64, _>(integral) > 0);
    assert!(replay_definite::<f64, _>(definite_integral) > 0);
    assert!(replay_add::<f64, _>(series_add) > 0);
    assert!(replay_multiply::<f64, _>(series_multiply) > 0);
    assert!(replay_eigen::<f64, _>(hessenberg_eigenvalues) > 0);
    assert!(replay_roots::<f64, _>(roots) > 0);
}
