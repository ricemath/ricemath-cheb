//! Fresh independent formula checks for the retained verification findings.

use ricemath_cheb::{Error, Float, Interval};
use std::collections::BTreeSet;

fn list<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .filter(|v| !v.is_empty())
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

fn replay<T: Float>() {
    use ricemath_cheb::*;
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
        let n: usize = row[2].parse().unwrap();
        let number = |s: &str| T::from_f64(s.parse().unwrap());
        let iv = Interval::new(number(row[3]), number(row[4])).unwrap();
        let x = number(row[5]);
        let input = list::<T>(row[6]);
        let expected = list::<f64>(row[7]);
        let units = list::<f64>(row[8]);
        let k: f64 = row[9].parse().unwrap();
        let mut out = vec![T::ZERO; n];
        match name {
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
                    |t| ((t * t) * t - t) + T::from_f64(0.375),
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
        count >= 150,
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
