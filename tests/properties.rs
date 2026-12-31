//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_cheb::remez::{MinimaxOptions, minimax};
use ricemath_cheb::uncertainty::eval_series_u;
use ricemath_cheb::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// `got` equals `want` within `tolerance` times `scale`; the scale is the size of the inputs.
fn close(what: &str, got: f64, want: f64, scale: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * scale,
        "{what}: {got:e}, not {want:e} (scale {scale:e})"
    );
}

/// The whole number at the top of `x` (for example 3.2 gives 4); no cast, so no lint exception.
fn whole(x: f64) -> usize {
    (0_u32..1000).take_while(|&k| f64::from(k) < x).count()
}

/// A small index as a number.
fn real(j: usize) -> f64 {
    f64::from(u32::try_from(j).unwrap())
}

const WIDE: (f64, f64) = (-3.0, 3.0);

#[test]
fn an_interval_maps_back_and_forth() {
    // Each map has a few rounding errors of the size of the interval.
    law(1, [(-50.0, 0.0), (0.5, 80.0), (-1.0, 1.0)], |[a, w, x]| {
        let iv = Interval::new(a, a + w).unwrap();
        let t = iv.from_unit(x);
        close("to_unit", iv.to_unit(t), x, 1.0, 1e-13);
        close("mid", iv.mid(), f64::midpoint(iv.a(), iv.b()), w, 1e-15);
        close(
            "half_width",
            2.0 * iv.half_width(),
            iv.b() - iv.a(),
            w,
            1e-15,
        );
    });
}

#[test]
fn the_points_of_the_second_kind_are_symmetric_and_rise() {
    law(2, [(2.0, 40.0)], |[n]| {
        let n = whole(n);
        let mut x = vec![0.0; n];
        chebyshev_points_second(&mut x).unwrap();
        let mut y = vec![0.0; n];
        chebyshev_points_first(&mut y).unwrap();
        for j in 0..n {
            close("second", x[j], -x[n - 1 - j], 1.0, 4e-16);
            close("first", y[j], -y[n - 1 - j], 1.0, 4e-16);
        }
        assert!(x.windows(2).all(|p| p[0] < p[1]) && y.windows(2).all(|p| p[0] < p[1]));
    });
}

#[test]
fn values_and_coefficients_are_inverse_functions() {
    // Documented accuracy: a few units of the rounding error times log2(n); 1e-13 holds for n <= 24.
    law(
        3,
        [WIDE, WIDE, WIDE, WIDE, (3.0, 24.0)],
        |[a, b, c, d, n]| {
            let n = whole(n);
            let values: Vec<f64> = (0..n)
                .map(|j| a * real(j).sin() + b * real(j) / 7.0 + c + d * (real(j) * 0.37).cos())
                .collect();
            let scale = values.iter().fold(0.0_f64, |m, v| m.max(v.abs())).max(1.0);
            let (mut coeffs, mut back) = (vec![0.0; n], vec![0.0; n]);
            values_to_coeffs(&values, &mut coeffs).unwrap();
            coeffs_to_values(&coeffs, &mut back).unwrap();
            let (mut coeffs_first, mut back_first) = (vec![0.0; n], vec![0.0; n]);
            values_first_to_coeffs(&values, &mut coeffs_first).unwrap();
            coeffs_to_values_first(&coeffs_first, &mut back_first).unwrap();
            for j in 0..n {
                close("second kind", back[j], values[j], scale, 1e-13);
                close("first kind", back_first[j], values[j], scale, 1e-13);
            }
        },
    );
}

#[test]
fn the_fast_transform_agrees_with_the_plain_transform() {
    law(4, [WIDE, WIDE, (3.0, 30.0)], |[a, b, n]| {
        let n = whole(n);
        let values: Vec<f64> = (0..n).map(|j| a * (real(j) * 0.9).sin() + b).collect();
        let scale = values.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
        let (mut plain, mut fast) = (vec![0.0; n], vec![0.0; n]);
        let mut work = vec![0.0; transform::fast_work_len::<f64>(n).unwrap()];
        values_to_coeffs(&values, &mut plain).unwrap();
        transform::values_to_coeffs_fast(&values, &mut fast, &mut work).unwrap();
        for j in 0..n {
            close("fast", fast[j], plain[j], scale, 1e-13);
        }
    });
}

#[test]
fn evaluation_is_linear_and_the_scale_law_holds() {
    law(
        5,
        [WIDE, WIDE, WIDE, WIDE, (-1.0, 1.0), (-4.0, 4.0)],
        |[a, b, c, d, x, k]| {
            let s = [a, b, c, d];
            let scaled = s.map(|v| v * k);
            let (p, q) = (
                eval_series(&s, x).unwrap(),
                eval_series(&scaled, x).unwrap(),
            );
            close("scale", q, k * p, 12.0, 1e-14);
            let mut sum = [0.0; 4];
            series_add(&s, &scaled, &mut sum).unwrap();
            close("sum", eval_series(&sum, x).unwrap(), p + q, 40.0, 1e-14);
            // a series on an interval is the same series in its unit coordinate
            let iv = Interval::new(-2.0, 5.0).unwrap();
            close(
                "on",
                eval_series_on(iv, &s, iv.from_unit(x)).unwrap(),
                p,
                12.0,
                1e-14,
            );
        },
    );
}

