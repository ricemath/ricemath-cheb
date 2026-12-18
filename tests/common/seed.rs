//! Replay of `points.tsv`, `coeffs.tsv` and `eval.tsv` (and their `_f32` twins) for the seed
//! routines.
//!
//! - Points: a set is the rows of one `kind` and `n`. Route O: `|y_j - x_j| <= k * eps`.
//!   Route P: `y_j = -y_{n-1-j}` exactly, the middle point of an odd `n` is 0 exactly, the
//!   second-kind ends are -1 and 1 exactly, strictly rising order. Errors: an empty slice
//!   (`EmptySlice` "out") and a slice longer than `MAX_LEN` (`TooLarge` "out").
//! - Transforms: a row holds the exact values `v_j` of a function at the points of a kind (on
//!   `[a, b]`) and the exact coefficients `c_k` of their interpolant. `values_to_coeffs` of the
//!   values rounded to `T`: `|y_k - c_k| <= k_vc * eps * vscale * sqrt(n)`. `coeffs_to_values`
//!   of the coefficients rounded to `T`: `|y_j - v_j| <= k_cv * eps * csum * sqrt(n)`. Route X
//!   (numpy chebfit) is a note in the file header only. Errors as the helper docs say.
//! - Clenshaw: a row holds a series, an interval `[a, b]`, a point `t` and the sum `o`. Check
//!   `|y - o| <= k * eps * (csum + dterm)`. Route S (`cos(k acos x)`) is checked by the
//!   generator; route P is in `tests/clenshaw.rs`.

use ricemath_cheb::{Error, Float, Interval, MAX_LEN};

use super::{
    Table, eps, expect_error, field, finish, interval, list, list_t, nan, num, parse_usize, within,
};

/// One set of `points.tsv`: `n`, the points `x`, the weights `w` and the factor `k`.
pub(crate) struct PointSet {
    pub n: usize,
    pub x: Vec<f64>,
    pub w: Vec<f64>,
    pub k: f64,
}

/// The sets of `kind` (`first` or `second`) in the points file of `T`, in file order.
pub(crate) fn point_sets<T: Float>(kind: &str) -> (String, Vec<PointSet>) {
    let t = Table::read::<T>("points");
    let ix = t.index();
    let mut sets: Vec<PointSet> = Vec::new();
    for r in &t.rows {
        if field(r, &ix, "kind") != kind {
            continue;
        }
        let n = parse_usize(field(r, &ix, "n"));
        if sets.last().is_none_or(|s| s.n != n) {
            sets.push(PointSet {
                n,
                x: Vec::new(),
                w: Vec::new(),
                k: num(field(r, &ix, "k")),
            });
        }
        if let Some(s) = sets.last_mut() {
            s.x.push(num(field(r, &ix, "x")));
            s.w.push(num(field(r, &ix, "w")));
        }
    }
    (t.name, sets)
}

/// Replays every set of `kind` through `f(out)` (the points routine of that kind) with the
/// checks of the module doc. Returns the number of sets.
pub(crate) fn replay_points<T: Float, F: Fn(&mut [T]) -> Result<(), Error>>(
    kind: &str,
    f: F,
) -> usize {
    let (file, sets) = point_sets::<T>(kind);
    let e = eps::<T>();
    let mut fails = Vec::new();
    for s in &sets {
        let at = format!("{file} {kind} n={}", s.n);
        let mut y = vec![T::ZERO; s.n];
        if let Err(err) = f(&mut y) {
            fails.push(format!("{at}: error {err:?}"));
            continue;
        }
        let y: Vec<f64> = y.iter().map(|v| v.to_f64()).collect();
        for (j, ((&yj, &xj), &y_rev)) in y.iter().zip(&s.x).zip(y.iter().rev()).enumerate() {
            if !within((yj - xj).abs(), s.k * e) {
                fails.push(format!("{at} j={j}: {yj} vs {xj}"));
            }
            if yj.partial_cmp(&-y_rev) != Some(core::cmp::Ordering::Equal) {
                fails.push(format!("{at} j={j}: not symmetric"));
            }
            if let Some(&prev) = j.checked_sub(1).and_then(|p| y.get(p)) {
                if yj <= prev {
                    fails.push(format!("{at} j={j}: not rising"));
                }
            }
        }
        if s.n % 2 == 1 && y.get(s.n / 2).copied() != Some(0.0) {
            fails.push(format!("{at}: middle point is not 0"));
        }
        if kind == "second"
            && s.n > 1
            && (y.first().map(|v| v.to_bits()) != Some((-1.0_f64).to_bits())
                || y.last().map(|v| v.to_bits()) != Some(1.0_f64.to_bits()))
        {
            fails.push(format!("{at}: ends are not -1 and 1"));
        }
    }
    expect_error(&file, f(&mut []), "out", &mut fails);
    expect_error(&file, f(&mut [T::ZERO; MAX_LEN + 1]), "out", &mut fails);
    finish(&file, &fails);
    sets.len()
}

