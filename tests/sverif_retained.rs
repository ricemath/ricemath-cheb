//! Direct proofs for retained edge and property findings. Expected polynomials
//! below use power expressions, not a recurrence from the implementation.

use ricemath_cheb::{Error, Float, Interval, MAX_LEN, MAX_ORDER, roots};

fn root_thresholds<T: Float>() {
    let iv = Interval::unit();
    let sentinel = T::from_f64(37.0);
    let mut out = [sentinel; 2];
    let mut work = [sentinel; 8];
    for factor in [T::HALF, T::ONE] {
        let c = [T::HALF, T::ONE, factor * T::EPSILON];
        assert_eq!(roots(iv, &c, &mut out[..1], &mut work[..3]), Ok(1));
        assert_eq!(out[0], -T::HALF);
        assert_eq!(out[1], sentinel);
    }
    let c = [T::HALF, T::ONE, T::TWO * T::EPSILON];
    assert_eq!(
        roots(iv, &c, &mut out[..1], &mut []),
        Err(Error::SliceTooShort {
            name: "out",
            needed: 2,
            found: 1
        })
    );
    assert_eq!(
        roots(iv, &c, &mut out, &mut work[..7]),
        Err(Error::SliceTooShort {
            name: "work",
            needed: 8,
            found: 7
        })
    );
    assert_eq!(roots(iv, &c, &mut out, &mut work), Ok(1));
    for constant in [-T::ONE, T::ONE] {
        assert_eq!(roots(iv, &[constant], &mut [], &mut []), Ok(0));
    }
    assert_eq!(
        roots(iv, &[T::ZERO, -T::ZERO], &mut [], &mut []),
        Err(Error::InvalidInput {
            name: "coeffs",
            reason: "must not all be zero"
        })
    );
    // N is not the degree: a maximum-length vector can trim to a line.
    let mut long = vec![T::ZERO; MAX_LEN];
    long[0] = T::HALF;
    long[1] = T::ONE;
    long[MAX_LEN - 1] = T::EPSILON;
    assert_eq!(roots(iv, &long, &mut out[..1], &mut work[..3]), Ok(1));
    assert_eq!(out[0], -T::HALF);
}

/// Given trim thresholds and short slices, when roots run, then strict trimming and fields hold.
#[test]
fn root_thresholds_and_trimmed_lengths_both_types() {
    root_thresholds::<f32>();
    root_thresholds::<f64>();
}

fn root_limits<T: Float>() {
    let n = MAX_ORDER;
    let mut c = vec![T::ZERO; n + 2];
    c[n] = T::ONE;
    let mut out = vec![T::ZERO; n];
    let mut work = vec![T::ZERO; n * n + 2 * n];
    assert_eq!(
        roots(Interval::unit(), &c, &mut out[..n - 1], &mut []),
        Err(Error::SliceTooShort {
            name: "out",
            needed: n,
            found: n - 1
        })
    );
    assert_eq!(
        roots(
            Interval::unit(),
            &c,
            &mut out,
            &mut work[..n * n + 2 * n - 1]
        ),
        Err(Error::SliceTooShort {
            name: "work",
            needed: n * n + 2 * n,
            found: n * n + 2 * n - 1
        })
    );
    assert_eq!(roots(Interval::unit(), &c, &mut out, &mut work), Ok(n));
    assert!(out.windows(2).all(|pair| pair[0] <= pair[1]));
    c[n + 1] = T::ONE;
    assert_eq!(
        roots(Interval::unit(), &c, &mut [], &mut []),
        Err(Error::TooLarge {
            name: "coeffs",
            value: n + 1,
            max: n
        })
    );
}

/// Given degrees 256 and 257, when roots run, then only the supported degree succeeds.
#[test]
fn root_degree_and_workspace_limits_both_types() {
    root_limits::<f32>();
    root_limits::<f64>();
}

