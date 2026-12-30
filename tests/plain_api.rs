//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_cheb::remez::{MinimaxOptions, minimax, minimax_weighted, minimax_work_len};
use ricemath_cheb::transform::{
    coeffs_to_values_fast, coeffs_to_values_first_fast, fast_work_len, values_first_to_coeffs_fast,
    values_to_coeffs_fast,
};
use ricemath_cheb::uncertainty::{
    amplitude_phase, coeffs_to_values_u, eval_series_u, values_to_coeffs_u,
};
use ricemath_cheb::{Interval, *};
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

/// Runs a call that fills `out` and uses `work`, and returns the result and `out`.
fn with2<T: Clone, R>(
    out: &[T],
    work: &[T],
    call: impl FnOnce(&mut [T], &mut [T]) -> R,
) -> (R, Vec<T>) {
    let (mut out, mut work) = (out.to_vec(), work.to_vec());
    (call(&mut out, &mut work), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

const C: [f64; 5] = [0.7, -1.3, 0.45, 0.21, -0.083];
const D: [f64; 3] = [1.1, 0.37, -0.29];
const V: [f64; 6] = [0.31, 1.7, -0.62, 2.3, 0.093, -1.4];
const S: [f64; 5] = [0.01, 0.02, 0.013, 0.007, 0.03];

fn iv() -> Interval<f64> {
    Interval::new(-1.3, 2.7).unwrap()
}

fn point_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.0; 7], |o| chebyshev_points_first(o));
        with(&[0.0; 7], |o| chebyshev_points_second(o));
        with(&[0.0_f32; 5], |o| chebyshev_points_first(o));
        with(&[0.0_f32; 5], |o| chebyshev_points_second(o));
        with(&[0.0; 6], |o| barycentric_weights_first(o));
        with(&[0.0; 6], |o| barycentric_weights_second(o));
        with(&[0.0_f32; 6], |o| barycentric_weights_second(o));
        with(&[0.0; 7], |o| calculus::clenshaw_curtis_weights(o));
        with(&[0.0; 7], |o| calculus::fejer_weights(o));
        with(&[0.0_f32; 7], |o| calculus::fejer_weights(o));
        Interval::new(-1.3, 2.7);
        Interval::<f64>::unit();
        iv().a();
        iv().b();
        iv().mid();
        iv().half_width();
        iv().from_unit(0.37);
        iv().to_unit(1.234);
        Interval::new(-1.3_f32, 2.7).map(|i| (i.mid(), i.half_width(), i.from_unit(0.37), i.to_unit(1.234)));
    }
    .to_vec()
}

fn transform_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.0; 6], |o| values_to_coeffs(&V, o));
        with(&[0.0; 6], |o| values_first_to_coeffs(&V, o));
        with(&[0.0; 6], |o| coeffs_to_values(&V, o));
        with(&[0.0; 6], |o| coeffs_to_values_first(&V, o));
        with(&[0.0_f32; 3], |o| values_to_coeffs(&[0.31_f32, 1.7, -0.62], o));
        with(&[0.0_f32; 3], |o| coeffs_to_values_first(&[0.31_f32, 1.7, -0.62], o));
        fast_work_len::<f64>(6);
        with2(&[0.0; 6], &[0.0; 256], |o, w| values_to_coeffs_fast(&V, o, w));
        with2(&[0.0; 6], &[0.0; 256], |o, w| values_first_to_coeffs_fast(&V, o, w));
        with2(&[0.0; 6], &[0.0; 256], |o, w| coeffs_to_values_fast(&V, o, w));
        with2(&[0.0; 6], &[0.0; 256], |o, w| coeffs_to_values_first_fast(&V, o, w));
        with2(&[0.0_f32; 6], &[0.0_f32; 256], |o, w| values_to_coeffs_fast(&[0.31_f32, 1.7, -0.62, 2.3, 0.093, -1.4], o, w));
        {
            let mut c = [0.0; 6];
            let mut cs = [0.0; 6];
            (values_to_coeffs_u(&V, &[0.01; 6], &mut c, &mut cs), c, cs)
        };
        {
            let mut v = [0.0; 6];
            let mut vs = [0.0; 6];
            (coeffs_to_values_u(&V, &[0.01, 0.02, 0.03, 0.01, 0.02, 0.04], &mut v, &mut vs), v, vs)
        };
        eval_series_u(&C, &S, 0.321);
        eval_series_u(&[0.7_f32, -1.3, 0.45], &[0.01_f32, 0.02, 0.013], 0.321);
        amplitude_phase(1.37, 0.05, -0.81, 0.07);
        amplitude_phase(1.37_f32, 0.05, -0.81, 0.07);
    }
    .to_vec()
}

