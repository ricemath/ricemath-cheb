//! Public boundary checks for the eigenvalue mutation row.
use ricemath_cheb::{Error, MAX_ORDER, hessenberg_eigenvalues};

#[test]
fn maximum_order_is_accepted() {
    // Given the largest allowed zero matrix, when solved, then every root is zero.
    let mut h = vec![0.0_f64; MAX_ORDER * MAX_ORDER];
    let mut re = vec![1.0; MAX_ORDER];
    let mut im = re.clone();
    assert_eq!(
        hessenberg_eigenvalues(&mut h, MAX_ORDER, &mut re, &mut im),
        Ok(())
    );
    assert!(re.iter().chain(&im).all(|x| x.to_bits() == 0));
}

#[test]
fn finite_band_checks_every_row_and_ignores_strict_lower() {
    // Given a nonfinite band entry, when checked, then the input error names h.
    for index in [3, 4, 5, 7, 8] {
        let mut h = [0.0_f64; 9];
        *h.get_mut(index).unwrap() = f64::INFINITY;
        assert_eq!(
            hessenberg_eigenvalues(&mut h, 3, &mut [0.0; 3], &mut [0.0; 3]),
            Err(Error::InvalidInput {
                name: "h",
                reason: "must be finite"
            })
        );
    }
    // Given ignored NaN storage, when solved, then that storage is cleared.
    let mut h = [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, f64::NAN, 0.0, 3.0];
    let mut re = [0.0; 3];
    assert_eq!(
        hessenberg_eigenvalues(&mut h, 3, &mut re, &mut [0.0; 3]),
        Ok(())
    );
    assert_eq!(h.get(6).copied(), Some(0.0));
    assert_eq!(re, [1.0, 2.0, 3.0]);
}

#[test]
fn separated_complex_blocks_clear_the_correct_subdiagonal() {
    // Given two quarter turns, when solved, then the sorted spectrum is -i,-i,i,i.
    let mut h = [
        0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0,
    ];
    let mut re = [0.0; 4];
    let mut im = [0.0; 4];
    assert_eq!(hessenberg_eigenvalues(&mut h, 4, &mut re, &mut im), Ok(()));
    assert_eq!(re, [0.0; 4]);
    assert_eq!(im, [-1.0, -1.0, 1.0, 1.0]);
    assert_eq!(h.get(9).copied(), Some(0.0));
}

#[test]
fn probe_iteration_limit() {
    let mut seed = 17_u64;
    for _ in 0..2000 {
        let mut h = [0.0_f64; 9];
        for (index, value) in h.iter_mut().enumerate() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            if index != 6 {
                *value = f64::from(u32::try_from((seed >> 32) % 5).unwrap()) - 2.0;
            }
        }
        let input = h;
        let result = hessenberg_eigenvalues(&mut h, 3, &mut [0.0; 3], &mut [0.0; 3]);
        assert!(
            !matches!(result, Err(Error::NoConvergence { .. })),
            "{input:?}"
        );
    }
}

#[test]
fn tiny_splits_are_cleared_after_single_and_pair_deflation() {
    // Given tiny splits above a scalar and a pair, when deflated, then both splits are zero.
    let mut h = [0.0_f64; 36];
    for diagonal in h.iter_mut().step_by(7) {
        *diagonal = 1.0;
    }
    for index in [6, 27] {
        *h.get_mut(index).unwrap() = f64::EPSILON;
    }
    *h.get_mut(29).unwrap() = -1.0;
    *h.get_mut(34).unwrap() = 1.0;
    assert_eq!(
        hessenberg_eigenvalues(&mut h, 6, &mut [0.0; 6], &mut [0.0; 6]),
        Ok(())
    );
    for index in [6, 27] {
        assert_eq!(h.get(index).copied(), Some(0.0));
    }
}
