//! Fresh independent formula checks for the retained verification findings.

use ricemath_cheb::{Error, Float};
use std::collections::BTreeSet;

fn list<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .filter(|v| !v.is_empty())
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

fn evaluate<T: Float>(row: &[&str]) -> Vec<T> {
    use ricemath_cheb::*;
    let n: usize = row[2].parse().unwrap();
    let number = |s: &str| T::from_f64(s.parse().unwrap());
    let iv = Interval::new(number(row[3]), number(row[4])).unwrap();
    let x = number(row[5]);
    let input = list::<T>(row[6]);
    let mut out = vec![T::ZERO; n];
    match row[1] {
        "chebyshev_points_first" => chebyshev_points_first(&mut out).unwrap(),
        "chebyshev_points_second" => chebyshev_points_second(&mut out).unwrap(),
        "eval_series" => out = vec![eval_series(&input, x).unwrap()],
        "values_to_coeffs" => values_to_coeffs(&input, &mut out).unwrap(),
        "values_first_to_coeffs" => values_first_to_coeffs(&input, &mut out).unwrap(),
        "coeffs_to_values" => coeffs_to_values(&input, &mut out).unwrap(),
        "coeffs_to_values_first" => coeffs_to_values_first(&input, &mut out).unwrap(),
        "barycentric_weights_first" => barycentric_weights_first(&mut out).unwrap(),
        "barycentric_weights_second" => barycentric_weights_second(&mut out).unwrap(),
        "barycentric_eval" => out = vec![barycentric_eval(&input, x).unwrap()],
        "barycentric_eval_first" => out = vec![barycentric_eval_first(&input, x).unwrap()],
        "barycentric_derivative" => {
            out = vec![barycentric::barycentric_derivative(&input, x).unwrap()];
        }
        "barycentric_derivative_first" => {
            out = vec![barycentric::barycentric_derivative_first(&input, x).unwrap()];
        }
        "from_fn" => {
            // The generator evaluates this polynomial directly in powers, in 60 digits.
            let mut work = vec![T::ZERO; n];
            from_fn(
                |t| {
                    if row[10] == "exp" {
                        t.exp()
                    } else {
                        ((t * t) * t - t) + T::from_f64(0.375)
                    }
                },
                iv,
                &mut out,
                &mut work,
            )
            .unwrap();
        }
        "from_fn_adaptive" => {
            let mut work = vec![T::ZERO; n];
            let mut calls = 0;
            let len = from_fn_adaptive(
                |t| {
                    calls += 1;
                    ((t * t) * t - t) + T::from_f64(0.375)
                },
                iv,
                x,
                &mut out,
                &mut work,
            )
            .unwrap();
            assert_eq!(len, row[10].parse::<usize>().unwrap());
            assert_eq!(calls, 17 + 33);
            assert!(out[len..].iter().all(|v| *v == T::ZERO));
        }
        other => panic!("unknown independent formula {other}"),
    }
    out
}

fn replay<T: Float>() {
    let data = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/formula_points.tsv"
    ))
    .unwrap();
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let mut names = BTreeSet::new();
    let mut count = 0;
    for line in data.lines().filter(|v| !v.starts_with('#')) {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), 11);
        if row[0] != precision {
            continue;
        }
        let name = row[1];
        names.insert(name);
        let expected = list::<f64>(row[7]);
        let units = list::<f64>(row[8]);
        let k: f64 = row[9].parse().unwrap();
        let out = evaluate::<T>(&row);
        assert_eq!(out.len(), expected.len(), "{line}");
        assert_eq!(units.len(), expected.len(), "{line}");
        for (i, ((actual, want), unit)) in out.iter().zip(&expected).zip(&units).enumerate() {
            let bound = k * T::EPSILON.to_f64() * unit;
            assert!(
                (actual.to_f64() - want).abs() <= bound,
                "{name} {precision} index {i}: {actual} != {want}; bound {bound}"
            );
        }
        count += 1;
    }
    assert_eq!(names.len(), 15, "every added routine must have oracle rows");
    assert!(
        count >= 277,
        "formula stream unexpectedly lost cases: {count}"
    );
}