/// One row of `coeffs.tsv`.
pub(crate) struct CoeffRow {
    pub function: String,
    pub a: f64,
    pub b: f64,
    pub kind: String,
    pub n: usize,
    pub values: Vec<f64>,
    pub coeffs: Vec<f64>,
    pub vscale: f64,
    pub csum: f64,
    pub dscale: f64,
    pub k_vc: f64,
    pub k_cv: f64,
    pub k_f: f64,
}

impl CoeffRow {
    /// The interval of the row in `T`.
    pub(crate) fn interval<T: Float>(&self) -> Interval<T> {
        interval(self.a, self.b)
    }

    /// A short label for failure lines.
    pub(crate) fn label(&self) -> String {
        format!(
            "{} [{}, {}] {} n={}",
            self.function, self.a, self.b, self.kind, self.n
        )
    }
}

/// Every row of the coefficient file of `T` with the given `kind` (`first`, `second`).
pub(crate) fn coeff_rows<T: Float>(kind: &str) -> (String, Vec<CoeffRow>) {
    let t = Table::read::<T>("coeffs");
    let ix = t.index();
    let kind_col = t.col("kind");
    let rows = t
        .rows
        .iter()
        .filter(|r| r.get(kind_col).map(String::as_str) == Some(kind))
        .map(|r| CoeffRow {
            function: field(r, &ix, "function").to_string(),
            a: num(field(r, &ix, "a")),
            b: num(field(r, &ix, "b")),
            kind: field(r, &ix, "kind").to_string(),
            n: parse_usize(field(r, &ix, "n")),
            values: list(field(r, &ix, "values")),
            coeffs: coeffs_t::<f64>(field(r, &ix, "coeffs")),
            vscale: num(field(r, &ix, "vscale")),
            csum: num(field(r, &ix, "csum")),
            dscale: num(field(r, &ix, "dscale")),
            k_vc: num(field(r, &ix, "k_vc")),
            k_cv: num(field(r, &ix, "k_cv")),
            k_f: num(field(r, &ix, "k_f")),
        })
        .collect();
    (t.name, rows)
}

/// Compares `y` with `o` entry by entry within `bound`; pushes a failure line for each entry
/// that is off.
pub(crate) fn compare_list<T: Float>(
    at: &str,
    y: &[T],
    o: &[f64],
    bound: f64,
    fails: &mut Vec<String>,
) {
    if y.len() != o.len() {
        fails.push(format!("{at}: length {} vs {}", y.len(), o.len()));
        return;
    }
    for (i, (v, w)) in y.iter().zip(o).enumerate() {
        if !within((v.to_f64() - w).abs(), bound) {
            fails.push(format!("{at} [{i}]: {v} vs {w} (bound {bound:.3e})"));
        }
    }
}

/// The standard error checks of a routine `f(input, output)` whose input slice is named
/// `input` and whose output slice must have the length of the input (name `output`).
pub(crate) fn slice_pair_errors<T: Float, F: Fn(&[T], &mut [T]) -> Result<(), Error>>(
    file: &str,
    input: &str,
    output: &str,
    f: &F,
    fails: &mut Vec<String>,
) {
    let one = T::ONE;
    expect_error(file, f(&[], &mut []), input, fails);
    expect_error(file, f(&[one, one], &mut [T::ZERO]), output, fails);
    expect_error(file, f(&[one, nan::<T>()], &mut [T::ZERO; 2]), input, fails);
    let big = vec![one; MAX_LEN + 1];
    expect_error(file, f(&big, &mut [T::ZERO; MAX_LEN + 1]), input, fails);
}

