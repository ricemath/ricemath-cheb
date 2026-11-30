//! Real roots of a series on its interval by the eigenvalues of the colleague matrix.
//!
//! Status: planned. Row `COLLEAGUE-MATRIX-ROOTS` writes this module and its test file
//! `tests/roots.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn roots<T: Float>(interval: Interval<T>, coeffs: &[T], out: &mut [T], work: &mut [T]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/roots.yaml` | `roots` | `roots.tsv` |
//!
//! Method: trim the degree, build the colleague matrix (upper Hessenberg form) in `work`, solve it
//! with `crate::eigen::hessenberg_eigenvalues`, keep the real eigenvalues in `[-1, 1]` and map
//! them to the interval (design point C12 of `PLAN.md`). Returns the number of roots written to
//! `out` in rising order.
//!
//! Each routine checks its inputs first (design point C3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller.
