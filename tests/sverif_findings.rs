//! Regression checks for the open verification findings.

use ricemath_cheb::{Error, Float, Interval};

/// Given F5, when public error docs are read, then each names failure mutation.
#[test]
fn failure_docs_name_output_mutation() {
    for (source, names) in [
        (include_str!("../src/points.rs"), &[
            "chebyshev_points_first", "chebyshev_points_second",
        ][..]),
        (include_str!("../src/transform.rs"), &[
            "values_to_coeffs", "coeffs_to_values", "values_first_to_coeffs",
            "coeffs_to_values_first",
        ][..]),
        (include_str!("../src/roots.rs"), &["series_extrema"][..]),
    ] {
        for name in names {
            let before = source.split(&format!("pub fn {name}<")).next().unwrap();
            let doc = before.rsplit("/// # Errors").next().unwrap();
            let errors = doc.split("/// # Examples").next().unwrap();
            assert!(errors.contains("unchanged") || errors.contains("may change"), "{name}: failure mutation missing");
        }
    }
}

fn unchanged_on_validation_failure<T: Float>() {
    use ricemath_cheb::{chebyshev_points_first, chebyshev_points_second,
        coeffs_to_values, coeffs_to_values_first, values_to_coeffs, values_first_to_coeffs};
    let sentinel = T::from_f64(37.0);
    let mut big = vec![sentinel; ricemath_cheb::MAX_LEN + 1];
    for fill in [chebyshev_points_first::<T>, chebyshev_points_second::<T>] {
        assert!(matches!(fill(&mut big), Err(Error::TooLarge { name: "out", .. })));
        assert!(big.iter().all(|v| *v == sentinel));
    }
    for transform in [values_to_coeffs::<T>, values_first_to_coeffs::<T>,
        coeffs_to_values::<T>, coeffs_to_values_first::<T>] {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut out = [sentinel; 2];
            assert!(matches!(transform(&[T::ONE, T::from_f64(bad)], &mut out), Err(Error::InvalidInput { .. })));
            assert!(out.iter().all(|v| *v == sentinel));
        }
        let mut out = [sentinel; 1];
        assert!(matches!(transform(&[T::ONE; 2], &mut out), Err(Error::LengthMismatch { .. })));
        assert!(out[0] == sentinel);
    }
    let mut work = [sentinel; 1];
    assert!(matches!(ricemath_cheb::roots::series_extrema(Interval::unit(), &[T::ZERO, T::ONE], &mut work), Err(Error::SliceTooShort { name: "work", .. })));
    assert!(work[0] == sentinel);
}

/// Given invalid inputs, when validation fails, then caller storage keeps its values.
#[test]
fn validation_failure_preserves_buffers() {
    unchanged_on_validation_failure::<f32>();
    unchanged_on_validation_failure::<f64>();
}
