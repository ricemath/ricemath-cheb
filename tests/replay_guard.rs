//! The replay helpers accept correct results and reject wrong ones. Each `should_panic` test
//! gives a helper a broken result and expects the panic with the list of failed rows. The
//! accept tests of the planned routines use plain reference forms written here (test code, not
//! crate code) or the oracle values of the fixture itself, so they prove that the fixtures, the
//! bounds and the error probes of `tests/common/` hold for a correct result.

mod common;

use ricemath_cheb::clenshaw::eval_series;
use ricemath_cheb::points::{chebyshev_points_first, chebyshev_points_second};
use ricemath_cheb::transform::{coeffs_to_values, values_to_coeffs};
use ricemath_cheb::{Error, Float, Interval, MAX_LEN, MAX_ORDER};

// ------------------------------------------------------------------ reference forms

fn check_values<T: Float>(name: &'static str, v: &[T]) -> Result<(), Error> {
    if v.is_empty() {
        return Err(Error::EmptySlice { name });
    }
    if v.len() > MAX_LEN {
        return Err(Error::TooLarge {
            name,
            value: v.len(),
            max: MAX_LEN,
        });
    }
    if v.iter().any(|x| !x.is_finite()) {
        return Err(Error::InvalidInput { name, reason: "r" });
    }
    Ok(())
}

fn len_is(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
    if found == expected {
        Ok(())
    } else {
        Err(Error::LengthMismatch {
            name,
            expected,
            found,
        })
    }
}

fn weights<T: Float>(kind: &str, out: &mut [T]) -> Result<(), Error> {
    check_values("out", out).or_else(|e| match e {
        Error::InvalidInput { .. } => Ok(()),
        e => Err(e),
    })?;
    let n = out.len();
    for (j, w) in out.iter_mut().enumerate() {
        let s = if kind == "second" {
            if n > 1 && (j == 0 || j == n - 1) {
                T::HALF
            } else {
                T::ONE
            }
        } else {
            (T::PI * T::from_usize(2 * j + 1) / T::from_usize(2 * n)).sin()
        };
        *w = if j % 2 == 1 { -s } else { s };
    }
    Ok(())
}

fn barycentric<T: Float>(kind: &str, values: &[T], x: T) -> Result<T, Error> {
    check_values("values", values)?;
    if !x.is_finite() {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "r",
        });
    }
    let n = values.len();
    let mut xs = vec![T::ZERO; n];
    let mut ws = vec![T::ZERO; n];
    if kind == "second" {
        chebyshev_points_second(&mut xs)?;
    } else {
        chebyshev_points_first(&mut xs)?;
    }
    weights(kind, &mut ws)?;
    let (mut num, mut den) = (T::ZERO, T::ZERO);
    for j in 0..n {
        if x == xs[j] {
            return Ok(values[j]);
        }
        let q = ws[j] / (x - xs[j]);
        num = num + q * values[j];
        den = den + q;
    }
    Ok(num / den)
}

fn from_fn<T: Float>(
    f: &mut dyn FnMut(T) -> T,
    iv: Interval<T>,
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check_values("coeffs", coeffs).or_else(|e| match e {
        Error::InvalidInput { .. } => Ok(()),
        e => Err(e),
    })?;
    let n = coeffs.len();
    if work.len() < n {
        return Err(Error::SliceTooShort {
            name: "work",
            needed: n,
            found: work.len(),
        });
    }
    chebyshev_points_second(&mut work[..n])?;
    for w in &mut work[..n] {
        *w = f(iv.from_unit(*w));
        if !w.is_finite() {
            return Err(Error::InvalidInput {
                name: "f",
                reason: "r",
            });
        }
    }
    values_to_coeffs(&work[..n], coeffs)
}