fn conversion_inputs<T: Float>() {
    use ricemath_cheb::algebra::{series_from_monomial, series_multiply_x, series_to_monomial};
    for n in [0, MAX_LEN + 1] {
        let input = vec![T::ZERO; n];
        let sentinel = T::from_f64(37.0);
        let mut out = [sentinel];
        let mut work = [sentinel];
        for (result, name) in [
            (series_from_monomial(&input, &mut out), "a"),
            (series_multiply_x(&input, &mut out), "coeffs"),
            (series_to_monomial(&input, &mut out, &mut work), "coeffs"),
        ] {
            let expected = if n == 0 {
                Error::EmptySlice { name }
            } else {
                Error::TooLarge {
                    name,
                    value: n,
                    max: MAX_LEN,
                }
            };
            assert_eq!(result, Err(expected));
            assert_eq!(out, [sentinel]);
            assert_eq!(work, [sentinel]);
        }
    }
}

/// Given bad conversion inputs and bad output/work sizes, when called, then input wins without writes.
#[test]
fn conversion_input_order_and_sentinels_both_types() {
    conversion_inputs::<f32>();
    conversion_inputs::<f64>();
}

fn node_denominators<T: Float>() {
    use ricemath_cheb::construct::{series_compose, series_quotient};
    let e = T::EPSILON;
    let mut out = [T::ZERO; 3];
    let mut work = [T::ZERO; 6];
    // The three-point grid contains 0 exactly. This denominator is not identically zero.
    assert_eq!(
        series_quotient(&[T::ONE], &[T::ZERO, T::ONE], &mut out, &mut work),
        Err(Error::InvalidInput {
            name: "b",
            reason: "b is zero or the quotient is not finite"
        })
    );
    // Perturb the zero by one representable unit at 1. The reciprocal stays finite.
    assert!(series_quotient(&[e], &[e, T::ONE], &mut out, &mut work).is_ok());
    for sign in [-T::ONE, T::ONE] {
        for inside in [sign * (T::ONE - e), sign] {
            assert!(series_compose(&[T::ONE], &[inside], &mut out, &mut work).is_ok());
        }
        assert!(matches!(
            series_compose(&[T::ONE], &[sign * (T::ONE + e)], &mut out, &mut work),
            Err(Error::InvalidInput { name: "g", .. })
        ));
    }
}

/// Given a denominator that vanishes only at a grid node, when sampled, then quotient rejects it.
#[test]
fn quotient_node_zero_and_composition_sides_both_types() {
    node_denominators::<f32>();
    node_denominators::<f64>();
}

fn construction_tail<T: Float>() {
    use ricemath_cheb::{from_fn, from_fn_adaptive};
    for (a, b) in [(-1.0, 1.0), (-2.0, 3.0), (4.0, 6.0)] {
        let iv = Interval::new(T::from_f64(a), T::from_f64(b)).unwrap();
        let mut out = [T::ZERO; 65];
        let mut work = [T::ZERO; 65];
        from_fn(
            |t| ((t * t) * t - t) + T::from_f64(0.375),
            iv,
            &mut out[..19],
            &mut work,
        )
        .unwrap();
        // C6: |f| <= max |t|^3 + max |t| + 3/8. The mapped cubic's
        // sum k^2 |c_k| is at most 9 times its coefficient 1-norm.
        // Use the actual independently expanded cubic coefficients for that term.
        let m = a / 2.0 + b / 2.0;
        let h = (b - a) / 2.0;
        let c = [
            m * m * m - m + 0.375 + 1.5 * m * h * h,
            3.0 * m * m * h - h + 0.75 * h * h * h,
            1.5 * m * h * h,
            0.25 * h * h * h,
        ];
        let max_t = a.abs().max(b.abs());
        let vscale = max_t.powi(3) + max_t + 0.375;
        let dscale =
            (a.abs() + b.abs()) / (b - a) * (c[1].abs() + 4.0 * c[2].abs() + 9.0 * c[3].abs());
        let bound = 16.0 * T::EPSILON.to_f64() * (vscale + dscale) * 19.0_f64.sqrt();
        assert!(out[4..19].iter().all(|v| v.to_f64().abs() <= bound));
        let mut calls = 0;
        let len = from_fn_adaptive(
            |t| {
                calls += 1;
                ((t * t) * t - t) + T::from_f64(0.375)
            },
            iv,
            T::from_f64(2.0_f64.powi(-12)),
            &mut out,
            &mut work,
        )
        .unwrap();
        assert_eq!(calls, 17 + 33);
        assert_eq!(len, 4);
        assert!(out[len..].iter().all(|v| *v == T::ZERO));
    }
}

