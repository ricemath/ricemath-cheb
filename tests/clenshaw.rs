//! `eval_series` and `eval_series_on` against every row of `tests/fixtures/eval.tsv` and its
//! `_f32` twin (route O; see `tests/common/seed.rs`), and `T_n(cos s) = cos(n s)` (route P).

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
        let tol = 4.0 * f64::from(u32::try_from((n + 1) * (n + 1)).unwrap()) * f64::EPSILON;
        for i in 0..=100 {
            let x = (f64::from(i) * core::f64::consts::PI / 100.0).cos();
            let want = (f64::from(u32::try_from(n).unwrap()) * x.acos()).cos();
            let y = eval_series(&c, x).unwrap();
            assert!((y - want).abs() <= tol, "n = {n}, x = {x}: {y} vs {want}");
        }
    }
}

#[test]
fn shared_helpers_replay_the_core() {
    common::seed::seed_helpers_replay_the_core();
    common::planned::planned_helpers_replay_the_core();
}

#[test]
fn uncertainty_basis_and_errors() {
    use ricemath_cheb::{
        Float,
        clenshaw::{eval_series_on_u, eval_series_u},
    };
    fn check<T: Float>() {
        let c = [T::ONE, T::TWO, T::from_f64(-0.75)];
        for x in [-1.0, -0.3, 0.0, 0.7, 1.0] {
            let x = T::from_f64(x);
            for sd in [
                vec![T::from_f64(0.2)],
                vec![T::ZERO; 3],
                vec![T::ONE, T::ZERO, T::TWO],
            ] {
                let (value, u) = eval_series_u(&c, &sd, x).unwrap();
                assert_eq!(
                    value.to_f64().to_bits(),
                    ricemath_cheb::eval_series(&c, x)
                        .unwrap()
                        .to_f64()
                        .to_bits()
                );
                let variance: f64 = (0..3)
                    .map(|j| {
                        let basis = libm::cos(
                            f64::from(u32::try_from(j).unwrap()) * libm::acos(x.to_f64()),
                        );
                        (basis * sd[if sd.len() == 1 { 0 } else { j }].to_f64()).powi(2)
                    })
                    .sum();
                assert!((u.to_f64().powi(2) - variance).abs() < 128.0 * T::EPSILON.to_f64());
                let iv = ricemath_cheb::Interval::new(T::ZERO, T::TWO).unwrap();
                let t = x + T::ONE;
                let (value, u) = eval_series_on_u(iv, &c, &sd, t).unwrap();
                assert_eq!(
                    value.to_f64().to_bits(),
                    ricemath_cheb::eval_series_on(iv, &c, t)
                        .unwrap()
                        .to_f64()
                        .to_bits()
                );
                assert!((u.to_f64().powi(2) - variance).abs() < 128.0 * T::EPSILON.to_f64());
            }
        }
        for sd in [
            vec![],
            vec![T::ZERO; 2],
            vec![T::from_f64(-0.1)],
            vec![T::INFINITY],
            vec![T::from_f64(f64::NAN)],
        ] {
            for error in [
                eval_series_u(&c, &sd, T::ZERO).unwrap_err(),
                eval_series_on_u(ricemath_cheb::Interval::unit(), &c, &sd, T::ZERO).unwrap_err(),
            ] {
                assert!(matches!(
                    error,
                    ricemath_cheb::Error::InvalidInput {
                        name: "std_dev",
                        ..
                    } | ricemath_cheb::Error::LengthMismatch {
                        name: "std_dev",
                        ..
                    }
                ));
            }
        }
    }
    check::<f64>();
    check::<f32>();
}
