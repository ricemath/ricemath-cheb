//! Given the seven remaining uncertainty entries, when their forms are checked,
//! then each has an existing propagation form or a specific list-input reason.

use ricemath_cheb::uncertainty::amplitude_phase;
use std::{fs, path::Path};

#[test]
fn list_inputs_have_caller_monte_carlo_reasons() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("SKIP: docs/number-forms/ is absent from the crate package");
        return;
    }
    for (module, names) in [
        (
            "barycentric",
            &[
                "barycentric_eval",
                "barycentric_eval_first",
                "barycentric_derivative",
                "barycentric_derivative_first",
            ][..],
        ),
        ("calculus", &["derivative_at", "integral_between"][..]),
    ] {
        let text = fs::read_to_string(folder.join(format!("{module}.tsv"))).unwrap();
        for name in names {
            let row = text
                .lines()
                .find(|line| line.split('\t').next() == Some(name))
                .unwrap();
            assert_eq!(
                row.split('\t').nth(8),
                Some("uncertain: list input, use Monte Carlo of the caller"),
                "{module}::{name}"
            );
        }
    }
    let text = fs::read_to_string(folder.join("uncertainty.tsv")).unwrap();
    let row = text
        .lines()
        .find(|line| line.starts_with("amplitude_phase\t"))
        .unwrap();
    assert_eq!(
        row.split('\t').nth(8),
        Some("uncertain: the function already takes standard deviations")
    );
}

#[test]
fn existing_amplitude_phase_matches_analytic_slopes_and_keeps_value_bits() {
    // Given independent component errors, when propagation runs, then the
    // amplitude and phase errors equal the analytic first-order rule.
    for (re, im) in [(3.0_f64, 4.0), (-3.0, 4.0), (3.0, -4.0), (0.0, 2.0)] {
        for (re_std, im_std) in [(0.01, 0.02), (0.0, 0.02), (0.01, 0.0), (0.0, 0.0)] {
            let (amp, amp_std, phase, phase_std) =
                amplitude_phase(re, re_std, im, im_std).unwrap();
            let plain = amplitude_phase(re, 0.0, im, 0.0).unwrap();
            assert_eq!(amp.to_bits(), plain.0.to_bits());
            assert_eq!(phase.to_bits(), plain.2.to_bits());
            let squared_radius = re * re + im * im;
            let radius = libm::sqrt(squared_radius);
            let want_amp = libm::hypot(re / radius * re_std, im / radius * im_std);
            let want_phase = libm::hypot(
                -im / squared_radius * re_std,
                re / squared_radius * im_std,
            );
            for (actual, expected) in [(amp_std, want_amp), (phase_std, want_phase)] {
                if expected == 0.0 {
                    assert_eq!(actual, 0.0);
                } else {
                    assert!((actual - expected).abs() <= 1e-6 * expected);
                }
            }
        }
    }
}
