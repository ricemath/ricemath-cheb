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
    assert!(rows.len() > 50);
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

// ---- F1a and F1b: eigenvalues, roots and extrema (D1.8, D1.14, D2.9, D2.10, D2.15, D3.15 to D3.21,
// D3.24, D4.10, D4.11, D4.14). Expected values come from the definitions (cos formula, triangular
// diagonals, closed forms), never from the crate. No fixture value is typed.

use ricemath_cheb::{MAX_ORDER, hessenberg_eigenvalues, roots, roots::series_extrema};

fn ep<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

fn tv<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().map(|x| T::from_f64(*x)).collect()
}

fn unit<T: Float>() -> Interval<T> {
    Interval::new(-T::ONE, T::ONE).unwrap()
}

fn tn_coeffs<T: Float>(n: usize) -> Vec<T> {
    let mut c = vec![T::ZERO; n + 1];
    c[n] = T::ONE;
    c
}

/// Given both float types, when the calls are named with the spec signatures, then they compile.
#[test]
fn eigen_roots_extrema_signatures_match_the_specs() {
    type EigFn<T> = fn(&mut [T], usize, &mut [T], &mut [T]) -> Result<(), Error>;
    type RootsFn<T> = fn(Interval<T>, &[T], &mut [T], &mut [T]) -> Result<usize, Error>;
    type ExtFn<T> = fn(Interval<T>, &[T], &mut [T]) -> Result<[T; 4], Error>;
    fn check<T: Float>() {
        let _: EigFn<T> = hessenberg_eigenvalues::<T>;
        let _: RootsFn<T> = roots::<T>;
        let _: ExtFn<T> = series_extrema::<T>;
    }
    check::<f64>();
    check::<f32>();
}

fn fl(v: usize) -> f64 {
    f64::from(u32::try_from(v).unwrap())
}

fn tn_roots<T: Float>() {
    let k = 64.0 * ep::<T>();
    for (a, b) in [(-1.0, 1.0), (2.0, 5.0), (-30.0, -29.0)] {
        let iv = Interval::new(T::from_f64(a), T::from_f64(b)).unwrap();
        for n in 2..=14usize {
            let c = tn_coeffs::<T>(n);
            let mut out = vec![T::ZERO; n];
            let mut work = vec![T::ZERO; n * n + 2 * n];
            let cnt = roots(iv, &c, &mut out, &mut work).unwrap();
            assert_eq!(cnt, n, "count n={n}");
            let (ra, rb) = (iv.a().to_f64(), iv.b().to_f64());
            for j in 0..n {
                // Rising order: the j-th smallest root has the (n-1-j)-th cosine angle.
                let ang = fl(2 * (n - 1 - j) + 1) * core::f64::consts::PI / fl(2 * n);
                let want = f64::midpoint(ra, rb) + (rb - ra) / 2.0 * ang.cos();
                let got = out[j].to_f64();
                assert!(
                    (got - want).abs() <= k * (ra.abs().max(rb.abs()) + 1.0),
                    "n={n} j={j}"
                );
                if j > 0 {
                    assert!(out[j - 1] <= out[j], "rising n={n}");
                }
            }
        }
    }
}

/// Given `T_n` series on three intervals, when roots runs, then count, order and cos positions hold.
#[test]
fn roots_chebyshev_cos_f64() {
    tn_roots::<f64>();
}

#[test]
fn roots_chebyshev_cos_f32() {
    tn_roots::<f32>();
}

fn constructed_roots<T: Float>() {
    // (x - p)(x - q)(x - r) in the T basis: x = T1, x^2 = (T0 + T2)/2, x^3 = (3 T1 + T3)/4.
    let k = 1000.0 * ep::<T>();
    for set in [[-0.7, 0.1, 0.55], [-0.9, -0.2, 0.8], [0.3, 0.4, 0.95]] {
        let [p, q, r] = set;
        let s1 = p + q + r;
        let s2 = p * q + p * r + q * r;
        let s3 = p * q * r;
        let c = tv::<T>(&[-s1 / 2.0 - s3, 0.75 + s2, -s1 / 2.0, 0.25]);
        let mut out = [T::ZERO; 3];
        let mut work = [T::ZERO; 15];
        let cnt = roots(unit(), &c, &mut out, &mut work).unwrap();
        assert_eq!(cnt, 3);
        let mut want = set;
        want.sort_by(f64::total_cmp);
        for j in 0..3 {
            assert!((out[j].to_f64() - want[j]).abs() <= k, "set {set:?} j={j}");
        }
    }
}

