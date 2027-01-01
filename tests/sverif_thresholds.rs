//! Given retained verification thresholds, check each boundary in both formats.
use ricemath_cheb::{Error, Float, Interval, from_fn_adaptive, hessenberg_eigenvalues, roots};

fn finite_matrix<T: Float>() {
    for index in 0..16 {
        for bad in [
            T::from_f64(f64::NAN),
            T::from_f64(f64::INFINITY),
            T::from_f64(f64::NEG_INFINITY),
        ] {
            let mut h = [T::ZERO; 16];
            h[index] = bad;
            let before = h;
            let mut re = [T::ONE; 4];
            let mut im = [T::ONE; 4];
            assert_eq!(
                hessenberg_eigenvalues(&mut h, 4, &mut re, &mut im),
                Err(Error::InvalidInput {
                    name: "h",
                    reason: "must be finite"
                }),
                "slot {index}"
            );
            for (actual, expected) in h.iter().zip(before) {
                assert!(if expected.is_finite() {
                    *actual == expected
                } else {
                    !actual.is_finite()
                });
            }
            assert_eq!(re, [T::ONE; 4]);
            assert_eq!(im, [T::ONE; 4]);
        }
    }
    // Finite strict-lower storage is discarded, not used in QR arithmetic.
    let mut h = [T::ZERO; 16];
    for i in 0..4 {
        h[i * 4 + i] = T::from_usize(i + 1);
    }
    for i in [8, 12, 13] {
        h[i] = T::from_f64(37.0);
    }
    let mut re = [T::ZERO; 4];
    let mut im = [T::ONE; 4];
    assert_eq!(hessenberg_eigenvalues(&mut h, 4, &mut re, &mut im), Ok(()));
    assert_eq!(re, [T::ONE, T::TWO, T::from_usize(3), T::from_usize(4)]);
    assert_eq!(im, [T::ZERO; 4]);
    for i in [8, 12, 13] {
        assert_eq!(h[i], T::ZERO);
    }
}

/// Given any nonfinite matrix slot, when validated, then reject before writes.
#[test]
fn all_matrix_entries_must_be_finite_both_types() {
    finite_matrix::<f32>();
    finite_matrix::<f64>();
}

fn root_filter<T: Float>() {
    let tau = T::from_usize(8) * T::EPSILON.sqrt();
    let iv = Interval::new(T::from_usize(2), T::from_usize(6)).unwrap();
    for sign in [-T::ONE, T::ONE] {
        for factor in [T::HALF, T::ONE, T::TWO] {
            let x = sign * (T::ONE + factor * tau);
            let mut out = [T::from_usize(37); 2];
            let mut work = [T::ZERO; 8];
            let count = roots(iv, &[-x, T::ONE], &mut out, &mut work).unwrap();
            assert_eq!(count, usize::from(factor <= T::ONE));
            if count == 1 {
                assert_eq!(out[0], if sign < T::ZERO { iv.a() } else { iv.b() });
            }
            assert_eq!(out[1], T::from_usize(37));
        }
    }
    // p(x) = x^2 + b^2 has eigenvalues +/- i*b. Dyadic b avoids
    // cancellation in c0 = 1/2 + b^2 at either format's filter scale.
    for factor in [T::HALF, T::ONE, T::TWO] {
        let b = factor * tau;
        let c = [T::HALF + b * b, T::ZERO, T::HALF];
        let mut out = [T::from_usize(37); 2];
        let mut work = [T::ZERO; 8];
        let count = roots(iv, &c, &mut out, &mut work).unwrap();
        assert_eq!(count, if factor <= T::ONE { 2 } else { 0 });
        for x in &out[..count] {
            assert_eq!(*x, iv.mid());
        }
    }
}

/// Given near-real and exterior roots, when filtered, then include equality and clamp/map.
#[test]
fn root_filter_below_equal_above_tau_both_types() {
    root_filter::<f32>();
    root_filter::<f64>();
}

