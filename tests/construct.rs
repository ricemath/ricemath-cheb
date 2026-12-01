//! Replay and property tests for fixed-length construction from a closure.
#![expect(
    clippy::large_stack_arrays,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_cheb::construct::from_fn;
use ricemath_cheb::{Error, Interval, MAX_LEN};

#[test]
fn replay_f64() {
    assert_eq!(
        common::planned::replay_from_fn::<f64, _>(|name, iv, c, w| {
            from_fn(common::func::<f64>(name), iv, c, w)
        }),
        32
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::planned::replay_from_fn::<f32, _>(|name, iv, c, w| {
            from_fn(common::func::<f32>(name), iv, c, w)
        }),
        32
    );
}

#[test]
fn polynomial_tail_and_call_count() {
    let mut calls = 0;
    let mut coeffs = [0.0_f64; 17];
    let mut work = [0.0; 17];
    from_fn(
        |t| {
            calls += 1;
            common::func::<f64>("poly5")(t)
        },
        Interval::unit(),
        &mut coeffs,
        &mut work,
    )
    .unwrap();
    assert_eq!(calls, 17);
    for (k, c) in coeffs.iter().enumerate().skip(6) {
        assert!(c.abs() <= 64.0 * f64::EPSILON, "k={k}: {c}");
    }
}

#[test]
fn length_checks_precede_sampling() {
    let mut calls = 0;
    let mut f = |t: f64| {
        calls += 1;
        t
    };
    let iv = Interval::unit();
    assert_eq!(
        from_fn(&mut f, iv, &mut [], &mut []),
        Err(Error::EmptySlice { name: "coeffs" })
    );
    assert_eq!(
        from_fn(&mut f, iv, &mut [0.0; MAX_LEN + 1], &mut []),
        Err(Error::TooLarge {
            name: "coeffs",
            value: MAX_LEN + 1,
            max: MAX_LEN,
        })
    );
    assert_eq!(
        from_fn(&mut f, iv, &mut [0.0; 2], &mut [0.0; 1]),
        Err(Error::SliceTooShort {
            name: "work",
            needed: 2,
            found: 1,
        })
    );
    assert_eq!(calls, 0);
}

#[test]
fn mapped_points_and_extra_work() {
    let iv = Interval::new(0.0_f64, 2.0).unwrap();
    let mut coeffs = [0.0; 3];
    let mut work = [42.0; 5];
    let mut points = Vec::new();
    from_fn(
        |t| {
            points.push(t);
            t
        },
        iv,
        &mut coeffs,
        &mut work,
    )
    .unwrap();
    assert_eq!(points, [0.0, 1.0, 2.0]);
    assert_eq!(&work[..3], points.as_slice());
    assert_eq!(&work[3..], &[42.0; 2]);
}

#[test]
fn nonfinite_sample_stops_before_transform() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut calls = 0;
        let mut coeffs = [42.0; 3];
        let mut work = [0.0; 3];
        let result = from_fn(
            |t| {
                calls += 1;
                if calls == 2 { bad } else { t }
            },
            Interval::unit(),
            &mut coeffs,
            &mut work,
        );
        assert!(matches!(result, Err(Error::InvalidInput { name: "f", .. })));
        assert_eq!(calls, 2);
        assert_eq!(coeffs, [42.0; 3]);
    }
}
