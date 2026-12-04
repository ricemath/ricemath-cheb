//! Check C error names and slice boundaries against the Rust core.
use core::{ffi::CStr, ptr};
use ricemath_cheb_capi as capi;

fn dirty_detail() -> capi::RmChebErrorDetail {
    capi::RmChebErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: u64::MAX,
        found: u64::MAX,
        index: u64::MAX,
        expected_value: f64::NAN,
        found_value: f64::NAN,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn assert_text<const N: usize>(text: &[core::ffi::c_char; N], expected: &str) {
    let bytes = text.map(|byte| u8::from_ne_bytes(byte.to_ne_bytes()));
    assert!(
        bytes.iter().copied().eq(expected
            .bytes()
            .chain(core::iter::repeat_n(0, N - expected.len())))
    );
    assert_eq!(bytes.last(), Some(&0));
}

#[test]
fn exported_kind_names() {
    // Given each kind and argument position, decoding must keep its exact name.
    for (kind, name) in (0..=9).zip([
        c"ok",
        c"invalid_input",
        c"too_large",
        c"length_mismatch",
        c"slice_too_short",
        c"empty_slice",
        c"no_convergence",
        c"null_pointer",
        c"panic",
        c"unknown_error",
    ]) {
        for position in 0..=7 {
            let code = kind + 256 * position;
            assert_eq!(capi::rm_cheb_error_kind(code), kind);
            // SAFETY: the export returns a static, zero-terminated string.
            let actual = unsafe { CStr::from_ptr(capi::rm_cheb_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
        // SAFETY: the export returns a static, zero-terminated string.
        let actual = unsafe { CStr::from_ptr(capi::rm_cheb_status_name(kind)) };
        assert_eq!(actual, name);
    }
}

macro_rules! slice_boundaries {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given valid storage, zero and the size limits must match the core.
            for (len, code) in [
                (0, 261),
                (1, 0),
                (ricemath_cheb::MAX_LEN, 0),
                (ricemath_cheb::MAX_LEN + 1, 258),
            ] {
                let mut actual: Vec<$t> = vec![99.0; len];
                let mut expected = actual.clone();
                let result = ricemath_cheb::chebyshev_points_first(&mut expected);
                let mut detail = dirty_detail();
                let out = capi::RmChebSliceMut {
                    ptr: if len == 0 {
                        ptr::null_mut()
                    } else {
                        actual.as_mut_ptr()
                    },
                    len,
                };
                // SAFETY: output storage is live, aligned, and disjoint from detail.
                // A null pointer has zero length and needs no storage.
                let status = unsafe { capi::$export(out, &raw mut detail) };
                assert_eq!(status, code);
                assert_eq!(detail.code, code);
                assert_eq!(capi::rm_cheb_error_kind(status), code & 255);
                assert!(
                    actual
                        .iter()
                        .zip(&expected)
                        .all(|(a, b)| a.to_bits() == b.to_bits())
                );
                match result {
                    Ok(()) => {
                        assert_eq!(detail.set, 0);
                        assert_text(&detail.field, "");
                        assert_text(&detail.reason, "");
                    }
                    Err(error) => {
                        assert_eq!(detail, capi::fault_of(&error, &["out"]).detail());
                        assert_text(&detail.field, "out");
                        assert_text(&detail.reason, "");
                        assert_eq!(detail.set, if len == 0 { 0 } else { 3 });
                    }
                }
                assert_eq!(detail.index, 0);
                assert_eq!(detail.expected_value.to_bits(), 0);
                assert_eq!(detail.found_value.to_bits(), 0);
                if code != 258 {
                    assert_eq!((detail.expected, detail.found), (0, 0));
                }
            }
            // Given null with positive length, reject it before forming a slice.
            for len in [1, isize::MAX as usize / size_of::<$t>()] {
                let out = capi::RmChebSliceMut::<$t> {
                    ptr: ptr::null_mut(),
                    len,
                };
                let mut detail = dirty_detail();
                // SAFETY: the null pointer is rejected before access; detail is writable.
                let code = unsafe { capi::$export(out, &raw mut detail) };
                assert_eq!(code, 263);
                assert_eq!(detail.code, 263);
                assert_eq!(capi::rm_cheb_error_kind(code), 7);
                assert_eq!(detail.set, 0);
                assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
                assert_eq!(detail.expected_value.to_bits(), 0);
                assert_eq!(detail.found_value.to_bits(), 0);
                assert_text(&detail.field, "out");
                assert_text(&detail.reason, "the pointer is null");
            }
        }
    };
}

slice_boundaries!(slice_boundaries_f64, f64, rm_cheb_chebyshev_points_first);
slice_boundaries!(
    slice_boundaries_f32,
    f32,
    rm_cheb_chebyshev_points_first_f32
);