fn adaptive<T: Float>(
    f: &mut dyn FnMut(T) -> T,
    iv: Interval<T>,
    tol: T,
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<usize, Error> {
    if !(tol > T::ZERO && tol < T::ONE) {
        return Err(Error::InvalidInput {
            name: "tol",
            reason: "r",
        });
    }
    let sizes = common::planned::adaptive_sizes(coeffs.len());
    let Some(&nmax) = sizes.get(1) else {
        return Err(Error::SliceTooShort {
            name: "coeffs",
            needed: 33,
            found: coeffs.len(),
        });
    };
    let nmax = sizes.last().copied().unwrap_or(nmax);
    if work.len() < nmax {
        return Err(Error::SliceTooShort {
            name: "work",
            needed: nmax,
            found: work.len(),
        });
    }
    let mut prev = false;
    for n in sizes {
        chebyshev_points_second(&mut work[..n])?;
        let mut vs = T::ZERO;
        for w in &mut work[..n] {
            *w = f(iv.from_unit(*w));
            vs = vs.max(w.abs());
        }
        values_to_coeffs(&work[..n], &mut coeffs[..n])?;
        let th = vs * tol.max(T::from_f64(8.0) * T::from_usize(n).sqrt() * T::EPSILON);
        let ok = coeffs[n / 2..n].iter().all(|c| c.abs() <= th);
        if ok && prev {
            let len = (0..n)
                .rev()
                .find(|&k| coeffs[k].abs() > th)
                .map_or(1, |k| k + 1);
            coeffs[len..].fill(T::ZERO);
            return Ok(len);
        }
        prev = ok;
    }
    Err(Error::NoConvergence { reason: "r" })
}

fn derivative<T: Float>(iv: Interval<T>, c: &[T], out: &mut [T]) -> Result<(), Error> {
    check_values("coeffs", c)?;
    len_is("out", out.len(), c.len())?;
    let n = c.len();
    let mut d = vec![T::ZERO; n + 2];
    for k in (1..n).rev() {
        d[k - 1] = d[k + 1] + T::from_usize(2 * k) * c[k];
    }
    d[0] = d[0] * T::HALF;
    for k in 0..n {
        out[k] = d[k] / iv.half_width();
    }
    Ok(())
}

fn integral<T: Float>(iv: Interval<T>, c: &[T], out: &mut [T]) -> Result<(), Error> {
    check_values("coeffs", c)?;
    len_is("out", out.len(), c.len() + 1)?;
    let n = c.len();
    let at = |k: usize| if k < n { c[k] } else { T::ZERO };
    let mut s = T::ZERO;
    for (k, o) in out.iter_mut().enumerate().skip(1) {
        let lo = if k == 1 { T::TWO * c[0] } else { at(k - 1) };
        *o = (lo - at(k + 1)) / T::from_usize(2 * k);
        s = if k % 2 == 0 { s + *o } else { s - *o };
    }
    out[0] = -s;
    for v in out.iter_mut() {
        *v = *v * iv.half_width();
    }
    Ok(())
}

fn definite<T: Float>(iv: Interval<T>, c: &[T]) -> Result<T, Error> {
    check_values("coeffs", c)?;
    let mut s = T::ZERO;
    for k in (0..c.len()).step_by(2) {
        s = s + c[k] * (T::TWO / (T::ONE - T::from_usize(k * k)));
    }
    Ok(s * iv.half_width())
}

fn add<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error> {
    check_values("a", a)?;
    check_values("b", b)?;
    len_is("out", out.len(), a.len().max(b.len()))?;
    for (k, o) in out.iter_mut().enumerate() {
        *o = a.get(k).copied().unwrap_or(T::ZERO) + b.get(k).copied().unwrap_or(T::ZERO);
    }
    Ok(())
}

fn multiply<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error> {
    check_values("a", a)?;
    check_values("b", b)?;
    check_values("out", out).or_else(|e| match e {
        Error::InvalidInput { .. } => Ok(()),
        e => Err(e),
    })?;
    out.fill(T::ZERO);
    let m = out.len();
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            let p = x * y * T::HALF;
            if i + j < m {
                out[i + j] = out[i + j] + p;
            }
            let d = i.abs_diff(j);
            if d < m {
                out[d] = out[d] + p;
            }
        }
    }
    Ok(())
}