/// Given a cubic, when fixed and adaptive construction run, then its tail and first stopping grids hold.
#[test]
fn construction_polynomial_tail_and_first_stop_both_types() {
    construction_tail::<f32>();
    construction_tail::<f64>();
}

fn extrema_properties<T: Float>() {
    use ricemath_cheb::roots::series_extrema;
    for (a, b) in [(-1.0, 1.0), (2.0, 6.0)] {
        let iv = Interval::new(T::from_f64(a), T::from_f64(b)).unwrap();
        let mut work = [T::ZERO; 19];
        for constant in [T::ZERO, T::from_f64(-0.375)] {
            assert_eq!(
                series_extrema(iv, &[constant], &mut work),
                Ok([iv.a(), constant, iv.a(), constant])
            );
        }
        // 3/8 - x/2 + x^2: the stationary point is x=1/4,
        // with value 5/16; the largest endpoint value is 15/8 at x=-1.
        let c = [T::from_f64(0.875), -T::HALF, T::HALF];
        let got = series_extrema(iv, &c, &mut work).unwrap();
        let want = [a / 2.0 + b / 2.0 + (b - a) / 8.0, 0.3125, a, 1.875];
        // Evaluation of a degree-two polynomial and one linear root. C7 with
        // k=128 (256 for f32) bounds values; mapping adds one rounded product.
        let k = if T::MANTISSA_DIGITS == 53 {
            128.0
        } else {
            256.0
        };
        let bound = k * T::EPSILON.to_f64() * 1.875;
        for (actual, expected) in got.iter().zip(want) {
            assert!((actual.to_f64() - expected).abs() <= bound);
        }
        for j in 0..=128 {
            let x = f64::from(j) / 64.0 - 1.0;
            let value = (x * x - x / 2.0) + 0.375;
            assert!(value >= got[1].to_f64() - bound);
            assert!(value <= got[3].to_f64() + bound);
        }
        // Equal endpoint maxima select the smaller coordinate.
        let even = [T::HALF, T::ZERO, T::HALF];
        let tied = series_extrema(iv, &even, &mut work).unwrap();
        assert_eq!(tied[2], iv.a());
        assert_eq!(tied[3], T::ONE);
        assert_eq!(
            series_extrema(iv, &c, &mut work[..10]),
            Err(Error::SliceTooShort {
                name: "work",
                needed: 11,
                found: 10
            })
        );
    }
}

/// Given independent quadratic extrema and dense samples, when extrema run, then bounds and ties hold.
#[test]
fn extrema_dense_power_values_and_ties_both_types() {
    extrema_properties::<f32>();
    extrema_properties::<f64>();
}

