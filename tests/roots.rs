//! Replay real roots against the oracle fixtures for both float types.

mod common;

use ricemath_cheb::roots::roots;

#[test]
fn roots_replay_f64() {
    assert_eq!(common::planned::replay_roots::<f64, _>(roots), 15);
}

#[test]
fn roots_replay_f32() {
    assert_eq!(common::planned::replay_roots::<f32, _>(roots), 15);
}