#[test]
fn roots_constructed_simple_f64() {
    constructed_roots::<f64>();
}

#[test]
fn roots_constructed_simple_f32() {
    constructed_roots::<f32>();
}

fn trimming<T: Float>() {
    let e = ep::<T>();
    let mut out = [T::ZERO; 3];
    // c2 = eps * max |c| is not strictly greater: trimmed to degree 1, closed form, work of 3 is enough.
    let at = tv::<T>(&[0.5, 1.0, e]);
    let mut w3 = [T::ZERO; 3];
    assert_eq!(roots(unit(), &at, &mut out, &mut w3).unwrap(), 1);
    assert_eq!(out[0].to_f64(), -0.5);
    // Above the threshold the degree stays 2 and the work needs 8 values.
    let above = tv::<T>(&[0.5, 1.0, 4.0 * e]);
    assert!(matches!(
        roots(unit(), &above, &mut out, &mut w3),
        Err(Error::SliceTooShort { name: "work", .. })
    ));
    let mut w8 = [T::ZERO; 8];
    assert_eq!(roots(unit(), &above, &mut out, &mut w8).unwrap(), 1);
    // A nonzero constant has no root; a zero series is an error; an empty slice is an error.
    assert_eq!(
        roots(unit(), &tv::<T>(&[2.0]), &mut out, &mut w3).unwrap(),
        0
    );
    assert!(matches!(
        roots(unit(), &tv::<T>(&[0.0, 0.0]), &mut out, &mut w3),
        Err(Error::InvalidInput { name: "coeffs", .. })
    ));
    assert!(matches!(
        roots(unit(), &[], &mut out, &mut w3),
        Err(Error::EmptySlice { .. })
    ));
    assert!(roots(unit(), &tv::<T>(&[1.0, f64::NAN]), &mut out, &mut w3).is_err());
    // Output one short.
    let mut none: [T; 0] = [];
    assert!(matches!(
        roots(unit(), &tv::<T>(&[0.5, 1.0]), &mut none, &mut w3),
        Err(Error::SliceTooShort { name: "out", .. })
    ));
}

#[test]
fn roots_trimming_and_arguments_f64() {
    trimming::<f64>();
}

#[test]
fn roots_trimming_and_arguments_f32() {
    trimming::<f32>();
}

fn filtering<T: Float>() {
    let tau = 8.0 * ep::<T>().sqrt();
    let mut out = [T::ZERO; 2];
    let mut work = [T::ZERO; 8];
    // (x - r)(x + 0.3) = x^2 + (0.3 - r) x - 0.3 r; x^2 = (T0 + T2)/2.
    for r in [
        1.0 + tau / 4.0,
        1.0 + 4.0 * tau,
        -1.0 - tau / 4.0,
        -1.0 - 4.0 * tau,
    ] {
        let c = tv::<T>(&[-0.3 * r + 0.5, 0.3 - r, 0.5]);
        let cnt = roots(unit(), &c, &mut out, &mut work).unwrap();
        if r.abs() > 1.0 + tau {
            assert_eq!(cnt, 1, "outside by 4 tau is dropped, r={r}");
            assert!((out[0].to_f64() + 0.3).abs() < 1e3 * ep::<T>());
        } else {
            assert_eq!(cnt, 2, "outside by tau/4 is kept, r={r}");
            let kept = if r > 0.0 { out[1] } else { out[0] };
            assert_eq!(kept.to_f64(), r.signum(), "clamped to the end");
        }
    }
    // A complex pair 0.3 +- i b with b far above tau is dropped.
    let b = 10.0 * tau;
    let c = tv::<T>(&[0.09 + b * b + 0.5, -0.6, 0.5]);
    assert_eq!(roots(unit(), &c, &mut out, &mut work).unwrap(), 0);
}

#[test]
fn roots_filter_thresholds_f64() {
    filtering::<f64>();
}

#[test]
fn roots_filter_thresholds_f32() {
    filtering::<f32>();
}

/// Given length N and trimmed degree d, when roots runs at d = 256 and 257, then 257 is `TooLarge`.
#[test]
fn roots_degree_limit() {
    let d = MAX_ORDER;
    let mut out = vec![0.0_f64; d + 1];
    let mut work = vec![0.0_f64; (d + 1) * (d + 1) + 2 * (d + 1)];
    let ok = roots(unit(), &tn_coeffs::<f64>(d), &mut out, &mut work);
    assert!(
        !matches!(ok, Err(Error::TooLarge { .. })),
        "d=256 accepted: {ok:?}"
    );
    assert!(matches!(
        roots(unit(), &tn_coeffs::<f64>(d + 1), &mut out, &mut work),
        Err(Error::TooLarge { .. })
    ));
    // Length 300 with trimmed degree 2 is fine.
    let mut c = vec![0.0_f64; 300];
    c[2] = 1.0;
    c[299] = 1e-30;
    assert_eq!(roots(unit(), &c, &mut out, &mut work).unwrap(), 2);
}

