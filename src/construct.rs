//! Construction of a series of fixed length from a function on an interval.
//!
//! Status: planned. Row `FIXED-LENGTH-CONSTRUCTION-FROM-A-CLOSURE` writes this module and its test file
//! `tests/construct.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn from_fn<T: Float, F: FnMut(T) -> T>(f: F, interval: Interval<T>, coeffs: &mut [T], work: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/from_fn.yaml` | `from_fn` | `coeffs.tsv` (kind second, column `k_f`) |
//!
//! Method: sample `f` at `interval.from_unit(x_j)` for the `n = coeffs.len()` points of the
//! second kind (`work[..n]` holds the samples), then `crate::transform::values_to_coeffs`.
//!
//! Each routine checks its inputs first (design point C3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller.