/// Given fresh rounded inputs, when both formats run, then O values meet the original bounds.
#[test]
fn fresh_formula_oracles_both_precisions() {
    replay::<f32>();
    replay::<f64>();
}

/// Given the public error type, when fields and traits are used, then C3 and constants hold.
#[test]
fn error_traits_variants_and_constants() {
    use ricemath_cheb::{MAX_LEN, MAX_ORDER, VERSION};
    assert!(include_str!("../src/error.rs").contains("#[non_exhaustive]"));
    assert_eq!(MAX_LEN, 4097);
    assert_eq!(MAX_ORDER, 256);
    assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    for (error, message) in [
        (
            Error::InvalidInput {
                name: "x",
                reason: "must be finite",
            },
            "invalid input x: must be finite",
        ),
        (
            Error::TooLarge {
                name: "n",
                value: 257,
                max: 256,
            },
            "n = 257 is above the limit 256",
        ),
        (
            Error::LengthMismatch {
                name: "out",
                expected: 2,
                found: 1,
            },
            "slice out has length 1, it must have length 2",
        ),
        (
            Error::SliceTooShort {
                name: "work",
                needed: 3,
                found: 2,
            },
            "slice work has length 2, it must have length 3 or more",
        ),
        (Error::EmptySlice { name: "out" }, "slice out is empty"),
        (
            Error::NoConvergence {
                reason: "iteration limit",
            },
            "no convergence: iteration limit",
        ),
    ] {
        assert_eq!(error.to_string(), message);
        let standard: &dyn core::error::Error = &error;
        assert!(standard.source().is_none());
        assert_eq!(error, error.clone());
    }
}

fn evaluation_edges<T: Float>() {
    use ricemath_cheb::{Interval, eval_series, eval_series_on};
    let iv = Interval::<T>::unit();
    let e = T::EPSILON.to_f64();
    let number = T::from_f64;
    // D3.6: exact endpoints, center, constants, and finite exterior queries.
    for x in [-2.0, -1.0, -1.0 + e, 0.0, 1.0 - e, 1.0, 2.0] {
        assert_eq!(
            eval_series(&[number(0.375)], number(x)).unwrap(),
            number(0.375)
        );
        assert_eq!(
            eval_series_on(iv, &[number(0.375)], number(x)).unwrap(),
            number(0.375)
        );
        assert_eq!(
            eval_series(&[T::ZERO, T::ONE], number(x)).unwrap(),
            number(x)
        );
        assert_eq!(
            eval_series_on(iv, &[T::ZERO, T::ONE], number(x)).unwrap(),
            number(x)
        );
    }
}

fn barycentric_properties<T: Float>() {
    use ricemath_cheb::{barycentric::*, chebyshev_points_first, chebyshev_points_second};
    let e = T::EPSILON.to_f64();
    let number = T::from_f64;
    // D3.7 and D4.4-5: actual node equality, constant derivatives and even symmetry.
    for n in [1, 2, 6, 11] {
        for first in [false, true] {
            let mut nodes = vec![T::ZERO; n];
            let mut weights = vec![T::ZERO; n];
            if first {
                chebyshev_points_first(&mut nodes).unwrap();
                barycentric_weights_first(&mut weights).unwrap();
            } else {
                chebyshev_points_second(&mut nodes).unwrap();
                barycentric_weights_second(&mut weights).unwrap();
            }
            let values: Vec<_> = nodes.iter().map(|&x| x * x + number(0.375)).collect();
            for (j, &x) in nodes.iter().enumerate() {
                let value = if first {
                    barycentric_eval_first(&values, x)
                } else {
                    barycentric_eval(&values, x)
                }
                .unwrap();
                assert_eq!(value.to_f64().to_bits(), values[j].to_f64().to_bits());
                assert_eq!(weights[j].is_sign_negative(), j % 2 == 1);
            }
            for x in nodes
                .iter()
                .copied()
                .chain([number(-0.8125), number(0.21875)])
            {
                let evaluate = if first {
                    barycentric_eval_first::<T>
                } else {
                    barycentric_eval::<T>
                };
                let differentiate = if first {
                    barycentric_derivative_first::<T>
                } else {
                    barycentric_derivative::<T>
                };
                let constants = vec![number(0.375); n];
                assert!((evaluate(&constants, x).unwrap().to_f64() - 0.375).abs() <= 32.0 * e);
                assert_eq!(differentiate(&constants, x).unwrap(), T::ZERO);
                if n >= 3 {
                    let want = x.to_f64() * x.to_f64() + 0.375;
                    assert!(
                        (evaluate(&values, x).unwrap().to_f64() - want).abs()
                            <= 32.0 * e * 1.375 * T::from_usize(n * n).to_f64()
                    );
                }
                let d = differentiate(&values, x).unwrap().to_f64();
                let reflected = differentiate(&values, -x).unwrap().to_f64();
                let want = if n >= 3 { 2.0 * x.to_f64() } else { 0.0 };
                // For the quadratic at these small, separated grids, sum |L_j'|
                // is bounded by n^2 (the node derivative row sum); use k=32.
                let bound = 32.0 * e * T::from_usize(n * n).to_f64() * 1.375;
                assert!((d - want).abs() <= bound);
                assert!((d + reflected).abs() <= 2.0 * bound);
            }
        }
    }
}

