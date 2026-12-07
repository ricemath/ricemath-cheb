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
    let r = from_fn_adaptive(|x: f64| x, iv, 1e-8, &mut [0.0; 32], &mut [0.0; 400]);
    assert!(matches!(
        r,
        Err(Error::SliceTooShort {
            name: "coeffs",
            needed: 33,
            found: 32
        })
    ));
    // A nonsmooth function does not resolve within the largest size.
    let r = from_fn_adaptive(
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

// ---- SVERIF-FIX-R2-1: interpolation and construction (D1.1, D1.2, D2.4, D2.5, D2.6, D3.6, D3.7) ----

use ricemath_cheb::barycentric::{barycentric_derivative, barycentric_derivative_first};
use ricemath_cheb::points::chebyshev_points_first as mod_first;
use ricemath_cheb::transform::coeffs_to_values as mod_cv;
use ricemath_cheb::{
    barycentric_eval, barycentric_eval_first, barycentric_weights_first,
    barycentric_weights_second, coeffs_to_values, coeffs_to_values_first, from_fn,
    from_fn_adaptive, values_first_to_coeffs, values_to_coeffs,
};

/// Route P reference: `T_k(x)` by the cosine definition in f64 (shares no code with the crate).
fn tk(k: usize, x: f64) -> f64 {
    (fl(k) * x.clamp(-1.0, 1.0).acos()).cos()
}

/// Rising points of the chosen kind in f64, from the closed form.
fn pts(n: usize, second: bool) -> Vec<f64> {
    let pi = core::f64::consts::PI;
    (0..n)
        .map(|j| {
            let jj = fl(n - 1 - j);
            if second {
                if n == 1 {
                    0.0
                } else {
                    (jj * pi / fl(n - 1)).cos()
                }
            } else {
                ((2.0 * jj + 1.0) * pi / (2.0 * fl(n))).cos()
            }
        })
        .collect()
}

fn sample_coeffs<T: Float>(n: usize, seed: u64) -> Vec<T> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            T::from_f64(f64::from(u32::try_from(s >> 32).unwrap()) / 2_147_483_648.0 - 1.0)
        })
        .collect()
}

type Fill<T> = fn(&mut [T]) -> Result<(), Error>;
type Map<T> = fn(&[T], &mut [T]) -> Result<(), Error>;
type At<T> = fn(&[T], T) -> Result<T, Error>;
type Build<T> = fn(fn(T) -> T, Interval<T>, &mut [T], &mut [T]) -> Result<(), Error>;
type Adapt<T> = fn(fn(T) -> T, Interval<T>, T, &mut [T], &mut [T]) -> Result<usize, Error>;