#[test]
fn barycentric_interpolation_equals_the_series_of_the_values() {
    law(
        6,
        [WIDE, WIDE, WIDE, (-1.0, 1.0), (3.0, 20.0)],
        |[a, b, c, x, n]| {
            let n = whole(n);
            let values: Vec<f64> = (0..n)
                .map(|j| a + b * (real(j) * 0.7).sin() + c * (real(j) * 0.2).cos())
                .collect();
            let scale = values.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
            let mut coeffs = vec![0.0; n];
            values_to_coeffs(&values, &mut coeffs).unwrap();
            close(
                "second",
                barycentric_eval(&values, x).unwrap(),
                eval_series(&coeffs, x).unwrap(),
                scale,
                1e-12,
            );
            values_first_to_coeffs(&values, &mut coeffs).unwrap();
            close(
                "first",
                barycentric_eval_first(&values, x).unwrap(),
                eval_series(&coeffs, x).unwrap(),
                scale,
                1e-12,
            );
        },
    );
}

#[test]
fn a_built_series_reproduces_its_function() {
    law(
        7,
        [(0.2, 2.0), (-1.0, 1.0), (-2.0, -0.1), (0.1, 3.0)],
        |[k, p, lo, w]| {
            let iv = Interval::new(lo, lo + w).unwrap();
            let f = |t: f64| (k * t).sin() + p * t * t;
            let t = iv.from_unit(0.3);
            let (mut c, mut work) = ([0.0; 24], [0.0; 24]);
            from_fn(f, iv, &mut c, &mut work).unwrap();
            close(
                "from_fn",
                eval_series_on(iv, &c, t).unwrap(),
                f(t),
                8.0,
                1e-12,
            );
            let (mut c, mut work) = ([0.0; 65], [0.0; 65]);
            let len = from_fn_adaptive(f, iv, 1e-10, &mut c, &mut work).unwrap();
            close(
                "adaptive",
                eval_series_on(iv, &c[..len], t).unwrap(),
                f(t),
                8.0,
                1e-9,
            );
        },
    );
}

#[test]
fn the_derivative_undoes_the_integral() {
    law(
        8,
        [WIDE, WIDE, WIDE, WIDE, (0.5, 6.0)],
        |[a, b, c, d, w]| {
            let iv = Interval::new(-1.0, -1.0 + w).unwrap();
            let s = [a, b, c, d];
            let (mut big, mut back) = ([0.0; 5], [0.0; 5]);
            integral(iv, &s, &mut big).unwrap();
            derivative(iv, &big, &mut back).unwrap();
            for k in 0..4 {
                close("derivative of integral", back[k], s[k], 3.0, 1e-13);
            }
            // the integral from a to b is the same number in three ways
            let whole = definite_integral(iv, &s).unwrap();
            close(
                "between",
                calculus::integral_between(iv, &s, iv.a(), iv.b()).unwrap(),
                whole,
                3.0 * w,
                1e-13,
            );
            close(
                "at the end",
                eval_series_on(iv, &big, iv.b()).unwrap()
                    - eval_series_on(iv, &big, iv.a()).unwrap(),
                whole,
                3.0 * w,
                1e-13,
            );
        },
    );
}

#[test]
fn the_quadrature_weights_integrate_a_constant_and_are_symmetric() {
    law(9, [(2.0, 40.0)], |[n]| {
        let n = whole(n);
        for first in [false, true] {
            let mut w = vec![0.0; n];
            if first {
                calculus::fejer_weights(&mut w).unwrap();
            } else {
                calculus::clenshaw_curtis_weights(&mut w).unwrap();
            }
            close("sum is 2", w.iter().sum::<f64>(), 2.0, 1.0, 1e-14);
            for j in 0..n {
                close("symmetry", w[j], w[n - 1 - j], 1.0, 1e-14);
            }
        }
    });
}

