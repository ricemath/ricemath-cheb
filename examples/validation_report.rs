//! Writes the validation report for release 0.1.
//!
//! The file is a JSON array. Each line is one public routine and one type (`f64`, then
//! `f32`). Keys, in order: `routine`, `type`, `rows`, `max_route_o_units`.
//! `rows` is the count from the replay helper. For the point and weight routines that count
//! is the number of sets. `max_route_o_units` is the largest `|computed - oracle| / bound`
//! on the route O checks, printed with `{:.3e}`. `bound` is that row's fixture tolerance.
//! A replay helper panics when a row fails, so a written file means that every row passed.
#[path = "../tests/common/mod.rs"]
mod common;
use common::planned::{
    replay_adaptive, replay_add, replay_barycentric, replay_definite, replay_derivative,
    replay_eigen, replay_from_fn, replay_integral, replay_multiply, replay_roots, replay_weights,
    roots_work_len,
};
use common::seed::{
    coeff_rows, eval_rows, point_sets, replay_coeffs_to_values, replay_eval_on, replay_eval_unit,
    replay_points, replay_values_to_coeffs,
};
use common::{Table, eps, func, list, list_t, num};
use ricemath_cheb::{
    Error, Float, Interval, barycentric_eval, barycentric_eval_first, barycentric_weights_first,
    barycentric_weights_second, chebyshev_points_first, chebyshev_points_second, coeffs_to_values,
    coeffs_to_values_first, definite_integral, derivative, eval_series, eval_series_on, from_fn,
    from_fn_adaptive, hessenberg_eigenvalues, integral, roots, series_add, series_multiply,
    values_first_to_coeffs, values_to_coeffs,
};
type ReportResult<T> = Result<T, Box<dyn core::error::Error>>;

fn main() -> ReportResult<()> {
    let path = std::env::args().nth(1).ok_or("give the output path")?;
    let mut lines = Vec::new();
    // Each entry names the public routine and its replay and measurement call.
    // Keep routine order fixed; each entry emits f64, then f32.
    macro_rules! entry {
        ($name:ident => $run:ident($($arg:expr),*)) => {
            entry!($name, $run($($arg,)* $name));
        };
        ($name:ident, $run:ident($($arg:expr),*)) => {
            append_entry(&mut lines, stringify!($name), [
                ("f64", $run::<f64>($($arg),*)?),
                ("f32", $run::<f32>($($arg),*)?),
            ]);
        };
    }
    entry!(chebyshev_points_first => grid("first", false));
    entry!(chebyshev_points_second => grid("second", false));
    entry!(values_to_coeffs => coeff_pair("second", true));
    entry!(coeffs_to_values => coeff_pair("second", false));
    entry!(values_first_to_coeffs => coeff_pair("first", true));
    entry!(coeffs_to_values_first => coeff_pair("first", false));
    entry!(eval_series, run_eval(true));
    entry!(eval_series_on, run_eval(false));
    entry!(barycentric_weights_second => grid("second", true));
    entry!(barycentric_weights_first => grid("first", true));
    entry!(barycentric_eval => run_bary("second"));
    entry!(barycentric_eval_first => run_bary("first"));
    entry!(from_fn, run_from_fn());
    entry!(from_fn_adaptive, run_adaptive());
    entry!(derivative, run_calculus("derivative"));
    entry!(integral, run_calculus("integral"));
    entry!(definite_integral, run_calculus("definite_integral"));
    entry!(series_add, run_alg("add", true));
    entry!(series_multiply, run_alg("multiply", false));
    entry!(hessenberg_eigenvalues, run_eigen());
    entry!(roots, run_roots());
    assert_eq!(lines.len(), 42);
    std::fs::write(path, format!("[\n{}\n]\n", lines.join(",\n")))?;
    Ok(())
}
fn append_entry(lines: &mut Vec<String>, name: &str, measurements: [(&str, (usize, f64)); 2]) {
    for (ty, (rows, max)) in measurements {
        assert!(max.is_finite() && (0.0..=1.0).contains(&max));
        lines.push(format!(
            "{{\"routine\":\"{name}\",\"type\":\"{ty}\",\"rows\":{rows},\"max_route_o_units\":{max:.3e}}}"
        ));
    }
}