/// The oracle of `eigen.tsv` for the matrix `h` (found by its entries), sorted, with the
/// error checks of the spec.
fn eigen_oracle<T: Float>(h: &mut [T], n: usize, re: &mut [T], im: &mut [T]) -> Result<(), Error> {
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
    len_is("h", h.len(), n * n)?;
    len_is("re", re.len(), n)?;
    len_is("im", im.len(), n)?;
    check_values("h", h)?;
    let t = common::Table::read::<T>("eigen");
    let ix = t.index();
    let row = t
        .rows
        .iter()
        .find(|r| common::list_t::<T>(&r[ix["h"]]) == h)
        .expect("matrix in the fixture");
    for (o, v) in re.iter_mut().zip(common::list(&row[ix["re"]])) {
        *o = T::from_f64(v);
    }
    for (o, v) in im.iter_mut().zip(common::list(&row[ix["im"]])) {
        *o = T::from_f64(v);
    }
    Ok(())
}

/// The oracle of `roots.tsv` for the series (found by its coefficients and interval), with
/// the error checks of the spec.
fn roots_oracle<T: Float>(
    iv: Interval<T>,
    c: &[T],
    out: &mut [T],
    work: &mut [T],
) -> Result<usize, Error> {
    check_values("coeffs", c)?;
    let big = c.iter().fold(T::ZERO, |m, v| m.max(v.abs()));
    if big == T::ZERO {
        return Err(Error::InvalidInput {
            name: "coeffs",
            reason: "r",
        });
    }
    let d = (0..c.len())
        .rev()
        .find(|&k| c[k].abs() > T::EPSILON * big)
        .unwrap_or(0);
    if d > MAX_ORDER {
        return Err(Error::TooLarge {
            name: "coeffs",
            value: d,
            max: MAX_ORDER,
        });
    }
    if out.len() < d {
        return Err(Error::SliceTooShort {
            name: "out",
            needed: d,
            found: out.len(),
        });
    }
    if work.len() < d * d + 2 * d {
        return Err(Error::SliceTooShort {
            name: "work",
            needed: d * d + 2 * d,
            found: work.len(),
        });
    }
    let t = common::Table::read::<T>("roots");
    let ix = t.index();
    let row = t
        .rows
        .iter()
        .find(|r| {
            r[ix["error"]] == "-"
                && common::list_t::<T>(&r[ix["coeffs"]]) == c
                && T::from_f64(common::num(&r[ix["a"]])) == iv.a()
                && T::from_f64(common::num(&r[ix["b"]])) == iv.b()
        })
        .expect("series in the fixture");
    let rs = common::list(&row[ix["roots"]]);
    for (o, v) in out.iter_mut().zip(&rs) {
        *o = T::from_f64(*v);
    }
    Ok(rs.len())
}

// ------------------------------------------------------------------ seed helpers

