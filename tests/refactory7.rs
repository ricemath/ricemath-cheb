//! Float conversion checks for refactory 7.
use ricemath_cheb::Float;

/// The text of a joined file: `None` in a package that has no tools/parts.py.
fn joined(name: &str) -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/parts.py").is_file() {
        return None;
    }
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(root)
        .output()
        .expect("python3 runs tools/parts.py");
    assert!(out.status.success(), "tools/parts.py --show {name} failed");
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn float_conversion_exceptions_are_removed() {
    // Given the float module, when its lint attributes are read, then both cast exceptions are gone.
    let source = include_str!("../src/float.rs");
    assert!(!source.contains("clippy::cast_possible_truncation"));
    assert!(!source.contains("clippy::cast_precision_loss"));
    let baseline = joined("tools/lint/baseline.txt").unwrap_or_default();
    assert!(
        !baseline
            .lines()
            .any(|line| line.starts_with("src/float.rs "))
    );
}

#[test]
fn usize_conversions_keep_nearest_even_bits() {
    // Given counts at each binary boundary, when converted, then exact decimal parsing agrees.
    for shift in 0..usize::BITS {
        let boundary = 1_usize << shift;
        for offset in 0..64 {
            for n in [
                boundary.saturating_sub(offset),
                boundary.saturating_add(offset),
            ] {
                let decimal = n.to_string();
                assert_eq!(
                    <f32 as Float>::from_usize(n).to_bits(),
                    decimal.parse::<f32>().unwrap().to_bits()
                );
                assert_eq!(
                    <f64 as Float>::from_usize(n).to_bits(),
                    decimal.parse::<f64>().unwrap().to_bits()
                );
            }
        }
    }
    // Test both even and odd retained significands at every inexact count scale.
    for precision in [24, 53] {
        for exponent in precision..usize::BITS {
            let boundary = 1_usize << exponent;
            let half = 1_usize << (exponent - precision);
            for midpoint in [boundary + half, boundary + 3 * half] {
                for n in [midpoint - 1, midpoint, midpoint + 1] {
                    let decimal = n.to_string();
                    assert_eq!(
                        <f32 as Float>::from_usize(n).to_bits(),
                        decimal.parse::<f32>().unwrap().to_bits()
                    );
                    assert_eq!(
                        <f64 as Float>::from_usize(n).to_bits(),
                        decimal.parse::<f64>().unwrap().to_bits()
                    );
                }
            }
        }
    }
    let decimal = usize::MAX.to_string();
    assert_eq!(
        <f32 as Float>::from_usize(usize::MAX).to_bits(),
        decimal.parse::<f32>().unwrap().to_bits()
    );
    assert_eq!(
        <f64 as Float>::from_usize(usize::MAX).to_bits(),
        decimal.parse::<f64>().unwrap().to_bits()
    );
}

fn check_finite(v: f64) {
    // The precision exceeds the exact decimal expansion of every finite binary64 value.
    let decimal = format!("{v:.1100e}");
    let expected = decimal.parse::<f32>().unwrap();
    assert_eq!(
        <f32 as Float>::from_f64(v).to_bits(),
        expected.to_bits(),
        "{v:e}"
    );
    assert_eq!(<f64 as Float>::from_f64(v).to_bits(), v.to_bits());
}

#[test]
fn f64_conversion_keeps_boundary_and_sample_bits() {
    // Given finite values and rounding boundaries, when narrowed, then exact decimal parsing agrees.
    for bits in [
        0,
        1,
        0x007f_ffff,
        0x0080_0000,
        0x3f80_0000,
        0x3f80_0001,
        0x7f7f_ffff,
    ] {
        let lower = f64::from(f32::from_bits(bits));
        check_finite(lower);
        check_finite(-lower);
        let upper = if bits == 0x7f7f_ffff {
            lower + 2.0_f64.powi(104)
        } else {
            f64::from(f32::from_bits(bits + 1))
        };
        let midpoint = lower / 2.0 + upper / 2.0;
        for v in [
            f64::from_bits(midpoint.to_bits() - 1),
            midpoint,
            f64::from_bits(midpoint.to_bits() + 1),
        ] {
            check_finite(v);
            check_finite(-v);
        }
    }
    let mut bits = 1_u64;
    for _ in 0..2048 {
        bits = bits.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let v = f64::from_bits(bits);
        if v.is_finite() {
            check_finite(v);
        }
    }
}

#[test]
fn f64_conversion_keeps_special_bits() {
    // Given infinities and NaN payloads, when narrowed, then the sign and high payload bits remain.
    for (input, expected) in [
        (0x7ff0_0000_0000_0000, 0x7f80_0000),
        (0xfff0_0000_0000_0000, 0xff80_0000),
        (0x7ff0_0000_0000_0001, 0x7fc0_0000),
        (0xfff8_2468_a000_0000, 0xffc1_2345),
    ] {
        assert_eq!(
            <f32 as Float>::from_f64(f64::from_bits(input)).to_bits(),
            expected
        );
    }
}