fn eval_calls() -> Vec<(&'static str, String)> {
    pins! {
        eval_series(&C, 0.321);
        eval_series(&C, -0.987);
        eval_series(&[0.7_f32, -1.3, 0.45], 0.321);
        eval_series_on(iv(), &C, 1.234);
        barycentric_eval(&V, 0.123);
        barycentric_eval_first(&V, -0.456);
        barycentric_eval(&[0.31_f32, 1.7, -0.62], 0.123);
        barycentric::barycentric_derivative(&V, 0.123);
        barycentric::barycentric_derivative_first(&V, -0.456);
        barycentric::barycentric_derivative(&[0.31_f32, 1.7, -0.62], 0.123);
        with(&[0.0; 5], |o| derivative(iv(), &C, o));
        with(&[0.0; 6], |o| integral(iv(), &C, o));
        definite_integral(iv(), &C);
        definite_integral(Interval::new(0.1_f32, 0.9).unwrap(), &[0.7_f32, -1.3, 0.45]);
        calculus::derivative_at(iv(), &C, 0.77);
        with(&[0.0; 5], |o| calculus::derivative_n(iv(), &C, 2, o));
        calculus::integral_between(iv(), &C, -0.5, 1.9);
    }
    .to_vec()
}

fn algebra_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.0; 5], |o| series_add(&C, &D, o));
        with(&[0.0; 7], |o| series_multiply(&C, &D, o));
        with(&[0.0_f32; 3], |o| series_multiply(&[0.7_f32, -1.3], &[1.1_f32, 0.37], o));
        with(&[0.0; 6], |o| algebra::series_multiply_x(&C, o));
        with(&[0.0; 5], |o| algebra::series_from_monomial(&C, o));
        with2(&[0.0; 5], &[0.0; 10], |o, w| algebra::series_to_monomial(&C, o, w));
        with2(&[0.0; 9], &[0.0; 64], |o, w| construct::series_quotient(&C, &[1.5, 0.2], o, w));
        with2(&[0.0; 9], &[0.0; 64], |o, w| construct::series_compose(&D, &[0.3, 0.4], o, w));
    }
    .to_vec()
}

fn build_calls() -> Vec<(&'static str, String)> {
    pins! {
        with2(&[0.0; 12], &[0.0; 12], |o, w| from_fn(|t| (t * 1.3).sin() + 0.2 * t, iv(), o, w));
        with2(&[0.0_f32; 8], &[0.0_f32; 8], |o, w| from_fn(|t: f32| (t * 1.3).sin() + 0.2 * t, Interval::new(-1.3_f32, 2.7).unwrap(), o, w));
        {
            let mut c = [0.0; 129];
            let mut w = [0.0; 129];
            let r = from_fn_adaptive(|t: f64| (t * 0.9).cos() * 1.7, iv(), 1e-9, &mut c, &mut w);
            (r, c)
        };
        {
            let mut c = [0.0_f32; 129];
            let mut w = [0.0_f32; 129];
            let r = from_fn_adaptive(|t: f32| (t * 0.9).cos() * 1.7, Interval::new(-1.3_f32, 2.7).unwrap(), 1e-4, &mut c, &mut w);
            (r, c)
        };
    }
    .to_vec()
}

fn root_calls() -> Vec<(&'static str, String)> {
    pins! {
        {
            let mut h = [1.3, -0.4, 0.2, 0.9, 0.7, 0.35, -0.5, 0.15, 0.62, 1.1, 0.8, -0.3, 0.45, 0.25, 0.6, 0.05];
            let (mut re, mut im) = ([0.0; 4], [0.0; 4]);
            let r = hessenberg_eigenvalues(&mut h, 4, &mut re, &mut im);
            (r, re, im)
        };
        {
            let mut out = [0.0; 4];
            let mut work = [0.0; 64];
            let r = roots(iv(), &[0.37, -0.81, 0.6, 0.29], &mut out, &mut work);
            (r, out)
        };
        {
            let mut work = [0.0; 64];
            roots::series_extrema(iv(), &C, &mut work)
        };
        minimax_work_len(4);
        {
            let mut c = [0.0; 5];
            let mut w = [0.0; 64];
            let r = minimax(|x: f64| x.exp(), -0.7, 1.1, 4, MinimaxOptions::default(), &mut c, &mut w);
            (r, c)
        };
        {
            let mut c = [0.0; 4];
            let mut w = [0.0; 64];
            let r = minimax_weighted(|x: f64| x.exp(), |x| 1.0 + 0.3 * x * x, iv(), 3, MinimaxOptions::default(), &mut c, &mut w);
            (r, c)
        };
        {
            let mut c = [0.0_f32; 4];
            let mut w = [0.0_f32; 64];
            let r = minimax(|x: f32| x.exp(), -0.7, 1.1, 3, MinimaxOptions::default(), &mut c, &mut w);
            (r, c)
        };
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let all = [
        point_calls(),
        transform_calls(),
        eval_calls(),
        algebra_calls(),
        build_calls(),
        root_calls(),
    ];
    for (call, result) in all.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}

// not here: error_kind: C header helper that maps an error to a number; it has no Rust function.
// not here: error_kind_name: C header helper that gives a text; it has no Rust function.
// not here: status_name: C header helper that gives a text; it has no Rust function.
// not here: version: C header helper that gives the version text (the constant VERSION).
