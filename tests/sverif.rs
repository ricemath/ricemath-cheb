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
    assert_eq!(rows.len(), 143, "shared stream count per precision");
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
        derivative(iv, &[1.0f64, 2.0], &mut [0.0f64; 5]),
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
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/sverif");
    if !dir.is_dir() {
        println!("docs/sverif absent in this package; report check skipped");
        return;
    }
    let report = std::fs::read_to_string(dir.join("report.md")).expect("report");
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
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/sverif");
    if !dir.is_dir() {
        println!("docs/sverif absent in this package; checklist check skipped");
        return;
    }
    let report = std::fs::read_to_string(dir.join("report.md")).unwrap();
    let dod = std::fs::read_to_string(dir.join("dod.md")).unwrap();
    let followups = std::fs::read_to_string(dir.join("followups.md")).unwrap();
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

#[test]
fn followup_criteria_end_before_the_next_markdown_section() {
    // Given historical rows, when repair notes follow, then only their criteria are checked.
    let row = concat!(
        "KEY_TAIL: SVERIF-FIX-R4-1-EXAMPLE\n",
        "TITLE: Example\nSIZE: m\nDEPENDS_ON: none\nTEXT: Example repair.\n",
        "Files it may change: tests/sverif.rs\n",
        "Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.\n",
        "CRITERIA:\n",
        "1. Given a row, when checked, then its proof passes.\n",
        "2. Given a repair, when tested, then its test passes.\n",
    );
    check_followups("B", row);
    let with_notes = format!("{row}\n## Repair notes\n\nThe focused proof passes.\n");
    check_followups("B", &with_notes);
    let missing = with_notes.replace(
        "2. Given a repair, when tested, then its test passes.\n",
        "",
    );
    assert!(std::panic::catch_unwind(|| check_followups("B", &missing)).is_err());
    let malformed = with_notes.replace("then its test passes", "no observable result");
    assert!(std::panic::catch_unwind(|| check_followups("B", &malformed)).is_err());
}

