//! Given a fixed seed, when noise is added to the inputs, then the sample standard deviation of the
//! outputs agrees with the `_u` results. This is a Monte Carlo test: it finds a wrong derivative.

use ricemath_cheb::uncertainty::{eval_series_u, values_to_coeffs_u};
use ricemath_cheb::{eval_series, values_to_coeffs};

/// Fixed-seed generator (splitmix64) with Box-Muller normal numbers.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (f64::from((self.next_u64() >> 32) as u32) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

fn sample_std(samples: &[f64]) -> f64 {
    let n = f64::from(u32::try_from(samples.len()).unwrap());
    let mean = samples.iter().sum::<f64>() / n;
    (samples.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt()
}

const RUNS: usize = 20_000;

/// The coefficient standard deviations match a simulation of noisy values.
#[test]
fn values_to_coeffs_u_matches_monte_carlo() {
    let values = [1.0_f64, 2.0, 4.0, 3.0, 0.5];
    let sigma = 0.1;
    let n = values.len();
    let (mut c, mut s) = (vec![0.0; n], vec![0.0; n]);
    values_to_coeffs_u(&values, &[sigma], &mut c, &mut s).unwrap();
    let mut rng = Rng(12345);
    let mut out: Vec<Vec<f64>> = vec![Vec::with_capacity(RUNS); n];
    let mut noisy = vec![0.0; n];
    let mut cc = vec![0.0; n];
    for _ in 0..RUNS {
        for (y, v) in noisy.iter_mut().zip(values) {
            *y = v + sigma * rng.normal();
        }
        values_to_coeffs(&noisy, &mut cc).unwrap();
        for (o, v) in out.iter_mut().zip(&cc) {
            o.push(*v);
        }
    }
    for k in 0..n {
        let mc = sample_std(&out[k]);
        assert!((mc - s[k]).abs() < 0.03 * s[k], "k={k} mc={mc} u={}", s[k]);
    }
}

/// The series value standard deviation matches a simulation of noisy coefficients.
#[test]
fn eval_series_u_matches_monte_carlo() {
    let coeffs = [1.0_f64, 2.0, 3.0, -1.0];
    let sigma = [0.05, 0.1, 0.2, 0.15];
    let x = 0.37;
    let (_, u) = eval_series_u(&coeffs, &sigma, x).unwrap();
    let mut rng = Rng(98765);
    let mut noisy = [0.0; 4];
    let mut out = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        for k in 0..4 {
            noisy[k] = coeffs[k] + sigma[k] * rng.normal();
        }
        out.push(eval_series(&noisy, x).unwrap());
    }
    let mc = sample_std(&out);
    assert!((mc - u).abs() < 0.03 * u, "mc={mc} u={u}");
}
