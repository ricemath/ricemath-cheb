//! Regression checks for the open verification findings.

use ricemath_cheb::{Error, Float, Interval};

/// Given F5, when public error docs are read, then each names failure mutation.
#[test]
fn failure_docs_name_output_mutation() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    if !dir.is_dir() {
        println!("src absent in this package; failure-doc check skipped");
        return;
    }
    for (file, names) in [
        (
            "points.rs",
            &["chebyshev_points_first", "chebyshev_points_second"][..],
        ),
        (
            "transform.rs",
            &[
                "values_to_coeffs",
                "coeffs_to_values",
                "values_first_to_coeffs",
                "coeffs_to_values_first",
            ][..],
        ),
        ("roots.rs", &["series_extrema"][..]),
    ] {
        let source = std::fs::read_to_string(dir.join(file)).expect("read core source");
        for name in names {
            let before = source.split(&format!("pub fn {name}<")).next().unwrap();
            let doc = before.rsplit("/// # Errors").next().unwrap();
            let errors = doc.split("/// # Examples").next().unwrap();
            assert!(
                errors.contains("unchanged") || errors.contains("may change"),
                "{name}: failure mutation missing"
            );
        }
    }
}

fn unchanged_on_validation_failure<T: Float>() {
    use ricemath_cheb::{
        chebyshev_points_first, chebyshev_points_second, coeffs_to_values, coeffs_to_values_first,
        values_first_to_coeffs, values_to_coeffs,
    };
    let sentinel = T::from_f64(37.0);
    let mut big = vec![sentinel; ricemath_cheb::MAX_LEN + 1];
    for fill in [chebyshev_points_first::<T>, chebyshev_points_second::<T>] {
        assert!(matches!(
            fill(&mut big),
            Err(Error::TooLarge { name: "out", .. })
        ));
        assert!(big.iter().all(|v| *v == sentinel));
    }
    for transform in [
        values_to_coeffs::<T>,
        values_first_to_coeffs::<T>,
        coeffs_to_values::<T>,
        coeffs_to_values_first::<T>,
    ] {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut out = [sentinel; 2];
            assert!(matches!(
                transform(&[T::ONE, T::from_f64(bad)], &mut out),
                Err(Error::InvalidInput { .. })
            ));
            assert!(out.iter().all(|v| *v == sentinel));
        }
        let mut out = [sentinel; 1];
        assert!(matches!(
            transform(&[T::ONE; 2], &mut out),
            Err(Error::LengthMismatch { .. })
        ));
        assert_eq!(out[0].to_f64().to_bits(), sentinel.to_f64().to_bits());
    }
    let mut work = [sentinel; 1];
    assert!(matches!(
        ricemath_cheb::roots::series_extrema(Interval::unit(), &[T::ZERO, T::ONE], &mut work),
        Err(Error::SliceTooShort { name: "work", .. })
    ));
    assert_eq!(work[0].to_f64().to_bits(), sentinel.to_f64().to_bits());
}

/// Given invalid inputs, when validation fails, then caller storage keeps its values.
#[test]
fn validation_failure_preserves_buffers() {
    unchanged_on_validation_failure::<f32>();
    unchanged_on_validation_failure::<f64>();
}

fn point_limits_and_nesting<T: Float>() {
    use ricemath_cheb::{chebyshev_points_first, chebyshev_points_second};
    for fill in [chebyshev_points_first::<T>, chebyshev_points_second::<T>] {
        let mut single = [T::ONE];
        fill(&mut single).unwrap();
        assert_eq!(single[0].to_f64().to_bits(), 0.0_f64.to_bits());
        for n in [3, 9, 17, 65, ricemath_cheb::MAX_LEN] {
            let mut nodes = vec![T::ZERO; n];
            fill(&mut nodes).unwrap();
            assert_eq!(nodes[n / 2].to_f64().to_bits(), 0.0_f64.to_bits());
            assert!(nodes.windows(2).all(|w| w[0] < w[1]));
        }
    }
    for n in [2, 5, 9, 17, 33] {
        let mut coarse = vec![T::ZERO; n];
        let mut fine = vec![T::ZERO; 2 * n - 1];
        chebyshev_points_second(&mut coarse).unwrap();
        chebyshev_points_second(&mut fine).unwrap();
        assert_eq!(coarse[0].to_f64().to_bits(), (-1.0_f64).to_bits());
        assert_eq!(coarse[n - 1].to_f64().to_bits(), 1.0_f64.to_bits());
        for (j, node) in coarse.iter().enumerate() {
            assert_eq!(node.to_f64().to_bits(), fine[2 * j].to_f64().to_bits());
        }
    }
}