fn adaptive_validation<T: Float>() {
    use ricemath_cheb::{Interval, from_fn_adaptive};
    let iv = Interval::<T>::unit();
    let number = T::from_f64;
    // D3.9: reject all invalid tolerance/capacity/work inputs before sampling or writes.
    for tol in [
        0.0,
        -0.0,
        -0.5,
        1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let mut calls = 0;
        let mut c = [number(37.0); 65];
        let mut work = [number(37.0); 65];
        let error = from_fn_adaptive(
            |x| {
                calls += 1;
                x
            },
            iv,
            number(tol),
            &mut c,
            &mut work,
        );
        assert!(matches!(
            error,
            Err(Error::InvalidInput { name: "tol", .. })
        ));
        assert_eq!(calls, 0);
        assert!(c.iter().chain(&work).all(|v| *v == number(37.0)));
    }
    for (capacity, work_len, field, needed) in [
        (0, 65, "coeffs", 33),
        (32, 65, "coeffs", 33),
        (33, 32, "work", 33),
        (64, 32, "work", 33),
        (65, 64, "work", 65),
    ] {
        let mut calls = 0;
        let mut c = vec![number(37.0); capacity];
        let mut work = vec![number(37.0); work_len];
        let error = from_fn_adaptive(
            |x| {
                calls += 1;
                x
            },
            iv,
            number(0.125),
            &mut c,
            &mut work,
        );
        assert_eq!(
            error,
            Err(Error::SliceTooShort {
                name: field,
                needed,
                found: if field == "coeffs" {
                    capacity
                } else {
                    work_len
                }
            })
        );
        assert_eq!(calls, 0);
        assert!(c.iter().chain(&work).all(|v| *v == number(37.0)));
    }
}

fn adaptive_mutation<T: Float>() {
    use ricemath_cheb::{Interval, from_fn, from_fn_adaptive};
    let iv = Interval::<T>::unit();
    let number = T::from_f64;
    // D3.11: success clears a nongrid capacity; failure preserves the unused tail
    // and leaves the final grid's coefficients, independently reconstructed here.
    for capacity in [33, 48, 65, 80] {
        let largest = if capacity < 65 { 33 } else { 65 };
        let mut c = vec![number(37.0); capacity];
        let mut work = vec![T::ZERO; largest];
        let mut calls = 0;
        let length = from_fn_adaptive(
            |x| {
                calls += 1;
                x * x + number(0.375)
            },
            iv,
            number(0.000_244_140_625),
            &mut c,
            &mut work,
        )
        .unwrap();
        assert_eq!(length, 3);
        assert_eq!(calls, 50);
        assert!(c[length..].iter().all(|v| *v == T::ZERO));
        c.fill(number(37.0));
        let error = from_fn_adaptive(Float::abs, iv, number(0.000_244_140_625), &mut c, &mut work);
        assert!(matches!(
            error,
            Err(Error::NoConvergence {
                reason: "no consecutive resolved sizes within the coefficient capacity"
            })
        ));
        assert!(c[largest..].iter().all(|v| *v == number(37.0)));
        let mut expected = vec![T::ZERO; largest];
        let mut scratch = vec![T::ZERO; largest];
        from_fn(Float::abs, iv, &mut expected, &mut scratch).unwrap();
        assert_eq!(&c[..largest], expected);
    }
}