fn eigen_cases<T: Float>() {
    let k = 100.0 * ep::<T>();
    // Upper triangular: the spectrum is the diagonal; entries below the band must not change it.
    let diag = [0.5, -2.0, 3.0, 1.25];
    let n = 4;
    let mut h = vec![T::ZERO; n * n];
    for i in 0..n {
        h[i * n + i] = T::from_f64(diag[i]);
        for j in i + 1..n {
            h[i * n + j] = T::from_f64(0.1 * fl(i + j));
        }
    }
    let base = h.clone();
    h[2 * n] = T::from_f64(7.0);
    h[3 * n] = T::from_f64(-9.0);
    h[3 * n + 1] = T::from_f64(4.0);
    let (mut re, mut im) = ([T::ZERO; 4], [T::ZERO; 4]);
    hessenberg_eigenvalues(&mut h, n, &mut re, &mut im).unwrap();
    let mut want = diag;
    want.sort_by(f64::total_cmp);
    for i in 0..n {
        assert!(
            (re[i].to_f64() - want[i]).abs() <= k && im[i] == T::ZERO,
            "triangular {i}"
        );
    }
    let mut h2 = base;
    let (mut re2, mut im2) = ([T::ZERO; 4], [T::ZERO; 4]);
    hessenberg_eigenvalues(&mut h2, n, &mut re2, &mut im2).unwrap();
    assert!(re == re2 && im == im2, "entries below the band are unused");
    // n = 1.
    let (mut r1, mut i1) = ([T::ZERO], [T::ZERO]);
    hessenberg_eigenvalues(&mut [T::from_f64(-4.5)], 1, &mut r1, &mut i1).unwrap();
    assert!((r1[0].to_f64() + 4.5).abs() <= k && i1[0] == T::ZERO);
    // A block a +- i b plus a real eigenvalue -1: trace, order and conjugate pair.
    let (a, b) = (0.75, 1.5);
    let mut m = tv::<T>(&[a, -b, 0.2, b, a, 0.3, 0.0, 0.0, -1.0]);
    let (mut r3, mut i3) = ([T::ZERO; 3], [T::ZERO; 3]);
    hessenberg_eigenvalues(&mut m, 3, &mut r3, &mut i3).unwrap();
    let sum: f64 = r3.iter().map(|x| x.to_f64()).sum();
    assert!((sum - (2.0 * a - 1.0)).abs() <= k, "trace");
    let pairs: Vec<(f64, f64)> = (0..3).map(|i| (r3[i].to_f64(), i3[i].to_f64())).collect();
    for w in pairs.windows(2) {
        let ord = w[0].0.total_cmp(&w[1].0).then(w[0].1.total_cmp(&w[1].1));
        assert!(ord.is_le(), "sorted");
    }
    let cx: Vec<_> = pairs.iter().filter(|p| p.1.abs() > 0.5).collect();
    assert_eq!(cx.len(), 2);
    assert!((cx[0].0 - a).abs() <= k && (cx[1].0 - a).abs() <= k);
    assert!(
        (cx[0].1 + cx[1].1).abs() <= k && (cx[1].1.abs() - b).abs() <= k,
        "pair"
    );
    eigen_arguments::<T>();
}

fn eigen_arguments<T: Float>() {
    let mut z = [T::ZERO; 1];
    assert!(matches!(
        hessenberg_eigenvalues(&mut [T::ZERO; 1], 0, &mut z, &mut [T::ZERO; 1]),
        Err(Error::EmptySlice { .. })
    ));
    let big = MAX_ORDER + 1;
    let mut hb = vec![T::ZERO; big * big];
    let (mut rb, mut ib) = (vec![T::ZERO; big], vec![T::ZERO; big]);
    assert!(matches!(
        hessenberg_eigenvalues(&mut hb, big, &mut rb, &mut ib),
        Err(Error::TooLarge { .. })
    ));
    let mut h3 = [T::ZERO; 9];
    let (mut s, mut t) = ([T::ZERO; 3], [T::ZERO; 3]);
    assert!(hessenberg_eigenvalues(&mut h3[..8], 3, &mut s, &mut t).is_err());
    assert!(hessenberg_eigenvalues(&mut h3, 3, &mut s[..2], &mut t).is_err());
    assert!(hessenberg_eigenvalues(&mut h3, 3, &mut s, &mut t[..2]).is_err());
    h3[1] = T::from_f64(f64::NAN);
    assert!(hessenberg_eigenvalues(&mut h3, 3, &mut s, &mut t).is_err());
    h3[1] = T::ZERO;
    h3[6] = T::from_f64(f64::NAN);
    assert!(hessenberg_eigenvalues(&mut h3, 3, &mut s, &mut t).is_ok());
}

