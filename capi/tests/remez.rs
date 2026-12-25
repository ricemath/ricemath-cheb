//! The C boundary of minimax: replays tests/data/remez.tsv (read in place) with the tolerance of tests/remez.rs.
#![allow(
    clippy::borrow_as_ptr,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::multiple_unsafe_ops_per_block,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::undocumented_unsafe_blocks,
    clippy::unwrap_used,
    clippy::cast_sign_loss,
    reason = "test code that calls the C boundary directly"
)]
use core::ffi::c_void;
use ricemath_cheb_capi::*;

unsafe extern "C" fn f_exp(t: f64, _: *mut c_void) -> f64 {
    t.exp()
}
unsafe extern "C" fn f_sin(t: f64, _: *mut c_void) -> f64 {
    t.sin()
}
unsafe extern "C" fn f_abs(t: f64, _: *mut c_void) -> f64 {
    t.abs()
}
unsafe extern "C" fn w_inv_exp(t: f64, _: *mut c_void) -> f64 {
    (-t).exp()
}
unsafe extern "C" fn f_pow(t: f64, ctx: *mut c_void) -> f64 {
    // SAFETY: ctx points to an i32 owned by the test.
    t.powi(unsafe { *(ctx as *const i32) })
}
unsafe extern "C" fn f_nan(_: f64, _: *mut c_void) -> f64 {
    f64::NAN
}

fn bound(s: &str) -> f64 {
    match s {
        "pi" => core::f64::consts::PI,
        "pi/2" => core::f64::consts::FRAC_PI_2,
        _ => s.parse().unwrap(),
    }
}

#[test]
fn oracle_rows() {
    let mut rows = 0;
    for line in include_str!("../../tests/data/remez.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (a, b, n) = (bound(f[1]), bound(f[2]), f[3].parse::<usize>().unwrap());
        let e_ref: f64 = f[4].parse().unwrap();
        let expected: Vec<f64> = f[5]
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect();
        let mut len = 0usize;
        assert_eq!(
            unsafe { rm_cheb_minimax_work_len(n, &mut len, std::ptr::null_mut()) },
            0
        );
        let mut c = vec![0.0; n + 1];
        let mut work = vec![0.0; len];
        let mut r = RmChebMinimax {
            levelled_error: 0.0,
            max_error: 0.0,
            iterations: 0,
            status: -1,
        };
        let iv = RmChebInterval { a, b };
        let cs = RmChebSliceMut {
            ptr: c.as_mut_ptr(),
            len: c.len(),
        };
        let ws = RmChebSliceMut {
            ptr: work.as_mut_ptr(),
            len: work.len(),
        };
        let mut p = (n + 1) as i32;
        let pp: *mut c_void = core::ptr::from_mut(&mut p).cast();
        let st = unsafe {
            match f[0] {
                "exp" => rm_cheb_minimax(
                    Some(f_exp),
                    std::ptr::null_mut(),
                    iv,
                    1e-8,
                    60,
                    cs,
                    ws,
                    &mut r,
                    std::ptr::null_mut(),
                ),
                "sin" => rm_cheb_minimax(
                    Some(f_sin),
                    std::ptr::null_mut(),
                    iv,
                    1e-8,
                    60,
                    cs,
                    ws,
                    &mut r,
                    std::ptr::null_mut(),
                ),
                "abs" => rm_cheb_minimax(
                    Some(f_abs),
                    std::ptr::null_mut(),
                    iv,
                    1e-8,
                    60,
                    cs,
                    ws,
                    &mut r,
                    std::ptr::null_mut(),
                ),
                "monomial" => rm_cheb_minimax(
                    Some(f_pow),
                    pp,
                    iv,
                    1e-8,
                    60,
                    cs,
                    ws,
                    &mut r,
                    std::ptr::null_mut(),
                ),
                "exp_rel" => rm_cheb_minimax_weighted(
                    Some(f_exp),
                    std::ptr::null_mut(),
                    Some(w_inv_exp),
                    std::ptr::null_mut(),
                    iv,
                    1e-8,
                    60,
                    cs,
                    ws,
                    &mut r,
                    std::ptr::null_mut(),
                ),
                other => panic!("unknown row {other}"),
            }
        };
        assert_eq!(st, 0, "{line}");
        let slack = 1e-8 * e_ref + 5e-14;
        assert!(r.levelled_error <= e_ref + slack, "{line}");
        assert!(r.max_error >= e_ref - slack, "{line}");
        assert!(
            (r.levelled_error - e_ref).abs() <= 2e-8 * e_ref + 5e-14,
            "{line}"
        );
        for (k, want) in expected.iter().enumerate() {
            assert!(
                (c[k] - want).abs() <= 1e-7 * e_ref + 5e-14,
                "{line}: c[{k}]"
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 29);
}

#[test]
fn invalid_inputs() {
    let mut len = 0usize;
    let mut d: RmChebErrorDetail = unsafe { core::mem::zeroed() };
    assert_eq!(
        unsafe { rm_cheb_minimax_work_len(51, &mut len, &mut d) } & 0xff,
        RM_CHEB_TOO_LARGE
    );
    assert_eq!(
        unsafe { rm_cheb_minimax_work_len(2, std::ptr::null_mut(), &mut d) } & 0xff,
        RM_CHEB_NULL_POINTER
    );
    let mut c = [0.0; 3];
    let mut w = [0.0; 30];
    let mut r = RmChebMinimax {
        levelled_error: 0.0,
        max_error: 0.0,
        iterations: 0,
        status: 0,
    };
    let iv = RmChebInterval { a: -1.0, b: 1.0 };
    let cs = RmChebSliceMut {
        ptr: c.as_mut_ptr(),
        len: 3,
    };
    let ws = RmChebSliceMut {
        ptr: w.as_mut_ptr(),
        len: 30,
    };
    let st = unsafe {
        rm_cheb_minimax(
            Some(f_nan),
            std::ptr::null_mut(),
            iv,
            1e-8,
            60,
            cs,
            ws,
            &mut r,
            &mut d,
        )
    };
    assert_ne!(st, 0);
    let st = unsafe {
        rm_cheb_minimax(
            None,
            std::ptr::null_mut(),
            iv,
            1e-8,
            60,
            cs,
            ws,
            &mut r,
            &mut d,
        )
    };
    assert_eq!(st & 0xff, RM_CHEB_NULL_POINTER);
}