/// Replays every row of `kind` through `f(values, coeffs)` (`values_to_coeffs` or
/// `values_first_to_coeffs`) with the check of the module doc, and the errors: empty values
/// (`EmptySlice` "values"), `coeffs.len() != values.len()` (`LengthMismatch` "coeffs"), a NaN
/// value (`InvalidInput` "values"), too long (`TooLarge` "values"). Returns the rows.
pub(crate) fn replay_values_to_coeffs<T: Float, F: Fn(&[T], &mut [T]) -> Result<(), Error>>(
    kind: &str,
    f: F,
) -> usize {
    let (file, rows) = coeff_rows::<T>(kind);
    let e = eps::<T>();
    let mut fails = Vec::new();
    for r in &rows {
        let v: Vec<T> = r.values.iter().map(|&x| T::from_f64(x)).collect();
        let mut y = vec![T::ZERO; r.n];
        match f(&v, &mut y) {
            Ok(()) => {
                let bound = r.k_vc * e * r.vscale * <f64 as Float>::from_usize(r.n).sqrt();
                compare_list(&r.label(), &y, &r.coeffs, bound, &mut fails);
            }
            Err(err) => fails.push(format!("{}: error {err:?}", r.label())),
        }
    }
    slice_pair_errors(&file, "values", "coeffs", &f, &mut fails);
    finish(&file, &fails);
    rows.len()
}

/// Replays every row of `kind` through `f(coeffs, values)` (`coeffs_to_values` or
/// `coeffs_to_values_first`) with the check of the module doc, and the errors: empty coeffs
/// (`EmptySlice` "coeffs"), `values.len() != coeffs.len()` (`LengthMismatch` "values"), a NaN
/// coefficient (`InvalidInput` "coeffs"), too long (`TooLarge` "coeffs"). Returns the rows.
pub(crate) fn replay_coeffs_to_values<T: Float, F: Fn(&[T], &mut [T]) -> Result<(), Error>>(
    kind: &str,
    f: F,
) -> usize {
    let (file, rows) = coeff_rows::<T>(kind);
    let e = eps::<T>();
    let mut fails = Vec::new();
    for r in &rows {
        let c: Vec<T> = r.coeffs.iter().map(|&x| T::from_f64(x)).collect();
        let mut y = vec![T::ZERO; r.n];
        match f(&c, &mut y) {
            Ok(()) => {
                let bound = r.k_cv * e * r.csum * <f64 as Float>::from_usize(r.n).sqrt();
                compare_list(&r.label(), &y, &r.values, bound, &mut fails);
            }
            Err(err) => fails.push(format!("{}: error {err:?}", r.label())),
        }
    }
    slice_pair_errors(&file, "coeffs", "values", &f, &mut fails);
    finish(&file, &fails);
    rows.len()
}

/// One row of `eval.tsv`.
pub(crate) struct EvalRow {
    pub set: String,
    pub a: f64,
    pub b: f64,
    pub t: f64,
    pub coeffs: Vec<f64>,
    pub o: f64,
    pub bound_units: f64,
    pub k: f64,
}

/// Every row of the Clenshaw file of `T`.
pub(crate) fn eval_rows<T: Float>() -> (String, Vec<EvalRow>) {
    let t = Table::read::<T>("eval");
    let ix = t.index();
    let rows = t
        .rows
        .iter()
        .map(|r| EvalRow {
            set: field(r, &ix, "set").to_string(),
            a: num(field(r, &ix, "a")),
            b: num(field(r, &ix, "b")),
            t: num(field(r, &ix, "t")),
            coeffs: coeffs_t::<f64>(field(r, &ix, "coeffs")),
            o: num(field(r, &ix, "o")),
            bound_units: num(field(r, &ix, "csum")) + num(field(r, &ix, "dterm")),
            k: num(field(r, &ix, "k")),
        })
        .collect();
    (t.name, rows)
}

