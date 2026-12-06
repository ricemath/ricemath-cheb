//! `chebyshev_points_first` and `chebyshev_points_second` against every set of
//! `tests/fixtures/points.tsv` and its `_f32` twin (routes O and P; see `tests/common/seed.rs`).

mod common;

use ricemath_cheb::points::{chebyshev_points_first, chebyshev_points_second};

#[test]
fn first_kind_replays_the_fixtures() {
    assert_eq!(
        common::seed::replay_points::<f64, _>("first", chebyshev_points_first),
        16
    );
    assert_eq!(
        common::seed::replay_points::<f32, _>("first", chebyshev_points_first),
        16
    );
}

#[test]
fn second_kind_replays_the_fixtures() {
    assert_eq!(
        common::seed::replay_points::<f64, _>("second", chebyshev_points_second),
        16
    );
    assert_eq!(
        common::seed::replay_points::<f32, _>("second", chebyshev_points_second),
        16
    );
}

/// Route P: the second-kind points of `2m + 1` hold the second-kind points of `m + 1` at the
/// even indices (the sets are nested), to within 1 ulp.
#[test]
fn second_kind_sets_are_nested() {
    for m in [1_usize, 2, 8, 64, 2048] {
        let mut small = vec![0.0_f64; m + 1];
        let mut large = vec![0.0_f64; 2 * m + 1];
        chebyshev_points_second(&mut small).unwrap();
        chebyshev_points_second(&mut large).unwrap();
        for j in 0..=m {
            assert!(
                (small[j] - large[2 * j]).abs() <= f64::EPSILON,
                "m = {m}, j = {j}"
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
