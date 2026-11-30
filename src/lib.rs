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
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`points`], [`clenshaw`] and [`transform`] are written. Each other module
//! holds the description of the routines that a row writes; routines are called by their
//! module path, for example `ricemath_cheb::transform::values_to_coeffs`.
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

// Root-level re-exports of the routines. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the routines that the other rows wrote.
pub use clenshaw::{eval_series, eval_series_on};
pub use points::{chebyshev_points_first, chebyshev_points_second};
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
