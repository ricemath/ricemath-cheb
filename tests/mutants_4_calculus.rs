//! Regression tests for calculus mutations.
use ricemath_cheb::calculus::clenshaw_curtis_weights;

#[test]
fn four_point_weights_keep_the_rounded_cubic_rule() {
    // Given nodes -1, -1/2, 1/2, 1, symmetry and exact integrals of 1
    // and x^2 give endpoint weights 1/9 and inner weights 8/9.
    // When the f32 rule runs, then each inner weight has the correctly rounded bits.
    let mut weights = [0.0_f32; 4];
    assert_eq!(clenshaw_curtis_weights(&mut weights), Ok(()));
    let [left, inner_left, inner_right, right] = weights;
    assert_eq!(inner_left.to_bits(), (8.0_f32 / 9.0).to_bits());
    assert_eq!(inner_right.to_bits(), (8.0_f32 / 9.0).to_bits());
    assert_eq!(left.to_bits(), right.to_bits());
}
