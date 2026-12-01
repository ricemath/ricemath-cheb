//! Eigenvalues of real upper Hessenberg matrices against `eigen.tsv` and `eigen_f32.tsv`.
//!
//! Route O is the mpmath values in the fixtures. Route P is the sorted output and the match
//! to the nearest unused oracle eigenvalue (see `tests/common/planned.rs`). Route S (trace and
//! determinant) is checked by the generator.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_cheb::eigen::hessenberg_eigenvalues;

#[test]
fn hessenberg_eigenvalues_replays_the_fixtures() {
    assert_eq!(
        common::planned::replay_eigen::<f64, _>(hessenberg_eigenvalues),
        18
    );
    assert_eq!(
        common::planned::replay_eigen::<f32, _>(hessenberg_eigenvalues),
        18
    );
}