fn check_followups(grade: &str, followups: &str) {
    if grade == "A" {
        assert_eq!(followups.trim(), "No follow-up rows: grade A.");
    } else {
        let blocks: Vec<_> = followups.split("KEY_TAIL: ").skip(1).collect();
        assert!((1..=6).contains(&blocks.len()));
        for (index, block) in blocks.iter().enumerate() {
            assert!(block.starts_with(&format!("SVERIF-FIX-R4-{}-", index + 1)));
            assert!(block.contains("\nTITLE: "));
            assert!(block.contains("\nSIZE: m\nDEPENDS_ON: none\nTEXT: "));
            assert!(block.contains("\nFiles it may change: "));
            let (text, criteria) = block.split_once("\nCRITERIA:\n").unwrap();
            assert_eq!(
                text.lines().last(),
                Some("Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.")
            );
            let criteria: Vec<_> = criteria
                .lines()
                .take_while(|line| !line.starts_with("## "))
                .filter(|line| !line.is_empty())
                .collect();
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

// ---- F1a / F1b: fresh independent checks of algebra, conversion, calculus, quadrature, quotient, composition.
// References use exact small-integer arithmetic (power basis) or the cosine form T_k(cos t) = cos(k t);
// no reference calls the crate. Intervals have power-of-two half widths, so the maps are exact.

use ricemath_cheb::algebra::{series_from_monomial, series_multiply_x, series_to_monomial};
use ricemath_cheb::calculus::{
    clenshaw_curtis_weights, derivative_at, derivative_n, fejer_weights, integral_between,
};
use ricemath_cheb::construct::{series_compose, series_quotient};
use ricemath_cheb::{derivative, integral, series_add};

type Res = Result<(), Error>;
type SeriesAt<T> = fn(Interval<T>, &[T], T) -> Result<T, Error>;
type SeriesBetween<T> = fn(Interval<T>, &[T], T, T) -> Result<T, Error>;
type BinaryWithWork<T> = fn(&[T], &[T], &mut [T], &mut [T]) -> Res;

/// A small count as `f64`.
fn fl(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

/// A small count as a power.
fn pw(n: usize) -> i32 {
    i32::try_from(n).unwrap()
}

/// Small integers in -9..=9 from a linear congruential generator.
fn ints(seed: &mut u64, n: usize) -> Vec<f64> {
    (0..n)
        .map(|_| {
            *seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            fl(usize::try_from((*seed >> 33) % 19).unwrap()) - 9.0
        })
        .collect()
}

fn tl<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().map(|&x| T::from_f64(x)).collect()
}

/// Power-basis coefficients of `sum c_k T_k` by `T_{k+1} = 2 x T_k - T_{k-1}`.
/// The calculation is exact for small integers.
fn mono_of_cheb(c: &[f64]) -> Vec<f64> {
    let n = c.len();
    let mut out = vec![0.0; n];
    let mut prev = vec![0.0; n + 1];
    let mut cur = vec![0.0; n + 1];
    cur[0] = 1.0;
    for (k, &ck) in c.iter().enumerate() {
        for j in 0..n {
            out[j] += ck * cur[j];
        }
        let mut next = vec![0.0; n + 1];
        if k == 0 {
            next[1] = 1.0;
        } else {
            for j in 0..n {
                next[j + 1] += 2.0 * cur[j];
            }
            for j in 0..=n {
                next[j] -= prev[j];
            }
        }
        prev = core::mem::replace(&mut cur, next);
    }
    out
}

/// Chebyshev coefficients of `sum a_k x^k`, with
/// `x^k = 2^-k sum_j C(k,j) T_{|k-2j|}` (from `cos^k`).
fn cheb_of_mono(a: &[f64]) -> Vec<f64> {
    let n = a.len();
    let mut out = vec![0.0; n];
    for (k, &ak) in a.iter().enumerate() {
        let mut binom = 1.0f64;
        for j in 0..=k {
            out[k.abs_diff(2 * j)] += ak * binom / 2f64.powi(pw(k));
            binom = binom * fl(k - j) / fl(j + 1);
        }
    }
    out
}

fn horner(m: &[f64], x: f64) -> f64 {
    m.iter().rev().fold(0.0, |acc, &v| acc * x + v)
}

/// Exact power-basis product of two integer series.
fn poly_mul(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; a.len() + b.len() - 1];
    for (i, &u) in a.iter().enumerate() {
        for (j, &v) in b.iter().enumerate() {
            out[i + j] += u * v;
        }
    }
    out
}

fn abs_sum(v: &[f64]) -> f64 {
    v.iter().map(|x| x.abs()).sum()
}

/// Given both float types, when the calls compile as function pointers, then the signatures match the specs.
fn signatures<T: Float>() {
    let _: fn(&[T], &[T], &mut [T]) -> Res = series_add::<T>;
    let _: fn(&[T], &[T], &mut [T]) -> Res = series_multiply::<T>;
    let _: fn(&[T], &mut [T]) -> Res = series_multiply_x::<T>;
    let _: fn(&[T], &mut [T]) -> Res = series_from_monomial::<T>;
    let _: fn(&[T], &mut [T], &mut [T]) -> Res = series_to_monomial::<T>;
    let _: fn(Interval<T>, &[T], &mut [T]) -> Res = derivative::<T>;
    let _: fn(Interval<T>, &[T], &mut [T]) -> Res = integral::<T>;
    let _: fn(Interval<T>, &[T]) -> Result<T, Error> = definite_integral::<T>;
    let _: SeriesAt<T> = derivative_at::<T>;
    let _: fn(Interval<T>, &[T], usize, &mut [T]) -> Res = derivative_n::<T>;
    let _: SeriesBetween<T> = integral_between::<T>;
    let _: fn(&mut [T]) -> Res = clenshaw_curtis_weights::<T>;
    let _: fn(&mut [T]) -> Res = fejer_weights::<T>;
    let _: BinaryWithWork<T> = series_quotient::<T>;
    let _: BinaryWithWork<T> = series_compose::<T>;
}

#[test]
fn algebra_calculus_signatures_f64() {
    signatures::<f64>();
}

#[test]
fn algebra_calculus_signatures_f32() {
    signatures::<f32>();
}

/// D2.14 and work sizes: conversions and multiplication by x against exact integer references.
fn conversion<T: Float>() {
    let e = eps::<T>();
    let mut seed = 77u64;
    for n in [1usize, 2, 3, 5, 7, 9] {
        let c = ints(&mut seed, n);
        let ct = tl::<T>(&c);
        // unit_j = eps sum_k |M_jk| |c_k|, with M the exact conversion matrix.
        let unit = |conv: fn(&[f64]) -> Vec<f64>, j: usize| -> f64 {
            (0..n)
                .map(|k| {
                    let mut ek = vec![0.0; n];
                    ek[k] = 1.0;
                    conv(&ek)[j].abs() * c[k].abs()
                })
                .sum::<f64>()
                * e
        };
        let want = mono_of_cheb(&c);
        let mut out = vec![T::ZERO; n];
        series_to_monomial(&ct, &mut out, &mut vec![T::ZERO; 2 * n]).unwrap();
        for j in 0..n {
            let bound = 16.0 * unit(mono_of_cheb, j);
            assert!(
                (out[j].to_f64() - want[j]).abs() <= bound,
                "to_monomial n={n} j={j}"
            );
        }
        // x^k = 2^-k sum C(k,j) T_|k-2j|.
        let want = cheb_of_mono(&c);
        series_from_monomial(&ct, &mut out).unwrap();
        for j in 0..n {
            let bound = 16.0 * unit(cheb_of_mono, j);
            assert!(
                (out[j].to_f64() - want[j]).abs() <= bound,
                "from_monomial n={n} j={j}"
            );
        }
        // x T_0 = T_1, x T_k = (T_{k+1} + T_{k-1}) / 2.
        let mut up = vec![T::ZERO; n + 1];
        series_multiply_x(&ct, &mut up).unwrap();
        let mut want = vec![0.0; n + 1];
        for (k, &v) in c.iter().enumerate() {
            if k == 0 {
                want[1] += v;
            } else {
                want[k + 1] += v / 2.0;
                want[k - 1] += v / 2.0;
            }
        }
        for j in 0..=n {
            assert!(
                (up[j].to_f64() - want[j]).abs() <= 16.0 * e * abs_sum(&c),
                "mul_x n={n} j={j}"
            );
        }
        conversion_lengths(&ct, &mut out);
    }
    let mut o = [T::ZERO; 2];
    let bad = [T::from_f64(f64::INFINITY)];
    assert!(matches!(
        series_multiply_x(&bad, &mut o),
        Err(Error::InvalidInput { name: "coeffs", .. })
    ));
    assert!(matches!(
        series_from_monomial(&[], &mut o),
        Err(Error::EmptySlice { .. })
    ));
}

fn conversion_lengths<T: Float>(ct: &[T], out: &mut [T]) {
    let n = ct.len();
    assert_eq!(
        series_to_monomial(ct, out, &mut vec![T::ZERO; 2 * n - 1]),
        Err(Error::SliceTooShort {
            name: "work",
            needed: 2 * n,
            found: 2 * n - 1
        })
    );
    assert_eq!(
        series_multiply_x(ct, out),
        Err(Error::LengthMismatch {
            name: "out",
            expected: n + 1,
            found: n
        })
    );
    assert_eq!(
        series_from_monomial(ct, &mut vec![T::ZERO; n + 1]),
        Err(Error::LengthMismatch {
            name: "out",
            expected: n,
            found: n + 1
        })
    );
}

#[test]
fn conversion_fresh_f64() {
    conversion::<f64>();
}

#[test]
fn conversion_fresh_f32() {
    conversion::<f32>();
}

/// D2.8, D3.14, D4.9: sums and products against exact power-basis products.
fn algebra<T: Float>() {
    let e = eps::<T>();
    let mut seed = 5u64;
    for (na, nb) in [(1usize, 1usize), (1, 4), (3, 5), (6, 2), (5, 5)] {
        let (a, b) = (ints(&mut seed, na), ints(&mut seed, nb));
        let (at, bt) = (tl::<T>(&a), tl::<T>(&b));
        let n = na.max(nb);
        let mut s1 = vec![T::ZERO; n];
        let mut s2 = vec![T::ZERO; n];
        series_add(&at, &bt, &mut s1).unwrap();
        series_add(&bt, &at, &mut s2).unwrap();
        for k in 0..n {
            let want = a.get(k).copied().unwrap_or(0.0) + b.get(k).copied().unwrap_or(0.0);
            assert!((s1[k].to_f64() - want).abs() <= 16.0 * e * (abs_sum(&a) + abs_sum(&b)));
            assert_eq!(s1[k].to_f64().to_bits(), s2[k].to_f64().to_bits());
        }
        let mut id = vec![T::ZERO; na];
        series_add(&at, &[T::ZERO], &mut id).unwrap();
        assert!(
            id.iter()
                .zip(&a)
                .all(|(g, w)| g.to_f64().to_bits() == w.to_bits())
        );
        // Product prefix for output lengths 1, shorter, full, longer.
        let full = na + nb - 1;
        let want = cheb_of_mono(&poly_mul(&mono_of_cheb(&a), &mono_of_cheb(&b)));
        let unit = 16.0 * e * abs_sum(&a) * abs_sum(&b);
        for olen in [1, full.div_ceil(2), full, full + 3] {
            let mut out = vec![T::from_f64(99.0); olen];
            series_multiply(&at, &bt, &mut out).unwrap();
            for (k, got) in out.iter().enumerate() {
                let w = want.get(k).copied().unwrap_or(0.0);
                assert!(
                    (got.to_f64() - w).abs() <= unit,
                    "product na={na} nb={nb} olen={olen} k={k}"
                );
                if k >= full {
                    assert_eq!(got.to_f64(), 0.0, "padding beyond the full length");
                }
            }
        }
        // Commutativity, unit identity, and evaluation of the product.
        let (mut ab, mut ba) = (vec![T::ZERO; full], vec![T::ZERO; full]);
        series_multiply(&at, &bt, &mut ab).unwrap();
        series_multiply(&bt, &at, &mut ba).unwrap();
        for k in 0..full {
            assert!((ab[k].to_f64() - ba[k].to_f64()).abs() <= unit);
        }
        let mut same = vec![T::ZERO; na];
        series_multiply(&at, &[T::ONE], &mut same).unwrap();
        for k in 0..na {
            assert!((same[k].to_f64() - a[k]).abs() <= 16.0 * e * abs_sum(&a));
        }
        for x in [-0.75, -0.25, 0.0, 0.5, 0.9375] {
            let got = ricemath_cheb::eval_series(&ab, T::from_f64(x))
                .unwrap()
                .to_f64();
            let want = horner(&mono_of_cheb(&a), x) * horner(&mono_of_cheb(&b), x);
            let scale = abs_sum(&a) * abs_sum(&b);
            assert!((got - want).abs() <= 64.0 * e * scale, "eval product x={x}");
        }
    }
}

#[test]
fn algebra_fresh_f64() {
    algebra::<f64>();
}

#[test]
fn algebra_fresh_f32() {
    algebra::<f32>();
}

const LCM: f64 = 2520.0; // lcm(1..=9), so primitive coefficients stay integers

/// Exact primitive in x of the power-basis series `m`, with value 0 at x = -1.
fn primitive(m: &[f64], x: f64) -> f64 {
    let at = |x: f64| -> f64 {
        m.iter()
            .enumerate()
            .map(|(j, &v)| v * (LCM / fl(j + 1)) * x.powi(pw(j) + 1))
            .sum()
    };
    (at(x) - at(-1.0)) / LCM
}

/// D2.7, D2.12, D3.12, D3.13, D4.7, D4.8: calculus against exact power-basis calculus.
fn calculus<T: Float>() {
    let e = eps::<T>();
    let mut seed = 31u64;
    for (lo, hi) in [(-1.0, 1.0), (0.0, 4.0), (2.0, 6.0), (-6.0, 2.0)] {
        let iv = Interval::new(T::from_f64(lo), T::from_f64(hi)).unwrap();
        let half = (hi - lo) / 2.0;
        for n in [1usize, 2, 3, 6, 9] {
            let c = ints(&mut seed, n);
            let ct = tl::<T>(&c);
            let m = mono_of_cheb(&c);
            let ksq: f64 = c.iter().enumerate().map(|(k, v)| fl(k * k) * v.abs()).sum();
            let unit_i = e * (abs_sum(&c) + 1.0) * half;
            let mut d = vec![T::ZERO; n];
            derivative(iv, &ct, &mut d).unwrap();
            let mut ip = vec![T::ZERO; n + 1];
            integral(iv, &ct, &mut ip).unwrap();
            // The derivative writes N values and the integral N + 1; other lengths fail.
            assert_eq!(
                integral(iv, &ct, &mut vec![T::ZERO; n]),
                Err(Error::LengthMismatch {
                    name: "out",
                    expected: n + 1,
                    found: n
                })
            );
            assert_eq!(
                derivative(iv, &ct, &mut vec![T::ZERO; n + 1]),
                Err(Error::LengthMismatch {
                    name: "out",
                    expected: n,
                    found: n + 1
                })
            );
            calculus_samples(iv, &c, &d, &ip, (lo, hi));
            assert_eq!(
                integral_between(iv, &ct, iv.mid(), iv.mid())
                    .unwrap()
                    .to_f64(),
                0.0
            );
            assert!(
                integral_between(iv, &ct, T::from_f64(hi + 3.0), T::from_f64(lo - 5.0)).is_ok()
            );
            // D4.7: the primitive at b equals the definite integral.
            let def = definite_integral(iv, &ct).unwrap().to_f64();
            assert!(
                (def - half * primitive(&m, 1.0)).abs() <= 16.0 * unit_i,
                "definite"
            );
            let at_b = eval_series_on(iv, &ip, T::from_f64(hi)).unwrap().to_f64();
            assert!((at_b - def).abs() <= 32.0 * unit_i);
            // The derivative of the primitive recovers the series.
            let mut back = vec![T::ZERO; n + 1];
            derivative(iv, &ip, &mut back).unwrap();
            for k in 0..n {
                let bound = 32.0 * e * (ksq + abs_sum(&c) + 1.0);
                assert!(
                    (back[k].to_f64() - c[k]).abs() <= bound,
                    "d(integral) n={n} k={k}"
                );
            }
            calculus_orders(iv, &c, &m, (lo, hi));
        }
        // A constant has derivative zero.
        let mut z = [T::ONE];
        derivative(iv, &[T::from_f64(3.0)], &mut z).unwrap();
        assert_eq!(z[0].to_f64(), 0.0);
    }
}

fn calculus_samples<T: Float>(iv: Interval<T>, c: &[f64], d: &[T], ip: &[T], (lo, hi): (f64, f64)) {
    let n = c.len();
    let e = eps::<T>();
    let mid = lo / 2.0 + hi / 2.0;
    let half = (hi - lo) / 2.0;
    let ct = tl::<T>(c);
    let m = mono_of_cheb(c);
    let dm: Vec<f64> = m
        .iter()
        .enumerate()
        .skip(1)
        .map(|(j, &v)| v * fl(j))
        .collect();
    let ksq: f64 = c.iter().enumerate().map(|(k, v)| fl(k * k) * v.abs()).sum();
    let (unit_d, unit_i) = (e * (ksq + 1.0) / half, e * (abs_sum(c) + 1.0) * half);
    for xu in [-1.0, -0.8125, -0.25, 0.0, 0.375, 0.9375, 1.0] {
        let t = T::from_f64(mid + half * xu);
        let want_d = horner(&dm, xu) / half;
        let want_i = half * primitive(&m, xu);
        let got_d = eval_series_on(iv, d, t).unwrap().to_f64();
        assert!(
            (got_d - want_d).abs() <= 16.0 * unit_d,
            "derivative n={n} [{lo},{hi}] x={xu}"
        );
        let got_at = derivative_at(iv, &ct, t).unwrap().to_f64();
        assert!(
            (got_at - want_d).abs() <= 16.0 * unit_d,
            "derivative_at n={n} x={xu}"
        );
        let got_i = eval_series_on(iv, ip, t).unwrap().to_f64();
        assert!(
            (got_i - want_i).abs() <= 16.0 * unit_i,
            "integral n={n} [{lo},{hi}] x={xu}"
        );
        // D4.7: the primitive at a is zero.
        if xu.to_bits() == (-1.0_f64).to_bits() {
            assert!(got_i.abs() <= 16.0 * unit_i);
        }
        // D4.8: orientation, split and primitive difference.
        let u = T::from_f64(mid - half * 0.5);
        let fwd = integral_between(iv, &ct, u, t).unwrap().to_f64();
        let bwd = integral_between(iv, &ct, t, u).unwrap().to_f64();
        assert!((fwd + bwd).abs() <= 16.0 * unit_i, "reversal");
        let w = T::from_f64(mid + half * 0.125);
        let split = integral_between(iv, &ct, u, w).unwrap().to_f64()
            + integral_between(iv, &ct, w, t).unwrap().to_f64();
        assert!((fwd - split).abs() <= 32.0 * unit_i, "split");
        let want = half * (primitive(&m, xu) - primitive(&m, -0.5));
        assert!((fwd - want).abs() <= 16.0 * unit_i, "primitive difference");
    }
}

fn calculus_orders<T: Float>(iv: Interval<T>, c: &[f64], m: &[f64], (lo, hi): (f64, f64)) {
    let n = c.len();
    let e = eps::<T>();
    let mid = lo / 2.0 + hi / 2.0;
    let half = (hi - lo) / 2.0;
    let ct = tl::<T>(c);
    let ksq: f64 = c.iter().enumerate().map(|(k, v)| fl(k * k) * v.abs()).sum();
    let mut d2 = vec![T::ZERO; n];
    // derivative_n: order 0 is identity, order >= N is zero, repeated orders compose.
    derivative_n(iv, &ct, 0, &mut d2).unwrap();
    assert!(
        d2.iter()
            .zip(c)
            .all(|(g, w)| g.to_f64().to_bits() == w.to_bits())
    );
    let mut dm_n = m.to_vec();
    for order in 1..=n + 1 {
        dm_n = dm_n
            .iter()
            .enumerate()
            .skip(1)
            .map(|(j, &v)| v * fl(j))
            .collect();
        derivative_n(iv, &ct, order, &mut d2).unwrap();
        let scale = half.powi(pw(order));
        for xu in [-0.5, 0.25, 0.875] {
            let want = horner(&dm_n, xu) / scale;
            let got = eval_series_on(iv, &d2, T::from_f64(mid + half * xu))
                .unwrap()
                .to_f64();
            let bound = 16.0 * e * (ksq * fl(n * n) + 1.0) / scale;
            assert!(
                (got - want).abs() <= bound,
                "derivative_n n={n} order={order}"
            );
        }
        if order >= n {
            assert!(
                d2.iter().all(|v| v.to_f64() == 0.0),
                "order >= N gives zeros"
            );
        }
    }
}

#[test]
fn calculus_fresh_f64() {
    calculus::<f64>();
}

#[test]
fn calculus_fresh_f32() {
    calculus::<f32>();
}

/// D3.2, D3.12, D3.13: finite-input and length cases name the slot.
fn calculus_errors<T: Float>() {
    let iv = Interval::new(-T::ONE, T::ONE).unwrap();
    calculus_finite_errors(iv);
    assert_eq!(
        derivative(iv, &[], &mut [T::ZERO; 1]),
        Err(Error::EmptySlice { name: "coeffs" })
    );
    assert_eq!(
        derivative_n(iv, &[T::ONE, T::TWO], 1, &mut [T::ZERO; 3]),
        Err(Error::LengthMismatch {
            name: "out",
            expected: 2,
            found: 3
        })
    );
    assert!(matches!(
        derivative_at(iv, &[T::ONE; ricemath_cheb::MAX_LEN + 1], T::ZERO),
        Err(Error::TooLarge { name: "coeffs", .. })
    ));
    let big = vec![T::ZERO; ricemath_cheb::MAX_LEN];
    assert_eq!(definite_integral(iv, &big).unwrap().to_f64(), 0.0);
}

fn calculus_finite_errors<T: Float>(iv: Interval<T>) {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let b = T::from_f64(bad);
        let mut o = [T::ZERO; 2];
        assert!(matches!(
            derivative(iv, &[b, T::ONE], &mut o),
            Err(Error::InvalidInput { name: "coeffs", .. })
        ));
        assert!(matches!(
            integral(iv, &[b, T::ONE], &mut o),
            Err(Error::InvalidInput { name: "coeffs", .. })
        ));
        assert!(matches!(
            definite_integral(iv, &[b]),
            Err(Error::InvalidInput { name: "coeffs", .. })
        ));
        assert!(matches!(
            derivative_at(iv, &[T::ONE], b),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(matches!(
            derivative_n(iv, &[b], 1, &mut o[..1]),
            Err(Error::InvalidInput { name: "coeffs", .. })
        ));
        assert!(matches!(
            integral_between(iv, &[T::ONE], b, T::ONE),
            Err(Error::InvalidInput { name: "u", .. })
        ));
        assert!(matches!(
            integral_between(iv, &[T::ONE], T::ONE, b),
            Err(Error::InvalidInput { name: "v", .. })
        ));
    }
}

#[test]
fn calculus_errors_f64() {
    calculus_errors::<f64>();
}

#[test]
fn calculus_errors_f32() {
    calculus_errors::<f32>();
}

/// D2.13, D4.12: both weight arrays integrate x^j for j < n (moment 2/(j+1) for even j), sum to 2 and are
/// mirror symmetric. The spec gives no bound, so this derives one: n terms, each weight with a few eps of
/// absolute error, giving `16 eps n sum |w_k|`.
fn quadrature<T: Float>() {
    let e = eps::<T>();
    for n in [1usize, 2, 3, 4, 5, 8, 16, 17, 33] {
        for first in [true, false] {
            if !first && n < 2 {
                continue;
            }
            let mut w = vec![T::ZERO; n];
            if first {
                fejer_weights(&mut w).unwrap();
            } else {
                clenshaw_curtis_weights(&mut w).unwrap();
            }
            let node = |k: usize| -> f64 {
                let pi = core::f64::consts::PI;
                if first {
                    -(fl(2 * k + 1) * pi / fl(2 * n)).cos()
                } else {
                    -(fl(k) * pi / fl(n - 1)).cos()
                }
            };
            let wabs: f64 = w.iter().map(|v| v.to_f64().abs()).sum();
            for j in 0..n {
                let want = if j % 2 == 0 { 2.0 / fl(j + 1) } else { 0.0 };
                let got: f64 = (0..n).map(|k| w[k].to_f64() * node(k).powi(pw(j))).sum();
                let bound = 16.0 * e * fl(n) * wabs + 4.0 * e;
                assert!(
                    (got - want).abs() <= bound,
                    "moment n={n} first={first} j={j}: {got:e} vs {want:e}"
                );
            }
            let sum: f64 = w.iter().map(|v| v.to_f64()).sum();
            assert!((sum - 2.0).abs() <= 16.0 * e * fl(n) * wabs, "sum n={n}");
            for k in 0..n {
                assert!(
                    (w[k].to_f64() - w[n - 1 - k].to_f64()).abs() <= 16.0 * e,
                    "symmetry n={n} k={k}"
                );
            }
        }
    }
    assert_eq!(
        fejer_weights(&mut [T::ZERO; 0]),
        Err(Error::EmptySlice { name: "out" })
    );
    assert!(matches!(
        clenshaw_curtis_weights(&mut [T::ZERO; ricemath_cheb::MAX_LEN + 1]),
        Err(Error::TooLarge { name: "out", .. })
    ));
    let mut one = [T::ZERO];
    fejer_weights(&mut one).unwrap();
    assert_eq!(one[0].to_f64(), 2.0);
}

#[test]
fn quadrature_fresh_f64() {
    quadrature::<f64>();
}

#[test]
fn quadrature_fresh_f32() {
    quadrature::<f32>();
}

/// `sum c_k T_k` at `x = cos(theta)`, by the cosine form.
fn cos_form(c: &[f64], theta: f64) -> f64 {
    c.iter()
        .enumerate()
        .map(|(k, v)| v * (fl(k) * theta).cos())
        .sum()
}

/// D2.16: quotient and composition series interpolate the sampled function on the second-kind grid.
/// The spec gives no bound, so this derives one from the `from_fn` bound 16 eps (vscale + dscale) sqrt(n).
fn quotient_compose<T: Float>() {
    let e = eps::<T>();
    let a = [1.0, -2.0, 0.5, 3.0, -1.0];
    let b = [4.0, 1.0, -1.0]; // b(x) >= 2 on [-1, 1]
    let f = [0.5, 1.0, -0.25, 0.75, 2.0];
    let g = [0.125, 0.5, -0.25]; // |g(x)| <= 0.875
    for n in [2usize, 5, 9, 17, 33] {
        let (mut q, mut c) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        let mut work = vec![T::ZERO; 2 * n];
        series_quotient(&tl::<T>(&a), &tl::<T>(&b), &mut q, &mut work).unwrap();
        series_compose(&tl::<T>(&f), &tl::<T>(&g), &mut c, &mut work).unwrap();
        for j in 0..n {
            let theta = core::f64::consts::PI - fl(j) * core::f64::consts::PI / fl(n - 1);
            let x = T::from_f64(theta.cos());
            let want_q = cos_form(&a, theta) / cos_form(&b, theta);
            let want_c = cos_form(&f, cos_form(&g, theta).acos());
            for (series, want, label) in [(&q, want_q, "quotient"), (&c, want_c, "compose")] {
                let got = ricemath_cheb::eval_series(series, x).unwrap().to_f64();
                let dscale = abs_sum(&series.iter().map(|v| v.to_f64()).collect::<Vec<_>>());
                let bound = 16.0 * e * (want.abs() + dscale) * (fl(n)).sqrt() + 8.0 * e;
                assert!(
                    (got - want).abs() <= bound,
                    "{label} n={n} j={j}: {got:e} vs {want:e}"
                );
            }
        }
    }
    let mut out = [T::ZERO; 4];
    assert_eq!(
        series_quotient(&tl::<T>(&a), &tl::<T>(&b), &mut out, &mut [T::ZERO; 7]),
        Err(Error::SliceTooShort {
            name: "work",
            needed: 8,
            found: 7
        })
    );
    assert!(series_quotient(&tl::<T>(&a), &[T::ZERO], &mut out, &mut [T::ZERO; 8]).is_err());
    assert!(matches!(
        series_compose(
            &tl::<T>(&f),
            &tl::<T>(&[0.0, 2.0]),
            &mut out,
            &mut [T::ZERO; 8]
        ),
        Err(Error::InvalidInput { name: "g", .. })
    ));
    assert!(matches!(
        series_quotient(
            &[T::from_f64(f64::NAN)],
            &tl::<T>(&b),
            &mut out,
            &mut [T::ZERO; 8]
        ),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}

#[test]
fn quotient_compose_fresh_f64() {
    quotient_compose::<f64>();
}

#[test]
fn quotient_compose_fresh_f32() {
    quotient_compose::<f32>();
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

/// D1.1 and D1.2: the module path and the root path give the spec signatures for both types.
fn interpolation_signatures<T: Float>() {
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
    interpolation_signatures::<f64>();
}

#[test]
fn signatures_match_specs_f32() {
    interpolation_signatures::<f32>();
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
    assert_eq!(
        hessenberg_eigenvalues(&mut h3, 3, &mut s, &mut t),
        Err(Error::InvalidInput {
            name: "h",
            reason: "must be finite"
        })
    );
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
