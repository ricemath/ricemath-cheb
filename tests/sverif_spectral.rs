//! Independent O/X/S comparisons of fresh spectral inputs, in both formats.

use ricemath_cheb::{Float, Interval, hessenberg_eigenvalues, roots};

fn numbers<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .filter(|s| !s.is_empty())
        .map(|s| T::from_f64(s.parse().unwrap()))
        .collect()
}

fn spectral<T: Float>() {
    let data = include_str!("sverif/generated/spectral_points.tsv");
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let mut eigen_count = 0;
    let mut root_count = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), 11);
        if row[0] != precision || row[1] == "series_extrema" {
            continue;
        }
        let n: usize = row[2].parse().unwrap();
        let input = numbers::<T>(row[6]);
        let expected = numbers::<f64>(row[7]);
        let scales = numbers::<f64>(row[8]);
        let k: f64 = row[9].parse().unwrap();
        if row[1] == "roots" {
            root_count += 1;
            let a = row[3].parse().unwrap();
            let b = row[4].parse().unwrap();
            let iv = Interval::new(T::from_f64(a), T::from_f64(b)).unwrap();
            let mut out = vec![T::ZERO; n];
            let mut work = vec![T::ZERO; n * n + 2 * n];
            let count = roots(iv, &input, &mut out, &mut work).unwrap();
            assert_eq!(count, expected.len(), "{line}");
            assert!(out[..count].windows(2).all(|p| p[0] <= p[1]));
            for i in 0..count {
                let bound = k * T::EPSILON.to_f64() * scales[i];
                assert!((out[i].to_f64() - expected[i]).abs() <= bound, "{line}");
                root_residual(&input, out[i], (a, b), bound, line);
            }
        } else {
            eigen_count += 1;
            let mut h = input;
            let (mut re, mut im) = (vec![T::ZERO; n], vec![T::ZERO; n]);
            hessenberg_eigenvalues(&mut h, n, &mut re, &mut im).unwrap();
            let pairs: Vec<_> = re
                .iter()
                .zip(&im)
                .map(|(r, i)| (r.to_f64(), i.to_f64()))
                .collect();
            assert!(
                pairs
                    .windows(2)
                    .all(|p| p[0].0 < p[1].0
                        || (p[0].0.total_cmp(&p[1].0).is_eq() && p[0].1 <= p[1].1)),
                "sorted: {line}"
            );
            let mut used = vec![false; n];
            for i in 0..n {
                let distance = |j: usize| {
                    (pairs[j].0 - expected[2 * i]).hypot(pairs[j].1 - expected[2 * i + 1])
                };
                let nearest = (0..n)
                    .filter(|j| !used[*j])
                    .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
                    .unwrap();
                used[nearest] = true;
                assert!(
                    distance(nearest) <= k * T::EPSILON.to_f64() * scales[2 * i],
                    "eigenvalue {i}: {line}"
                );
            }
            spectral_identities::<T>(&pairs, &scales, k, row[10]);
        }
    }
    assert_eq!(eigen_count, 10);
    assert_eq!(root_count, 15);
}

fn root_residual<T: Float>(input: &[T], coordinate: T, (a, b): (f64, f64), bound: f64, line: &str) {
    let x = ((coordinate.to_f64() - (a / 2.0 + b / 2.0)) / ((b - a) / 2.0)).clamp(-1.0, 1.0);
    let theta = libm::acos(x);
    let csum = input.iter().map(|v| v.to_f64().abs()).sum::<f64>();
    let mut slope = 0.0;
    let mut residual = 0.0;
    for (j, c) in input.iter().enumerate() {
        let degree = f64::from(u32::try_from(j).unwrap());
        slope += degree * degree * c.to_f64().abs();
        residual += c.to_f64() * libm::cos(degree * theta);
    }
    // Mean value theorem: |p(x)-p(r)| <= sum j^2|c_j| |x-r|.
    // Add C7 for the independent f64 trigonometric sum, including
    // argument conversion. Position error includes interval mapping.
    let residual_bound = slope * bound / ((b - a) / 2.0) + 128.0 * f64::EPSILON * (csum + slope);
    assert!(residual.abs() <= residual_bound, "residual: {line}");
}

