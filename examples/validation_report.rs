//! Writes the validation report for release 0.1.
//!
//! The file is a JSON array. Each line is one public routine and one type (`f64`, then
//! `f32`). Keys, in order: `routine`, `type`, `rows`, `max_route_o_units`.
//! `rows` is the count from the replay helper. For the point and weight routines that count
//! is the number of sets. `max_route_o_units` is the largest `|computed - oracle| / bound`
//! on the route O checks, printed with `{:.3e}`. `bound` is that row's fixture tolerance.
//! A replay helper panics when a row fails, so a written file means that every row passed.
#![expect(
    clippy::cast_precision_loss,
    clippy::cognitive_complexity,
    clippy::expect_used,
    clippy::float_cmp,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[path = "../tests/common/mod.rs"]
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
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
fn main() {
    let path = std::env::args().nth(1).expect("give the output path");
    let mut lines = Vec::new();
    // Each entry names the public routine and its replay and measurement call.
    // Keep routine order fixed; each entry emits f64, then f32.
    macro_rules! entry {
        ($name:ident => $run:ident($($arg:expr),*)) => {
            entry!($name, $run($($arg,)* $name));
        };
        ($name:ident, $run:ident($($arg:expr),*)) => {
            for (ty, (rows, max)) in [("f64", $run::<f64>($($arg),*)), ("f32", $run::<f32>($($arg),*))] {
                assert!(max.is_finite() && (0.0..=1.0).contains(&max));
                let name = stringify!($name);
                lines.push(format!(
                    "{{\"routine\":\"{name}\",\"type\":\"{ty}\",\"rows\":{rows},\"max_route_o_units\":{max:.3e}}}"
                ));
            }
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
    std::fs::write(path, format!("[\n{}\n]\n", lines.join(",\n"))).unwrap();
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
fn ends<T: Float>(a: &str, b: &str) -> Interval<T> {
    Interval::new(T::from_f64(num(a)), T::from_f64(num(b))).unwrap()
}
fn grid<T: Float>(kind: &str, weights: bool, f: fn(&mut [T]) -> Result<(), Error>) -> (usize, f64) {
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
        f(&mut y).unwrap();
        let oracle = if weights { &s.w } else { &s.x };
        for (yj, oj) in y.iter().zip(oracle) {
            keep(&mut max, (yj.to_f64() - oj).abs(), s.k * e);
        }
    }
    (rows, max)
}
type SlicePair<T> = fn(&[T], &mut [T]) -> Result<(), Error>;
fn coeff_pair<T: Float>(kind: &str, values_to_coeffs: bool, f: SlicePair<T>) -> (usize, f64) {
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
        f(&src, &mut y).unwrap();
        let (k, scale, oracle) = if values_to_coeffs {
            (r.k_vc, r.vscale, &r.coeffs)
        } else {
            (r.k_cv, r.csum, &r.values)
        };
        keep_slice(&mut max, &y, oracle, k * e * scale * (r.n as f64).sqrt());
    }
    (rows, max)
}
fn run_eval<T: Float>(unit_only: bool) -> (usize, f64) {
    let rows = if unit_only {
        replay_eval_unit::<T, _>(eval_series)
    } else {
        replay_eval_on::<T, _>(eval_series_on)
    };
    let (_file, table) = eval_rows::<T>();
    let e = eps::<T>();
    let mut max = 0.0;
    for r in &table {
        if unit_only && (r.a != -1.0 || r.b != 1.0) {
            continue;
        }
        let c: Vec<T> = r.coeffs.iter().copied().map(T::from_f64).collect();
        let y = if unit_only {
            eval_series(&c, T::from_f64(r.t)).unwrap()
        } else {
            let iv = Interval::new(T::from_f64(r.a), T::from_f64(r.b)).unwrap();
            eval_series_on(iv, &c, T::from_f64(r.t)).unwrap()
        };
        keep(&mut max, (y.to_f64() - r.o).abs(), r.k * e * r.bound_units);
    }
    (rows, max)
}
fn run_bary<T: Float>(kind: &str, f: impl Fn(&[T], T) -> Result<T, Error> + Copy) -> (usize, f64) {
    let rows = replay_barycentric::<T, _>(kind, f);
    let t = Table::read::<T>("interp");
    let ix = t.index();
    let e = eps::<T>();
    let mut max = 0.0;
    for r in t.rows.iter().filter(|r| r[ix["kind"]] == kind) {
        let v: Vec<T> = list_t(&r[ix["values"]]);
        let x = T::from_f64(num(&r[ix["x"]]));
        let y = f(&v, x).unwrap();
        keep(
            &mut max,
            (y.to_f64() - num(&r[ix["o"]])).abs(),
            num(&r[ix["k"]]) * e * num(&r[ix["lam"]]),
        );
    }
    (rows, max)
}
fn run_from_fn<T: Float>() -> (usize, f64) {
    let rows = replay_from_fn::<T, _>(|name, iv, c, w| from_fn(func::<T>(name), iv, c, w));
    let (_file, table) = coeff_rows::<T>("second");
    let e = eps::<T>();
    let mut max = 0.0;
    for r in &table {
        let mut c = vec![T::ZERO; r.n];
        let mut w = vec![T::ZERO; r.n];
        from_fn(func::<T>(&r.function), r.interval::<T>(), &mut c, &mut w).unwrap();
        let bound = r.k_f * e * (r.vscale + r.dscale) * (r.n as f64).sqrt();
        keep_slice(&mut max, &c, &r.coeffs, bound);
    }
    (rows, max)
}
fn run_adaptive<T: Float>() -> (usize, f64) {
    let rows = replay_adaptive::<T>(&|f, iv, tol, coeffs, work| {
        from_fn_adaptive(f, iv, tol, coeffs, work)
    });
    let t = Table::read::<T>("adaptive");
    let ix = t.index();
    let mut max = 0.0;
    for r in &t.rows {
        if r[ix["error"]] != "-" {
            continue;
        }
        let iv = ends::<T>(&r[ix["a"]], &r[ix["b"]]);
        let tol = T::from_f64(num(&r[ix["tol"]]));
        let (nc, nw) = match r[ix["cap"]].split_once('/') {
            Some((c, w)) => (c.parse().unwrap(), w.parse().unwrap()),
            None => (r[ix["cap"]].parse().unwrap(), r[ix["cap"]].parse().unwrap()),
        };
        let mut coeffs = vec![T::ZERO; nc];
        let mut work = vec![T::ZERO; nw];
        let len = from_fn_adaptive(
            func::<T>(&r[ix["function"]]),
            iv,
            tol,
            &mut coeffs,
            &mut work,
        )
        .unwrap();
        let bound = num(&r[ix["bound"]]);
        for (tp, ft) in list(&r[ix["ts"]]).into_iter().zip(list(&r[ix["fts"]])) {
            let y = eval_series_on(iv, &coeffs[..len], T::from_f64(tp)).unwrap();
            keep(&mut max, (y.to_f64() - ft).abs(), bound);
        }
    }
    (rows, max)
}
fn run_calculus<T: Float>(op: &str) -> (usize, f64) {
    let rows = match op {
        "derivative" => replay_derivative::<T, _>(derivative),
        "integral" => replay_integral::<T, _>(integral),
        _ => replay_definite::<T, _>(definite_integral),
    };
    let t = Table::read::<T>("calculus");
    let ix = t.index();
    let mut max = 0.0;
    for r in t.rows.iter().filter(|r| r[ix["op"]] == op) {
        let iv = ends::<T>(&r[ix["a"]], &r[ix["b"]]);
        let c: Vec<T> = list_t(&r[ix["coeffs"]]);
        let mut y = vec![T::ZERO; c.len() + usize::from(op == "integral")];
        match op {
            "derivative" => derivative(iv, &c, &mut y).unwrap(),
            "integral" => integral(iv, &c, &mut y).unwrap(),
            _ => y = vec![definite_integral(iv, &c).unwrap()],
        }
        let bound = num(&r[ix["k"]]) * num(&r[ix["unit"]]);
        keep_slice(&mut max, &y, &list(&r[ix["o"]]), bound);
    }
    (rows, max)
}
fn run_alg<T: Float>(op: &str, add: bool) -> (usize, f64) {
    let rows = if add {
        replay_add::<T, _>(series_add)
    } else {
        replay_multiply::<T, _>(series_multiply)
    };
    let t = Table::read::<T>("algebra");
    let ix = t.index();
    let mut max = 0.0;
    for r in t.rows.iter().filter(|r| r[ix["op"]] == op) {
        let a: Vec<T> = list_t(&r[ix["a"]]);
        let b: Vec<T> = list_t(&r[ix["b"]]);
        let mut y = vec![T::ZERO; r[ix["out_len"]].parse().unwrap()];
        if add {
            series_add(&a, &b, &mut y).unwrap();
        } else {
            series_multiply(&a, &b, &mut y).unwrap();
        }
        let bound = num(&r[ix["k"]]) * num(&r[ix["unit"]]);
        keep_slice(&mut max, &y, &list(&r[ix["o"]]), bound);
    }
    (rows, max)
}
fn run_eigen<T: Float>() -> (usize, f64) {
    let rows = replay_eigen::<T, _>(hessenberg_eigenvalues);
    let t = Table::read::<T>("eigen");
    let ix = t.index();
    let mut max = 0.0;
    for r in &t.rows {
        let n: usize = r[ix["n"]].parse().unwrap();
        let mut h: Vec<T> = list_t(&r[ix["h"]]);
        let ore = list(&r[ix["re"]]);
        let oim = list(&r[ix["im"]]);
        let units = list(&r[ix["units"]]);
        let k = num(&r[ix["k"]]);
        let mut re = vec![T::ZERO; n];
        let mut im = vec![T::ZERO; n];
        hessenberg_eigenvalues(&mut h, n, &mut re, &mut im).unwrap();
        let distance =
            |j: usize, i: usize| (re[j].to_f64() - ore[i]).hypot(im[j].to_f64() - oim[i]);
        let mut used = vec![false; n];
        for (i, unit) in units.iter().enumerate() {
            let best = (0..n)
                .filter(|&j| !used[j])
                .min_by(|&p, &q| distance(p, i).total_cmp(&distance(q, i)))
                .unwrap();
            used[best] = true;
            let d = distance(best, i);
            keep(&mut max, d, k * unit);
        }
    }
    (rows, max)
}
fn run_roots<T: Float>() -> (usize, f64) {
    let rows = replay_roots::<T, _>(roots);
    let t = Table::read::<T>("roots");
    let ix = t.index();
    let mut max = 0.0;
    for r in &t.rows {
        if r[ix["error"]] != "-" {
            continue;
        }
        let iv = ends::<T>(&r[ix["a"]], &r[ix["b"]]);
        let c: Vec<T> = list_t(&r[ix["coeffs"]]);
        let d: usize = r[ix["deg"]].parse().unwrap();
        let mut out = vec![T::ZERO; d];
        let mut work = vec![T::ZERO; roots_work_len(d)];
        let found = roots(iv, &c, &mut out, &mut work).unwrap();
        let count: usize = r[ix["count"]].parse().unwrap();
        assert_eq!(found, count);
        let (want, units) = (list(&r[ix["roots"]]), list(&r[ix["units"]]));
        let k = num(&r[ix["k"]]);
        for i in 0..found {
            keep(&mut max, (out[i].to_f64() - want[i]).abs(), k * units[i]);
        }
    }
    (rows, max)
}
