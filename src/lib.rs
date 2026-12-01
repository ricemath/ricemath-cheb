//! Chebyshev technology for `f32` and `f64`: Chebyshev points, values to coefficients and
//! back, Clenshaw evaluation, barycentric interpolation, construction of a series from a
//! function (fixed degree and adaptive), derivative, integrals, sum and product of series,
//! and the real roots of a series by the colleague matrix.
//!
//! A series is a slice of Chebyshev coefficients `c_0..c_{N-1}` of the caller; on an
//! [`Interval`] `[a, b]` it is the function `p(t) = sum_k c_k T_k(x)`, `x = (t - mid) / half`.
//! Every routine is generic over the sealed trait [`Float`] and returns an [`Error`] for a bad
//! input.
//!
//! [`points`], [`clenshaw`], [`transform`], [`barycentric`], [`construct`], [`adaptive`],
//! [`calculus`], [`algebra`], [`eigen`] and [`roots`] are written. Each public routine of
//! those modules is re-exported at the crate root.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: a routine
//! that makes an array writes it into a slice of the caller. All transcendental math goes
//! through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_cheb::{Interval, clenshaw::eval_series_on, points::chebyshev_points_second,
//!     transform::values_to_coeffs};
//! // the series of t^2 on [0, 2] from its values at 3 points of the second kind
//! let iv = Interval::new(0.0_f64, 2.0).unwrap();
//! let mut x = [0.0; 3];
//! chebyshev_points_second(&mut x).unwrap();
//! let values = x.map(|x| iv.from_unit(x) * iv.from_unit(x));
//! let mut c = [0.0; 3];
//! values_to_coeffs(&values, &mut c).unwrap();
//! let y = eval_series_on(iv, &c, 1.5).unwrap();
//! assert!((y - 2.25).abs() < 1e-14);
//! ```
//!
//! ```
//! use ricemath_cheb::{
//!     Interval, barycentric_eval, derivative, from_fn, from_fn_adaptive, hessenberg_eigenvalues,
//!     integral, roots, series_multiply,
//! };
//! let iv = Interval::new(0.0_f64, 2.0).unwrap();
//! let mut coeffs = [0.0; 2];
//! let mut samples = [0.0; 2];
//! from_fn(|t| t, iv, &mut coeffs, &mut samples).unwrap();
//! assert_eq!(coeffs, [1.0, 1.0]);
//! let mut adaptive = [0.0; 33];
//! let mut adaptive_work = [0.0; 33];
//! let len = from_fn_adaptive(|t| t * t, Interval::unit(), 1e-12, &mut adaptive, &mut adaptive_work)
//!     .unwrap();
//! assert_eq!(len, 3);
//! assert_eq!(barycentric_eval(&[2.0, 5.0, 7.0], -1.0), Ok(2.0));
//! let wide = Interval::new(0.0, 4.0).unwrap();
//! let mut slope = [0.0; 2];
//! derivative(wide, &[1.0, 4.0], &mut slope).unwrap();
//! assert_eq!(slope, [2.0, 0.0]);
//! let mut antiderivative = [0.0; 2];
//! integral(wide, &[3.0], &mut antiderivative).unwrap();
//! assert_eq!(antiderivative, [6.0, 6.0]);
//! let mut product = [0.0; 3];
//! series_multiply(&[0.0, 1.0], &[0.0, 1.0], &mut product).unwrap();
//! assert_eq!(product, [0.5, 0.0, 0.5]);
//! let mut h = [0.0, -1.0, 1.0, 0.0];
//! let mut re = [0.0; 2];
//! let mut im = [0.0; 2];
//! hessenberg_eigenvalues(&mut h, 2, &mut re, &mut im).unwrap();
//! assert_eq!(re, [0.0, 0.0]);
//! assert_eq!(im, [-1.0, 1.0]);
//! let mut root = [0.0; 1];
//! let mut root_work = [0.0; 3];
//! let count = roots(Interval::unit(), &[0.25, 1.0], &mut root, &mut root_work).unwrap();
//! assert_eq!(count, 1);
//! assert_eq!(root[0], -0.25);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod interval;

pub mod adaptive;
pub mod algebra;
pub mod barycentric;
pub mod calculus;
pub mod clenshaw;
pub mod construct;
pub mod eigen;
pub mod points;
pub mod roots;
pub mod transform;

pub use error::{Error, MAX_LEN, MAX_ORDER};
pub use float::Float;
pub use interval::Interval;

// Each public routine is also a name at the crate root (design point C13).
pub use adaptive::from_fn_adaptive;
pub use algebra::{series_add, series_multiply};
pub use barycentric::{
    barycentric_eval, barycentric_eval_first, barycentric_weights_first, barycentric_weights_second,
};
pub use calculus::{definite_integral, derivative, integral};
pub use clenshaw::{eval_series, eval_series_on};
pub use construct::from_fn;
pub use eigen::hessenberg_eigenvalues;
pub use points::{chebyshev_points_first, chebyshev_points_second};
pub use roots::roots;
pub use transform::{
    coeffs_to_values, coeffs_to_values_first, values_first_to_coeffs, values_to_coeffs,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
