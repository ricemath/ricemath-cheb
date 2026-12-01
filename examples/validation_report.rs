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

use ricemath_cheb::{
    Error, Float, Interval, barycentric_eval, barycentric_eval_first, barycentric_weights_first,
    barycentric_weights_second, chebyshev_points_first, chebyshev_points_second, coeffs_to_values,
    coeffs_to_values_first, definite_integral, derivative, eval_series, eval_series_on, from_fn,
    from_fn_adaptive, hessenberg_eigenvalues, integral, roots, series_add, series_multiply,
    values_first_to_coeffs, values_to_coeffs,
};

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

/// Routine order of the report: points, transforms, Clenshaw, barycentric, construction,
/// calculus, algebra, eigenvalues, roots. Types follow each routine, `f64` then `f32`.
const ROUTINES: [&str; 21] = [
    "chebyshev_points_first",
    "chebyshev_points_second",
    "values_to_coeffs",
    "coeffs_to_values",
    "values_first_to_coeffs",
    "coeffs_to_values_first",
    "eval_series",
    "eval_series_on",
    "barycentric_weights_second",
    "barycentric_weights_first",
    "barycentric_eval",
    "barycentric_eval_first",
    "from_fn",
    "from_fn_adaptive",
    "derivative",
    "integral",
    "definite_integral",
    "series_add",
    "series_multiply",
    "hessenberg_eigenvalues",
    "roots",
];

fn main() {
    let path = std::env::args().nth(1).expect("give the output path");
    let text = report();
    std::fs::write(&path, text).unwrap_or_else(|err| panic!("{path}: {err}"));
}

fn report() -> String {
    let mut lines = Vec::with_capacity(ROUTINES.len() * 2);
    for name in ROUTINES {
        emit(&mut lines, name, run::<f64>(name), run::<f32>(name));
    }
    format!("[\n{}\n]\n", lines.join(",\n"))
}

fn emit(lines: &mut Vec<String>, name: &str, f64s: (usize, f64), f32s: (usize, f64)) {
    for (ty, (rows, max)) in [("f64", f64s), ("f32", f32s)] {
        assert!(
            max.is_finite() && max >= 0.0,
            "{name} {ty}: route O error {max} is not finite and at least 0"
        );
        lines.push(format!(
            "{{\"routine\":\"{name}\",\"type\":\"{ty}\",\"rows\":{rows},\"max_route_o_units\":{max:.3e}}}"
        ));
    }
}