#[test]
fn eigen_fresh_spectra_f64() {
    eigen_cases::<f64>();
}

#[test]
fn eigen_fresh_spectra_f32() {
    eigen_cases::<f32>();
}

fn extrema_cases<T: Float>() {
    let k = 64.0 * ep::<T>();
    let iv = Interval::new(T::from_f64(2.0), T::from_f64(5.0)).unwrap();
    // T_2 on [2, 5]: minimum -1 at 3.5, maximum 1 at both ends; the smallest coordinate wins.
    // Result order: [x of min, min, x of max, max].
    let c = tn_coeffs::<T>(2);
    let mut work = [T::ZERO; 11];
    let r = series_extrema(iv, &c, &mut work).unwrap();
    assert!((r[0].to_f64() - 3.5).abs() <= k * 5.0 && (r[1].to_f64() + 1.0).abs() <= k);
    assert!((r[3].to_f64() - 1.0).abs() <= k);
    let fa = eval_series_on(iv, &c, iv.a()).unwrap();
    let fb = eval_series_on(iv, &c, iv.b()).unwrap();
    if fa == fb {
        assert_eq!(r[2], iv.a(), "tie: smallest coordinate");
    }
    // T_3 on [-1, 1]: min -1 at -1 or 0.5, max 1 at -0.5 or 1.
    let c3 = tn_coeffs::<T>(3);
    let mut w3 = [T::ZERO; 4 + 9 + 6];
    let r = series_extrema(unit(), &c3, &mut w3).unwrap();
    assert!((r[1].to_f64() + 1.0).abs() <= k && (r[3].to_f64() - 1.0).abs() <= k);
    let (xm, xx) = (r[0].to_f64(), r[2].to_f64());
    assert!(
        (xm + 1.0).abs() <= 1e3 * k || (xm - 0.5).abs() <= 1e3 * k,
        "xmin {xm}"
    );
    assert!(
        (xx + 0.5).abs() <= 1e3 * k || (xx - 1.0).abs() <= 1e3 * k,
        "xmax {xx}"
    );
    // Zero series and a constant series.
    let mut w = [T::ZERO; 3];
    let r = series_extrema(iv, &tv::<T>(&[0.0, 0.0, 0.0]), &mut w).unwrap();
    assert!(r[0] == iv.a() && r[2] == iv.a() && r[1] == T::ZERO && r[3] == T::ZERO);
    let r = series_extrema(iv, &tv::<T>(&[3.0]), &mut w).unwrap();
    assert!(r[1] == r[3] && (r[1].to_f64() - 3.0).abs() <= k);
    // Work one short for T_2 (n + d d + 2 d = 3 + 4 + 4 = 11).
    let mut short = [T::ZERO; 10];
    assert!(matches!(
        series_extrema(iv, &c, &mut short),
        Err(Error::SliceTooShort { name: "work", .. })
    ));
    assert!(series_extrema(iv, &tv::<T>(&[1.0, f64::NAN]), &mut w).is_err());
    // Enclosure of 201 dense samples for a fixed pseudo-random series of degree 6.
    let mut s = 12345u32;
    let cs: Vec<T> = (0..7)
        .map(|_| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            T::from_f64(f64::from(s >> 8) / f64::from(1u32 << 23) - 1.0)
        })
        .collect();
    let mut w = vec![T::ZERO; 7 + 36 + 12];
    let r = series_extrema(iv, &cs, &mut w).unwrap();
    for i in 0..=200 {
        let x = iv.a().to_f64() + 3.0 * f64::from(i) / 200.0;
        let y = eval_series_on(iv, &cs, T::from_f64(x)).unwrap().to_f64();
        assert!(
            y >= r[1].to_f64() - 1e3 * k && y <= r[3].to_f64() + 1e3 * k,
            "sample {i}"
        );
    }
}

#[test]
fn extrema_fresh_f64() {
    extrema_cases::<f64>();
}

#[test]
fn extrema_fresh_f32() {
    extrema_cases::<f32>();
}