#[test]
fn the_algebra_of_series_is_commutative_and_matches_pointwise_values() {
    law(
        10,
        [WIDE, WIDE, WIDE, WIDE, (-1.0, 1.0)],
        |[a, b, c, d, x]| {
            let (f, g) = ([a, b, c], [d, a, b]);
            let (mut fg, mut gf) = ([0.0; 6], [0.0; 6]);
            series_multiply(&f, &g, &mut fg).unwrap();
            series_multiply(&g, &f, &mut gf).unwrap();
            for k in 0..6 {
                close("commutative", fg[k], gf[k], 100.0, 1e-15);
            }
            let want = eval_series(&f, x).unwrap() * eval_series(&g, x).unwrap();
            close("product", eval_series(&fg, x).unwrap(), want, 100.0, 1e-13);
            // the monomial form and the series form give the same function
            let mut mono = [0.0; 3];
            algebra::series_to_monomial(&f, &mut mono, &mut [0.0; 6]).unwrap();
            let horner = mono[0] + x * (mono[1] + x * mono[2]);
            close("monomial", horner, eval_series(&f, x).unwrap(), 20.0, 1e-13);
            let mut back = [0.0; 3];
            algebra::series_from_monomial(&mono, &mut back).unwrap();
            for k in 0..3 {
                close("monomial round trip", back[k], f[k], 20.0, 1e-13);
            }
            // times x
            let mut fx = [0.0; 4];
            algebra::series_multiply_x(&f, &mut fx).unwrap();
            close(
                "times x",
                eval_series(&fx, x).unwrap(),
                x * eval_series(&f, x).unwrap(),
                10.0,
                1e-13,
            );
        },
    );
}

#[test]
fn the_roots_of_a_product_are_found() {
    law(
        11,
        [(-0.9, -0.3), (-0.1, 0.2), (0.4, 0.9)],
        |[r1, r2, r3]| {
            let iv = Interval::unit();
            // the power form of the product is exact in 4 numbers, so the series has degree 3
            let pairs = r1 * r2 + r1 * r3 + r2 * r3;
            let mut c = [0.0; 4];
            algebra::series_from_monomial(&[-r1 * r2 * r3, pairs, -(r1 + r2 + r3), 1.0], &mut c)
                .unwrap();

            let (mut out, mut work) = ([0.0; 3], [0.0; 64]);
            let n = roots(iv, &c, &mut out, &mut work).unwrap();
            assert_eq!(n, 3, "roots {r1} {r2} {r3}: {out:?}");
            let mut found = out[..n].to_vec();
            found.sort_by(f64::total_cmp);
            // single roots: the error is a few units of the rounding error divided by the slope
            for (got, want) in found.iter().zip([r1, r2, r3]) {
                close("root", *got, want, 1.0, 1e-9);
            }
        },
    );
}

#[test]
fn the_eigenvalues_of_a_matrix_keep_the_trace() {
    law(
        12,
        [WIDE, WIDE, WIDE, WIDE, WIDE, WIDE],
        |[a, b, c, d, e, f]| {
            let mut h = [a, b, c, d, e, f, 0.0, 0.5, a];
            let trace = a + e + a;
            let (mut re, mut im) = ([0.0; 3], [0.0; 3]);
            hessenberg_eigenvalues(&mut h, 3, &mut re, &mut im).unwrap();
            close("trace", re.iter().sum::<f64>(), trace, 10.0, 1e-12);
            close(
                "complex pairs cancel",
                im.iter().sum::<f64>(),
                0.0,
                10.0,
                1e-12,
            );
        },
    );
}

#[test]
fn the_minimax_error_is_not_larger_than_the_interpolation_error() {
    law(13, [(0.3, 1.5), (0.5, 2.0)], |[k, w]| {
        let f = |x: f64| (k * x).exp();
        let iv = Interval::new(-w, w).unwrap();
        let options = MinimaxOptions {
            tol: 1e-6,
            max_iter: 60,
        };
        let (mut c, mut work) = ([0.0; 5], [0.0; 64]);
        let fit = minimax(f, -w, w, 4, options, &mut c, &mut work).unwrap();
        let (mut ci, mut wi) = ([0.0; 5], [0.0; 5]);
        from_fn(f, iv, &mut ci, &mut wi).unwrap();
        let worst = (0..=400).map(|j| {
            let t = -w + 2.0 * w * f64::from(j) / 400.0;
            (eval_series_on(iv, &ci, t).unwrap() - f(t)).abs()
        });
        let interpolation = worst.fold(0.0_f64, f64::max);
        assert!(
            fit.max_error <= interpolation * (1.0 + 1e-6) + 1e-15,
            "{fit:?} against {interpolation:e}"
        );
        assert!(fit.levelled_error.abs() <= fit.max_error * (1.0 + 1e-6) + 1e-15);
    });
}

#[test]
fn the_uncertainty_of_a_series_follows_the_scale_law() {
    law(
        14,
        [WIDE, WIDE, WIDE, (0.01, 0.5), (-1.0, 1.0), (0.1, 5.0)],
        |[a, b, c, s, x, k]| {
            let (coeffs, std) = ([a, b, c], [s, 2.0 * s, 0.5 * s]);
            let (v, u) = eval_series_u(&coeffs, &std, x).unwrap();
            close("value", v, eval_series(&coeffs, x).unwrap(), 10.0, 1e-14);
            let (v2, u2) = eval_series_u(&coeffs.map(|c| c * k), &std.map(|s| s * k), x).unwrap();
            close("scaled value", v2, k * v, 60.0, 1e-14);
            close("scaled std", u2, k * u, 3.0 * k, 1e-13);
            let (_, none) = eval_series_u(&coeffs, &[0.0; 3], x).unwrap();
            assert_eq!(none, 0.0);
        },
    );
}