fn keep(max: &mut f64, err: f64, bound: f64) {
    let units = if bound == 0.0 { 0.0 } else { err / bound };
    if units > *max {
        *max = units;
    }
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

fn run<T: Float>(name: &str) -> (usize, f64) {
    match name {
        "chebyshev_points_first" => grid::<T>("first", false, chebyshev_points_first),
        "chebyshev_points_second" => grid::<T>("second", false, chebyshev_points_second),
        "values_to_coeffs" => coeff_pair::<T>("second", true, values_to_coeffs),
        "coeffs_to_values" => coeff_pair::<T>("second", false, coeffs_to_values),
        "values_first_to_coeffs" => coeff_pair::<T>("first", true, values_first_to_coeffs),
        "coeffs_to_values_first" => coeff_pair::<T>("first", false, coeffs_to_values_first),
        "eval_series" => run_eval::<T>(true),
        "eval_series_on" => run_eval::<T>(false),
        "barycentric_weights_second" => grid::<T>("second", true, barycentric_weights_second),
        "barycentric_weights_first" => grid::<T>("first", true, barycentric_weights_first),
        "barycentric_eval" => run_bary::<T>("second", barycentric_eval),
        "barycentric_eval_first" => run_bary::<T>("first", barycentric_eval_first),
        "from_fn" => run_from_fn::<T>(),
        "from_fn_adaptive" => run_adaptive::<T>(),
        "derivative" => run_calc_slice::<T>("derivative", |n| n, derivative),
        "integral" => run_calc_slice::<T>("integral", |n| n + 1, integral),
        "definite_integral" => run_definite::<T>(),
        "series_add" => run_alg::<T>("add", true),
        "series_multiply" => run_alg::<T>("multiply", false),
        "hessenberg_eigenvalues" => run_eigen::<T>(),
        "roots" => run_roots::<T>(),
        other => panic!("unknown routine {other}"),
    }
}

fn grid<T: Float>(
    kind: &str,
    weights: bool,
    f: impl Fn(&mut [T]) -> Result<(), Error> + Copy,
) -> (usize, f64) {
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

fn coeff_pair<T: Float>(
    kind: &str,
    values_to_coeffs: bool,
    f: impl Fn(&[T], &mut [T]) -> Result<(), Error> + Copy,
) -> (usize, f64) {
    let rows = if values_to_coeffs {
        replay_values_to_coeffs::<T, _>(kind, f)
    } else {
        replay_coeffs_to_values::<T, _>(kind, f)
    };
    let (_file, table) = coeff_rows::<T>(kind);
    let e = eps::<T>();
    let mut max = 0.0;
    for r in &table {
        let src_f64 = if values_to_coeffs {
            &r.values
        } else {
            &r.coeffs
        };
        let src: Vec<T> = src_f64.iter().copied().map(T::from_f64).collect();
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
            None => {
                let n: usize = r[ix["cap"]].parse().unwrap();
                (n, n)
            }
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

fn run_calc_slice<T: Float>(
    op: &str,
    out_len: fn(usize) -> usize,
    f: impl Fn(Interval<T>, &[T], &mut [T]) -> Result<(), Error> + Copy,
) -> (usize, f64) {
    let rows = match op {
        "derivative" => replay_derivative::<T, _>(f),
        _ => replay_integral::<T, _>(f),
    };
    let t = Table::read::<T>("calculus");
    let ix = t.index();
    let mut max = 0.0;
    for r in t.rows.iter().filter(|r| r[ix["op"]] == op) {
        let iv = ends::<T>(&r[ix["a"]], &r[ix["b"]]);
        let c: Vec<T> = list_t(&r[ix["coeffs"]]);
        let mut y = vec![T::ZERO; out_len(c.len())];
        f(iv, &c, &mut y).unwrap();
        keep_slice(
            &mut max,
            &y,
            &list(&r[ix["o"]]),
            num(&r[ix["k"]]) * num(&r[ix["unit"]]),
        );
    }
    (rows, max)
}

fn run_definite<T: Float>() -> (usize, f64) {
    let rows = replay_definite::<T, _>(definite_integral);
    let t = Table::read::<T>("calculus");
    let ix = t.index();
    let mut max = 0.0;
    for r in t.rows.iter().filter(|r| r[ix["op"]] == "definite_integral") {
        let iv = ends::<T>(&r[ix["a"]], &r[ix["b"]]);
        let c: Vec<T> = list_t(&r[ix["coeffs"]]);
        let y = definite_integral(iv, &c).unwrap();
        let o = list(&r[ix["o"]])[0];
        keep(
            &mut max,
            (y.to_f64() - o).abs(),
            num(&r[ix["k"]]) * num(&r[ix["unit"]]),
        );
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
        keep_slice(
            &mut max,
            &y,
            &list(&r[ix["o"]]),
            num(&r[ix["k"]]) * num(&r[ix["unit"]]),
        );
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
        let (ore, oim, units) = (
            list(&r[ix["re"]]),
            list(&r[ix["im"]]),
            list(&r[ix["units"]]),
        );
        let k = num(&r[ix["k"]]);
        let mut re = vec![T::ZERO; n];
        let mut im = vec![T::ZERO; n];
        hessenberg_eigenvalues(&mut h, n, &mut re, &mut im).unwrap();
        let got: Vec<(f64, f64)> = re
            .iter()
            .zip(&im)
            .map(|(a, b)| (a.to_f64(), b.to_f64()))
            .collect();
        let mut used = vec![false; n];
        for i in 0..n {
            let best = (0..n)
                .filter(|&j| !used[j])
                .min_by(|&p, &q| {
                    let dp = (got[p].0 - ore[i]).hypot(got[p].1 - oim[i]);
                    let dq = (got[q].0 - ore[i]).hypot(got[q].1 - oim[i]);
                    dp.total_cmp(&dq)
                })
                .unwrap();
            used[best] = true;
            let d = (got[best].0 - ore[i]).hypot(got[best].1 - oim[i]);
            keep(&mut max, d, k * units[i]);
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
