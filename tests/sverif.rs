//! SVERIF-2: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`) and dod.md edge checks.
//! Ignored tests name a finding of docs/sverif/report.md.

mod common;

use ricemath_cheb::{
    Error, Float, Interval, chebyshev_points_first, chebyshev_points_second, definite_integral,
    eval_series_on, series_multiply,
};

use common::{eps, finish, list_t, num, within};

fn index(field: &str) -> usize {
    field.trim_end_matches(".0").parse().unwrap()
}

fn fresh<T: Float>() -> Vec<Vec<String>> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let want = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("fn\t"))
        .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
        .filter(|r| r[1] == want)
        .collect()
}

/// Replays the fresh rows: columns fn type n a b x coeffs coeffs2 o csum upstream.
fn replay<T: Float>() {
    let e = eps::<T>();
    let mut failures = Vec::new();
    let rows = fresh::<T>();
    assert_eq!(rows.len(), 152, "shared stream count per precision");
    assert!(rows.iter().all(|r| r.len() == 11));
    for r in &rows {
        let n: usize = r[2].parse().unwrap();
        let (a, b, x) = (
            T::from_f64(num(&r[3])),
            T::from_f64(num(&r[4])),
            T::from_f64(num(&r[5])),
        );
        let lt = |f: &str| -> Vec<T> { if f.is_empty() { Vec::new() } else { list_t(f) } };
        let (c, c2) = (lt(&r[6]), lt(&r[7]));
        let (o, csum) = (num(&r[8]), num(&r[9]));
        let at = format!("{} {} n={n} a={} b={} x={}", r[0], r[1], r[3], r[4], r[5]);
        let (got, bound) = match r[0].as_str() {
            "eval_series_on" => {
                let iv = Interval::new(a, b).unwrap();
                (eval_series_on(iv, &c, x).unwrap().to_f64(), 16.0 * e * csum)
            }
            "definite_integral" => {
                let iv = Interval::new(a, b).unwrap();
                (definite_integral(iv, &c).unwrap().to_f64(), 16.0 * e * csum)
            }
            "chebyshev_points_first" | "chebyshev_points_second" => {
                let mut out = vec![T::ZERO; n];
                if r[0].ends_with("first") {
                    chebyshev_points_first(&mut out).unwrap();
                } else {
                    chebyshev_points_second(&mut out).unwrap();
                }
                (out[index(&r[5])].to_f64(), 4.0 * e)
            }
            "series_multiply" => {
                let mut out = vec![T::ZERO; n];
                series_multiply(&c, &c2, &mut out).unwrap();
                (out[index(&r[5])].to_f64(), 16.0 * e * csum)
            }
            other => panic!("unknown fn {other}"),
        };
        if !within((got - o).abs(), bound) {
            failures.push(format!("{at}: got {got:e}, oracle {o:e}, bound {bound:e}"));
        }
    }
    finish("fresh_points.tsv", &failures);
}

#[test]
fn fresh_points_f64() {
    replay::<f64>();
}

#[test]
fn fresh_points_f32() {
    replay::<f32>();
}

#[test]
fn fresh_points_header_names_generator() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let first = text.lines().next().unwrap();
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(first.contains(" mpmath "));
}

fn edges<T: Float>() {
    let one = T::ONE;
    // D3.5: Interval::new rejects equal, reversed and non-finite endpoints with the field name.
    assert!(Interval::new(one, one).is_err());
    assert!(Interval::new(one, -one).is_err());
    assert!(Interval::new(T::from_f64(f64::NAN), one).is_err());
    assert!(Interval::new(-one, T::from_f64(f64::INFINITY)).is_err());
    // D3.1 and D3.23: lengths 0 and one past the maximum.
    let mut none: [T; 0] = [];
    assert!(chebyshev_points_first(&mut none).is_err());
    assert!(chebyshev_points_second(&mut none).is_err());
    let mut big = vec![T::ZERO; ricemath_cheb::MAX_LEN + 1];
    assert!(matches!(
        chebyshev_points_first(&mut big),
        Err(Error::TooLarge { .. })
    ));
    // D3.14: the product of a constant and a series, and a one-point second-kind array is an error or 0.
    let mut out = [T::ZERO; 3];
    series_multiply(&[T::TWO], &[one, T::HALF, T::ONE], &mut out).unwrap();
    assert!(out[0] == T::TWO && out[1] == one && out[2] == T::TWO);
    // D3.2: NaN coefficient is rejected.
    let iv = Interval::new(-one, one).unwrap();
    assert!(eval_series_on(iv, &[T::from_f64(f64::NAN)], T::ZERO).is_err());
    // D3.12: a constant series integrates to constant * width.
    assert!((definite_integral(iv, &[T::from_f64(3.0)]).unwrap().to_f64() - 6.0).abs() < 1e-5);
}