macro_rules! float_contract {
    ($name:ident, $t:ty, $pi:expr, $copysign:path, $sqrt:path, $exp:path, $sin:path, $cos:path, $acos:path) => {
        #[test]
        fn $name() {
            // Given C1, when each operation runs, then constants, signs and libm bits agree.
            let expected: $t = 0.0;
            assert_eq!(<$t as Float>::ZERO.to_bits(), expected.to_bits());
            let expected: $t = 1.0;
            assert_eq!(<$t as Float>::ONE.to_bits(), expected.to_bits());
            let expected: $t = 2.0;
            assert_eq!(<$t as Float>::TWO.to_bits(), expected.to_bits());
            let expected: $t = 0.5;
            assert_eq!(<$t as Float>::HALF.to_bits(), expected.to_bits());
            assert_eq!(<$t as Float>::PI.to_bits(), $pi.to_bits());
            assert_eq!(<$t as Float>::EPSILON.to_bits(), <$t>::EPSILON.to_bits());
            assert_eq!(<$t as Float>::MAX.to_bits(), <$t>::MAX.to_bits());
            assert_eq!(
                <$t as Float>::MIN_POSITIVE.to_bits(),
                <$t>::MIN_POSITIVE.to_bits()
            );
            assert_eq!(<$t as Float>::INFINITY.to_bits(), <$t>::INFINITY.to_bits());
            assert_eq!(<$t as Float>::MANTISSA_DIGITS, <$t>::MANTISSA_DIGITS);
            for value in [
                -1.0,
                -0.0,
                0.0,
                0.375,
                1.0,
                <$t>::MIN_POSITIVE,
                <$t>::MAX,
                <$t>::INFINITY,
                <$t>::NEG_INFINITY,
                <$t>::NAN,
            ] {
                assert_eq!(Float::abs(value).to_bits(), value.abs().to_bits());
                assert_eq!(Float::is_nan(value), value.is_nan());
                assert_eq!(Float::is_finite(value), value.is_finite());
                assert_eq!(Float::is_sign_negative(value), value.is_sign_negative());
                for sign in [-0.0, 0.0] {
                    assert_eq!(
                        Float::copysign(value, sign).to_bits(),
                        $copysign(value, sign).to_bits()
                    );
                }
                for (got, want) in [
                    (Float::sqrt(value), $sqrt(value)),
                    (Float::exp(value), $exp(value)),
                    (Float::sin(value), $sin(value)),
                    (Float::cos(value), $cos(value)),
                    (Float::acos(value), $acos(value)),
                ] {
                    assert!(got.to_bits() == want.to_bits() || (got.is_nan() && want.is_nan()));
                }
                if value.is_finite() {
                    assert_eq!(<$t as Float>::from_f64(f64::from(value)), value);
                    assert_eq!(Float::to_f64(value), f64::from(value));
                }
            }
            for (a, b) in [
                (-0.375, 0.625),
                (0.625, -0.375),
                (<$t>::NAN, 0.625),
                (0.625, <$t>::NAN),
            ] {
                assert_eq!(Float::min(a, b), a.min(b));
                assert_eq!(Float::max(a, b), a.max(b));
            }
            for n in [0, 1, 2, 4097, 1 << 24] {
                assert_eq!(
                    <$t as Float>::from_usize(n).to_f64(),
                    f64::from(u32::try_from(n).unwrap())
                );
            }
            let iv = Interval::<$t>::new(-2.0, 6.0).unwrap();
            assert_eq!(
                (iv.a(), iv.b(), iv.mid(), iv.half_width()),
                (-2.0, 6.0, 2.0, 4.0)
            );
            for (x, t) in [(-1.0, -2.0), (0.0, 2.0), (1.0, 6.0)] {
                assert_eq!(iv.from_unit(x), t);
                assert_eq!(iv.to_unit(t), x);
            }
            assert_eq!(Interval::<$t>::unit().half_width(), 1.0);
        }
    };
}

float_contract!(
    float_contract_f32,
    f32,
    core::f32::consts::PI,
    libm::copysignf,
    libm::sqrtf,
    libm::expf,
    libm::sinf,
    libm::cosf,
    libm::acosf
);
float_contract!(
    float_contract_f64,
    f64,
    core::f64::consts::PI,
    libm::copysign,
    libm::sqrt,
    libm::exp,
    libm::sin,
    libm::cos,
    libm::acos
);

