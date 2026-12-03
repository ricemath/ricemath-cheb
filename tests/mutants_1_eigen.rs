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

#[test]
fn qr_iteration_limit_reports_stagnation_in_a_tiny_block() {
    // A child process lets this test fail if a mutant removes the iteration limit.
    if std::env::var_os("RICEMATH_QR_LIMIT_CHILD").is_none() {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "qr_iteration_limit_reports_stagnation_in_a_tiny_block",
            ])
            .env("RICEMATH_QR_LIMIT_CHILD", "1")
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let start = std::time::Instant::now();
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert!(status.success());
                return;
            }
            let expired = start.elapsed() > core::time::Duration::from_secs(2);
            if expired {
                child.kill().unwrap();
                child.wait().unwrap();
            }
            assert!(!expired, "QR did not enforce its iteration limit");
            std::thread::sleep(core::time::Duration::from_millis(1));
        }
    }
    // Given an isolated tiny Jordan block, when QR stagnates, then report its step limit.
    let tiny = 1e-100_f64;
    let mut h = [
        1.0, 0.0, 0.0, 0.0, 0.0, tiny, 0.0, 0.0, 0.0, tiny, tiny, 0.0, 0.0, 0.0, tiny, tiny,
    ];
    assert_eq!(
        hessenberg_eigenvalues(&mut h, 4, &mut [0.0; 4], &mut [0.0; 4]),
        Err(Error::NoConvergence {
            reason: "Francis QR"
        })
    );
}

#[test]
fn cyclic_permutation_requires_exceptional_shifts() {
    // Given a three-cycle, when solved, then return the cube roots of one.
    let mut h = [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let mut re = [0.0_f64; 3];
    let mut im = [0.0_f64; 3];
    assert_eq!(hessenberg_eigenvalues(&mut h, 3, &mut re, &mut im), Ok(()));
    for (actual, expected) in re.iter().zip([-0.5, -0.5, 1.0]) {
        assert!((actual - expected).abs() < 1e-14);
    }
    for (actual, expected) in im
        .iter()
        .zip([-libm::sqrt(3.0) / 2.0, libm::sqrt(3.0) / 2.0, 0.0])
    {
        assert!((actual - expected).abs() < 1e-14);
    }
}