#[test]
#[should_panic(expected = "failed rows")]
fn points_reject_a_shift_of_one_ulp_too_many() {
    common::seed::replay_points::<f64, _>("first", |out: &mut [f64]| {
        chebyshev_points_first(out)?;
        let n = out.len();
        if n > 3 {
            out[1] += 8.0 * f64::EPSILON;
        }
        Ok(())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn points_reject_a_missing_length_check() {
    common::seed::replay_points::<f32, _>("second", |out: &mut [f32]| {
        if out.is_empty() {
            return Ok(());
        }
        chebyshev_points_second(out).or(Ok(()))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn transform_rejects_a_wrong_end_weight() {
    common::seed::replay_values_to_coeffs::<f64, _>("second", |v: &[f64], c: &mut [f64]| {
        values_to_coeffs(v, c)?;
        let n = c.len();
        if n > 2 {
            c[n - 1] *= 2.0;
        }
        Ok(())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn transform_back_rejects_a_dropped_last_coefficient() {
    common::seed::replay_coeffs_to_values::<f32, _>("second", |c: &[f32], v: &mut [f32]| {
        let mut d = c.to_vec();
        if let Some(x) = d.last_mut() {
            *x = 0.0;
        }
        coeffs_to_values(&d, v).and_then(|()| {
            if c.len() > 1 {
                Ok(())
            } else {
                coeffs_to_values(c, v)
            }
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn eval_rejects_a_value_off_by_a_small_factor() {
    common::seed::replay_eval_unit::<f64, _>(|c: &[f64], x| {
        eval_series(c, x).map(|v| v * (1.0 + 1e-12))
    });
}

// Row totals change when the oracle grid grows. Keep exact coverage checks for the
// selected rows without tying the guard to one generator density.
fn selected_rows(table: &common::Table, filters: &[(&str, &str)]) -> usize {
    let columns: Vec<_> = filters
        .iter()
        .map(|(column, value)| (table.col(column), *value))
        .collect();
    let count = table
        .rows
        .iter()
        .filter(|row| columns.iter().all(|&(column, value)| row[column] == value))
        .count();
    assert!(count > 0, "{}: no selected fixture rows", table.name);
    count
}

macro_rules! raw_fixture {
    ($file:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/",
            $file
        ))
    };
}

/// The raw text of a fixture file, embedded at build time.
fn raw_text<T: Float>(base: &str) -> &'static str {
    let f64_file = T::MANTISSA_DIGITS == 53;
    match (base, f64_file) {
        ("points", true) => raw_fixture!("points.tsv"),
        ("points", false) => raw_fixture!("points_f32.tsv"),
        ("interp", true) => raw_fixture!("interp.tsv"),
        ("interp", false) => raw_fixture!("interp_f32.tsv"),
        ("coeffs", true) => raw_fixture!("coeffs.tsv"),
        ("coeffs", false) => raw_fixture!("coeffs_f32.tsv"),
        ("adaptive", true) => raw_fixture!("adaptive.tsv"),
        ("adaptive", false) => raw_fixture!("adaptive_f32.tsv"),
        ("calculus", true) => raw_fixture!("calculus.tsv"),
        ("calculus", false) => raw_fixture!("calculus_f32.tsv"),
        ("algebra", true) => raw_fixture!("algebra.tsv"),
        ("algebra", false) => raw_fixture!("algebra_f32.tsv"),
        ("eigen", true) => raw_fixture!("eigen.tsv"),
        ("eigen", false) => raw_fixture!("eigen_f32.tsv"),
        ("roots", true) => raw_fixture!("roots.tsv"),
        ("roots", false) => raw_fixture!("roots_f32.tsv"),
        _ => panic!("no raw fixture text for {base}"),
    }
}

/// Counts the data rows of raw fixture text that match the filters. It skips comment lines
/// and the column line, and does not use the parser of `tests/common/`.
fn raw_rows(text: &str, filters: &[(&str, &str)]) -> usize {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let header: Vec<&str> = lines
        .next()
        .expect("raw fixture: no column line")
        .split('\t')
        .collect();
    let wanted: Vec<(usize, &str)> = filters
        .iter()
        .map(|&(c, v)| {
            (
                header
                    .iter()
                    .position(|h| *h == c)
                    .expect("raw fixture: no column"),
                v,
            )
        })
        .collect();
    lines
        .filter(|l| !l.is_empty())
        .filter(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            wanted.iter().all(|&(i, v)| f[i] == v)
        })
        .count()
}

/// The number of rows a replay must visit: an independent count from the raw text, which must
/// be more than 0 and equal to the count of the parsed table, so a skipped row fails the test.
fn fixture_rows<T: Float>(base: &str, filters: &[(&str, &str)]) -> usize {
    let parsed = selected_rows(&common::Table::read::<T>(base), filters);
    let raw = raw_rows(raw_text::<T>(base), filters);
    assert!(raw > 0, "{base}: raw count is 0");
    assert_eq!(raw, parsed, "{base}: raw count differs from parsed count");
    raw
}

#[test]
fn replay_row_count_tracks_added_oracle_rows() {
    let mut table = common::Table::read::<f64>("interp");
    let kind = table.col("kind");
    let row = table
        .rows
        .iter()
        .find(|row| row[kind] == "first")
        .unwrap()
        .clone();
    let first = selected_rows(&table, &[("kind", "first")]);
    let second = selected_rows(&table, &[("kind", "second")]);
    let total = selected_rows(&table, &[]);
    table.rows.push(row);
    assert_eq!(selected_rows(&table, &[("kind", "first")]), first + 1);
    assert_eq!(selected_rows(&table, &[("kind", "second")]), second);
    assert_eq!(selected_rows(&table, &[]), total + 1);
}

#[test]
fn replay_row_count_counts_point_sets_instead_of_point_entries() {
    let mut table = common::Table::read::<f32>("points");
    let kind = table.col("kind");
    let j = table.col("j");
    let row = table
        .rows
        .iter()
        .find(|row| row[kind] == "first" && row[j] != "0")
        .unwrap()
        .clone();
    let filters = [("kind", "first"), ("j", "0")];
    let count = selected_rows(&table, &filters);
    assert_eq!(count, common::seed::point_sets::<f32>("first").1.len());
    table.rows.push(row);
    assert_eq!(selected_rows(&table, &filters), count);
}

#[test]
#[should_panic(expected = "no selected fixture rows")]
fn replay_row_count_rejects_an_empty_selection() {
    fixture_rows::<f64>("interp", &[("kind", "missing")]);
}

// ------------------------------------------------------------------ planned helpers: accept

#[test]
fn weights_accept_the_reference() {
    for kind in ["first", "second"] {
        assert_eq!(
            common::planned::replay_weights::<f64, _>(kind, |o: &mut [f64]| weights(kind, o)),
            fixture_rows::<f64>("points", &[("kind", kind), ("j", "0")])
        );
        assert_eq!(
            common::planned::replay_weights::<f32, _>(kind, |o: &mut [f32]| weights(kind, o)),
            fixture_rows::<f32>("points", &[("kind", kind), ("j", "0")])
        );
    }
}

#[test]
fn barycentric_accepts_the_reference() {
    for kind in ["first", "second"] {
        assert_eq!(
            common::planned::replay_barycentric::<f64, _>(kind, |v: &[f64], x| barycentric(
                kind, v, x
            )),
            fixture_rows::<f64>("interp", &[("kind", kind)])
        );
        assert_eq!(
            common::planned::replay_barycentric::<f32, _>(kind, |v: &[f32], x| barycentric(
                kind, v, x
            )),
            fixture_rows::<f32>("interp", &[("kind", kind)])
        );
    }
}

#[test]
fn from_fn_accepts_the_reference() {
    let r = common::planned::replay_from_fn::<f64, _>(|name, iv, c, w| {
        from_fn(&mut common::func::<f64>(name), iv, c, w)
    });
    assert_eq!(r, fixture_rows::<f64>("coeffs", &[("kind", "second")]));
    let r = common::planned::replay_from_fn::<f32, _>(|name, iv, c, w| {
        from_fn(&mut common::func::<f32>(name), iv, c, w)
    });
    assert_eq!(r, fixture_rows::<f32>("coeffs", &[("kind", "second")]));
}

#[test]
fn adaptive_accepts_the_reference() {
    assert_eq!(
        common::planned::replay_adaptive::<f64>(&|f, iv, tol, c, w| adaptive(f, iv, tol, c, w)),
        fixture_rows::<f64>("adaptive", &[])
    );
    assert_eq!(
        common::planned::replay_adaptive::<f32>(&|f, iv, tol, c, w| adaptive(f, iv, tol, c, w)),
        fixture_rows::<f32>("adaptive", &[])
    );
}

#[test]
fn calculus_accepts_the_reference() {
    assert_eq!(
        common::planned::replay_derivative::<f64, _>(derivative),
        fixture_rows::<f64>("calculus", &[("op", "derivative")])
    );
    assert_eq!(
        common::planned::replay_derivative::<f32, _>(derivative),
        fixture_rows::<f32>("calculus", &[("op", "derivative")])
    );
    assert_eq!(
        common::planned::replay_integral::<f64, _>(integral),
        fixture_rows::<f64>("calculus", &[("op", "integral")])
    );
    assert_eq!(
        common::planned::replay_integral::<f32, _>(integral),
        fixture_rows::<f32>("calculus", &[("op", "integral")])
    );
    assert_eq!(
        common::planned::replay_definite::<f64, _>(definite),
        fixture_rows::<f64>("calculus", &[("op", "definite_integral")])
    );
    assert_eq!(
        common::planned::replay_definite::<f32, _>(definite),
        fixture_rows::<f32>("calculus", &[("op", "definite_integral")])
    );
}

#[test]
fn algebra_accepts_the_reference() {
    assert_eq!(
        common::planned::replay_add::<f64, _>(add),
        fixture_rows::<f64>("algebra", &[("op", "add")])
    );
    assert_eq!(
        common::planned::replay_add::<f32, _>(add),
        fixture_rows::<f32>("algebra", &[("op", "add")])
    );
    assert_eq!(
        common::planned::replay_multiply::<f64, _>(multiply),
        fixture_rows::<f64>("algebra", &[("op", "multiply")])
    );
    assert_eq!(
        common::planned::replay_multiply::<f32, _>(multiply),
        fixture_rows::<f32>("algebra", &[("op", "multiply")])
    );
}

#[test]
fn eigen_accepts_the_oracle() {
    assert_eq!(
        common::planned::replay_eigen::<f64, _>(eigen_oracle),
        fixture_rows::<f64>("eigen", &[])
    );
    assert_eq!(
        common::planned::replay_eigen::<f32, _>(eigen_oracle),
        fixture_rows::<f32>("eigen", &[])
    );
}

#[test]
fn roots_accept_the_oracle() {
    assert_eq!(
        common::planned::replay_roots::<f64, _>(roots_oracle),
        fixture_rows::<f64>("roots", &[])
    );
    assert_eq!(
        common::planned::replay_roots::<f32, _>(roots_oracle),
        fixture_rows::<f32>("roots", &[])
    );
}

// ------------------------------------------------------------------ planned helpers: reject

#[test]
#[should_panic(expected = "failed rows")]
fn weights_reject_a_wrong_sign() {
    common::planned::replay_weights::<f64, _>("first", |o: &mut [f64]| {
        weights("first", o)?;
        for w in o {
            *w = w.abs();
        }
        Ok(())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn barycentric_rejects_the_first_kind_weights_on_second_kind_points() {
    common::planned::replay_barycentric::<f64, _>("second", |v: &[f64], x| {
        barycentric("first", v, x)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn from_fn_rejects_a_missing_check_of_f() {
    common::planned::replay_from_fn::<f64, _>(|name, iv, c, w| {
        let name = if name == "nan" { "exp" } else { name };
        from_fn(&mut common::func::<f64>(name), iv, c, w)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn adaptive_rejects_a_series_that_is_not_chopped() {
    common::planned::replay_adaptive::<f64>(&|f, iv, tol, c, w| {
        adaptive(f, iv, tol, c, w).map(|len| if len > 1 { len + 1 } else { len })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn calculus_rejects_a_derivative_without_the_scale() {
    common::planned::replay_derivative::<f64, _>(|_, c: &[f64], o: &mut [f64]| {
        derivative(Interval::unit(), c, o)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn algebra_rejects_a_product_without_the_difference_term() {
    common::planned::replay_multiply::<f64, _>(|a: &[f64], b: &[f64], o: &mut [f64]| {
        multiply(a, b, o)?;
        if a.len() > 1 && b.len() > 1 {
            o[0] *= 0.5;
        }
        Ok(())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn eigen_rejects_unsorted_output() {
    common::planned::replay_eigen::<f64, _>(|h: &mut [f64], n, re: &mut [f64], im: &mut [f64]| {
        eigen_oracle(h, n, re, im)?;
        re.reverse();
        im.reverse();
        Ok(())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn roots_reject_a_lost_root() {
    common::planned::replay_roots::<f64, _>(|iv, c: &[f64], o: &mut [f64], w: &mut [f64]| {
        roots_oracle(iv, c, o, w).map(|m| m.saturating_sub(1))
    });
}

#[test]
fn shared_helpers_replay_the_core() {
    common::seed::seed_helpers_replay_the_core();
    common::planned::planned_helpers_replay_the_core();
}

#[test]
fn refactory_nine_removes_the_listed_lint_exceptions() {
    // Given the task files, when their module attributes are checked, then all 36 exceptions are gone.
    for source in [
        include_str!("../capi/tests/callbacks.rs"),
        include_str!("../capi/tests/threads.rs"),
        include_str!("../examples/validation_report.rs"),
        include_str!("adaptive.rs"),
        include_str!("clenshaw.rs"),
        include_str!("construct.rs"),
        include_str!("replay_guard.rs"),
        include_str!("transform.rs"),
        include_str!("common/planned.rs"),
        include_str!("common/seed.rs"),
    ] {
        let attributes = source.split("\nuse ").next().unwrap();
        assert!(!attributes.contains("#![expect("));
        assert!(!attributes.contains("#[expect(dead_code"));
    }
}
