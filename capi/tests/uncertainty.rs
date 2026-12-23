//! The C routines for the fast transforms and the uncertainty forms agree with the core.
use ricemath_cheb::transform;
use ricemath_cheb_capi::*;

fn inp(s: &[f64]) -> RmChebSlice<f64> {
    RmChebSlice {
        ptr: s.as_ptr(),
        len: s.len(),
    }
}
fn outp(s: &mut [f64]) -> RmChebSliceMut<f64> {
    RmChebSliceMut {
        ptr: s.as_mut_ptr(),
        len: s.len(),
    }
}
fn detail() -> RmChebErrorDetail {
    // SAFETY: the struct holds only integers, floats and character arrays; zero is valid.
    unsafe { core::mem::zeroed() }
}
fn field(d: &RmChebErrorDetail) -> String {
    d.field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| char::from(u8::from_ne_bytes(c.to_ne_bytes())))
        .collect()
}

const VALUES: [f64; 6] = [0.5, -1.25, 2.0, 0.75, -0.3, 1.1];

#[test]
fn fast_routines_exist_and_agree_with_core() {
    let n = VALUES.len();
    let mut wl = 0usize;
    // SAFETY: valid pointers.
    let rc = unsafe { rm_cheb_fast_work_len(n, &raw mut wl, core::ptr::null_mut()) };
    assert_eq!(rc, 0);
    assert_eq!(wl, transform::fast_work_len::<f64>(n).unwrap());
    let mut work = vec![0.0; wl];
    let (mut a, mut b) = ([0.0; 6], [0.0; 6]);
    // SAFETY: valid, disjoint storage.
    let rc = unsafe {
        rm_cheb_values_to_coeffs_fast(
            inp(&VALUES),
            outp(&mut a),
            outp(&mut work),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rc, 0);
    transform::values_to_coeffs_fast(&VALUES, &mut b, &mut work).unwrap();
    assert_eq!(a, b);
    let mut c = [0.0; 6];
    // SAFETY: valid, disjoint storage.
    let rc = unsafe {
        rm_cheb_coeffs_to_values_first_fast(
            inp(&a),
            outp(&mut c),
            outp(&mut work),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rc, 0);
    transform::coeffs_to_values_first_fast(&a, &mut b, &mut work).unwrap();
    assert_eq!(c, b);
}

#[test]
fn uncertainty_matches_direct_sum_and_value_bits() {
    let sd = [0.1, 0.0, 0.3, 0.2, 0.05, 0.4];
    let (mut c, mut cs, mut plain) = ([0.0; 6], [0.0; 6], [0.0; 6]);
    // SAFETY: valid, disjoint storage.
    let rc = unsafe {
        rm_cheb_values_to_coeffs_u(
            inp(&VALUES),
            inp(&sd),
            outp(&mut c),
            outp(&mut cs),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rc, 0);
    transform::values_to_coeffs(&VALUES, &mut plain).unwrap();
    assert!(
        c.iter()
            .zip(&plain)
            .all(|(x, y)| x.to_bits() == y.to_bits())
    );
    // Direct sum: column j of A is the transform of the unit vector j.
    let mut var = [0.0; 6];
    for (j, s) in sd.iter().enumerate() {
        let mut e = [0.0; 6];
        e[j] = 1.0;
        let mut col = [0.0; 6];
        transform::values_to_coeffs(&e, &mut col).unwrap();
        for k in 0..6 {
            var[k] += (col[k] * s) * (col[k] * s);
        }
    }
    for k in 0..6 {
        assert!((cs[k] - var[k].sqrt()).abs() <= 1e-14, "k={k}");
    }
    // A zero std_dev gives zero uncertainty.
    let mut z = [1.0; 6];
    // SAFETY: valid, disjoint storage.
    let rc = unsafe {
        rm_cheb_values_to_coeffs_u(
            inp(&VALUES),
            inp(&[0.0]),
            outp(&mut c),
            outp(&mut z),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rc, 0);
    assert_eq!(z, [0.0; 6]);
}

#[test]
fn bad_std_dev_names_std_dev() {
    let (mut c, mut cs) = ([0.0; 6], [0.0; 6]);
    for bad in [
        vec![-1.0],
        vec![f64::NAN],
        vec![f64::INFINITY],
        vec![0.1, 0.2],
    ] {
        let mut d = detail();
        // SAFETY: valid, disjoint storage.
        let rc = unsafe {
            rm_cheb_values_to_coeffs_u(
                inp(&VALUES),
                inp(&bad),
                outp(&mut c),
                outp(&mut cs),
                &raw mut d,
            )
        };
        assert_ne!(rc, 0);
        assert_eq!(field(&d), "std_dev");
    }
}

#[test]
fn eval_u_and_amplitude_phase() {
    let coeffs = [1.0, 2.0, 3.0];
    let (mut v, mut s) = (0.0, 0.0);
    // SAFETY: valid pointers.
    let rc = unsafe {
        rm_cheb_eval_series_u(
            inp(&coeffs),
            inp(&[0.0]),
            0.5,
            &raw mut v,
            &raw mut s,
            core::ptr::null_mut(),
        )
    };
    assert_eq!((rc, v, s), (0, 0.5, 0.0));
    let mut out = [0.0; 4];
    // SAFETY: valid storage.
    let rc = unsafe {
        rm_cheb_amplitude_phase(3.0, 0.0, 4.0, 0.0, outp(&mut out), core::ptr::null_mut())
    };
    assert_eq!(rc, 0);
    assert_eq!(out[0], 5.0);
    // Zero within its uncertainty is an error, not a number.
    // SAFETY: valid storage.
    let rc = unsafe {
        rm_cheb_amplitude_phase(0.1, 1.0, 0.1, 1.0, outp(&mut out), core::ptr::null_mut())
    };
    assert_ne!(rc, 0);
}