fn conversion_boundaries<T: Float>() {
    use ricemath_cheb::algebra::*;
    let number = T::from_f64;
    // D3.22: input -> output -> work ordering, exact and one-short sizes.
    for n in [1, 2, 7] {
        let input = vec![number(0.375); n];
        let mut out = vec![number(37.0); n];
        let mut work = vec![number(37.0); 2 * n];
        assert!(series_to_monomial(&input, &mut out, &mut work).is_ok());
        assert_eq!(
            series_to_monomial(&input, &mut out, &mut work[..2 * n - 1]),
            Err(Error::SliceTooShort {
                name: "work",
                needed: 2 * n,
                found: 2 * n - 1
            })
        );
        assert_eq!(
            series_from_monomial(&input, &mut out[..n - 1]),
            Err(Error::LengthMismatch {
                name: "out",
                expected: n,
                found: n - 1
            })
        );
        assert_eq!(
            series_to_monomial(&input, &mut out[..n - 1], &mut []),
            Err(Error::LengthMismatch {
                name: "out",
                expected: n,
                found: n - 1
            })
        );
        assert_eq!(
            series_multiply_x(&input, &mut out),
            Err(Error::LengthMismatch {
                name: "out",
                expected: n + 1,
                found: n
            })
        );
        assert!(series_multiply_x(&input, &mut vec![T::ZERO; n + 1]).is_ok());
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let input = [number(bad)];
        assert!(matches!(
            series_to_monomial(&input, &mut [], &mut []),
            Err(Error::InvalidInput { name: "coeffs", .. })
        ));
        assert!(matches!(
            series_from_monomial(&input, &mut []),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            series_multiply_x(&input, &mut []),
            Err(Error::InvalidInput { name: "coeffs", .. })
        ));
    }
}

fn sampled_domain_boundaries<T: Float>() {
    use ricemath_cheb::construct::*;
    let e = T::EPSILON.to_f64();
    let number = T::from_f64;
    // D3.25: minimum workspace and both sides of the sampled-domain thresholds.
    for n in [1, 2, 7] {
        let mut out = vec![T::ZERO; n];
        let mut work = vec![T::ZERO; 2 * n];
        let positive = if T::MANTISSA_DIGITS == 53 {
            f64::from_bits(1)
        } else {
            f64::from(f32::from_bits(1))
        };
        assert!(
            series_quotient(
                &[number(positive)],
                &[number(positive)],
                &mut out,
                &mut work
            )
            .is_ok()
        );
        assert!(matches!(
            series_quotient(&[T::ONE], &[T::ZERO], &mut out, &mut work),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        for g in [-1.0, 1.0] {
            series_compose(&[T::ONE], &[number(g)], &mut out, &mut work).unwrap();
            assert!(matches!(
                series_compose(&[T::ONE], &[number(g * (1.0 + e))], &mut out, &mut work),
                Err(Error::InvalidInput { name: "g", .. })
            ));
        }
        assert_eq!(
            series_quotient(&[T::ONE], &[T::ONE], &mut out, &mut work[..2 * n - 1]),
            Err(Error::SliceTooShort {
                name: "work",
                needed: 2 * n,
                found: 2 * n - 1
            })
        );
        assert_eq!(
            series_compose(&[T::ONE], &[T::ZERO], &mut out, &mut work[..2 * n - 1]),
            Err(Error::SliceTooShort {
                name: "work",
                needed: 2 * n,
                found: 2 * n - 1
            })
        );
    }
}

/// Given the retained edge gaps, when both types run, then named fields and boundaries hold.
#[test]
fn retained_edges_and_barycentric_properties_both_precisions() {
    evaluation_edges::<f32>();
    evaluation_edges::<f64>();
    barycentric_properties::<f32>();
    barycentric_properties::<f64>();
    adaptive_validation::<f32>();
    adaptive_validation::<f64>();
    adaptive_mutation::<f32>();
    adaptive_mutation::<f64>();
    conversion_boundaries::<f32>();
    conversion_boundaries::<f64>();
    sampled_domain_boundaries::<f32>();
    sampled_domain_boundaries::<f64>();
}