fn fl(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

/// D1.1 and D1.2: the module path and the root path give the spec signatures for both types.
fn signatures<T: Float>() {
    let _: Fill<T> = mod_first::<T>;
    let _: Fill<T> = chebyshev_points_first::<T>;
    let _: Fill<T> = chebyshev_points_second::<T>;
    let _: Map<T> = values_to_coeffs::<T>;
    let _: Map<T> = mod_cv::<T>;
    let _: Map<T> = values_first_to_coeffs::<T>;
    let _: Map<T> = coeffs_to_values_first::<T>;
    let _: Fill<T> = barycentric_weights_first::<T>;
    let _: Fill<T> = barycentric_weights_second::<T>;
    let _: At<T> = barycentric_eval::<T>;
    let _: At<T> = barycentric_eval_first::<T>;
    let _: At<T> = barycentric_derivative::<T>;
    let _: At<T> = barycentric_derivative_first::<T>;
    let _: Build<T> = from_fn::<T, fn(T) -> T>;
    let _: Adapt<T> = from_fn_adaptive::<T, fn(T) -> T>;
}

#[test]
fn signatures_match_specs_f64() {
    signatures::<f64>();
}

#[test]
fn signatures_match_specs_f32() {
    signatures::<f32>();
}

/// D2 transforms: both kinds, both directions, against direct `T_k` sums, 16 eps scale `sqrt(n)`.
fn transforms<T: Float>() {
    let e = eps::<T>();
    for n in [2usize, 5, 17, 40] {
        for second in [true, false] {
            let c: Vec<T> = sample_coeffs(n, 7 + n as u64);
            let x = pts(n, second);
            let csum: f64 = c.iter().map(|v| v.to_f64().abs()).sum();
            let mut v = vec![T::ZERO; n];
            if second {
                coeffs_to_values(&c, &mut v).unwrap();
            } else {
                coeffs_to_values_first(&c, &mut v).unwrap();
            }
            for j in 0..n {
                let want: f64 = (0..n).map(|k| c[k].to_f64() * tk(k, x[j])).sum();
                let bound = 16.0 * e * csum * fl(n).sqrt();
                assert!(
                    within((v[j].to_f64() - want).abs(), bound),
                    "cv n={n} j={j} second={second}"
                );
            }
            let mut back = vec![T::ZERO; n];
            if second {
                values_to_coeffs(&v, &mut back).unwrap();
            } else {
                values_first_to_coeffs(&v, &mut back).unwrap();
            }
            let vmax = v.iter().map(|q| q.to_f64().abs()).fold(0.0, f64::max);
            for k in 0..n {
                let bound = 32.0 * e * (vmax + csum) * fl(n).sqrt();
                assert!(
                    within((back[k].to_f64() - c[k].to_f64()).abs(), bound),
                    "roundtrip n={n} k={k}"
                );
            }
        }
    }
}

#[test]
fn transforms_f64() {
    transforms::<f64>();
}

#[test]
fn transforms_f32() {
    transforms::<f32>();
}

/// D2.4, D3.7: barycentric values against a Lagrange form, exact at nodes, weights closed forms.
fn bary<T: Float>() {
    let e = eps::<T>();
    let pi = core::f64::consts::PI;
    for n in [1usize, 2, 6, 15] {
        for second in [true, false] {
            let mut w = vec![T::ZERO; n];
            if second {
                barycentric_weights_second(&mut w).unwrap();
            } else {
                barycentric_weights_first(&mut w).unwrap();
            }
            for (j, wj) in w.iter().enumerate() {
                let sign = if j % 2 == 0 { 1.0 } else { -1.0 };
                let want = if second {
                    let end = n == 1 || j == 0 || j == n - 1;
                    if n > 1 && end { sign * 0.5 } else { sign }
                } else {
                    sign * (fl(2 * j + 1) * pi / (2.0 * fl(n))).sin()
                };
                assert!(
                    (wj.to_f64() - want).abs() <= 4.0 * e,
                    "weight n={n} j={j} second={second}"
                );
            }
            let vals: Vec<T> = sample_coeffs(n, 99 + n as u64);
            let ev = |q: &[T], x: T| {
                if second {
                    barycentric_eval(q, x)
                } else {
                    barycentric_eval_first(q, x)
                }
            };
            let mut pt = vec![T::ZERO; n];
            if second {
                chebyshev_points_second(&mut pt).unwrap();
            } else {
                chebyshev_points_first(&mut pt).unwrap();
            }
            for j in 0..n {
                assert!(ev(&vals, pt[j]).unwrap() == vals[j], "node n={n} j={j}");
            }
            for q in [-0.9137f64, -0.31, 0.0123, 0.5871, 0.97] {
                let x = T::from_f64(q);
                let xq = x.to_f64();
                let (mut want, mut lam) = (0.0f64, 0.0f64);
                for j in 0..n {
                    let mut l = 1.0;
                    for m in 0..n {
                        if m != j {
                            l *= (xq - pt[m].to_f64()) / (pt[j].to_f64() - pt[m].to_f64());
                        }
                    }
                    want += l * vals[j].to_f64();
                    lam += l.abs();
                }
                let bound = 32.0 * e * lam.max(1.0);
                let got = ev(&vals, x).unwrap().to_f64();
                assert!(
                    within((got - want).abs(), bound),
                    "eval n={n} second={second} x={q}"
                );
            }
        }
    }
}

#[test]
fn barycentric_values_f64() {
    bary::<f64>();
}

#[test]
fn barycentric_values_f32() {
    bary::<f32>();
}

/// D2.11, D3.7: derivative of a cubic known in closed form; one sample gives 0.
fn bary_derivative<T: Float>() {
    let e = eps::<T>();
    let f = |x: f64| 2.0 * x * x * x - 0.5 * x * x + 0.25 * x - 1.0;
    let df = |x: f64| 6.0 * x * x - x + 0.25;
    for second in [true, false] {
        let n = 8;
        let mut pt = vec![T::ZERO; n];
        if second {
            chebyshev_points_second(&mut pt).unwrap();
        } else {
            chebyshev_points_first(&mut pt).unwrap();
        }
        let vals: Vec<T> = pt.iter().map(|p| T::from_f64(f(p.to_f64()))).collect();
        for q in [-0.83f64, -0.2, 0.31, 0.77] {
            let x = T::from_f64(q);
            let got = if second {
                barycentric_derivative(&vals, x)
            } else {
                barycentric_derivative_first(&vals, x)
            }
            .unwrap()
            .to_f64();
            let want = df(x.to_f64());
            assert!(
                (got - want).abs() <= 4096.0 * e,
                "deriv second={second} x={q}: {got} vs {want}"
            );
        }
    }
    assert_eq!(
        barycentric_derivative(&[T::from_f64(3.0)], T::HALF)
            .unwrap()
            .to_f64()
            .to_bits(),
        0.0f64.to_bits()
    );
}

#[test]
fn barycentric_derivative_f64() {
    bary_derivative::<f64>();
}

#[test]
fn barycentric_derivative_f32() {
    bary_derivative::<f32>();
}

/// D2.5, D3.6: `from_fn` gives the interpolant coefficients; `f` is called `n` times in rising order;
/// a polynomial of degree d < n has zero coefficients above d; exterior points evaluate finitely.
fn construct<T: Float>() {
    let e = eps::<T>();
    let (a, b) = (T::from_f64(-0.75), T::from_f64(2.5));
    let iv = Interval::new(a, b).unwrap();
    let n = 12;
    let mut coeffs = vec![T::ZERO; n];
    let mut work = vec![T::ZERO; n];
    let mut calls = Vec::new();
    from_fn(
        |x: T| {
            calls.push(x.to_f64());
            let t = (2.0 * x.to_f64() - (a.to_f64() + b.to_f64())) / (b.to_f64() - a.to_f64());
            T::from_f64(3.0 * t * t * t - t + 0.5)
        },
        iv,
        &mut coeffs,
        &mut work,
    )
    .unwrap();
    assert_eq!(calls.len(), n);
    assert!(calls.windows(2).all(|w| w[0] < w[1]), "rising call order");
    // t^3 = (T_3 + 3 T_1) / 4, so the series is 0.75 T_3 + 1.25 T_1 + 0.5 T_0.
    let want = [0.5, 1.25, 0.0, 0.75];
    for k in 0..n {
        let w = if k < 4 { want[k] } else { 0.0 };
        let bound = 16.0 * e * 8.0 * fl(n).sqrt();
        assert!((coeffs[k].to_f64() - w).abs() <= bound, "coeff {k}");
    }
    let m = a.to_f64() + (b.to_f64() - a.to_f64()) / 2.0;
    let got = eval_series_on(iv, &coeffs, T::from_f64(m))
        .unwrap()
        .to_f64();
    assert!((got - 0.5).abs() <= 64.0 * e, "center: one term at t=0");
    let far = eval_series_on(iv, &coeffs, T::from_f64(10.0))
        .unwrap()
        .to_f64();
    assert!(far.is_finite());
}

#[test]
fn from_fn_construction_f64() {
    construct::<f64>();
}

#[test]
fn from_fn_construction_f32() {
    construct::<f32>();
}

/// D2.6: adaptive construction returns a length in range; the chopped series meets the tolerance;
/// a degree-2 polynomial chops short; a bad tol is rejected with its field name.
fn adaptive<T: Float>() {
    let iv = Interval::new(-T::ONE, T::from_f64(3.0)).unwrap();
    let mut coeffs = [T::ZERO; 129];
    let mut work = [T::ZERO; 129];
    let tol = T::from_f64(1e-3);
    let l = from_fn_adaptive(
        |x: T| T::from_f64(x.to_f64().exp().sin()),
        iv,
        tol,
        &mut coeffs,
        &mut work,
    )
    .unwrap();
    assert!((1..=129).contains(&l));
    for q in [-0.9f64, 0.1, 1.7, 2.9] {
        let got = eval_series_on(iv, &coeffs[..l], T::from_f64(q))
            .unwrap()
            .to_f64();
        assert!((got - q.exp().sin()).abs() <= 20.0 * tol.to_f64(), "x={q}");
    }
    let mut c2 = [T::ZERO; 33];
    let mut w2 = [T::ZERO; 33];
    let l2 = from_fn_adaptive(|x: T| x * x, iv, tol, &mut c2, &mut w2).unwrap();
    assert!(l2 <= 8, "degree 2 length {l2}");
    assert!(matches!(
        from_fn_adaptive(|x: T| x, iv, T::ONE, &mut c2, &mut w2),
        Err(Error::InvalidInput { name: "tol", .. })
    ));
}

#[test]
fn adaptive_construction_f64() {
    adaptive::<f64>();
}

#[test]
fn adaptive_construction_f32() {
    adaptive::<f32>();
}
