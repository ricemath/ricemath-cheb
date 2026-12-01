//! `eval_series` and `eval_series_on` against every row of `tests/fixtures/eval.tsv` and its
//! `_f32` twin (route O; see `tests/common/seed.rs`), and `T_n(cos s) = cos(n s)` (route P).

#![expect(
    clippy::cast_precision_loss,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_cheb::clenshaw::{eval_series, eval_series_on};

#[test]
fn eval_series_on_replays_the_fixtures() {
    assert_eq!(common::seed::replay_eval_on::<f64, _>(eval_series_on), 728);
    assert_eq!(common::seed::replay_eval_on::<f32, _>(eval_series_on), 728);
}

#[test]
fn eval_series_replays_the_fixtures_on_the_unit_interval() {
    assert_eq!(common::seed::replay_eval_unit::<f64, _>(eval_series), 182);
    assert_eq!(common::seed::replay_eval_unit::<f32, _>(eval_series), 182);
}

/// Route P: the series `T_n` at `x = cos s` is `cos(n acos x)` (computed in f64 from the
/// rounded `x`), within `4 * (n + 1)^2 * eps`.
#[test]
fn unit_series_is_the_cosine_of_n_times_the_angle() {
    for n in [0_usize, 1, 2, 7, 40, 200] {
        let mut c = vec![0.0_f64; n + 1];
        c[n] = 1.0;
        let tol = 4.0 * ((n + 1) * (n + 1)) as f64 * f64::EPSILON;
        for i in 0..=100 {
            let x = (f64::from(i) * core::f64::consts::PI / 100.0).cos();
            let want = (n as f64 * x.acos()).cos();
            let y = eval_series(&c, x).unwrap();
            assert!((y - want).abs() <= tol, "n = {n}, x = {x}: {y} vs {want}");
        }
    }
}
