//! Measure direct and FFT times and round-trip error. Run with --release.
use core::fmt::Write as _;
use core::hint::black_box;
use core::time::Duration;
use ricemath_cheb::transform::{
    coeffs_to_values, coeffs_to_values_fast, coeffs_to_values_first, coeffs_to_values_first_fast,
    fast_work_len, values_first_to_coeffs, values_first_to_coeffs_fast, values_to_coeffs,
    values_to_coeffs_fast,
};
use ricemath_cheb::{Error, Float};
use std::io::Write as _;
use std::time::Instant;

type Direct = fn(&[f64], &mut [f64]) -> Result<(), Error>;
type Fast<T> = fn(&[T], &mut [T], &mut [T]) -> Result<(), Error>;
type ReportResult<T> = Result<T, Box<dyn core::error::Error>>;

fn samples<T: Float>(n: usize) -> Vec<T> {
    let mut state = 17_u64;
    (0..n)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let high = u32::try_from(state >> 32).unwrap_or(0);
            T::from_f64(f64::from(high) / f64::from(u32::MAX) - 0.5)
        })
        .collect()
}

fn median_time(mut run: impl FnMut() -> Result<(), Error>) -> Result<f64, Error> {
    run()?;
    let mut times = [0.0_f64; 5];
    for time in &mut times {
        let start = Instant::now();
        let mut count = 0_u32;
        loop {
            run()?;
            count += 1;
            if start.elapsed() >= Duration::from_millis(2) {
                break;
            }
        }
        *time = start.elapsed().as_secs_f64() * 1e6 / f64::from(count);
    }
    times.sort_by(f64::total_cmp);
    Ok(times.get(2).copied().unwrap_or(0.0))
}

fn timings(report: &mut String) -> ReportResult<()> {
    writeln!(
        report,
        "| n | routine | direct us | fast us | direct / fast |"
    )?;
    writeln!(report, "|---:|---|---:|---:|---:|")?;
    let pairs: [(&str, Direct, Fast<f64>); 4] = [
        (
            "second to coefficients",
            values_to_coeffs,
            values_to_coeffs_fast,
        ),
        (
            "first to coefficients",
            values_first_to_coeffs,
            values_first_to_coeffs_fast,
        ),
        ("second to values", coeffs_to_values, coeffs_to_values_fast),
        (
            "first to values",
            coeffs_to_values_first,
            coeffs_to_values_first_fast,
        ),
    ];
    for n in [8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 4097] {
        let input = samples::<f64>(n);
        let mut out = vec![0.0; n];
        let mut work = vec![0.0; fast_work_len::<f64>(n)?];
        for (name, direct, fast) in pairs {
            let dt = median_time(|| {
                direct(black_box(&input), black_box(&mut out))?;
                black_box(&out);
                Ok(())
            })?;
            let ft = median_time(|| {
                fast(black_box(&input), black_box(&mut out), black_box(&mut work))?;
                black_box(&out);
                Ok(())
            })?;
            writeln!(
                report,
                "| {n} | {name} | {dt:.3} | {ft:.3} | {:.2} |",
                dt / ft
            )?;
        }
    }
    Ok(())
}

fn errors<T: Float>(report: &mut String, name: &str) -> ReportResult<()> {
    for power in [4, 8, 12, 16, 18, 20] {
        let n = 1 << power;
        let input = samples::<T>(n);
        let mut values = vec![T::ZERO; n];
        let mut back = values.clone();
        let mut work = vec![T::ZERO; fast_work_len::<T>(n)?];
        let pairs: [(Fast<T>, Fast<T>); 2] = [
            (coeffs_to_values_first_fast, values_first_to_coeffs_fast),
            (coeffs_to_values_fast, values_to_coeffs_fast),
        ];
        for (kind, (to_values, to_coeffs)) in ["first", "second"].into_iter().zip(pairs) {
            to_values(&input, &mut values, &mut work)?;
            to_coeffs(&values, &mut back, &mut work)?;
            let mut max_error = 0.0_f64;
            let mut sum = 0.0;
            for (a, b) in input.iter().zip(&back) {
                let error = a.to_f64() - b.to_f64();
                max_error = max_error.max(error.abs());
                sum += error * error;
            }
            let bound = if name == "f64" { 2e-10 } else { 1e-5 };
            if max_error > bound {
                return Err(
                    format!("{name} {kind} n={n}: error {max_error} exceeds {bound}").into(),
                );
            }
            let rms = libm::sqrt(sum / <f64 as Float>::from_usize(n));
            writeln!(
                report,
                "| {n} | {name} | {kind} | {max_error:.6e} | {rms:.6e} |"
            )?;
        }
    }
    Ok(())
}

fn main() -> ReportResult<()> {
    let mut report = String::from("## Timing samples\n\n");
    timings(&mut report)?;
    writeln!(report, "\n## Round-trip samples\n")?;
    writeln!(
        report,
        "| n | type | nodes | max absolute error | RMS error |"
    )?;
    writeln!(report, "|---:|---|---|---:|---:|")?;
    errors::<f64>(&mut report, "f64")?;
    errors::<f32>(&mut report, "f32")?;
    std::io::stdout().write_all(report.as_bytes())?;
    Ok(())
}