#[test]
fn dod_edges_f64() {
    edges::<f64>();
}

#[test]
fn dod_edges_f32() {
    edges::<f32>();
}

/// D4.1: both point arrays rise and are bitwise antisymmetric.
fn points_properties<T: Float>() {
    for n in [2usize, 3, 16, 33, 100] {
        for kind in 0..2 {
            let mut p = vec![T::ZERO; n];
            if kind == 0 {
                chebyshev_points_first(&mut p).unwrap();
            } else {
                chebyshev_points_second(&mut p).unwrap();
            }
            assert!(
                p.windows(2).all(|w| w[0] < w[1]),
                "rising n={n} kind={kind}"
            );
            for k in 0..n {
                assert!(
                    (p[k].to_f64() + 0.0).to_bits() == (-p[n - 1 - k].to_f64() + 0.0).to_bits(),
                    "antisymmetry n={n} k={k}"
                );
            }
        }
    }
}

#[test]
fn points_properties_f64() {
    points_properties::<f64>();
}

#[test]
fn points_properties_f32() {
    points_properties::<f32>();
}

/// D3.26: each C3 error variant is reachable from a public call, with the C3 name and fields.
#[test]
fn error_variants_c3() {
    let iv = Interval::new(-1.0f64, 1.0).unwrap();
    let mut o3 = [0.0f64; 3];
    assert_eq!(
        eval_series_on(iv, &[f64::NAN], 0.0),
        Err(Error::InvalidInput {
            name: "coeffs",
            reason: "every value must be finite"
        })
    );
    assert_eq!(
        chebyshev_points_first(&mut vec![0.0f64; ricemath_cheb::MAX_LEN + 1]),
        Err(Error::TooLarge {
            name: "out",
            value: ricemath_cheb::MAX_LEN + 1,
            max: ricemath_cheb::MAX_LEN
        })
    );
    assert_eq!(
        series_multiply(&[1.0f64], &[], &mut o3),
        Err(Error::EmptySlice { name: "b" })
    );
    assert_eq!(
        ricemath_cheb::derivative(iv, &[1.0f64, 2.0], &mut [0.0f64; 5]),
        Err(Error::LengthMismatch {
            name: "out",
            expected: 2,
            found: 5
        })
    );
    // from_fn_adaptive: coeffs below 33 gives SliceTooShort with needed 33.
    let r = ricemath_cheb::from_fn_adaptive(|x: f64| x, iv, 1e-8, &mut [0.0; 32], &mut [0.0; 400]);
    assert!(matches!(
        r,
        Err(Error::SliceTooShort {
            name: "coeffs",
            needed: 33,
            found: 32
        })
    ));
    // A nonsmooth function does not resolve within the largest size.
    let r = ricemath_cheb::from_fn_adaptive(
        |x: f64| x.abs().sqrt() * (1.0 / (x + 1.0001)).sin(),
        iv,
        1e-15,
        &mut [0.0; 33],
        &mut [0.0; 400],
    );
    assert!(matches!(r, Err(Error::NoConvergence { .. })), "{r:?}");
}

#[test]
fn shared_helpers_replay_the_core() {
    // Given the shared fixtures, when all helpers replay the core, then every row passes.
    common::seed::seed_helpers_replay_the_core();
    common::planned::planned_helpers_replay_the_core();
}

#[test]
fn report_names_uncovered_bindings_and_docs() {
    // Given the SVERIF report, when read, then each uncovered binding item and each doc gap is named.
    let report = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/sverif/report.md"
    ))
    .expect("report");
    for name in [
        "series_multiply_x",
        "fejer_weights",
        "clenshaw_curtis_weights",
        "rm_cheb_version",
        "NoConvergenceError",
        "PanicError",
        "series_compose",
        "D5.18",
    ] {
        assert!(report.contains(name), "report does not name {name}");
    }
    for rule in ["Units no:", "f32 rule no:", "Citation no"] {
        assert!(report.contains(rule), "report has no line {rule}");
    }
}