/// Given fresh nested grids, when both types run, then singletons, centers and shared nodes are exact.
#[test]
fn points_have_exact_limits_and_nested_nodes() {
    point_limits_and_nesting::<f32>();
    point_limits_and_nesting::<f64>();
}

type OnInterval<T> = fn(Interval<T>, &[T], T) -> Result<T, Error>;

fn evaluation_basis<T: Float>() {
    use ricemath_cheb::{eval_series, eval_series_on};
    let epsilon = T::EPSILON.to_f64();
    let _: fn(&[T], T) -> Result<T, Error> = eval_series::<T>;
    let _: OnInterval<T> = eval_series_on::<T>;
    for degree in [0, 1, 2, 7, 13, 29] {
        let mut c = vec![T::ZERO; degree + 1];
        c[degree] = T::ONE;
        for angle in [0.125, 0.375, 1.125, 2.375] {
            let x = T::from_f64(libm::cos(angle));
            // Recompute the oracle angle at the rounded input, including f32.
            let want =
                libm::cos(f64::from(u32::try_from(degree).unwrap()) * libm::acos(x.to_f64()));
            let got = eval_series(&c, x).unwrap().to_f64();
            let reflected = eval_series(&c, -x).unwrap().to_f64();
            // C7: unit coefficient sum, no physical interval mapping term.
            let bound = if T::MANTISSA_DIGITS == 53 {
                128.0
            } else {
                256.0
            } * epsilon;
            assert!((got - want).abs() <= bound);
            let sign = if degree % 2 == 0 { 1.0 } else { -1.0 };
            assert!((reflected - sign * got).abs() <= bound);
        }
        for x in [-1.0_f64, 1.0] {
            let want = if x.is_sign_negative() && degree % 2 == 1 {
                -1.0_f64
            } else {
                1.0_f64
            };
            assert_eq!(
                eval_series(&c, T::from_f64(x)).unwrap().to_f64().to_bits(),
                want.to_bits()
            );
        }
    }
    // Exterior points are accepted; C7 makes no error promise there.
    assert!(eval_series(&[T::ONE, T::TWO], T::from_f64(2.0)).is_ok());
}

/// Given basis series, when evaluated and reflected, then the cosine identity and parity hold.
#[test]
fn evaluation_basis_signatures_and_reflection() {
    evaluation_basis::<f32>();
    evaluation_basis::<f64>();
}

fn construction_order<T: Float>() {
    use ricemath_cheb::{chebyshev_points_second, from_fn};
    let iv = Interval::new(T::from_f64(-2.0), T::from_f64(6.0)).unwrap();
    for n in [1, 2, 7, 19] {
        let mut nodes = vec![T::ZERO; n];
        chebyshev_points_second(&mut nodes).unwrap();
        let mut seen = Vec::new();
        let mut out = vec![T::ZERO; n];
        let mut work = vec![T::ZERO; n];
        from_fn(
            |t| {
                seen.push(t);
                t
            },
            iv,
            &mut out,
            &mut work,
        )
        .unwrap();
        assert_eq!(seen.len(), n);
        for (got, node) in seen.iter().zip(nodes) {
            assert_eq!(
                got.to_f64().to_bits(),
                iv.from_unit(node).to_f64().to_bits()
            );
        }
        assert!(seen.windows(2).all(|w| w[0] < w[1]));
        let mut count = 0;
        assert!(matches!(
            from_fn(
                |x| {
                    count += 1;
                    x
                },
                iv,
                &mut out,
                &mut []
            ),
            Err(Error::SliceTooShort { name: "work", .. })
        ));
        assert_eq!(count, 0);
    }
}