/// Given the sealed implementation, when its bounds are audited, then only the two types are named.
#[test]
fn float_sealing_has_only_the_two_supported_implementations() {
    let source = include_str!("../src/float.rs");
    assert!(source.contains("mod private {"));
    assert!(source.contains("+ private::Sealed"));
    assert!(source.contains("impl Sealed for f32 {}"));
    assert!(source.contains("impl Sealed for f64 {}"));
    assert_eq!(source.matches("impl Sealed for ").count(), 2);
}

fn transform_roundtrips<T: Float>() {
    use ricemath_cheb::{
        coeffs_to_values, coeffs_to_values_first, values_first_to_coeffs, values_to_coeffs,
    };
    for n in [1, 2, 7, 19] {
        let cases = [
            vec![T::ONE; n],
            (0..n)
                .map(|j| {
                    T::from_f64(
                        f64::from(u32::try_from((j * 29 + n * 17) % 61).unwrap()) / 64.0 - 0.5,
                    )
                })
                .collect(),
        ];
        for values in cases {
            for first in [false, true] {
                let mut c = vec![T::ZERO; n];
                let mut back = vec![T::ZERO; n];
                if first {
                    values_first_to_coeffs(&values, &mut c).unwrap();
                    coeffs_to_values_first(&c, &mut back).unwrap();
                } else {
                    values_to_coeffs(&values, &mut c).unwrap();
                    coeffs_to_values(&c, &mut back).unwrap();
                }
                let count = f64::from(u32::try_from(n).unwrap());
                let vmax = values.iter().map(|v| v.to_f64().abs()).fold(0.0, f64::max);
                let csum = c.iter().map(|v| v.to_f64().abs()).sum::<f64>();
                // Each coefficient error is at most Bvc=16 eps vmax sqrt(n).
                // Since |T_k(x)| <= 1 at the nodes, their total propagated
                // error is n Bvc. The second transform adds its own C6 bound.
                let bound = 16.0 * T::EPSILON.to_f64() * count.sqrt() * (count * vmax + csum);
                for (got, want) in back.iter().zip(&values) {
                    assert!((got.to_f64() - want.to_f64()).abs() <= bound);
                }
            }
        }
    }
}

/// Given bounded dyadic data, when both transform kinds round trip, then the sum of C6 bounds holds.
#[test]
fn transform_roundtrips_propagate_both_bounds() {
    transform_roundtrips::<f32>();
    transform_roundtrips::<f64>();
}

fn sampled_identities<T: Float>() {
    use ricemath_cheb::construct::{series_compose, series_quotient};
    let c = [T::from_f64(0.375), T::from_f64(-0.25), T::from_f64(0.125)];
    for n in [3, 7, 19] {
        let mut quotient = vec![T::ZERO; n];
        let mut composition = vec![T::ZERO; n];
        let mut constant = vec![T::ZERO; n];
        let mut work = vec![T::ZERO; 2 * n];
        series_quotient(&c, &[T::ONE], &mut quotient, &mut work).unwrap();
        series_compose(&c, &[T::ZERO, T::ONE], &mut composition, &mut work).unwrap();
        series_compose(&[c[0]], &[T::ZERO, T::HALF], &mut constant, &mut work).unwrap();
        // The degree fits the grid. O is exactly c0+c1*x+c2*(2*x*x-1).
        // Its cosine interpolant is c itself, padded with zeros. Use the
        // from_fn C6 bound, with |p| <= sum|c| and |p'| <= sum k^2|c|.
        let scale = 0.375 + 0.25 + 0.125 + 0.25 + 4.0 * 0.125;
        let count = f64::from(u32::try_from(n).unwrap());
        let bound = 16.0 * T::EPSILON.to_f64() * scale * count.sqrt();
        for j in 0..n {
            let want = c.get(j).copied().unwrap_or(T::ZERO).to_f64();
            assert!((quotient[j].to_f64() - want).abs() <= bound);
            assert!((composition[j].to_f64() - want).abs() <= bound);
            let want_constant = if j == 0 { c[0].to_f64() } else { 0.0 };
            assert!((constant[j].to_f64() - want_constant).abs() <= bound);
        }
    }
}

