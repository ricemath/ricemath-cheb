//! One numeric check for each group of the citation register: barycentric form, calculus, transforms.
//! Expected values come from the printed formulas, computed here with `f64` library math.
use core::f64::consts::PI;
use ricemath_cheb::barycentric::{
    barycentric_eval, barycentric_eval_first, barycentric_weights_first, barycentric_weights_second,
};
use ricemath_cheb::calculus::{
    clenshaw_curtis_weights, derivative, derivative_at, derivative_n, fejer_weights, integral,
    integral_between,
};
use ricemath_cheb::transform::{values_first_to_coeffs, values_to_coeffs};
use ricemath_cheb::{Interval, eval_series, eval_series_on};

fn fl(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

const C: [f64; 5] = [0.7, -0.4, 0.25, 0.1, -0.05];

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} vs {b}");
}

#[test]
fn berrut_weights_eq_5_3_and_5_4() {
    let n = 5;
    let mut w = [0.0; 5];
    barycentric_weights_second(&mut w).unwrap();
    // Weights may differ from the paper by one global sign (rising point order).
    let s = if w[0] > 0.0 { 1.0 } else { -1.0 };
    for (j, wj) in w.iter().enumerate() {
        let half = if j == 0 || j == n - 1 { 0.5 } else { 1.0 };
        close(s * wj, if j % 2 == 0 { half } else { -half }, 1e-15);
    }
    barycentric_weights_first(&mut w).unwrap();
    let s = if w[0] > 0.0 { 1.0 } else { -1.0 };
    for (j, wj) in w.iter().enumerate() {
        let sign = if j % 2 == 0 { 1.0 } else { -1.0 };
        close(s * wj, sign * (PI * fl(2 * j + 1) / 10.0).sin(), 1e-15);
    }
}

#[test]
fn berrut_eq_4_2_value() {
    let f = [1.0, -2.0, 0.5, 3.0];
    let x = 0.3;
    let bary = |pts: &[f64], w: &[f64]| {
        let (mut num, mut den) = (0.0, 0.0);
        for j in 0..4 {
            num += w[j] * f[j] / (x - pts[j]);
            den += w[j] / (x - pts[j]);
        }
        num / den
    };
    let p2: Vec<f64> = (0..4_usize).map(|j| -(PI * fl(j) / 3.0).cos()).collect();
    let w2 = [-0.5, 1.0, -1.0, 0.5];
    close(barycentric_eval(&f, x).unwrap(), bary(&p2, &w2), 1e-13);
    let p1: Vec<f64> = (0..4_usize)
        .map(|j| -(PI * fl(2 * j + 1) / 8.0).cos())
        .collect();
    let w1: Vec<f64> = (0..4_usize)
        .map(|j| (if j % 2 == 0 { -1.0 } else { 1.0 }) * (PI * fl(2 * j + 1) / 8.0).sin())
        .collect();
    close(
        barycentric_eval_first(&f, x).unwrap(),
        bary(&p1, &w1),
        1e-13,
    );
    close(barycentric_eval(&f, p2[1]).unwrap(), f[1], 1e-12);
}

#[test]
fn series_value_matches_cosine_form() {
    let x = 0.37_f64;
    let direct: f64 = C
        .iter()
        .enumerate()
        .map(|(k, c)| c * (fl(k) * x.acos()).cos())
        .sum();
    close(eval_series(&C, x).unwrap(), direct, 1e-14);
}

#[test]
fn derivative_residual_by_central_differences() {
    let iv = Interval::new(1.0, 4.0).unwrap();
    let t = 2.2;
    let h = 1e-5;
    let fd = (eval_series_on(iv, &C, t + h).unwrap() - eval_series_on(iv, &C, t - h).unwrap())
        / (2.0 * h);
    let mut d = [0.0; 5];
    derivative(iv, &C, &mut d).unwrap();
    close(eval_series_on(iv, &d, t).unwrap(), fd, 1e-8);
    close(derivative_at(iv, &C, t).unwrap(), fd, 1e-8);
    let mut d2 = [0.0; 5];
    derivative_n(iv, &C, 2, &mut d2).unwrap();
    let mut dd = [0.0; 5];
    derivative(iv, &d, &mut dd).unwrap();
    for k in 0..5 {
        close(d2[k], dd[k], 1e-14);
    }
}

#[test]
fn integral_residual_by_central_differences() {
    let iv = Interval::new(1.0, 4.0).unwrap();
    let mut big = [0.0; 6];
    integral(iv, &C, &mut big).unwrap();
    let (u, v, h) = (1.5, 3.5, 1e-5);
    close(eval_series_on(iv, &big, 1.0).unwrap(), 0.0, 1e-14);
    let fd = (eval_series_on(iv, &big, v + h).unwrap() - eval_series_on(iv, &big, v - h).unwrap())
        / (2.0 * h);
    close(fd, eval_series_on(iv, &C, v).unwrap(), 1e-8);
    let diff = eval_series_on(iv, &big, v).unwrap() - eval_series_on(iv, &big, u).unwrap();
    close(integral_between(iv, &C, u, v).unwrap(), diff, 1e-13);
}