/// Given a stateful callback, when construction runs, then it samples exactly once in rising order.
#[test]
fn construction_samples_in_order_after_validation() {
    construction_order::<f32>();
    construction_order::<f64>();
}

/// Given the old report, when each nonpassing row is followed up, then it has an explicit disposition.
#[test]
fn every_nonpassing_statement_has_a_disposition() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/sverif");
    if !dir.is_dir() {
        println!("docs/sverif absent in this package; disposition check skipped");
        return;
    }
    let report = std::fs::read_to_string(dir.join("report.md")).expect("read report.md");
    let followups = std::fs::read_to_string(dir.join("followups.md")).expect("read followups.md");
    check_finding_dispositions(&report, &followups);
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        if matches!(cells[2], "SKIPPED" | "no") {
            let prefix = format!("| {} |", cells[1]);
            let rows: Vec<_> = followups
                .lines()
                .filter(|row| row.starts_with(&prefix))
                .collect();
            assert_eq!(rows.len(), 1, "one disposition for {}", cells[1]);
            let disposition: Vec<_> = rows[0].split('|').map(str::trim).collect();
            assert!(matches!(
                disposition[2],
                "repaired" | "open" | "cannot close here"
            ));
            assert_ne!(disposition[3], "");
        }
    }
}

/// Given an open finding, when its follow-up is missing or invalid, then the audit fails.
#[test]
fn finding_dispositions_require_unique_status_and_proof() {
    let report = "F1 (OPEN, grade B): incomplete audit.\nF2 (OPEN, grade B): reused rows.\n";
    let followups = concat!(
        "| F1 | open | The per-slot audit remains unwritten. |\n",
        "| F2 | repaired | fresh_rows_do_not_reuse_fixture_rows passes. |\n",
    );
    check_finding_dispositions(report, followups);
    let embedded = format!("{report}Later recheck: F3 (OPEN, grade B): gate proof absent.\n");
    assert!(std::panic::catch_unwind(|| check_finding_dispositions(&embedded, followups)).is_err());
    for invalid in [
        followups.replace(
            "| F1 | open | The per-slot audit remains unwritten. |\n",
            "",
        ),
        format!("{followups}{followups}"),
        followups.replace("| repaired |", "| done |"),
        followups.replace("fresh_rows_do_not_reuse_fixture_rows passes.", ""),
    ] {
        assert!(std::panic::catch_unwind(|| check_finding_dispositions(report, &invalid)).is_err());
    }
}

fn check_finding_dispositions(report: &str, followups: &str) {
    for (offset, _) in report.match_indices(" (OPEN,") {
        let id = report[..offset].split_whitespace().next_back().unwrap();
        if !id.starts_with('F') || !id[1..].bytes().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let prefix = format!("| {id} |");
        let rows: Vec<_> = followups
            .lines()
            .filter(|row| row.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "one disposition for {id}");
        let cells: Vec<_> = rows[0].split('|').map(str::trim).collect();
        assert!(matches!(
            cells[2],
            "repaired" | "repaired on the base" | "open" | "cannot close here"
        ));
        assert!(!cells[3].is_empty(), "proof or remaining work for {id}");
    }
}