/// Given exact interpolants, when divided by one or composed, then identities obey C6.
#[test]
fn sampled_identities_with_independent_coefficients_both_types() {
    sampled_identities::<f32>();
    sampled_identities::<f64>();
}

fn qr_boundaries<T: Float>() {
    use ricemath_cheb::hessenberg_eigenvalues;
    let mut re = vec![T::ZERO; MAX_ORDER];
    let mut im = vec![T::ZERO; MAX_ORDER];
    let mut h = vec![T::ZERO; MAX_ORDER * MAX_ORDER];
    for i in 0..MAX_ORDER {
        h[i * MAX_ORDER + i] = T::from_usize(i + 1);
    }
    hessenberg_eigenvalues(&mut h, MAX_ORDER, &mut re, &mut im).unwrap();
    for i in 0..MAX_ORDER {
        assert_eq!(re[i], T::from_usize(i + 1));
        assert_eq!(im[i], T::ZERO);
    }
    for factor in [T::ONE, T::TWO, T::from_f64(4.0)] {
        let delta = factor * T::EPSILON;
        let mut h = [
            T::ONE,
            T::ONE,
            T::ZERO,
            delta,
            T::ONE,
            T::ZERO,
            T::ZERO,
            T::ZERO,
            T::from_f64(5.0),
        ];
        hessenberg_eigenvalues(&mut h, 3, &mut re[..3], &mut im[..3]).unwrap();
        if factor <= T::TWO {
            // The C11 comparison is <= eps*(1+1), including equality.
            assert_eq!(re[0], T::ONE);
            assert_eq!(re[1], T::ONE);
        } else {
            let shift = delta.sqrt();
            let bound = T::from_usize(16 * 3) * T::EPSILON;
            assert!((re[0] - (T::ONE - shift)).abs() <= bound);
            assert!((re[1] - (T::ONE + shift)).abs() <= bound);
        }
        assert_eq!(re[2], T::from_f64(5.0));
        assert!(im[..3].iter().all(|v| *v == T::ZERO));
    }
}

/// Given a maximum-order diagonal matrix and deflation boundary blocks, when QR runs, then C11 holds.
#[test]
fn qr_order_limit_and_deflation_boundary_both_types() {
    qr_boundaries::<f32>();
    qr_boundaries::<f64>();
}

fn extrema_degree_limits<T: Float>() {
    use ricemath_cheb::roots::series_extrema;
    let d = MAX_ORDER;
    let mut c = vec![T::ZERO; d + 2];
    c[d] = T::ONE;
    let needed = c.len() + d * d + 2 * d;
    let mut work = vec![T::ZERO; needed];
    assert_eq!(
        series_extrema(Interval::unit(), &c, &mut work[..needed - 1]),
        Err(Error::SliceTooShort {
            name: "work",
            needed,
            found: needed - 1
        })
    );
    let extrema = series_extrema(Interval::unit(), &c, &mut work).unwrap();
    let bound = T::from_usize(256) * T::EPSILON;
    assert!((extrema[1] + T::ONE).abs() <= bound);
    assert!((extrema[3] - T::ONE).abs() <= bound);
    c[d + 1] = T::ONE;
    assert_eq!(
        series_extrema(Interval::unit(), &c, &mut []),
        Err(Error::TooLarge {
            name: "coeffs",
            value: d + 1,
            max: d
        })
    );
}

/// Given extrema at degrees 256 and 257, when called, then work and trimmed degree limits hold.
#[test]
fn extrema_trimmed_degree_and_work_limits_both_types() {
    extrema_degree_limits::<f32>();
    extrema_degree_limits::<f64>();
}
