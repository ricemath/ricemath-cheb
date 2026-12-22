//! Time the four direct and fast transforms; run with --release.
use core::hint::black_box;
use ricemath_cheb::{
    Error, Float,
    transform::{
        coeffs_to_values, coeffs_to_values_fast, coeffs_to_values_first,
        coeffs_to_values_first_fast, fast_work_len, values_first_to_coeffs,
        values_first_to_coeffs_fast, values_to_coeffs, values_to_coeffs_fast,
    },
};
use std::{io::Write, time::Instant};
type Direct = fn(&[f64], &mut [f64]) -> Result<(), Error>;
type Fast = fn(&[f64], &mut [f64], &mut [f64]) -> Result<(), Error>;
fn main() -> Result<(), Box<dyn core::error::Error>> {
    let pairs: [(&str, Direct, Fast); 4] = [
        ("second forward", values_to_coeffs, values_to_coeffs_fast),
        (
            "first forward",
            values_first_to_coeffs,
            values_first_to_coeffs_fast,
        ),
        ("second inverse", coeffs_to_values, coeffs_to_values_fast),
        (
            "first inverse",
            coeffs_to_values_first,
            coeffs_to_values_first_fast,
        ),
    ];
    for n in [16, 32, 64, 128, 256, 512, 1024] {
        let input: Vec<f64> = (0..n).map(|j| libm::sin(f64::from_usize(j))).collect();
        let mut out = vec![0.0; n];
        let mut work = vec![0.0; fast_work_len::<f64>(n)?];
        for (name, direct, fast) in pairs {
            let start = Instant::now();
            for _ in 0..10 {
                direct(black_box(&input), black_box(&mut out))?;
            }
            let direct_time = start.elapsed().as_secs_f64() / 10.0;
            let start = Instant::now();
            for _ in 0..10 {
                fast(black_box(&input), black_box(&mut out), black_box(&mut work))?;
            }
            let fast_time = start.elapsed().as_secs_f64() / 10.0;
            writeln!(
                std::io::stdout(),
                "{name} n={n} direct={direct_time:.9} fast={fast_time:.9}"
            )?;
        }
    }
    Ok(())
}