#[test]
fn transforms_match_cosine_sums() {
    let f = [0.5, -1.0, 2.0, 0.25, 1.5];
    let (m, n) = (4.0, 5.0);
    let mut c = [0.0; 5];
    values_to_coeffs(&f, &mut c).unwrap();
    for (k, ck) in c.iter().enumerate() {
        let mut sum = 0.0;
        for (j, fj) in f.iter().enumerate() {
            let w = if j == 0 || j == 4 { 0.5 } else { 1.0 };
            sum += w * fj * (PI * fl(j * k) / m).cos();
        }
        let ends = if k == 0 || k == 4 { 0.5 } else { 1.0 };
        let sgn = if k % 2 == 0 { 1.0 } else { -1.0 };
        close(*ck, ends * sgn * 2.0 / m * sum, 1e-13);
    }
    values_first_to_coeffs(&f, &mut c).unwrap();
    for (k, ck) in c.iter().enumerate() {
        let sum: f64 = f
            .iter()
            .enumerate()
            .map(|(j, fj)| fj * (PI * fl(k * (2 * j + 1)) / (2.0 * n)).cos())
            .sum();
        let ends = if k == 0 { 0.5 } else { 1.0 };
        let sgn = if k % 2 == 0 { 1.0 } else { -1.0 };
        close(*ck, ends * sgn * 2.0 / n * sum, 1e-13);
    }
}

#[test]
fn quadrature_weights_match_cosine_sums() {
    let n = 5;
    let mut w = [0.0; 5];
    clenshaw_curtis_weights(&mut w).unwrap();
    for (j, wj) in w.iter().enumerate() {
        let mut s = 0.0;
        for k in (0..=4).step_by(2) {
            let e = if k == 0 || k == 4 { 0.5 } else { 1.0 };
            s += e * 2.0 / (1.0 - fl(k * k)) * (PI * fl(j * k) / 4.0).cos();
        }
        let ends = if j == 0 || j == 4 { 0.5 } else { 1.0 };
        close(*wj, ends * 2.0 / 4.0 * s, 1e-13);
    }
    fejer_weights(&mut w).unwrap();
    for (j, wj) in w.iter().enumerate() {
        let mut s = 0.0;
        for k in (0..n).step_by(2) {
            let e = if k == 0 { 0.5 } else { 1.0 };
            s += e * 2.0 / (1.0 - fl(k * k)) * (PI * fl(k * (2 * j + 1)) / 10.0).cos();
        }
        close(*wj, 2.0 / 5.0 * s, 1e-13);
    }
}

#[test]
fn constant_series_and_oriented_integral_edges() {
    let iv = Interval::new(1.0, 4.0).unwrap();
    let c = [3.0];
    close(eval_series(&c, -1.0).unwrap(), c[0], 0.0);
    close(barycentric_eval(&c, -1.0).unwrap(), c[0], 0.0);
    close(barycentric_eval_first(&c, 0.0).unwrap(), c[0], 0.0);
    let mut one = [0.0];
    barycentric_weights_first(&mut one).unwrap();
    close(one[0], 1.0, 1e-15);
    barycentric_weights_second(&mut one).unwrap();
    close(one[0], 1.0, 0.0);
    for transform in [values_to_coeffs, values_first_to_coeffs] {
        transform(&c, &mut one).unwrap();
        close(one[0], c[0], 0.0);
    }
    for weights in [clenshaw_curtis_weights, fejer_weights] {
        weights(&mut one).unwrap();
        close(one[0], 2.0, 0.0);
    }
    derivative(iv, &c, &mut one).unwrap();
    close(one[0], 0.0, 0.0);
    close(derivative_at(iv, &c, iv.a()).unwrap(), 0.0, 0.0);
    derivative_n(iv, &c, 0, &mut one).unwrap();
    close(one[0], c[0], 0.0);
    derivative_n(iv, &c, 1, &mut one).unwrap();
    close(one[0], 0.0, 0.0);
    let mut primitive = [0.0; 2];
    integral(iv, &c, &mut primitive).unwrap();
    close(eval_series_on(iv, &primitive, iv.a()).unwrap(), 0.0, 0.0);
    close(eval_series_on(iv, &primitive, iv.b()).unwrap(), 9.0, 0.0);
    close(integral_between(iv, &c, iv.a(), iv.b()).unwrap(), 9.0, 0.0);
    close(integral_between(iv, &c, iv.b(), iv.a()).unwrap(), -9.0, 0.0);
    close(integral_between(iv, &c, 2.0, 2.0).unwrap(), 0.0, 0.0);
}
