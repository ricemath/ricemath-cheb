use ricemath_cheb::algebra::{series_from_monomial, series_multiply_x, series_to_monomial};

#[test]
fn conversions_exist() {
    let mut out = [0.0_f64; 1];
    series_from_monomial(&[1.0], &mut out).unwrap();
    series_to_monomial(&[1.0], &mut out, &mut [0.0; 2]).unwrap();
    series_multiply_x(&out, &mut [0.0; 2]).unwrap();
}