/// Replays every row through `f(interval, coeffs, t)` (`eval_series_on`): `|y - o| <= k *
/// eps * (csum + dterm)`; errors: empty coeffs (`EmptySlice` "coeffs"), a NaN coefficient
/// (`InvalidInput` "coeffs"), a NaN `t` (`InvalidInput` "t"). Returns the rows.
pub(crate) fn replay_eval_on<T: Float, F: Fn(Interval<T>, &[T], T) -> Result<T, Error>>(
    f: F,
) -> usize {
    let (file, rows) = eval_rows::<T>();
    let e = eps::<T>();
    let mut fails = Vec::new();
    for r in &rows {
        let iv = interval(r.a, r.b);
        let c: Vec<T> = r.coeffs.iter().map(|&x| T::from_f64(x)).collect();
        let at = format!("{file} {} [{}, {}] t={}", r.set, r.a, r.b, r.t);
        match f(iv, &c, T::from_f64(r.t)) {
            Ok(y) if within((y.to_f64() - r.o).abs(), r.k * e * r.bound_units) => {}
            other => fails.push(format!("{at}: {other:?} vs {}", r.o)),
        }
    }
    let iv = Interval::<T>::unit();
    expect_error(&file, f(iv, &[], T::ZERO), "coeffs", &mut fails);
    expect_error(
        &file,
        f(iv, &[T::ONE, nan::<T>()], T::ZERO),
        "coeffs",
        &mut fails,
    );
    expect_error(&file, f(iv, &[T::ONE], nan::<T>()), "t", &mut fails);
    finish(&file, &fails);
    rows.len()
}

/// Replays the rows on `[-1, 1]` through `f(coeffs, x)` (`eval_series`) with the same check;
/// errors as [`replay_eval_on`] with the name `"x"` for a NaN point. Returns the rows.
pub(crate) fn replay_eval_unit<T: Float, F: Fn(&[T], T) -> Result<T, Error>>(f: F) -> usize {
    let (file, rows) = eval_rows::<T>();
    let e = eps::<T>();
    let mut fails = Vec::new();
    let mut count = 0;
    for r in rows
        .iter()
        .filter(|r| r.a.to_bits() == (-1.0_f64).to_bits() && r.b.to_bits() == 1.0_f64.to_bits())
    {
        count += 1;
        let c: Vec<T> = r.coeffs.iter().map(|&x| T::from_f64(x)).collect();
        match f(&c, T::from_f64(r.t)) {
            Ok(y) if within((y.to_f64() - r.o).abs(), r.k * e * r.bound_units) => {}
            other => fails.push(format!("{file} {} x={}: {other:?} vs {}", r.set, r.t, r.o)),
        }
    }
    expect_error(&file, f(&[], T::ZERO), "coeffs", &mut fails);
    expect_error(
        &file,
        f(&[T::ONE, nan::<T>()], T::ZERO),
        "coeffs",
        &mut fails,
    );
    expect_error(&file, f(&[T::ONE], nan::<T>()), "x", &mut fails);
    finish(&file, &fails);
    count
}

/// The coefficients of a row of a list file as `T` (a helper for the test files).
pub(crate) fn coeffs_t<T: Float>(field: &str) -> Vec<T> {
    list_t(field)
}

#[cfg(test)]
pub(crate) fn seed_helpers_replay_the_core() {
    // Given both point kinds, when each seed helper replays the core, then every row passes.
    use ricemath_cheb::*;
    assert!(replay_points::<f64, _>("first", chebyshev_points_first) > 0);
    assert!(replay_points::<f64, _>("second", chebyshev_points_second) > 0);
    assert!(replay_values_to_coeffs::<f64, _>("first", values_first_to_coeffs) > 0);
    assert!(replay_values_to_coeffs::<f64, _>("second", values_to_coeffs) > 0);
    assert!(replay_coeffs_to_values::<f64, _>("first", coeffs_to_values_first) > 0);
    assert!(replay_coeffs_to_values::<f64, _>("second", coeffs_to_values) > 0);
    assert!(replay_eval_on::<f64, _>(eval_series_on) > 0);
    assert!(replay_eval_unit::<f64, _>(eval_series) > 0);
}
