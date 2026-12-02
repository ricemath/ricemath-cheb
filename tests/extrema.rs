use ricemath_cheb::{Interval, roots::series_extrema};

#[test]
fn constant_and_ties() {
    let mut work = [0.0; 32];
    assert_eq!(series_extrema(Interval::unit(), &[3.0_f64], &mut work), Ok([-1.0, 3.0, -1.0, 3.0]));
    assert_eq!(series_extrema(Interval::unit(), &[0.0_f64; 3], &mut work), Ok([-1.0, 0.0, -1.0, 0.0]));
    assert_eq!(series_extrema(Interval::unit(), &[0.0, 0.0, 1.0], &mut work), Ok([0.0, -1.0, -1.0, 1.0]));
}
