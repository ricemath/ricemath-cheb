//! Number-form coverage and checked integer conversion at the C boundary.
use ricemath_cheb_capi::*;
use std::{fs, path::Path};

#[test]
fn every_listed_form_has_a_binding_or_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let list = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_cheb.h")).unwrap();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for line in list.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if fields[column] == "-" {
                continue;
            }
            let name = format!("rm_cheb_{}_{suffix}", fields[1]);
            assert!(
                header.contains(&format!("{name}(")) || page.contains(&format!("`{name}`:")),
                "{name}"
            );
        }
    }
}

#[test]
fn rounded_inputs_reject_loss_and_zero_denominators() {
    let mut out = [77.0; 4];
    let target = RmChebSliceMut {
        ptr: out.as_mut_ptr(),
        len: 4,
    };
    // SAFETY: out has four live, disjoint writable elements; detail is null.
    assert_ne!(
        // SAFETY: caller storage is aligned, live and disjoint.
        unsafe {
            rm_cheb_amplitude_phase_i64(
                9_007_199_254_740_993,
                0,
                4,
                0,
                target,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(out, [77.0; 4]);
    for input in [
        RmRatio { num: 1, den: 0 },
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
    ] {
        // SAFETY: out has four live, disjoint writable elements; detail is null.
        assert_ne!(
            // SAFETY: caller storage is aligned, live and disjoint.
            unsafe {
                rm_cheb_amplitude_phase_ratio(
                    input,
                    RmRatio { num: 0, den: 1 },
                    RmRatio { num: 4, den: 1 },
                    RmRatio { num: 0, den: 1 },
                    target,
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert_eq!(out, [77.0; 4]);
    }
}

#[test]
fn f32_range_overflow_is_an_input_error() {
    let input = [1.0_f32];
    let mut out = 77.0;
    let x: f32 = "1e100".parse().unwrap();
    // SAFETY: input and out are live, aligned and disjoint; detail is null.
    let code = unsafe {
        rm_cheb_eval_series_f32(
            RmChebSlice {
                ptr: input.as_ptr(),
                len: 1,
            },
            x,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 513);
    assert_eq!(out, 77.0);
}

#[test]
fn converted_arrays_check_scratch_and_keep_error_details() {
    let values = [RmRatio { num: 1, den: 1 }, RmRatio { num: 2, den: 1 }];
    let input = RmChebSlice {
        ptr: values.as_ptr(),
        len: values.len(),
    };
    let mut work = [0.0; 2];
    let mut out = 77.0;
    let mut detail = core::mem::MaybeUninit::uninit();
    // SAFETY: all storage is aligned, live and disjoint; detail is writable.
    let code = unsafe {
        rm_cheb_eval_series_ratio(
            input,
            RmRatio { num: 0, den: 1 },
            &raw mut out,
            RmChebSliceMut {
                ptr: work.as_mut_ptr(),
                len: 1,
            },
            detail.as_mut_ptr(),
        )
    };
    assert_eq!(code, 1028);
    assert_eq!(out, 77.0);
    // SAFETY: the previous call wrote the full detail structure.
    let detail = unsafe { detail.assume_init() };
    assert_eq!(detail.code, code);
    assert_eq!((detail.expected, detail.found), (2, 1));
    // SAFETY: all storage is aligned, live and disjoint; detail is null.
    let code = unsafe {
        rm_cheb_eval_series_ratio(
            input,
            RmRatio { num: 1, den: 0 },
            &raw mut out,
            RmChebSliceMut {
                ptr: work.as_mut_ptr(),
                len: 2,
            },
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 513);
    assert_eq!(out, 77.0);
}
