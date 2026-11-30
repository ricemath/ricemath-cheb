//! Derivative, indefinite integral and definite integral of a series on an interval.
//!
//! Status: planned. Row `DERIVATIVE-AND-INTEGRALS-OF-A-SERIES` writes this module and its test file
//! `tests/calculus.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn derivative<T: Float>(interval: Interval<T>, coeffs: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn integral<T: Float>(interval: Interval<T>, coeffs: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn definite_integral<T: Float>(interval: Interval<T>, coeffs: &[T]) -> Result<T, Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/calculus.yaml` | the three routines | `calculus.tsv` |
//!
//! Method: the recurrences of design point C9 of `PLAN.md` (derivative: `d_{k-1} = d_{k+1} +
//! 2 k c_k`; integral: `C_k = (c_{k-1} - c_{k+1}) / (2k)`, `F(a) = 0`), scaled by the half width.
//!
//! Each routine checks its inputs first (design point C3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller.
