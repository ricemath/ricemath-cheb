//! Replay and edge tests for adaptive construction and its chopping rule.

#![expect(
    clippy::large_stack_arrays,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_cheb::adaptive::from_fn_adaptive;

#[test]
fn replay_f64() {
    assert_eq!(
        common::planned::replay_adaptive::<f64>(&|f, iv, tol, c, w| {
            from_fn_adaptive(f, iv, tol, c, w)
        }),
        22
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::planned::replay_adaptive::<f32>(&|f, iv, tol, c, w| {
            from_fn_adaptive(f, iv, tol, c, w)
        }),
        19
    );
}

#[test]
fn input_checks_precede_sampling_and_writes() {
    use ricemath_cheb::{Error, Interval};
    let mut coeffs = [7.0_f64; 32];
    let mut work = [9.0; 64];
    for tol in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.1, 0.0, 1.0] {
        assert!(matches!(
            from_fn_adaptive(
                |_| panic!("invalid input was sampled"),
                Interval::unit(),
                tol,
                &mut coeffs,
                &mut work
            ),
            Err(Error::InvalidInput { name: "tol", .. })
        ));
    }
    assert_eq!(
        from_fn_adaptive(
            |_| panic!("short coefficients were sampled"),
            Interval::unit(),
            0.001,
            &mut coeffs,
            &mut work
        ),
        Err(Error::SliceTooShort {
            name: "coeffs",
            needed: 33,
            found: 32
        })
    );
    assert_eq!(coeffs, [7.0; 32]);
    let mut coeffs = [7.0; 66];
    assert_eq!(
        from_fn_adaptive(
            |_| panic!("short work was sampled"),
            Interval::unit(),
            0.001,
            &mut coeffs,
            &mut work
        ),
        Err(Error::SliceTooShort {
            name: "work",
            needed: 65,
            found: 64
        })
    );
    assert_eq!(coeffs, [7.0; 66]);
    assert_eq!(work, [9.0; 64]);
}

#[test]
fn zero_function_stops_after_two_sizes_and_clears_whole_tail() {
    use ricemath_cheb::{Interval, MAX_LEN};
    let mut coeffs = [7.0_f32; MAX_LEN + 1];
    let mut work = [0.0; MAX_LEN];
    let mut calls = 0;
    let len = from_fn_adaptive(
        |_| {
            calls += 1;
            0.0
        },
        Interval::unit(),
        0.001,
        &mut coeffs,
        &mut work,
    )
    .unwrap();
    assert_eq!(len, 1);
    assert_eq!(calls, 17 + 33);
    assert!(coeffs.iter().all(|&c| c == 0.0));
}

#[test]
fn nonfinite_samples_name_f() {
    use ricemath_cheb::{Error, Interval};
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut calls = 0;
        let result = from_fn_adaptive(
            |_| {
                calls += 1;
                bad
            },
            Interval::unit(),
            0.001,
            &mut [0.0; 33],
            &mut [0.0; 33],
        );
        assert!(matches!(result, Err(Error::InvalidInput { name: "f", .. })));
        assert_eq!(calls, 1);
    }
}

#[test]
fn no_convergence_keeps_last_transform_and_unused_tail() {
    use ricemath_cheb::{Error, Interval};
    let mut coeffs = [7.0_f64; 34];
    let mut work = [0.0; 33];
    let mut calls = 0;
    let result = from_fn_adaptive(
        |x: f64| {
            calls += 1;
            x.abs()
        },
        Interval::unit(),
        1e-12,
        &mut coeffs,
        &mut work,
    );
    assert!(matches!(result, Err(Error::NoConvergence { .. })));
    assert_eq!(calls, 17 + 33);
    let mut expected = [0.0; 33];
    ricemath_cheb::transform::values_to_coeffs(&work, &mut expected).unwrap();
    assert_eq!(coeffs[..33], expected);
    assert_eq!(coeffs[33], 7.0);
}
