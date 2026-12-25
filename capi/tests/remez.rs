//! The C boundary of minimax: replays tests/data/remez.tsv (read in place) with the tolerance of tests/remez.rs.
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

type Cb = unsafe extern "C" fn(f64, *mut c_void) -> f64;

fn blank() -> RmChebMinimax {
    RmChebMinimax {
        levelled_error: 0.0,
        max_error: 0.0,
        iterations: 0,
        status: -1,
    }
}

struct Call<'a> {
    f: Option<Cb>,
    ctx: *mut c_void,
    w: Option<Cb>,
    iv: RmChebInterval<f64>,
    c: &'a mut [f64],
    work: &'a mut [f64],
}

/// One safe entry to the C boundary for the tests.
fn run(call: &mut Call<'_>, r: &mut RmChebMinimax, d: *mut RmChebErrorDetail) -> i32 {
    let cs = RmChebSliceMut {
        ptr: call.c.as_mut_ptr(),
        len: call.c.len(),
    };
    let ws = RmChebSliceMut {
        ptr: call.work.as_mut_ptr(),
        len: call.work.len(),
    };
    let r: *mut RmChebMinimax = r;
    match call.w {
        Some(w) => {
            // SAFETY: every pointer comes from a live Rust value of the test, or is null where the C call allows it.
            unsafe {
                rm_cheb_minimax_weighted(
                    call.f,
                    call.ctx,
                    Some(w),
                    core::ptr::null_mut(),
                    call.iv,
                    1e-8,
                    60,
                    cs,
                    ws,
                    r,
                    d,
                )
            }
        }
        None => {
            // SAFETY: as above.
            unsafe { rm_cheb_minimax(call.f, call.ctx, call.iv, 1e-8, 60, cs, ws, r, d) }
        }
    }
}

fn work_len(n: usize, len: *mut usize, d: *mut RmChebErrorDetail) -> i32 {
    // SAFETY: the pointers are null or point to live values of the test.
    unsafe { rm_cheb_minimax_work_len(n, len, d) }
}

fn num<T: core::str::FromStr>(s: &str) -> T {
    match s.parse() {
        Ok(v) => v,
        Err(_) => panic!("number {s}"),
    }
}

fn bound(s: &str) -> f64 {
    match s {
        "pi" => core::f64::consts::PI,
        "pi/2" => core::f64::consts::FRAC_PI_2,
        _ => num(s),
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
        let a = bound(f[1]);
        let b = bound(f[2]);
        let n: usize = num(f[3]);
        let e_ref: f64 = num(f[4]);
        let expected: Vec<f64> = f[5]
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| num(s))
            .collect();
        let mut len = 0usize;
        assert_eq!(
            work_len(n, core::ptr::from_mut(&mut len), core::ptr::null_mut()),
            0
        );
        let mut c = vec![0.0; n + 1];
        let mut work = vec![0.0; len];
        let mut r = blank();
        let mut p = match i32::try_from(n + 1) {
            Ok(v) => v,
            Err(_) => panic!("degree"),
        };
        let pp: *mut c_void = core::ptr::from_mut(&mut p).cast();
        let (fun, ctx, w): (Cb, *mut c_void, Option<Cb>) = match f[0] {
            "exp" => (f_exp, core::ptr::null_mut(), None),
            "sin" => (f_sin, core::ptr::null_mut(), None),
            "abs" => (f_abs, core::ptr::null_mut(), None),
            "monomial" => (f_pow, pp, None),
            "exp_rel" => (f_exp, core::ptr::null_mut(), Some(w_inv_exp)),
            other => panic!("unknown row {other}"),
        };
        let mut call = Call {
            f: Some(fun),
            ctx,
            w,
            iv: RmChebInterval { a, b },
            c: &mut c,
            work: &mut work,
        };
        let st = run(&mut call, &mut r, core::ptr::null_mut());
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
    let mut d = RmChebErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    assert_eq!(
        work_len(
            51,
            core::ptr::from_mut(&mut len),
            core::ptr::from_mut(&mut d)
        ) & 0xff,
        RM_CHEB_TOO_LARGE
    );
    assert_eq!(
        work_len(2, core::ptr::null_mut(), core::ptr::from_mut(&mut d)) & 0xff,
        RM_CHEB_NULL_POINTER
    );
    let mut r = blank();
    let mut c = [0.0; 3];
    let mut w = [0.0; 30];
    let mut call = Call {
        f: Some(f_nan),
        ctx: core::ptr::null_mut(),
        w: None,
        iv: RmChebInterval { a: -1.0, b: 1.0 },
        c: &mut c,
        work: &mut w,
    };
    assert_ne!(run(&mut call, &mut r, core::ptr::from_mut(&mut d)), 0);
    let mut call = Call {
        f: None,
        ctx: core::ptr::null_mut(),
        w: None,
        iv: RmChebInterval { a: -1.0, b: 1.0 },
        c: &mut c,
        work: &mut w,
    };
    assert_eq!(
        run(&mut call, &mut r, core::ptr::from_mut(&mut d)) & 0xff,
        RM_CHEB_NULL_POINTER
    );
}
