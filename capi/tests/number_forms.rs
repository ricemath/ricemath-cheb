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
    // SAFETY: out has four live, disjoint writable elements; detail is null.
    unsafe {
        let target = RmChebSliceMut {
            ptr: out.as_mut_ptr(),
            len: 4,
        };
        assert_ne!(
            rm_cheb_amplitude_phase_i64(
                9_007_199_254_740_993,
                0,
                4,
                0,
                target,
                core::ptr::null_mut()
            ),
            0
        );
        assert_eq!(out, [77.0; 4]);
        assert_ne!(
            rm_cheb_amplitude_phase_ratio(
                RmRatio { num: 1, den: 0 },
                RmRatio { num: 0, den: 1 },
                RmRatio { num: 4, den: 1 },
                RmRatio { num: 0, den: 1 },
                target,
                core::ptr::null_mut()
            ),
            0
        );
        assert_eq!(out, [77.0; 4]);
    }
}
