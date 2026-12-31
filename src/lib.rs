//! Chebyshev technology for `f32` and `f64`: Chebyshev points, values to coefficients and
//! back, Clenshaw evaluation, barycentric interpolation, construction of a series from a
//! function (fixed degree and adaptive), derivative, integrals, sum and product of series,
//! and the real roots of a series by the colleague matrix.
//!
//! A series is a slice of Chebyshev coefficients `c_0..c_{N-1}` of the caller; on an
//! [`Interval`] `[a, b]` it is the function `p(t) = sum_k c_k T_k(x)`, `x = (t - mid) / half`.
//! Every routine is generic over the sealed trait [`Float`] and returns an [`Error`] for a bad
//! input.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! [`points`], [`clenshaw`], [`transform`], [`barycentric`], [`construct`], [`adaptive`],
//! [`calculus`], [`algebra`], [`eigen`], [`mod@roots`] and [`remez`] are written. Each public routine of
//! those modules is re-exported at the crate root. [`remez`] is used by its path.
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
//! let mut coeffs = [0.0_f64; 2];
//! from_fn(|t| t, Interval::unit(), &mut coeffs, &mut [0.0; 2]).unwrap();
//! assert_eq!(coeffs, [0.0, 1.0]);
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod interval;
mod number;

pub mod adaptive;
pub mod algebra;
pub mod barycentric;
pub mod calculus;
pub mod clenshaw;
pub mod construct;
pub mod eigen;
pub mod points;
pub mod remez;
pub mod roots;
pub mod transform;
pub mod uncertainty;

pub use error::{Error, MAX_LEN, MAX_ORDER};
pub use float::Float;
pub use interval::Interval;
pub use number::{ExactNumber, Fraction};

// Each public routine is also a name at the crate root (design point C13).
pub use adaptive::from_fn_adaptive;
pub use algebra::{series_add, series_add_ratio, series_multiply, series_multiply_ratio};
pub use barycentric::{
    barycentric_eval, barycentric_eval_first, barycentric_eval_first_ratio, barycentric_eval_ratio,
    barycentric_weights_first, barycentric_weights_second,
};
pub use calculus::{
    definite_integral, definite_integral_ratio, derivative, derivative_ratio, integral,
    integral_ratio,
};
pub use clenshaw::{eval_series, eval_series_on, eval_series_on_ratio, eval_series_ratio};
pub use construct::from_fn;
pub use eigen::hessenberg_eigenvalues;
pub use points::{chebyshev_points_first, chebyshev_points_second};
// `remez` is used by its module path: `ricemath_cheb::remez::minimax`.
pub use roots::{roots, roots_ratio};
pub use transform::{
    coeffs_to_values, coeffs_to_values_first, coeffs_to_values_first_ratio, coeffs_to_values_ratio,
    values_first_to_coeffs, values_first_to_coeffs_ratio, values_to_coeffs, values_to_coeffs_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