fn keep(max: &mut f64, err: f64, bound: f64) {
    assert!(err.is_finite() && bound.is_finite() && err <= bound);
    *max = max.max(if bound == 0.0 { 0.0 } else { err / bound });
}
fn keep_slice<T: Float>(max: &mut f64, got: &[T], oracle: &[f64], bound: f64) {
    assert_eq!(got.len(), oracle.len());
    for (y, o) in got.iter().zip(oracle) {
        keep(max, (y.to_f64() - o).abs(), bound);
    }
}
fn ends<T: Float>(a: &str, b: &str) -> ReportResult<Interval<T>> {
    Ok(Interval::new(T::from_f64(num(a)), T::from_f64(num(b)))?)
}
fn grid<T: Float>(
    kind: &str,
    weights: bool,
    f: fn(&mut [T]) -> Result<(), Error>,
) -> ReportResult<(usize, f64)> {
    let rows = if weights {
        replay_weights::<T, _>(kind, f)
    } else {
        replay_points::<T, _>(kind, f)
    };
    let (_file, sets) = point_sets::<T>(kind);
    let e = eps::<T>();
    let mut max = 0.0;
    for s in &sets {
        let mut y = vec![T::ZERO; s.n];
        f(&mut y)?;
        let oracle = if weights { &s.w } else { &s.x };
        for (yj, oj) in y.iter().zip(oracle) {
            keep(&mut max, (yj.to_f64() - oj).abs(), s.k * e);
        }
    }
    Ok((rows, max))
}
type SlicePair<T> = fn(&[T], &mut [T]) -> Result<(), Error>;
fn coeff_pair<T: Float>(
    kind: &str,
    values_to_coeffs: bool,
    f: SlicePair<T>,
) -> ReportResult<(usize, f64)> {
    let rows = if values_to_coeffs {
        replay_values_to_coeffs::<T, _>(kind, f)
    } else {
        replay_coeffs_to_values::<T, _>(kind, f)
    };
    let (_file, table) = coeff_rows::<T>(kind);
    let e = eps::<T>();
    let mut max = 0.0;
    for r in &table {
        let src = if values_to_coeffs {
            &r.values
        } else {
            &r.coeffs
        };
        let src: Vec<T> = src.iter().copied().map(T::from_f64).collect();
        let mut y = vec![T::ZERO; r.n];
        f(&src, &mut y)?;
        let (k, scale, oracle) = if values_to_coeffs {
            (r.k_vc, r.vscale, &r.coeffs)
        } else {
            (r.k_cv, r.csum, &r.values)
        };
        keep_slice(
            &mut max,
            &y,
            oracle,
            k * e * scale * <f64 as Float>::from_usize(r.n).sqrt(),
        );
    }
    Ok((rows, max))
}
fn run_eval<T: Float>(unit_only: bool) -> ReportResult<(usize, f64)> {
    let rows = if unit_only {
        replay_eval_unit::<T, _>(eval_series)
    } else {
        replay_eval_on::<T, _>(eval_series_on)
    };
    let (_file, table) = eval_rows::<T>();
    let e = eps::<T>();
    let mut max = 0.0;
    for r in &table {
        if unit_only
            && (r.a.to_bits() != (-1.0_f64).to_bits() || r.b.to_bits() != 1.0_f64.to_bits())
        {
            continue;
        }
        let c: Vec<T> = r.coeffs.iter().copied().map(T::from_f64).collect();
        let y = if unit_only {
            eval_series(&c, T::from_f64(r.t))?
        } else {
            let iv = Interval::new(T::from_f64(r.a), T::from_f64(r.b))?;
            eval_series_on(iv, &c, T::from_f64(r.t))?
        };
        keep(&mut max, (y.to_f64() - r.o).abs(), r.k * e * r.bound_units);
    }
    Ok((rows, max))
}
fn run_bary<T: Float>(
    kind: &str,
    f: impl Fn(&[T], T) -> Result<T, Error> + Copy,
) -> ReportResult<(usize, f64)> {
    let rows = replay_barycentric::<T, _>(kind, f);
    let t = Table::read::<T>("interp");
    let e = eps::<T>();
    let mut max = 0.0;
    for r in &t.rows {
        if field(&t, r, "kind")? != kind {
            continue;
        }
        let v: Vec<T> = list_t(field(&t, r, "values")?);
        let x = T::from_f64(num(field(&t, r, "x")?));
        let y = f(&v, x)?;
        keep(
            &mut max,
            (y.to_f64() - num(field(&t, r, "o")?)).abs(),
            num(field(&t, r, "k")?) * e * num(field(&t, r, "lam")?),
        );
    }
    Ok((rows, max))
}
fn run_from_fn<T: Float>() -> ReportResult<(usize, f64)> {
    let rows = replay_from_fn::<T, _>(|name, iv, c, w| from_fn(func::<T>(name), iv, c, w));
    let (_file, table) = coeff_rows::<T>("second");
    let e = eps::<T>();
    let mut max = 0.0;
    for r in &table {
        let mut c = vec![T::ZERO; r.n];
        let mut w = vec![T::ZERO; r.n];
        from_fn(func::<T>(&r.function), r.interval::<T>(), &mut c, &mut w)?;
        let bound = r.k_f * e * (r.vscale + r.dscale) * <f64 as Float>::from_usize(r.n).sqrt();
        keep_slice(&mut max, &c, &r.coeffs, bound);
    }
    Ok((rows, max))
}
fn run_adaptive<T: Float>() -> ReportResult<(usize, f64)> {
    let rows = replay_adaptive::<T>(&|f, iv, tol, coeffs, work| {
        from_fn_adaptive(f, iv, tol, coeffs, work)
    });
    let t = Table::read::<T>("adaptive");
    let mut max = 0.0;
    for r in &t.rows {
        if field(&t, r, "error")? != "-" {
            continue;
        }
        let iv = ends::<T>(field(&t, r, "a")?, field(&t, r, "b")?)?;
        let tol = T::from_f64(num(field(&t, r, "tol")?));
        let (nc, nw) = match field(&t, r, "cap")?.split_once('/') {
            Some((c, w)) => (c.parse()?, w.parse()?),
            None => (field(&t, r, "cap")?.parse()?, field(&t, r, "cap")?.parse()?),
        };
        let mut coeffs = vec![T::ZERO; nc];
        let mut work = vec![T::ZERO; nw];
        let len = from_fn_adaptive(
            func::<T>(field(&t, r, "function")?),
            iv,
            tol,
            &mut coeffs,
            &mut work,
        )?;
        let bound = num(field(&t, r, "bound")?);
        for (tp, ft) in list(field(&t, r, "ts")?)
            .into_iter()
            .zip(list(field(&t, r, "fts")?))
        {
            let y = eval_series_on(
                iv,
                coeffs
                    .get(..len)
                    .ok_or("adaptive length exceeds capacity")?,
                T::from_f64(tp),
            )?;
            keep(&mut max, (y.to_f64() - ft).abs(), bound);
        }
    }
    Ok((rows, max))
}
fn run_calculus<T: Float>(op: &str) -> ReportResult<(usize, f64)> {
    let rows = match op {
        "derivative" => replay_derivative::<T, _>(derivative),
        "integral" => replay_integral::<T, _>(integral),
        _ => replay_definite::<T, _>(definite_integral),
    };
    let t = Table::read::<T>("calculus");
    let mut max = 0.0;
    for r in &t.rows {
        if field(&t, r, "op")? != op {
            continue;
        }
        let iv = ends::<T>(field(&t, r, "a")?, field(&t, r, "b")?)?;
        let c: Vec<T> = common::seed::coeffs_t(field(&t, r, "coeffs")?);
        let mut y = vec![T::ZERO; c.len() + usize::from(op == "integral")];
        match op {
            "derivative" => derivative(iv, &c, &mut y)?,
            "integral" => integral(iv, &c, &mut y)?,
            _ => y = vec![definite_integral(iv, &c)?],
        }
        let bound = num(field(&t, r, "k")?) * num(field(&t, r, "unit")?);
        keep_slice(&mut max, &y, &list(field(&t, r, "o")?), bound);
    }
    Ok((rows, max))
}
fn run_alg<T: Float>(op: &str, add: bool) -> ReportResult<(usize, f64)> {
    let rows = if add {
        replay_add::<T, _>(series_add)
    } else {
        replay_multiply::<T, _>(series_multiply)
    };
    let t = Table::read::<T>("algebra");
    let mut max = 0.0;
    for r in &t.rows {
        if field(&t, r, "op")? != op {
            continue;
        }
        let a: Vec<T> = list_t(field(&t, r, "a")?);
        let b: Vec<T> = list_t(field(&t, r, "b")?);
        let mut y = vec![T::ZERO; field(&t, r, "out_len")?.parse()?];
        if add {
            series_add(&a, &b, &mut y)?;
        } else {
            series_multiply(&a, &b, &mut y)?;
        }
        let bound = num(field(&t, r, "k")?) * num(field(&t, r, "unit")?);
        keep_slice(&mut max, &y, &list(field(&t, r, "o")?), bound);
    }
    Ok((rows, max))
}
fn run_eigen<T: Float>() -> ReportResult<(usize, f64)> {
    let rows = replay_eigen::<T, _>(hessenberg_eigenvalues);
    let t = Table::read::<T>("eigen");
    let mut max = 0.0;
    for r in &t.rows {
        let n: usize = field(&t, r, "n")?.parse()?;
        let mut h: Vec<T> = list_t(field(&t, r, "h")?);
        let ore = list(field(&t, r, "re")?);
        let oim = list(field(&t, r, "im")?);
        let units = list(field(&t, r, "units")?);
        let k = num(field(&t, r, "k")?);
        let mut re = vec![T::ZERO; n];
        let mut im = vec![T::ZERO; n];
        hessenberg_eigenvalues(&mut h, n, &mut re, &mut im)?;
        let mut used = vec![false; n];
        for ((or, oi), unit) in ore.iter().zip(&oim).zip(&units) {
            let distance = |(r, i): (&T, &T)| (r.to_f64() - or).hypot(i.to_f64() - oi);
            let (best, pair) = re
                .iter()
                .zip(&im)
                .enumerate()
                .filter(|(j, _)| used.get(*j) == Some(&false))
                .min_by(|(_, p), (_, q)| distance(*p).total_cmp(&distance(*q)))
                .ok_or("no unmatched eigenvalue")?;
            *used
                .get_mut(best)
                .ok_or("eigenvalue index exceeds capacity")? = true;
            let d = distance(pair);
            keep(&mut max, d, k * unit);
        }
    }
    Ok((rows, max))
}
fn run_roots<T: Float>() -> ReportResult<(usize, f64)> {
    let rows = replay_roots::<T, _>(roots);
    let t = Table::read::<T>("roots");
    let mut max = 0.0;
    for r in &t.rows {
        if field(&t, r, "error")? != "-" {
            continue;
        }
        let iv = ends::<T>(field(&t, r, "a")?, field(&t, r, "b")?)?;
        let c: Vec<T> = common::seed::coeffs_t(field(&t, r, "coeffs")?);
        let d: usize = field(&t, r, "deg")?.parse()?;
        let mut out = vec![T::ZERO; d];
        let mut work = vec![T::ZERO; roots_work_len(d)];
        let found = roots(iv, &c, &mut out, &mut work)?;
        let count: usize = field(&t, r, "count")?.parse()?;
        assert_eq!(found, count);
        let (want, units) = (list(field(&t, r, "roots")?), list(field(&t, r, "units")?));
        let k = num(field(&t, r, "k")?);
        let values = out.get(..found).ok_or("root count exceeds capacity")?;
        assert_eq!(values.len(), want.len());
        assert_eq!(values.len(), units.len());
        for ((value, want), unit) in values.iter().zip(&want).zip(&units) {
            keep(&mut max, (value.to_f64() - want).abs(), k * unit);
        }
    }
    Ok((rows, max))
}

fn field<'a>(table: &Table, row: &'a [String], name: &str) -> ReportResult<&'a str> {
    let index = table
        .columns
        .iter()
        .position(|column| column == name)
        .ok_or_else(|| format!("{}: missing column {name}", table.name))?;
    row.get(index)
        .map(String::as_str)
        .ok_or_else(|| format!("{}: missing field {name}", table.name).into())
}