fn adaptive_sequence<T: Float>() {
    // A stateful callback is permitted. Each grid is either constant (resolved)
    // or samples of 1 + T_(n-1) (unresolved at tol=1/8).
    for schedule in [
        vec![true, true],
        vec![false, true, true],
        vec![true, false, true, true],
        vec![false; 5],
    ] {
        let last = (1usize << (schedule.len() + 3)) + 1;
        let mut out = vec![T::from_usize(37); last + 3];
        let mut work = vec![T::ZERO; last];
        let (mut grid, mut j, mut n, mut calls) = (0, 0, 17, 0);
        let result = from_fn_adaptive(
            |x: T| {
                let expected = libm::sin(
                    core::f64::consts::PI * (2.0 * f64::from(j) - f64::from(n - 1))
                        / (2.0 * f64::from(n - 1)),
                );
                assert!((x.to_f64() - expected).abs() <= 4.0 * T::EPSILON.to_f64());
                let value = if schedule[grid] {
                    T::ONE
                } else if j % 2 == 0 {
                    T::TWO
                } else {
                    T::ZERO
                };
                calls += 1;
                j += 1;
                if j == n {
                    grid += 1;
                    j = 0;
                    n = 2 * n - 1;
                }
                value
            },
            Interval::unit(),
            T::from_f64(0.125),
            &mut out,
            &mut work,
        );
        assert_eq!(grid, schedule.len());
        assert_eq!(
            calls,
            (0..schedule.len()).map(|k| (16 << k) + 1).sum::<usize>()
        );
        if schedule.last() == Some(&true) {
            assert_eq!(result, Ok(1));
            assert_eq!(out[0], T::ONE);
            assert!(out[1..].iter().all(|v| *v == T::ZERO));
        } else {
            assert_eq!(
                result,
                Err(Error::NoConvergence {
                    reason: "no consecutive resolved sizes within the coefficient capacity"
                })
            );
            let bound =
                32.0 * T::EPSILON.to_f64() * libm::sqrt(f64::from(u32::try_from(last).unwrap()));
            for (k, value) in out[..last].iter().enumerate() {
                let expected = if k == 0 || k + 1 == last { 1.0 } else { 0.0 };
                assert!((value.to_f64() - expected).abs() <= bound);
            }
            assert_eq!(&out[last..], &[T::from_usize(37); 3]);
        }
    }
}

fn adaptive_threshold<T: Float>() {
    // For samples 1 + T_(n-1), vscale=2 and the last coefficient is 1.
    // tol=1/2 makes th=1 exactly: resolution includes equality; retention excludes it.
    for tol in [T::HALF, T::HALF - T::EPSILON, T::HALF + T::EPSILON] {
        let (mut j, mut n) = (0, 17);
        let mut out = [T::ZERO; 33];
        let mut work = [T::ZERO; 33];
        let result = from_fn_adaptive(
            |_| {
                let value = if j % 2 == 0 { T::TWO } else { T::ZERO };
                j += 1;
                if j == n {
                    j = 0;
                    n = 33;
                }
                value
            },
            Interval::unit(),
            tol,
            &mut out,
            &mut work,
        );
        if tol < T::HALF {
            assert!(matches!(result, Err(Error::NoConvergence { .. })));
        } else {
            assert_eq!(result, Ok(1));
            assert!(out[1..].iter().all(|v| *v == T::ZERO));
        }
    }
}

fn adaptive_floor<T: Float>() {
    // The floor, not a sub-epsilon requested tolerance, resolves small tails.
    for factor in [0.25, 4.0] {
        let a = T::from_f64(factor * 8.0 * libm::sqrt(33.0)) * T::EPSILON;
        let (mut j, mut n) = (0, 17);
        let mut out = [T::ZERO; 33];
        let mut work = [T::ZERO; 33];
        let result = from_fn_adaptive(
            |_| {
                let value = T::ONE + if j % 2 == 0 { a } else { -a };
                j += 1;
                if j == n {
                    j = 0;
                    n = 33;
                }
                value
            },
            Interval::unit(),
            T::EPSILON * T::EPSILON,
            &mut out,
            &mut work,
        );
        if factor < 1.0 {
            assert_eq!(result, Ok(1));
        } else {
            assert!(matches!(result, Err(Error::NoConvergence { .. })));
        }
    }
}