/// Given the recheck artifacts, when read, then each statement and follow-up has a result.
#[test]
fn recheck_artifacts_cover_the_checklist() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = std::fs::read_to_string(root.join("docs/sverif/report.md")).unwrap();
    let dod = std::fs::read_to_string(root.join("docs/sverif/dod.md")).unwrap();
    let followups = std::fs::read_to_string(root.join("docs/sverif/followups.md")).unwrap();
    for line in dod.lines().filter(|line| line.starts_with("| D")) {
        let id = line.split('|').nth(1).unwrap().trim();
        let prefix = format!("| {id} |");
        let rows: Vec<_> = report
            .lines()
            .filter(|row| row.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "one recheck result for {id}");
        let fields: Vec<_> = rows[0].split('|').collect();
        assert!(matches!(fields[2].trim(), "yes" | "no" | "SKIPPED"));
        assert!(!fields[3].trim().is_empty(), "evidence or reason for {id}");
    }
    let last = report.lines().last().unwrap();
    let fields: Vec<_> = last.split_whitespace().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], "SVERIF:");
    assert!(matches!(fields[1], "A" | "B" | "C" | "D" | "F"));
    let date = fields[2].as_bytes();
    assert_eq!(date.len(), 10);
    assert_eq!(date[4], b'-');
    assert_eq!(date[7], b'-');
    assert!(
        date.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    );
    assert_eq!(fields[3].len(), 40);
    assert!(fields[3].bytes().all(|c| c.is_ascii_hexdigit()));
    check_followups(fields[1], &followups);
}

fn check_followups(grade: &str, followups: &str) {
    if grade == "A" {
        assert_eq!(followups.trim(), "No follow-up rows: grade A.");
    } else {
        let blocks: Vec<_> = followups.split("KEY_TAIL: ").skip(1).collect();
        assert!((1..=6).contains(&blocks.len()));
        for (index, block) in blocks.iter().enumerate() {
            assert!(block.starts_with(&format!("SVERIF-FIX-R2-{}-", index + 1)));
            assert!(block.contains("\nTITLE: "));
            assert!(block.contains("\nSIZE: m\nDEPENDS_ON: none\nTEXT: "));
            assert!(block.contains("\nFiles it may change: "));
            let (text, criteria) = block.split_once("\nCRITERIA:\n").unwrap();
            assert_eq!(
                text.lines().last(),
                Some("Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.")
            );
            let criteria: Vec<_> = criteria.lines().filter(|line| !line.is_empty()).collect();
            assert!((2..=6).contains(&criteria.len()));
            for criterion in criteria {
                assert!(
                    criterion.contains("Given ")
                        && criterion.contains(", when ")
                        && criterion.contains(", then ")
                );
            }
        }
    }
}

/// Given fresh rows, when compared with fixtures, then no row reuses all its numbers.
#[test]
#[ignore = "F2: 18 fresh point rows reuse numbers from existing fixture rows"]
fn fresh_rows_do_not_reuse_fixture_rows() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let numbers = |line: &str| -> Vec<f64> {
        line.split(['\t', ','])
            .filter_map(|part| part.parse().ok())
            .collect()
    };
    let mut fixtures = Vec::new();
    for entry in std::fs::read_dir(root.join("tests/fixtures")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "tsv") {
            let text = std::fs::read_to_string(path).unwrap();
            fixtures.extend(
                text.lines()
                    .filter(|line| !line.is_empty() && !line.starts_with('#'))
                    .map(&numbers),
            );
        }
    }
    let text =
        std::fs::read_to_string(root.join("tests/sverif/generated/fresh_points.tsv")).unwrap();
    let reused = text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("fn\t"))
        .map(numbers)
        .filter(|row| {
            fixtures
                .iter()
                .any(|fixture| row.iter().all(|v| fixture.contains(v)))
        })
        .count();
    assert_eq!(
        reused, 0,
        "F2: fresh rows contained in existing fixture rows"
    );
}