fn spectral_identities<T: Float>(pairs: &[(f64, f64)], scales: &[f64], k: f64, auxiliary: &str) {
    let exact = numbers::<f64>(auxiliary);
    let e = T::EPSILON.to_f64();
    // Sum of the individual position bounds gives the trace bound.
    let trace_error = k * e * scales.iter().step_by(2).sum::<f64>();
    assert!((pairs.iter().map(|p| p.0).sum::<f64>() - exact[0]).abs() <= trace_error);
    assert!(pairs.iter().map(|p| p.1).sum::<f64>().abs() <= trace_error);
    let mut product = (1.0, 0.0);
    let mut magnitude = 1.0;
    let mut radius = 0.0;
    for (j, &(re, im)) in pairs.iter().enumerate() {
        // Product error propagates |delta(ab)| <= |a| db + |b| da + da db.
        let delta = k * e * scales[2 * j];
        let modulus = re.hypot(im);
        radius = radius * modulus + (magnitude + radius) * delta;
        magnitude *= modulus;
        product = (
            product.0 * re - product.1 * im,
            product.0 * im + product.1 * re,
        );
        if im != 0.0 {
            assert!(
                pairs
                    .iter()
                    .any(|p| (p.0 - re).hypot(p.1 + im) <= trace_error)
            );
        }
    }
    // Products are accumulated in f64, including the f32 replay. Bound those
    // arithmetic operations by 8n eps64 times the absolute product scale.
    let arithmetic =
        8.0 * f64::from(u32::try_from(pairs.len()).unwrap()) * f64::EPSILON * magnitude;
    assert!((product.0 - exact[1]).hypot(product.1) <= radius + arithmetic);
}

/// Given fresh rounded spectra, when both types run, then O values, counts, sorting and S identities hold.
#[test]
fn fresh_spectral_oracles_both_precisions() {
    spectral::<f32>();
    spectral::<f64>();
}

/// Given fresh extrema inputs, when both formats run, then independent candidates and ties agree.
#[test]
fn fresh_extrema_oracles_both_precisions() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/sverif/generated");
    if !dir.is_dir() {
        println!("tests/sverif/generated absent in this package; extrema oracle check skipped");
        return;
    }
    let data = std::fs::read_to_string(dir.join("spectral_points.tsv")).unwrap();
    for (precision, epsilon) in [("f64", f64::EPSILON), ("f32", f64::from(f32::EPSILON))] {
        let mut count = 0;
        for line in data
            .lines()
            .filter(|line| !line.starts_with('#'))
        {
            let row: Vec<_> = line.split('\t').collect();
            if row[0] != precision || row[1] != "series_extrema" {
                continue;
            }
            count += 1;
            let a: f64 = row[3].parse().unwrap();
            let b: f64 = row[4].parse().unwrap();
            let expected = numbers::<f64>(row[7]);
            let scales = numbers::<f64>(row[8]);
            assert_eq!(expected.len(), 4);
            assert_eq!(scales.len(), 4);
            let actual = if precision == "f64" {
                let c = numbers::<f64>(row[6]);
                let mut work = vec![0.0; c.len() * c.len() + 3 * c.len()];
                roots::series_extrema(Interval::new(a, b).unwrap(), &c, &mut work)
                    .unwrap()
            } else {
                let c = numbers::<f32>(row[6]);
                let mut work = vec![0.0; c.len() * c.len() + 3 * c.len()];
                roots::series_extrema(
                    Interval::new(f32::from_f64(a), f32::from_f64(b)).unwrap(),
                    &c,
                    &mut work,
                )
                .unwrap()
                .map(f64::from)
            };
            for j in 0..4 {
                assert!(
                    (actual[j] - expected[j]).abs() <= epsilon * scales[j],
                    "extrema result {j}: {actual:?}; {line}"
                );
            }
        }
        assert_eq!(count, 33, "independent extrema rows for {precision}");
    }
}
