//! Batch C boundary: scalar bits, row errors and output lengths.
use ricemath_cheb_capi::{
    RmChebErrorDetail, RmChebInterval, RmChebSlice, RmChebSliceMut, rm_cheb_eval_series_batch,
    rm_cheb_eval_series_on_batch,
};

fn call(on: bool, xs: &[f64], out: &mut [f64]) -> (i32, usize, RmChebErrorDetail) {
    let coeffs = [0.5, -1.25, 0.75, 0.125, -0.0625];
    let c = RmChebSlice {
        ptr: coeffs.as_ptr(),
        len: coeffs.len(),
    };
    let x = RmChebSlice {
        ptr: xs.as_ptr(),
        len: xs.len(),
    };
    let o = RmChebSliceMut {
        ptr: out.as_mut_ptr(),
        len: out.len(),
    };
    let mut index = usize::MAX;
    // SAFETY: all fields are integers, floats or character arrays; zero is valid.
    let mut detail: RmChebErrorDetail = unsafe { core::mem::zeroed() };
    let status = if on {
        // SAFETY: all storage is valid and disjoint for the call.
        unsafe {
            rm_cheb_eval_series_on_batch(
                RmChebInterval { a: -2.0, b: 6.0 },
                c,
                x,
                o,
                &raw mut index,
                &raw mut detail,
            )
        }
    } else {
        // SAFETY: all storage is valid and disjoint for the call.
        unsafe { rm_cheb_eval_series_batch(c, x, o, &raw mut index, &raw mut detail) }
    };
    (status, index, detail)
}

#[test]
fn batch_c_bits_and_errors() {
    let c = [0.5, -1.25, 0.75, 0.125, -0.0625];
    let iv = ricemath_cheb::Interval::new(-2.0, 6.0).unwrap();
    for on in [false, true] {
        for n in [0, 1, 63, 64, 65, 200] {
            let xs = vec![0.25; n];
            let mut out = vec![0.0; n];
            assert_eq!(call(on, &xs, &mut out).0, 0);
            let expected: f64 = if on {
                ricemath_cheb::eval_series_on(iv, &c, 0.25).unwrap()
            } else {
                ricemath_cheb::eval_series(&c, 0.25).unwrap()
            };
            assert!(out.iter().all(|v| v.to_bits() == expected.to_bits()));
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX] {
                if n == 0 {
                    continue;
                }
                let mut xs = xs.clone();
                let k = n / 2;
                xs[k] = bad;
                let (status, index, detail) = call(on, &xs, &mut out);
                assert_ne!(status, 0);
                assert_eq!(index, k);
                assert_eq!(detail.code, status);
                assert!(out[k].is_nan());
                for (i, v) in out.iter().enumerate() {
                    if i != k {
                        assert_eq!(v.to_bits(), expected.to_bits());
                    }
                }
            }
        }
    }
}

#[test]
fn batch_c_length_errors_leave_output() {
    for on in [false, true] {
        for n in [0, 2, 4] {
            let mut out = vec![7.0; n];
            let (status, index, detail) = call(on, &[0.0; 3], &mut out);
            assert_eq!(status & 255, 3);
            assert_eq!(index, usize::MAX);
            assert_eq!((detail.expected, detail.found), (3, n as u64));
            assert_eq!(out, vec![7.0; n]);
        }
    }
}
