//! Emit the Rust core results for the eight added series routines, from the fixture inputs.
//! Columns: precision, routine, input bits (comma list), result bits. Only successful calls.
#![expect(
    clippy::indexing_slicing,
    clippy::print_stdout,
    clippy::cast_precision_loss,
    reason = "a fixture-dump tool: it prints rows to stdout and indexes tab fields of fixed-shape fixture lines"
)]
use ricemath_cheb::{Float, Interval, algebra, calculus};

fn hex(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn list<T: Float>(field: &str) -> Vec<T> {
    if field.is_empty() || field == "-" {
        return Vec::new();
    }
    field
        .split(',')
        .filter_map(|v| v.parse::<f64>().ok())
        .map(T::from_f64)
        .collect()
}
fn wide<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|x| x.to_f64()).collect()
}
fn emit(kind: &str, name: &str, input: &[f64], output: &[f64]) {
    println!("{kind}\t{name}\t{}\t{}", hex(input), hex(output));
}

fn run<T: Float>(kind: &str, monomial: &str, calculus2: &str, quad: &str) {
    for line in monomial.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        if f[1] == "error" {
            continue;
        }
        let a = list::<T>(f[1]);
        let mut out = vec![T::ZERO; list::<T>(f[2]).len()];
        let mut work = vec![T::ZERO; 2 * a.len() + 1];
        let done = match f[0] {
            "series_multiply_x" => algebra::series_multiply_x(&a, &mut out),
            "series_from_monomial" => algebra::series_from_monomial(&a, &mut out),
            _ => algebra::series_to_monomial(&a, &mut out, &mut work),
        };
        if done.is_ok() {
            emit(kind, f[0], &wide(&a), &wide(&out));
        }
    }
    for line in calculus2.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let (Ok(a), Ok(b)) = (f[1].parse::<f64>(), f[2].parse::<f64>()) else {
            continue;
        };
        let Ok(iv) = Interval::new(T::from_f64(a), T::from_f64(b)) else {
            continue;
        };
        let c = list::<T>(f[3]);
        let (u, v) = (
            T::from_f64(f[4].parse().unwrap_or(0.0)),
            T::from_f64(f[5].parse().unwrap_or(0.0)),
        );
        let m: usize = f[6].parse().unwrap_or(0);
        let (ab, uv) = (
            vec![iv.a().to_f64(), iv.b().to_f64()],
            (u.to_f64(), v.to_f64()),
        );
        let head = |extra: &[f64]| [ab.clone(), extra.to_vec(), wide(&c)].concat();
        match f[0] {
            "derivative_at" => {
                if let Ok(r) = calculus::derivative_at(iv, &c, u) {
                    emit(kind, f[0], &head(&[uv.0]), &[r.to_f64()]);
                }
            }
            "derivative_n" => {
                let mut out = vec![T::ZERO; c.len()];
                if calculus::derivative_n(iv, &c, m, &mut out).is_ok() {
                    emit(
                        kind,
                        f[0],
                        &head(&[f64::from(u32::try_from(m).unwrap_or(0))]),
                        &wide(&out),
                    );
                }
            }
            "integral_between" => {
                if let Ok(r) = calculus::integral_between(iv, &c, u, v) {
                    emit(kind, f[0], &head(&[uv.0, uv.1]), &[r.to_f64()]);
                }
            }
            _ => {}
        }
    }
    for line in quad.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let Ok(n) = f[1].parse::<usize>() else {
            continue;
        };
        let mut out = vec![T::ZERO; n];
        if calculus::clenshaw_curtis_weights(&mut out).is_ok() {
            emit(kind, "clenshaw_curtis_weights", &[n as f64], &wide(&out));
        }
        if calculus::fejer_weights(&mut out).is_ok() {
            emit(kind, "fejer_weights", &[n as f64], &wide(&out));
        }
    }
}

fn main() {
    run::<f64>(
        "f64",
        include_str!("../../tests/data/monomial.tsv"),
        include_str!("../../tests/data/calculus2.tsv"),
        include_str!("../../tests/data/quad_weights.tsv"),
    );
    run::<f32>(
        "f32",
        include_str!("../../tests/data/monomial_f32.tsv"),
        include_str!("../../tests/data/calculus2_f32.tsv"),
        include_str!("../../tests/data/quad_weights_f32.tsv"),
    );
}
