//! Checks of the fixture files themselves: each file of a pair holds the same keys, every
//! routine of the plan has rows, and the tolerance factors have their floors.

mod common;

use common::Table;

fn names<T: ricemath_cheb::Float>(base: &str, column: &str) -> Vec<String> {
    let t = Table::read::<T>(base);
    let c = t.col(column);
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_of_each_pair_hold_the_plan() {
    let plan: [(&str, &str, &[&str]); 7] = [
        ("points", "kind", &["first", "second"]),
        ("coeffs", "kind", &["first", "second"]),
        ("interp", "kind", &["first", "second"]),
        (
            "calculus",
            "op",
            &["definite_integral", "derivative", "integral"],
        ),
        ("algebra", "op", &["add", "multiply"]),
        (
            "coeffs",
            "function",
            &[
                "abs", "const3", "exp", "line", "nearpole", "osc", "poly5", "runge",
            ],
        ),
        (
            "roots",
            "set",
            &[
                "close", "complex", "const", "expm2", "five", "lin", "mixed16", "outside", "t20",
                "t5", "three", "zero",
            ],
        ),
    ];
    for (base, column, want) in plan {
        assert_eq!(names::<f64>(base, column), want, "{base}.tsv");
        assert_eq!(names::<f32>(base, column), want, "{base}_f32.tsv");
    }
    assert_eq!(
        names::<f64>("eigen", "matrix"),
        names::<f32>("eigen", "matrix")
    );
}

#[test]
fn every_adaptive_file_has_a_polynomial_a_slow_case_and_errors() {
    for (f, e) in [
        (
            names::<f64>("adaptive", "function"),
            names::<f64>("adaptive", "error"),
        ),
        (
            names::<f32>("adaptive", "function"),
            names::<f32>("adaptive", "error"),
        ),
    ] {
        for name in ["const3", "line", "poly5", "exp", "runge", "abs"] {
            assert!(f.iter().any(|x| x == name), "{name}");
        }
        for err in ["-", "NoConvergence", "coeffs", "tol", "work"] {
            assert!(e.iter().any(|x| x == err), "{err}");
        }
    }
}

#[test]
fn tolerance_factors_have_their_floors() {
    for (base, column, floor) in [
        ("points", "k", 4.0),
        ("coeffs", "k_vc", 16.0),
        ("coeffs", "k_cv", 16.0),
        ("coeffs", "k_f", 16.0),
        ("eval", "k", 16.0),
        ("interp", "k", 32.0),
        ("calculus", "k", 16.0),
    ] {
        for t in [Table::read::<f64>(base), Table::read::<f32>(base)] {
            let c = t.col(column);
            assert!(
                t.rows.iter().all(|r| common::num(&r[c]) >= floor),
                "{} {column}",
                t.name
            );
        }
    }
}

#[test]
fn shared_helpers_replay_the_core() {
    // Given the shared fixtures, when all helpers replay the core, then every row passes.
    common::seed::seed_helpers_replay_the_core();
    common::planned::planned_helpers_replay_the_core();
}