/// Given resolved/unresolved grids and exact thresholds, when built, then C8 governs every transition.
#[test]
fn adaptive_sequence_floor_and_strict_threshold_both_types() {
    adaptive_sequence::<f32>();
    adaptive_sequence::<f64>();
    adaptive_threshold::<f32>();
    adaptive_threshold::<f64>();
    adaptive_floor::<f32>();
    adaptive_floor::<f64>();
}

fn conversion_properties<T: Float>() {
    use ricemath_cheb::algebra::{series_from_monomial, series_multiply_x, series_to_monomial};
    use ricemath_cheb::series_multiply;
    // Exact power coefficients of T_0,...,T_4, and the inverse dyadic matrix.
    let a: [[f64; 5]; 5] = [
        [1., 0., -1., 0., 1.],
        [0., 1., 0., -3., 0.],
        [0., 0., 2., 0., -8.],
        [0., 0., 0., 4., 0.],
        [0., 0., 0., 0., 8.],
    ];
    let b: [[f64; 5]; 5] = [
        [1., 0., 0.5, 0., 0.375],
        [0., 1., 0., 0.75, 0.],
        [0., 0., 0.5, 0., 0.5],
        [0., 0., 0., 0.25, 0.],
        [0., 0., 0., 0., 0.125],
    ];
    for input in [
        [0.375, -0.5, 0.125, 0.25, -0.0625],
        [0., 0., 0., 0., 1.],
        [1., -2., 3., -4., 5.],
    ] {
        let c = input.map(T::from_f64);
        let mut powers = [T::ZERO; 5];
        let mut back = [T::ZERO; 5];
        let mut work = [T::ZERO; 10];
        series_to_monomial(&c, &mut powers, &mut work).unwrap();
        series_from_monomial(&powers, &mut back).unwrap();
        let first_scale = a.map(|row| {
            row.iter()
                .zip(input)
                .map(|(m, v)| m.abs() * v.abs())
                .sum::<f64>()
        });
        let eps = T::EPSILON.to_f64();
        for i in 0..5 {
            let expected: f64 = a[i].iter().zip(input).map(|(m, v)| m * v).sum();
            assert!((powers[i].to_f64() - expected).abs() <= 16.0 * eps * first_scale[i]);
            // |B| times the first bound, plus the second 16 eps |B| |powers|.
            let bound = 16.0
                * eps
                * b[i]
                    .iter()
                    .enumerate()
                    .map(|(j, m)| m.abs() * (first_scale[j] + powers[j].to_f64().abs()))
                    .sum::<f64>();
            assert!((back[i].to_f64() - input[i]).abs() <= bound);
        }
        let mut shifted = [T::ZERO; 6];
        let mut product = [T::ZERO; 6];
        series_multiply_x(&c, &mut shifted).unwrap();
        series_multiply(&c, &[T::ZERO, T::ONE], &mut product).unwrap();
        let expected = [
            input[1] / 2.,
            input[0] + input[2] / 2.,
            input[1] / 2. + input[3] / 2.,
            input[2] / 2. + input[4] / 2.,
            input[3] / 2.,
            input[4] / 2.,
        ];
        for ((x, y), z) in shifted.iter().zip(product).zip(expected) {
            assert_eq!(x.to_f64(), z);
            assert_eq!(y.to_f64(), z);
        }
    }
}

/// Given exact small conversion matrices, when round-tripped, then propagated bounds and x products hold.
#[test]
fn monomial_roundtrip_and_multiply_x_both_types() {
    conversion_properties::<f32>();
    conversion_properties::<f64>();
}
