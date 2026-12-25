//! Tests of the minimax (Remez) routines. Reference values: `tests/data/remez.tsv`, made by
//! `tools/oracle/gen_remez.py` (mpmath; closed forms for `x^(n+1)` and `|x|`).
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::float_cmp,
    reason = "test code"
)]

use ricemath_cheb::remez::{MAX_DEGREE, MinimaxOptions, MinimaxStatus};
use ricemath_cheb::{
    Error, Interval, Minimax, eval_series_on, from_fn, minimax, minimax_weighted, minimax_work_len,
};

fn bound(s: &str) -> f64 {
    match s {
        "pi" => std::f64::consts::PI,
        "pi/2" => std::f64::consts::FRAC_PI_2,
        _ => s.parse().unwrap(),
    }
}

fn opts(tol: f64) -> MinimaxOptions<f64> {
    MinimaxOptions { tol, max_iter: 60 }
}

fn fit(f: impl FnMut(f64) -> f64, a: f64, b: f64, n: usize, tol: f64) -> (Vec<f64>, Minimax<f64>) {
    let mut c = vec![0.0; n + 1];
    let mut work = vec![0.0; minimax_work_len(n).unwrap()];
    let r = minimax(f, a, b, n, opts(tol), &mut c, &mut work).unwrap();
    (c, r)
}

/// Counts the alternating extreme points of `e` on a fine grid that reach `level`.
fn alternating(e: impl Fn(f64) -> f64, a: f64, b: f64, level: f64) -> usize {
    let mut count = 0;
    let mut last = 0.0_f64;
    for i in 0..=20_000 {
        let v = e(a + (b - a) * f64::from(i) / 20_000.0);
        if v.abs() >= level && (last == 0.0 || (v < 0.0) != (last < 0.0)) {
            count += 1;
            last = v;
        } else if v.abs() >= level && v.abs() > last.abs() {
            last = v;
        }
    }
    count
}

