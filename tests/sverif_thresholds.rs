//! Given retained verification thresholds, check each boundary in both formats.
use ricemath_cheb::{Error, Float, Interval, hessenberg_eigenvalues, roots};

fn finite_matrix<T: Float>() {
    for index in 0..16 {
        for bad in [
            T::from_f64(f64::NAN),
            T::from_f64(f64::INFINITY),
            T::from_f64(f64::NEG_INFINITY),
        ] {
            let mut h = [T::ZERO; 16];
            h[index] = bad;
            let before = h;
            let mut re = [T::ONE; 4];
            let mut im = [T::ONE; 4];
            assert_eq!(
                hessenberg_eigenvalues(&mut h, 4, &mut re, &mut im),
                Err(Error::InvalidInput {
                    name: "h",
                    reason: "must be finite"
                }),
                "slot {index}"
            );
            for (actual, expected) in h.iter().zip(before) {
                assert!(if expected.is_finite() {
                    *actual == expected
                } else {
                    !actual.is_finite()
                });
            }
            assert_eq!(re, [T::ONE; 4]);
            assert_eq!(im, [T::ONE; 4]);
        }
    }
    // Finite strict-lower storage is discarded, not used in QR arithmetic.
    let mut h = [T::ZERO; 16];
    for i in 0..4 {
        h[i * 4 + i] = T::from_usize(i + 1);
    }
    for i in [8, 12, 13] {
        h[i] = T::from_f64(37.0);
    }
    let mut re = [T::ZERO; 4];
    let mut im = [T::ONE; 4];
    assert_eq!(hessenberg_eigenvalues(&mut h, 4, &mut re, &mut im), Ok(()));
    assert_eq!(re, [T::ONE, T::TWO, T::from_usize(3), T::from_usize(4)]);
    assert_eq!(im, [T::ZERO; 4]);
    for i in [8, 12, 13] {
        assert_eq!(h[i], T::ZERO);
    }
}

/// Given any nonfinite matrix slot, when validated, then reject before writes.
#[test]
fn all_matrix_entries_must_be_finite_both_types() {
    finite_matrix::<f32>();
    finite_matrix::<f64>();
}

fn root_filter<T: Float>() {
    let tau = T::from_usize(8) * T::EPSILON.sqrt();
    let iv = Interval::new(T::from_usize(2), T::from_usize(6)).unwrap();
    for sign in [-T::ONE, T::ONE] {
        for factor in [T::HALF, T::ONE, T::TWO] {
            let x = sign * (T::ONE + factor * tau);
            let mut out = [T::from_usize(37); 2];
            let mut work = [T::ZERO; 8];
            let count = roots(iv, &[-x, T::ONE], &mut out, &mut work).unwrap();
            assert_eq!(count, usize::from(factor <= T::ONE));
            if count == 1 {
                assert_eq!(out[0], if sign < T::ZERO { iv.a() } else { iv.b() });
            }
            assert_eq!(out[1], T::from_usize(37));
        }
    }
    // p(x) = x^2 + b^2 has eigenvalues +/- i*b. Dyadic b avoids
    // cancellation in c0 = 1/2 + b^2 at either format's filter scale.
    for factor in [T::HALF, T::ONE, T::TWO] {
        let b = factor * tau;
        let c = [T::HALF + b * b, T::ZERO, T::HALF];
        let mut out = [T::from_usize(37); 2];
        let mut work = [T::ZERO; 8];
        let count = roots(iv, &c, &mut out, &mut work).unwrap();
        assert_eq!(count, if factor <= T::ONE { 2 } else { 0 });
        for x in &out[..count] {
            assert_eq!(*x, iv.mid());
        }
    }
}

/// Given near-real and exterior roots, when filtered, then include equality and clamp/map.
#[test]
fn root_filter_below_equal_above_tau_both_types() {
    root_filter::<f32>();
    root_filter::<f64>();
}
