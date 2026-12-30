//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_cheb::remez::{MinimaxOptions, minimax, minimax_weighted, minimax_work_len};
use ricemath_cheb::transform::{
    coeffs_to_values_fast, coeffs_to_values_first_fast, fast_work_len, values_first_to_coeffs_fast,
    values_to_coeffs_fast,
};
use ricemath_cheb::uncertainty::{
    amplitude_phase, coeffs_to_values_u, eval_series_u, values_to_coeffs_u,
};
use ricemath_cheb::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// The second form of `run`, for a function with no error type: it returns a plain number. Its documentation
/// says that NaN in gives NaN out (plain arithmetic), so NaN is permitted for these functions only. A panic is not.
fn run_plain(name: &str, a: &[f64], call: impl FnOnce() -> f64) {
    let result = catch_unwind(AssertUnwindSafe(call));
    assert!(result.is_ok(), "panic in {name}{a:?}");
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

/// Like `sweep`, for a function that returns a plain number (see `run_plain`).
fn sweep_plain<const N: usize>(name: &str, good: [f64; N], call: impl Fn([f64; N]) -> f64) {
    for i in 0..N {
        for x in SPECIAL {
            let mut a = good;
            a[i] = x;
            run_plain(name, &a, || call(a));
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn points_weights_and_intervals() {
    sweeps! {
        // name(argument = good value, ...) => call;
        new(a = -1.0, b = 2.0) => Interval::new(a, b);
        a(x = -1.0, y = 2.0) => Interval::new(x, y).map(Interval::a);
        b(x = -1.0, y = 2.0) => Interval::new(x, y).map(Interval::b);
        mid(x = -1.0, y = 2.0) => Interval::new(x, y).map(Interval::mid);
        half_width(x = -1.0, y = 2.0) => Interval::new(x, y).map(Interval::half_width);
    }
}

#[test]
fn the_plain_maps_of_an_interval() {
    sweep_plain("unit", [0.5], |[x]| Interval::<f64>::unit().from_unit(x));
    sweep_plain("from_unit", [-1.0, 2.0, 0.5], |[a, b, u]| {
        Interval::new(a, b).map_or(0.0, |i| i.from_unit(u))
    });
    sweep_plain("to_unit", [-1.0, 2.0, 0.5], |[a, b, t]| {
        Interval::new(a, b).map_or(0.0, |i| i.to_unit(t))
    });
}

#[test]
fn transforms_and_evaluation() {
    sweeps! {
        values_to_coeffs(a = 1.0, b = 2.0, c = 0.5) => { let mut o = [0.0; 3]; values_to_coeffs(&[a, b, c], &mut o).map(|()| o) };
        values_first_to_coeffs(a = 1.0, b = 2.0, c = 0.5) => { let mut o = [0.0; 3]; values_first_to_coeffs(&[a, b, c], &mut o).map(|()| o) };
        coeffs_to_values(a = 1.0, b = 2.0, c = 0.5) => { let mut o = [0.0; 3]; coeffs_to_values(&[a, b, c], &mut o).map(|()| o) };
        coeffs_to_values_first(a = 1.0, b = 2.0, c = 0.5) => { let mut o = [0.0; 3]; coeffs_to_values_first(&[a, b, c], &mut o).map(|()| o) };
        values_to_coeffs_fast(a = 1.0, b = 2.0, c = 0.5) => { let mut o = [0.0; 3]; values_to_coeffs_fast(&[a, b, c], &mut o, &mut [0.0; 256]).map(|()| o) };
        values_first_to_coeffs_fast(a = 1.0, b = 2.0, c = 0.5) => { let mut o = [0.0; 3]; values_first_to_coeffs_fast(&[a, b, c], &mut o, &mut [0.0; 256]).map(|()| o) };
        coeffs_to_values_fast(a = 1.0, b = 2.0, c = 0.5) => { let mut o = [0.0; 3]; coeffs_to_values_fast(&[a, b, c], &mut o, &mut [0.0; 256]).map(|()| o) };
        coeffs_to_values_first_fast(a = 1.0, b = 2.0, c = 0.5) => { let mut o = [0.0; 3]; coeffs_to_values_first_fast(&[a, b, c], &mut o, &mut [0.0; 256]).map(|()| o) };
        values_to_coeffs_u(a = 1.0, b = 2.0, s = 0.1) => { let (mut o, mut p) = ([0.0; 2], [0.0; 2]); values_to_coeffs_u(&[a, b], &[s, s], &mut o, &mut p).map(|()| (o, p)) };
        coeffs_to_values_u(a = 1.0, b = 2.0, s = 0.1) => { let (mut o, mut p) = ([0.0; 2], [0.0; 2]); coeffs_to_values_u(&[a, b], &[s, s], &mut o, &mut p).map(|()| (o, p)) };
        eval_series_u(a = 1.0, b = 2.0, s = 0.1, x = 0.3) => eval_series_u(&[a, b], &[s, s], x);
        amplitude_phase(a = 1.0, b = 0.1, c = 2.0, d = 0.1) => amplitude_phase(a, b, c, d);
        eval_series(a = 1.0, b = 2.0, x = 0.3) => eval_series(&[a, b], x);
        eval_series_on(a = 1.0, b = 2.0, t = 0.3, l = -1.0, h = 2.0) => Interval::new(l, h).and_then(|i| eval_series_on(i, &[a, b], t));
        barycentric_eval(a = 1.0, b = 2.0, x = 0.3) => barycentric_eval(&[a, b], x);
        barycentric_eval_first(a = 1.0, b = 2.0, x = 0.3) => barycentric_eval_first(&[a, b], x);
        barycentric_derivative(a = 1.0, b = 2.0, x = 0.3) => barycentric::barycentric_derivative(&[a, b], x);
        barycentric_derivative_first(a = 1.0, b = 2.0, x = 0.3) => barycentric::barycentric_derivative_first(&[a, b], x);
    }
}

#[test]
fn calculus_and_algebra() {
    sweeps! {
        derivative(a = 1.0, b = 2.0, c = 0.5, l = -1.0, h = 2.0) => Interval::new(l, h).and_then(|i| { let mut o = [0.0; 3]; derivative(i, &[a, b, c], &mut o).map(|()| o) });
        integral(a = 1.0, b = 2.0, c = 0.5, l = -1.0, h = 2.0) => Interval::new(l, h).and_then(|i| { let mut o = [0.0; 4]; integral(i, &[a, b, c], &mut o).map(|()| o) });
        definite_integral(a = 1.0, b = 2.0, c = 0.5, l = -1.0, h = 2.0) => Interval::new(l, h).and_then(|i| definite_integral(i, &[a, b, c]));
        derivative_at(a = 1.0, b = 2.0, c = 0.5, t = 0.2, l = -1.0, h = 2.0) => Interval::new(l, h).and_then(|i| calculus::derivative_at(i, &[a, b, c], t));
        derivative_n(a = 1.0, b = 2.0, c = 0.5, l = -1.0, h = 2.0) => Interval::new(l, h).and_then(|i| { let mut o = [0.0; 3]; calculus::derivative_n(i, &[a, b, c], 2, &mut o).map(|()| o) });
        integral_between(a = 1.0, b = 2.0, u = -0.5, v = 0.7, l = -1.0, h = 2.0) => Interval::new(l, h).and_then(|i| calculus::integral_between(i, &[a, b], u, v));
        series_add(a = 1.0, b = 2.0, c = 0.5) => { let mut o = [0.0; 2]; series_add(&[a, b], &[c], &mut o).map(|()| o) };
        series_multiply(a = 1.0, b = 2.0, c = 0.5) => { let mut o = [0.0; 3]; series_multiply(&[a, b], &[c, a], &mut o).map(|()| o) };
        series_multiply_x(a = 1.0, b = 2.0) => { let mut o = [0.0; 3]; algebra::series_multiply_x(&[a, b], &mut o).map(|()| o) };
        series_from_monomial(a = 1.0, b = 2.0, c = 0.5) => { let mut o = [0.0; 3]; algebra::series_from_monomial(&[a, b, c], &mut o).map(|()| o) };
        series_to_monomial(a = 1.0, b = 2.0, c = 0.5) => { let (mut o, mut w) = ([0.0; 3], [0.0; 6]); algebra::series_to_monomial(&[a, b, c], &mut o, &mut w).map(|()| o) };
        series_quotient(a = 1.0, b = 2.0, c = 4.0) => { let (mut o, mut w) = ([0.0; 4], [0.0; 32]); construct::series_quotient(&[a, b], &[c, 0.5], &mut o, &mut w).map(|()| o) };
        series_compose(a = 1.0, b = 2.0, c = 0.3) => { let (mut o, mut w) = ([0.0; 4], [0.0; 32]); construct::series_compose(&[a, b], &[c, 0.2], &mut o, &mut w).map(|()| o) };
    }
}

#[test]
fn construction_roots_and_remez() {
    sweeps! {
        from_fn(l = -1.0, h = 2.0, k = 1.5) => Interval::new(l, h).and_then(|i| { let (mut o, mut w) = ([0.0; 6], [0.0; 6]); from_fn(|t| k * t, i, &mut o, &mut w).map(|()| o) });
        from_fn_adaptive(l = -1.0, h = 2.0, tol = 1e-8) => Interval::new(l, h).and_then(|i| { let (mut o, mut w) = ([0.0; 65], [0.0; 65]); from_fn_adaptive(f64::cos, i, tol, &mut o, &mut w).map(|n| (n, o)) });
        hessenberg_eigenvalues(a = 1.0, b = 2.0, c = 0.5, d = -1.0) => { let (mut re, mut im) = ([0.0; 2], [0.0; 2]); hessenberg_eigenvalues(&mut [a, b, c, d], 2, &mut re, &mut im).map(|()| (re, im)) };
        roots(a = 0.1, b = 2.0, c = 0.5, l = -1.0, h = 2.0) => Interval::new(l, h).and_then(|i| { let (mut o, mut w) = ([0.0; 3], [0.0; 32]); roots(i, &[a, b, c], &mut o, &mut w).map(|n| (n, o)) });
        series_extrema(a = 0.1, b = 2.0, c = 0.5, l = -1.0, h = 2.0) => Interval::new(l, h).and_then(|i| { let mut w = [0.0; 32]; roots::series_extrema(i, &[a, b, c], &mut w) });
        minimax(a = -1.0, b = 1.0, t = 1e-3) => { let (mut o, mut w) = ([0.0; 3], [0.0; 64]); minimax(f64::exp, a, b, 2, MinimaxOptions { tol: t, max_iter: 30 }, &mut o, &mut w).map(|m| (m, o)) };
        minimax_weighted(a = -1.0, b = 1.0, k = 1.0) => Interval::new(a, b).and_then(|i| { let (mut o, mut w) = ([0.0; 3], [0.0; 64]); minimax_weighted(f64::exp, |x| k + x * x, i, 2, MinimaxOptions::default(), &mut o, &mut w).map(|m| (m, o)) });
    }
}

#[test]
fn closures_that_give_a_bad_number() {
    for bad in SPECIAL {
        let iv = Interval::new(-1.0, 2.0).unwrap();
        run("from_fn", &[bad], || {
            let (mut o, mut w) = ([0.0; 6], [0.0; 6]);
            from_fn(|_| bad, iv, &mut o, &mut w).map(|()| o)
        });
        run("from_fn_adaptive", &[bad], || {
            let (mut o, mut w) = ([0.0; 65], [0.0; 65]);
            from_fn_adaptive(|_| bad, iv, 1e-8, &mut o, &mut w).map(|n| (n, o))
        });
        run("minimax", &[bad], || {
            let (mut o, mut w) = ([0.0; 3], [0.0; 64]);
            minimax(
                |_| bad,
                -1.0,
                1.0,
                2,
                MinimaxOptions::default(),
                &mut o,
                &mut w,
            )
            .map(|m| (m, o))
        });
        run("minimax_weighted", &[bad], || {
            let (mut o, mut w) = ([0.0; 3], [0.0; 64]);
            minimax_weighted(
                f64::exp,
                |_| bad,
                iv,
                2,
                MinimaxOptions::default(),
                &mut o,
                &mut w,
            )
            .map(|m| (m, o))
        });
    }
}

/// A small index as a number.
fn real(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Whole numbers: 0, -1 (as the largest), and the smallest and largest values.
const WHOLE: [usize; 6] = [0, 1, 2, usize::MAX, usize::MAX - 1, usize::MAX / 2];

#[test]
fn whole_number_arguments() {
    for n in WHOLE {
        let a = [real(n)];
        run("fast_work_len", &a, || fast_work_len::<f64>(n));
        run("minimax_work_len", &a, || minimax_work_len(n));
        run("derivative_n", &a, || {
            let mut o = [0.0; 3];
            calculus::derivative_n(Interval::unit(), &[1.0, 2.0, 0.5], n, &mut o).map(|()| o)
        });
        run("hessenberg_eigenvalues", &a, || {
            let (mut re, mut im) = ([0.0; 2], [0.0; 2]);
            hessenberg_eigenvalues(&mut [1.0, 2.0, 0.5, -1.0], n, &mut re, &mut im)
                .map(|()| (re, im))
        });
        run("minimax", &a, || {
            let (mut o, mut w) = ([0.0; 3], [0.0; 64]);
            minimax(
                f64::exp,
                -1.0,
                1.0,
                n,
                MinimaxOptions {
                    tol: 1e-3,
                    max_iter: n,
                },
                &mut o,
                &mut w,
            )
            .map(|m| (m, o))
        });
        run("minimax_weighted", &a, || {
            let (mut o, mut w) = ([0.0; 3], [0.0; 64]);
            minimax_weighted(
                f64::exp,
                |_| 1.0,
                Interval::unit(),
                n,
                MinimaxOptions::default(),
                &mut o,
                &mut w,
            )
            .map(|m| (m, o))
        });
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    for n in [0_usize, 1, 2, 5, 7, 300] {
        let v = vec![0.5; n];
        let o = vec![0.0; n];
        let mut p = vec![0.0; 3];
        let mut w = vec![0.0; 2];
        let iv = Interval::unit();
        let a = [real(n)];
        run("chebyshev_points_first", &a, || {
            chebyshev_points_first(&mut o.clone()).map(|()| 0)
        });
        run("chebyshev_points_second", &a, || {
            chebyshev_points_second(&mut o.clone()).map(|()| 0)
        });
        run("barycentric_weights_first", &a, || {
            barycentric_weights_first(&mut o.clone()).map(|()| 0)
        });
        run("barycentric_weights_second", &a, || {
            barycentric_weights_second(&mut o.clone()).map(|()| 0)
        });
        run("clenshaw_curtis_weights", &a, || {
            calculus::clenshaw_curtis_weights(&mut o.clone()).map(|()| 0)
        });
        run("fejer_weights", &a, || {
            calculus::fejer_weights(&mut o.clone()).map(|()| 0)
        });
        run("values_to_coeffs", &a, || values_to_coeffs(&v, &mut p));
        run("values_first_to_coeffs", &a, || {
            values_first_to_coeffs(&v, &mut p)
        });
        run("coeffs_to_values", &a, || coeffs_to_values(&v, &mut p));
        run("coeffs_to_values_first", &a, || {
            coeffs_to_values_first(&v, &mut p)
        });
        run("values_to_coeffs_fast", &a, || {
            values_to_coeffs_fast(&v, &mut o.clone(), &mut w)
        });
        run("values_first_to_coeffs_fast", &a, || {
            values_first_to_coeffs_fast(&v, &mut p, &mut w)
        });
        run("coeffs_to_values_fast", &a, || {
            coeffs_to_values_fast(&v, &mut p, &mut w)
        });
        run("coeffs_to_values_first_fast", &a, || {
            coeffs_to_values_first_fast(&v, &mut o.clone(), &mut w)
        });
        run("values_to_coeffs_u", &a, || {
            values_to_coeffs_u(&v, &p, &mut o.clone(), &mut p.clone())
        });
        run("coeffs_to_values_u", &a, || {
            coeffs_to_values_u(&v, &p, &mut o.clone(), &mut p.clone())
        });
        run("eval_series_u", &a, || eval_series_u(&v, &p, 0.3));
        run("eval_series", &a, || eval_series(&v, 0.3));
        run("eval_series_on", &a, || eval_series_on(iv, &v, 0.3));
        run("barycentric_eval", &a, || barycentric_eval(&v, 0.3));
        run("barycentric_eval_first", &a, || {
            barycentric_eval_first(&v, 0.3)
        });
        run("barycentric_derivative", &a, || {
            barycentric::barycentric_derivative(&v, 0.3)
        });
        run("barycentric_derivative_first", &a, || {
            barycentric::barycentric_derivative_first(&v, 0.3)
        });
    }
}

#[test]
fn empty_lists_and_wrong_lengths_in_calculus_and_algebra() {
    for n in [0_usize, 1, 2, 5, 7, 300] {
        let v = vec![0.5; n];
        let o = vec![0.0; n];
        let mut p = vec![0.0; 3];
        let mut w = vec![0.0; 2];
        let iv = Interval::unit();
        let a = [real(n)];
        run("derivative", &a, || derivative(iv, &v, &mut p));
        run("integral", &a, || integral(iv, &v, &mut p));
        run("definite_integral", &a, || definite_integral(iv, &v));
        run("derivative_at", &a, || calculus::derivative_at(iv, &v, 0.3));
        run("derivative_n", &a, || {
            calculus::derivative_n(iv, &v, 1, &mut p)
        });
        run("integral_between", &a, || {
            calculus::integral_between(iv, &v, 0.1, 0.3)
        });
        run("series_add", &a, || series_add(&v, &p, &mut o.clone()));
        run("series_multiply", &a, || series_multiply(&v, &p, &mut w));
        run("series_multiply_x", &a, || {
            algebra::series_multiply_x(&v, &mut p)
        });
        run("series_from_monomial", &a, || {
            algebra::series_from_monomial(&v, &mut p)
        });
        run("series_to_monomial", &a, || {
            algebra::series_to_monomial(&v, &mut p, &mut w)
        });
        run("series_quotient", &a, || {
            construct::series_quotient(&v, &p, &mut o.clone(), &mut w)
        });
        run("series_compose", &a, || {
            construct::series_compose(&v, &p, &mut o.clone(), &mut w)
        });
        run("from_fn", &a, || from_fn(|t| t, iv, &mut o.clone(), &mut w));
        run("from_fn_adaptive", &a, || {
            from_fn_adaptive(|t| t, iv, 1e-8, &mut o.clone(), &mut w)
        });
        run("hessenberg_eigenvalues", &a, || {
            hessenberg_eigenvalues(&mut v.clone(), 2, &mut p, &mut w)
        });
        run("roots", &a, || roots(iv, &v, &mut p, &mut w));
        run("series_extrema", &a, || {
            roots::series_extrema(iv, &v, &mut w)
        });
        run("minimax", &a, || {
            minimax(
                f64::exp,
                -1.0,
                1.0,
                2,
                MinimaxOptions::default(),
                &mut o.clone(),
                &mut w,
            )
        });
        run("minimax_weighted", &a, || {
            minimax_weighted(
                f64::exp,
                |_| 1.0,
                iv,
                2,
                MinimaxOptions::default(),
                &mut p,
                &mut w,
            )
        });
    }
}

// not here: error_kind: C header helper that maps an error to a number; it has no number input.
// not here: error_kind_name: C header helper that gives a text; it has no number input.
// not here: status_name: C header helper that gives a text; it has no number input.
// not here: version: C header helper that gives the version text; it has no input.