#[test]
fn oracle_rows() {
    let mut rows = 0;
    for line in include_str!("data/remez.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (a, b, n) = (bound(f[1]), bound(f[2]), f[3].parse::<usize>().unwrap());
        let e_ref: f64 = f[4].parse().unwrap();
        let expected: Vec<f64> = f[5]
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect();
        let iv = Interval::new(a, b).unwrap();
        let mut c = vec![0.0; n + 1];
        let mut work = vec![0.0; minimax_work_len(n).unwrap()];
        let r = match f[0] {
            "exp" => minimax(f64::exp, a, b, n, opts(1e-8), &mut c, &mut work),
            "sin" => minimax(f64::sin, a, b, n, opts(1e-8), &mut c, &mut work),
            "exp_rel" => minimax_weighted(
                f64::exp,
                |x| (-x).exp(),
                iv,
                n,
                opts(1e-8),
                &mut c,
                &mut work,
            ),
            "monomial" => {
                let p = i32::try_from(n + 1).unwrap();
                minimax(|x| x.powi(p), a, b, n, opts(1e-8), &mut c, &mut work)
            }
            "abs" => minimax(f64::abs, a, b, n, opts(1e-8), &mut c, &mut work),
            other => panic!("unknown row {other}"),
        }
        .unwrap();
        // the levelled error is a lower bound, the measured error an upper bound
        // the rounding level of the run (16 eps max |f|) is the floor of the stop rule
        let slack = 1e-8 * e_ref + 5e-14;
        assert!(r.levelled_error <= e_ref + slack, "{line}: {r:?}");
        assert!(r.max_error >= e_ref - slack, "{line}: {r:?}");
        assert!(
            (r.levelled_error - e_ref).abs() <= 2e-8 * e_ref + 5e-14,
            "{line}: {r:?}"
        );
        for (k, want) in expected.iter().enumerate() {
            assert!(
                (c[k] - want).abs() <= 1e-7 * e_ref + 5e-14,
                "{line}: c[{k}] {} vs {want}",
                c[k]
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 29);
}

#[test]
fn monomial_error_curve_is_chebyshev_polynomial() {
    for n in 0..=8_usize {
        let p = i32::try_from(n + 1).unwrap();
        let (c, _) = fit(|x| x.powi(p), -1.0, 1.0, n, 1e-9);
        let iv = Interval::new(-1.0, 1.0).unwrap();
        for i in 0..=200 {
            let x = -1.0 + f64::from(i) / 100.0;
            let err = eval_series_on(iv, &c, x).unwrap() - x.powi(p);
            let t = (f64::from(p) * x.acos()).cos() / 2.0_f64.powi(i32::try_from(n).unwrap());
            assert!(
                (err.abs() - t.abs()).abs()
                    <= 1e-7 * t.abs().max(2.0_f64.powi(-i32::try_from(n).unwrap())),
                "n {n} x {x}"
            );
        }
    }
}

#[test]
fn error_has_n_plus_2_alternating_extremes_and_beats_the_series() {
    for n in 1..=12_usize {
        let (c, r) = fit(f64::exp, -1.0, 1.0, n, 1e-4);
        let iv = Interval::new(-1.0, 1.0).unwrap();
        let err = |x: f64| eval_series_on(iv, &c, x).unwrap() - x.exp();
        let count = alternating(err, -1.0, 1.0, r.levelled_error * 0.8);
        assert!(count >= n + 2, "degree {n}: {count} extreme points");
        let mut s = vec![0.0; n + 1];
        from_fn(f64::exp, iv, &mut s, &mut vec![0.0; n + 1]).unwrap();
        let worst = |c: &[f64]| {
            (0..=4000)
                .map(|i| err_of(c, iv, -1.0 + f64::from(i) / 2000.0))
                .fold(0.0, f64::max)
        };
        assert!(r.max_error <= worst(&s) * (1.0 + 1e-12), "degree {n}");
        assert!(
            r.levelled_error <= r.max_error
                && r.max_error <= (1.0 + 1e-4) * r.levelled_error + 1e-13
        );
        assert_eq!(
            r.status == MinimaxStatus::Converged || r.status == MinimaxStatus::RoundingLimit,
            true
        );
    }
}

fn err_of(c: &[f64], iv: Interval<f64>, x: f64) -> f64 {
    (eval_series_on(iv, c, x).unwrap() - x.exp()).abs()
}

#[test]
fn abs_degree_2_and_degree_0_and_50() {
    let (c, r) = fit(f64::abs, -1.0, 1.0, 2, 1e-9);
    assert!((r.levelled_error - 0.125).abs() < 1e-9);
    assert!((c[0] - 0.625).abs() < 1e-8 && (c[2] - 0.5).abs() < 1e-8);
    // degree 0 of exp on [0, 1]: half of the range
    let (c, r) = fit(f64::exp, 0.0, 1.0, 0, 1e-9);
    assert!((r.levelled_error - (1.0_f64.exp() - 1.0) / 2.0).abs() < 1e-9);
    assert!((c[0] - (1.0_f64.exp() + 1.0) / 2.0).abs() < 1e-8);
    // degree 50 of a function with a rounding level above the error: stops at the limit
    let (_, r) = fit(f64::exp, -1.0, 1.0, MAX_DEGREE, 1e-3);
    assert_eq!(r.status, MinimaxStatus::RoundingLimit);
}

#[test]
fn f32_runs() {
    let mut c = [0.0_f32; 5];
    let mut work = vec![0.0_f32; minimax_work_len(4).unwrap()];
    let r = minimax(
        f32::exp,
        -1.0,
        1.0,
        4,
        MinimaxOptions::default(),
        &mut c,
        &mut work,
    )
    .unwrap();
    assert!((f64::from(r.levelled_error) - 0.000_546_667_6).abs() < 2e-6);
}

#[test]
fn invalid_inputs() {
    let mut c = [0.0_f64; 3];
    let mut work = vec![0.0; 100];
    let call =
        |a: f64, b: f64, deg: usize, o: MinimaxOptions<f64>, c: &mut [f64], w: &mut [f64]| {
            minimax(f64::exp, a, b, deg, o, c, w).unwrap_err()
        };
    let d = MinimaxOptions::default();
    assert_eq!(
        call(0.0, 1.0, 51, d, &mut c, &mut work),
        Error::TooLarge {
            name: "degree",
            value: 51,
            max: 50
        }
    );
    assert!(matches!(
        call(1.0, 1.0, 2, d, &mut c, &mut work),
        Error::InvalidInput { name: "b", .. }
    ));
    assert!(matches!(
        call(f64::NAN, 1.0, 2, d, &mut c, &mut work),
        Error::InvalidInput { name: "a", .. }
    ));
    assert!(matches!(
        call(
            0.0,
            1.0,
            2,
            MinimaxOptions {
                tol: 0.0,
                max_iter: 5
            },
            &mut c,
            &mut work
        ),
        Error::InvalidInput { name: "tol", .. }
    ));
    assert!(matches!(
        call(
            0.0,
            1.0,
            2,
            MinimaxOptions {
                tol: f64::NAN,
                max_iter: 5
            },
            &mut c,
            &mut work
        ),
        Error::InvalidInput { name: "tol", .. }
    ));
    assert!(matches!(
        call(
            0.0,
            1.0,
            2,
            MinimaxOptions {
                tol: 1e-3,
                max_iter: 0
            },
            &mut c,
            &mut work
        ),
        Error::InvalidInput {
            name: "max_iter",
            ..
        }
    ));
    assert!(matches!(
        call(0.0, 1.0, 3, d, &mut c, &mut work),
        Error::LengthMismatch { name: "coeffs", .. }
    ));
    assert!(matches!(
        call(0.0, 1.0, 2, d, &mut c, &mut work[..5]),
        Error::SliceTooShort { name: "work", .. }
    ));
    assert_eq!(c, [0.0; 3]);
    assert!(matches!(
        minimax_work_len(51),
        Err(Error::TooLarge { name: "degree", .. })
    ));
    let e = minimax(
        |x: f64| if x > 0.5 { f64::NAN } else { x },
        0.0,
        1.0,
        2,
        d,
        &mut c,
        &mut work,
    )
    .unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "f", .. }));
    let iv = Interval::new(0.0, 1.0).unwrap();
    let e = minimax_weighted(f64::exp, |_| 0.0, iv, 2, d, &mut c, &mut work).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "w", .. }));
    let e = minimax_weighted(f64::exp, |_| f64::NAN, iv, 2, d, &mut c, &mut work).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "w", .. }));
    let e = minimax_weighted(f64::exp, |_| 1.0, iv, 51, d, &mut c, &mut work).unwrap_err();
    assert!(matches!(e, Error::TooLarge { name: "degree", .. }));
}