fn interval_edges<T: Float>() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            Interval::new(T::from_f64(bad), T::ONE),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            Interval::new(-T::ONE, T::from_f64(bad)),
            Err(Error::InvalidInput { name: "b", .. })
        ));
    }
    for (a, b) in [(0.0, -0.0), (1.0, 1.0), (2.0, -2.0)] {
        assert!(matches!(
            Interval::new(T::from_f64(a), T::from_f64(b)),
            Err(Error::InvalidInput { name: "b", .. })
        ));
    }
    let tiny = if T::MANTISSA_DIGITS == 53 {
        f64::from_bits(1)
    } else {
        f64::from(f32::from_bits(1))
    };
    assert!(matches!(
        Interval::new(T::ZERO, T::from_f64(tiny)),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        Interval::new(T::from_f64(-tiny), T::from_f64(tiny)),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    let iv = Interval::new(T::from_f64(-2.0 * tiny), T::from_f64(2.0 * tiny)).unwrap();
    assert_eq!(iv.half_width().to_f64().to_bits(), (2.0 * tiny).to_bits());
    for (a, b) in [(-1.0, 1.0), (-4.0, 2.0), (1000.0, 1001.0)] {
        let iv = Interval::new(T::from_f64(a), T::from_f64(b)).unwrap();
        assert_eq!(iv.from_unit(-T::ONE).to_f64().to_bits(), a.to_bits());
        assert_eq!(iv.from_unit(T::ONE).to_f64().to_bits(), b.to_bits());
        assert_eq!(iv.to_unit(iv.a()).to_f64().to_bits(), (-1.0_f64).to_bits());
        assert_eq!(iv.to_unit(iv.b()).to_f64().to_bits(), 1.0_f64.to_bits());
    }
}

/// Given invalid and subnormal endpoints, when intervals are built, then fields and width checks agree.
#[test]
fn interval_endpoint_fields_and_subnormal_width() {
    interval_edges::<f32>();
    interval_edges::<f64>();
}

fn finite_slots<T: Float>() {
    use ricemath_cheb::{
        barycentric_eval, barycentric_eval_first, definite_integral, derivative, eval_series,
        eval_series_on, integral, series_add, series_multiply,
    };
    let iv = Interval::unit();
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let bad = T::from_f64(bad);
        let mut out = [T::ZERO; 3];
        for (result, name) in [
            (eval_series(&[T::ONE], bad), "x"),
            (eval_series(&[bad], T::ZERO), "coeffs"),
            (eval_series_on(iv, &[T::ONE], bad), "t"),
            (eval_series_on(iv, &[bad], T::ZERO), "coeffs"),
            (barycentric_eval(&[T::ONE], bad), "x"),
            (barycentric_eval_first(&[T::ONE], bad), "x"),
            (barycentric_eval(&[bad], T::ZERO), "values"),
            (barycentric_eval_first(&[bad], T::ZERO), "values"),
            (definite_integral(iv, &[bad]), "coeffs"),
        ] {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: actual, .. }) if actual == name),
                "{name}: {result:?}"
            );
        }
        for (result, name) in [
            (derivative(iv, &[bad], &mut out[..1]), "coeffs"),
            (integral(iv, &[bad], &mut out[..2]), "coeffs"),
            (series_add(&[bad], &[T::ONE], &mut out[..1]), "a"),
            (series_add(&[T::ONE], &[bad], &mut out[..1]), "b"),
            (series_multiply(&[bad], &[T::ONE], &mut out), "a"),
            (series_multiply(&[T::ONE], &[bad], &mut out), "b"),
        ] {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: actual, .. }) if actual == name),
                "{name}: {result:?}"
            );
        }
    }
}

/// Given nonfinite numbers in separate input slots, when routines run, then they name that slot.
#[test]
fn nonfinite_scalar_and_slice_slots() {
    finite_slots::<f32>();
    finite_slots::<f64>();
}

/// Given adjacent endpoints, when either map runs at an end, then its endpoint branch is exact.
#[test]
fn adjacent_interval_endpoints_map_exactly() {
    let iv = Interval::new(1.0_f64, 1.0 + f64::EPSILON).unwrap();
    assert_eq!(iv.from_unit(-1.0).to_bits(), iv.a().to_bits());
    assert_eq!(iv.from_unit(1.0).to_bits(), iv.b().to_bits());
    assert_eq!(iv.to_unit(iv.a()).to_bits(), (-1.0_f64).to_bits());
    assert_eq!(iv.to_unit(iv.b()).to_bits(), 1.0_f64.to_bits());
    let iv = Interval::new(1.0_f32, 1.0 + f32::EPSILON).unwrap();
    assert_eq!(iv.from_unit(-1.0).to_bits(), iv.a().to_bits());
    assert_eq!(iv.from_unit(1.0).to_bits(), iv.b().to_bits());
    assert_eq!(iv.to_unit(iv.a()).to_bits(), (-1.0_f32).to_bits());
    assert_eq!(iv.to_unit(iv.b()).to_bits(), 1.0_f32.to_bits());
}
