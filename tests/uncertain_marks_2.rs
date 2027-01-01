//! Checks the uncertainty decisions for the second group of remaining forms.
#![cfg(test)]

use std::{fs, path::Path};

#[test]
fn remaining_functions_have_uncertainty_decisions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !root.is_dir() {
        eprintln!("number-form lists are absent from the unpacked package");
        return;
    }
    let groups: &[(&str, &[&str])] = &[
        (
            "algebra",
            &[
                "series_add",
                "series_from_monomial",
                "series_multiply",
                "series_multiply_x",
                "series_to_monomial",
            ],
        ),
        (
            "calculus",
            &[
                "definite_integral",
                "derivative",
                "derivative_n",
                "integral",
            ],
        ),
        ("clenshaw", &["eval_series_on"]),
        (
            "construct",
            &["from_fn", "series_compose", "series_quotient"],
        ),
        ("remez", &["minimax", "minimax_weighted"]),
        ("roots", &["roots", "series_extrema"]),
        (
            "transform",
            &[
                "coeffs_to_values_fast",
                "coeffs_to_values_first",
                "coeffs_to_values_first_fast",
                "values_first_to_coeffs",
                "values_first_to_coeffs_fast",
                "values_to_coeffs_fast",
            ],
        ),
    ];
    for (module, names) in groups {
        let text = fs::read_to_string(root.join(format!("{module}.tsv"))).unwrap();
        for name in *names {
            let line = text
                .lines()
                .skip(1)
                .find(|line| line.split('\t').next() == Some(name));
            let line = line.unwrap_or_else(|| panic!("missing {module}::{name}"));
            let reason = line.split('\t').nth(8).unwrap();
            assert!(!reason.contains("to do"), "{module}::{name}: {reason}");
        }
    }
}
